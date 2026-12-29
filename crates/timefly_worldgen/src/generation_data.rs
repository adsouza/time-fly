//! Shared by the build fingerprint and the runtime table pins.
use std::path::Path;

/// Paths relative to data/. These surveys only affect the later settlement layout.
pub fn included(path: &Path) -> bool {
    ![
        "buildings",
        "industry",
        "railways",
        "roads",
        "osm/history",
        "landmarks/ohm",
    ]
    .iter()
    .any(|prefix| path.starts_with(prefix))
}

#[cfg(test)]
#[test]
fn curated_associations_are_separate_from_terrain_landmarks() {
    assert!(included(Path::new("landmarks/landmarks.json")));
    assert!(!included(Path::new("landmarks/ohm/curated_buildings.json")));
    assert!(!included(Path::new("landmarks/ohm/audit.json")));
}
