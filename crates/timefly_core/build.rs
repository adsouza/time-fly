//! Pin the external data tables for every target. The shell loads them before play
//! and the core checks the entire set against these sizes and SHA-256 digests.

#[path = "src/sha256.rs"]
#[allow(dead_code)]
mod sha256;

use std::fmt::Write as _;
use std::path::Path;

// Hash names and contents in canonical order. Directory watches include additions and deletions.
// A conservative revision is appropriate here: a false mismatch only releases a saved camera.
fn fingerprint(path: &Path, entries: &mut Vec<u8>) {
    if path.is_dir() {
        let mut children: Vec<_> = path
            .read_dir()
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        children.sort();
        for child in children {
            fingerprint(&child, entries);
        }
    } else if path.extension().is_some_and(|ext| ext != "md") {
        for component in path.components() {
            entries.extend(component.as_os_str().to_str().unwrap().as_bytes());
            entries.push(b'/');
        }
        entries.push(0);
        entries.extend(sha256::sha256(&std::fs::read(path).unwrap()));
    }
}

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

fn main() {
    let mut inputs = Vec::new();
    for path in [
        "src",
        "../timefly/src/region/generate.rs",
        "../timefly/src/hydro/job.rs",
        "../../data/culture",
        "../../data/terrain",
        "../../data/hydrology",
        "../../data/volcanoes",
        "../../data/landmarks",
        "../../data/aviation",
        "../../data/landuse",
        "../../data/ecology",
        "../timefly/assets/landmarks",
        "../../Cargo.lock",
    ] {
        println!("cargo::rerun-if-changed={path}");
        fingerprint(Path::new(path), &mut inputs);
    }
    println!(
        "cargo::rustc-env=TIMEFLY_GENERATION_DIGEST={}",
        sha256::sha256_hex(&inputs)
    );
    let data = Path::new(&std::env::var_os("CARGO_MANIFEST_DIR").expect("crate directory"))
        .join("../../data");
    let list = data.join("fetched_tables.txt");
    println!("cargo::rerun-if-changed={}", list.display());
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    skyline_assets(&data, &out);
    let text = std::fs::read_to_string(&list).expect("reading data/fetched_tables.txt");
    let mut tables = String::from("pub(crate) const TABLES: &[Table] = &[\n");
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
        let source = data.join(path);
        println!("cargo::rerun-if-changed={}", source.display());
        let bytes =
            std::fs::read(&source).unwrap_or_else(|e| panic!("reading {}: {e}", source.display()));
        writeln!(
            tables,
            "    Table {{ path: {path:?}, bytes: {}, sha256: {:?} }},",
            bytes.len(),
            sha256::sha256_hex(&bytes)
        )
        .expect("a String takes writes");
    }
    tables.push_str("];\n");
    std::fs::write(out.join("tables.rs"), tables).expect("writing tables.rs");
}
