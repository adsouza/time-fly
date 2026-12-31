//! The berths of the big cruise ports, with a ship at most of them.
//!
//! - **Where.** `data/ports/cruise_berths.json` (`tools/bakers/bake_cruise_berths.py`) lays each
//!   beside the shore the game draws or OpenStreetMap's piers there. Each has a pier of its own,
//!   joined to the land by a causeway where it stands off it.
//! - **When.** From the year a source gives the port, or at the Present only.
//! - **Which ship.** The largest kind that comes there, of those that sailed by then. Every port's
//!   first berth is taken and one in [`EMPTY_ONE_IN`] of the others is empty.
//!
//! A berth's own axes: `x` along the pier, `y` up from the water, `z` out over it from the pier's
//! edge.

use std::sync::LazyLock;

use bevy_math::DVec2;
use serde::Deserialize;

use super::docks::{Quayside, mix};
use crate::deep_time::CalendarYear;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::grid::RegionSpec;

/// The pier's height over the water and its width (m).
pub const DECK_M: f32 = 3.4;
pub const PIER_M: f32 = 15.0;
/// How far off the pier a ship lies (m).
pub const FENDER_M: f64 = 3.0;
/// How far past the ship's ends the pier goes (m).
const PAST_M: f64 = 8.0;
/// How deep the water at a berth is, and how far past a ship it is so, beside it and at its ends
/// (m).
const DEPTH_M: f64 = 11.5;
const PAST_SHIP_M: [f64; 2] = [30.0, 9.0];
/// How far in from the edge the ground is cut down to a pier that lies on the shore (m).
const GROUND_M: f64 = 26.0;
/// A causeway shorter than this (m) needs none: the pier lies on the shore.
const ASHORE_M: f64 = 14.0;
/// One berth in so many lies empty.
const EMPTY_ONE_IN: u32 = 5;
/// The year that ships first went cruising from Miami all year round.
const FIRST_SHIPS: CalendarYear = CalendarYear(1970);
const M_PER_DEG: f64 = 111_195.0;

/// The largest kind of ship that comes to a berth.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Giant,
    Modern,
    Expedition,
    Sail,
}

/// A type of ship, as `data/culture/maritime.json` has it, and its hull (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ship {
    pub type_id: &'static str,
    pub length_m: f64,
    pub beam_m: f64,
    pub draft_m: f64,
}

const fn of(type_id: &'static str, [length_m, beam_m, draft_m]: [f64; 3]) -> Ship {
    Ship {
        type_id,
        length_m,
        beam_m,
        draft_m,
    }
}

const CLASSIC: Ship = of("classic-cruise-ship", [194.0, 24.0, 6.7]);
const MODERN: Ship = of("cruise-ship", [285.0, 36.0, 8.0]);
const GIANT: Ship = of("giant-cruise-ship", [361.8, 47.4, 9.3]);
const EXPEDITION: Ship = of("expedition-ship", [142.0, 18.0, 4.8]);
const SAIL: Ship = of("sailing-cruise-ship", [134.0, 15.8, 4.1]);

/// Which way a causeway leaves its pier: from the middle of its back, or on past an end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Way {
    Back,
    Ahead,
    Astern,
}

/// A row of the table: the middle of the pier's edge, the bearing out over the water (degrees),
/// whether the ship's prow points along `x` (1) or against it, and the causeway's way and length
/// (m).
#[derive(Clone, Debug, Deserialize)]
struct Row {
    at: [f64; 2],
    out: f64,
    ship: Kind,
    prow: f64,
    way: Way,
    reach: f64,
    from: Option<i32>,
    until: Option<i32>,
    name: String,
}

impl Row {
    fn open(&self, year: CalendarYear) -> bool {
        let opened = self.from.map_or(year == CalendarYear::PRESENT, |from| {
            CalendarYear(from) <= year
        });
        opened && self.until.is_none_or(|until| year < CalendarYear(until))
    }
}

fn rows() -> &'static [Row] {
    static ROWS: LazyLock<Vec<Row>> = LazyLock::new(|| {
        let table = include_str!("../../../../data/ports/cruise_berths.json");
        serde_json::from_str(table).expect("the cruise berths")
    });
    &ROWS
}

/// A berth in a region at its date (region-local, metres east and south).
#[derive(Clone, Debug, PartialEq)]
pub struct CruiseBerth {
    pub seed: u32,
    /// The middle of the pier's edge.
    pub middle: DVec2,
    /// The unit direction out over the water.
    pub out: DVec2,
    /// The ship the berth is for.
    pub ship: Ship,
    /// Which way its prow points (unit).
    pub prow: DVec2,
    pub way: Way,
    /// How far it is to the land (m).
    pub reach_m: f64,
    /// Whether no ship lies here.
    pub empty: bool,
}

/// The ship that lies at a berth for `kind` in a year: `None` before there were cruise ships.
fn ship(kind: Kind, year: CalendarYear, seed: u32) -> Option<Ship> {
    // A port has smaller ships too, and older ones for some years.
    let smaller = seed.is_multiple_of(3);
    match kind {
        Kind::Expedition if year >= CalendarYear(1990) => Some(EXPEDITION),
        Kind::Sail if year >= CalendarYear(1987) => Some(SAIL),
        Kind::Giant if year >= CalendarYear(2009) && !smaller => Some(GIANT),
        _ if year >= CalendarYear(1990) && (year >= CalendarYear(2005) || !smaller) => Some(MODERN),
        _ if year >= FIRST_SHIPS => Some(CLASSIC),
        _ => None,
    }
}

/// The cruise berths of a region at its date.
pub fn for_region(spec: &RegionSpec) -> Vec<CruiseBerth> {
    let year = spec.snapshot.year();
    if year < FIRST_SHIPS {
        return Vec::new();
    }
    let basis = spec.frame().basis();
    let local = |lat: f64, lon: f64| {
        let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
        Some(DVec2::new(x, z))
    };
    let half = crate::region::REGION_SIZE_M / 2.0;
    rows()
        .iter()
        .enumerate()
        .filter(|(_, row)| row.open(year))
        .filter_map(|(id, row)| {
            let [lat, lon] = row.at;
            let middle = local(lat, lon)?;
            if middle.abs().max_element() > half {
                return None;
            }
            let (east, north) = row.out.to_radians().sin_cos();
            let step = 100.0 / M_PER_DEG;
            let ahead = local(
                lat + north * step,
                lon + east * step / lat.to_radians().cos(),
            )?;
            let out = (ahead - middle).normalize();
            let first = id == 0 || rows()[id - 1].name != row.name;
            let seed = mix(id as u32 ^ 0x000C_1BC5);
            // The largest ship always lies at the first berth.
            let ship = ship(row.ship, year, if first { 1 } else { seed })?;
            Some(CruiseBerth {
                seed,
                middle,
                out,
                ship,
                prow: -out.perp() * row.prow,
                way: row.way,
                reach_m: row.reach,
                empty: !first && (seed >> 8).is_multiple_of(EMPTY_ONE_IN),
            })
        })
        .collect()
}

impl CruiseBerth {
    /// The unit direction along the pier: `x`.
    pub fn along(&self) -> DVec2 {
        -self.out.perp()
    }

    /// The ship's middle.
    pub fn ship_at(&self) -> DVec2 {
        self.middle + self.out * (FENDER_M + self.ship.beam_m / 2.0)
    }

    pub fn pier_length_m(&self) -> f64 {
        self.ship.length_m + 2.0 * PAST_M
    }

    /// The middle of a causeway's start at the pier and of its end on the land; `None` where the
    /// pier lies on the shore.
    pub fn causeway(&self) -> Option<[DVec2; 2]> {
        let line = self.middle - self.out * f64::from(PIER_M) / 2.0;
        let (start, towards) = match self.way {
            Way::Back => (line, -self.out),
            Way::Ahead => (
                line + self.along() * self.pier_length_m() / 2.0,
                self.along(),
            ),
            Way::Astern => (
                line - self.along() * self.pier_length_m() / 2.0,
                -self.along(),
            ),
        };
        let land_m = self.reach_m + 12.0;
        (self.reach_m > ASHORE_M).then_some([start, start + towards * land_m])
    }

    /// What it takes of the ground and the water.
    pub fn quayside(&self) -> Quayside {
        let [beside, past] = PAST_SHIP_M;
        let basin = DVec2::new(
            self.ship.length_m / 2.0 + past,
            (FENDER_M + self.ship.beam_m + beside) / 2.0,
        );
        let ground = DVec2::new(self.pier_length_m(), GROUND_M) / 2.0;
        let ashore = self.way == Way::Back && self.reach_m <= ASHORE_M;
        Quayside {
            along: self.along(),
            ground: ashore.then_some((self.middle - self.out * ground.y, ground)),
            // The pier stands on piles.
            filled: false,
            basin: (self.middle + self.out * basin.y, basin),
            depth_m: DEPTH_M.max(self.ship.draft_m + 2.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;

    fn at(lat: f64, lon: f64, year: i32) -> Vec<CruiseBerth> {
        let centre = geo_to_render(latlon_to_geo(lat, lon));
        for_region(&RegionSpec::new(centre, YearsBp::of_year(year), 7))
    }

    #[test]
    fn miami_has_the_ships_of_each_date() {
        let miami = |year| at(25.7765, -80.17, year);
        assert!(miami(1950).is_empty());
        for (year, kind) in [
            (1974, "classic-cruise-ship"),
            (1991, "cruise-ship"),
            (2026, "giant-cruise-ship"),
        ] {
            let berths = miami(year);
            assert!(berths.len() >= 4, "{year}");
            assert!(
                berths.iter().any(|b| b.ship.type_id == kind && !b.empty),
                "{year}"
            );
        }
    }

    #[test]
    fn a_port_without_a_dated_source_shows_at_the_present_only() {
        assert!(at(47.63, -122.384, 1991).is_empty());
        assert!(!at(47.63, -122.384, 2026).is_empty());
        // Venice sent its big ships away in 2021.
        assert!(
            at(45.436, 12.313, 2026)
                .iter()
                .all(|b| b.middle.length() > 3_000.0)
        );
        assert!(
            at(45.436, 12.313, 1991)
                .iter()
                .any(|b| b.middle.length() < 1_500.0)
        );
    }

    #[test]
    fn a_ship_lies_along_its_pier_in_its_own_water() {
        for b in at(18.462, -66.1098, 2026) {
            assert!(b.prow.dot(b.out).abs() < 1e-9);
            let (centre, half) = b.quayside().basin;
            let d = b.ship_at() - centre;
            assert!(d.dot(b.out).abs() + b.ship.beam_m / 2.0 < half.y);
            assert!(d.dot(b.along()).abs() + b.ship.length_m / 2.0 < half.x);
            assert!((b.along().perp() - b.out).length() < 1e-9);
        }
    }

    #[test]
    fn small_ports_have_small_ships() {
        let year = CalendarYear;
        assert_eq!(ship(Kind::Sail, year(1980), 1), Some(CLASSIC));
        assert_eq!(ship(Kind::Sail, year(2000), 1), Some(SAIL));
        assert_eq!(ship(Kind::Expedition, year(2000), 1), Some(EXPEDITION));
        assert_eq!(ship(Kind::Modern, year(2026), 1), Some(MODERN));
        // A third of the ships are the older or the smaller.
        assert_eq!(ship(Kind::Giant, year(2026), 3), Some(MODERN));
        assert_eq!(ship(Kind::Giant, year(1995), 3), Some(CLASSIC));
        assert_eq!(ship(Kind::Giant, year(1969), 1), None);
    }
}
