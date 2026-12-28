//! The present-day building survey's window table is the one its sources give.
use std::path::{Path, PathBuf};

/// `windows.bin` against the files it comes from: each edge, in ten-millionths of a degree.
#[test]
fn the_window_table_has_todays_windows() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let rows = |path: PathBuf| -> Vec<serde_json::Value> {
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    };
    let metros = data.join("../docs/testing/metros");
    let london = std::fs::read(metros.join("atlas/historical/london-approach.json")).unwrap();
    let mut approaches = rows(metros.join("approaches.json"));
    approaches.push(serde_json::from_slice(&london).unwrap());
    let mut wanted = Vec::new();
    for centre in approaches
        .iter()
        .flat_map(|metro| metro["centres"].as_array().unwrap())
    {
        wanted.extend(["target", "core", "eye"].map(|probe| (centre[probe].clone(), 2_500.)));
    }
    let mut files: Vec<_> = std::fs::read_dir(data.join("buildings/modern"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .filter(|path| !path.ends_with("index.json") && !path.ends_with("audit.json"))
        .collect();
    files.sort();
    for row in files.into_iter().flat_map(rows) {
        wanted.push((row["center"].clone(), row["half_width_m"].as_f64().unwrap()));
    }
    let stale = "run `python3 tools/bakers/bake_survey_windows.py` after a change of windows";
    let table = std::fs::read(data.join("buildings/modern/windows.bin")).unwrap();
    let table = table.as_chunks::<16>().0;
    assert_eq!(table.len(), wanted.len(), "{stale}");
    for (window, (centre, half_m)) in table.iter().zip(wanted) {
        let [lat, lon] = [0, 1].map(|i| centre[i].as_f64().unwrap());
        let dy = half_m / (std::f64::consts::PI * 6_371_000. / 180.);
        let dx = dy / lat.to_radians().cos();
        for (edge, at) in
            window
                .as_chunks::<4>()
                .0
                .iter()
                .zip([lon - dx, lat - dy, lon + dx, lat + dy])
        {
            let off = f64::from(i32::from_le_bytes(*edge)) - at * 1e7;
            assert!(off.abs() <= 1., "{lat}, {lon}: {stale}");
        }
    }
}
