//! Documented roof triangles also describe occupied ground. Holes and separate wings
//! survive the bake because no triangle spans the empty space between them.
use super::replanned::todays_streets;
use crate::cell_map::CellMap;
use crate::deep_time::YearCe;
use crate::geo::LatLonBox;
use crate::lookup::examined;

use crate::settlement::layout::OrientedRect;
use bevy_math::{DVec2, Vec2};

/// Each geographic frame's longitude/latitude bounds in ten-millionths of a degree and
/// calendar-year extent. The web fetches the index with its other startup tables.
static INDEX: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
    serde_json::from_str(crate::packed::packed_text!("landmarks/ohm/index.json"))
        .expect("OHM building pack index")
});

/// Frames that can cover a latitude band of radius `dy` and its enclosing longitude band.
pub fn nearby_frames(lat: f64, lon: f64, dy: f64, year: YearCe) -> Vec<usize> {
    frames_in(&INDEX, lat, lon, dy, year)
}

pub fn nearby_industry_frames(lat: f64, lon: f64, dy: f64, year: YearCe) -> Vec<usize> {
    static INDUSTRY: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("industry/ohm/index.json"))
            .expect("OHM industry index")
    });
    frames_in(&INDUSTRY, lat, lon, dy, year)
}

/// Overture pier outlines and the buildings supported by mapped deck polygons. The surveyed
/// cities' are the Present's; some countries' marinas come from an estimated earlier year on.
pub fn nearby_pier_frames(lat: f64, lon: f64, dy: f64, year: YearCe) -> Vec<usize> {
    static PIERS: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("industry/modern/index.json"))
            .expect("modern pier index")
    });
    frames_in(&PIERS, lat, lon, dy, year)
}

static HISTORICAL_ROADS: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
    serde_json::from_str(crate::packed::packed_text!("roads/historical/index.json"))
        .expect("dated roads index")
});

pub fn nearby_road_frames(lat: f64, lon: f64, dy: f64, year: YearCe) -> Vec<usize> {
    frames_in(&HISTORICAL_ROADS, lat, lon, dy, year)
}

/// What each OpenHistoricalMap road pack spans, by its number.
pub fn historical_road_boxes() -> impl Iterator<Item = LatLonBox> {
    HISTORICAL_ROADS
        .bounds
        .iter()
        .map(|&[west, south, east, north, ..]| {
            LatLonBox::new(
                [south, north].map(|e7| e7 * 1e-7),
                [west, east].map(|e7| e7 * 1e-7),
            )
        })
}

/// Dated OSM data fills gaps in the historical surveys. At Present the
/// contemporary metro surveys have their own coverage and precedence rules.
pub fn nearby_osm_packs(lat: f64, lon: f64, dy: f64, year: YearCe) -> (Vec<usize>, Vec<usize>) {
    if year >= YearCe(2026.0) {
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

/// Today's streets, for the Present and for each earlier stop whose cities take them
/// ([`todays_streets`]).
pub fn nearby_modern_road_frames(lat: f64, lon: f64, dy: f64, year: YearCe) -> Vec<usize> {
    // A box `dy` degrees to each side reaches half as far again at its corners.
    if year >= YearCe(2027.0) || !todays_streets(lat, lon, dy * 111.2 * 1.5, year) {
        return vec![];
    }
    static INDEX: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("roads/modern/index.json"))
            .expect("modern street index")
    });
    // The index dates them all at the Present.
    frames_in(&INDEX, lat, lon, dy, year.max(YearCe::PRESENT))
}

/// The zoom 14 tiles that the present-day street survey covers, sorted: each a little-endian `u32`
/// of its column over its row (16 bits each).
pub fn modern_street_tiles() -> &'static [[u8; 4]] {
    crate::packed::packed_bytes!("roads/modern/coverage.bin")
        .as_chunks()
        .0
}

/// The street grids at that survey's edge, as `tools/bakers/bake_suburban_streets.py` lists them.
pub fn modern_street_fringe() -> &'static str {
    crate::packed::packed_text!("roads/modern/fringe.json")
}

/// Present-day Overture building bundles. Earlier snapshots need neither the
/// index nor any frame payloads from this layer.
pub fn nearby_modern_building_packs(lat: f64, lon: f64, dy: f64, year: YearCe) -> Vec<usize> {
    if !(YearCe(2026.0)..YearCe(2027.0)).contains(&year) {
        return vec![];
    }
    static BUILDINGS: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("buildings/modern/index.json"))
            .expect("modern building index")
    });
    frames_in(&BUILDINGS, lat, lon, dy, year)
}

/// The packs of golf courses ([`super::golf`]) within `dy` degrees that `year` could have.
pub fn nearby_golf_packs(lat: f64, lon: f64, dy: f64, year: YearCe) -> Vec<usize> {
    static COURSES: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("golf/index.json"))
            .expect("golf course index")
    });
    frames_in(&COURSES, lat, lon, dy, year)
}

/// The packs of power lines ([`crate::settlement::power`]) within `dy` degrees that `year` could
/// have.
pub fn nearby_power_packs(lat: f64, lon: f64, dy: f64, year: YearCe) -> Vec<usize> {
    static LINES: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("power/index.json"))
            .expect("power line index")
    });
    frames_in(&LINES, lat, lon, dy, year)
}

/// Whether the present-day building survey covers `(lat, lon)`: it lies in one of the windows the
/// survey was cut to. A pack's own bounds reach over ground that no window covers.
pub fn in_building_window(lat: f64, lon: f64) -> bool {
    static WINDOWS: std::sync::LazyLock<FrameIndex> = std::sync::LazyLock::new(|| {
        let bytes = crate::packed::packed_bytes!("buildings/modern/windows.bin");
        let window = |b: &[u8; 16]| {
            let edge = |i: usize| f64::from(i32::from_le_bytes(b.as_chunks::<4>().0[i]));
            [edge(0), edge(1), edge(2), edge(3), 2026., 2027.]
        };
        let windows: Vec<_> = bytes.as_chunks::<16>().0.iter().map(window).collect();
        FrameIndex::from(windows)
    });
    examined("building windows", &WINDOWS.bands[band(lat)])
        .any(|&id| frame_covers(&WINDOWS.bounds[id], lat, lon, 0., YearCe::PRESENT))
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

fn frames_in(index: &FrameIndex, lat: f64, lon: f64, dy: f64, year: YearCe) -> Vec<usize> {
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
fn a_building_window_ends_where_the_survey_was_cut() {
    // The west edge of Lucknow's windows, south of the middle, and a World Heritage site's.
    assert!(in_building_window(26.835, 80.9255));
    assert!(!in_building_window(26.835, 80.9240));
    assert!(in_building_window(26.855, 80.9240));
    assert!(!in_building_window(0., -150.));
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
                        .filter_map(|(i, b)| {
                            frame_covers(b, lat, lon, dy, YearCe(year)).then_some(i)
                        })
                        .collect();
                    assert_eq!(frames_in(&index, lat, lon, dy, YearCe(year)), expected);
                }
            }
        }
    }
}

pub fn frame_covers(bounds: &[f64; 6], lat: f64, lon: f64, dy: f64, year: YearCe) -> bool {
    let dx = if lat.abs() + dy >= 90. {
        180.
    } else {
        dy / (lat.abs() + dy).to_radians().cos()
    };
    let [x0, y0, x1, y1, a, b] = *bounds;
    YearCe(a) <= year
        && year < YearCe(b)
        && y0 * 1e-7 <= lat + dy
        && y1 * 1e-7 >= lat - dy
        && [-360., 0., 360.]
            .into_iter()
            .any(|off| x0 * 1e-7 <= lon + off + dx && x1 * 1e-7 >= lon + off - dx)
}

const CELL_M: f64 = 64.0;

const MAX_COMPACT_GRID_CELLS: u64 = 262_144;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
enum CellIndex {
    Dynamic(CellMap<(i32, i32), Vec<u32>>),
    Compact {
        min: (i32, i32),
        width: u32,
        height: u32,
        offsets: Box<[u32]>,
        entries: Box<[u32]>,
    },
}

impl Default for CellIndex {
    fn default() -> Self {
        Self::Dynamic(CellMap::default())
    }
}

#[derive(Clone, Default, Debug, serde::Serialize, serde::Deserialize)]
pub struct SurveyGround<T = ()> {
    origin: DVec2,
    /// Which triangles stand in each square, those of the greatest value first
    /// ([`file_by_value`]).
    index: CellIndex,
    triangles: Vec<([Vec2; 3], T)>,
}

fn cells(lo: DVec2, hi: DVec2) -> impl Iterator<Item = (i32, i32)> {
    let lo = (lo / CELL_M).floor().as_ivec2();
    let hi = (hi / CELL_M).floor().as_ivec2();
    (lo.x..=hi.x).flat_map(move |x| (lo.y..=hi.y).map(move |y| (x, y)))
}

fn cells_f32(origin: DVec2, t: [Vec2; 3]) -> impl Iterator<Item = (i32, i32)> {
    let lo = t[0].min(t[1]).min(t[2]).as_dvec2() + origin;
    let hi = t[0].max(t[1]).max(t[2]).as_dvec2() + origin;
    cells(lo, hi)
}

/// Files the triangle `id` in a square's `list`, kept greatest value first so that
/// [`SurveyGround::roof_height`] can leave the square at the first triangle no higher than one it
/// has found. Equal values keep the order they came in.
fn file_by_value<T: PartialOrd>(list: &mut Vec<u32>, triangles: &[([Vec2; 3], T)], id: u32) {
    let value = &triangles[id as usize].1;
    let at = list.partition_point(|&i| triangles[i as usize].1 >= *value);
    list.insert(at, id);
}

/// Whether the triangle at an index of `triangles` overlaps `rect`, by separating axes.
fn touching<'a, T>(
    triangles: &'a [([Vec2; 3], T)],
    origin: DVec2,
    rect: &OrientedRect,
) -> impl Fn(u32) -> bool + 'a {
    let corners = rect.corners().map(|p| (DVec2::from(p) - origin).as_vec2());
    let (s, c) = rect.yaw.sin_cos();
    let axis_x = Vec2::new(c as f32, -s as f32);
    let axis_y = Vec2::new(s as f32, c as f32);
    move |i| {
        let t = &triangles[i as usize].0;
        let axes = [
            axis_x,
            axis_y,
            (t[1] - t[0]).perp(),
            (t[2] - t[1]).perp(),
            (t[0] - t[2]).perp(),
        ];
        axes.iter().all(|axis| {
            let p = t.map(|v| v.dot(*axis));
            let q = corners.map(|v| v.dot(*axis));
            let min = |a: &[f32]| a.iter().copied().fold(f32::INFINITY, f32::min);
            let max = |a: &[f32]| a.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            min(&p) <= max(&q) && min(&q) <= max(&p)
        })
    }
}

/// The squares `rect` touches: not all under its bounds, which are mostly bare round a long
/// building set aslant.
fn cells_under(rect: &OrientedRect) -> impl Iterator<Item = (i32, i32)> {
    // More than what rounding the corners to `f32` moves them.
    const SLACK_M: f64 = 0.01;
    let corners = rect.corners().map(DVec2::from);
    let lo = corners.into_iter().fold(DVec2::INFINITY, DVec2::min);
    let hi = corners.into_iter().fold(DVec2::NEG_INFINITY, DVec2::max);
    let (centre, half) = (DVec2::from(rect.centre), DVec2::from(rect.half));
    let (s, c) = rect.yaw.sin_cos();
    let axes = [(DVec2::new(c, -s), half.x), (DVec2::new(s, c), half.y)];
    cells(lo, hi).filter(move |&(x, z)| {
        let from_centre = DVec2::new(f64::from(x) + 0.5, f64::from(z) + 0.5) * CELL_M - centre;
        axes.iter().all(|(axis, half)| {
            let square_half = CELL_M / 2. * (axis.x.abs() + axis.y.abs());
            from_centre.dot(*axis).abs() <= half + square_half + SLACK_M
        })
    })
}

impl SurveyGround {
    pub fn insert(&mut self, t: [DVec2; 3]) {
        self.insert_with(t, ());
    }
}

impl<T: PartialOrd> SurveyGround<T> {
    fn ensure_dynamic(&mut self) {
        if let CellIndex::Compact {
            min: (min_x, min_z),
            width,
            height,
            offsets,
            entries,
        } = &self.index
        {
            let mut map = CellMap::default();
            let w = *width as usize;
            let h = *height as usize;
            for dz in 0..h {
                for dx in 0..w {
                    let i = dz * w + dx;
                    let start = offsets[i] as usize;
                    let end = offsets[i + 1] as usize;
                    if start < end {
                        map.insert(
                            (min_x + dx as i32, min_z + dz as i32),
                            entries[start..end].to_vec(),
                        );
                    }
                }
            }
            self.index = CellIndex::Dynamic(map);
        }
    }

    fn cell_slice(&self, key: (i32, i32)) -> &[u32] {
        match &self.index {
            CellIndex::Dynamic(map) => map.get(&key).map_or(&[], Vec::as_slice),
            CellIndex::Compact {
                min: (min_x, min_z),
                width,
                height,
                offsets,
                entries,
            } => {
                let dx = key.0.checked_sub(*min_x);
                let dz = key.1.checked_sub(*min_z);
                let (Some(dx), Some(dz)) = (dx, dz) else {
                    return &[];
                };
                if dx < 0 || dz < 0 || dx as u32 >= *width || dz as u32 >= *height {
                    return &[];
                }
                let i = dz as usize * *width as usize + dx as usize;
                &entries[offsets[i] as usize..offsets[i + 1] as usize]
            }
        }
    }

    /// Skyline districts retain the top elevation of each triangle. Ordinary
    /// ground reservations use the same index with a zero-sized payload.
    pub fn insert_with(&mut self, t: [DVec2; 3], value: T) {
        if self.triangles.is_empty() {
            self.origin = t[0];
        }
        let id = u32::try_from(self.triangles.len()).expect("SurveyGround triangle count fits u32");
        let local = t.map(|p| (p - self.origin).as_vec2());
        self.triangles.push((local, value));
        self.ensure_dynamic();
        let CellIndex::Dynamic(map) = &mut self.index else {
            unreachable!("the index was just unpacked");
        };
        for key in cells(t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2])) {
            file_by_value(map.entry(key).or_default(), &self.triangles, id);
        }
    }

    /// Shrinks storage and packs the cell map into a flat CSR grid when its span is bounded.
    pub fn compact(&mut self) {
        self.triangles.shrink_to_fit();
        let CellIndex::Dynamic(map) = &mut self.index else {
            return;
        };
        if map.is_empty() {
            return;
        }
        let (mut min_x, mut max_x) = (i32::MAX, i32::MIN);
        let (mut min_z, mut max_z) = (i32::MAX, i32::MIN);
        let mut total_entries = 0usize;
        for (&(x, z), list) in map.iter() {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_z = min_z.min(z);
            max_z = max_z.max(z);
            total_entries += list.len();
        }
        let width = u64::from(max_x.abs_diff(min_x)) + 1;
        let height = u64::from(max_z.abs_diff(min_z)) + 1;
        if width.saturating_mul(height) > MAX_COMPACT_GRID_CELLS
            || u32::try_from(total_entries).is_err()
        {
            map.shrink_to_fit();
            for list in map.values_mut() {
                list.shrink_to_fit();
            }
            return;
        }
        let cell_count = (width * height) as usize;
        let mut offsets = vec![0u32; cell_count + 1];
        for (&(x, z), list) in map.iter() {
            let i = (z - min_z) as usize * width as usize + (x - min_x) as usize;
            offsets[i + 1] = u32::try_from(list.len()).expect("cell entry count fits u32");
        }
        for i in 0..cell_count {
            offsets[i + 1] += offsets[i];
        }
        let mut entries = vec![0u32; total_entries];
        for (&(x, z), list) in map.iter() {
            let i = (z - min_z) as usize * width as usize + (x - min_x) as usize;
            let start = offsets[i] as usize;
            entries[start..start + list.len()].copy_from_slice(list);
        }
        self.index = CellIndex::Compact {
            min: (min_x, min_z),
            width: width as u32,
            height: height as u32,
            offsets: offsets.into_boxed_slice(),
            entries: entries.into_boxed_slice(),
        };
    }

    /// Drops triangles whose AABBs lie entirely outside `[lo, hi]`, re-anchors the origin,
    /// and compacts the cell index.
    pub fn compact_to_rect(&mut self, lo: DVec2, hi: DVec2) {
        let old_origin = self.origin;
        let old_triangles = std::mem::take(&mut self.triangles);
        let mut kept: Vec<([DVec2; 3], T)> = Vec::new();
        for (local, value) in old_triangles {
            let world = local.map(|v| old_origin + v.as_dvec2());
            let tri_min = world[0].min(world[1]).min(world[2]);
            let tri_max = world[0].max(world[1]).max(world[2]);
            if tri_max.x >= lo.x && tri_min.x <= hi.x && tri_max.y >= lo.y && tri_min.y <= hi.y {
                kept.push((world, value));
            }
        }
        if kept.is_empty() {
            *self = Self {
                origin: DVec2::ZERO,
                index: CellIndex::default(),
                triangles: Vec::new(),
            };
            return;
        }
        let new_origin = kept[0].0[0];
        let mut triangles = Vec::with_capacity(kept.len());
        let mut map: CellMap<(i32, i32), Vec<u32>> = CellMap::default();
        for (world, value) in kept {
            let id = u32::try_from(triangles.len()).expect("SurveyGround triangle count fits u32");
            let local = world.map(|p| (p - new_origin).as_vec2());
            triangles.push((local, value));
            for key in cells_f32(new_origin, local) {
                file_by_value(map.entry(key).or_default(), &triangles, id);
            }
        }
        self.origin = new_origin;
        self.triangles = triangles;
        self.index = CellIndex::Dynamic(map);
        self.compact();
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }

    pub fn overlaps(&self, rect: &OrientedRect) -> bool {
        if self.is_empty() {
            return false;
        }
        let touches = touching(&self.triangles, self.origin, rect);
        let ids = cells_under(rect).flat_map(|key| self.cell_slice(key));
        examined("survey ground", ids).any(|&i| touches(i))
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

    /// Highest indexed elevation strictly below `max_y` in a square around a sample.
    pub fn roof_height_below(&self, x: f64, z: f64, radius: f64, max_y: f32) -> Option<f32> {
        if self.is_empty() {
            return None;
        }
        let rect = OrientedRect {
            centre: [x, z],
            half: [radius; 2],
            yaw: 0.,
        };
        let touches = touching(&self.triangles, self.origin, &rect);
        let value = |i: u32| self.triangles[i as usize].1;
        let mut top: Option<f32> = None;
        for key in cells_under(&rect) {
            for &i in self.cell_slice(key) {
                let h = value(i);
                if h >= max_y {
                    continue;
                }
                if top.is_some_and(|best| h <= best) {
                    break;
                }
                if touches(i) {
                    top = Some(h);
                    break;
                }
            }
        }
        top
    }

    /// Highest active skyline surface intersecting a proposed building part. Leaves each square at
    /// the first triangle no higher than one already found: the shore behind a boat harbour's piers
    /// can be over a thousand slivers under one hotel, all at one height (the Ala Wai in Honolulu,
    /// 2026-12-26).
    pub fn roof_height(&self, rect: &OrientedRect) -> Option<f32> {
        if self.is_empty() {
            return None;
        }
        let touches = touching(&self.triangles, self.origin, rect);
        let value = |i: u32| self.triangles[i as usize].1;
        let top = std::cell::Cell::new(None);
        let higher = |i: u32| top.get().is_none_or(|top| value(i) > top);
        let ids = cells_under(rect).flat_map(|key| {
            self.cell_slice(key)
                .iter()
                .copied()
                .take_while(|&i| higher(i))
        });
        for i in examined("survey ground", ids) {
            if touches(i) {
                top.set(Some(value(i)));
            }
        }
        top.get()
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
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct MappedBlocks {
    outlines: Vec<Box<[DVec2]>>,
    /// The least and the greatest corner of each outline.
    bounds: Vec<[DVec2; 2]>,
    outline_cells: CellMap<(i32, i32), Vec<usize>>,
    coverage: MappedCoverage,
}

/// Just the grid, without the geometric index used to reserve lots. The terrain
/// can track roofs that were placed independently of rejected reservations.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct MappedCoverage {
    support: CellMap<(i32, i32), u16>,
}

impl MappedBlocks {
    /// The share of the ground within `reach_m` of `rect` that mapped buildings stand on.
    pub fn share_round(&self, rect: &OrientedRect, reach_m: f64) -> f64 {
        self.coverage.share_round(rect, reach_m)
    }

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
        self.bounds.push([lo, hi]);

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

    /// The share of the ground within `reach_m` of `rect` that mapped buildings stand on.
    pub fn share_round(&self, rect: &OrientedRect, reach_m: f64) -> f64 {
        let span = rect.half.map(|h| h + reach_m);
        let steps = span.map(|h| (h / MAPPED_CELL_M).ceil() as i32);
        let (s, c) = rect.yaw.sin_cos();
        let (mut covered, mut all) = (0_u32, 0_u32);
        for (i, j) in
            (-steps[0]..=steps[0]).flat_map(|i| (-steps[1]..=steps[1]).map(move |j| (i, j)))
        {
            let u = span[0] * f64::from(i) / f64::from(steps[0]);
            let v = span[1] * f64::from(j) / f64::from(steps[1]);
            let at = DVec2::from(rect.centre) + DVec2::new(u * c + v * s, v * c - u * s);
            let mask = self.support.get(&mapped_cell(at)).copied().unwrap_or(0);
            covered += u32::from(mask & OBSERVED != 0);
            all += 1;
        }
        f64::from(covered) / f64::from(all)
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

    /// Whether an outline overlaps `rect`, which lies before a building's wall at `wall`. The
    /// building's own outline, which may reach past the box it is drawn as, doesn't count unless
    /// it also holds `front`.
    pub fn hides_wall(&self, rect: &OrientedRect, wall: DVec2, front: DVec2) -> bool {
        let holds = |ring: &[DVec2], p: DVec2| {
            let point = OrientedRect {
                centre: p.to_array(),
                half: [0.0; 2],
                yaw: 0.0,
            };
            outline_overlaps(&point, ring)
        };
        self.outlines_over(rect)
            .any(|ring| !holds(ring, wall) || holds(ring, front))
    }

    /// The outlines that overlap `rect`; one may come more than once.
    fn outlines_over(&self, rect: &OrientedRect) -> impl Iterator<Item = &[DVec2]> {
        let corners = rect.corners().map(DVec2::from);
        let lo = corners.into_iter().fold(corners[0], DVec2::min);
        let hi = corners.into_iter().fold(corners[0], DVec2::max);
        let ids = cells(lo, hi)
            .filter_map(|key| self.outline_cells.get(&key))
            .flatten();
        examined("mapped outlines", ids)
            .filter(move |&&i| {
                let [from, to] = self.bounds[i];
                from.cmple(hi).all() && to.cmpge(lo).all()
            })
            .map(|&i| &*self.outlines[i])
            .filter(|ring| outline_overlaps(rect, ring))
    }

    fn intersects(&self, rect: &OrientedRect, include_infill: bool) -> bool {
        if self.outlines.is_empty() {
            return false;
        }
        if self.outlines_over(rect).next().is_some() {
            return true;
        }
        if !include_infill {
            return false;
        }
        let corners = rect.corners().map(DVec2::from);
        let lo = corners.into_iter().fold(corners[0], DVec2::min);
        let hi = corners.into_iter().fold(corners[0], DVec2::max);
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
    fn the_share_round_a_lot_counts_the_mapped_buildings_there() {
        let mut blocks = MappedBlocks::default();
        let lot = OrientedRect {
            centre: [0.0, 0.0],
            half: [60.0, 36.0],
            yaw: 0.0,
        };
        assert_eq!(blocks.share_round(&lot, 24.0), 0.0);
        let square = |x: f64, z: f64, h: f64| {
            [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(a, b)| DVec2::new(x + a, z + b))
        };
        blocks.insert_outline(&square(30.0, 0.0, 6.0));
        let lone = blocks.share_round(&lot, 24.0);
        assert!(lone > 0.0 && lone < 0.06, "{lone}");
        blocks.insert_outline(&square(0.0, 0.0, 200.0));
        assert_eq!(blocks.share_round(&lot, 24.0), 1.0);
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

    /// `count` slivers side by side along x from 0, each `width` wide and 30 m long.
    fn slivers(count: u32, width: f64, value: impl Fn(u32) -> f32) -> SurveyGround<f32> {
        let mut ground = SurveyGround::default();
        for i in 0..count {
            let x = f64::from(i) * width;
            let t = [[x, 0.], [x + width, 0.], [x, 30.]].map(DVec2::from);
            ground.insert_with(t, value(i));
        }
        ground
    }

    #[test]
    fn a_fan_of_slivers_at_one_height_costs_one_look_a_square() {
        // More under the building than a lookup may examine ([`crate::lookup::MOST_EXAMINED`]),
        // as behind the piers of Honolulu's Ala Wai boat harbour.
        let shore = slivers(4_000, 0.03, |_| 0.8);
        let hotel = lot(60., 15., [55., 24.], 0.);
        assert_eq!(shore.roof_height(&hotel), Some(0.8));
        assert_eq!(shore.height_near(60., 5., 40.), Some(0.8));
        let mut packed = shore.clone();
        packed.compact_to_rect(DVec2::ZERO, DVec2::splat(200.));
        assert_eq!(packed.roof_height(&hotel), Some(0.8));
    }

    #[test]
    fn a_long_building_set_aslant_looks_only_in_the_squares_it_touches() {
        let slab = lot(500., 500., [180., 8.], std::f64::consts::FRAC_PI_4);
        let squares: Vec<_> = cells_under(&slab).collect();
        // Its bounds take in some 25 squares.
        assert!(squares.len() <= 13, "{squares:?}");
        for along in -18..=18 {
            for across in [-8., 0., 8.] {
                let (s, c) = slab.yaw.sin_cos();
                let along = f64::from(along) * 10.;
                let p = DVec2::from(slab.centre)
                    + DVec2::new(c, -s) * along
                    + DVec2::new(s, c) * across;
                let square = (p / CELL_M).floor().as_ivec2();
                assert!(squares.contains(&(square.x, square.y)), "{p}");
            }
        }
    }

    #[test]
    fn the_highest_surface_is_found_in_whatever_order_they_came() {
        // Heights in no order, against reading every one.
        let height = |i: u32| (i * 37 % 101) as f32;
        let mut ground = slivers(300, 0.5, height);
        let query =
            |ground: &SurveyGround<f32>, x: f64| ground.roof_height(&lot(x, 1., [4.; 2], 0.));
        let highest = |x: f64| {
            (0..300)
                .filter(|&i| {
                    let from = f64::from(i) * 0.5;
                    from <= x + 4. && from + 0.5 >= x - 4.
                })
                .map(height)
                .max_by(f32::total_cmp)
        };
        for x in [0., 20.2, 63.9, 64.1, 127.7, 149.9] {
            assert_eq!(query(&ground, x), highest(x), "{x}");
        }
        ground.compact();
        for x in [0., 20.2, 63.9, 64.1, 127.7, 149.9] {
            assert_eq!(query(&ground, x), highest(x), "{x}, packed");
        }
        assert_eq!(query(&ground, 170.), None);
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

    #[test]
    fn compact_matches_dynamic_and_supports_further_inserts() {
        let mut ground = SurveyGround::<f32>::default();
        let a = [[60., 0.], [70., 0.], [70., 10.]].map(DVec2::from);
        let b = [[200., -50.], [220., -50.], [210., -30.]].map(DVec2::from);
        ground.insert_with(a, 12.0);
        ground.insert_with(b, 28.0);
        let queries = [
            lot(65., 3., [3., 1.], 0.2),
            lot(72., 3., [0.5; 2], 0.),
            lot(210., -40., [4., 4.], 0.5),
            lot(0., 0., [5., 5.], 0.),
        ];
        let before: Vec<_> = queries.iter().map(|q| ground.roof_height(q)).collect();

        ground.compact();
        assert!(matches!(ground.index, CellIndex::Compact { .. }));
        let after: Vec<_> = queries.iter().map(|q| ground.roof_height(q)).collect();
        assert_eq!(before, after);
        assert!(ground.near(65., 2., 0.5));
        assert!(!ground.near(0., 0., 5.));
        assert_eq!(ground.height_near(210., -40., 1.), Some(28.0));

        // Inserting after compact unpacks cleanly back to Dynamic.
        let c = [[0., 0.], [10., 0.], [0., 10.]].map(DVec2::from);
        ground.insert_with(c, 7.0);
        assert!(matches!(ground.index, CellIndex::Dynamic(_)));
        assert_eq!(ground.height_near(2., 2., 0.5), Some(7.0));
        assert_eq!(ground.height_near(210., -40., 1.), Some(28.0));
    }

    #[test]
    fn compact_to_rect_keeps_interior_and_straddling_triangles_only() {
        let mut ground = SurveyGround::default();
        let inside = [[10., 10.], [20., 10.], [10., 20.]].map(DVec2::from);
        let straddle = [[-10., 10.], [10., 10.], [0., 30.]].map(DVec2::from);
        let outside = [[500., 500.], [520., 500.], [500., 520.]].map(DVec2::from);
        ground.insert(inside);
        ground.insert(straddle);
        ground.insert(outside);

        ground.compact_to_rect(DVec2::new(0., 0.), DVec2::new(100., 100.));
        assert!(ground.near(12., 12., 0.1));
        assert!(ground.near(-5., 15., 0.1));
        assert!(!ground.near(505., 505., 1.));
        assert!(matches!(ground.index, CellIndex::Compact { .. }));

        // Clipping away everything resets to empty.
        ground.compact_to_rect(DVec2::new(-5000., -5000.), DVec2::new(-4000., -4000.));
        assert!(ground.is_empty());
    }

    #[test]
    fn origin_relative_f32_preserves_sub_millimetre_precision_at_large_coordinates() {
        let base = DVec2::new(100_000.0, -100_000.0);
        let mut ground = SurveyGround::default();
        ground.insert([
            base + DVec2::new(0.0, 0.0),
            base + DVec2::new(10.0, 0.0),
            base + DVec2::new(10.0, 10.0),
        ]);
        ground.compact();
        assert!(ground.near(base.x + 9.999, base.y + 0.001, 0.0005));
        assert!(!ground.near(base.x + 10.002, base.y + 0.001, 0.0005));
    }
}
