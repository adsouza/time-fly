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
use timefly_core::ease::smoothstep;

use timefly_core::deep_time::CalendarYear;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::hydrology::coastmask::{self, harbours};
use timefly_core::region::BLEND_APRON_TEXELS;
use timefly_core::region::fine_shore::{FineShore, SHORE_CELLS, SHORE_NODES, SHORE_PAGE};
use timefly_core::region::frame::FrameBasis;
use timefly_core::region::grid::{ECOLOGY_WATER_FADE, Field, RegionGrid};
use timefly_core::work::Checkpoint;

/// How steeply the ground leaves the sea's level at the shore, on either side (rise over run),
/// up to [`QUAY_M`] on land and [`BERTH_M`] in the water. Steep enough that a harbour's quay or
/// seawall sits above the swash and is not read as a gentle swimming beach.
const SHORE_SLOPE: f64 = 0.25;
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

    /// Its last texel, `[column, row]`.
    fn last(&self) -> [usize; 2] {
        [0, 1].map(|axis| self.first[axis] + self.size[axis] - 1)
    }

    /// The survey's distance at the corners of the cell at `(col, row)`; `None` for a cell that
    /// lies outside the window, or partly outside the box.
    fn cell_land_m(&self, col: usize, row: usize) -> Option<[f64; 4]> {
        let ([left, top], [right, bottom]) = (self.first, self.last());
        if !(left..right).contains(&col) || !(top..bottom).contains(&row) {
            return None;
        }
        let mut land = [0.0; 4];
        for (m, (c, r)) in land.iter_mut().zip(corners(col, row)) {
            *m = self.land_m[(r - top) * self.size[0] + c - left]?;
        }
        Some(land)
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
    let blend = |own: f64, target: f64| {
        if rejoined >= 1.0 {
            target
        } else {
            own + (target - own) * rejoined
        }
    };
    if land_m >= 0.0 {
        let least = (off * SHORE_SLOPE).min(quay_m);
        let own = ground.map_or(least, |g| g.clamp(least, least + bank));
        let target = if drawn > 0.0 { drawn } else { least };
        blend(own, target)
    } else {
        let most = -(off * SHORE_SLOPE).min(BERTH_M);
        let own = bed.map_or(most, |b| b.clamp(most - bank, most));
        let target = if drawn < 0.0 { drawn } else { most };
        blend(own, target)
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

/// The pages of the cells redrawn, by `(row, column)`.
type Pages = BTreeMap<(u32, u32), [f32; SHORE_PAGE]>;

/// Lays the fine shores of every harbour and city box the region draws, and keeps the relief off them.
pub(super) async fn lay(grid: &mut RegionGrid, checkpoint: &mut impl Checkpoint) {
    let basis = grid.spec.frame().basis();
    let year = grid.spec.snapshot.year();
    let mut windows = Vec::new();
    for bbox in coastmask::fine_boxes() {
        let Some(mut window) = Window::of(grid, &basis, bbox) else {
            continue;
        };
        let survey = Survey {
            field: &grid.inner,
            basis: &basis,
            year,
        };
        for row in 0..window.size[1] {
            survey.read_row(&mut window, row);
            checkpoint.checkpoint().await;
        }
        if window.agrees(survey.field) {
            windows.push(window);
        }
    }
    // Boxes may overlap (Bangkok's river and its city's shore), so a cell on one's edge asks
    // them all whether the cell beside it is redrawn.
    let mut pages = Pages::new();
    for window in &windows {
        let survey = Survey {
            field: &grid.inner,
            basis: &basis,
            year,
        };
        for row in window.first[1]..window.last()[1] {
            survey.lay_row(&windows, window, row, &mut pages);
            checkpoint.checkpoint().await;
        }
    }
    keep_relief_off(&mut grid.inner, &pages);
    grid.inner.set_shore(FineShore::new(&pages));
}

/// The survey's shores under a region's inner field.
struct Survey<'a> {
    field: &'a Field,
    basis: &'a FrameBasis,
    year: CalendarYear,
}

impl Survey<'_> {
    /// The survey's distance to the shore (m) at local `(x, z)`.
    fn land_m(&self, x: f64, z: f64) -> Option<f64> {
        coastmask::fine_land_m(self.basis.local_to_dir(x, z), self.year)
    }

    /// Reads the survey at the texels of `window`'s next row, `row` from its first.
    fn read_row(&self, window: &mut Window, row: usize) {
        for col in 0..window.size[0] {
            let (x, z) = self.field.local_of(
                (window.first[1] + row) as u32,
                (window.first[0] + col) as u32,
            );
            window.land_m.push(self.land_m(x, z));
        }
    }

    /// The pages of the cells redrawn in a row of `window`, one of `windows`.
    fn lay_row(&self, windows: &[Window], window: &Window, row: usize, pages: &mut Pages) {
        for col in window.first[0]..window.last()[0] {
            if pages.contains_key(&(row as u32, col as u32)) {
                continue;
            }
            if let Some(page) = self.cell_page(windows, window, col, row) {
                pages.insert((row as u32, col as u32), page);
            }
        }
    }

    /// Whether the cell is redrawn. Outside the window the neighbours' edges stay as they are.
    fn redrawn(&self, window: &Window, col: usize, row: usize) -> bool {
        let n = self.field.res() as usize;
        window.cell_land_m(col, row).is_some_and(|land| {
            follows_survey(self.field, corners(col, row).map(|(c, r)| r * n + c), land)
        })
    }

    /// Which nodes of the cell's page lie on an edge it shares with a cell that keeps its
    /// texels' ground in every one of `windows`.
    fn held(&self, windows: &[Window], col: usize, row: usize) -> [bool; SHORE_PAGE] {
        let kept = |dc: isize, dr: isize| {
            let cell = col.checked_add_signed(dc).zip(row.checked_add_signed(dr));
            !cell.is_some_and(|(c, r)| windows.iter().any(|w| self.redrawn(w, c, r)))
        };
        let around: [[bool; 3]; 3] = std::array::from_fn(|r| {
            std::array::from_fn(|c| (r, c) != (1, 1) && kept(c as isize - 1, r as isize - 1))
        });
        let side = |n: usize| match n {
            0 => 0..=1,
            SHORE_CELLS => 1..=2,
            _ => 1..=1,
        };
        std::array::from_fn(|k| {
            side(k / SHORE_NODES).any(|r| side(k % SHORE_NODES).any(|c| around[r][c]))
        })
    }

    /// The page of the cell at `(col, row)`; `None` where its texels say as much.
    fn cell_page(
        &self,
        windows: &[Window],
        window: &Window,
        col: usize,
        row: usize,
    ) -> Option<[f32; SHORE_PAGE]> {
        let field = self.field;
        let step = field.spacing_m();
        let near = REJOINED_M + step * std::f64::consts::FRAC_1_SQRT_2;
        let land = window.cell_land_m(col, row)?;
        if land.iter().all(|m| m.abs() >= near) || !self.redrawn(window, col, row) {
            return None;
        }
        let idx = corners(col, row).map(|(c, r)| r * field.res() as usize + c);
        let heights = idx.map(|i| field.elevation_m()[i]);
        let wet = idx.map(|i| sea(field, i));
        let (x0, z0) = field.local_of(row as u32, col as u32);
        let new = page(
            heights,
            wet,
            self.held(windows, col, row),
            |fu, fv| self.land_m(x0 + fu * step, z0 + fv * step),
            |fu, fv| {
                harbours::low_land_m(
                    self.basis.local_to_dir(x0 + fu * step, z0 + fv * step),
                    QUAY_M,
                )
            },
        );
        let dry = new.iter().all(|&h| h > 0.0) && !wet.contains(&true);
        let drowned = new.iter().all(|&h| h < 0.0) && !wet.contains(&false);
        (!(dry || drowned) || !as_drawn(&new, heights)).then_some(new)
    }
}

/// The texels at a cell's corners, `(column, row)`.
fn corners(col: usize, row: usize) -> [(usize, usize); 4] {
    [
        (col, row),
        (col + 1, row),
        (col, row + 1),
        (col + 1, row + 1),
    ]
}

/// The detail relief fades out beside the water, told by the texels: none of it where a shore
/// runs between them, or the bed's humps stood out of the shallows.
fn keep_relief_off(field: &mut Field, pages: &Pages) {
    let n = field.res() as usize;
    for (&(row, col), page) in pages {
        if page.iter().any(|&h| h < 0.0) {
            for (c, r) in corners(col as usize, row as usize) {
                field.ecology_mut()[r * n + c][ECOLOGY_WATER_FADE] = 0;
            }
        }
    }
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
    use timefly_core::deep_time::YearsBp;
    use timefly_core::region::grid::{RegionSpec, encode_river};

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
        // Once rejoined with the texels, a low dry ground keeps its drawn height without a step.
        assert_eq!(
            shore_ground_m(REJOINED_M, 0.3, Some(0.3), None, QUAY_M),
            0.3
        );
        assert_eq!(
            shore_ground_m(-REJOINED_M, -0.4, None, Some(-0.4), QUAY_M),
            -0.4
        );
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

    fn sydney(height: impl Fn(Option<f64>) -> f32) -> RegionGrid {
        region([-33.85, 151.22], height)
    }

    /// A region 37 km across round a spot in 2026, `height` m high where the survey has the shore
    /// at that distance (`None` outside its boxes).
    fn region([lat, lon]: [f64; 2], height: impl Fn(Option<f64>) -> f32) -> RegionGrid {
        let spec = RegionSpec {
            inner_res: 129,
            apron_res: 65,
            ..RegionSpec::new(
                geo_to_render(latlon_to_geo(lat, lon)),
                YearsBp::of_year(2026),
                1,
            )
        };
        let (basis, year) = (spec.frame().basis(), spec.snapshot.year());
        let field = |res: u32, size_m: f64| {
            let n = (res * res) as usize;
            let dry = Field::dry(res, size_m, vec![0.0; n], vec![[0; 4]; n]);
            let heights: Vec<f32> = (0..res * res)
                .map(|i| {
                    let (x, z) = dry.local_of(i / res, i % res);
                    height(coastmask::fine_land_m(basis.local_to_dir(x, z), year))
                })
                .collect();
            let levels = heights
                .iter()
                .map(|&h| if h < 0.0 { 0.0 } else { h - 100.0 })
                .collect::<Vec<_>>();
            let mut field = Field::dry(res, size_m, heights, vec![[0; 4]; n]);
            field.water_level_m_mut().copy_from_slice(&levels);
            field.ecology_mut().fill([255; 4]);
            field
        };
        RegionGrid {
            inner: field(129, 128.0 * 293.0),
            apron: field(65, 64.0 * 600.0),
            spec,
            boulders: Vec::new(),
        }
    }

    fn laid(mut grid: RegionGrid) -> RegionGrid {
        futures_lite::future::block_on(lay(&mut grid, &mut ()));
        grid
    }

    #[test]
    fn a_harbours_shore_runs_where_the_survey_has_it() {
        let ground = |land: Option<f64>| {
            if land.is_some_and(|m| m < 0.0) {
                -8.0
            } else {
                5.0
            }
        };
        let grid = laid(sydney(ground));
        let (basis, year) = (grid.spec.frame().basis(), grid.spec.snapshot.year());
        let (field, n) = (&grid.inner, grid.inner.res() as usize);
        let step = field.spacing_m() / SHORE_CELLS as f64;
        let (mut nodes, mut wet_cells) = (0, 0);
        for ((col, row), page) in field.shore().cells() {
            let (x0, z0) = field.local_of(row, col);
            // The inner nodes: a neighbour that keeps its texels' ground holds those on the edge.
            for (i, j) in (1..SHORE_CELLS).flat_map(|j| (1..SHORE_CELLS).map(move |i| (i, j))) {
                let at = basis.local_to_dir(x0 + i as f64 * step, z0 + j as f64 * step);
                let Some(land) = coastmask::fine_land_m(at, year) else {
                    continue;
                };
                let h = page[j * SHORE_NODES + i];
                assert!(
                    land == 0.0 || (h > 0.0) == (land > 0.0),
                    "{h} m high, {land} m from the shore"
                );
                nodes += 1;
            }
            let wet = page.iter().any(|&h| h < 0.0);
            wet_cells += usize::from(wet);
            let relief = field.ecology()[row as usize * n + col as usize][ECOLOGY_WATER_FADE];
            assert!(!wet || relief == 0);
        }
        assert!(nodes > 10_000 && wet_cells > 200, "{nodes}, {wet_cells}");
        // Most of the ground lies away from the water and keeps its texels and its relief.
        let relief = field.ecology().iter().filter(|e| e[ECOLOGY_WATER_FADE] > 0);
        assert!(relief.count() > n * n / 2);
    }

    #[test]
    fn a_river_runs_on_from_one_box_into_another() {
        // Two boxes overlap on the Chao Phraya at Bangkok. Each once held the texels' ground along
        // its own edge, a bank of earth across the river (the pictures of 2026-12-29).
        let ground = |land: Option<f64>| {
            if land.is_some_and(|m| m < 0.0) {
                -8.0
            } else {
                4.0
            }
        };
        let grid = laid(region([13.72, 100.51], ground));
        let shore = grid.inner.shore();
        let mut edges = 0;
        for ((col, row), page) in shore.cells() {
            let along = |k: usize| [(k, 0), (0, k)].map(|(i, j)| j * SHORE_NODES + i);
            let beside = [shore.page(col, row - 1), shore.page(col - 1, row)];
            for (side, page_beside) in beside.into_iter().enumerate() {
                let Some(other) = page_beside else {
                    continue;
                };
                edges += 1;
                let far = [SHORE_CELLS * SHORE_NODES, SHORE_CELLS][side];
                for k in 0..SHORE_NODES {
                    let node = along(k)[side];
                    let (here, there) = (page[node], other[node + far]);
                    assert!((here - there).abs() < 0.01, "{here} m meets {there} m");
                }
            }
        }
        assert!(edges > 300, "{edges} edges");
    }

    #[test]
    fn cells_that_say_more_than_the_survey_keep_their_texels() {
        // A sea that stood elsewhere.
        assert!(laid(sydney(|_| 40.0)).inner.shore().is_empty());
        // A river's texel, and a dry one below the sea's level.
        let ground = |land: Option<f64>| {
            if land.is_some_and(|m| m < 0.0) {
                -8.0
            } else {
                5.0
            }
        };
        let mut grid = sydney(ground);
        let n = grid.inner.res();
        let shores = laid(grid.clone()).inner.shore().clone();
        let mut cells = shores.cells().map(|(cell, _)| cell);
        let (river, polder) = (cells.next().unwrap(), cells.last().unwrap());
        let texel = |(col, row): (u32, u32)| (row * n + col) as usize;
        grid.inner.river_mut()[texel(river)] = encode_river(10.0, 0.0, -0.5, 0.0);
        grid.inner.elevation_m_mut()[texel(polder)] = -1.0;
        grid.inner.water_level_m_mut()[texel(polder)] = -100.0;
        let grid = laid(grid);
        for (col, row) in [river, polder] {
            assert!(shores.page(col, row).is_some());
            assert!(grid.inner.shore().page(col, row).is_none());
        }
    }
}
