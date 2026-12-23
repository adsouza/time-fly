use super::*;

/// Named stands: tall tropical rainforest, the larch taiga's short trees, a dry hill's pines,
/// and no trees on the Sahara's sand or the open sea.
#[test]
fn the_map_holds_named_stands() {
    // Borneo's lowland dipterocarp forest (Danum Valley) and the Congo's (the map, like any
    // from imagery, sees tall crowns a little short).
    for (lat, lon) in [(4.96, 117.8), (0.0, 22.0)] {
        let h = at(lat, lon).expect("rainforest");
        assert!((24.0..60.0).contains(&h), "{lat} {lon}: {h}");
    }
    // The larch taiga west of Yakutsk: short trees.
    let taiga = at(61.0, 128.0).expect("taiga");
    assert!((5.0..22.0).contains(&taiga), "{taiga}");
    // The coast redwoods (Humboldt Redwoods State Park) outgrow both.
    let redwoods = at(40.33, -123.95).expect("redwoods");
    assert!(redwoods > 30.0, "{redwoods}");
    // No trees in the Sahara's sand sea or the open Atlantic.
    assert_eq!(at(24.0, 2.0), None);
    assert_eq!(at(30.0, -40.0), None);
}

/// A cell holding no trees takes its neighbours' height, so a stand keeps its height to its
/// edge, and the lookup wraps at the antimeridian.
#[test]
fn the_lookup_blends_only_cells_with_trees() {
    let m = map();
    let n = m.per_deg as f64;
    // Find a cell with trees beside one without, in the Beauce's wheat and its woods.
    let (j0, i0) = (((48.0 + 90.0) * n) as i64, ((1.0 + 180.0) * n) as i64);
    let mut found = None;
    'search: for j in j0..j0 + m.per_deg as i64 {
        for i in i0..i0 + m.per_deg as i64 {
            if m.byte(0, i, j) > 0 && m.byte(0, i + 1, j) == 0 {
                found = Some((i, j));
                break 'search;
            }
        }
    }
    let (i, j) = found.expect("a forest edge");
    let lon = (i as f64 + 1.0) / n - 180.0;
    let lat = (j as f64 + 0.5) / n - 90.0;
    // Half way between the two cells' centres: the treed cell's height alone.
    let h = at(lat, lon).expect("edge");
    assert!((h - f32::from(m.byte(0, i, j))).abs() < 1e-3, "{h}");
    assert_eq!(at(lat, lon + 360.0), Some(h));
}
