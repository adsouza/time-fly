use super::*;

#[test]
fn the_shipped_table_validates_and_holds_mount_royal() {
    let t = shipped();
    let royal = t
        .hills
        .iter()
        .find(|h| h.id == "mount-royal")
        .expect("Mount Royal");
    assert_eq!(royal.summit_m, 233.0);
    let top = royal.knobs_m.iter().map(|k| k[2]).fold(f64::MIN, f64::max);
    assert!((top - 233.0).abs() < 1.0, "{top}");
    assert!(t.hills.len() >= 20);
}

#[test]
fn a_knob_over_the_summit_or_too_wide_is_refused() {
    let base = |knob: &str| {
        format!(
            r#"{{"version": 1, "why": "w", "hills": [{{"id": "h", "name": "H", "city": "C",
            "anchor": [45.0, -73.0], "summit_m": 100.0, "knobs_m": [{knob}], "sources": ["s"]}}]}}"#
        )
    };
    assert!(Table::parse(&base("[0, 0, 100, 500]")).is_ok());
    assert!(Table::parse(&base("[0, 0, 120, 500]")).is_err());
    assert!(Table::parse(&base("[0, 0, 90, 5000]")).is_err());
    assert!(Table::parse(&base("[9000, 0, 90, 500]")).is_err());
}
