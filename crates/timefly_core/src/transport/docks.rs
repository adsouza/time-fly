//! Container docks: the quays where cranes lift containers off a ship and onto trucks.
//!
//! - **Where.** `data/ports/quays.json` (`tools/bakers/bake_port_quays.py`) has the straight
//!   quays of OpenStreetMap's container yards, laid along the shore the game draws, each with the
//!   years its dock opened and closed. One that nobody has dated shows at the Present only.
//! - **Berths.** A quay is cut into berths about a ship long. Each lays out its own ship, cranes,
//!   trucks and yard, so a long quay is drawn only as far as it is near. About one in five lies
//!   empty, its cranes with their booms up.
//! - **Work.** Each crane has a strip of the yard to itself: its trucks go round between it and a
//!   yard crane, and what the ship gives up goes back aboard in time ([`cycle`]).
//!
//! A berth's own axes: `x` along the quay, `y` up from the water, `z` out over it from the quay's
//! edge.

use std::sync::LazyLock;

use bevy_math::{DVec2, Vec3};
use serde::Deserialize;

use crate::deep_time::CalendarYear;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::grid::RegionSpec;

pub mod cycle;

/// The quay's height over the water (m).
pub const DECK_M: f32 = 3.4;
/// How deep the water at a berth is (m), and how far out from the quay it is so (m).
pub const DEPTH_M: f64 = 15.0;
pub const BASIN_M: f64 = 80.0;
/// About how long a berth is (m).
const BERTH_M: f64 = 330.0;
/// How far a crane's strip of the yard reaches along the quay (m): six bays of containers.
pub const STRIP_M: f32 = 6.0 * BAY_M;
/// How far apart the bays of 40-foot containers are (m), on a ship and in the yard.
pub const BAY_M: f32 = 14.0;
/// The yard is laid out no deeper than this (m).
const YARD_M: f64 = 330.0;
/// From this year on the biggest ships come.
const BIG_SHIPS_FROM: CalendarYear = CalendarYear(1988);
/// One berth in so many lies empty.
const EMPTY_ONE_IN: u32 = 5;
const M_PER_DEG: f64 = 111_195.0;

/// A row of the table: the middle of the quay's edge, the bearing out over the water (degrees),
/// its length, how deep the yard behind it is (m), the years it opened and closed, and its name.
#[derive(Clone, Debug, Deserialize)]
struct Quay {
    at: [f64; 2],
    out: f64,
    length: f64,
    depth: f64,
    from: Option<i32>,
    until: Option<i32>,
    #[expect(dead_code, reason = "tells a reader of the table which dock it is")]
    name: String,
}

impl Quay {
    /// Whether it is at work in a year.
    fn open(&self, year: CalendarYear) -> bool {
        let opened = self.from.map_or(year == CalendarYear::PRESENT, |from| {
            CalendarYear(from) <= year
        });
        opened && self.until.is_none_or(|until| year < CalendarYear(until))
    }
}

fn quays() -> &'static [Quay] {
    static QUAYS: LazyLock<Vec<Quay>> = LazyLock::new(|| {
        let table = include_str!("../../../../data/ports/quays.json");
        serde_json::from_str(table).expect("the container docks")
    });
    &QUAYS
}

/// A repeatable number for `n` (SplitMix's finish).
pub fn mix(n: u32) -> u32 {
    let n = (n ^ n >> 15).wrapping_mul(0x2C1B_3C6D);
    let n = (n ^ n >> 12).wrapping_mul(0x297A_2D39);
    n ^ n >> 15
}

/// What a quay takes of a region's ground and water, as middles and half sizes along it and out.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Quayside {
    /// The unit direction along it.
    pub along: DVec2,
    /// The ground levelled behind its edge; `None` for a pier off the shore.
    pub ground: Option<(DVec2, DVec2)>,
    /// Whether that ground is filled up to the quay, not only cut down to it.
    pub filled: bool,
    /// The water dredged before it, and how deep (m).
    pub basin: (DVec2, DVec2),
    pub depth_m: f64,
}

/// What every quay of a region takes at its date: the container docks' and the cruise ships'.
pub fn quaysides(spec: &RegionSpec) -> Vec<Quayside> {
    let docks = for_region(spec);
    let berths = super::cruise_berths::for_region(spec);
    let docks = docks.iter().map(Dock::quayside);
    docks.chain(berths.iter().map(|b| b.quayside())).collect()
}

/// A quay in a region at its date (region-local, metres east and south).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Dock {
    pub id: u32,
    /// The middle of its edge.
    pub middle: DVec2,
    /// The unit direction out over the water.
    pub out: DVec2,
    pub length_m: f64,
    pub depth_m: f64,
    /// Whether the biggest ships come.
    big: bool,
}

/// The container docks of a region at its date.
pub fn for_region(spec: &RegionSpec) -> Vec<Dock> {
    let year = spec.snapshot.year();
    if year < CalendarYear(1956) {
        return Vec::new();
    }
    let basis = spec.frame().basis();
    let local = |lat: f64, lon: f64| {
        let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
        Some(DVec2::new(x, z))
    };
    let half = crate::region::REGION_SIZE_M / 2.0;
    quays()
        .iter()
        .enumerate()
        .filter(|(_, q)| q.open(year))
        .filter_map(|(id, q)| {
            let [lat, lon] = q.at;
            let middle = local(lat, lon)?;
            if middle.abs().max_element() > half {
                return None;
            }
            let (east, north) = q.out.to_radians().sin_cos();
            let step = 100.0 / M_PER_DEG;
            let ahead = local(
                lat + north * step,
                lon + east * step / lat.to_radians().cos(),
            )?;
            Some(Dock {
                id: id as u32,
                middle,
                out: (ahead - middle).normalize(),
                length_m: q.length,
                depth_m: q.depth.min(YARD_M),
                big: year >= BIG_SHIPS_FROM,
            })
        })
        .collect()
}

impl Dock {
    /// The unit direction along the quay: [`Berth`]'s `x`.
    pub fn along(&self) -> DVec2 {
        -self.out.perp()
    }

    /// The middle and half sizes, along the quay and out from it, of the ground the dock takes.
    pub fn ground(&self) -> (DVec2, DVec2) {
        let half = DVec2::new(self.length_m, self.depth_m) / 2.0;
        (self.middle - self.out * half.y, half)
    }

    /// The same of the water dredged before it.
    pub fn basin(&self) -> (DVec2, DVec2) {
        let half = DVec2::new(self.length_m, BASIN_M) / 2.0;
        (self.middle + self.out * half.y, half)
    }

    pub fn quayside(&self) -> Quayside {
        Quayside {
            along: self.along(),
            ground: Some(self.ground()),
            filled: true,
            basin: self.basin(),
            depth_m: DEPTH_M,
        }
    }

    /// Its berths, in their order along it.
    pub fn berths(&self) -> impl Iterator<Item = Berth> + '_ {
        let count = (self.length_m / BERTH_M).round().max(1.0) as u32;
        let long = self.length_m / f64::from(count);
        (0..count).map(move |k| {
            let seed = mix(self.id ^ (k << 16) ^ 0x00D0_C5ED);
            let class = if self.big && long >= f64::from(BIG.length + 15.0) {
                BIG
            } else {
                SMALL
            };
            Berth {
                id: self.id << 8 | k,
                seed,
                origin: self.middle
                    + self.along() * (f64::from(k) + 0.5 - f64::from(count) / 2.0) * long,
                along: self.along(),
                out: self.out,
                length_m: long as f32,
                depth_m: self.depth_m as f32,
                class,
                // Every quay has a ship in.
                empty: k > 0 && seed.is_multiple_of(EMPTY_ONE_IN),
            }
        })
    }
}

/// A size of ship, and of the cranes that work it (m).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Class {
    pub length: f32,
    pub beam: f32,
    /// The hatch covers' height over the water, on which the containers on deck stand.
    pub hatch: f32,
    /// How many containers stand abreast on deck, and how high at most.
    pub rows: u32,
    pub tiers: u32,
    /// How many of them, from the quay's side, a crane works through, and how many tiers of them.
    pub work: [u32; 2],
    pub cranes: u32,
    /// Between a crane's rails.
    pub gauge: f32,
    /// The boom's height over the water.
    pub boom: f32,
}

pub const SMALL: Class = Class {
    length: 192.0,
    beam: 29.0,
    hatch: 9.0,
    rows: 10,
    tiers: 3,
    work: [8, 3],
    cranes: 2,
    gauge: 18.0,
    boom: 34.0,
};
pub const BIG: Class = Class {
    length: 300.0,
    beam: 43.0,
    hatch: 13.0,
    rows: 16,
    tiers: 6,
    work: [12, 2],
    cranes: 3,
    gauge: 30.0,
    boom: 48.0,
};

/// A container's height and width (m), and how far apart two abreast stand.
pub const TALL_M: f32 = 2.9;
pub const WIDE_M: f32 = 2.44;
pub const ABREAST_M: f32 = 2.6;
/// How far off the quay a ship lies (m).
const FENDER_M: f32 = 2.0;
/// The rows of a yard crane's stack, and how high it is.
pub const STACK: [u32; 2] = [6, 4];
/// How far from its trucks' lane a yard crane's first row stands (m).
const LANE_M: f32 = 4.4;
/// The crane's rail nearer the water, and the trucks' lane under the crane (m from the edge).
pub const RAIL_M: f32 = -3.5;
pub const QUAY_LANE_M: f32 = -12.0;

/// Room for one ship at a quay, with its cranes and the yard behind it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Berth {
    pub id: u32,
    pub seed: u32,
    /// The middle of its edge (region-local), and the unit directions along it and out.
    pub origin: DVec2,
    pub along: DVec2,
    pub out: DVec2,
    pub length_m: f32,
    pub depth_m: f32,
    pub class: Class,
    /// Whether no ship lies here.
    pub empty: bool,
}

impl Berth {
    /// Region-local `(x, z)` in the berth's own `(x, z)`.
    pub fn local(&self, p: DVec2) -> DVec2 {
        let d = p - self.origin;
        DVec2::new(d.dot(self.along), d.dot(self.out))
    }

    /// The middle of the ship across the quay.
    pub fn ship_z(&self) -> f32 {
        FENDER_M + self.class.beam / 2.0
    }

    /// Where along the berth each crane stands.
    pub fn cranes(&self) -> impl Iterator<Item = f32> + use<> {
        let n = self.class.cranes;
        (0..n).map(move |k| (k as f32 - (n - 1) as f32 / 2.0) * STRIP_M)
    }

    /// The lane where the yard cranes meet the trucks (m from the edge).
    pub fn yard_lane(&self) -> f32 {
        -(self.depth_m - 28.0).clamp(85.0, 150.0)
    }

    /// The middle of the underside of the container in place `(row, tier)` abreast on deck at a
    /// crane.
    pub fn on_deck(&self, x: f32, [row, tier]: [u32; 2]) -> Vec3 {
        let across = row as f32 - (self.class.rows - 1) as f32 / 2.0;
        let y = self.class.hatch + tier as f32 * TALL_M;
        Vec3::new(x, y, self.ship_z() + across * ABREAST_M)
    }

    /// The same in the stack of a yard crane.
    pub fn in_yard(&self, x: f32, [row, tier]: [u32; 2]) -> Vec3 {
        let z = self.yard_lane() - LANE_M - row as f32 * ABREAST_M;
        Vec3::new(x, DECK_M + tier as f32 * TALL_M, z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dock(length_m: f64, big: bool) -> Dock {
        Dock {
            id: 3,
            middle: DVec2::new(100.0, 50.0),
            out: DVec2::new(0.6, 0.8),
            length_m,
            depth_m: 300.0,
            big,
        }
    }

    #[test]
    fn a_quay_is_cut_into_berths_as_long_as_their_ships() {
        for length in [240.0, 400.0, 660.0, 1_570.0, 3_000.0] {
            for big in [false, true] {
                let dock = dock(length, big);
                let berths: Vec<Berth> = dock.berths().collect();
                assert!(!berths[0].empty);
                for b in &berths {
                    assert!(b.length_m > b.class.length + 14.0, "{length} {b:?}");
                    assert!(b.class.cranes as f32 * STRIP_M <= b.length_m);
                    let at = dock.berths().next().unwrap().local(b.origin);
                    assert!(at.y.abs() < 1e-6 && at.x > -1e-6);
                    // Along, up and out are a right-handed set, as the models are built.
                    assert!((b.along.perp() - b.out).length() < 1e-9);
                }
                let whole: f32 = berths.iter().map(|b| b.length_m).sum();
                assert!((f64::from(whole) - length).abs() < 0.1);
            }
        }
    }

    #[test]
    fn docks_come_with_containers() {
        let spec = |year: i32| {
            let at = geo_to_render(latlon_to_geo(40.677, -74.147));
            RegionSpec::new(at, crate::deep_time::YearsBp::of_year(year), 7)
        };
        assert!(for_region(&spec(1950)).is_empty());
        let then = for_region(&spec(1974));
        let now = for_region(&spec(2026));
        assert!(!then.is_empty() && then.len() < now.len());
        assert!(then.iter().all(|d| d.berths().all(|b| b.class == SMALL)));
        assert!(now.iter().any(|d| d.berths().any(|b| b.class == BIG)));
    }

    #[test]
    fn a_dock_closes_in_its_last_year() {
        // Sydney's White Bay, whose container ships moved to Port Botany in 2004.
        let docks = |year: i32| {
            let at = geo_to_render(latlon_to_geo(-33.8638, 151.184));
            let spec = RegionSpec::new(at, crate::deep_time::YearsBp::of_year(year), 7);
            let near = |d: &Dock| d.middle.length() < 1_000.0;
            for_region(&spec).into_iter().filter(near).count()
        };
        assert_eq!(
            (docks(1950), docks(1974), docks(1991), docks(2026)),
            (0, 2, 2, 0)
        );
    }
}
