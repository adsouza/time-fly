//! Documented roof triangles also describe occupied ground. Holes and separate wings
//! survive the bake because no triangle spans the empty space between them.
use std::collections::HashMap;

use super::layout::OrientedRect;
use bevy_math::DVec2;

/// Each geographic frame's longitude/latitude bounds in ten-millionths of a degree and
/// calendar-year extent. The web fetches the index with its other startup tables.
static INDEX: std::sync::LazyLock<Vec<[f64; 6]>> = std::sync::LazyLock::new(|| {
    serde_json::from_str(crate::packed::packed_text!("landmarks/ohm/index.json"))
        .expect("OHM building pack index")
});

/// Frames that can cover a latitude band of radius `dy` and its enclosing longitude band.
pub fn nearby_frames(lat: f64, lon: f64, dy: f64, year: f64) -> Vec<usize> {
    frames_in(&INDEX, lat, lon, dy, year)
}

pub fn nearby_industry_frames(lat: f64, lon: f64, dy: f64, year: f64) -> Vec<usize> {
    static INDUSTRY: std::sync::LazyLock<Vec<[f64; 6]>> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("industry/ohm/index.json"))
            .expect("OHM industry index")
    });
    frames_in(&INDUSTRY, lat, lon, dy, year)
}

pub fn nearby_road_frames(lat: f64, lon: f64, dy: f64, year: f64) -> Vec<usize> {
    static ROADS: std::sync::LazyLock<Vec<[f64; 6]>> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("roads/historical/index.json"))
            .expect("dated roads index")
    });
    frames_in(&ROADS, lat, lon, dy, year)
}

pub fn nearby_modern_road_frames(lat: f64, lon: f64, dy: f64, year: f64) -> Vec<usize> {
    if !(2026.0..2027.0).contains(&year) {
        return vec![];
    }
    static INDEX: std::sync::LazyLock<Vec<[f64; 6]>> = std::sync::LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("roads/modern/index.json"))
            .expect("modern street index")
    });
    frames_in(&INDEX, lat, lon, dy, year)
}
fn frames_in(index: &[[f64; 6]], lat: f64, lon: f64, dy: f64, year: f64) -> Vec<usize> {
    index
        .iter()
        .enumerate()
        .filter_map(|(i, b)| frame_covers(b, lat, lon, dy, year).then_some(i))
        .collect()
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
pub struct SurveyGround {
    cells: HashMap<(i32, i32), Vec<usize>>,
    triangles: Vec<[DVec2; 3]>,
}

fn cells(lo: DVec2, hi: DVec2) -> impl Iterator<Item = (i32, i32)> {
    let lo = (lo / CELL_M).floor().as_ivec2();
    let hi = (hi / CELL_M).floor().as_ivec2();
    (lo.x..=hi.x).flat_map(move |x| (lo.y..=hi.y).map(move |y| (x, y)))
}

impl SurveyGround {
    pub fn insert(&mut self, t: [DVec2; 3]) {
        let id = self.triangles.len();
        self.triangles.push(t);
        for key in cells(t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2])) {
            self.cells.entry(key).or_default().push(id);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }

    pub fn overlaps(&self, rect: &OrientedRect) -> bool {
        if self.is_empty() {
            return false;
        }
        let corners = rect.corners().map(DVec2::from);
        let lo = corners
            .into_iter()
            .fold(DVec2::splat(f64::INFINITY), DVec2::min);
        let hi = corners
            .into_iter()
            .fold(DVec2::splat(f64::NEG_INFINITY), DVec2::max);
        cells(lo, hi).any(|key| {
            self.cells.get(&key).is_some_and(|ids| {
                ids.iter().any(|&i| {
                    let t = self.triangles[i];
                    let (s, c) = rect.yaw.sin_cos();
                    let axes = [
                        DVec2::new(c, -s),
                        DVec2::new(s, c),
                        (t[1] - t[0]).perp(),
                        (t[2] - t[1]).perp(),
                        (t[0] - t[2]).perp(),
                    ];
                    axes.iter().all(|axis| {
                        let p = t.map(|v| v.dot(*axis));
                        let q = corners.map(|v| v.dot(*axis));
                        let min = |a: &[f64]| a.iter().copied().fold(f64::INFINITY, f64::min);
                        let max = |a: &[f64]| a.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                        min(&p) <= max(&q) && min(&q) <= max(&p)
                    })
                })
            })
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

#[cfg(test)]
mod tests {
    use super::*;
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
