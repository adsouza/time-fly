//! The generation digest (combined with the core pins by `generation_digest`): a fingerprint of the generation's sources,
//! the core's, the shell's region and hydrology jobs, the shipped data and the lock file. A
//! saved flight keeps its camera only while the digest matches.

#[path = "src/generation_data.rs"]
mod generation_data;

#[path = "../timefly_core/src/sha256.rs"]
#[allow(dead_code)]
mod sha256;

use std::path::Path;

// Hash names and contents in canonical order. Directory watches include additions and deletions.
// A conservative revision is appropriate here: a false mismatch only releases a saved camera.
fn fingerprint(path: &Path, entries: &mut Vec<u8>) {
    if let Ok(data) = path.strip_prefix("../../data")
        && !generation_data::included(data)
    {
        return;
    }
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

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let mut inputs = Vec::new();
    for path in [
        "src",
        "../timefly_core/src",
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
}
