//! The web game opens on the globe with the tables in `data/globe_tables.txt` alone. What the
//! globe shows is worked out here with no others published, in a process of its own: a table that
//! is missing from that list fails as it would in the browser.

use std::path::Path;

use timefly_core::culture::political::has_regional_history;
use timefly_core::deep_time::{StopCatalog, YearsBp};
use timefly_core::discoveries::kinds;
use timefly_core::landmarks::{canals, marks, standing_at, table};
use timefly_core::packed::{self, TableBatch};
use timefly_core::settlement::documented::historical_markers;

fn insert(batch: &mut TableBatch, for_globe: bool) {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    for table in packed::fetched_tables() {
        if table.for_globe == for_globe {
            let bytes = std::fs::read(data.join(table.path)).unwrap();
            batch.insert(table.path, bytes).unwrap();
        }
    }
}

#[test]
fn the_globe_needs_only_its_own_tables() {
    let mut batch = TableBatch::default();
    assert!(batch.publish_globe().is_err(), "nothing has come yet");
    insert(&mut batch, true);
    batch.publish_globe().unwrap();
    assert!(!packed::all_in());

    let (mut markers, mut histories) = (0, 0);
    for age in StopCatalog::shipped().stops().iter().map(|stop| stop.age) {
        markers += historical_markers(age).len();
        for entry in &table::shipped().entries {
            let _ = entry.inhabited_cliff_dwelling_at(age);
            markers += usize::from(standing_at(entry, age).is_some());
        }
        for (lat, lon) in (-60..=70).step_by(10).flat_map(|lat| {
            let row = (-180..180).step_by(15);
            row.map(move |lon| (f64::from(lat), f64::from(lon)))
        }) {
            histories += usize::from(has_regional_history(lon, lat, age.date()));
        }
    }
    assert!(markers > 0 && histories > 0);
    assert!(!marks::table().sites.is_empty());
    for id in ["li", "suez-north"] {
        let (_, reach) = canals::table().reach(id).unwrap();
        assert!(canals::look_at(reach, YearsBp(0.0).year()).is_some());
    }
    assert!(!kinds().is_empty(), "the T panel's");

    insert(&mut batch, false);
    batch.publish().unwrap();
    assert!(packed::all_in());
    for table in packed::fetched_tables() {
        assert_eq!(packed::bytes(table.path).len() as u64, table.bytes);
    }
}
