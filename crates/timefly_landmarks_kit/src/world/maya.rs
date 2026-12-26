//! Shared Maya survey-plan coordinate transform.

use super::*;

/// Where a model's middle lies on its survey, and the bearing of its `+x` (degrees).
pub struct Plan {
    pub mid: Vec2,
    pub yaw: f32,
}

impl Plan {
    /// A place `e` metres east and `n` north on the survey.
    pub fn at(&self, e: f32, n: f32) -> Vec2 {
        let (sin, cos) = self.yaw.to_radians().sin_cos();
        let d = Vec2::new(e, n) - self.mid;
        Vec2::new(d.x * sin + d.y * cos, d.x * cos - d.y * sin)
    }

    /// An oblong between two easts and two norths, for a model whose `+x` runs east.
    pub fn span(&self, [e0, e1]: [f32; 2], [n0, n1]: [f32; 2]) -> [f32; 4] {
        let p = self.at(0.5 * (e0 + e1), 0.5 * (n0 + n1));
        [p.x, p.y, e1 - e0, n1 - n0]
    }
}
