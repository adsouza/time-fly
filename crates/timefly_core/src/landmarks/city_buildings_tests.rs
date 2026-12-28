use super::*;
use crate::deep_time::YearsBp;
use crate::geo::latlon_to_geo;
use crate::landmarks::{near, standing_at};

#[test]
fn the_shipped_buildings_are_generic_and_share_no_id() {
    let t = shipped();
    assert!(!t.entries.is_empty() && t.entries.iter().all(is_city_building));
    for e in &t.entries {
        assert!(table::shipped().entries.iter().all(|n| n.id != e.id));
        // Each stands on its own ground alone: the block's other buildings keep theirs.
        assert!(e.footprint.spots_m.is_some(), "{}", e.id);
    }
}

#[test]
fn the_apartments_at_broadway_and_96th_stand_from_1983_without_a_caption() {
    let e = &shipped().entries[0];
    assert!(standing_at(e, YearsBp::of_year(1982)).is_none());
    for year in [1991, 2026] {
        let age = YearsBp::of_year(year);
        assert!(standing_at(e, age).is_some());
        let [lat, lon] = e.anchor;
        let named = near(latlon_to_geo(lat, lon), age);
        assert!(named.iter().all(|n| !is_city_building(n.entry)));
    }
}
