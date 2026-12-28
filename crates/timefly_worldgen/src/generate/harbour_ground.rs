//! Lays the fine ground along the shores of harbours and coastal cities ([`FineShore`]) once the
//! works are graded.
//!
//! Their survey ([`coastmask::fine_land_m`]) places a shore to within some 10 m, but the
//! region's texels lie 293 m apart, so all they keep of it is which side each one is on. A cell
//! near the shore gets a page of heights from the survey's distance itself: the ground meets the
//! sea where the survey says, as a quay or a steep bank does, and takes on the texels' own height
//! by [`REJOINED_M`] from the shore.
//!
//! A cell keeps its texels alone where they say more than the survey does: on a river or a lake
//! at another level, on dry land below the sea (a polder's dyke is not in the survey), on ground
//! a work raised out of the water, and in eras whose sea stood elsewhere.

use std::collections::BTreeMap;

use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::hydrology::coastmask::{self, harbours};
use timefly_core::region::BLEND_APRON_TEXELS;
use timefly_core::region::fine_shore::{FineShore, SHORE_CELLS, SHORE_NODES, SHORE_PAGE};
use timefly_core::region::frame::FrameBasis;
use timefly_core::region::grid::{ECOLOGY_WATER_FADE, Field, RegionGrid};
use timefly_core::work::Checkpoint;

/// How steeply the ground leaves the sea's level at the shore, on either side (rise over run),
/// up to [`QUAY_M`] on land and [`BERTH_M`] in the water.
const SHORE_SLOPE: f64 = 0.1;
/// How high (m) the ground stands behind the shore at least: out of the swash's reach.
const QUAY_M: f64 = 1.5;
/// How deep (m) the water off the shore is at least.
const BERTH_M: f64 = 2.0;
/// The steepest (rise over run) the ground climbs from the shore, or the bed falls, toward the
/// texels' height beyond that.
const BANK_SLOPE: f64 = 0.25;
/// About how far apart (m) the fine shore's nodes stand.
const NODE_M: f64 = 37.0;
/// From how far (m) off the shore the ground turns toward the texels' own...
const SHORE_BAND_M: f64 = 100.0;
/// ...and by where it is theirs. Farther from the shore than a cell is wide, texels on its other
/// side weigh next to nothing.
const REJOINED_M: f64 = 300.0;
/// How far (m) from the shore a texel may stand on the other side of the sea's level than the
/// survey has it: the generator floods a corner here and there to join a narrow channel
/// ([`timefly_core::hydrology::coastmask`]'s bridges).
const BRIDGED_M: f64 = 300.0;
/// Ground lower than this (m) and dry is held dry by something the survey doesn't show.
const LOW_GROUND_M: f32 = 0.2;
/// Texels this far (m) from the shore tell whether the era's sea stands where the survey's does.
const OPEN_M: f64 = 450.0;
/// The share of them that must agree.
const AGREEING: f64 = 0.9;

/// A box's texels: the cells from `first` (`[column, row]`), and the survey's distance (m,
/// positive on land) at each texel, `None` outside the box.
struct Window {
    first: [usize; 2],
    size: [usize; 2],
    land_m: Vec<Option<f64>>,
}

impl Window {
    /// The texels of `field` round the box `[west, south, east, north]`; `None` where the box
    /// lies outside the part of the field that is drawn alone.
    fn of(grid: &RegionGrid, basis: &FrameBasis, bbox: [f64; 4]) -> Option<Self> {
        let field = &grid.inner;
        let [west, south, east, north] = bbox;
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        // The outline bows between the corners.
        for k in 0..=8 {
            let t = f64::from(k) / 8.0;
            let (lat, lon) = (south + (north - south) * t, west + (east - west) * t);
            for (lat, lon) in [(lat, west), (lat, east), (south, lon), (north, lon)] {
                let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
                lo = [lo[0].min(x), lo[1].min(z)];
                hi = [hi[0].max(x), hi[1].max(z)];
            }
        }
        let half = field.size_m / 2.0;
        let edge = half - BLEND_APRON_TEXELS * grid.apron.spacing_m();
        if edge <= 0.0 {
            return None;
        }
        let step = field.spacing_m();
        let texel = |m: f64| (m.clamp(-edge, edge) + half) / step;
        let first = lo.map(|m| texel(m).ceil() as usize);
        let last = hi.map(|m| texel(m).floor() as usize);
        (first[0] < last[0] && first[1] < last[1]).then(|| Self {
            first,
            size: [last[0] - first[0] + 1, last[1] - first[1] + 1],
            land_m: Vec::new(),
        })
    }

    fn at(&self, col: usize, row: usize) -> usize {
        (row - self.first[1]) * self.size[0] + col - self.first[0]
    }

    /// Whether the era's sea stands where the survey's does, by the texels far from the shore:
    /// nearly all of them, and most of those in the survey's water. The survey has the St
    /// Lawrence at Montreal as sea, and the region a river 15 m up.
    fn agrees(&self, field: &Field) -> bool {
        // Of the land and of the water: how many agree, and how many there are.
        let mut sides = [[0u32; 2]; 2];
        for (k, land) in self.land_m.iter().enumerate() {
            let Some(m) = land.filter(|m| m.abs() > OPEN_M) else {
                continue;
            };
            let i = (self.first[1] + k / self.size[0]) * field.res() as usize
                + self.first[0]
                + k % self.size[0];
            let wet = m < 0.0;
            let [agree, open] = &mut sides[usize::from(wet)];
            *open += 1;
            *agree += u32::from(sea(field, i) == wet);
        }
        let share = |of: [u32; 2], least: f64| f64::from(of[0]) >= least * f64::from(of[1]);
        let [land, water] = sides;
        share([land[0] + water[0], land[1] + water[1]], AGREEING) && share(water, 0.5)
    }
}

/// Whether texel `i` is under the sea.
fn sea(field: &Field, i: usize) -> bool {
    !field.is_river(i) && field.water_level_m()[i] == 0.0 && field.elevation_m()[i] < 0.0
}

/// Whether the survey may redraw the ground between the four texels `idx`, `land_m` from the
/// shore.
fn follows_survey(field: &Field, idx: [usize; 4], land_m: [f64; 4]) -> bool {
    idx.into_iter().zip(land_m).all(|(i, m)| {
        let (h, level) = (field.elevation_m()[i], field.water_level_m()[i]);
        if field.is_river(i) {
            false
        } else if sea(field, i) {
            m < BRIDGED_M
        } else {
            // At the water's edge the ground is low and may lie in a pool of its own.
            m > -1.0 && (m < NODE_M || level < h && h >= LOW_GROUND_M)
        }
    })
}

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The ground's height (m) `land_m` from the shore, `drawn` as the texels draw it. `ground` and
/// `bed` are the heights of the dry and of the wet ones round it, each weighed alone, so a shore
/// in the wrong place doesn't pull the ground beside it down. `quay_m` is the least height
/// behind the shore.
fn shore_ground_m(
    land_m: f64,
    drawn: f64,
    ground: Option<f64>,
    bed: Option<f64>,
    quay_m: f64,
) -> f64 {
    let off = land_m.abs();
    let rejoined = smoothstep(SHORE_BAND_M, REJOINED_M, off);
    // Level with the other side's slope within a node of the shore, or the steeper side would
    // draw it off its place.
    let bank = (off - NODE_M).max(0.0) * BANK_SLOPE;
    if land_m >= 0.0 {
        let least = (off * SHORE_SLOPE).min(quay_m);
        let own = ground.map_or(least, |g| g.clamp(least, least + bank));
        (own + (drawn - own) * rejoined).max(least)
    } else {
        let most = -(off * SHORE_SLOPE).min(BERTH_M);
        let own = bed.map_or(most, |b| b.clamp(most - bank, most));
        (own + (drawn - own) * rejoined).min(most)
    }
}

/// A cell's page from the survey's distance at each node.
fn page(
    heights: [f32; 4],
    wet: [bool; 4],
    held: [bool; SHORE_PAGE],
    land_m: impl Fn(f64, f64) -> Option<f64>,
    quay_m: impl Fn(f64, f64) -> f64,
) -> [f32; SHORE_PAGE] {
    std::array::from_fn(|k| {
        let at = |n: usize| n as f64 / SHORE_CELLS as f64;
        let (fu, fv) = (at(k % SHORE_NODES), at(k / SHORE_NODES));
        let w = [
            (1.0 - fu) * (1.0 - fv),
            fu * (1.0 - fv),
            (1.0 - fu) * fv,
            fu * fv,
        ];
        let mean = |keep: &dyn Fn(usize) -> bool| {
            let (n, d) = (0..4).filter(|&i| keep(i)).fold((0.0, 0.0), |(n, d), i| {
                (n + w[i] * f64::from(heights[i]), d + w[i])
            });
            (d > 0.0).then(|| n / d)
        };
        let drawn = mean(&|_| true).unwrap_or(0.0);
        match land_m(fu, fv) {
            Some(m) if !held[k] => {
                let (ground, bed) = (mean(&|i| !wet[i]), mean(&|i| wet[i]));
                shore_ground_m(m, drawn, ground, bed, quay_m(fu, fv)) as f32
            }
            _ => drawn as f32,
        }
    })
}

/// Lays the fine shores of every harbour and city box the region draws, and keeps the relief off them.
pub(super) async fn lay(grid: &mut RegionGrid, checkpoint: &mut impl Checkpoint) {
    let basis = grid.spec.frame().basis();
    let year = grid.spec.snapshot.year();
    let survey = |x: f64, z: f64| coastmask::fine_land_m(basis.local_to_dir(x, z), year);
    let mut cells = BTreeMap::new();
    for bbox in coastmask::fine_boxes() {
        let Some(mut window) = Window::of(grid, &basis, bbox) else {
            continue;
        };
        let field = &grid.inner;
        let n = field.res() as usize;
        for row in 0..window.size[1] {
            for col in 0..window.size[0] {
                let (x, z) = field.local_of(
                    (window.first[1] + row) as u32,
                    (window.first[0] + col) as u32,
                );
                window.land_m.push(survey(x, z));
            }
            checkpoint.checkpoint().await;
        }
        if !window.agrees(field) {
            continue;
        }
        let corners = |col: usize, row: usize| {
            [
                (col, row),
                (col + 1, row),
                (col, row + 1),
                (col + 1, row + 1),
            ]
        };
        let [last_col, last_row] = [0, 1].map(|axis| window.first[axis] + window.size[axis] - 1);
        // Whether the cell is redrawn: `None` outside the window, where the neighbours' edges
        // stay as they are.
        let redrawn = |col: usize, row: usize| -> Option<bool> {
            if col < window.first[0] || row < window.first[1] || col >= last_col || row >= last_row
            {
                return None;
            }
            let at = corners(col, row);
            let mut land = [0.0; 4];
            for (m, (c, r)) in land.iter_mut().zip(at) {
                *m = window.land_m[window.at(c, r)]?;
            }
            Some(follows_survey(field, at.map(|(c, r)| r * n + c), land))
        };
        let step = field.spacing_m();
        let near = REJOINED_M + step * std::f64::consts::FRAC_1_SQRT_2;
        for row in window.first[1]..last_row {
            for col in window.first[0]..last_col {
                let at = corners(col, row);
                let reached = at
                    .iter()
                    .any(|&(c, r)| window.land_m[window.at(c, r)].is_some_and(|m| m.abs() < near));
                if !reached || redrawn(col, row) != Some(true) {
                    continue;
                }
                // The edges shared with cells that keep their texels' ground.
                let kept = |dc: isize, dr: isize| {
                    let beside = |i: usize, d: isize| i.checked_add_signed(d);
                    let cell = beside(col, dc).zip(beside(row, dr));
                    cell.and_then(|(c, r)| redrawn(c, r)) != Some(true)
                };
                let mut around = [[false; 3]; 3];
                for (r, line) in around.iter_mut().enumerate() {
                    for (c, k) in line.iter_mut().enumerate() {
                        *k = (r, c) != (1, 1) && kept(c as isize - 1, r as isize - 1);
                    }
                }
                let held = std::array::from_fn(|k| {
                    let side = |n: usize| match n {
                        0 => 0..=1,
                        SHORE_CELLS => 1..=2,
                        _ => 1..=1,
                    };
                    side(k / SHORE_NODES).any(|r| side(k % SHORE_NODES).any(|c| around[r][c]))
                });
                let idx = at.map(|(c, r)| r * n + c);
                let heights = idx.map(|i| field.elevation_m()[i]);
                let (x0, z0) = field.local_of(row as u32, col as u32);
                let wet = idx.map(|i| sea(field, i));
                let new = page(
                    heights,
                    wet,
                    held,
                    |fu, fv| survey(x0 + fu * step, z0 + fv * step),
                    |fu, fv| {
                        harbours::low_land_m(
                            basis.local_to_dir(x0 + fu * step, z0 + fv * step),
                            QUAY_M,
                        )
                    },
                );
                let dry = new.iter().all(|&h| h > 0.0) && !wet.contains(&true);
                let drowned = new.iter().all(|&h| h < 0.0) && !wet.contains(&false);
                if (dry || drowned) && as_drawn(&new, heights) {
                    continue;
                }
                cells.insert((row as u32, col as u32), new);
            }
            checkpoint.checkpoint().await;
        }
    }
    // The detail relief fades out beside the water, told by the texels: none of it where a shore
    // runs between them, or the bed's humps stood out of the shallows.
    let n = grid.inner.res() as usize;
    for (&(row, col), page) in &cells {
        if page.iter().any(|&h| h < 0.0) {
            let i = row as usize * n + col as usize;
            for i in [i, i + 1, i + n, i + n + 1] {
                grid.inner.ecology_mut()[i][ECOLOGY_WATER_FADE] = 0;
            }
        }
    }
    grid.inner.set_shore(FineShore::new(&cells));
}

/// Whether a page is the ground its cell's texels draw, to a hand's breadth.
fn as_drawn(page: &[f32; SHORE_PAGE], [h00, h10, h01, h11]: [f32; 4]) -> bool {
    page.iter().enumerate().all(|(k, &h)| {
        let at = |n: usize| n as f32 / SHORE_CELLS as f32;
        let (fu, fv) = (at(k % SHORE_NODES), at(k / SHORE_NODES));
        let (top, bottom) = (h00 + (h10 - h00) * fu, h01 + (h11 - h01) * fu);
        (top + (bottom - top) * fv - h).abs() < 0.05
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ground_crosses_the_sea_at_the_shore_and_rejoins_the_texels() {
        // The texels draw land 4 m high over the whole shore, then sea 6 m deep over it.
        for drawn in [4.0, -6.0] {
            let at = |m| shore_ground_m(m, drawn, Some(4.0), Some(-6.0), QUAY_M);
            assert_eq!(at(0.0), 0.0);
            assert!(at(-15.0) < -1.0 && at(15.0) > 1.0);
            // The swash runs at most half a metre up: a few metres of ground.
            assert!(at(5.0) >= 0.5);
            for m in 1..=300 {
                let m = f64::from(m);
                assert!(at(m) > 0.0 && at(-m) < 0.0, "{m} m from the shore");
                assert!(
                    (at(m) - at(m - 1.0)).abs() < 0.5,
                    "a step {m} m from the shore"
                );
            }
        }
        assert_eq!(shore_ground_m(300.0, 4.0, Some(4.0), None, QUAY_M), 4.0);
        assert_eq!(shore_ground_m(-300.0, -6.0, None, Some(-6.0), QUAY_M), -6.0);
        // Low ground keeps its height behind the shore.
        assert_eq!(shore_ground_m(60.0, 1.0, Some(1.0), None, 0.8), 1.0);
    }

    #[test]
    fn a_page_keeps_the_texels_ground_on_held_edges() {
        let heights = [3.0, 5.0, -4.0, -8.0];
        let wet = [false, false, true, true];
        let held = std::array::from_fn(|k| k < SHORE_NODES);
        // The shore a third of the way down the cell.
        let land_m = |_: f64, fv: f64| Some((1.0 / 3.0 - fv) * 293.0);
        let page = page(heights, wet, held, land_m, |_, _| QUAY_M);
        for (k, &h) in page.iter().enumerate() {
            let (fu, row) = (
                (k % SHORE_NODES) as f32 / SHORE_CELLS as f32,
                k / SHORE_NODES,
            );
            match row {
                0 => assert_eq!(h, 3.0 + 2.0 * fu),
                1 | 2 => assert!(h > 0.0, "{h} in row {row}"),
                _ => assert!(h < 0.0, "{h} in row {row}"),
            }
        }
    }
}
