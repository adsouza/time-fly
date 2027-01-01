//! The generation digest (combined with the core pins by `generation_digest`): a fingerprint of the generation's sources,
//! the core's, the shipped data and the lock file. A saved flight keeps its camera only while the
//! digest matches.

#[path = "src/generation_data.rs"]
mod generation_data;

#[path = "../timefly_core/src/sha256.rs"]
#[allow(dead_code)]
mod sha256;

use std::path::Path;

// Hash names and contents in canonical order. Directory watches include additions and deletions;
// file watches cover in-place edits inside subdirectories.
// A conservative revision is appropriate here: a false mismatch only releases a saved camera.
// `pinned` files are kept in Time Fly Data and may not be here: `generation_digest` counts the
// tables among them by their pins, and generation doesn't read the rest.
fn fingerprint(path: &Path, pinned: &[String], entries: &mut Vec<u8>) {
    if let Ok(data) = path.strip_prefix("../../data")
        && (!generation_data::included(data) || pinned.iter().any(|p| data == Path::new(p)))
    {
        return;
    }
    if path.is_dir() {
        println!("cargo::rerun-if-changed={}", path.display());
        let mut children: Vec<_> = path
            .read_dir()
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        children.sort();
        for child in children {
            fingerprint(&child, pinned, entries);
        }
    } else if path.extension().is_some_and(|ext| ext != "md") {
        println!("cargo::rerun-if-changed={}", path.display());
        for component in path.components() {
            entries.extend(component.as_os_str().to_str().unwrap().as_bytes());
            entries.push(b'/');
        }
        entries.push(0);
        entries.extend(sha256::sha256(&std::fs::read(path).unwrap()));
    }
}

/// The paths under `data/` of the files kept in Time Fly Data.
fn pinned_files() -> Vec<String> {
    let mut paths = Vec::new();
    for file in ["packs.json", "records.json"] {
        let file = format!("../../data/tables/{file}");
        println!("cargo::rerun-if-changed={file}");
        let pins: serde_json::Map<String, serde_json::Value> =
            serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        paths.extend(pins.into_iter().map(|(path, _)| path));
    }
    paths
}

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let pinned = pinned_files();
    let mut inputs = Vec::new();
    for path in [
        "src",
        "../timefly_core/src",
        "../../data/culture",
        "../../data/terrain",
        "../../data/hydrology",
        "../../data/volcanoes",
        "../../data/landmarks",
        "../../data/aviation",
        "../../data/landuse",
        "../../data/ecology",
        "../../Cargo.lock",
    ] {
        println!("cargo::rerun-if-changed={path}");
        fingerprint(Path::new(path), &pinned, &mut inputs);
    }
    println!(
        "cargo::rustc-env=TIMEFLY_GENERATION_DIGEST={}",
        sha256::sha256_hex(&inputs)
    );
}
