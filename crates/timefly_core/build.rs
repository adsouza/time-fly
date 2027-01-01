//! Pin the external data tables for every target. The shell loads them before play
//! and the core checks the entire set against these sizes and SHA-256 digests. Those of the
//! tables kept in Time Fly Data come from `data/tables/packs.json`. Also generates runtime lookups
//! for the skyline plans. (The generation digest is `timefly_worldgen`'s build script.)

#[path = "src/sha256.rs"]
#[allow(dead_code)]
mod sha256;

use std::fmt::Write as _;
use std::path::Path;

/// Map every plan, era snapshot and footprint survey in the skyline manifest to its fetched table.
fn skyline_assets(data: &Path, out: &Path, fetched: &std::collections::BTreeSet<&str>) {
    let culture = data.join("culture");
    let manifest_path = culture.join("skylines.json");
    assert!(
        fetched.contains("culture/skylines.json"),
        "data/fetched_tables.txt must list culture/skylines.json"
    );
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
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
                let table = format!("culture/skylines/{key}.json");
                assert!(
                    fetched.contains(table.as_str()),
                    "data/fetched_tables.txt must list {table}"
                );
                writeln!(code, "{key:?} => crate::packed::text({table:?}),").unwrap();
            }
        }
    }
    code.push_str("_ => panic!(\"unknown skyline {id}\"), } }");
    std::fs::write(out.join("skylines.rs"), code).unwrap();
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
    println!("cargo::rerun-if-changed=../../data/culture");
    let data = Path::new(&std::env::var_os("CARGO_MANIFEST_DIR").expect("crate directory"))
        .join("../../data");
    let list = data.join("fetched_tables.txt");
    println!("cargo::rerun-if-changed={}", list.display());
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let text = std::fs::read_to_string(&list).expect("reading data/fetched_tables.txt");
    let listed = |line: &&str| !line.is_empty() && !line.starts_with('#');
    let fetched: std::collections::BTreeSet<&str> =
        text.lines().map(str::trim).filter(listed).collect();
    skyline_assets(&data, &out, &fetched);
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
    let globe_list = data.join("globe_tables.txt");
    println!("cargo::rerun-if-changed={}", globe_list.display());
    let globe = std::fs::read_to_string(globe_list).expect("reading data/globe_tables.txt");
    let mut globe: std::collections::BTreeSet<&str> =
        globe.lines().map(str::trim).filter(listed).collect();
    for path in text.lines().map(str::trim).filter(listed) {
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
            "    Table {{ path: {path:?}, bytes: {bytes}, sha256: {sha256:?}, data_repo: {}, \
             for_globe: {} }},",
            pin.is_some(),
            globe.remove(path)
        )
        .expect("a String takes writes");
    }
    assert!(
        globe.is_empty(),
        "data/globe_tables.txt names tables that fetched_tables.txt doesn't: {globe:?}"
    );
    tables.push_str("];\n");
    std::fs::write(out.join("tables.rs"), tables).expect("writing tables.rs");
}
