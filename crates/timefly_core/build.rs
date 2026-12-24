//! Pin the external data tables for every target. The shell loads them before play
//! and the core checks the entire set against these sizes and SHA-256 digests. Those of the
//! tables kept in Time Fly Data come from `data/tables/packs.json`. Also embeds the
//! skyline plans and the present-day building survey's windows. (The generation digest is `timefly_worldgen`'s build script.)

#[path = "src/sha256.rs"]
#[allow(dead_code)]
mod sha256;

use std::fmt::Write as _;
use std::path::Path;

/// Embed exactly the plans, era snapshots and footprint surveys in the skyline manifest.
fn skyline_assets(data: &Path, out: &Path) {
    let culture = data.join("culture");
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(culture.join("skylines.json")).unwrap()).unwrap();
    let mut code = String::from("fn baked(id: &str) -> &'static str { match id {\n");
    for group in ["skylines", "surveys"] {
        for plan in manifest[group].as_array().expect("skyline manifest group") {
            let id = plan["id"].as_str().expect("skyline id");
            let eras = plan["eras"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|era| format!("{id}-{}", era["year"].as_i64().expect("era year")));
            for key in std::iter::once(id.to_string()).chain(eras) {
                let path = culture.join("skylines").join(format!("{key}.json"));
                writeln!(code, "{key:?} => include_str!({path:?}),").unwrap();
            }
        }
    }
    code.push_str("_ => panic!(\"unknown skyline {id}\"), } }");
    std::fs::write(out.join("skylines.rs"), code).unwrap();
}

/// Writes the present-day building survey's windows as `tools/bakers/bake_metro_buildings.py`
/// lays them (its `windows`): west, south, east and north edge, each a little-endian `i32` of
/// ten-millionths of a degree.
fn survey_windows(data: &Path, out: &Path) {
    /// The baker's half-width of a metro's windows, and its length of a degree (m).
    const METRO_HALF_M: f64 = 2_500.0;
    const DEGREE_M: f64 = std::f64::consts::PI * 6_371_000.0 / 180.0;
    let read = |path: &Path| -> serde_json::Value {
        println!("cargo::rerun-if-changed={}", path.display());
        let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    let mut windows = Vec::new();
    let mut add = |centre: &serde_json::Value, half_m: f64| {
        let [lat, lon] = [0, 1].map(|i| centre[i].as_f64().expect("a window's centre"));
        let dy = half_m / DEGREE_M;
        let dx = dy / lat.to_radians().cos();
        for edge in [lon - dx, lat - dy, lon + dx, lat + dy] {
            windows.extend(((edge * 1e7).round() as i32).to_le_bytes());
        }
    };
    let metros = data.join("../docs/testing/metros");
    let approaches = read(&metros.join("approaches.json"));
    let london = read(&metros.join("atlas/historical/london-approach.json"));
    for metro in approaches
        .as_array()
        .expect("metros")
        .iter()
        .chain([&london])
    {
        for centre in metro["centres"].as_array().expect("a metro's centres") {
            for probe in ["target", "core", "eye"] {
                add(&centre[probe], METRO_HALF_M);
            }
        }
    }
    let tables = data.join("buildings/modern");
    println!("cargo::rerun-if-changed={}", tables.display());
    let mut paths: Vec<_> = std::fs::read_dir(&tables)
        .expect("data/buildings/modern")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        // The packs' own index and audit list no windows.
        .filter(|path| !path.ends_with("index.json") && !path.ends_with("audit.json"))
        .collect();
    paths.sort();
    for path in paths {
        for row in read(&path).as_array().expect("a table of windows") {
            add(
                &row["center"],
                row["half_width_m"].as_f64().expect("a window's half-width"),
            );
        }
    }
    std::fs::write(out.join("survey_windows.bin"), windows).unwrap();
}

/// The size and SHA-256 of `path`, kept in the data repository and pinned here. The game can
/// download it, so only tests and examples, which embed it (`test-tables`), need the file. A
/// local file must be the pinned one: Git doesn't update it with the checkout.
fn pinned_table(data: &Path, path: &str, pin: &serde_json::Value) -> (u64, String) {
    const FETCH: &str = "run `python3 packaging/fetch_tables.py` from the repository root";
    let bytes = pin["bytes"].as_u64().expect("a pin's size");
    let sha256 = pin["sha256"].as_str().expect("a pin's hash").to_owned();
    let source = data.join(path);
    match std::fs::read(&source) {
        Ok(local) => {
            println!("cargo::rerun-if-changed={}", source.display());
            assert!(
                local.len() as u64 == bytes && sha256::sha256_hex(&local) == sha256,
                "data/{path} is not the version in data/tables/packs.json: {FETCH}, or with \
                 `--write-pins` after a new bake"
            );
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => assert!(
            std::env::var_os("CARGO_FEATURE_TEST_TABLES").is_none()
                || std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32"),
            "tests and examples need data/{path}: {FETCH}"
        ),
        Err(e) => panic!("reading {}: {e}", source.display()),
    }
    (bytes, sha256)
}

fn main() {
    // The skyline plans embedded below.
    println!("cargo::rerun-if-changed=../../data/culture");
    let data = Path::new(&std::env::var_os("CARGO_MANIFEST_DIR").expect("crate directory"))
        .join("../../data");
    let list = data.join("fetched_tables.txt");
    println!("cargo::rerun-if-changed={}", list.display());
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    skyline_assets(&data, &out);
    survey_windows(&data, &out);
    let text = std::fs::read_to_string(&list).expect("reading data/fetched_tables.txt");
    let pins = data.join("tables/packs.json");
    let revision = data.join("tables/revision.txt");
    println!("cargo::rerun-if-changed={}", pins.display());
    println!("cargo::rerun-if-changed={}", revision.display());
    let pins: serde_json::Value =
        serde_json::from_slice(&std::fs::read(pins).expect("reading data/tables/packs.json"))
            .expect("data/tables/packs.json");
    let revision = std::fs::read_to_string(revision).expect("reading data/tables/revision.txt");
    let revision = revision.trim();
    assert!(
        revision.len() == 40 && revision.bytes().all(|b| b.is_ascii_hexdigit()),
        "data/tables/revision.txt needs a full commit"
    );
    let mut tables = format!(
        "/// The Time Fly Data commit that holds the tables not in this repository.\n\
         pub const TABLES_REVISION: &str = {revision:?};\n\
         pub(crate) const TABLES: &[Table] = &[\n"
    );
    for path in text.lines().map(str::trim) {
        if path.is_empty() || path.starts_with('#') {
            continue;
        }
        assert!(
            path.split('/').all(|part| !matches!(part, "" | "." | ".."))
                && path
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b)),
            "invalid table path: {path}"
        );
        let pin = pins.get(path);
        let (bytes, sha256) = if let Some(pin) = pin {
            pinned_table(&data, path, pin)
        } else {
            let source = data.join(path);
            println!("cargo::rerun-if-changed={}", source.display());
            let bytes = std::fs::read(&source)
                .unwrap_or_else(|e| panic!("reading {}: {e}", source.display()));
            (bytes.len() as u64, sha256::sha256_hex(&bytes))
        };
        writeln!(
            tables,
            "    Table {{ path: {path:?}, bytes: {bytes}, sha256: {sha256:?}, data_repo: {} }},",
            pin.is_some()
        )
        .expect("a String takes writes");
    }
    tables.push_str("];\n");
    std::fs::write(out.join("tables.rs"), tables).expect("writing tables.rs");
}
