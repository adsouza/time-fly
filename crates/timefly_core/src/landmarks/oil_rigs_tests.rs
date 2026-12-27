use super::*;
use crate::landmarks::standing_at;

#[test]
fn shipped_table_validates_and_has_expected_coverage() {
    let (rows, sources) = parse(shipped_text()).expect("shipped rigs parse");
    assert!(!sources.is_empty());
    assert!(rows.len() > 1000, "expected global offshore coverage");
    assert!(
        rows.iter()
            .any(|r| r.style == OilRigStyle::OffshoreGravityBase)
    );
    assert!(
        rows.iter()
            .any(|r| r.style == OilRigStyle::OffshoreFloating)
    );
    assert!(rows.iter().any(|r| r.style == OilRigStyle::OffshoreJacket));
}

#[test]
fn built_and_gone_dates_filter_stages() {
    let row = Row {
        id: "test-rig".into(),
        name: "Test Rig".into(),
        style: OilRigStyle::OffshoreJacket,
        anchor: [28.5, -90.0],
        built: 1960,
        gone: Some(1990),
        water_m: Some(40.0),
        size: 2,
        flare: true,
    };
    let e = entry(&row, &["test".into()]);
    assert_eq!(e.ground.kind, GroundKind::Fixed);
    assert_eq!(e.ground.height_m, Some(0.0));
    assert!(standing_at(&e, CalendarYear(1955).age()).is_none());
    assert!(standing_at(&e, CalendarYear(1975).age()).is_some());
    assert!(standing_at(&e, CalendarYear(2000).age()).is_none());
}

#[test]
fn rejects_bad_ids_and_years() {
    let bad = r#"{
        "version": 1, "licence": "CC0", "sources": ["s"],
        "rigs": [{"id": "BAD_ID", "name": "X", "style": "offshore_jacket", "anchor": [0, 0], "built": 1980}]
    }"#;
    assert!(parse(bad).is_err());

    let reversed = r#"{
        "version": 1, "licence": "CC0", "sources": ["s"],
        "rigs": [{"id": "ok-id", "name": "X", "style": "offshore_jacket", "anchor": [0, 0], "built": 1990, "gone": 1980}]
    }"#;
    assert!(parse(reversed).is_err());
}

#[test]
fn bespoke_landmarks_resolve_and_cover_generic_rigs() {
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::landmarks::for_region;
    use crate::region::grid::RegionSpec;

    let cases: &[(&str, f64, f64, i32, bool)] = &[
        ("drake-well", 41.6089, -79.6569, 1858, false),
        ("drake-well", 41.6089, -79.6569, 1865, true),
        ("spindletop", 30.0155, -94.0752, 1905, true),
        ("summerland-oil-field", 34.4178, -119.5965, 1905, true),
        ("summerland-oil-field", 34.4178, -119.5965, 1940, false),
        ("bibi-heybat", 40.3125, 49.8210, 1970, true),
        ("neft-dashlari", 40.2190, 50.8350, 1965, true),
        ("ship-shoal-32", 28.9720, -90.9680, 1955, true),
        ("ship-shoal-32", 28.9720, -90.9680, 1990, false),
        ("ekofisk", 56.5464, 3.2100, 1995, true),
        ("troll-a", 60.6458, 3.7265, 2000, true),
        ("hibernia", 46.7505, -48.7820, 2000, true),
        ("thunder-horse", 28.1906, -88.4958, 2010, true),
    ];
    for &(id, lat, lon, year, expected) in cases {
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            CalendarYear(year).age(),
            0,
        );
        let found = for_region(&spec);
        let has_bespoke = found.iter().any(|p| p.entry.id == id);
        assert_eq!(has_bespoke, expected, "{id} at {year}");
    }

    // Generic offshore rigs resolve across major basins after construction.
    let basins: &[(&str, f64, f64, i32)] = &[
        ("gulf-of-mexico-1970", 28.60, -90.80, 1970),
        ("gulf-of-mexico-2025", 28.60, -90.80, 2025),
        ("north-sea-1985", 58.46, 0.26, 1985),
        ("north-sea-2025", 58.46, 0.26, 2025),
        ("persian-gulf-1980", 28.185, 48.885, 1980),
        ("persian-gulf-2025", 28.185, 48.885, 2025),
        ("caspian-2010", 40.205, 51.075, 2010),
    ];
    for &(label, lat, lon, year) in basins {
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            CalendarYear(year).age(),
            0,
        );
        let count = for_region(&spec)
            .into_iter()
            .filter(|p| is_generic(p.entry))
            .count();
        assert!(count > 0, "expected generic offshore rigs in {label}");
    }

    // Verify shipped generic table never overlaps a bespoke landmark.
    for e in &shipped().entries {
        assert!(!covered_by(e, table::shipped()), "uncovered {}", e.id);
    }
}
