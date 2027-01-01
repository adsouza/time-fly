//! What a power plant carries besides its walls: Megawatt Mogul's logo, and the steam over it.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy_asset::RenderAssetUsages;
use bevy_mesh::PrimitiveTopology;

use crate::prelude::*;

/// The picture on a power company's sign, which the shell draws from its own texture.
pub const MEGAWATT_MOGUL: &str = "megawatt-mogul";

/// A column of steam or smoke: where it leaves the plant, how wide it is there and how high it
/// climbs (m), and how thick it is, up to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plume {
    pub foot: Vec3,
    pub width_m: f32,
    pub height_m: f32,
    pub thick: f32,
}

/// How many puffs make up a plume, and the sides of each.
const PUFFS: usize = 18;
const SIDES: usize = 10;

/// The mesh of `plumes` with the wind blowing toward `wind` (level, `+x` and `+z`): soft round
/// puffs that grow and drift as they climb, and fade away.
pub fn plume_mesh(plumes: &[Plume], wind: Vec2) -> Mesh {
    let (mut at, mut colours) = (Vec::new(), Vec::new());
    for (n, p) in plumes.iter().enumerate() {
        for i in 0..PUFFS {
            let t = i as f32 / PUFFS as f32;
            let phase = 2.4 * (i + 5 * n) as f32;
            let sway = wind.perp() * (phase.sin() * 0.05 * t);
            let drift = (wind * (0.75 * t * t + 0.1 * t) + sway) * p.height_m;
            let middle = p.foot + Vec3::new(drift.x, p.height_m * t, drift.y);
            let grown = 0.16 * p.height_m * t * (1. + 0.25 * phase.cos());
            let radius = p.width_m * 0.55 + grown;
            // It leaves the mouth full and thins as it spreads.
            let alpha = p.thick * 0.42 * (1. - t) * (1. - t).sqrt();
            for side in [0., FRAC_PI_2] {
                let axis = Vec3::new((phase + side).cos(), 0., (phase + side).sin());
                let edge = |k: usize| {
                    let (s, c) = (TAU * k as f32 / SIDES as f32).sin_cos();
                    middle + radius * (axis * c + Vec3::Y * (0.8 * s).max(-0.15 - t))
                };
                for k in 0..SIDES {
                    at.extend([middle, edge(k), edge(k + 1)].map(|v| v.to_array()));
                    colours.extend([[1., 1., 1., alpha], [1., 1., 1., 0.], [1., 1., 1., 0.]]);
                }
            }
        }
    }
    let up = vec![[0_f32, 1., 0.]; at.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, up)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plume_climbs_and_leans_with_the_wind() {
        use bevy_mesh::VertexAttributeValues::Float32x3;
        let p = Plume {
            foot: Vec3::new(0., 100., 0.),
            width_m: 40.,
            height_m: 300.,
            thick: 1.,
        };
        let mesh = plume_mesh(&[p], Vec2::X);
        let Some(Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!("no positions")
        };
        assert!(at.iter().flatten().all(|v| v.is_finite()));
        assert!(at.iter().any(|v| v[1] > 380. && v[0] > 150.));
        assert!(at.iter().all(|v| v[1] > 90.));
    }
}
