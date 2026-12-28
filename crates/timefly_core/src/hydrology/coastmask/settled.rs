//! Where the survey's shore is far away: whole cells of the world that are land, or water, in
//! every year. The land function runs several times for every point of a region, and near Manaus,
//! 1,000 km from the sea, that took half the time a region's ground takes: it looked for a harbour
//! box, an island box and each of the 192 pieces of made land round every one of a million points
//! (a Pixel 11 stood at "Shaping the ground…", 2026-12-25).

use std::ops::Range;
use std::sync::OnceLock;

use super::{HEIGHT, LIMIT, LON_UNITS, WORLD, cities, harbours, islands, runs};
use crate::region::frame::EARTH_RADIUS_M;

/// Cells to a degree, both ways.
const PER_DEGREE: usize = 4;
const COLS: usize = 360 * PER_DEGREE;
const ROWS: usize = 180 * PER_DEGREE;
/// The mask's rows in a cell, and its [`LON_UNITS`].
const CELL_ROWS: usize = HEIGHT / ROWS;
const CELL_UNITS: f64 = WORLD / COLS as f64;
/// How far (m) past a settled cell's edges the survey reads the same: more than the diagonal of
/// the coarsest region's texels.
pub const REACH_M: f64 = 4_000.0;
/// Nearer a pole than this the reach is wider than a cell, and none is settled.
const LAT_LIMIT: f64 = 75.0;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Cell {
    Mixed,
    Land,
    Water,
}

/// `Some(true)` where the survey holds land in every year at `(lat, lon)` and everywhere within
/// [`REACH_M`] of it, with the shore so far that the land function is at its limit; `Some(false)`
/// where all that is water; `None` nearer a shore, a harbour, island or city box or made land.
pub fn settled(lat: f64, lon: f64) -> Option<bool> {
    let col = ((lon + 180.0) * PER_DEGREE as f64) as usize;
    let row = ((90.0 - lat) * PER_DEGREE as f64) as usize;
    if col >= COLS || row >= ROWS {
        return None;
    }
    match cells()[row * COLS + col] {
        Cell::Mixed => None,
        Cell::Land => Some(true),
        Cell::Water => Some(false),
    }
}

/// The reach in degrees of latitude, and of longitude at `lat`.
fn reach_deg(lat: f64) -> (f64, f64) {
    let down = (REACH_M / EARTH_RADIUS_M).to_degrees();
    // At the reach's end nearer the pole, where a degree is narrowest.
    let across = down / (lat.abs() + 2.0 * down).to_radians().cos();
    (down, across)
}

fn cells() -> &'static [Cell] {
    static CELLS: OnceLock<Vec<Cell>> = OnceLock::new();
    CELLS.get_or_init(|| {
        let mut cells = from_mask();
        let made = crate::hydrology::made_land::shipped().iter();
        let boxes = harbours::all().iter().map(harbours::Harbour::bbox);
        let boxes = boxes
            .chain(islands::all().iter().map(|(_, h)| h.bbox()))
            .chain(cities::bboxes());
        for bbox in boxes.chain(made.map(|p| p.bbox())) {
            unsettle(&mut cells, bbox);
        }
        cells
    })
}

/// The cells the coast mask alone settles.
fn from_mask() -> Vec<Cell> {
    let mut cells = vec![Cell::Mixed; COLS * ROWS];
    // Whether each cell of a row may still be land whole, and water whole.
    let mut whole = vec![[true; 2]; COLS];
    for (row, line) in cells.as_chunks_mut::<COLS>().0.iter_mut().enumerate() {
        let edges = [row, row + 1].map(|r| 90.0 - r as f64 / PER_DEGREE as f64);
        let lat = edges[0].abs().max(edges[1].abs());
        if lat > LAT_LIMIT {
            continue;
        }
        let (down, across) = reach_deg(lat);
        // A point reads the row on either side of it.
        let extra = (down * 60.0).ceil() as usize + 1;
        let margin = across * 60.0 * LON_UNITS + LIMIT;
        whole.fill([true; 2]);
        for r in row * CELL_ROWS - extra..(row + 1) * CELL_ROWS + extra {
            narrow(&mut whole, runs(r), margin);
        }
        // The first and the last column's surroundings lie across the date line.
        for (cell, &[land, water]) in line.iter_mut().zip(&whole).take(COLS - 1).skip(1) {
            *cell = match (land, water) {
                (true, _) => Cell::Land,
                (_, true) => Cell::Water,
                _ => Cell::Mixed,
            };
        }
    }
    cells
}

/// Leaves `whole` cells land only where one of a mask row's `runs` covers them and `margin`
/// round them, and water only where none comes so near.
fn narrow(whole: &mut [[bool; 2]], runs: impl Iterator<Item = (f64, f64)>, margin: f64) {
    let mut dry_from = 0;
    for (start, end) in runs {
        for w in &mut whole[columns(start - margin, end + margin)] {
            w[1] = false;
        }
        let covered = inner_columns(start + margin, end - margin);
        for w in &mut whole[dry_from..covered.start.max(dry_from)] {
            w[0] = false;
        }
        dry_from = dry_from.max(covered.end);
    }
    for w in &mut whole[dry_from..] {
        w[0] = false;
    }
}

/// The columns that `from..to` ([`LON_UNITS`]) reaches into.
fn columns(from: f64, to: f64) -> Range<usize> {
    let at = |x: f64| x.clamp(0.0, WORLD) / CELL_UNITS;
    at(from).floor() as usize..at(to).ceil() as usize
}

/// The columns that `from..to` ([`LON_UNITS`]) covers whole; an empty range where none is.
fn inner_columns(from: f64, to: f64) -> Range<usize> {
    let at = |x: f64| x.clamp(0.0, WORLD) / CELL_UNITS;
    let first = at(from).ceil() as usize;
    first..(at(to).floor() as usize).max(first)
}

/// Marks the cells within reach of a box, `[west, south, east, north]` degrees, as mixed.
fn unsettle(cells: &mut [Cell], [west, south, east, north]: [f64; 4]) {
    let (down, across) = reach_deg(south.abs().max(north.abs()).min(LAT_LIMIT));
    let unit = |deg: f64| (deg + 180.0) * 60.0 * LON_UNITS;
    let cols = columns(unit(west - across), unit(east + across));
    let row = |lat: f64| (90.0 - lat).clamp(0.0, 180.0) * PER_DEGREE as f64;
    for r in row(north + down).floor() as usize..row(south - down).ceil() as usize {
        cells[r * COLS..][cols.clone()].fill(Cell::Mixed);
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::{REACH_M, settled};
    use crate::geo::{geo_to_render, latlon_to_geo};

    const YEARS: [CalendarYear; 2] = [CalendarYear(1500), TODAY_CE];

    /// Points all over the world, more of them where people build into the sea.
    fn points() -> impl Iterator<Item = (f64, f64)> {
        let world = (0..60_000u32).map(|k| {
            let k = f64::from(k);
            let lat = (1.0 - 2.0 * (k + 0.5) / 60_000.0f64).asin().to_degrees();
            (lat, (k * 137.507_764).rem_euclid(360.0) - 180.0)
        });
        let round = |lat: f64, lon: f64| {
            (0..2_500u32).map(move |k| {
                let (y, x) = (f64::from(k / 50), f64::from(k % 50));
                (lat + (y - 25.0) * 0.081, lon + (x - 25.0) * 0.083)
            })
        };
        world
            .chain(round(40.7, -74.0))
            .chain(round(52.4, 4.9))
            .chain(round(25.2, 55.3))
            .chain(round(24.0, 67.5))
    }

    /// Wherever a cell is settled, a search says so too, at the point and out to the reach.
    #[test]
    fn a_settled_cell_reads_the_same_all_round() {
        let (mut land, mut water) = (0, 0);
        for (lat, lon) in points() {
            let Some(settled) = settled(lat, lon) else {
                continue;
            };
            *(if settled { &mut land } else { &mut water }) += 1;
            let here = geo_to_render(latlon_to_geo(lat, lon)).0;
            let frame = crate::region::frame::RegionFrame {
                center: RenderDir(here),
            };
            let (north, east) = frame.north_east();
            let step = REACH_M / crate::region::frame::EARTH_RADIUS_M;
            for way in [DVec3::ZERO, north, east, -north, -east] {
                let dir = RenderDir((here + way * step).normalize());
                let (la, lo) = geo_to_latlon(render_to_geo(dir));
                let limit = coarse_metres(if settled { LIMIT } else { -LIMIT }, la);
                for year in YEARS {
                    let searched = land_metres_searching(la, lo, year, Boxes::ALL);
                    assert_eq!(searched, limit, "{lat} {lon} at {la} {lo} in {year:?}");
                    assert_eq!(land_metres(la, lo, year), searched, "{la} {lo}");
                }
            }
        }
        assert!(land > 8_000 && water > 25_000, "{land} land, {water} water");
    }

    #[test]
    fn far_inland_and_far_out_are_settled_and_shores_are_not() {
        assert_eq!(settled(-2.95, -59.95), Some(true), "Manaus");
        assert_eq!(settled(30.0, -40.0), Some(false), "the Atlantic");
        for (lat, lon) in [(40.7, -74.0), (52.5, 5.5), (36.06, -5.5), (89.0, 0.0)] {
            assert_eq!(settled(lat, lon), None, "{lat} {lon}");
        }
        assert_eq!(settled(0.0, 180.0), None);
        assert_eq!(settled(0.0, -180.0), None);
    }
}
