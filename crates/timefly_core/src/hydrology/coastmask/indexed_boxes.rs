//! Shore boxes found by whole degrees: a table of hundreds that may overlap.

use super::harbours::Harbour;

const CELLS_LON: usize = 360;
const CELLS_LAT: usize = 180;

/// Boxes in the harbours' layout, and which of them reach into each whole degree of latitude and
/// longitude. The land function runs at every sample anywhere on the globe, and with 94 island
/// tiles a scan of them all slowed the continental pass past its tests' time limits (PR 424).
pub(super) struct IndexedBoxes {
    /// The boxes with their ids, in file order.
    all: Vec<(String, Harbour)>,
    /// Where the boxes of cell `y * 360 + x` (`y` from 90° S, `x` from 180° W) start in `boxes`,
    /// and the end after the last cell.
    start: Vec<u32>,
    boxes: Vec<u32>,
}

fn cell_x(lon: f64) -> usize {
    ((lon + 180.0).floor() as isize).clamp(0, CELLS_LON as isize - 1) as usize
}

fn cell_y(lat: f64) -> usize {
    ((lat + 90.0).floor() as isize).clamp(0, CELLS_LAT as isize - 1) as usize
}

impl IndexedBoxes {
    pub(super) fn new(all: Vec<(String, Harbour)>) -> Self {
        let mut cells = vec![Vec::new(); CELLS_LON * CELLS_LAT];
        for (k, (_, h)) in all.iter().enumerate() {
            let k = u32::try_from(k).expect("shore boxes fit u32");
            for y in cell_y(h.south())..=cell_y(h.north()) {
                for x in cell_x(h.west())..=cell_x(h.east()) {
                    cells[y * CELLS_LON + x].push(k);
                }
            }
        }
        let mut start = Vec::with_capacity(cells.len() + 1);
        let mut boxes = Vec::new();
        for cell in &cells {
            start.push(u32::try_from(boxes.len()).expect("index fits u32"));
            boxes.extend_from_slice(cell);
        }
        start.push(u32::try_from(boxes.len()).expect("index fits u32"));
        Self { all, start, boxes }
    }

    pub(super) fn all(&self) -> &[(String, Harbour)] {
        &self.all
    }

    /// The distance (m, positive on land) to the shore at a point some box holds, with the box's
    /// weight: 0 on its edge, 1 from [`super::harbours::BLEND_M`] inside it on. Where boxes
    /// overlap, the one the point lies deepest inside.
    pub(super) fn shore_m(&self, lat: f64, lon: f64) -> Option<(f64, f64)> {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        let c = cell_y(lat) * CELLS_LON + cell_x(lon);
        deepest(
            self.boxes[self.start[c] as usize..self.start[c + 1] as usize]
                .iter()
                .map(|&k| &self.all[k as usize].1),
            lat,
            lon,
        )
    }

    /// [`Self::shore_m`] by testing every box: what the index must agree with.
    #[cfg(test)]
    pub(super) fn shore_m_scanning_all(&self, lat: f64, lon: f64) -> Option<(f64, f64)> {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        deepest(self.all.iter().map(|(_, h)| h), lat, lon)
    }
}

fn deepest<'a>(boxes: impl Iterator<Item = &'a Harbour>, lat: f64, lon: f64) -> Option<(f64, f64)> {
    boxes
        .filter(|h| h.holds(lat, lon))
        .filter_map(|h| h.at(lat, lon))
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

#[cfg(test)]
mod tests {
    use super::super::{cities, islands};
    use super::IndexedBoxes;

    /// The degree index finds what testing every box finds, bit for bit: at points on and just
    /// past each box's corners and edges, and at points spread over the globe and inside every
    /// box.
    fn agrees_with_a_scan(table: &IndexedBoxes) {
        let mut points = Vec::new();
        for (_, h) in table.all() {
            let (w, s, e, n) = (h.west(), h.south(), h.east(), h.north());
            for lat in [s - 1e-9, s, (s + n) / 2.0, n, n + 1e-9] {
                for lon in [w - 1e-9, w, (w + e) / 2.0, e, e + 1e-9] {
                    points.push((lat, lon));
                }
            }
            for k in 0..200 {
                let f = f64::from(k) / 199.0;
                let g = (f * 7.31).fract();
                points.push((s + (n - s) * f, w + (e - w) * g));
            }
        }
        // Whole degrees, where a point falls on a cell's edge, and a spread over the globe.
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        for _ in 0..200_000 {
            points.push((next() * 180.0 - 90.0, next() * 360.0 - 180.0));
        }
        for lat in -90..=90 {
            for lon in -180..=180 {
                points.push((f64::from(lat), f64::from(lon)));
            }
        }
        let mut inside = 0;
        for (lat, lon) in points {
            let (found, scanned) = (
                table.shore_m(lat, lon),
                table.shore_m_scanning_all(lat, lon),
            );
            assert_eq!(
                found.map(|(d, w)| (d.to_bits(), w.to_bits())),
                scanned.map(|(d, w)| (d.to_bits(), w.to_bits())),
                "at {lat}, {lon}"
            );
            inside += usize::from(found.is_some());
        }
        assert!(inside > 10_000, "points inside a box: {inside}");
    }

    #[test]
    fn the_island_index_finds_what_a_scan_of_every_box_finds() {
        agrees_with_a_scan(islands::table());
    }

    #[test]
    fn the_city_index_finds_what_a_scan_of_every_box_finds() {
        agrees_with_a_scan(cities::table());
    }
}
