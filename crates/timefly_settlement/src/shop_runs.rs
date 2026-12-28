//! The mapped shopping streets round a tile
//! ([`shop_streets`](timefly_core::settlement::city::shop_streets)), laid on its ground: which
//! parts of a building's wall hold shops.

use bevy_math::DVec2;
use timefly_core::cell_map::CellMap;
use timefly_core::deep_time::YearCe;
use timefly_core::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use timefly_core::lookup::examined;
use timefly_core::region::frame::FrameBasis;
use timefly_core::settlement::city::shop_streets::{ShopStreets, covers, shipped};
use timefly_core::settlement::city::survey::MappedBlocks;
use timefly_core::settlement::layout::OrientedRect;
use timefly_core::spatial::TileRect;

const CELL_M: f64 = 64.0;
/// How far (m) the buildings of a tile may stand over its edges.
const OVER_M: f64 = 250.0;
/// The farthest (m) the wall of a shop stands from the middle of its street: Broadway's are 23 m
/// from it.
const REACH_M: f64 = 30.0;
/// How far (m) from the wall and from the middle of the street another building hides it. A real
/// outline can stand a little out of the box its building is drawn as.
const CLEAR_M: f64 = 5.0;
/// A wall this far (m) inside its own building's outline is one of its back rows.
const OWN_M: f64 = 12.0;
/// The longest (m) wall one row of shops fills: their fronts stretch on a longer one.
const ROW_M: f64 = 31.0;
/// The cosine of the most (some 25°) a wall turns from its street.
const ALONG: f64 = 0.9;

/// One run: the shops are on the right of `axis`, `len` m of them from `from`.
struct Run {
    from: DVec2,
    axis: DVec2,
    len: f64,
}

/// The runs of shops in and beside one tile.
pub struct ShopRuns<'a> {
    basis: &'a FrameBasis,
    blocks: &'a MappedBlocks,
    /// `None` in a year the table tells nothing of.
    streets: Option<&'static ShopStreets>,
    runs: Vec<Run>,
    cells: CellMap<(i32, i32), Vec<usize>>,
}

fn cell(p: DVec2) -> (i32, i32) {
    let c = (p / CELL_M).floor().as_ivec2();
    (c.x, c.y)
}

impl<'a> ShopRuns<'a> {
    /// `blocks`: the buildings that may stand between a wall and a street.
    pub fn round(
        basis: &'a FrameBasis,
        blocks: &'a MappedBlocks,
        rect: &TileRect,
        year: YearCe,
    ) -> Self {
        let streets = covers(year).then(shipped);
        let mut found = Self {
            basis,
            blocks,
            streets,
            runs: Vec::new(),
            cells: CellMap::default(),
        };
        let Some(streets) = streets else {
            return found;
        };
        let local = |[lat, lon]: [f64; 2]| {
            let at = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)));
            at.map(|(x, z)| DVec2::new(x, z))
        };
        let lo = DVec2::from(rect.min_m) - OVER_M;
        let hi = DVec2::from(rect.min_m) + rect.size_m + OVER_M;
        let mid = (lo + hi) * 0.5;
        let (lat, lon) = geo_to_latlon(render_to_geo(basis.local_to_dir(mid.x, mid.y)));
        // As far as the tile's corners, for its sides needn't run north and east.
        for run in streets.near(lat, lon, mid.distance(hi)) {
            let (Some(from), Some(to)) = (local(run.from), local(run.to)) else {
                continue;
            };
            let (min, max) = (from.min(to), from.max(to));
            if min.cmpgt(hi).any() || max.cmplt(lo).any() {
                continue;
            }
            let ((x0, z0), (x1, z1)) = (cell(min - REACH_M), cell(max + REACH_M));
            for key in (x0..=x1).flat_map(|x| (z0..=z1).map(move |z| (x, z))) {
                found.cells.entry(key).or_default().push(found.runs.len());
            }
            let len = from.distance(to);
            found.runs.push(Run {
                from,
                axis: (to - from) / len,
                len,
            });
        }
        found
    }

    /// The parts with shops of the wall from `a` to `b`, which faces `out`; `None` where the
    /// table has none and doesn't know the city's shops well, so they have to be guessed.
    pub fn on(&self, a: DVec2, b: DVec2, out: DVec2) -> Option<Vec<(DVec2, DVec2)>> {
        let streets = self.streets?;
        let mid = (a + b) * 0.5;
        let len = a.distance(b);
        let axis = (b - a) / len;
        let mut spans = Vec::new();
        // A long wall crosses several squares.
        let steps = (len / CELL_M).ceil() as usize;
        let mut near: Vec<usize> = (0..=steps)
            .filter_map(|k| self.cells.get(&cell(a.lerp(b, k as f64 / steps as f64))))
            .flat_map(|slots| examined("runs of shops", slots).copied())
            .collect();
        near.sort_unstable();
        near.dedup();
        for run in near.into_iter().map(|i| &self.runs[i]) {
            let right = run.axis.perp();
            let away = (mid - run.from).dot(right);
            if out.dot(right) > -ALONG || !(0.0..=REACH_M).contains(&away) {
                continue;
            }
            let ends = [run.from, run.from + run.axis * run.len].map(|p| (p - a).dot(axis));
            let (lo, hi) = (ends[0].min(ends[1]).max(0.0), ends[0].max(ends[1]).min(len));
            if hi > lo && !self.hidden(a + axis * (lo + hi) * 0.5, out, away) {
                spans.push((lo, hi));
            }
        }
        if spans.is_empty() {
            let (lat, lon) = geo_to_latlon(render_to_geo(self.basis.local_to_dir(mid.x, mid.y)));
            return streets.known(lat, lon).then(Vec::new);
        }
        spans.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut joined: Vec<(f64, f64)> = Vec::new();
        for (lo, hi) in spans {
            match joined.last_mut() {
                Some(last) if lo <= last.1 + 1.0 => last.1 = last.1.max(hi),
                _ => joined.push((lo, hi)),
            }
        }
        let mut parts = Vec::new();
        for (lo, hi) in joined {
            let rows = ((hi - lo) / ROW_M).ceil();
            let at = |k: usize| a + axis * (lo + (hi - lo) * k as f64 / rows);
            parts.extend((0..rows as usize).map(|k| (at(k), at(k + 1))));
        }
        Some(parts)
    }

    /// Whether another building stands between `at` on a wall that faces `out` and the middle of
    /// the street, `away` m off.
    fn hidden(&self, at: DVec2, out: DVec2, away: f64) -> bool {
        let half = (away - 2.0 * CLEAR_M) * 0.5;
        half > 0.0
            && self.blocks.hides_wall(
                &OrientedRect {
                    centre: (at + out * (CLEAR_M + half)).to_array(),
                    half: [half, 0.5],
                    yaw: (-out.y).atan2(out.x),
                },
                at - out,
                at + out * OWN_M,
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::region::frame::RegionFrame;

    /// Shops on the right of a street that runs 40 m along x from the origin.
    fn street<'a>(basis: &'a FrameBasis, blocks: &'a MappedBlocks) -> ShopRuns<'a> {
        let run = Run {
            from: DVec2::ZERO,
            axis: DVec2::X,
            len: 40.0,
        };
        let cells = (-1..=1).flat_map(|x| (-1..=1).map(move |z| ((x, z), vec![0])));
        ShopRuns {
            basis,
            blocks,
            streets: Some(shipped()),
            runs: vec![run],
            cells: cells.collect(),
        }
    }

    fn manhattan() -> FrameBasis {
        let center = geo_to_render(latlon_to_geo(40.785, -73.965));
        RegionFrame { center }.basis()
    }

    /// A wall 12 m from the middle of the street, on its right, that looks at it.
    const WALL: [DVec2; 2] = [DVec2::new(-10.0, 12.0), DVec2::new(30.0, 12.0)];

    #[test]
    fn a_wall_has_shops_where_they_are_recorded() {
        let (basis, open) = (manhattan(), MappedBlocks::default());
        let shops = street(&basis, &open);
        let [a, b] = WALL;
        let parts = shops.on(a, b, DVec2::NEG_Y).unwrap();
        assert_eq!(parts, [(DVec2::new(0.0, 12.0), b)]);
        // The back of the building, a wall across the street and one too far away have none.
        assert!(shops.on(a, b, DVec2::Y).unwrap().is_empty());
        let over = DVec2::new(0.0, -24.0);
        assert!(shops.on(a + over, b + over, DVec2::Y).unwrap().is_empty());
        let far = DVec2::new(0.0, 25.0);
        assert!(shops.on(a + far, b + far, DVec2::NEG_Y).unwrap().is_empty());
    }

    #[test]
    fn where_few_shops_are_known_the_other_walls_are_guessed() {
        let center = geo_to_render(latlon_to_geo(30.0500, 31.2400));
        let (cairo, open) = (RegionFrame { center }.basis(), MappedBlocks::default());
        let shops = street(&cairo, &open);
        let [a, b] = WALL;
        assert_eq!(shops.on(a, b, DVec2::NEG_Y).unwrap().len(), 1);
        assert_eq!(shops.on(a, b, DVec2::Y), None);
    }

    #[test]
    fn a_wall_behind_another_building_has_no_shops() {
        let basis = manhattan();
        let mut blocks = MappedBlocks::default();
        blocks.insert_outline(&[
            DVec2::new(-20.0, 8.0),
            DVec2::new(50.0, 8.0),
            DVec2::new(50.0, 16.0),
            DVec2::new(-20.0, 16.0),
        ]);
        let shops = street(&basis, &blocks);
        let [a, b] = WALL.map(|p| p + DVec2::new(0.0, 13.0));
        assert!(shops.on(a, b, DVec2::NEG_Y).unwrap().is_empty());
        // Its own outline may reach past the box it is drawn as, but not by a whole row of rooms.
        let [a, b] = WALL.map(|p| p + DVec2::new(0.0, 3.0));
        assert_eq!(shops.on(a, b, DVec2::NEG_Y).unwrap().len(), 1);
    }

    /// The shops round the middle of a 1 km tile centred on `(lat, lon)`.
    fn known(lat: f64, lon: f64, year: f64) -> Option<usize> {
        let center = geo_to_render(latlon_to_geo(lat, lon));
        let (basis, open) = (RegionFrame { center }.basis(), MappedBlocks::default());
        let rect = TileRect {
            min_m: [-500.0, -500.0],
            size_m: 1_000.0,
        };
        let shops = ShopRuns::round(&basis, &open, &rect, YearCe(year));
        shops.on(DVec2::ZERO, DVec2::X * 10.0, DVec2::Y)?;
        Some(shops.runs.len())
    }

    #[test]
    fn a_tile_takes_the_shopping_streets_round_it() {
        // The West End, Richmond Park, and years or cities the table doesn't tell of.
        let west_end = known(51.5150, -0.1420, 2026.0).unwrap();
        assert!(west_end > 100, "{west_end}");
        let park = known(51.4420, -0.2750, 2026.0).unwrap();
        assert!(park < 10, "{park}");
        assert_eq!(known(51.5150, -0.1420, 1929.0), None);
        assert_eq!(known(39.9100, 116.4000, 2026.0), None);
    }
}
