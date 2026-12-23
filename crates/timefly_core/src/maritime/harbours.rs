//! Harbours (M5 plan Task 20): where a settlement at water moors its boats.
//!
//! - **The shore** ([`shore`]): along [`SHORE_RAYS`] rays from the settlement's centre, every
//!   [`SHORE_STEP_M`] out to its layout's radius plus [`SHORE_REACH_M`], the first point on water a
//!   boat can lie in: a river's channel at least [`MIN_RIVER_HALF_M`] either side of it, or standing
//!   water at least [`MIN_STANDING_M`] deep. The nearest such point over all rays is the shore, with
//!   the ray's direction pointing out over the water. A settlement with none moors nothing.
//! - **The berths** ([`berths`]): along the shore (across the ray), one hull length and a third
//!   apart and centred on the shore point, each moved out from the shore point until its hull lies
//!   in water deep and wide enough for it ([`berth_fits`]), and dropped where no point within
//!   [`MAX_BERTH_OUT_M`] fits. Each lies along the shore, bow alternating. A hull no deeper
//!   than [`BEACHED_DRAFT_M`] (canoes, skiffs, reed boats, quffas) is then brought back in
//!   toward the land while it still floats (water at least its draft deep, no clearance), as
//!   far as [`MAX_BEACH_IN_M`]: such boats were run up to the water's edge, not anchored out
//!   where the shore search first finds [`MIN_STANDING_M`] of water (Lenape dugouts at
//!   Sapohanikan lay 50–100 m off the beach).

use bevy_math::DVec2;

use super::Hull;
use super::drawn::{DrawnWater, drawn_water_at};

use crate::region::grid::RegionGrid;
use crate::terrain::blended_water;

/// The shore search's rays, its step (m) and its reach (m) past the layout's radius.
pub const SHORE_RAYS: usize = 32;
pub const SHORE_STEP_M: f64 = 20.0;
pub const SHORE_REACH_M: f64 = 2_000.0;
/// A shore point's river channel must be this wide either side (m), its standing water this deep
/// (m).
pub const MIN_RIVER_HALF_M: f64 = 4.0;
pub const MIN_STANDING_M: f64 = 1.5;
/// A berth may lie at most this far (m) out from the shore point: a small boat finds water close
/// in, while a deep-draught ship rides at anchor out in the stream, as carracks did off Belém.
pub const MAX_BERTH_OUT_M: f64 = 2_000.0;
/// A berth's water must be this much deeper than the hull's draft (m).
pub const BERTH_CLEARANCE_M: f64 = 0.5;
/// A berth is searched outward this often (m).
const BERTH_STEP_M: f64 = 5.0;
/// A hull drawing no more than this (m) lies in at the water's edge (module docs), at most
/// this far (m) in from where it first fit.
pub const BEACHED_DRAFT_M: f64 = 0.4;
pub const MAX_BEACH_IN_M: f64 = 300.0;

/// The drawn water at a point as a berth reads it: its kind and its depth (m), the water's
/// thickness over the ground (no more than zero where the ground rises through it, as at a
/// river's banks, where the water is not drawn).
pub type WaterAt<'a> = &'a dyn Fn(DVec2) -> (DrawnWater, f64);

/// The drawn water at local `p` in `grid` and its depth (m), as [`WaterAt`] reads it.
pub fn drawn_water_depth(grid: &RegionGrid, p: DVec2) -> (DrawnWater, f64) {
    let w = drawn_water_at(grid, p);
    let depth = match w {
        DrawnWater::Dry => 0.0,
        _ => f64::from(blended_water(grid, p.x, p.y).thickness_m),
    };
    (w, depth)
}

/// A settlement's shore (module docs): the point and the unit direction out over the water,
/// and whether the water there stands (the sea or a lake) or flows (a river).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Shore {
    pub at_m: DVec2,
    pub out: DVec2,
    pub standing: bool,
}

/// Whether a boat could lie at a point (module docs), and whether its water stands.
fn mooring_water(sample: (DrawnWater, f64)) -> Option<bool> {
    match sample {
        (DrawnWater::River { ribbon_m }, depth)
            if f64::from(ribbon_m) >= MIN_RIVER_HALF_M && depth > 0.0 =>
        {
            Some(false)
        }
        (DrawnWater::Standing, depth) if depth >= MIN_STANDING_M => Some(true),
        _ => None,
    }
}

/// The shore of a settlement centred at `centre` (region-local) whose layout reaches `radius_m`
/// (module docs).
pub fn shore(water: WaterAt, centre: DVec2, radius_m: f64) -> Option<Shore> {
    let reach = radius_m + SHORE_REACH_M;
    let steps = (reach / SHORE_STEP_M).ceil() as usize;
    let mut best: Option<(f64, Shore)> = None;
    for k in 0..SHORE_RAYS {
        let out = DVec2::from_angle(std::f64::consts::TAU * k as f64 / SHORE_RAYS as f64);
        for s in 0..=steps {
            let r = s as f64 * SHORE_STEP_M;
            if best.is_some_and(|(b, _)| r >= b) {
                break;
            }
            let p = centre + out * r;
            if let Some(standing) = mooring_water(water(p)) {
                best = Some((
                    r,
                    Shore {
                        at_m: p,
                        out,
                        standing,
                    },
                ));
                break;
            }
        }
    }
    best.map(|(_, s)| s)
}

/// A surveyed waterfront needs both land and navigable water within 80 m of its
/// mapped edge. A point out at sea cannot become a harbour after a coastline change.
pub fn mapped_shore(water: WaterAt, centre: DVec2) -> Option<Shore> {
    let sample = water(centre);
    let mut land = (sample.1 <= 0.).then_some(centre);
    let mut wet = mooring_water(sample).map(|standing| (centre, standing));
    for r in [10., 25., 50., 80.] {
        for i in 0..8 {
            let dir = DVec2::from_angle(i as f64 * std::f64::consts::FRAC_PI_4);
            let p = centre + dir * r;
            let sample = water(p);
            if sample.1 <= 0. {
                land.get_or_insert(p);
            } else if wet.is_none()
                && let Some(standing) = mooring_water(sample)
            {
                wet = Some((p, standing));
            }
            if let (Some(dry), Some((at_m, standing))) = (land, wet) {
                return Some(Shore {
                    at_m,
                    out: (at_m - dry).normalize(),
                    standing,
                });
            }
        }
    }
    None
}

/// Whether a hull `hull` lying at `at` along `along` (unit) fits the water: its ends and its
/// sides' midpoints are all on drawn water at least the draft plus [`BERTH_CLEARANCE_M`] deep, on
/// a river inside its channel too. The depth is the water's thickness over the ground: inside a
/// river's ribbon the bank still rises through the shallows (a 3.5 m-draught ship moored in
/// under a metre at Nanjing looked beached, the waterline hidden behind its hull).
pub fn berth_fits(water: WaterAt, hull: &Hull, at: DVec2, along: DVec2) -> bool {
    fits_with(water, hull, at, along, BERTH_CLEARANCE_M)
}

/// Whether `hull` at `at` along `along` lies on water at least its draft plus `clearance` deep
/// ([`berth_fits`]).
fn fits_with(water: WaterAt, hull: &Hull, at: DVec2, along: DVec2, clearance: f64) -> bool {
    let half_l = along * (hull.length_m / 2.0);
    let half_b = along.perp() * (hull.beam_m / 2.0 + 1.0);
    [at, at + half_l, at - half_l, at + half_b, at - half_b]
        .iter()
        .all(|&p| match water(p) {
            (DrawnWater::River { ribbon_m }, depth) => {
                ribbon_m >= 0.0 && depth >= hull.draft_m + clearance
            }
            (DrawnWater::Standing, depth) => depth >= hull.draft_m + clearance,
            (DrawnWater::Dry, _) => false,
        })
}

/// A moored boat: where it lies (region-local) and its heading (unit).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Berth {
    pub at_m: DVec2,
    pub heading: DVec2,
}

/// Up to `count` berths for `hull` along `shore` (module docs).
pub fn berths(water: WaterAt, shore: &Shore, hull: &Hull, count: u32) -> Vec<Berth> {
    berths_avoiding(water, shore, hull, count, MAX_BERTH_OUT_M, |_, _| true)
}

/// Search along the shore while keeping the entire hull clear of mapped piers,
/// including when a shallow-draft boat comes back toward the beach.
pub fn berths_avoiding(
    water: WaterAt,
    shore: &Shore,
    hull: &Hull,
    count: u32,
    reach: f64,
    clear: impl Fn(DVec2, DVec2) -> bool,
) -> Vec<Berth> {
    let along = shore.out.perp();
    let spacing = hull.length_m * 4.0 / 3.0;
    let steps = (reach / BERTH_STEP_M) as usize;
    (0..count)
        .filter_map(|k| {
            let offset = (f64::from(k) - f64::from(count - 1) / 2.0) * spacing;
            let base = shore.at_m + along * offset;
            let mut at = (0..=steps)
                .map(|s| base + shore.out * (s as f64 * BERTH_STEP_M))
                .find(|&p| berth_fits(water, hull, p, along) && clear(p, along))?;
            if hull.draft_m <= BEACHED_DRAFT_M {
                at = (1..=(MAX_BEACH_IN_M / BERTH_STEP_M) as usize)
                    .map(|s| at - shore.out * (s as f64 * BERTH_STEP_M))
                    .take_while(|&p| fits_with(water, hull, p, along, 0.0) && clear(p, along))
                    .last()
                    .unwrap_or(at);
            }
            let heading = if k % 2 == 0 { along } else { -along };
            Some(Berth { at_m: at, heading })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn mapped_port_requires_both_sides_of_the_dated_shore() {
        let water = |p: DVec2| {
            if p.x >= 0. {
                (DrawnWater::Standing, 3.)
            } else {
                (DrawnWater::Dry, 0.)
            }
        };
        for x in [-30., 30.] {
            let shore = mapped_shore(&water, DVec2::new(x, 0.)).unwrap();
            assert!(shore.standing && shore.out.x > 0. && shore.at_m.x >= 0.);
        }
        for x in [-100., 100.] {
            assert!(mapped_shore(&water, DVec2::new(x, 0.)).is_none());
        }
    }

    use super::*;

    const BOAT: Hull = Hull {
        length_m: 10.0,
        beam_m: 3.0,
        draft_m: 0.8,
    };

    /// The sea beyond x = 300 m, deepening 1 m per 20 m out.
    fn sea(p: DVec2) -> (DrawnWater, f64) {
        if p.x > 300.0 {
            (DrawnWater::Standing, (p.x - 300.0) / 20.0)
        } else {
            (DrawnWater::Dry, 0.0)
        }
    }

    #[test]
    fn berths_remain_seaward_of_a_pier_when_beaching() {
        let s = shore(&sea, DVec2::ZERO, 100.).unwrap();
        let hull = Hull {
            draft_m: 0.25,
            ..BOAT
        };
        let free = |p: DVec2, _| p.x - hull.beam_m * 0.5 > 365.;
        let found = berths_avoiding(&sea, &s, &hull, 1, 120., free);
        assert_eq!(found.len(), 1);
        assert!(free(found[0].at_m, found[0].heading));
        assert!(berths_avoiding(&sea, &s, &hull, 1, 10., free).is_empty());
    }

    #[test]
    fn the_shore_is_the_nearest_water_a_boat_can_lie_in() {
        let s = shore(&sea, DVec2::ZERO, 100.0).expect("a shore");
        assert!(s.standing);
        assert!((s.out - DVec2::X).length() < 1e-9, "{:?}", s.out);
        // The first 20 m step at least 1.5 m deep: 340 m out.
        assert!((s.at_m.x - 340.0).abs() < 1e-6, "{:?}", s.at_m);
        // Too far from the water.
        assert_eq!(shore(&sea, DVec2::new(-3_000.0, 0.0), 100.0), None);
    }

    #[test]
    fn berths_lie_along_the_shore_in_water_that_fits_them() {
        let s = shore(&sea, DVec2::ZERO, 100.0).unwrap();
        let b = berths(&sea, &s, &BOAT, 4);
        assert_eq!(b.len(), 4);
        for berth in &b {
            assert!(berth_fits(&sea, &BOAT, berth.at_m, berth.heading));
            assert!(berth.heading.x.abs() < 1e-9, "along the shore");
            assert!(berth.at_m.x - s.at_m.x <= MAX_BERTH_OUT_M);
        }
        // One hull length and a third apart.
        let gap = (b[1].at_m.y - b[0].at_m.y).abs();
        assert!((gap - 40.0 / 3.0).abs() < 1e-6, "{gap}");
        // A hull too deep for the shallows within reach finds no berth.
        let deep = Hull {
            draft_m: 120.0,
            ..BOAT
        };
        assert!(berths(&sea, &s, &deep, 2).is_empty());
    }

    #[test]
    fn a_canoe_lies_in_at_the_waters_edge() {
        let canoe = Hull {
            length_m: 7.0,
            beam_m: 0.7,
            draft_m: 0.25,
        };
        let s = shore(&sea, DVec2::ZERO, 100.0).unwrap();
        let b = berths(&sea, &s, &canoe, 2);
        assert_eq!(b.len(), 2);
        for berth in &b {
            // Afloat (0.25 m of water from x = 305 m, its landward side 1.35 m in) within a
            // step of the edge, and well in from the shore point (340 m), where a ship anchors.
            let x = berth.at_m.x;
            assert!((306.0..=311.0).contains(&x), "{x}");
            assert!(sea(berth.at_m).1 >= canoe.draft_m);
        }
        // A ship still keeps its clearance out at the shore point.
        let ship = berths(&sea, &s, &BOAT, 1);
        assert!(ship[0].at_m.x >= 340.0 - 1e-9, "{:?}", ship[0]);
    }

    #[test]
    fn a_river_bank_moors_in_its_channel() {
        // A river 60 m wide along z = 200.
        let river = |p: DVec2| {
            let r = 30.0 - (p.y - 200.0).abs();
            if r >= 0.0 {
                (DrawnWater::River { ribbon_m: r as f32 }, 2.0)
            } else {
                (DrawnWater::Dry, 0.0)
            }
        };
        let s = shore(&river, DVec2::ZERO, 100.0).expect("the bank");
        assert!(!s.standing);
        let b = berths(&river, &s, &BOAT, 2);
        assert_eq!(b.len(), 2);
        assert!(b.iter().all(|x| (x.at_m.y - 200.0).abs() <= 30.0));
    }

    /// Berths are centred on the shore's point, and take turns to face each way along it.
    #[test]
    fn berths_straddle_the_shore_point_and_face_alternate_ways() {
        let s = shore(&sea, DVec2::ZERO, 100.0).unwrap();
        for count in 1..=4 {
            let b = berths(&sea, &s, &BOAT, count);
            assert_eq!(b.len(), count as usize);
            let mean = b.iter().map(|b| b.at_m.y - s.at_m.y).sum::<f64>() / f64::from(count);
            assert!(mean.abs() < 1e-9, "{count}: {mean}");
            assert!(b.windows(2).all(|w| w[0].heading == -w[1].heading));
        }
    }

    /// A hull needs its draft and the clearance under all of it: bow, stern and both sides.
    #[test]
    fn a_berth_needs_depth_under_the_whole_hull_and_the_rivers_channel() {
        let need = BOAT.draft_m + BERTH_CLEARANCE_M;
        let deep = |depth: f64| move |_: DVec2| (DrawnWater::Standing, depth);
        assert!(berth_fits(&deep(need + 1e-6), &BOAT, DVec2::ZERO, DVec2::X));
        assert!(!berth_fits(
            &deep(need - 1e-6),
            &BOAT,
            DVec2::ZERO,
            DVec2::X
        ));
        // Dry just inside each of its ends and sides in turn.
        let reach = [BOAT.length_m / 2.0, BOAT.beam_m / 2.0 + 1.0];
        for (dir, r) in [
            (DVec2::X, reach[0]),
            (DVec2::NEG_X, reach[0]),
            (DVec2::Y, reach[1]),
            (DVec2::NEG_Y, reach[1]),
        ] {
            let edge = |at: f64| {
                move |p: DVec2| {
                    if p.dot(dir) > at {
                        (DrawnWater::Dry, 0.0)
                    } else {
                        (DrawnWater::Standing, 9.0)
                    }
                }
            };
            assert!(
                !berth_fits(&edge(r - 0.01), &BOAT, DVec2::ZERO, DVec2::X),
                "{dir}"
            );
            assert!(
                berth_fits(&edge(r + 0.01), &BOAT, DVec2::ZERO, DVec2::X),
                "{dir}"
            );
        }
        // On a river: in the channel, and deep enough there.
        let river =
            |ribbon_m: f32, depth: f64| move |_: DVec2| (DrawnWater::River { ribbon_m }, depth);
        assert!(berth_fits(&river(0.0, 9.0), &BOAT, DVec2::ZERO, DVec2::X));
        assert!(!berth_fits(&river(-0.1, 9.0), &BOAT, DVec2::ZERO, DVec2::X));
        assert!(berth_fits(
            &river(5.0, need + 1e-6),
            &BOAT,
            DVec2::ZERO,
            DVec2::X
        ));
        assert!(!berth_fits(
            &river(5.0, need - 1e-6),
            &BOAT,
            DVec2::ZERO,
            DVec2::X
        ));
    }
}
