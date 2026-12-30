//! Made land: ground a city filled out of its harbour, or a polder drained out of the sea, water
//! before the year it was made (2026-12-09, the owner: the shore of New York harbour was today's
//! at every stop; then harbours and big reclamations, starting with the Zuiderzee polders).
//!
//! **Why.** The survey's shore ([`coastmask`](super::coastmask), OpenStreetMap's inside the
//! harbour boxes) is today's. Lower Manhattan's East River shore ran along Pearl Street until
//! the waterfront moved out to Water Street (1730), Front Street (1780) and South Street (1800);
//! its Hudson shore along Greenwich Street, with Battery Park City (finished 1976) and the
//! Battery (from 1855) still river. Drawn with today's shore, 1526 and 1776 stood on a
//! waterfront up to 400 m too far out.
//!
//! **The rule.** `data/hydrology/made_land.json` holds, per piece of made land, the year it was
//! made (`made_ce`, when the fill reached its outer edge) and its outline (`ring`, `[lat, lon]`
//! degrees, its seaward side drawn out past today's shore). Before `made_ce` the outline is
//! water: the survey's land function there is no more than minus the distance to its edge
//! ([`unmade_m`]), so the drawn shore runs along the outline's landward side. A region floods
//! the survey's water over the made ground as it floods any channel the DEM reads as ground.
//! Pieces may nest (Water Street's inside Front Street's); each counts on its own.
//!
//! The Zuiderzee polders (the Wieringermeer 1930, the Noordoostpolder 1942, East Flevoland 1957,
//! South Flevoland 1968) are pieces too: the coast mask holds the IJsselmeer as land, so before
//! its year a polder is the survey's water and floods to sea level over its ground 3 to 5 m below
//! it. Urk, an island until 1939, is cut out of the Noordoostpolder; Schokland, an island until
//! the polder fell dry round it, is a hole in it (`holes`).
//!
//! Water dug out of the land the other way round (`"dug": true`, 2026-12-10): before its year
//! a dug piece is ground, the survey's land function at least the distance into it
//! ([`undug_m`]). Dubai's Water Canal (2016) and the Business Bay reach of the Creek (2007)
//! are dug pieces.
//!
//! Land the sea took is a dug piece too: the delta plain under Abu Qir Bay, with Canopus and
//! Thonis-Heracleion on it, is ground until each part of it sank (500, 742 and 786 CE). It was a
//! marsh a couple of metres high, so its pieces say how high it stood (`land_top_m`,
//! [`low_land_m`]).
//!
//! A river's old bed is a piece whose outline is the whole river, both banks of it (`"river": true`:
//! the Chao Phraya's bends at Bangkok, before its cuts of 1542 and 1636). The survey's distance
//! beside it is to today's shore, a kilometre off, so the ground near its banks counts from them
//! ([`banks_m`]).
//!
//! The outlines are traced from the sources each names (`tools/bakers/trace_made_land.py` for
//! harbour fill, `tools/bakers/trace_polders.py` for the polders, `tools/bakers/trace_canals.py` for
//! dug water, `tools/bakers/trace_amsterdam.py` for Amsterdam's IJ, the lakes drained round it and
//! its dug canals, `tools/bakers/trace_bangkok.py` for the Chao Phraya's cuts and old bends,
//! `tools/bakers/trace_new_orleans.py` for New Orleans' lakefront and the canals
//! dug east and south of it, `tools/bakers/draw_abu_qir_bay.py` for the land lost there).

use std::sync::OnceLock;

use serde::Deserialize;

use super::rings::{METRES_PER_DEG, inside_and_edge_m};
use super::squares::Squares;
use crate::deep_time::CalendarYear;
use crate::table_read::{Fault, ReadError};

/// The shipped made land's JSON.
pub fn made_land_json() -> &'static str {
    crate::packed::packed_text!("hydrology/made_land.json")
}

/// One piece of made land.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    pub id: String,
    pub name: String,
    /// The year (CE) the fill reached the outline's seaward edge; water before it. For a dug
    /// piece, the year the cut was flooded; ground before it.
    pub made_ce: CalendarYear,
    pub source: String,
    /// Water dug out of the land (a canal, a basin) rather than land filled out of the water.
    #[serde(default)]
    pub dug: bool,
    /// A river's old bed, its outline both of its banks: the ground beside it is as far from the
    /// shore as from the outline.
    #[serde(default)]
    pub river: bool,
    /// The most (m) a dug piece's ground stood above the sea, where the elevation grid has only
    /// today's sea floor.
    #[serde(default)]
    pub land_top_m: Option<f64>,
    /// The outline, `[lat, lon]` degrees, not closed (the last point joins the first).
    pub ring: Vec<[f64; 2]>,
    /// Ground inside the outline that is no part of the piece (an old island in a polder), each
    /// ring as `ring` is.
    #[serde(default)]
    pub holes: Vec<Vec<[f64; 2]>>,
    /// `[west, south, east, north]` degrees, from the ring.
    #[serde(skip)]
    bbox: [f64; 4],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[allow(dead_code)]
    comment: String,
    pieces: Vec<Piece>,
}

impl Piece {
    /// `[west, south, east, north]` degrees of the outline.
    pub(crate) fn bbox(&self) -> [f64; 4] {
        self.bbox
    }

    /// How far (m) `(lat, lon)` lies inside the outline, or `None` outside it.
    pub fn inside_m(&self, lat: f64, lon: f64) -> Option<f64> {
        let [w, s, e, n] = self.bbox;
        if !((w..=e).contains(&lon) && (s..=n).contains(&lat)) {
            return None;
        }
        // Inside a hole is outside the piece.
        let rings = std::iter::once(&self.ring).chain(&self.holes);
        let (inside, edge_m) = inside_and_edge_m(rings, lat, lon);
        inside.then_some(edge_m)
    }

    /// `bbox`, with the ground beside a river's old bed that counts its distance from it.
    fn reach(&self) -> [f64; 4] {
        if !self.river {
            return self.bbox;
        }
        let [w, s, e, n] = self.bbox;
        let lat = BANKS_M / METRES_PER_DEG;
        let lon = lat / s.abs().max(n.abs()).to_radians().cos().max(0.01);
        [w - lon, s - lat, e + lon, n + lat]
    }

    /// How far (m) `(lat, lon)` lies outside a river's old bed, or `None` in it or past
    /// [`BANKS_M`].
    fn outside_m(&self, lat: f64, lon: f64) -> Option<f64> {
        let [w, s, e, n] = self.reach();
        if !self.river || !((w..=e).contains(&lon) && (s..=n).contains(&lat)) {
            return None;
        }
        let rings = std::iter::once(&self.ring).chain(&self.holes);
        let (inside, edge_m) = inside_and_edge_m(rings, lat, lon);
        (!inside && edge_m < BANKS_M).then_some(edge_m)
    }

    fn check(&mut self) -> Result<(), Fault> {
        if self.ring.len() < 3
            || self.holes.iter().any(|h| h.len() < 3)
            || self.source.trim().is_empty()
            || self.name.trim().is_empty()
        {
            return Err(Fault::rule("needs three points, a name and a source"));
        }
        if self.land_top_m.is_some_and(|top| !self.dug || top < 1.0) {
            return Err(Fault::rule(
                "only a dug piece's ground has a top, 1 m up or more",
            ));
        }
        if self.river && self.dug {
            return Err(Fault::rule("a river's old bed was filled, not dug"));
        }
        if let Some(p) = std::iter::once(&self.ring)
            .chain(&self.holes)
            .flatten()
            .find(|[lat, lon]| !(-90.0..=90.0).contains(lat) || !(-180.0..=180.0).contains(lon))
        {
            return Err(Fault::Place(format!("{p:?}")));
        }
        let lats = self.ring.iter().map(|p| p[0]);
        let lons = self.ring.iter().map(|p| p[1]);
        self.bbox = [
            lons.clone().fold(f64::INFINITY, f64::min),
            lats.clone().fold(f64::INFINITY, f64::min),
            lons.fold(f64::NEG_INFINITY, f64::max),
            lats.fold(f64::NEG_INFINITY, f64::max),
        ];
        Ok(())
    }
}

/// Parses `{ "comment", "pieces": [{ "id", "name", "made_ce", "source", "ring" }] }`.
pub fn parse(json: &str) -> Result<Vec<Piece>, ReadError> {
    let t: Table = serde_json::from_str(json)?;
    checked(t.pieces)
}

/// Pieces read from another table (a lake's shore box, [`super::lakemap`]), checked as
/// [`parse`] checks them.
pub fn checked(mut pieces: Vec<Piece>) -> Result<Vec<Piece>, ReadError> {
    for p in &mut pieces {
        p.check().map_err(|f| f.at(&p.id))?;
    }
    let mut ids: Vec<&str> = pieces.iter().map(|p| p.id.as_str()).collect();
    ids.sort_unstable();
    if let Some(w) = ids.windows(2).find(|w| w[0] == w[1]) {
        return Err(Fault::Duplicate.at(w[0]));
    }
    Ok(pieces)
}

/// The shipped made land, parsed once. Its tests guarantee it parses.
pub fn shipped() -> &'static [Piece] {
    static PIECES: OnceLock<Vec<Piece>> = OnceLock::new();
    PIECES.get_or_init(|| parse(made_land_json()).expect("the shipped made land parses"))
}

/// Whether a shipped piece may hold a point: where not, no date changes the shore.
pub(super) fn any_near(lat: f64, lon: f64) -> bool {
    static SQUARES: OnceLock<Squares> = OnceLock::new();
    SQUARES
        .get_or_init(|| Squares::of(shipped().iter().map(Piece::reach)))
        .touched(lat, lon)
}

/// How far (m) `(lat, lon)` lies inside made land not yet made in `year` (the most over
/// every such piece holding it), or `None` where none holds it.
pub fn unmade_m(pieces: &[Piece], lat: f64, lon: f64, year: CalendarYear) -> Option<f64> {
    pending(pieces, lat, lon, year, false)
}

/// How far (m) `(lat, lon)` lies inside dug water not yet dug in `year` (the most over
/// every such piece holding it), or `None` where none holds it.
pub fn undug_m(pieces: &[Piece], lat: f64, lon: f64, year: CalendarYear) -> Option<f64> {
    pending(pieces, lat, lon, year, true)
}

/// How far (m) from a river's old bed its banks still tell the distance to the shore: as far as
/// the harbour boxes keep theirs.
const BANKS_M: f64 = 1016.0;

/// How far (m) `(lat, lon)` lies from the nearest river that has not yet left its old bed in
/// `year`, or `None` where none is near.
fn banks_m(pieces: &[Piece], lat: f64, lon: f64, year: CalendarYear) -> Option<f64> {
    pieces
        .iter()
        .filter(|p| p.river && p.made_ce > year)
        .filter_map(|p| p.outside_m(lat, lon))
        .reduce(f64::min)
}

/// The land function `land_m` (m, positive on land) at a point in `year`: no more than minus the
/// distance into made land not yet made there, and no less than the distance into water not yet
/// dug.
pub fn dated_m(pieces: &[Piece], land_m: f64, lat: f64, lon: f64, year: CalendarYear) -> f64 {
    let land_m = match unmade_m(pieces, lat, lon, year) {
        Some(inside) => land_m.min(-inside),
        None => banks_m(pieces, lat, lon, year).map_or(land_m, |off| land_m.min(off)),
    };
    match undug_m(pieces, lat, lon, year) {
        Some(inside) => land_m.max(inside),
        None => land_m,
    }
}

/// How far (m) into a piece its `land_top_m` holds in full, so that no step crosses the land its
/// outline reaches into.
const TOP_BLEND_M: f64 = 60.0;

/// `rise_m`, the height (m) given to land that the elevation grid reads as sea floor, held under
/// the `land_top_m` of a piece not yet dug in `year`. A beach climbs to 13 m before it levels:
/// the marsh round Thonis's lagoon stood in a ring of dunes higher than its temples.
pub fn low_land_m(pieces: &[Piece], rise_m: f64, lat: f64, lon: f64, year: CalendarYear) -> f64 {
    pieces
        .iter()
        .filter(|p| p.dug && p.made_ce > year)
        .filter_map(|p| p.land_top_m.zip(p.inside_m(lat, lon)))
        .map(|(top, inside)| rise_m + (rise_m.min(top) - rise_m) * (inside / TOP_BLEND_M).min(1.0))
        .fold(rise_m, f64::min)
}

fn pending(pieces: &[Piece], lat: f64, lon: f64, year: CalendarYear, dug: bool) -> Option<f64> {
    pieces
        .iter()
        .filter(|p| p.dug == dug && p.made_ce > year)
        .filter_map(|p| p.inside_m(lat, lon))
        .reduce(f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: &str = r#"{"comment": "", "pieces": [
        {"id": "a", "name": "A", "made_ce": 1800, "source": "s",
         "ring": [[40.0, -74.0], [40.0, -73.99], [40.01, -73.99], [40.01, -74.0]]},
        {"id": "b", "name": "B", "made_ce": 1900, "source": "s",
         "ring": [[40.0, -74.0], [40.0, -73.995], [40.01, -73.995], [40.01, -74.0]]}
    ]}"#;

    #[test]
    fn made_land_is_water_before_its_year_and_land_after() {
        let p = parse(SQUARE).unwrap();
        // 0.005° east of the west edge: about 426 m in from it, 426 m from the east edge.
        let (lat, lon) = (40.005, -73.995);
        let d = unmade_m(&p, lat, lon, CalendarYear(1700)).expect("water in 1700");
        assert!((d - 426.0).abs() < 5.0, "{d}");
        // Inside B (made 1900) only on its edge here; well inside it nearer the west.
        assert!(unmade_m(&p, lat, -73.998, CalendarYear(1850)).is_some());
        assert!(unmade_m(&p, lat, -73.992, CalendarYear(1850)).is_none());
        assert_eq!(unmade_m(&p, lat, lon, CalendarYear(1900)), None);
        assert_eq!(unmade_m(&p, 40.02, lon, CalendarYear(1700)), None);
    }

    #[test]
    fn dug_water_is_ground_before_its_year_and_counts_apart_from_fill() {
        let dug = SQUARE.replace(
            r#""source": "s",
         "ring": [[40.0, -74.0], [40.0, -73.99]"#,
            r#""source": "s", "dug": true,
         "ring": [[40.0, -74.0], [40.0, -73.99]"#,
        );
        let p = parse(&dug).unwrap();
        assert!(p[0].dug && !p[1].dug);
        let (lat, lon) = (40.005, -73.992);
        assert!(undug_m(&p, lat, lon, CalendarYear(1700)).is_some());
        assert_eq!(undug_m(&p, lat, lon, CalendarYear(1800)), None);
        // The dug piece is no fill: only B (filled 1900) counts as unmade.
        assert_eq!(unmade_m(&p, lat, lon, CalendarYear(1700)), None);
        assert!(unmade_m(&p, lat, -73.998, CalendarYear(1700)).is_some());
    }

    /// Beside a river's old bed the shore is its bank, not today's a kilometre off.
    #[test]
    fn a_rivers_old_bed_has_banks_of_its_own() {
        let bed = SQUARE.replacen(r#""source": "s","#, r#""source": "s", "river": true,"#, 1);
        let p = parse(&bed).unwrap();
        let land = |lon, year| dated_m(&p, 1016.0, 40.005, lon, CalendarYear(year));
        assert!(
            (land(-73.989, 1700) - 85.0).abs() < 2.0,
            "off its east bank"
        );
        assert!((land(-73.991, 1700) + 85.0).abs() < 2.0, "in the river");
        assert_eq!(land(-73.989, 1800), 1016.0, "it has moved");
        assert_eq!(land(-73.97, 1700), 1016.0, "far from it");
        assert_eq!(dated_m(&p, 20.0, 40.005, -73.989, CalendarYear(1700)), 20.0);
        let dug = bed.replace(r#""river": true"#, r#""river": true, "dug": true"#);
        assert!(parse(&dug).is_err());
    }

    #[test]
    fn a_hole_is_no_part_of_its_piece() {
        let holed = SQUARE.replace(
            r#""ring": [[40.0, -74.0], [40.0, -73.99], [40.01, -73.99], [40.01, -74.0]]}"#,
            r#""ring": [[40.0, -74.0], [40.0, -73.99], [40.01, -73.99], [40.01, -74.0]],
             "holes": [[[40.004, -73.993], [40.004, -73.991], [40.006, -73.991], [40.006, -73.993]]]}"#,
        );
        let p = parse(&holed).unwrap();
        assert_eq!(p[0].holes.len(), 1);
        // In the hole: no piece unmade there (B covers only the west half).
        assert_eq!(unmade_m(&p, 40.005, -73.992, CalendarYear(1700)), None);
        // Beside it, the distance runs to the hole's edge (0.0015° of longitude, about 128 m).
        let d =
            unmade_m(&p, 40.005, -73.9945, CalendarYear(1700)).expect("A's water beside the hole");
        assert!((d - 128.0).abs() < 5.0, "{d}");
    }

    /// The marsh a piece was before it was dug is held low, in full once a little way in.
    #[test]
    fn lost_land_stands_no_higher_than_its_top() {
        let lost = SQUARE.replacen(
            r#""source": "s","#,
            r#""source": "s", "dug": true, "land_top_m": 2,"#,
            1,
        );
        let p = parse(&lost).unwrap();
        let top_m = |rise_m, lon, year| low_land_m(&p, rise_m, 40.005, lon, CalendarYear(year));
        assert_eq!(top_m(13.0, -73.995, 1700), 2.0);
        assert_eq!(top_m(1.2, -73.995, 1700), 1.2);
        assert_eq!(top_m(13.0, -73.995, 1800), 13.0, "gone by then");
        assert_eq!(top_m(13.0, -74.001, 1700), 13.0, "outside");
        // 25 m in from the edge it is on the way down.
        let edge_m = top_m(13.0, -73.9997, 1700);
        assert!((5.0..11.0).contains(&edge_m), "{edge_m}");

        let filled = lost.replace(r#""dug": true, "#, "");
        assert!(parse(&filled).is_err(), "fill has no top");
        let drowned = lost.replace(r#""land_top_m": 2"#, r#""land_top_m": 0.5"#);
        assert!(parse(&drowned).is_err(), "it would lie in the waves");
    }

    #[test]
    fn a_bad_piece_is_refused() {
        assert!(parse(r#"{"comment": "", "pieces": [{"id": "a", "name": "A", "made_ce": 1, "source": "", "ring": [[0,0],[0,1],[1,1]]}]}"#).is_err());
        assert!(parse(r#"{"comment": "", "pieces": [{"id": "a", "name": "A", "made_ce": 1, "source": "s", "ring": [[0,0],[0,1]]}]}"#).is_err());
        let twice = SQUARE.replace(r#""id": "b""#, r#""id": "a""#);
        assert!(parse(&twice).unwrap_err().to_string().contains("twice"));
    }

    #[test]
    fn the_shipped_made_land_parses() {
        assert!(!shipped().is_empty());
    }

    #[test]
    fn delta_work_islands_and_flevoland_polders_appear_in_order() {
        for (lat, lon, year) in [
            (51.6526, 3.7201, 1969),
            (51.6290, 3.6920, 1970),
            (51.6172, 3.6810, 1971),
            (52.740, 5.780, 1942),
            (52.517, 5.594, 1957),
            (52.380, 5.318, 1968),
        ] {
            assert!(
                unmade_m(shipped(), lat, lon, CalendarYear(year - 1)).is_some(),
                "{lat} {lon}"
            );
            assert!(
                unmade_m(shipped(), lat, lon, CalendarYear(year)).is_none(),
                "{lat} {lon}"
            );
        }
    }

    /// Amsterdam's shore by date (2026-12-11, the owner: the IJ was today's at every stop):
    /// the IJ came to the city's waterfront and spread to Velsen until the North Sea Canal, its
    /// islands were made in the 1610s and 1650s, the lakes round it drained from 1612 to 1852.
    #[test]
    fn amsterdams_shore_stands_by_its_dates() {
        let p = shipped();
        let water = |lat, lon, year| unmade_m(p, lat, lon, year).is_some();
        let ground = |lat, lon, year| undug_m(p, lat, lon, year).is_some();
        // The IJ polders at Westpoort and the station islands: water in 1776, made by 1929.
        for (lat, lon) in [(52.405, 4.80), (52.379, 4.900)] {
            assert!(
                water(lat, lon, CalendarYear(1776)) && !water(lat, lon, CalendarYear(1929)),
                "{lat} {lon}"
            );
        }
        // Prinseneiland and Wittenburg: water in 1526, made by 1776; the Dam never.
        for (lat, lon) in [(52.3875, 4.8865), (52.372, 4.925)] {
            assert!(
                water(lat, lon, CalendarYear(1526)) && !water(lat, lon, CalendarYear(1776)),
                "{lat} {lon}"
            );
        }
        assert!(!water(52.373, 4.893, CalendarYear(1526)));
        // The Beemster a lake in 1526, the Haarlemmermeer until 1852, IJburg until the 2000s.
        assert!(water(52.55, 4.91, CalendarYear(1526)) && !water(52.55, 4.91, CalendarYear(1776)));
        assert!(water(52.30, 4.69, CalendarYear(1776)) && !water(52.30, 4.69, CalendarYear(1929)));
        assert!(
            water(52.356, 5.00, CalendarYear(1991)) && !water(52.356, 5.00, CalendarYear(2026))
        );
        // The North Sea Canal's cut through the dunes and the Merwede Canal: ground in 1776.
        for (lat, lon) in [(52.4645, 4.61), (52.33, 5.0164)] {
            assert!(
                ground(lat, lon, CalendarYear(1776)) && !ground(lat, lon, CalendarYear(1929)),
                "{lat} {lon}"
            );
        }
    }

    #[test]
    fn harbour_fill_under_way_in_1857_stands_by_its_stage() {
        let p = shipped();
        let water = |lat, lon, year| unmade_m(p, lat, lon, year).is_some();
        // Filled between the 1776 and 1857 stops: Lower Manhattan out to West Street, the
        // Village's Hudson shore, the East River shipyards below 14th Street, Boston's South End
        // between the Neck and Tremont Street, and Yerba Buena Cove's inner half.
        for (lat, lon) in [
            (40.7150, -74.0118),
            (40.7330, -74.0097),
            (40.7245, -73.9765),
            (42.3420, -71.0718),
            (37.7935, -122.4010),
        ] {
            assert!(
                water(lat, lon, CalendarYear(1776)) && !water(lat, lon, CalendarYear(1857)),
                "{lat} {lon}"
            );
        }
        // Still water in 1857, filled by 1929: the Battery beside Castle Garden, Stuyvesant Cove,
        // the South End beyond Tremont Street and east of the Neck, Yerba Buena Cove beyond Front
        // Street, Harsimus Cove and the head of Darling Harbour.
        for (lat, lon) in [
            (40.7030, -74.0155),
            (40.7320, -73.9730),
            (42.3443, -71.0790),
            (42.3430, -71.0637),
            (37.7945, -122.3955),
            (40.7250, -74.0330),
            (-33.8765, 151.2015),
        ] {
            assert!(
                water(lat, lon, CalendarYear(1857)) && !water(lat, lon, CalendarYear(1929)),
                "{lat} {lon}"
            );
        }
    }

    #[test]
    fn new_orleans_lakefront_and_canals_stand_by_their_dates() {
        let p = shipped();
        let water = |lat, lon, year| unmade_m(p, lat, lon, year).is_some();
        let ground = |lat, lon, year| undug_m(p, lat, lon, year).is_some();
        // The lakefront fill and Shushan Airport: Lake Pontchartrain in 1929, ground by 1991.
        for (lat, lon) in [(30.048, -90.0802), (30.0532, -90.0222)] {
            assert!(
                water(lat, lon, CalendarYear(1929)) && !water(lat, lon, CalendarYear(1991)),
                "{lat} {lon}"
            );
        }
        // The Industrial Canal, dug by 1923.
        assert!(
            ground(30.0088, -90.027, CalendarYear(1776))
                && !ground(30.0088, -90.027, CalendarYear(1929))
        );
        // The Harvey Canal, begun in 1839: ground in 1776, dug by 1929.
        assert!(
            ground(29.8655, -90.068, CalendarYear(1776))
                && !ground(29.8655, -90.068, CalendarYear(1929))
        );
        // The Intracoastal's swamp cut, the Gulf Outlet and the Algiers Canal: ground in 1929.
        for (lat, lon) in [
            (30.0452, -89.8259),
            (29.8932, -89.7625),
            (29.8495, -90.0237),
        ] {
            assert!(
                ground(lat, lon, CalendarYear(1929)) && !ground(lat, lon, CalendarYear(1991)),
                "{lat} {lon}"
            );
        }
        // The French Quarter was never lake or canal.
        assert!(
            !water(29.9584, -90.0644, CalendarYear(1526))
                && !ground(29.9584, -90.0644, CalendarYear(1526))
        );
    }
}
