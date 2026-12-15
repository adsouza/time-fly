//! Documented roof triangles also describe occupied ground. Holes and separate wings
//! survive the bake because no triangle spans the empty space between them.
use std::collections::HashMap;

use crate::settlement::layout::OrientedRect;
use bevy_math::DVec2;

/// Each geographic frame's longitude/latitude bounds in ten-millionths of a degree and
/// calendar-year extent. The web fetches the index with its other startup tables.
static INDEX: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
    serde_json::from_str(crate::packed::packed_text!("landmarks/ohm/index.json"))
        .expect("OHM building pack index")
});

/// Frames that can cover a latitude band of radius `dy` and its enclosing longitude band.
pub fn nearby_frames(lat: f64, lon: f64, dy: f64, year: f64) -> Vec<usize> {
    frames_in(&INDEX, lat, lon, dy, year)
}

pub fn nearby_industry_frames(lat: f64, lon: f64, dy: f64, year: f64) -> Vec<usize> {
    static INDUSTRY: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("industry/ohm/index.json"))
            .expect("OHM industry index")
    });
    frames_in(&INDUSTRY, lat, lon, dy, year)
}

/// Overture pier outlines and the buildings supported by mapped deck polygons.
pub fn nearby_pier_frames(lat: f64, lon: f64, dy: f64, year: f64) -> Vec<usize> {
    if !(2026.0..2027.0).contains(&year) {
        return vec![];
    }
    static PIERS: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("industry/modern/index.json"))
            .expect("modern pier index")
    });
    frames_in(&PIERS, lat, lon, dy, year)
}

pub fn nearby_road_frames(lat: f64, lon: f64, dy: f64, year: f64) -> Vec<usize> {
    static ROADS: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("roads/historical/index.json"))
            .expect("dated roads index")
    });
    frames_in(&ROADS, lat, lon, dy, year)
}

/// Dated OSM data fills gaps in the historical surveys. At Present the
/// contemporary metro surveys have their own coverage and precedence rules.
pub fn nearby_osm_packs(lat: f64, lon: f64, dy: f64, year: f64) -> (Vec<usize>, Vec<usize>) {
    if year >= 2026. {
        return (vec![], vec![]);
    }
    static BUILDINGS: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!(
            "osm/history/buildings/index.json"
        ))
        .expect("dated OSM building index")
    });
    static ROADS: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("osm/history/roads/index.json"))
            .expect("dated OSM road index")
    });
    (
        frames_in(&BUILDINGS, lat, lon, dy, year),
        frames_in(&ROADS, lat, lon, dy, year),
    )
}

pub fn nearby_modern_road_frames(lat: f64, lon: f64, dy: f64, year: f64) -> Vec<usize> {
    if !(2026.0..2027.0).contains(&year) {
        return vec![];
    }
    static INDEX: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("roads/modern/index.json"))
            .expect("modern street index")
    });
    frames_in(&INDEX, lat, lon, dy, year)
}

/// Present-day Overture building bundles. Earlier snapshots need neither the
/// index nor any frame payloads from this layer.
pub fn nearby_modern_building_packs(lat: f64, lon: f64, dy: f64, year: f64) -> Vec<usize> {
    if !(2026.0..2027.0).contains(&year) {
        return vec![];
    }
    static BUILDINGS: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("buildings/modern/index.json"))
            .expect("modern building index")
    });
    frames_in(&BUILDINGS, lat, lon, dy, year)
}

/// Latitude bands keep queries local without splitting wrapped longitudes.
/// IDs retain manifest order because consumers resolve overlaps in that order.
#[derive(serde::Deserialize)]
#[serde(from = "Vec<[f64; 6]>")]
struct FrameIndex {
    bounds: Vec<[f64; 6]>,
    bands: Vec<Vec<usize>>,
}

fn band(lat: f64) -> usize {
    ((lat + 90.).floor() as usize).min(179)
}

impl From<Vec<[f64; 6]>> for FrameIndex {
    fn from(bounds: Vec<[f64; 6]>) -> Self {
        let mut bands = vec![Vec::new(); 180];
        for (id, b) in bounds.iter().enumerate() {
            for row in &mut bands[band(b[1] * 1e-7)..=band(b[3] * 1e-7)] {
                row.push(id);
            }
        }
        Self { bounds, bands }
    }
}

fn frames_in(index: &FrameIndex, lat: f64, lon: f64, dy: f64, year: f64) -> Vec<usize> {
    let (lo, hi) = (band(lat - dy), band(lat + dy));
    let mut ids = Vec::new();
    for row in lo..=hi {
        for &id in &index.bands[row] {
            let b = &index.bounds[id];
            // Visit frames spanning multiple query bands just once.
            if (row == lo || band(b[1] * 1e-7) == row) && frame_covers(b, lat, lon, dy, year) {
                ids.push(id);
            }
        }
    }
    if lo != hi {
        ids.sort_unstable();
    }
    ids
}

#[cfg(test)]
#[test]
fn latitude_bands_preserve_order_dates_and_wrapped_coverage() {
    let index = FrameIndex::from(vec![
        [-180e7, 1e7, -179e7, 90e7, 1990., 2026.],
        [179e7, -90e7, 180e7, 90e7, 1800., 2027.],
        [-180e7, -90e7, 180e7, 0., 1990., 2026.],
    ]);
    for lat in [-90., -1., 0., 0.99, 1., 1.5, 90.] {
        for lon in [-180., -179.99, 179.99, 180.] {
            for year in [1800., 1990., 2026., 2027.] {
                for dy in [0., 0.02, 2.] {
                    let expected: Vec<_> = index
                        .bounds
                        .iter()
                        .enumerate()
                        .filter_map(|(i, b)| frame_covers(b, lat, lon, dy, year).then_some(i))
                        .collect();
                    assert_eq!(frames_in(&index, lat, lon, dy, year), expected);
                }
            }
        }
    }
}

pub fn frame_covers(bounds: &[f64; 6], lat: f64, lon: f64, dy: f64, year: f64) -> bool {
    let dx = if lat.abs() + dy >= 90. {
        180.
    } else {
        dy / (lat.abs() + dy).to_radians().cos()
    };
    let [x0, y0, x1, y1, a, b] = *bounds;
    a <= year
        && year < b
        && y0 * 1e-7 <= lat + dy
        && y1 * 1e-7 >= lat - dy
        && [-360., 0., 360.]
            .into_iter()
            .any(|off| x0 * 1e-7 <= lon + off + dx && x1 * 1e-7 >= lon + off - dx)
}

const CELL_M: f64 = 64.0;

#[derive(Clone, Default, Debug)]
pub struct SurveyGround<T = ()> {
    cells: HashMap<(i32, i32), Vec<usize>>,
    triangles: Vec<([DVec2; 3], T)>,
}

fn cells(lo: DVec2, hi: DVec2) -> impl Iterator<Item = (i32, i32)> {
    let lo = (lo / CELL_M).floor().as_ivec2();
    let hi = (hi / CELL_M).floor().as_ivec2();
    (lo.x..=hi.x).flat_map(move |x| (lo.y..=hi.y).map(move |y| (x, y)))
}

impl SurveyGround {
    pub fn insert(&mut self, t: [DVec2; 3]) {
        self.insert_with(t, ());
    }
}

impl<T> SurveyGround<T> {
    /// Skyline districts retain the top elevation of each triangle. Ordinary
    /// ground reservations use the same index with a zero-sized payload.
    pub fn insert_with(&mut self, t: [DVec2; 3], value: T) {
        let id = self.triangles.len();
        self.triangles.push((t, value));
        for key in cells(t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2])) {
            self.cells.entry(key).or_default().push(id);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }

    pub fn overlaps(&self, rect: &OrientedRect) -> bool {
        !self.is_empty() && self.overlapping(rect).next().is_some()
    }

    // A triangle spanning several cells can appear more than once.
    fn overlapping(&self, rect: &OrientedRect) -> impl Iterator<Item = &T> {
        let corners = rect.corners().map(DVec2::from);
        let (s, c) = rect.yaw.sin_cos();
        let lo = corners
            .into_iter()
            .fold(DVec2::splat(f64::INFINITY), DVec2::min);
        let hi = corners
            .into_iter()
            .fold(DVec2::splat(f64::NEG_INFINITY), DVec2::max);
        cells(lo, hi)
            .filter_map(move |key| self.cells.get(&key))
            .flatten()
            .filter_map(move |&i| {
                let (t, value) = &self.triangles[i];
                let axes = [
                    DVec2::new(c, -s),
                    DVec2::new(s, c),
                    (t[1] - t[0]).perp(),
                    (t[2] - t[1]).perp(),
                    (t[0] - t[2]).perp(),
                ];
                axes.iter()
                    .all(|axis| {
                        let p = t.map(|v| v.dot(*axis));
                        let q = corners.map(|v| v.dot(*axis));
                        let min = |a: &[f64]| a.iter().copied().fold(f64::INFINITY, f64::min);
                        let max = |a: &[f64]| a.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                        min(&p) <= max(&q) && min(&q) <= max(&p)
                    })
                    .then_some(value)
            })
    }

    pub fn near(&self, x: f64, z: f64, radius: f64) -> bool {
        self.overlaps(&OrientedRect {
            centre: [x, z],
            half: [radius; 2],
            yaw: 0.0,
        })
    }
}

impl SurveyGround<f32> {
    /// Highest indexed elevation in a square around a sample.
    pub fn height_near(&self, x: f64, z: f64, radius: f64) -> Option<f32> {
        self.roof_height(&OrientedRect {
            centre: [x, z],
            half: [radius; 2],
            yaw: 0.,
        })
    }

    /// Highest active skyline surface intersecting a proposed building part.
    pub fn roof_height(&self, rect: &OrientedRect) -> Option<f32> {
        if self.is_empty() {
            return None;
        }
        self.overlapping(rect).copied().max_by(f32::total_cmp)
    }
}

/// The local grid used to find short spaces enclosed by mapped buildings. Frame bounds,
/// roads and point proxies never seed this grid.
pub const MAPPED_CELL_M: f64 = 12.;
/// A supporting roof edge may lie three cells away on a cardinal ray or two diagonally.
pub const MAPPED_SUPPORT_M: f64 = 3. * MAPPED_CELL_M;
const OBSERVED: u16 = 1 << 8;
const EDGE: u16 = 1 << 9;
const RAYS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

fn mapped_cell(p: DVec2) -> (i32, i32) {
    let c = (p / MAPPED_CELL_M).floor().as_ivec2();
    (c.x, c.y)
}

fn bracketed(mask: u16) -> bool {
    // At least two different axes must see a roof edge on *both* sides. A single
    // frontage or the empty land outside the last row of mapped houses stays available.
    ((mask & (mask >> 4)) & 15).count_ones() >= 2
}

/// Building-only coverage. Real outer rings include their own enclosed courtyards, while
/// the physical ground/planting reservation continues to use the triangulated roof with holes.
#[derive(Clone, Debug, Default)]
pub struct MappedBlocks {
    outlines: Vec<Box<[DVec2]>>,
    outline_cells: HashMap<(i32, i32), Vec<usize>>,
    coverage: MappedCoverage,
}

/// Just the grid, without the geometric index used to reserve lots. The terrain
/// can track roofs that were placed independently of rejected reservations.
#[derive(Clone, Debug, Default)]
pub struct MappedCoverage {
    support: HashMap<(i32, i32), u16>,
}

impl MappedBlocks {
    /// Call only for an active, located building polygon, before its tile ownership test.
    pub fn insert_outline(&mut self, ring: &[DVec2]) {
        if ring.len() < 3 {
            return;
        }
        let lo = ring.iter().copied().fold(ring[0], DVec2::min);
        let hi = ring.iter().copied().fold(ring[0], DVec2::max);
        for c in cells(lo, hi) {
            self.outline_cells
                .entry(c)
                .or_default()
                .push(self.outlines.len());
        }
        self.outlines.push(ring.into());

        self.coverage.insert_outline(ring);
    }
}

impl MappedCoverage {
    pub fn insert_outline(&mut self, ring: &[DVec2]) {
        if ring.len() < 3 {
            return;
        }
        let lo = ring.iter().copied().fold(ring[0], DVec2::min);
        let hi = ring.iter().copied().fold(ring[0], DVec2::max);
        let edges = || {
            ring.iter()
                .copied()
                .zip(ring.iter().copied().cycle().skip(1))
        };
        for (a, b) in edges() {
            // Sub-cell samples also register thin wings which miss every cell centre.
            let n = ((b - a).abs().max_element() / (MAPPED_CELL_M * 0.5)).ceil() as usize;
            for j in 0..n {
                self.mark_edge(mapped_cell(a.lerp(b, j as f64 / n as f64)));
            }
        }
        let mut crossings = Vec::new();
        for cz in mapped_cell(lo).1..=mapped_cell(hi).1 {
            let z = (f64::from(cz) + 0.5) * MAPPED_CELL_M;
            crossings.clear();
            for (a, b) in edges().filter(|(a, b)| (a.y > z) != (b.y > z)) {
                crossings.push(a.x + (z - a.y) * (b.x - a.x) / (b.y - a.y));
            }
            crossings.sort_unstable_by(f64::total_cmp);
            for &[left, right] in crossings.as_chunks::<2>().0 {
                let first = (left / MAPPED_CELL_M - 0.5).ceil() as i32;
                let last = (right / MAPPED_CELL_M - 0.5).floor() as i32;
                for cx in first..=last {
                    *self.support.entry((cx, cz)).or_default() |= OBSERVED;
                }
            }
        }
    }

    fn mark_edge(&mut self, (x, z): (i32, i32)) {
        let mask = self.support.entry((x, z)).or_default();
        if *mask & EDGE != 0 {
            return;
        }
        *mask |= OBSERVED | EDGE;
        for (i, (dx, dz)) in RAYS.into_iter().enumerate() {
            let steps = if dx == 0 || dz == 0 { 3 } else { 2 };
            for step in 1..=steps {
                *self
                    .support
                    .entry((x + dx * step, z + dz * step))
                    .or_default() |= 1 << i;
            }
        }
    }

    pub fn covered_cells(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.support
            .iter()
            .filter_map(|(&c, &m)| (m & OBSERVED != 0 || bracketed(m)).then_some(c))
    }
}

impl MappedBlocks {
    /// The regional terrain painter samples bounded coverage at its own resolution.
    pub fn contains(&self, point: DVec2) -> bool {
        self.coverage
            .support
            .get(&mapped_cell(point))
            .is_some_and(|&m| m & OBSERVED != 0 || bracketed(m))
    }

    pub fn covered_cells(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.coverage.covered_cells()
    }

    /// Both near lots and far masses test their whole oriented footprint. Isolated roofs
    /// use their precise outline; the inferred cells apply only between surrounding outlines.
    pub fn overlaps(&self, rect: &OrientedRect) -> bool {
        self.intersects(rect, true)
    }

    /// A street can run through an open space between mapped buildings.
    /// Only actual outlines block its route, not inferred infill coverage.
    pub fn overlaps_outline(&self, rect: &OrientedRect) -> bool {
        self.intersects(rect, false)
    }

    fn intersects(&self, rect: &OrientedRect, include_infill: bool) -> bool {
        if self.outlines.is_empty() {
            return false;
        }
        let corners = rect.corners().map(DVec2::from);
        let lo = corners.into_iter().fold(corners[0], DVec2::min);
        let hi = corners.into_iter().fold(corners[0], DVec2::max);
        if cells(lo, hi).any(|key| {
            self.outline_cells.get(&key).is_some_and(|ids| {
                ids.iter()
                    .any(|&i| outline_overlaps(rect, &self.outlines[i]))
            })
        }) {
            return true;
        }
        if !include_infill {
            return false;
        }
        let (x0, z0) = mapped_cell(lo);
        let (x1, z1) = mapped_cell(hi);
        let h = MAPPED_CELL_M / 2.;
        let (s, c) = rect.yaw.sin_cos();
        let projection = h * (s.abs() + c.abs());
        (x0..=x1).any(|x| {
            (z0..=z1).any(|z| {
                if !self
                    .coverage
                    .support
                    .get(&(x, z))
                    .is_some_and(|&m| bracketed(m))
                {
                    return false;
                }
                // The grid bounds above already cover the two grid axes of the SAT.
                let [u, v] = rect.to_local(
                    (f64::from(x) + 0.5) * MAPPED_CELL_M,
                    (f64::from(z) + 0.5) * MAPPED_CELL_M,
                );
                u.abs() <= rect.half[0] + projection && v.abs() <= rect.half[1] + projection
            })
        })
    }
}

fn outline_overlaps(rect: &OrientedRect, ring: &[DVec2]) -> bool {
    let local = |p: DVec2| DVec2::from(rect.to_local(p.x, p.y));
    let half = DVec2::from(rect.half);
    let mut inside = false;
    let mut a = local(ring[ring.len() - 1]);
    for &p in ring {
        let b = local(p);
        // Segment versus local rectangle: both rectangle axes and the edge normal.
        if a.min(b).cmple(half).all() && a.max(b).cmpge(-half).all() {
            let d = b - a;
            if a.perp_dot(d).abs() <= half.x * d.y.abs() + half.y * d.x.abs() {
                return true;
            }
        }
        if (a.y > 0.) != (b.y > 0.) && a.x - a.y * (b.x - a.x) / (b.y - a.y) > 0. {
            inside = !inside;
        }
        a = b;
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lot(x: f64, z: f64, half: [f64; 2], yaw: f64) -> OrientedRect {
        OrientedRect {
            centre: [x, z],
            half,
            yaw,
        }
    }

    fn outline(x: f64, z: f64) -> [DVec2; 4] {
        lot(x, z, [3., 3.], 0.).corners().map(DVec2::from)
    }

    #[test]
    fn bracketed_houses_reserve_interiors_for_near_lots_and_distant_masses() {
        // Four small buildings around an open square, straddling the zero tile boundary.
        let mut blocks = MappedBlocks::default();
        for (x, z) in [(-18., 6.), (30., 6.), (6., -18.), (6., 30.)] {
            blocks.insert_outline(&outline(x, z));
        }
        assert!(blocks.contains(DVec2::new(6., 6.)));
        assert!(blocks.covered_cells().any(|c| c == (0, 0)));
        assert!(blocks.overlaps(&lot(6., 6., [2., 2.], 0.4)));
        assert!(!blocks.overlaps_outline(&lot(6., 6., [2., 2.], 0.4)));
        assert!(blocks.overlaps_outline(&lot(-18., 6., [2., 2.], 0.4)));
        // The corner of a larger rotated mass enters the supported cell.
        assert!(blocks.overlaps(&lot(12., 14., [12., 2.], -0.7)));
        assert!(!blocks.overlaps(&lot(74., 6., [3., 2.], 0.3)));
    }

    #[test]
    fn an_open_frontage_and_an_isolated_outline_leave_unmapped_lots_available() {
        let mut blocks = MappedBlocks::default();
        for x in [-18., 6., 30.] {
            blocks.insert_outline(&outline(x, 6.));
        }
        assert!(!blocks.overlaps(&lot(6., 29., [2., 2.], 0.2)));
        assert!(!blocks.overlaps(&lot(18., 6., [2., 2.], 0.)));
        // Cell coverage may be coarse for paint. The exact roof edge governs a solitary lot.
        assert!(blocks.overlaps(&lot(30., 6., [1., 1.], 0.)));
        assert!(!blocks.overlaps(&lot(34.5, 6., [1., 1.], 0.)));
    }

    #[test]
    fn a_concave_outer_ring_preserves_its_shape_while_reserving_a_crossing_mass() {
        let mut blocks = MappedBlocks::default();
        blocks.insert_outline(
            &[
                [0., 0.],
                [60., 0.],
                [60., 6.],
                [6., 6.],
                [6., 60.],
                [0., 60.],
            ]
            .map(DVec2::from),
        );
        assert!(!blocks.overlaps(&lot(47., 45., [2., 2.], 0.)));
        assert!(blocks.overlaps(&lot(30., 3., [1., 20.], 0.3)));
    }

    #[test]
    fn skyline_height_uses_the_tallest_intersection_and_ignores_nearby_roofs() {
        let mut roofs = SurveyGround::default();
        let at = |x| [[x, 0.], [x + 10., 0.], [x + 10., 10.]].map(DVec2::from);
        roofs.insert_with(at(60.), 22.);
        roofs.insert_with(at(60.), 8.);
        roofs.insert_with(at(74.), 90.);
        assert_eq!(roofs.roof_height(&lot(65., 3., [3., 1.], 0.2)), Some(22.));
        assert_eq!(roofs.roof_height(&lot(72., 3., [0.5; 2], 0.)), None);
        assert_eq!(roofs.roof_height(&lot(72., 3., [8., 1.], 0.)), Some(90.));
    }

    #[test]
    fn narrow_wings_cross_cells_without_filling_the_courtyard() {
        let mut ground = SurveyGround::default();
        ground.insert([[60., 0.], [70., 0.], [70., 100.]].map(DVec2::from));
        assert!(ground.near(68., 30., 0.1));
        assert!(!ground.near(45., 30., 2.));
        assert!(ground.overlaps(&OrientedRect {
            centre: [67., 35.],
            half: [15., 0.2],
            yaw: 0.8
        }));
    }
}
