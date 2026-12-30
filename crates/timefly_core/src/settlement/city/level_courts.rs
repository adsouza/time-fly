//! The mapped courts ([`super::courts`]) laid level (Tony, 2026-12-28, of Riverside Park's tennis
//! courts: "they look like they are on a slight slope … but in reality they are probably not
//! sloped"): each block of courts is cut and filled at the mean of the ground under it, with a
//! bank round it down or up to the land ([`LevelGround`]).
//!
//! Blocks less than [`JOINED_M`] apart at nearly the same height share one level, as a park's rows
//! do; otherwise a bank ends where the next block begins, so every court stays flat. Under a pool
//! the level ground is dug out ([`pit`]), so that people can stand in its water.

use std::collections::HashMap;

use crate::deep_time::CalendarYear;
use crate::region::grid::{MAX_GRADED_STEP_M, RegionGrid};
use crate::region::ground_feature::GroundFeature;
use crate::region::level_ground::LevelGround;
use crate::settlement::city::civic::{Ground, Marks};
use crate::settlement::city::courts::{DECK_M, FREEBOARD_M};
use crate::settlement::layout::OrientedRect;
use crate::settlement::sites::drawn_water;
use crate::terrain::blended_height_m;

/// How far (m) level ground goes on past the courts where there is room: the terrain is drawn in
/// quads 2.3 m wide from about 100 m off, and a bank from the court's own edge drew it as a row of
/// teeth (Riverside Park, 2026-12-28).
const EDGE_M: f64 = 2.5;
/// The mean slope (rise over run) of the banks: gentle, for the same reason.
const BANK_GRADE: f64 = 0.25;
/// The least and most width (m) of a bank.
const BANK_M: [f64; 2] = [1.0, 16.0];
/// Blocks nearer than this (m), and less than [`JOINED_STEP_M`] apart in height, share a level.
const JOINED_M: f64 = 2.5;
const JOINED_STEP_M: f64 = 1.5;
/// How far (m) a pool's pit reaches under its floor and past its walls: the walls and the deck,
/// which are built, hide where it ends.
const UNDER_M: f64 = 0.3;
const PAST_M: f64 = 0.3;
/// The blocks are looked up by cells of this side (m), wider than any reaches.
const CELL_M: f64 = 256.0;

/// Lays the region's courts level, at the one stop that draws them.
pub fn lay(grid: &mut RegionGrid) {
    if grid.spec.snapshot.year() != CalendarYear::PRESENT
        || grid.inner.spacing_m() > MAX_GRADED_STEP_M
    {
        return;
    }
    let basis = grid.spec.frame().basis();
    let grounds =
        super::courts::region_courts(super::courts::shipped(), &basis, grid.inner.size_m / 2.0);
    let pads = levelled(&grounds, |[x, z]| {
        drawn_water(grid, x, z)
            .is_none()
            .then(|| f64::from(blended_height_m(grid, x, z)))
    });
    grid.inner.set_level_ground(LevelGround::new(pads));
}

/// One block and the ground under it.
struct Block {
    rect: OrientedRect,
    /// How deep (m) the water is, if it is a pool.
    water_m: Option<f64>,
    mean_m: f64,
    /// The lowest and highest ground (m) at its edge and middle.
    span_m: [f64; 2],
}

/// The level grounds of `grounds`, over the land `ground` tells (`None` under water), then the
/// pools' pits. A block of courts that touches water keeps the land's own ground; a pool only has to
/// have its middle on land, as those by the sea stand on ground made for them.
fn levelled(grounds: &[Ground], ground: impl Fn([f64; 2]) -> Option<f64>) -> Vec<GroundFeature> {
    let blocks: Vec<Block> = grounds
        .iter()
        .filter_map(|g| Block::of(g, &ground))
        .collect();
    let near = neighbours(&blocks);
    let levels = shared_levels(&blocks, &near);
    let pits = blocks.iter().zip(&levels).filter_map(|(b, &l)| pit(b, l));
    blocks
        .iter()
        .enumerate()
        .map(|(k, b)| {
            let level = levels[k];
            let step = (b.span_m[1] - level).max(level - b.span_m[0]).max(0.0);
            // The bank ends where the level ground of the next block at another height begins.
            let room = near[k]
                .iter()
                .filter(|&&(o, _)| levels[o] != level)
                .map(|&(_, gap)| gap)
                .fold(f64::INFINITY, f64::min);
            let edge = ((room - BANK_M[0]) / 2.0).clamp(0.0, EDGE_M);
            let bank = (step / BANK_GRADE)
                .clamp(BANK_M[0], BANK_M[1])
                .min(room - 2.0 * edge);
            GroundFeature::level(
                b.rect.centre.map(|v| v as f32),
                b.rect.half.map(|v| (v + edge) as f32),
                // The rectangle turns the other way.
                -b.rect.yaw as f32,
                level as f32,
                bank as f32,
            )
        })
        .chain(pits)
        .collect()
}

/// What is dug out under a pool whose deck lies at `level`.
fn pit(b: &Block, level: f64) -> Option<GroundFeature> {
    let floor = level - FREEBOARD_M - b.water_m? - UNDER_M;
    Some(GroundFeature::level(
        b.rect.centre.map(|v| v as f32),
        b.rect.half.map(|v| (v - DECK_M + PAST_M) as f32),
        -b.rect.yaw as f32,
        floor as f32,
        1.0,
    ))
}

impl Block {
    fn of(g: &Ground, ground: impl Fn([f64; 2]) -> Option<f64>) -> Option<Block> {
        let rect = &g.rect;
        let water_m = match g.marks {
            Some(Marks::Courts(courts)) => courts.layout.water_m(),
            _ => None,
        };
        let (s, c) = rect.yaw.sin_cos();
        // Its middle first.
        let mut heights = Vec::with_capacity(9);
        for k in [4, 0, 1, 2, 3, 5, 6, 7, 8] {
            let u = (k % 3) as f64 - 1.0;
            let v = (k / 3) as f64 - 1.0;
            let (u, v) = (u * rect.half[0], v * rect.half[1]);
            let there = ground([
                rect.centre[0] + u * c + v * s,
                rect.centre[1] - u * s + v * c,
            ]);
            if there.is_none() && (k == 4 || water_m.is_none()) {
                return None;
            }
            heights.extend(there);
        }
        Some(Block {
            rect: *rect,
            water_m,
            mean_m: heights.iter().sum::<f64>() / heights.len() as f64,
            span_m: [
                heights.iter().copied().fold(f64::INFINITY, f64::min),
                heights.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            ],
        })
    }

    fn reach_m(&self) -> f64 {
        self.rect.half[0].hypot(self.rect.half[1])
    }
}

/// How far apart (m) two rectangles lie: 0 where a corner of one lies in the other.
fn gap_m(a: &OrientedRect, b: &OrientedRect) -> f64 {
    let past = |r: &OrientedRect, other: &OrientedRect| {
        other
            .corners()
            .map(|[x, z]| {
                let [u, v] = r.to_local(x, z);
                (u.abs() - r.half[0])
                    .max(0.0)
                    .hypot((v.abs() - r.half[1]).max(0.0))
            })
            .into_iter()
            .fold(f64::INFINITY, f64::min)
    };
    past(a, b).min(past(b, a))
}

/// Per block, the blocks so near that a bank could meet them, and how far off (m) they lie.
fn neighbours(blocks: &[Block]) -> Vec<Vec<(usize, f64)>> {
    let cell = |b: &Block| b.rect.centre.map(|m| (m / CELL_M).floor() as i64);
    let mut cells: HashMap<[i64; 2], Vec<usize>> = HashMap::new();
    for (k, b) in blocks.iter().enumerate() {
        cells.entry(cell(b)).or_default().push(k);
    }
    blocks
        .iter()
        .enumerate()
        .map(|(k, b)| {
            let [x, z] = cell(b);
            (-1..=1)
                .flat_map(|dx| (-1..=1).map(move |dz| [x + dx, z + dz]))
                .filter_map(|c| cells.get(&c))
                .flatten()
                .filter(|&&o| o != k)
                .filter_map(|&o| {
                    let other = &blocks[o];
                    let [dx, dz] = [0, 1].map(|axis| b.rect.centre[axis] - other.rect.centre[axis]);
                    let most = BANK_M[1] + 2.0 * EDGE_M;
                    (dx.hypot(dz) < b.reach_m() + other.reach_m() + most)
                        .then(|| (o, gap_m(&b.rect, &other.rect)))
                        .filter(|&(_, gap)| gap < most)
                })
                .collect()
        })
        .collect()
}

/// Each block's level (m): its own mean ground, or that of all the blocks joined to it by area.
fn shared_levels(blocks: &[Block], near: &[Vec<(usize, f64)>]) -> Vec<f64> {
    let mut levels = vec![f64::NAN; blocks.len()];
    for first in 0..blocks.len() {
        if !levels[first].is_nan() {
            continue;
        }
        let mut joined = vec![first];
        levels[first] = 0.0;
        let mut next = 0;
        while let Some(&k) = joined.get(next) {
            next += 1;
            for &(o, gap) in &near[k] {
                let step = (blocks[k].mean_m - blocks[o].mean_m).abs();
                if gap < JOINED_M && step < JOINED_STEP_M && levels[o].is_nan() {
                    levels[o] = 0.0;
                    joined.push(o);
                }
            }
        }
        let area = |k: usize| blocks[k].rect.half[0] * blocks[k].rect.half[1];
        let whole: f64 = joined.iter().map(|&k| area(k)).sum();
        let mean = joined
            .iter()
            .map(|&k| blocks[k].mean_m * area(k))
            .sum::<f64>()
            / whole;
        for k in joined {
            levels[k] = mean;
        }
    }
    levels
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::city::courts::{Courts, Layout, Look};
    use crate::settlement::city::fabric::Surface;

    fn laid(layout: Layout, x: f64, z: f64, yaw: f64) -> Ground {
        Ground {
            rect: OrientedRect {
                centre: [x, z],
                half: [18.0, 17.0],
                yaw,
            },
            surface: Surface::Concrete,
            verge_m: 0.0,
            marks: Some(Marks::Courts(Courts {
                layout,
                look: Look::Concrete,
                count: [1, 1],
                fenced: false,
            })),
        }
    }

    fn block(x: f64, z: f64, yaw: f64) -> Ground {
        laid(Layout::Tennis, x, z, yaw)
    }

    /// The land climbs a metre in ten to the east.
    fn slope([x, _]: [f64; 2]) -> Option<f64> {
        Some(20.0 + 0.1 * x)
    }

    fn drawn(pads: &[GroundFeature], [x, z]: [f64; 2]) -> f64 {
        let h = slope([x, z]).unwrap() as f32;
        f64::from(
            LevelGround::new(pads.to_vec())
                .near(x, z)
                .fold(h, |h, p| p.height(x as f32, z as f32, h)),
        )
    }

    /// Every court is flat to its corners, whichever way it is turned, at the mean of its land, and
    /// the land a bank away is untouched.
    #[test]
    fn a_court_on_a_slope_is_level() {
        let court = block(100.0, 50.0, 0.4);
        let pads = levelled(&[court], slope);
        for [x, z] in court.rect.corners().into_iter().chain([court.rect.centre]) {
            assert!((drawn(&pads, [x, z]) - 30.0).abs() < 1e-3, "{x} {z}");
        }
        assert!((drawn(&pads, [150.0, 50.0]) - 35.0).abs() < 1e-3);
    }

    /// Two blocks that touch share a level; two a few metres apart each keep their own, and the
    /// bank of neither runs onto the other.
    #[test]
    fn neighbours_stay_level() {
        let joined = [block(0.0, 0.0, 0.0), block(0.0, 35.0, 0.0)];
        let pads = levelled(&joined, |[_, z]| Some(0.02 * z));
        assert_eq!(pads[0].elevation_m, pads[1].elevation_m);
        // The strip between them is level too.
        assert_eq!(drawn(&pads, [0.0, 17.5]), f64::from(pads[0].elevation_m));
        let apart = [block(0.0, 0.0, 0.0), block(40.0, 0.0, 0.0)];
        let pads = levelled(&apart, slope);
        assert!(pads[1].elevation_m > pads[0].elevation_m + 3.0);
        for (court, pad) in apart.iter().zip(&pads) {
            for c in court.rect.corners() {
                assert!((drawn(&pads, c) - f64::from(pad.elevation_m)).abs() < 1e-3);
            }
        }
    }

    /// A court that reaches into the water keeps the shore's own ground.
    #[test]
    fn a_court_in_the_water_is_left() {
        let wet = |[x, z]: [f64; 2]| (x > 0.0).then(|| slope([x, z]).unwrap());
        assert!(levelled(&[block(10.0, 0.0, 0.0)], wet).is_empty());
        assert_eq!(levelled(&[block(30.0, 0.0, 0.0)], wet).len(), 1);
    }

    /// A pool is dug out under its water, inside a level deck, also where a corner is in a lake.
    #[test]
    fn a_pool_is_dug_out() {
        let pool = laid(Layout::Pool, 0.0, 0.0, 0.4);
        let shore = |[x, z]: [f64; 2]| (x > -1.0).then(|| slope([x, z]).unwrap());
        for pads in [levelled(&[pool], slope), levelled(&[pool], shore)] {
            let deck = drawn(&pads, pool.rect.corners()[0]);
            assert!((19.9..21.5).contains(&deck), "{deck}");
            for c in pool.rect.corners() {
                assert!((drawn(&pads, c) - deck).abs() < 1e-3);
            }
            let deep = deck - drawn(&pads, [0.0, 0.0]);
            assert!((deep - 1.8).abs() < 1e-3, "{deep}");
        }
        let wet = |[x, z]: [f64; 2]| (x > 1.0).then(|| slope([x, z]).unwrap());
        assert!(levelled(&[pool], wet).is_empty());
    }
}
