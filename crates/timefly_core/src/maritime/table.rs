//! What the vessel table's parts must say together (M5 plan Task 19), and whether an entry's
//! water is there in a given era.
//!
//! - **Faults** ([`faults`]): every type and vessel id is unique, every vessel's era lies inside
//!   its type's span, and every vessel's era holds at least one stop of the catalog, or it would
//!   never be seen. The parser ([`super::table_from_json`]) has already refused entries without
//!   citations, with a bad era, an unknown type or out-of-range points.
//! - **Water** ([`water_at`]): a river entry's route must validate on the era's rivers
//!   ([`river_route`]); a lake entry's point must lie on one of the era's lakes; every waypoint of
//!   a coast or sea lane must be at sea, and the lane between them may cross land only briefly
//!   ([`lane_route`]). The real-data check (the app's hydro check) asks this at the entry's stops
//!   until one holds: the water exists at some stop in its range.

use super::lanes::lane_route;
use super::routes::{Route, RouteError, river_route};
use super::{Hull, Vessel, VesselTable, Water};
use crate::deep_time::{StopCatalog, YearsBp};
use crate::geo::{RenderDir, geo_to_render};
use crate::hydrology::EraHydrology;

/// A fault of the table: the type or vessel id and why.
#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    pub id: String,
    pub why: String,
}

/// The catalog's stops that `v`'s era holds, youngest first.
pub fn stops_in_era(v: &Vessel, catalog: &StopCatalog) -> Vec<YearsBp> {
    catalog
        .stops()
        .iter()
        .map(|s| s.age)
        .filter(|&a| v.in_era(a))
        .collect()
}

/// The table's faults (module docs), in table order.
pub fn faults(table: &VesselTable, catalog: &StopCatalog) -> Vec<Fault> {
    let mut out = Vec::new();
    let mut fault = |id: &str, why: String| {
        out.push(Fault {
            id: id.to_string(),
            why,
        })
    };
    for (k, t) in table.types.iter().enumerate() {
        if table.types[..k].iter().any(|u| u.id == t.id) {
            fault(&t.id, "a repeated type id".into());
        }
    }
    for (k, v) in table.vessels.iter().enumerate() {
        if table.vessels[..k].iter().any(|u| u.id == v.id) {
            fault(&v.id, "a repeated vessel id".into());
        }
        if let Some(t) = table.types.iter().find(|t| t.id == v.type_id)
            && (v.era.0.0 > t.era.0.0 || v.era.1.0 < t.era.1.0)
        {
            fault(
                &v.id,
                format!(
                    "its era ({:.0} to {:.0} years ago) leaves its type {}'s ({:.0} to {:.0})",
                    v.era.0.0, v.era.1.0, t.id, t.era.0.0, t.era.1.0
                ),
            );
        }
        if stops_in_era(v, catalog).is_empty() {
            fault(
                &v.id,
                format!(
                    "no stop between {:.0} and {:.0} years ago: it would never be seen",
                    v.era.0.0, v.era.1.0
                ),
            );
        }
    }
    out
}

/// Why an entry's water is not there in an era.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum WaterFault {
    /// A river reach whose route fails.
    Route(RouteError),
    /// A lake entry whose point is on none of the era's lakes.
    NoLake,
    /// A coast or lane waypoint (its index) on land.
    Land { point: usize },
}

/// Whether `v`'s water is there (module docs), given how to route a river, whether a direction
/// is at sea and whether it is on a lake.
pub fn water_holds(
    v: &Vessel,
    river: impl Fn(&Water, &Hull) -> Result<Route, RouteError>,
    sea: impl Fn(RenderDir) -> bool,
    lake: impl Fn(RenderDir) -> bool,
) -> Result<(), WaterFault> {
    match &v.water {
        Water::River { .. } => river(&v.water, &v.hull)
            .map(|_| ())
            .map_err(WaterFault::Route),
        Water::Lake { at, .. } => {
            if lake(geo_to_render(*at)) {
                Ok(())
            } else {
                Err(WaterFault::NoLake)
            }
        }
        Water::Coast { points, .. } | Water::SeaLane { points, .. } => {
            if let Some(point) = points.iter().position(|p| !sea(geo_to_render(*p))) {
                return Err(WaterFault::Land { point });
            }
            lane_route(&v.water, &sea)
                .map(|_| ())
                .map_err(WaterFault::Route)
        }
        // Its canals are the canal table's, dated there.
        Water::Boating { .. } => Ok(()),
        // Its routes are the ferry table's, dated there.
        Water::Ferries { .. } => Ok(()),
    }
}

/// [`water_holds`] on an era's continental pass.
pub fn water_at(v: &Vessel, hydro: &EraHydrology) -> Result<(), WaterFault> {
    water_holds(
        v,
        |w, h| river_route(&hydro.lattice, &hydro.rivers, w, h),
        |d| hydro.ocean_tap(d),
        |d| hydro.lake_tap(d).is_some(),
    )
}

#[cfg(test)]
mod tests {
    use bevy_math::DVec3;

    use super::*;
    use crate::deep_time::PRESENT_YEAR_CE;
    use crate::deep_time::bce_age;
    use crate::maritime::{VesselsError, parse_year, shipped_table, table_from_json};

    fn patched(patch: &dyn Fn(&mut serde_json::Value)) -> VesselTable {
        let mut v: serde_json::Value =
            serde_json::from_str(include_str!("../../../../data/culture/maritime.json")).unwrap();
        patch(&mut v);
        table_from_json(&v.to_string()).expect("a parsable table")
    }

    #[test]
    fn years_read_as_the_table_writes_them() {
        assert_eq!(parse_year("2600 BCE"), Some(bce_age(2600.0)));
        assert_eq!(parse_year("1 BCE"), Some(YearsBp(2026.0)));
        assert_eq!(parse_year("1 CE"), Some(YearsBp(2025.0)));
        assert_eq!(parse_year("1950 CE"), Some(YearsBp(76.0)));
        assert_eq!(parse_year("present"), Some(YearsBp(0.0)));
        let future = format!("{} CE", PRESENT_YEAR_CE + 1);
        for bad in ["0 BCE", "1950", "1950 AD", "", "x BCE", future.as_str()] {
            assert_eq!(parse_year(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn the_shipped_table_has_no_faults() {
        let table = shipped_table();
        let faults = faults(table, StopCatalog::shipped());
        assert!(faults.is_empty(), "{faults:#?}");
        assert!(table.types.iter().all(|t| !t.citations.is_empty()));
        assert!(table.vessels.iter().all(|v| !v.citations.is_empty()));
    }

    /// The plan's list (Task 19) and the owner's additions of 2026-12-04, each with at least one
    /// water to sail.
    #[test]
    fn the_shipped_table_holds_every_listed_type() {
        let table = shipped_table();
        for id in [
            "harappan-river-boat",
            "nile-reed-skiff",
            "egyptian-plank-boat",
            "mesopotamian-reed-boat",
            "quffa",
            "bronze-age-galley",
            "bronze-age-merchant-ship",
            "classical-galley",
            "classical-merchantman",
            "dhow",
            "outrigger-canoe",
            "polynesian-voyaging-canoe",
            "norse-longship",
            "norse-knarr",
            "cog",
            "caravel",
            "chinese-junk",
            "european-sailing-ship",
            "steamship",
            "river-paddle-steamer",
            "cargo-ship",
            "ferry",
            "dugout-canoe",
            "birchbark-canoe",
            "totora-reed-boat",
        ] {
            assert!(table.types.iter().any(|t| t.id == id), "type {id}");
            assert!(
                table.vessels.iter().any(|v| v.type_id == id),
                "no water for {id}"
            );
        }
        // Every kind of water is sailed.
        for kind in ["river", "lake", "coast", "sea_lane", "boating", "ferries"] {
            assert!(
                table.vessels.iter().any(|v| v.water.kind() == kind),
                "{kind}"
            );
        }
    }

    #[test]
    fn faults_catch_repeated_ids_eras_outside_the_type_and_eras_without_a_stop() {
        let table = patched(&|v| {
            // The Nile skiff's era past its type's end (30 BCE).
            v["vessels"][1]["era"] = serde_json::json!(["4000 BCE", "1 CE"]);
            // The plank boat's id repeated.
            v["vessels"][2]["id"] = v["vessels"][1]["id"].clone();
            // A Harappan era between the 2610 and 2260 BCE stops.
            v["vessels"][0]["era"] = serde_json::json!(["2600 BCE", "2300 BCE"]);
            let first = v["types"][0].clone();
            v["types"].as_array_mut().unwrap().push(first);
        });
        let faults = faults(&table, StopCatalog::shipped());
        let has = |id: &str, why: &str| faults.iter().any(|f| f.id == id && f.why.starts_with(why));
        assert!(
            has("harappan-river-boat", "a repeated type id"),
            "{faults:#?}"
        );
        assert!(has("harappan-river-boat", "no stop"), "{faults:#?}");
        assert!(
            has("nile-reed-skiff", "a repeated vessel id"),
            "{faults:#?}"
        );
        assert!(has("nile-reed-skiff", "its era"), "{faults:#?}");
    }

    #[test]
    fn a_table_refuses_unknown_types_short_lanes_and_bare_entries() {
        let refused = |patch: &dyn Fn(&mut serde_json::Value)| {
            let mut v: serde_json::Value =
                serde_json::from_str(include_str!("../../../../data/culture/maritime.json"))
                    .unwrap();
            patch(&mut v);
            table_from_json(&v.to_string()).unwrap_err()
        };
        let lane = shipped_table()
            .vessels
            .iter()
            .position(|v| v.water.kind() == "sea_lane")
            .unwrap();
        let lane_id = shipped_table().vessels[lane].id.clone();
        assert_eq!(
            refused(&|v| v["vessels"][0]["type"] = serde_json::json!("raft")),
            VesselsError::Vessel("harappan-river-boat".into(), "unknown type")
        );
        assert_eq!(
            refused(&|v| v["vessels"][lane]["water"]["points"] = serde_json::json!([[40.0, 5.0]])),
            VesselsError::Vessel(lane_id.clone(), "fewer than two points")
        );
        assert_eq!(
            refused(
                &|v| v["vessels"][lane]["water"]["points"][0] = serde_json::json!([40.0, 185.0])
            ),
            VesselsError::Vessel(lane_id, "coordinates out of range")
        );
        assert_eq!(
            refused(&|v| v["types"][0]["citations"] = serde_json::json!([])),
            VesselsError::Type("harappan-river-boat".into(), "no citation")
        );
        assert_eq!(
            refused(&|v| v["types"][0]["era"] = serde_json::json!(["1900 BCE", "2600 BCE"])),
            VesselsError::Type(
                "harappan-river-boat".into(),
                "an era ending before it starts"
            )
        );
        assert_eq!(
            refused(&|v| v["vessels"][0]["era"] = serde_json::json!(["2600 BC", "1900 BCE"])),
            VesselsError::Vessel("harappan-river-boat".into(), "era")
        );
    }

    /// Open-sea traffic stays sparse (the plan's call): a lane's boats spread evenly put at
    /// most two within sight, 8 km either way, of any point on it.
    #[test]
    fn open_sea_traffic_stays_sparse() {
        for v in &shipped_table().vessels {
            if matches!(v.water, Water::SeaLane { .. } | Water::Coast { .. }) {
                assert!(v.count_on(16_000.0) <= 2, "{}", v.id);
                assert!(v.traffic_per_100km * 0.16 <= 2.0, "{}", v.id);
                // However crowded its shores.
                for length in [16_000.0, 160_000.0, 300_000.0] {
                    let n = f64::from(v.count_among(length, Some(10_000.0)));
                    assert!(
                        n <= (2.0 * length / 16_000.0).max(1.0) + 0.5,
                        "{} {length}",
                        v.id
                    );
                }
            }
        }
    }

    #[test]
    fn water_holds_on_its_river_lake_or_sea() {
        let table = shipped_table();
        let of_kind = |kind: &str| {
            table
                .vessels
                .iter()
                .find(|v| v.water.kind() == kind)
                .unwrap()
        };
        let a_route = |_: &Water, _: &Hull| Ok(Route::new(vec![DVec3::X, DVec3::Y], true));
        let no_route = |_: &Water, _: &Hull| Err(RouteError::NoRiver);
        let all = |_: RenderDir| true;
        let none = |_: RenderDir| false;

        let river = of_kind("river");
        assert_eq!(water_holds(river, a_route, none, none), Ok(()));
        assert_eq!(
            water_holds(river, no_route, all, all),
            Err(WaterFault::Route(RouteError::NoRiver))
        );

        let lake = of_kind("lake");
        assert_eq!(water_holds(lake, no_route, none, all), Ok(()));
        assert_eq!(
            water_holds(lake, a_route, all, none),
            Err(WaterFault::NoLake)
        );

        for kind in ["coast", "sea_lane"] {
            let v = of_kind(kind);
            let (Water::Coast { points, .. } | Water::SeaLane { points, .. }) = &v.water else {
                unreachable!()
            };
            assert_eq!(water_holds(v, no_route, all, none), Ok(()));
            // The last waypoint on land.
            let last = geo_to_render(*points.last().unwrap()).0;
            let land_at_last = |d: RenderDir| d.0.distance(last) > 1e-9;
            assert_eq!(
                water_holds(v, a_route, land_at_last, all),
                Err(WaterFault::Land {
                    point: points.len() - 1
                })
            );
        }
    }
}
