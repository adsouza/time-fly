//! Dated OHM polygons inside the flight region. The bake triangulates polygon interiors,
//! including holes. The CPU and terrain shader walk the same spatial tree and use the same
//! priority at overlaps. No hit leaves the underlying land-use sample intact.
use bevy_math::{Vec2, vec2};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cover {
    Forest = 1,
    Crops,
    Open,
    Managed,
    Urban,
}

impl Cover {
    pub const ALL: [Self; 5] = [
        Self::Forest,
        Self::Crops,
        Self::Open,
        Self::Managed,
        Self::Urban,
    ];

    /// Cropland, pasture, built-up and clearing, in terrain texture channel order.
    pub fn shares(self) -> [f32; 4] {
        match self {
            Self::Forest => [0., 0., 0., 0.],
            Self::Crops => [1., 0., 0., 1.],
            Self::Open => [0., 1., 0., 1.],
            Self::Managed => [0., 0.65, 0., 0.65],
            Self::Urban => [0., 0., 1., 1.],
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Survey(Arc<Vec<[f32; 4]>>);

impl Survey {
    pub fn rows(&self) -> &[[f32; 4]] {
        &self.0
    }

    pub(crate) fn from_rows(rows: Vec<[f32; 4]>) -> Self {
        Self(Arc::new(rows))
    }
    /// Same two-row boxes, triangle edges and source ranks as the terrain fragment shader.
    pub fn at(&self, x: f64, z: f64) -> Option<Cover> {
        let p = vec2(x as f32, z as f32);
        let mut i = 0;
        let mut rank = f32::INFINITY;
        let mut kind = 0;
        while i < self.0.len() {
            let [ax, ay, bx, by] = self.0[i];
            let [cx, cy, code, k] = self.0[i + 1];
            if code == 0. {
                if p.x < ax || p.y < ay || p.x > bx || p.y > by {
                    i += k as usize;
                    continue;
                }
            } else if k < rank {
                let [a, b, c] = [vec2(ax, ay), vec2(bx, by), vec2(cx, cy)];
                let edge = |a: Vec2, b: Vec2| (b - a).perp_dot(p - a);
                let (u, v, w) = (edge(a, b), edge(b, c), edge(c, a));
                if u.min(v).min(w) >= 0. || u.max(v).max(w) <= 0. {
                    // High bits may identify one surveyed field and its row axis.
                    kind = (code as u32 & 7) as u8;
                    rank = k;
                }
            }
            i += 2;
        }
        match kind {
            1 => Some(Cover::Forest),
            2 => Some(Cover::Crops),
            3 => Some(Cover::Open),
            4 => Some(Cover::Managed),
            5 => Some(Cover::Urban),
            _ => None,
        }
    }
}
