//! The approach ledger pairs dated route evidence with approximate alignments.
//! Feed it through the same overlap, grading and reservation code as dated packs.
use super::{Road, SITE_REACH_M, SettlementSource, SettlementTileKey};
use std::{collections::HashMap, sync::LazyLock};
use timefly_core::deep_time::YearCe;

static ROUTES: LazyLock<HashMap<String, Vec<Road>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/landmarks/sites/bridge_routes/roads.json"
    ))
    .expect("dated bridge approaches")
});

struct IndexedRoad {
    bounds: [i32; 4], // [min_lon_1e7, min_lat_1e7, max_lon_1e7, max_lat_1e7]
    road: Road,
}

static BEIJING_ROADS: LazyLock<Vec<IndexedRoad>> = LazyLock::new(|| {
    let raw: Vec<Road> = serde_json::from_str(include_str!(
        "../../../../data/roads/historical/beijing.json"
    ))
    .expect("Beijing historical street geometry");
    raw.into_iter()
        .map(|road| {
            let (mut min_x, mut min_y) = (i32::MAX, i32::MAX);
            let (mut max_x, mut max_y) = (i32::MIN, i32::MIN);
            for &[x, y] in &road.points {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
            IndexedRoad {
                bounds: [min_x, min_y, max_x, max_y],
                road,
            }
        })
        .collect()
});

static HANOI_ROADS: LazyLock<Vec<IndexedRoad>> = LazyLock::new(|| {
    let raw: Vec<Road> =
        serde_json::from_str(include_str!("../../../../data/roads/historical/hanoi.json"))
            .expect("Hanoi historical street geometry");
    raw.into_iter()
        .map(|road| {
            let (mut min_x, mut min_y) = (i32::MAX, i32::MAX);
            let (mut max_x, mut max_y) = (i32::MIN, i32::MIN);
            for &[x, y] in &road.points {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
            IndexedRoad {
                bounds: [min_x, min_y, max_x, max_y],
                road,
            }
        })
        .collect()
});

pub fn routes(
    source: &SettlementSource,
    key: SettlementTileKey,
    year: YearCe,
) -> Vec<&'static Road> {
    if year >= f64::from(timefly_core::deep_time::PRESENT_YEAR_CE) {
        return Vec::new();
    }
    let mut out: Vec<&'static Road> = source
        .works
        .landmarks()
        // Include the same road halo as the pack reader. The longest
        // reconstructed approach extends less than 500 m past the model.
        .filter(|p| key.distance_m(p.centre) <= p.half.length() + SITE_REACH_M + 500.)
        .flat_map(|p| ROUTES.get(&p.entry.id).into_iter().flatten())
        .filter(|road| road.start <= year && year < road.end)
        .collect();
    let (lat, lon, dy, _) = crate::survey::neighbourhood(source, key);
    if (39.85..=39.97).contains(&lat) && (116.32..=116.46).contains(&lon) {
        let dx = dy / lat.to_radians().cos().max(0.1);
        let min_x = ((lon - dx) * 1e7).floor() as i32;
        let max_x = ((lon + dx) * 1e7).ceil() as i32;
        let min_y = ((lat - dy) * 1e7).floor() as i32;
        let max_y = ((lat + dy) * 1e7).ceil() as i32;
        for entry in BEIJING_ROADS.iter() {
            let [bx0, by0, bx1, by1] = entry.bounds;
            if bx1 >= min_x
                && bx0 <= max_x
                && by1 >= min_y
                && by0 <= max_y
                && entry.road.start <= year
                && year < entry.road.end
            {
                out.push(&entry.road);
            }
        }
    }
    if (20.99..=21.07).contains(&lat) && (105.80..=105.89).contains(&lon) {
        let dx = dy / lat.to_radians().cos().max(0.1);
        let min_x = ((lon - dx) * 1e7).floor() as i32;
        let max_x = ((lon + dx) * 1e7).ceil() as i32;
        let min_y = ((lat - dy) * 1e7).floor() as i32;
        let max_y = ((lat + dy) * 1e7).ceil() as i32;
        for entry in HANOI_ROADS.iter() {
            let [bx0, by0, bx1, by1] = entry.bounds;
            if bx1 >= min_x
                && bx0 <= max_x
                && by1 >= min_y
                && by0 <= max_y
                && entry.road.start <= year
                && year < entry.road.end
            {
                out.push(&entry.road);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_victoria_falls_road_follows_the_widening_and_hands_off_at_present() {
        use crate::test_support::flat_source_at;
        let mut source = flat_source_at(-17.928294, 25.8571538, 760.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let nearby = |year| routes(&source, key, year).len();
        assert_eq!(nearby(YearCe(1929.)), 0);
        assert_eq!(nearby(YearCe(1930.)), 2);
        assert_eq!(nearby(YearCe(2025.)), 2);
        assert_eq!(nearby(YearCe(2026.)), 0);
        assert!(routes(&source, SettlementTileKey { ix: 6, iz: 6 }, YearCe(1930.)).is_empty());
        source.works = Default::default();
        assert!(routes(&source, key, YearCe(1930.)).is_empty());
    }

    #[test]
    fn the_old_bridge_has_no_approach_during_the_mostar_gap() {
        let roads = &ROUTES["crossing-stari-most"];
        let count = |y| roads.iter().filter(|r| r.start <= y && y < r.end).count();
        assert_eq!(count(1992.), 2);
        assert_eq!(count(1993.), 0);
        assert_eq!(count(2004.), 2);
    }

    #[test]
    fn dated_approaches_are_local_and_finish_before_the_modern_survey() {
        let mut ids = std::collections::HashSet::new();
        let table = timefly_core::landmarks::table::shipped();
        for (id, roads) in ROUTES.iter() {
            let site = table.entries.iter().find(|e| &e.id == id).unwrap();
            let [lat, lon] = site.anchor;
            for r in roads {
                assert!(ids.insert(r.id));
                assert!(r.start < r.end && r.end <= 2026.);
                assert!(r.width > 0. && r.crossing == 0 && r.conjectural == 1);
                assert!(r.points.len() >= 2 && r.points.windows(2).all(|p| p[0] != p[1]));
                for &[x, y] in &r.points {
                    assert!(
                        (f64::from(y) * 1e-7 - lat).abs() < 0.08
                            && (f64::from(x) * 1e-7 - lon).abs() < 0.12,
                        "{id}"
                    );
                }
            }
        }
    }

    #[test]
    fn beijing_historical_streets_cover_1776_to_1991_and_hand_off_at_present() {
        use crate::test_support::flat_source_at;
        let mut ids: std::collections::HashSet<u64> =
            ROUTES.values().flatten().map(|r| r.id).collect();
        for entry in BEIJING_ROADS.iter() {
            let r = &entry.road;
            assert!(ids.insert(r.id), "duplicate road id {}", r.id);
            assert!(r.start < r.end && r.end <= 2026.);
            assert!(r.width > 0. && r.crossing == 0 && r.conjectural == 0);
            assert!(r.points.len() >= 2 && r.points.windows(2).all(|p| p[0] != p[1]));
        }

        let central = flat_source_at(39.908, 116.391, 45.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        assert_eq!(routes(&central, key, YearCe(1300.)).len(), 0);
        for year in [1776., 1929., 1950., 1991.] {
            assert!(
                !routes(&central, key, YearCe(year)).is_empty(),
                "expected historic streets at central Beijing in {year}"
            );
        }
        assert_eq!(routes(&central, key, YearCe(2026.)).len(), 0);

        let north_ring2 = flat_source_at(39.948, 116.391, 45.);
        let ring2_in = |year| {
            routes(&north_ring2, key, year)
                .into_iter()
                .filter(|r| r.start == 1992.)
                .count()
        };
        assert_eq!(ring2_in(YearCe(1950.)), 0);
        assert_eq!(ring2_in(YearCe(1991.)), 0);
        assert!(ring2_in(YearCe(1992.)) > 0);
        assert!(ring2_in(YearCe(2025.)) > 0);
        assert_eq!(ring2_in(YearCe(2026.)), 0);
    }

    #[test]
    fn hanoi_historical_streets_distinguish_old_quarter_and_french_quarter() {
        use crate::test_support::flat_source_at;
        let mut ids: std::collections::HashSet<u64> =
            ROUTES.values().flatten().map(|r| r.id).collect();
        for entry in HANOI_ROADS.iter() {
            let r = &entry.road;
            assert!(ids.insert(r.id), "duplicate road id {}", r.id);
            assert!(r.start < r.end && r.end <= 2026.);
            assert!(r.width > 0. && r.crossing == 0 && r.conjectural == 0);
            assert!(r.points.len() >= 2 && r.points.windows(2).all(|p| p[0] != p[1]));
        }
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let old_q = flat_source_at(21.036, 105.850, 12.);
        assert!(routes(&old_q, key, YearCe(1300.)).is_empty());
        assert!(!routes(&old_q, key, YearCe(1776.)).is_empty());
        assert!(!routes(&old_q, key, YearCe(1929.)).is_empty());
        assert!(routes(&old_q, key, YearCe(2026.)).is_empty());

        let french_q = flat_source_at(21.022, 105.852, 12.);
        let fq_in = |year| {
            routes(&french_q, key, year)
                .into_iter()
                .filter(|r| r.start == 1888.)
                .count()
        };
        assert_eq!(fq_in(YearCe(1776.)), 0);
        assert!(fq_in(YearCe(1929.)) > 0);
        assert!(fq_in(YearCe(1991.)) > 0);
        assert_eq!(fq_in(YearCe(2026.)), 0);
    }
}
