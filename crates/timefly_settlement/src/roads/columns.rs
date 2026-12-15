//! An elevated road's column: its shaft and cap, which the shell draws per chunk unless a
//! rail bed is in the way.
use crate::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_landmarks::geometry::Builder;

/// A column under an elevated road's deck.
pub struct Support {
    // Centre and half extents of the shaft and the wider cap, in region metres.
    parts: [(Vec3, Vec3); 2],
    yaw: f32,
}

impl Support {
    pub fn new(top: Vec3, floor: f32, width: f32, depth: f32, yaw: f32) -> Self {
        let h = (top.y - floor).max(2.);
        let scale = (width / 6.).clamp(0.4, 1.);
        Self {
            parts: [
                (
                    top - Vec3::Y * (h * 0.5 + depth * 0.8),
                    Vec3::new(2.1 * scale, h, 1.7 * scale) * 0.5,
                ),
                (
                    top - Vec3::Y * (depth + 0.39 * scale),
                    Vec3::new(width * 0.76, scale, 1.9 * scale) * 0.5,
                ),
            ],
            yaw,
        }
    }

    /// Whether any part overlaps what `overlaps` reports taken (a box's centre, half extents
    /// and yaw): the rail beds, in the shell.
    pub fn blocked(&self, overlaps: impl Fn(Vec3, Vec3, f32) -> bool) -> bool {
        self.parts
            .iter()
            .any(|&(center, half)| overlaps(center, half, self.yaw))
    }

    pub fn draw(&self, origin: DVec2, mesh: &mut Builder, obstacles: &mut Vec<Obstacle>) {
        let offset = Vec3::new(origin.x as f32, 0., origin.y as f32);
        for (center, half) in self.parts {
            mesh.cuboid(center - offset, half * 2., Quat::from_rotation_y(self.yaw));
            obstacles.push(Obstacle::OrientedBox {
                centre_m: center.as_dvec3(),
                half_m: half,
                yaw: self.yaw,
            });
        }
    }
}
