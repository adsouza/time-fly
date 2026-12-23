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

/// Longitudes and latitudes in 1e-7 degrees: `[min_lon, min_lat, max_lon, max_lat]`.
type Bounds = [i32; 4];

const NOWHERE: Bounds = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];

fn union(a: Bounds, b: Bounds) -> Bounds {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

fn meet(a: Bounds, b: Bounds) -> bool {
    a[2] >= b[0] && a[0] <= b[2] && a[3] >= b[1] && a[1] <= b[3]
}

/// A city's surveyed old streets.
struct CityRoads {
    bounds: Bounds,
    roads: Vec<(Bounds, Road)>,
}

impl CityRoads {
    fn read(name: &str, json: &str) -> CityRoads {
        let raw: Vec<Road> = serde_json::from_str(json)
            .unwrap_or_else(|e| panic!("data/roads/historical/{name}: {e}"));
        let roads: Vec<(Bounds, Road)> = raw
            .into_iter()
            .map(|road| {
                let bounds = road
                    .points
                    .iter()
                    .fold(NOWHERE, |b, &[x, y]| union(b, [x, y, x, y]));
                (bounds, road)
            })
            .collect();
        CityRoads {
            bounds: roads.iter().fold(NOWHERE, |all, (b, _)| union(all, *b)),
            roads,
        }
    }

    /// Its streets of `year` that come within `tile`.
    fn within(&self, tile: Bounds, year: YearCe) -> impl Iterator<Item = &Road> {
        let near = meet(self.bounds, tile);
        self.roads
            .iter()
            .filter(move |(b, r)| near && meet(*b, tile) && r.start <= year && year < r.end)
            .map(|(_, road)| road)
    }
}

static CITIES: LazyLock<[CityRoads; 2]> = LazyLock::new(|| {
    [
        CityRoads::read(
            "beijing.json",
            include_str!("../../../../data/roads/historical/beijing.json"),
        ),
        CityRoads::read(
            "hanoi.json",
            include_str!("../../../../data/roads/historical/hanoi.json"),
        ),
    ]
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
    let dx = dy / lat.to_radians().cos().max(0.1);
    let tile = [
        ((lon - dx) * 1e7).floor() as i32,
        ((lat - dy) * 1e7).floor() as i32,
        ((lon + dx) * 1e7).ceil() as i32,
        ((lat + dy) * 1e7).ceil() as i32,
    ];
    out.extend(CITIES.iter().flat_map(|city| city.within(tile, year)));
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
        for (_, r) in &CITIES[0].roads {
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

    /// A tile whose centre lies past a city's last street still draws the streets it reaches.
    #[test]
    fn tiles_past_the_last_street_keep_the_streets_they_reach() {
        use crate::test_support::flat_source_at;
        let key = SettlementTileKey { ix: 0, iz: 0 };
        for city in CITIES.iter() {
            // The easternmost street, from a tile centred 1.5 km east of it.
            let (b, road) = city.roads.iter().max_by_key(|(b, _)| b[2]).unwrap();
            let lat = f64::from(b[1] / 2 + b[3] / 2) * 1e-7;
            let lon = f64::from(b[2]) * 1e-7 + 1500. / (111_320. * lat.to_radians().cos());
            let found = routes(
                &flat_source_at(lat, lon, 10.),
                key,
                YearCe(road.start.max(1776.)),
            );
            assert!(found.iter().any(|r| r.id == road.id), "road {}", road.id);
        }
    }

    #[test]
    fn hanoi_historical_streets_distinguish_old_quarter_and_french_quarter() {
        use crate::test_support::flat_source_at;
        let mut ids: std::collections::HashSet<u64> =
            ROUTES.values().flatten().map(|r| r.id).collect();
        for (_, r) in &CITIES[1].roads {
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
