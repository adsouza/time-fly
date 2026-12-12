//! Surveyed ground for landmark mounds. The fine triangles fix the flight floor on turf.
use bevy_math::Vec3;
use serde::Deserialize;
use std::sync::LazyLock;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grid {
    pub origin_m: [f32; 2],
    pub step_m: f32,
    pub cols: usize,
    pub rows: usize,
    /// Row by row along `z`, in decimetres above the site datum.
    pub heights_dm: Vec<i32>,
}

impl Grid {
    pub fn at(&self, i: usize, j: usize) -> f32 {
        self.heights_dm[j * self.cols + i] as f32 / 10.0
    }

    pub fn point(&self, i: usize, j: usize) -> Vec3 {
        Vec3::new(
            self.origin_m[0] + i as f32 * self.step_m,
            self.at(i, j),
            self.origin_m[1] + j as f32 * self.step_m,
        )
    }
}

pub static SILBURY: LazyLock<Grid> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/landmarks/sites/silbury-dtm.json"
    ))
    .expect("Silbury's surveyed ground")
});
/// Linear interpolation over the two triangles used by the full-detail mound renderer.
pub fn surface(x: f32, z: f32) -> Option<f32> {
    let g = &*SILBURY;
    let col = (x - g.origin_m[0]) / g.step_m;
    let row = (z - g.origin_m[1]) / g.step_m;
    if !(0.0..(g.cols - 1) as f32).contains(&col) || !(0.0..(g.rows - 1) as f32).contains(&row) {
        return None;
    }
    let (i, j) = (col as usize, row as usize);
    let (u, v) = (col.fract(), row.fract());
    let (a, b, c, d) = (
        g.at(i, j),
        g.at(i + 1, j),
        g.at(i, j + 1),
        g.at(i + 1, j + 1),
    );
    let h = if u >= v {
        (1. - u) * a + (u - v) * b + v * d
    } else {
        (1. - v) * a + (v - u) * c + u * d
    };
    (h > 0.).then_some(h)
}
