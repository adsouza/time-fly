//! Every WESL shader under `assets/shaders` compiles and validates, on the CPU, through the
//! pipeline the app uses (Task 11c fix round 4: a parameter named `patch`, a WGSL reserved
//! word, failed every water pipeline at run time while the default `cargo test` passed, since
//! the GPU parity tests are `#[ignore]`d and the unit tests only match shader text).
//!
//! The path is Bevy's own: Bevy's shader libraries are loaded by its plugins in a headless app
//! (no GPU: the renderer has no backends), the app's shaders are added as the app adds them
//! (`Shader::from_wesl(source, "embedded://timefly/<file>")`), and Bevy's `ShaderCache` resolves
//! the imports and conditional compilation and composes each shader with `wesl`, exactly as its
//! pipeline cache does, handing the WGSL to a module loader that here parses and validates it
//! with naga instead of making a GPU module. The shader defs are the ones each material's
//! pipelines used in a real run (`fixtures/shader_defs.txt`); the shared libraries (`noise`,
//! `terrain_cdlod`, ...) are also compiled on their own, with no defs.
//!
//! Each variant is also compiled for the web's WebGL2 build, and written as the GLSL ES 3.00 its
//! driver gets ([`Backend::WebGl2`]).

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::WgpuSettings;
use bevy::shader::{
    Shader, ShaderCache, ShaderCacheError, ShaderCacheSource, ShaderDefVal, ValidateShader,
};
use bevy::window::ExitCondition;

/// Decimal float literals in `source` (comments ignored) whose magnitude exceeds `f32::MAX`,
/// as (1-based line, literal text). Chrome's Tint refuses such a literal ("cannot be
/// represented as 'f32'") though naga, and so native Metal, rounds it to `f32::MAX`.
fn float_literals_over_f32_max(source: &str) -> Vec<(usize, String)> {
    let b = source.as_bytes();
    let (mut i, mut line, mut found) = (0, 1, Vec::new());
    while i < b.len() {
        let c = b[i];
        if c == b'\n' {
            line += 1;
            i += 1;
        } else if b[i..].starts_with(b"//") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if b[i..].starts_with(b"/*") {
            i += 2;
            while i < b.len() && !b[i..].starts_with(b"*/") {
                line += usize::from(b[i] == b'\n');
                i += 1;
            }
            i += 2;
        } else if c.is_ascii_alphabetic() || c == b'_' {
            // An identifier (may contain digits, e.g. `x1e5`): skip it whole.
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
        } else if c.is_ascii_digit() || (c == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit))
        {
            let start = i;
            if b[i..].starts_with(b"0x") || b[i..].starts_with(b"0X") {
                i += 2;
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' || b[i] == b'_')
                {
                    i += 1;
                }
                continue;
            }
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
                i += 1;
            }
            if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
                let mut j = i + 1;
                if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
                    j += 1;
                }
                if j < b.len() && b[j].is_ascii_digit() {
                    while j < b.len() && b[j].is_ascii_digit() {
                        j += 1;
                    }
                    i = j;
                }
            }
            let text = &source[start..i];
            if let Ok(v) = text.parse::<f64>()
                && v.abs() > f64::from(f32::MAX)
            {
                found.push((line, text.to_string()));
            }
        } else {
            i += 1;
        }
    }
    found
}

thread_local! {
    /// The composed WGSL the cache last handed to `validate` on this thread (for the dump test).
    static LAST_COMPOSED: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Parses and validates composed WGSL with naga: the module loader the cache calls.
fn validate(
    _device: &(),
    source: ShaderCacheSource,
    _validate: &ValidateShader,
) -> Result<(), ShaderCacheError> {
    let ShaderCacheSource::Wgsl(wgsl) = source else {
        return Err(ShaderCacheError::ProcessShaderError("not WGSL".into()));
    };
    LAST_COMPOSED.with(|c| *c.borrow_mut() = Some(wgsl.to_string()));
    // Tint (Chrome's WebGPU) rejects a float literal outside f32's finite range; naga rounds it.
    let too_big = float_literals_over_f32_max(&wgsl);
    if !too_big.is_empty() {
        return Err(ShaderCacheError::ProcessShaderError(format!(
            "float literal(s) beyond f32::MAX in the composed WGSL: {too_big:?}"
        )));
    }
    let module = naga::front::wgsl::parse_str(&wgsl)
        .map_err(|e| ShaderCacheError::ProcessShaderError(e.emit_to_string(&wgsl)))?;
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .map_err(|e| ShaderCacheError::ProcessShaderError(e.emit_to_string(&wgsl)))?;
    Ok(())
}

/// Bevy's shader libraries, loaded once for the test binary: every test compiles against the
/// same set, and the tests no longer race each other's apps for the shared task pools.
fn bevy_shaders() -> &'static [(AssetId<Shader>, Shader)] {
    static SHADERS: OnceLock<Vec<(AssetId<Shader>, Shader)>> = OnceLock::new();
    SHADERS.get_or_init(load_bevy_shaders)
}

/// The longest [`load_bevy_shaders`] waits for the imports the app's shaders need.
const LOAD_DEADLINE: Duration = Duration::from_secs(120);

/// Loads Bevy's shader libraries in a headless app, until every import of the app's shaders
/// resolves among them. The embedded libraries load on the task pools; a count that holds
/// still only says when to check. On a loaded CI runner a load stalled past the still window
/// once left `bevy_pbr`'s modules out ("Shader import not yet available" for the dragonfly), so
/// the stop is the shader cache's own verdict: no app shader still waits for an import.
fn load_bevy_shaders() -> Vec<(AssetId<Shader>, Shader)> {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .build()
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::log::LogPlugin>()
            .set(RenderPlugin {
                render_creation: WgpuSettings {
                    backends: None,
                    ..default()
                }
                .into(),
                ..default()
            })
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            }),
    );
    // The UI material pipeline loads `ui_vertex_output`, which the time glass imports, only
    // once a UI material is registered.
    timefly_materials::ui::register_time_glass_material(&mut app);
    app.finish();
    app.cleanup();
    let files = app_shader_files();
    let deadline = Instant::now() + LOAD_DEADLINE;
    let (mut last, mut still) = (0, 0);
    loop {
        app.update();
        let n = app.world().resource::<Assets<Shader>>().len();
        still = if n == last && n > 0 { still + 1 } else { 0 };
        last = n;
        if still >= 30 {
            let shaders: Vec<_> = app
                .world()
                .resource::<Assets<Shader>>()
                .iter()
                .map(|(id, s)| (id, s.clone()))
                .collect();
            let waiting = imports_not_yet_available(&shaders, &files);
            if waiting.is_empty() {
                return shaders;
            }
            assert!(
                Instant::now() < deadline,
                "after {LOAD_DEADLINE:?}, {n} of Bevy's shaders and still waiting:\n{}",
                waiting.join("\n")
            );
            still = 0;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The app's shader variants that fail only because an import has not loaded yet.
fn imports_not_yet_available(
    bevy: &[(AssetId<Shader>, Shader)],
    files: &[(String, String)],
) -> Vec<String> {
    let (_, failures) = compile_all(bevy, files);
    failures
        .into_iter()
        .filter(|f| f.contains("not yet available"))
        .collect()
}

/// One `ShaderDefVal` from its `Debug` form: `Bool("NAME", true)`, `Int("NAME", 4)` or
/// `UInt("NAME", 18)`.
fn parse_def(text: &str) -> ShaderDefVal {
    let (kind, rest) = text.split_once('(').expect("a def");
    let rest = rest.trim_end_matches(')');
    let (name, value) = rest.split_once(", ").expect("name, value");
    let name: Cow<'static, str> = name.trim_matches('"').to_string().into();
    match kind.trim() {
        "Bool" => ShaderDefVal::Bool(name, value == "true"),
        "Int" => ShaderDefVal::Int(name, value.parse().expect("an i32")),
        "UInt" => ShaderDefVal::UInt(name, value.parse().expect("a u32")),
        other => panic!("def kind {other}"),
    }
}

/// `fixtures/shader_defs.txt`: (shader file, its defs) per pipeline variant.
fn pipeline_defs() -> Vec<(String, Vec<ShaderDefVal>)> {
    include_str!("fixtures/shader_defs.txt")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let (file, defs) = l.split_once(' ').expect("file defs");
            let defs = defs.trim().trim_start_matches('[').trim_end_matches(']');
            // Split on the `), ` between defs (names and values hold no parentheses).
            let defs = if defs.is_empty() {
                Vec::new()
            } else {
                defs.split("), ")
                    .map(|d| parse_def(&format!("{})", d.trim_end_matches(')'))))
                    .collect()
            };
            (file.to_string(), defs)
        })
        .collect()
}

/// The app's shaders: every `.wesl` under `assets/shaders`, as (file name, source).
fn app_shader_files() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders");
    let mut files: Vec<(String, String)> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "wesl"))
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            (name, std::fs::read_to_string(&p).unwrap())
        })
        .collect();
    files.sort();
    files
}

/// What a shader is compiled for.
#[derive(Clone, Copy, PartialEq)]
enum Backend {
    /// WebGPU and the native ones.
    WebGpu,
    /// The web's fallback (the `webgl` feature).
    WebGl2,
}

/// A WebGPU pipeline's `defs` as Bevy gives them to the same pipeline on `backend`, with
/// `gpu_table::TablePlugin`'s.
fn defs_on(backend: Backend, mut defs: Vec<ShaderDefVal>) -> Vec<ShaderDefVal> {
    if backend == Backend::WebGl2 {
        // They need arrays of bindings.
        const NOT_THERE: [&str; 3] = [
            "MULTIPLE_LIGHT_PROBES_IN_ARRAY",
            "MULTIPLE_LIGHTMAPS_IN_ARRAY",
            "IRRADIANCE_VOLUMES_ARE_USABLE",
        ];
        defs.retain(|def| !matches!(def, ShaderDefVal::Bool(n, _) if NOT_THERE.contains(&&**n)));
        defs.extend(
            [
                "WEBGL2",
                "NO_ARRAY_TEXTURES_SUPPORT",
                "NO_CUBE_ARRAY_TEXTURES_SUPPORT",
                "SIXTEEN_BYTE_ALIGNMENT",
                timefly::gpu_table::TABLE_TEXTURES,
            ]
            .map(ShaderDefVal::from),
        );
        // Without storage buffers, the meshes' uniforms come in arrays of what a buffer holds.
        defs.push(ShaderDefVal::UInt(
            "PER_OBJECT_BUFFER_BATCH_SIZE".into(),
            64,
        ));
    }
    defs
}

/// Whether `function` picks between vectors of bools with one `select`: naga writes a `mix` that
/// GLSL ES 3.00 doesn't have, and only the browser says so.
fn selects_bool_vectors(
    module: &naga::Module,
    function: &naga::Function,
    info: &naga::valid::FunctionInfo,
) -> bool {
    function.expressions.iter().any(|(_, expression)| {
        let naga::Expression::Select { accept, .. } = *expression else {
            return false;
        };
        matches!(
            info[accept].ty.inner_with(&module.types),
            naga::TypeInner::Vector { scalar, .. } if scalar.kind == naga::ScalarKind::Bool
        )
    })
}

/// Writes each entry point of a composed shader as wgpu does for WebGL2, which refuses what GLSL
/// ES 3.00 doesn't have, and counts the textures it reads: WebGL2 promises 16.
fn check_glsl(wgsl: &str) -> Result<(), String> {
    use naga::back::glsl;
    let module = naga::front::wgsl::parse_str(wgsl).map_err(|e| e.emit_to_string(wgsl))?;
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .map_err(|e| e.emit_to_string(wgsl))?;
    for (handle, function) in module.functions.iter() {
        if selects_bool_vectors(&module, function, &info[handle]) {
            let name = function.name.as_deref().unwrap_or("a function");
            return Err(format!("{name}: a `select` between vectors of bools"));
        }
    }
    let options = glsl::Options {
        version: glsl::Version::Embedded {
            version: 300,
            is_webgl: true,
        },
        writer_flags: glsl::WriterFlags::ADJUST_COORDINATE_SPACE,
        ..Default::default()
    };
    for (i, entry) in module.entry_points.iter().enumerate() {
        if selects_bool_vectors(&module, &entry.function, info.get_entry_point(i)) {
            return Err(format!(
                "{}: a `select` between vectors of bools",
                entry.name
            ));
        }
        let pipeline = glsl::PipelineOptions {
            shader_stage: entry.stage,
            entry_point: entry.name.clone(),
            multiview: None,
        };
        let mut glsl = String::new();
        let read = glsl::Writer::new(
            &mut glsl,
            &module,
            &info,
            &options,
            &pipeline,
            naga::proc::BoundsCheckPolicies::default(),
        )
        .and_then(|mut writer| writer.write())
        .map_err(|e| format!("{}: {e}", entry.name))?;
        let textures = read.texture_mapping.len();
        if textures > 16 {
            return Err(format!("{}: {textures} textures", entry.name));
        }
    }
    Ok(())
}

/// Compiles each of `files` (name, source) with Bevy's shaders: its pipeline variants' defs,
/// and with none (the libraries, and every shader once). Returns each failure.
fn compile_all(
    bevy: &[(AssetId<Shader>, Shader)],
    files: &[(String, String)],
) -> (usize, Vec<String>) {
    compile_all_collecting(bevy, files, Backend::WebGpu, &mut |_, _, _| {})
}

/// `compile_all`, handing `collect` each variant's shader file, defs and composed WGSL.
fn compile_all_collecting(
    bevy: &[(AssetId<Shader>, Shader)],
    files: &[(String, String)],
    backend: Backend,
    collect: &mut dyn FnMut(&str, &[ShaderDefVal], &str),
) -> (usize, Vec<String>) {
    let mut cache: ShaderCache<(), ()> = ShaderCache::new((), validate);
    for (id, shader) in bevy {
        cache.set_shader(*id, shader.clone());
    }
    let mut ids = Vec::new();
    for (name, source) in files {
        let id = AssetId::<Shader>::Uuid {
            uuid: bevy::asset::uuid::Uuid::from_u128(
                0x7469_6d65_666c_7900_0000_0000_0000_0000 + ids.len() as u128,
            ),
        };
        let shader = Shader::from_wesl(source.clone(), format!("embedded://timefly/{name}"));
        cache.set_shader(id, shader);
        ids.push((name.clone(), id));
    }
    let variants = pipeline_defs();
    let (mut compiled, mut failures) = (0, Vec::new());
    for (pipeline, (name, id)) in ids.iter().enumerate() {
        let mut runs: Vec<Vec<ShaderDefVal>> = variants
            .iter()
            .filter(|(f, _)| f == name)
            .map(|(_, d)| d.clone())
            .collect();
        let has_entry = files
            .iter()
            .any(|(f, s)| f == name && (s.contains("@vertex") || s.contains("@fragment")));
        if runs.is_empty() || !has_entry {
            runs.push(Vec::new());
        }
        for defs in runs {
            let defs = defs_on(backend, defs);
            compiled += 1;
            LAST_COMPOSED.with(|c| *c.borrow_mut() = None);
            if let Err(e) = cache.get(pipeline, *id, &defs) {
                failures.push(format!("{name} with {} defs: {e}", defs.len()));
            }
            if let Some(wgsl) = LAST_COMPOSED.with(|c| c.borrow_mut().take()) {
                collect(name, &defs, &wgsl);
            }
        }
    }
    (compiled, failures)
}

#[test]
fn every_wesl_shader_compiles_and_validates() {
    let bevy = bevy_shaders();
    assert!(
        bevy.len() > 50,
        "only {} of Bevy's shaders loaded",
        bevy.len()
    );
    let files = app_shader_files();
    assert!(files.len() >= 13, "{} shaders", files.len());
    // Every material shader with entry points has the defs of a real pipeline.
    let variants = pipeline_defs();
    for (name, source) in &files {
        if source.contains("@fragment") {
            assert!(
                variants.iter().any(|(f, _)| f == name),
                "{name} has no pipeline defs in fixtures/shader_defs.txt"
            );
        }
    }
    let (compiled, failures) = compile_all(bevy, &files);
    println!(
        "{} of Bevy's shaders, {} of the app's, {compiled} compilations",
        bevy.len(),
        files.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    assert!(compiled >= 20, "{compiled} compilations");
}

/// The programs that browsers and drivers keep are found by a shader's text, so it must not depend
/// on the run: Safari compiled everything again at each visit when it did (2026-12-25). Hash maps
/// are seeded anew for every map, so two caches in one process differ as two runs do.
#[test]
fn a_shader_has_the_same_text_every_time() {
    let bevy = bevy_shaders();
    let files = app_shader_files();
    let composed = |order: &mut dyn Iterator<Item = &(AssetId<Shader>, Shader)>| {
        let bevy: Vec<_> = order.cloned().collect();
        let mut texts = Vec::new();
        compile_all_collecting(&bevy, &files, Backend::WebGpu, &mut |name, defs, wgsl| {
            texts.push((format!("{name} with {} defs", defs.len()), wgsl.to_string()));
        });
        texts
    };
    let first = composed(&mut bevy.iter());
    // The shaders' files may arrive in any order, too.
    let second = composed(&mut bevy.iter().rev());
    assert!(first.len() >= 20, "{} compilations", first.len());
    assert_eq!(first.len(), second.len());
    let changed: Vec<_> = first
        .iter()
        .zip(&second)
        .filter(|(a, b)| a != b)
        .map(|((name, _), _)| name.as_str())
        .collect();
    assert!(
        changed.is_empty(),
        "{} of {} changed: {changed:?}",
        changed.len(),
        first.len()
    );
}

#[test]
fn every_wesl_shader_compiles_for_webgl() {
    let files = app_shader_files();
    let mut refused = Vec::new();
    let (compiled, failures) = compile_all_collecting(
        bevy_shaders(),
        &files,
        Backend::WebGl2,
        &mut |name, defs, wgsl| {
            if let Err(e) = check_glsl(wgsl) {
                refused.push(format!("{name} with {} defs: {e}", defs.len()));
            }
        },
    );
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    assert!(refused.is_empty(), "{}", refused.join("\n\n"));
    assert!(compiled >= 20, "{compiled} compilations");
}

fn count_block_statements(
    module: &naga::Module,
    block: &naga::Block,
    memo: &mut std::collections::HashMap<naga::Handle<naga::Function>, usize>,
    stack: &mut Vec<naga::Handle<naga::Function>>,
) -> usize {
    let mut total = 0usize;
    for stmt in block.iter() {
        total += 1;
        match stmt {
            naga::Statement::Block(inner) => {
                total += count_block_statements(module, inner, memo, stack);
            }
            naga::Statement::If { accept, reject, .. } => {
                total += count_block_statements(module, accept, memo, stack);
                total += count_block_statements(module, reject, memo, stack);
            }
            naga::Statement::Switch { cases, .. } => {
                for case in cases {
                    total += count_block_statements(module, &case.body, memo, stack);
                }
            }
            naga::Statement::Loop {
                body, continuing, ..
            } => {
                total += count_block_statements(module, body, memo, stack);
                total += count_block_statements(module, continuing, memo, stack);
            }
            naga::Statement::Call { function, .. } => {
                total += count_function_statements(module, *function, memo, stack);
            }
            _ => {}
        }
    }
    total
}

fn count_function_statements(
    module: &naga::Module,
    handle: naga::Handle<naga::Function>,
    memo: &mut std::collections::HashMap<naga::Handle<naga::Function>, usize>,
    stack: &mut Vec<naga::Handle<naga::Function>>,
) -> usize {
    if let Some(&cached) = memo.get(&handle) {
        return cached;
    }
    if stack.contains(&handle) {
        return 0;
    }
    stack.push(handle);
    let count = count_block_statements(module, &module.functions[handle].body, memo, stack);
    stack.pop();
    memo.insert(handle, count);
    count
}

fn inlined_statements(module: &naga::Module, entry_name: &str) -> usize {
    let entry = module
        .entry_points
        .iter()
        .find(|e| e.name == entry_name)
        .unwrap_or_else(|| panic!("missing entry point {entry_name}"));
    let mut memo = std::collections::HashMap::new();
    let mut stack = Vec::new();
    count_block_statements(module, &entry.function.body, &mut memo, &mut stack)
}

fn block_has_direct_continue(block: &naga::Block) -> bool {
    for stmt in block.iter() {
        match stmt {
            naga::Statement::Continue => return true,
            naga::Statement::Block(inner) => {
                if block_has_direct_continue(inner) {
                    return true;
                }
            }
            naga::Statement::If { accept, reject, .. } => {
                if block_has_direct_continue(accept) || block_has_direct_continue(reject) {
                    return true;
                }
            }
            naga::Statement::Switch { cases, .. } => {
                if cases.iter().any(|c| block_has_direct_continue(&c.body)) {
                    return true;
                }
            }
            // A nested loop catches its own `continue`.
            naga::Statement::Loop { .. } => {}
            _ => {}
        }
    }
    false
}

fn block_has_continuing_continue(
    module: &naga::Module,
    block: &naga::Block,
    visited: &mut std::collections::HashSet<naga::Handle<naga::Function>>,
) -> Option<String> {
    for stmt in block.iter() {
        match stmt {
            naga::Statement::Block(inner) => {
                if let Some(name) = block_has_continuing_continue(module, inner, visited) {
                    return Some(name);
                }
            }
            naga::Statement::If { accept, reject, .. } => {
                if let Some(name) = block_has_continuing_continue(module, accept, visited) {
                    return Some(name);
                }
                if let Some(name) = block_has_continuing_continue(module, reject, visited) {
                    return Some(name);
                }
            }
            naga::Statement::Switch { cases, .. } => {
                for case in cases {
                    if let Some(name) = block_has_continuing_continue(module, &case.body, visited) {
                        return Some(name);
                    }
                }
            }
            naga::Statement::Loop {
                body, continuing, ..
            } => {
                if !continuing.is_empty() && block_has_direct_continue(body) {
                    return Some(String::new());
                }
                if let Some(name) = block_has_continuing_continue(module, body, visited) {
                    return Some(name);
                }
                if let Some(name) = block_has_continuing_continue(module, continuing, visited) {
                    return Some(name);
                }
            }
            naga::Statement::Call { function, .. } => {
                if visited.insert(*function)
                    && let Some(found) = block_has_continuing_continue(
                        module,
                        &module.functions[*function].body,
                        visited,
                    )
                {
                    let name = if found.is_empty() {
                        module.functions[*function]
                            .name
                            .clone()
                            .unwrap_or_else(|| format!("{function:?}"))
                    } else {
                        found
                    };
                    return Some(name);
                }
            }
            _ => {}
        }
    }
    None
}

fn has_continuing_continue(module: &naga::Module, entry_name: &str) -> Option<String> {
    let entry = module
        .entry_points
        .iter()
        .find(|e| e.name == entry_name)
        .unwrap_or_else(|| panic!("missing entry point {entry_name}"));
    let mut visited = std::collections::HashSet::new();
    block_has_continuing_continue(module, &entry.function.body, &mut visited).map(|name| {
        if name.is_empty() {
            entry_name.to_string()
        } else {
            name
        }
    })
}

/// Guards `terrain.wesl` against silent inlining growth and `for`+`continue` loops on WebGL2,
/// which triggered Naga's `loop_init` wrapper and Pixel 11 / PowerVR compile hangs (#1570).
/// Post-refactor count is 14,305 (down from 17,945, -20.3%); cap sits ~8% above it.
const MAX_TERRAIN_FRAGMENT_INLINED_STATEMENTS: usize = 15_400;

#[test]
fn terrain_webgl_fragment_stays_within_compile_budget() {
    let files: Vec<(String, String)> = app_shader_files().into_iter().collect();
    let mut checked = false;
    let (_, failures) = compile_all_collecting(
        bevy_shaders(),
        &files,
        Backend::WebGl2,
        &mut |name, _defs, wgsl| {
            if name != "terrain.wesl" {
                return;
            }
            checked = true;
            let module = naga::front::wgsl::parse_str(wgsl)
                .unwrap_or_else(|e| panic!("{}", e.emit_to_string(wgsl)));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::all(),
            )
            .validate(&module)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(wgsl)));
            let stmts = inlined_statements(&module, "fragment");
            let loop_fn = has_continuing_continue(&module, "fragment");
            println!(
                "terrain.wesl WebGL2 fragment: inlined_statements={stmts}, continuing_continue={loop_fn:?}"
            );
            assert!(
                loop_fn.is_none(),
                "for+continue loop reachable from terrain::fragment in {loop_fn:?}"
            );
            assert!(
                stmts <= MAX_TERRAIN_FRAGMENT_INLINED_STATEMENTS,
                "terrain::fragment inlined_statements {stmts} exceeds budget {MAX_TERRAIN_FRAGMENT_INLINED_STATEMENTS}"
            );
        },
    );
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    assert!(checked, "terrain.wesl was not compiled");
}

#[test]
fn continuing_continue_detector_is_not_vacuous() {
    let parse = |wgsl: &str| {
        naga::front::wgsl::parse_str(wgsl).unwrap_or_else(|e| panic!("{}", e.emit_to_string(wgsl)))
    };
    let bad = parse(
        "fn helper(n: u32) -> u32 {
            var sum = 0u;
            for (var i = 0u; i < n; i++) {
                if i == 1u { continue; }
                sum += i;
            }
            return sum;
        }
        @fragment fn fragment() -> @location(0) vec4<f32> {
            return vec4<f32>(f32(helper(4u)));
        }",
    );
    assert_eq!(
        has_continuing_continue(&bad, "fragment").as_deref(),
        Some("helper")
    );

    let good = parse(
        "fn helper(n: u32) -> u32 {
            var sum = 0u;
            var i = 0u;
            while i < n {
                let idx = i;
                i += 1u;
                if idx == 1u { continue; }
                sum += idx;
            }
            return sum;
        }
        @fragment fn fragment() -> @location(0) vec4<f32> {
            return vec4<f32>(f32(helper(4u)));
        }",
    );
    assert_eq!(has_continuing_continue(&good, "fragment"), None);

    let nested = parse(
        "@fragment fn fragment() -> @location(0) vec4<f32> {
            var sum = 0u;
            for (var i = 0u; i < 4u; i++) {
                var j = 0u;
                while j < 4u {
                    j += 1u;
                    if j == 2u { continue; }
                    sum += j;
                }
            }
            return vec4<f32>(f32(sum));
        }",
    );
    assert_eq!(has_continuing_continue(&nested, "fragment"), None);
}

/// The bindings (100 on: the material's own, past `StandardMaterial`'s) that a composed shader's
/// entry points read.
fn own_bindings_read(wgsl: &str) -> BTreeSet<u32> {
    let module = naga::front::wgsl::parse_str(wgsl).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .unwrap();
    let read = |handle: naga::Handle<naga::GlobalVariable>| {
        (0..module.entry_points.len()).any(|i| !info.get_entry_point(i)[handle].is_empty())
    };
    module
        .global_variables
        .iter()
        .filter(|(handle, _)| read(*handle))
        .filter_map(|(_, v)| Some(v.binding.as_ref()?.binding))
        .filter(|&n| n >= 100)
        .collect()
}

/// A shader that reads a binding its material leaves out makes no pipeline, and the game stops:
/// the boulders' did once their water read the ground's records (2027-01-01).
#[test]
fn a_shader_reads_only_what_its_material_binds() {
    // The shaders that import the terrain's, and the materials that draw with them.
    let materials = [
        (
            "scatter.wesl",
            include_str!("../../timefly_materials/src/scatter.rs"),
        ),
        (
            "water.wesl",
            include_str!("../../timefly_materials/src/water.rs"),
        ),
        (
            "plants.wesl",
            include_str!("../../timefly_materials/src/plants.rs"),
        ),
        (
            "terrain.wesl",
            include_str!("../../timefly_materials/src/terrain.rs"),
        ),
    ];
    for (backend, kinds) in [
        (
            Backend::WebGpu,
            &["uniform(", "storage(", "texture(", "sampler("][..],
        ),
        (
            Backend::WebGl2,
            &[
                "(table_tex ",
                "(table_ubo ",
                "(uniform ",
                "(tex ",
                "(sampler ",
            ],
        ),
    ] {
        let mut checked = BTreeSet::new();
        compile_all_collecting(
            bevy_shaders(),
            &app_shader_files(),
            backend,
            &mut |name, defs, wgsl| {
                let Some((_, source)) = materials.iter().find(|(shader, _)| *shader == name) else {
                    return;
                };
                let bound: BTreeSet<u32> = kinds
                    .iter()
                    .flat_map(|kind| source.split(kind).skip(1))
                    .filter_map(|rest| rest.trim_start().get(..3)?.parse().ok())
                    .collect();
                let read = own_bindings_read(wgsl);
                let missing: Vec<_> = read.difference(&bound).collect();
                let defs = defs.len();
                assert!(
                    missing.is_empty(),
                    "{name} with {defs} defs: {missing:?} unbound"
                );
                if !read.is_empty() {
                    checked.insert(name.to_string());
                }
            },
        );
        assert_eq!(checked.len(), materials.len(), "{checked:?}");
    }
}

/// What naga writes and a browser then refuses: the `select` the ground's noise had (2026-12-25).
#[test]
fn a_select_between_vectors_of_bools_fails_the_webgl_check() {
    let pick = |ty: &str| {
        format!(
            "@fragment fn f(@location(0) v: vec4<f32>) -> @location(0) vec4<f32> {{
                let a = v > vec4(0.0);
                let picked = select({ty}(v), {ty}(v.wzyx), a);
                return vec4<f32>(picked);
            }}"
        )
    };
    assert_eq!(check_glsl(&pick("vec4<f32>")), Ok(()));
    let refused = check_glsl(&pick("vec4<bool>")).unwrap_err();
    assert!(refused.contains("vectors of bools"), "{refused}");
}

/// The check is not vacuous: a parameter named with a WGSL reserved word (`patch`), a type
/// error and a call to a function that doesn't exist each fail it.
#[test]
fn a_broken_shader_fails_the_compile_check() {
    let bevy = bevy_shaders();
    let files = app_shader_files();
    let water = &files.iter().find(|(f, _)| f == "water.wesl").unwrap().1;
    let scatter = &files.iter().find(|(f, _)| f == "scatter.wesl").unwrap().1;
    let breaks: [(&str, &String, &str, &str); 3] = [
        (
            "water.wesl",
            water,
            "    crests: f32,\n    streak: f32,",
            "    patch: f32,\n    streak: f32,",
        ),
        (
            "scatter.wesl",
            scatter,
            "    let reach = max(wake * breathe, 1e-3);",
            "    let reach = max(wake * breathe, 1u);",
        ),
        (
            "water.wesl",
            water,
            "    let crests = crest_patch(xz);",
            "    let crests = crest_patchy(xz);",
        ),
    ];
    for (name, source, from, to) in breaks {
        assert_eq!(source.matches(from).count(), 1, "{from}");
        let broken: Vec<(String, String)> = files
            .iter()
            .map(|(f, s)| {
                if f == name {
                    (f.clone(), s.replace(from, to))
                } else {
                    (f.clone(), s.clone())
                }
            })
            .collect();
        let (_, failures) = compile_all(bevy, &broken);
        println!(
            "{to}\n  -> {}",
            failures
                .first()
                .map_or("", |f| f.as_str())
                .lines()
                .take(4)
                .collect::<Vec<_>>()
                .join("\n     ")
        );
        assert!(
            failures.iter().any(|f| f.starts_with(name)),
            "{to}: no failure"
        );
    }
}

/// The plants' shader (M4 Task 7) is checked with the pipelines it really has: the plants'
/// vertex layout (UVs and colours), Bevy's LOD crossfade (`VISIBILITY_RANGE_DITHER`, every plant
/// pool's range is dithered), both surfaces, the opaque trunks and the alpha-masked foliage
/// (`MAY_DISCARD`), and since M4 Task 13c the region camera's depth prepass: both surfaces'
/// prepass pipelines (`PREPASS_PIPELINE`), and foliage's main pass, whose fragment stage tests
/// the prepass's depth without discarding (`PLANT_PREPASSED`, no `MAY_DISCARD`).
#[test]
fn the_plant_shader_has_variant_lines() {
    let has = |defs: &[ShaderDefVal], name: &str| {
        defs.iter()
            .any(|d| matches!(d, ShaderDefVal::Bool(n, true) if n == name))
    };
    let plants: Vec<Vec<ShaderDefVal>> = pipeline_defs()
        .into_iter()
        .filter(|(f, _)| f == "plants.wesl")
        .map(|(_, d)| d)
        .collect();
    let (crowds, plants): (Vec<_>, Vec<_>) =
        plants.into_iter().partition(|d| has(d, "PLANT_CROWD"));
    let fading = crowds.iter().filter(|d| has(d, "VISIBILITY_RANGE_DITHER"));
    let fading = fading.count();
    assert_eq!(
        (crowds.len(), fading),
        (10, 5),
        "each as with a depth prepass"
    );
    assert!(
        !plants.is_empty(),
        "no plants.wesl lines in fixtures/shader_defs.txt"
    );
    for defs in &plants {
        for name in [
            "VISIBILITY_RANGE_DITHER",
            "VERTEX_UVS",
            "VERTEX_UVS_A",
            "VERTEX_COLORS",
        ] {
            assert!(
                has(defs, name),
                "a plants.wesl variant without {name}: {defs:?}"
            );
        }
    }
    let (depth, single): (Vec<_>, Vec<_>) = plants.iter().partition(|d| has(d, "DEPTH_PREPASS"));
    assert_eq!(single.len(), 2);
    assert!(
        single
            .iter()
            .all(|d| !has(d, "PLANT_PREPASSED") && !has(d, "PREPASS_PIPELINE"))
    );
    let (prepass, main): (Vec<_>, Vec<_>) =
        depth.into_iter().partition(|d| has(d, "PREPASS_PIPELINE"));
    let count =
        |set: &[&Vec<ShaderDefVal>], name: &str| set.iter().filter(|d| has(d, name)).count();
    assert_eq!(
        (prepass.len(), count(&prepass, "MAY_DISCARD")),
        (2, 1),
        "a foliage and a trunk prepass variant"
    );
    assert_eq!(
        main.len(),
        3,
        "the trunks', foliage's vertex and fragment stages"
    );
    assert_eq!(count(&main, "MAY_DISCARD"), 1, "foliage's vertex stage");
    assert_eq!(
        count(&main, "PLANT_PREPASSED"),
        1,
        "foliage's fragment stage"
    );
    assert!(
        main.iter()
            .all(|d| !(has(d, "PLANT_PREPASSED") && has(d, "MAY_DISCARD")))
    );
}

/// The drawn ground is checked with both of its main-pass pipelines: the one that cuts holes, and
/// the one for ground without any (`SOLID_GROUND`), which must not be able to discard at all: a
/// discard anywhere in it, in Bevy's code too, would cost what the variant is there to save.
#[test]
fn solid_ground_compiles_without_a_discard() {
    let files = app_shader_files();
    let mut discards = Vec::new();
    let (_, failures) = compile_all_collecting(
        bevy_shaders(),
        &files,
        Backend::WebGpu,
        &mut |name, defs, wgsl| {
            if name == "ground.wesl" {
                let solid = defs
                    .iter()
                    .any(|d| matches!(d, ShaderDefVal::Bool(n, true) if n == "SOLID_GROUND"));
                discards.push((solid, wgsl.contains("discard")));
            }
        },
    );
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    discards.sort_unstable();
    assert_eq!(discards, [(false, true), (true, false)]);
}

/// The scatter shader is checked with the field boulders' pipeline too (M4 Task 10): their
/// pools' ranges are dithered, so one `scatter.wesl` variant compiles `VISIBILITY_RANGE_DITHER`,
/// beside the rapids' boulders' (opaque) and the collars' (`MAY_DISCARD`), which do not.
#[test]
fn the_scatter_shader_has_a_dithered_variant_line() {
    let has = |defs: &[ShaderDefVal], name: &str| {
        defs.iter()
            .any(|d| matches!(d, ShaderDefVal::Bool(n, true) if n == name))
    };
    let scatter: Vec<Vec<ShaderDefVal>> = pipeline_defs()
        .into_iter()
        .filter(|(f, _)| f == "scatter.wesl")
        .map(|(_, d)| d)
        .collect();
    let dithered = scatter
        .iter()
        .filter(|d| has(d, "VISIBILITY_RANGE_DITHER"))
        .count();
    assert_eq!(
        (dithered, scatter.len() - dithered),
        (1, 2),
        "one field boulder variant, and the rapids' boulders' and the collars'"
    );
}

/// The dragonfly's shader (M4 Task 12) is checked with the pipelines the fly really has: its
/// mesh carries UVs for the wings' veins (`VERTEX_UVS_A`) beside its colours and normals, in the
/// region's view and the globe's, and both variants compile and validate.
#[test]
fn the_dragonfly_shader_compiles() {
    let has = |defs: &[ShaderDefVal], name: &str| {
        defs.iter()
            .any(|d| matches!(d, ShaderDefVal::Bool(n, true) if n == name))
    };
    let fly: Vec<Vec<ShaderDefVal>> = pipeline_defs()
        .into_iter()
        .filter(|(f, _)| f == "dragonfly.wesl")
        .map(|(_, d)| d)
        .collect();
    assert!(
        fly.len() >= 2,
        "{} dragonfly.wesl lines in fixtures/shader_defs.txt",
        fly.len()
    );
    for defs in &fly {
        for name in [
            "VERTEX_UVS",
            "VERTEX_UVS_A",
            "VERTEX_COLORS",
            "VERTEX_NORMALS",
        ] {
            assert!(
                has(defs, name),
                "a dragonfly.wesl variant without {name}: {defs:?}"
            );
        }
    }
    let bevy = bevy_shaders();
    let files: Vec<(String, String)> = app_shader_files()
        .into_iter()
        .filter(|(f, _)| f == "dragonfly.wesl")
        .collect();
    assert_eq!(files.len(), 1);
    let (compiled, failures) = compile_all(bevy, &files);
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    assert_eq!(compiled, fly.len());
}

/// Chrome's WebGPU (Tint) refuses an f32 literal beyond `f32::MAX`, which naga rounds, so the
/// native tests passed while the web build rendered black (`RIVER_FLOOR_NONE = 3.40282347e38`).
/// Every shader source is scanned (the composed WGSL is checked in `validate` as well).
#[test]
fn no_shader_has_a_float_literal_beyond_f32_max() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/shaders");
    let mut bad = Vec::new();
    let mut scanned = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if !path.extension().is_some_and(|e| e == "wesl" || e == "wgsl") {
            continue;
        }
        scanned += 1;
        let text = std::fs::read_to_string(&path).unwrap();
        for (line, lit) in float_literals_over_f32_max(&text) {
            bad.push(format!("{}:{line}: {lit}", path.display()));
        }
    }
    assert!(scanned >= 13, "{scanned} shaders scanned");
    assert!(
        bad.is_empty(),
        "literals beyond f32::MAX:\n{}",
        bad.join("\n")
    );
}

/// The scanner itself: it finds a rounded `f32::MAX`, exponent forms and negatives, and ignores
/// `f32::MAX` exactly, comments, identifiers and hex.
#[test]
fn the_f32_max_literal_scanner_is_not_vacuous() {
    let big = "const A: f32 = 3.40282347e38;\nlet b = -1e39;\nlet c = 4e38f;";
    let hits = float_literals_over_f32_max(big);
    assert_eq!(hits.iter().map(|h| h.0).collect::<Vec<_>>(), [1, 2, 3]);
    let fine = "const A: f32 = 3.4028234663852886e38; // 9e99\n/* 1e50\n */ let x1e50 = 0x1e50; let y = 1e-45 + 12;";
    assert_eq!(float_literals_over_f32_max(fine), []);
    assert_eq!(
        float_literals_over_f32_max("let z = 1e50;"),
        [(1, "1e50".into())]
    );
}

/// Writes the composed WGSL of every variant `every_wesl_shader_compiles_and_validates`
/// compiles to `$TIMEFLY_WGSL_DUMP_DIR`, for pasting into a browser's WebGPU compiler: one
/// `<shader>-<n>.wgsl` per variant (each the whole module the pipeline hands the driver, with
/// Bevy's imports resolved and the variant's defs applied: vertex and fragment entry points
/// together), and an `index.json` of file names, shader paths and defs.
/// `TIMEFLY_WGSL_DUMP_DIR=<dir> cargo test -p timefly --test shader_compile dump_composed_wgsl -- --ignored`
#[test]
#[ignore = "writes files: set TIMEFLY_WGSL_DUMP_DIR"]
fn dump_composed_wgsl() {
    let Some(dir) = std::env::var_os("TIMEFLY_WGSL_DUMP_DIR") else {
        println!("TIMEFLY_WGSL_DUMP_DIR is not set: nothing dumped");
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let bevy = bevy_shaders();
    let files = app_shader_files();
    let mut dumped: Vec<(String, String, Vec<String>)> = Vec::new();
    let mut count_by_shader = std::collections::BTreeMap::<String, usize>::new();
    let (_, failures) =
        compile_all_collecting(bevy, &files, Backend::WebGpu, &mut |name, defs, wgsl| {
            let stem = name.trim_end_matches(".wesl");
            let n = count_by_shader.entry(stem.to_string()).or_insert(0);
            let file = format!("{stem}-{n}.wgsl");
            *n += 1;
            std::fs::write(dir.join(&file), wgsl).unwrap();
            let defs = defs.iter().map(|d| format!("{d:?}")).collect();
            dumped.push((file, format!("assets/shaders/{name}"), defs));
        });
    let json_str = |s: &str| format!("{s:?}");
    let entries: Vec<String> = dumped
        .iter()
        .map(|(file, shader, defs)| {
            let defs: Vec<String> = defs.iter().map(|d| json_str(d)).collect();
            format!(
                "  {{\"file\": {}, \"shader\": {}, \"defs\": [{}]}}",
                json_str(file),
                json_str(shader),
                defs.join(", ")
            )
        })
        .collect();
    std::fs::write(
        dir.join("index.json"),
        format!("[\n{}\n]\n", entries.join(",\n")),
    )
    .unwrap();
    println!("{} variants dumped to {}", dumped.len(), dir.display());
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    assert!(!dumped.is_empty());
}

#[test]
fn settlement_simple_strips_heavy_facades_and_discard() {
    let files: Vec<(String, String)> = app_shader_files()
        .into_iter()
        .filter(|(f, _)| {
            matches!(
                f.as_str(),
                "settlement.wesl" | "daylight.wesl" | "growth.wesl" | "noise.wesl"
            )
        })
        .collect();
    let mut simple_count = 0usize;
    let mut crowd_simple = 0usize;
    let mut glsl_errors = Vec::new();
    let (_, failures) = compile_all_collecting(
        bevy_shaders(),
        &files,
        Backend::WebGl2,
        &mut |name, defs, wgsl| {
            if name != "settlement.wesl" {
                return;
            }
            let simple = defs
                .iter()
                .any(|d| matches!(d, ShaderDefVal::Bool(n, true) if n == "SETTLEMENT_SIMPLE"));
            if !simple {
                return;
            }
            simple_count += 1;
            if let Err(e) = check_glsl(wgsl) {
                glsl_errors.push(format!("simple settlement GLSL error: {e}"));
            }
            for forbidden in [
                "discard",
                "filtered_band",
                "brownstone",
                "fn ivy(",
                "BRICK_HUES",
            ] {
                assert!(
                    !wgsl.contains(forbidden),
                    "SETTLEMENT_SIMPLE variant unexpectedly kept {forbidden}"
                );
            }
            assert!(
                wgsl.contains("street_block_vertex"),
                "SETTLEMENT_SIMPLE should retain street_block_vertex for frame-cost labeling"
            );
            if defs
                .iter()
                .any(|d| matches!(d, ShaderDefVal::Bool(n, true) if n == "SETTLEMENT_CROWD"))
            {
                crowd_simple += 1;
                assert!(wgsl.contains("inst_world_from_local"));
            }
        },
    );
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
    assert!(glsl_errors.is_empty(), "{}", glsl_errors.join("\n\n"));
    assert_eq!(
        simple_count, 3,
        "full, block, and block+crowd simple variants"
    );
    assert_eq!(crowd_simple, 1);
}
