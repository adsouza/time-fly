use super::noise::NOISE;
use super::*;

const WATER: &str = include_str!("../../assets/shaders/water.wesl");
pub(super) const SCATTER: &str = include_str!("../../assets/shaders/scatter.wesl");

// Use the same WESL parser as Bevy. Take the original bytes, including nested blocks,
// without depending on line breaks, comments or indentation. Of a declaration with a variant for
// WebGL2, the shaders have the other first.
fn declaration(src: &str, name: &str, kind: DeclKind) -> String {
    use wgsl_parse::syntax::{GlobalDeclaration, TranslationUnit};
    let module = src.parse::<TranslationUnit>().expect("parse shader");
    let decl = module
        .global_declarations
        .iter()
        .flat_map(|decl| match decl.node() {
            GlobalDeclaration::Compound(block) => block.body.iter().collect(),
            _ => vec![decl],
        })
        .find(|decl| match decl.node() {
            GlobalDeclaration::Function(f) => kind == DeclKind::Function && *f.ident.name() == name,
            GlobalDeclaration::Declaration(d) => kind == DeclKind::Const && *d.ident.name() == name,
            GlobalDeclaration::Struct(s) => kind == DeclKind::Struct && *s.ident.name() == name,
            _ => false,
        })
        .unwrap_or_else(|| panic!("missing shader declaration {name}"));
    let text = &src[decl.span().range()];
    match text.strip_prefix("@if(") {
        Some(conditional) => conditional.split_once(")\n").expect("a condition").1,
        None => text,
    }
    .to_owned()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DeclKind {
    Function,
    Const,
    Struct,
}

pub(super) fn wesl_fn(src: &str, name: &str) -> String {
    declaration(src, name, DeclKind::Function)
}

pub(super) fn wesl_const(src: &str, name: &str) -> String {
    declaration(src, name, DeclKind::Const)
}

pub(super) fn wesl_struct(src: &str, name: &str) -> String {
    declaration(src, name, DeclKind::Struct)
}

#[test]
fn extraction_ignores_layout_and_commented_out_code() {
    let src = "// fn wave() {}\nconst\n G : f32 =\n 0.5; fn wave () { if true { } }";
    assert_eq!(wesl_const(src, "G"), "const\n G : f32 =\n 0.5;");
    assert_eq!(wesl_fn(src, "wave"), "fn wave () { if true { } }");
}

const WHITE_WATER_ENTRY: &str = r#"
const TAU: f32 = 6.2831855;
@group(0) @binding(0) var<storage, read> queries: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if (n >= arrayLength(&out)) {
        return;
    }
    // (x, z) region metres, made on the CPU (a fused multiply-add here would move them by an
    // ulp of 151 km, 1.6 cm), then two unit values; the time and the seed come from them.
    let q = queries[n];
    let xz = q.xy;
    let p = vec2<f32>(8.0 * q.z - 4.0, 10.0 * q.w - 2.0);
    let t = 3.0 + 7.0 * q.w;
    let seed = u32(q.w * 255.0);
    let dir = normalize(vec2<f32>(cos(q.z * 6.0), sin(q.z * 6.0)));
    let lambda = 6.0 + 17.0 * q.w;
    let crests = crest_patch(xz);
    let crest = standing_waves(xz, dir, lambda, crest_warp(xz)).x;
    let flicker = crest_flicker(xz, t);
    let pulses = collar_pulses(t, seed);
    out[n] = vec4<f32>(
        collar_shape(p, q.z, 16.0 * q.w, pulses.x, pulses.y, pulses.z) * wake_lace(p, q.z, 16.0 * q.w, q.z - 0.5),
        white_water_foam(1.0, crest, crests, q.z - 0.5, flicker, q.w),
        collar_foam(p * 3.0, 6.0 * q.z, t, seed),
        flicker,
    );
}
"#;

/// Fix rounds 4 and 5: the white water's functions as the shipped shaders write them (cut from
/// `scatter.wesl` and `water.wesl`, with `noise.wesl`) agree with their Rust mirrors on the GPU,
/// at times from 3 to 10 s: the collars' pulsed shape and their flowing foam, the crests' warped
/// standing waves, patches and flicker, and the foam weight.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_white_water_matches_rust() {
    use bevy::math::Vec2;
    use timefly::boulders::{collar_foam, collar_pulses, collar_shape, wake_lace};
    use timefly::water::{
        crest_flicker, crest_patch, crest_warp, standing_waves, white_water_foam,
    };
    let mut src = String::from(NOISE);
    for c in [
        "STANDING_WAVE_CELL_M",
        "FOAM_CREST_BAND",
        "FOAM_MEAN",
        "CREST_WARP",
        "CREST_NOISE_M",
        "CREST_PATCH_BAND",
        "CREST_FLICKER_M",
        "CREST_FLICKER_RATE",
        "CREST_FLICKER_PERIOD_S",
    ] {
        src += &format!("{}\n", wesl_const(WATER, c));
    }
    for f in [
        "brush",
        "brush_z0",
        "standing_waves",
        "crest_warp",
        "crest_patch",
        "crest_flicker",
        "white_water_foam",
    ] {
        src += &format!("{}\n", wesl_fn(WATER, f));
    }
    for f in [
        "foam_noise",
        "collar_shape",
        "wake_lace",
        "collar_pulses",
        "foam_layer",
        "collar_foam",
    ] {
        src += &format!("{}\n", wesl_fn(SCATTER, f));
    }
    src += WHITE_WATER_ENTRY;
    let mut rng = SplitMix(0xC011A5);
    let queries: Vec<[f32; 4]> = (0..16_384)
        .map(|_| {
            [
                151_234.0 + 60.0 * rng.unit(),
                -87_321.0 + 60.0 * rng.unit(),
                rng.unit(),
                rng.unit(),
            ]
        })
        .collect();

    let got = evaluate(src, &queries);
    let (mut diffs, mut shaped, mut foamed) = ([(); 4].map(|_| Vec::new()), 0, 0);
    for (q, g) in queries.iter().zip(&got) {
        let xz = Vec2::new(q[0], q[1]);
        let p = Vec2::new(8.0 * q[2] - 4.0, 10.0 * q[3] - 2.0);
        let t = 3.0 + 7.0 * q[3];
        let seed = (q[3] * 255.0) as u32;
        let a = q[2] * 6.0;
        let dir = Vec2::new(a.cos(), a.sin()).normalize();
        let lambda = 6.0 + 17.0 * q[3];
        let crests = crest_patch(xz);
        let crest = standing_waves(xz, dir, lambda, crest_warp(xz)).x;
        let flicker = crest_flicker(xz, t);
        let want = [
            collar_shape(p, q[2], 16.0 * q[3], collar_pulses(t, seed))
                * wake_lace(p, q[2], 16.0 * q[3], q[2] - 0.5),
            white_water_foam(1.0, crest, crests, q[2] - 0.5, flicker, q[3]),
            collar_foam(p * 3.0, 6.0 * q[2], t, seed),
            flicker,
        ];
        shaped += usize::from(want[0] > 0.5);
        foamed += usize::from(want[1] > 0.5);
        for (d, (got, want)) in diffs.iter_mut().zip(g.iter().zip(&want)) {
            d.push((got - want).abs());
        }
    }
    // The shape (its pulses run through sin) and the collar foam (small coordinates): a few
    // ulps. The noise itself agrees to 1e-6 (`wesl_noise_matches_golden`), but `brush` divides
    // region metres by its cell (thousands of cells out here), and WGSL's division may be 2.5
    // ulps off; the waves' phase runs through sin on hashed offsets; the foam's smoothsteps
    // steepen both. So the worst and the 99th percentile are bounded separately.
    let mut worst = [0.0f32; 4];
    for (k, (max, p99)) in [(2e-3f32, 2e-4f32), (0.1, 1e-2), (2e-3, 2e-4), (3e-2, 5e-3)]
        .into_iter()
        .enumerate()
    {
        let d = &mut diffs[k];
        d.sort_by(f32::total_cmp);
        worst[k] = d[d.len() - 1];
        let q99 = d[d.len() * 99 / 100];
        assert!(
            worst[k] <= max && q99 <= p99,
            "output {k}: worst {}, p99 {q99}",
            worst[k]
        );
    }
    println!("worst differences {worst:?}; {shaped} in a collar, {foamed} foamed");
    assert!(
        shaped > 600 && foamed > 15,
        "{shaped} shaped, {foamed} foamed"
    );
}

pub(super) fn evaluate(src: String, queries: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let (device, queue) = gpu();
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("water parity"),
        source: wgpu::ShaderSource::Wgsl(src.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("water parity"),
        layout: None,
        module: &module,
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let query_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("queries"),
        contents: bytemuck::cast_slice(queries),
        usage: wgpu::BufferUsages::STORAGE,
    });
    let bytes = (queries.len() * 16) as u64;
    let out_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("out"),
        size: bytes,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: query_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: out_buf.as_entire_binding(),
            },
        ],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(queries.len().div_ceil(64) as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out_buf, 0, &read_buf, 0, bytes);
    queue.submit([encoder.finish()]);
    read_buf
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("poll");
    bytemuck::cast_slice(&read_buf.slice(..).get_mapped_range().expect("mapped range")).to_vec()
}

#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_shallows_match_rust() {
    use timefly::water::{FLOW_PERIOD_S, flow_phase_weights, octave_weight, water_sheen};
    use timefly_core::terrain::swash::{swash_amplitude_m, swash_reach_factor};
    use timefly_worldgen::generate::rivers::rapid_from_speed;

    const WAVES: &str = include_str!("../../assets/shaders/waves.wesl");
    let mut src = format!(
        "struct Look {{ flow: vec4<f32> }}\nconst look = Look(vec4<f32>({FLOW_PERIOD_S:?}));\n"
    );
    for (shader, names) in [
        (
            WATER,
            &[
                "WATER_SHEEN_MIN",
                "WATER_SHEEN_DEPTH_M",
                "RAPID_SPEED_BASE_MPS",
                "RAPID_SPEED_GAIN_MPS",
            ][..],
        ),
        (WAVES, &["SWASH_REACH_M", "SWASH_MAX_AMPLITUDE_M"][..]),
    ] {
        for name in names {
            src += &wesl_const(shader, name);
        }
    }
    for name in [
        "water_sheen",
        "rapid_from_speed",
        "octave_weight",
        "flow_phase_weights",
    ] {
        src += &wesl_fn(WATER, name);
    }
    for name in ["swash_amplitude_m", "swash_reach_factor"] {
        src += &wesl_fn(WAVES, name);
    }
    src += r#"
@group(0) @binding(0) var<storage, read> queries: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;
@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if i >= arrayLength(&out) { return; }
    let q = queries[i];
    if q.w == 0.0 {
        out[i] = vec4<f32>(water_sheen(q.x, q.y), octave_weight(q.y, 1.0),
            flow_phase_weights(q.x, q.y));
    } else {
        let a = swash_amplitude_m(q.z);
        out[i] = vec4<f32>(a, swash_reach_factor(q.x, q.y - 0.5, a),
            rapid_from_speed(8.0 * q.y), 0.0);
    }
}
"#;
    let mut queries = Vec::new();
    for i in 0..=128 {
        let t = i as f32 / 128.0;
        for depth in [-0.2, 0.0, t, 2.0] {
            queries.push([depth, t, 0.04 * t, 0.0]);
            queries.push([depth, t, 0.04 * t, 1.0]);
        }
    }
    let compare = |source| {
        let outputs = evaluate(source, &queries);
        queries
            .iter()
            .zip(outputs)
            .all(|(&[depth, t, slope, kind], got)| {
                let [p, q] = flow_phase_weights(depth, t);
                let a = swash_amplitude_m(slope);
                let want = if kind == 0.0 {
                    [water_sheen(depth, t), octave_weight(t, 1.0), p, q]
                } else {
                    [
                        a,
                        swash_reach_factor(depth, t - 0.5, a),
                        rapid_from_speed(8.0 * t),
                        0.0,
                    ]
                };
                got.into_iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-5)
            })
    };
    // A line break at each declaration is immaterial. Halving the sheen must fail.
    assert!(compare(src.replace(';', ";\n")));
    let original = wesl_const(WATER, "WATER_SHEEN_MIN");
    let changed = format!(
        "const WATER_SHEEN_MIN: f32 = {:?};",
        timefly::water::WATER_SHEEN_MIN * 0.5
    );
    assert!(!compare(src.replace(&original, &changed)));
}

const STREAM_ENTRY: &str = r#"
@group(0) @binding(0) var<storage, read> queries: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let n = id.x;
    if n >= arrayLength(&out) { return; }
    let q = queries[n];
    let o = vec2<f32>(-81234.5, 40321.25);
    let flow = vec2<f32>(3.0 * q.z, 1.0 - q.z);
    let t = 3.0 + 7.0 * q.w;
    if n % 3u == 0u {
        // The height and its slope.
        let c = stream_chop(q.xy, o, flow, t, q.z, vec3<f32>(1.0, 1.0, q.w));
        out[n] = vec4<f32>(c, riffle_at(q.xy + o));
    } else if n % 3u == 1u {
        let lace = stream_froth(q.xy, o, flow, t, q.z, vec2<f32>(1.0, q.w)).x;
        let spatter = splash_spatter(q.xy / 40.0, n % 1024u, 0.2 * q.z);
        out[n] = vec4<f32>(lace, froth_cover(q.w, 0.5 * q.z), spatter, 0.0);
    } else {
        let cell = vec2<i32>(floor(q.xy + o));
        out[n] = vec4<f32>(stream_life(2.0 * q.z, 100.0 * q.w), splash_unit(cell, 439u),
            splash_rise(6.0 * q.z, q.w), splash_path(vec3<f32>(q.z, 2.0, 0.0), 0.3 * q.w).y);
    }
}
"#;

/// The streams' chop, froth, riffles, liveliness and splashes as `stream.wesl` writes them agree with
/// their Rust mirrors, and the slope the chop returns is its height's own.
#[test]
#[ignore = "needs a GPU adapter; run with --ignored"]
fn wesl_streams_match_rust() {
    use bevy::math::{IVec2, Vec2, Vec3};
    use timefly::water::stream::{
        froth_cover, riffle_at, splash_path, splash_rise, splash_spatter, splash_unit, stream_chop,
        stream_froth, stream_life,
    };
    const STREAM: &str = include_str!("../../assets/shaders/stream.wesl");
    let functions = STREAM.split_once("hash2};").expect("the import").1;
    let src = format!("{NOISE}\n{functions}\n{STREAM_ENTRY}");
    let mut rng = SplitMix(0x5B1A54);
    let queries: Vec<[f32; 4]> = (0..16_384)
        .map(|_| {
            [
                80.0 * rng.unit() - 40.0,
                80.0 * rng.unit() - 40.0,
                rng.unit(),
                rng.unit(),
            ]
        })
        .collect();
    let o = Vec2::new(-81_234.5, 40_321.25);
    let mut worst = [0.0f32; 4];
    for (n, (q, got)) in queries.iter().zip(evaluate(src, &queries)).enumerate() {
        let p = Vec2::new(q[0], q[1]);
        let flow = Vec2::new(3.0 * q[2], 1.0 - q[2]);
        let t = 3.0 + 7.0 * q[3];
        let chop = |p: Vec2| stream_chop(p, o, flow, t, q[2], [1.0, 1.0, q[3]]);
        let (want, tolerance) = if n % 3 == 0 {
            let e = 0.01;
            let slope = |d: Vec2| (chop(p + d * e) - chop(p - d * e)) / (2.0 * e);
            (
                [chop(p), slope(Vec2::X), slope(Vec2::Y), riffle_at(p + o)],
                [1e-4, 6e-3, 6e-3, 5e-3],
            )
        } else if n % 3 == 1 {
            let lace = stream_froth(p, o, flow, t, q[2], [1.0, q[3]]);
            let spatter = splash_spatter(p / 40.0, n as u32 % 1024, 0.2 * q[2]);
            (
                [lace, froth_cover(q[3], 0.5 * q[2]), spatter, 0.0],
                [2e-3, 1e-5, 2e-4, 0.0],
            )
        } else {
            let cell: IVec2 = (p + o).floor().as_ivec2();
            (
                [
                    stream_life(2.0 * q[2], 100.0 * q[3]),
                    splash_unit(cell, 439),
                    splash_rise(6.0 * q[2], q[3]),
                    splash_path(Vec3::new(q[2], 2.0, 0.0), 0.3 * q[3]).y,
                ],
                [1e-5, 1e-6, 1e-5, 1e-5],
            )
        };
        for k in 0..4 {
            let d = (got[k] - want[k]).abs();
            worst[k] = worst[k].max(d);
            assert!(
                d <= tolerance[k],
                "query {n} output {k}: {} vs {}",
                got[k],
                want[k]
            );
        }
    }
    println!("worst differences {worst:?}");
}
