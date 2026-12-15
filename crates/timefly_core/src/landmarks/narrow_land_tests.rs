use super::*;
use crate::deep_time::YearsBp;
use crate::landmarks::{near, standing_at};

fn entry(id: &str) -> &'static Entry {
    shipped()
        .entries
        .iter()
        .find(|e| e.id == id)
        .expect("a narrow land entry")
}

#[test]
fn the_shipped_strips_parse_as_generic_entries_on_the_water() {
    let t = shipped();
    assert!(t.entries.len() >= 3);
    assert!(t.entries.iter().all(is_narrow_land));
    // None shares an ID with a named landmark.
    let named = table::shipped();
    assert!(
        t.entries
            .iter()
            .all(|e| named.entries.iter().all(|n| n.id != e.id))
    );
}

#[test]
fn each_strip_stands_from_its_year() {
    let at = |id: &str, year: i32| standing_at(entry(id), YearsBp::of_year(year)).is_some();
    assert!(!at("houtribdijk", 1929) && at("houtribdijk", 1991));
    let afsluitdijk = table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "afsluitdijk")
        .unwrap();
    assert_eq!(afsluitdijk.rank, 72);
    assert!(standing_at(afsluitdijk, YearsBp::of_year(1929)).is_none());
    assert_eq!(
        standing_at(afsluitdijk, YearsBp::of_year(1932))
            .unwrap()
            .model(),
        "causeway"
    );
    assert!(at("roosevelt-island", 1526) && at("roosevelt-island", 2026));
    // Kai Tak's runway once the airport closed; while it ran, the airport graded its strip.
    assert!(!at("kai-tak-runway", 1991) && at("kai-tak-runway", 2026));
}

#[test]
fn the_delta_works_span_the_1958_to_1997_construction_program() {
    let works = table::shipped()
        .entries
        .iter()
        .filter(|e| e.rank == 84)
        .collect::<Vec<_>>();
    assert_eq!(works.len(), 13);
    for (year, count) in [(1929, 0), (1958, 1), (1991, 11), (2026, 13)] {
        assert_eq!(
            works
                .iter()
                .filter(|e| standing_at(e, YearsBp::of_year(year)).is_some())
                .count(),
            count
        );
    }
}

#[test]
fn a_ranked_entry_is_no_generic_one_and_narrow_land_never_captions() {
    let ranked = r#"{"version": 1, "entries": [{"id": "x", "rank": 3, "group": "x", "name": "X",
        "category": "bridge", "anchor": [0, 0], "yaw_deg": 0, "footprint": {"rect": [10, 10]},
        "ground": {"kind": "fixed", "shoulder_m": 0, "height_m": 0}, "tier": 2,
        "kind": "schematic", "stages": [{"from": 1900, "state": "built", "model": "petronas",
        "params": {}, "caption": "c", "sources": ["s"]}]}]}"#;
    assert!(table::Table::parse_generic(ranked).is_err());
    let generic = ranked.replace("\"rank\": 3", "\"rank\": 0");
    assert!(table::Table::parse_generic(&generic).is_ok());
    assert!(table::Table::parse(&generic).is_err());
    // Captions come from the named table alone.
    let [lat, lon] = entry("houtribdijk").anchor;
    let geo = crate::geo::latlon_to_geo(lat, lon);
    assert!(
        near(geo, YearsBp::of_year(1991))
            .iter()
            .all(|n| !is_narrow_land(n.entry))
    );
}
