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
        CityRoads::of(raw)
    }

    fn of(roads: Vec<Road>) -> CityRoads {
        let roads: Vec<(Bounds, Road)> = roads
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
            .filter(move |(b, r)| {
                near && meet(*b, tile) && YearCe(r.start) <= year && year < YearCe(r.end)
            })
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

/// The bridges with a known opening year, each over today's line ([`dated_bridges`]). One outside
/// the mapped streets stands today too.
///
/// [`dated_bridges`]: timefly_core::settlement::city::dated_bridges
static BRIDGES: LazyLock<Bridges> = LazyLock::new(|| {
    #[derive(serde::Deserialize)]
    struct Table {
        rows: Vec<Road>,
    }
    let json = timefly_core::packed::text(timefly_core::settlement::city::dated_bridges::TABLE);
    let mut table: Table = serde_json::from_str(json).expect("the dated bridges");
    // Each point is written as its difference from the last.
    for road in &mut table.rows {
        let mut at = [0; 2];
        for p in &mut road.points {
            at = [at[0] + p[0], at[1] + p[1]];
            *p = at;
        }
    }
    Bridges::of(table.rows)
});

/// The bridges' rows by the squares of the map they lie in: a tile looks only at its own.
struct Bridges {
    roads: Vec<(Bounds, Road)>,
    squares: HashMap<[i32; 2], Vec<usize>>,
}

impl Bridges {
    /// A square's side, in 1e-7 degrees: 0.1 degrees.
    const SIDE: i32 = 1_000_000;

    fn squares(b: Bounds) -> impl Iterator<Item = [i32; 2]> {
        let [w, s, e, n] = b.map(|v| v.div_euclid(Bridges::SIDE));
        (w..=e).flat_map(move |x| (s..=n).map(move |y| [x, y]))
    }

    fn of(rows: Vec<Road>) -> Bridges {
        let CityRoads { roads, .. } = CityRoads::of(rows);
        let mut squares: HashMap<[i32; 2], Vec<usize>> = HashMap::new();
        for (k, (bounds, _)) in roads.iter().enumerate() {
            for square in Bridges::squares(*bounds) {
                squares.entry(square).or_default().push(k);
            }
        }
        Bridges { roads, squares }
    }

    /// The rows of `year` that come within `tile`, in the table's order.
    fn within(&self, tile: Bounds, year: YearCe) -> impl Iterator<Item = &Road> {
        let near: std::collections::BTreeSet<usize> = Bridges::squares(tile)
            .filter_map(|square| self.squares.get(&square))
            .flatten()
            .copied()
            .collect();
        near.into_iter()
            .map(|k| &self.roads[k])
            .filter(move |(b, r)| meet(*b, tile) && YearCe(r.start) <= year && year < YearCe(r.end))
            .map(|(_, road)| road)
    }
}

pub fn routes(
    source: &SettlementSource,
    key: SettlementTileKey,
    year: YearCe,
) -> Vec<&'static Road> {
    let mut out: Vec<&'static Road> = source
        .works
        .landmarks()
        // Include the same road halo as the pack reader. The longest
        // reconstructed approach extends less than 500 m past the model.
        .filter(|p| key.distance_m(p.centre) <= p.half.length() + SITE_REACH_M + 500.)
        .flat_map(|p| ROUTES.get(&p.entry.id).into_iter().flatten())
        .filter(|road| YearCe(road.start) <= year && year < YearCe(road.end))
        .collect();
    let (lat, lon, dy, _) = crate::survey_types::neighbourhood(source, key);
    let dx = dy / lat.to_radians().cos().max(0.1);
    let tile = [
        ((lon - dx) * 1e7).floor() as i32,
        ((lat - dy) * 1e7).floor() as i32,
        ((lon + dx) * 1e7).ceil() as i32,
        ((lat + dy) * 1e7).ceil() as i32,
    ];
    out.extend(CITIES.iter().flat_map(|city| city.within(tile, year)));
    out.extend(BRIDGES.within(tile, year));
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

    /// The decks drawn round `at` in `year`, by their Wikidata number.
    fn decks(at: [f64; 2], year: f64) -> Vec<u64> {
        let source = crate::test_support::flat_source_at(at[0], at[1], 2.);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let roads = routes(&source, key, YearCe(year));
        let mut ids: Vec<u64> = roads
            .iter()
            .filter(|r| r.crossing == 1 && r.id >= FIRST_BRIDGE)
            .map(|r| r.id - FIRST_BRIDGE)
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    const FIRST_BRIDGE: u64 = 1_126_000_000_000_000;

    #[test]
    fn a_bridge_stands_from_the_year_it_opened() {
        // Saint Petersburg's Trinity Bridge, of 1903.
        let trinity = [59.9486, 30.3275];
        assert!(!decks(trinity, 1900.).contains(&TRINITY));
        for year in [1929., 1950., 1991.] {
            assert!(decks(trinity, year).contains(&TRINITY), "{year}");
        }
        // Today the street packs hold it.
        assert!(!decks(trinity, 2026.).contains(&TRINITY));
        // Nanjing's bridge of 1968 lies outside them.
        let nanjing = [32.1156, 118.7400];
        assert!(!decks(nanjing, 1950.).contains(&NANJING));
        for year in [1974., 2026.] {
            assert!(decks(nanjing, year).contains(&NANJING), "{year}");
        }
    }

    const TRINITY: u64 = 2_060_757;
    const NANJING: u64 = 3_082_765;

    #[test]
    fn each_dated_bridge_is_a_line_of_short_steps_with_a_lift_the_game_can_draw() {
        assert!(BRIDGES.roads.len() > 1_000);
        // No tile looks through a long list.
        assert!(BRIDGES.squares.values().all(|rows| rows.len() < 500));
        for (_, road) in &BRIDGES.roads {
            let id = road.id;
            assert!(road.start < road.end && road.end <= 2027., "{id}");
            assert!(road.points.len() >= 2 && road.crossing <= 1, "{id}");
            assert!((1. ..=30.).contains(&road.width), "{id}: {}", road.width);
            assert!((0. ..=45.).contains(&road.rise), "{id}: {}", road.rise);
            for [a, b] in road.points.array_windows() {
                let step = a[1].abs_diff(b[1]);
                assert!(a != b && step < 1_000_000, "{id}: {step}");
            }
        }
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
