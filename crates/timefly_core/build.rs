//! Deflates the largest compiled-in data tables into `OUT_DIR`, where [`packed_text!`] reads
//! them: JSON shrinks about 3.7 times, which keeps the web build under GitHub Pages' 100 MB per
//! file (`.github/workflows/pages.yml`). The tables stay plain JSON in `data/`, for review.

use std::path::Path;

/// The packed tables, relative to the repository's `data/`.
const PACKED: &[&str] = &[
    "hydrology/rivers_hybrid.json",
    "hydrology/rivers_today.json",
    "hydrology/made_land.json",
    "aviation/fields.json",
    "culture/cities/cities.json",
    "culture/regions.json",
    "culture/maritime.json",
    "culture/chronology.json",
    "landmarks/landmarks.json",
    "landmarks/stadiums.json",
];

fn main() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    for table in PACKED {
        let source = data.join(table);
        println!("cargo::rerun-if-changed={}", source.display());
        let text =
            std::fs::read(&source).unwrap_or_else(|e| panic!("reading {}: {e}", source.display()));
        // Level 6: within 1% of level 9 on these tables, and about half the build time.
        let packed = miniz_oxide::deflate::compress_to_vec(&text, 6);
        let target = out.join(format!("{table}.deflate"));
        std::fs::create_dir_all(target.parent().expect("a parent"))
            .expect("creating the packed tables' folder");
        std::fs::write(&target, packed)
            .unwrap_or_else(|e| panic!("writing {}: {e}", target.display()));
    }
}
