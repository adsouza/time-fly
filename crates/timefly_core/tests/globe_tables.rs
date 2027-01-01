//! The web game opens on the globe with the tables in `data/globe_tables.txt` alone. What the
//! globe shows is worked out here with no others published, in a process of its own: a table that
//! is missing from that list fails as it would in the browser.

use std::path::Path;

use timefly_core::culture::political::{CaptionTile, has_regional_history};
use timefly_core::deep_time::{StopCatalog, YearCe, YearsBp};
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

fn synthetic_china_tile() -> CaptionTile {
    let header = br#"[[{"start":1949.0,"end":2027.0,"level":2,"disputed":false,"approximate":false,"names":{"en":"People's Republic of China"},"source_id":"r0"}],[],[{"bounds":[115.0,39.0,118.0,41.0],"owners":[0]}]]"#;
    let mut raw = Vec::new();
    raw.extend_from_slice(&(header.len() as u32).to_le_bytes());
    raw.extend_from_slice(header);
    // One polygon with one 4-vertex ring covering Beijing (116.4, 39.9).
    raw.extend_from_slice(&1u32.to_le_bytes());
    raw.extend_from_slice(&4u32.to_le_bytes());
    for [dx, dy] in [
        [1_150_000_000i32, 390_000_000],
        [30_000_000, 0],
        [0, 20_000_000],
        [-30_000_000, 0],
    ] {
        raw.extend_from_slice(&dx.to_le_bytes());
        raw.extend_from_slice(&dy.to_le_bytes());
    }
    let block_header = ((raw.len() as u32) << 3) | 1;
    let mut frame = vec![0x28, 0xB5, 0x2F, 0xFD, 0x00, 0x00];
    frame.extend_from_slice(&block_header.to_le_bytes()[..3]);
    frame.extend_from_slice(&raw);
    CaptionTile::decode(&frame).unwrap()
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
    let tile = synthetic_china_tile();
    let quito = tile.at(-78.47, -0.18, YearCe(1500.0), "en", false);
    assert!(
        quito.jurisdictions.iter().any(|j| j.contains("Inca")),
        "{:?}",
        quito.jurisdictions
    );
    let beijing = tile.at(116.4, 39.9, YearCe(2020.0), "en", true);
    assert!(
        beijing.jurisdictions.iter().any(|j| j.contains("Beijing")),
        "{:?}",
        beijing.jurisdictions
    );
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
