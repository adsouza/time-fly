//! Fixtures for the voxel tests: one feature of each kind (two arches) and a grid of sample
//! points.

use bevy_math::{DVec3, Vec3};

use super::{RockFeature, RockKind};
use crate::region::biome::{BiomeClass, VegetationEra};

/// A feature of `kind` at the origin with `dims`, foot 1 m, turned `yaw`.
pub fn feature(kind: RockKind, dims: [f32; 9], yaw: f32, seed: u32) -> RockFeature {
    RockFeature {
        kind,
        seat_m: DVec3::new(120.0, 35.0, -40.0),
        yaw,
        dims,
        foot_m: match kind {
            RockKind::Overhang | RockKind::Ledges => 100.0,
            _ => 1.0,
        },
        seed,
        biome: BiomeClass::Mediterranean,
        era: VegetationEra::Modern,
        water_m: None,
    }
}

/// One of each kind, at typical and extreme sizes.
pub fn every_kind() -> Vec<RockFeature> {
    vec![
        feature(
            RockKind::SeaStack,
            [4.0, 2.6, 24.0, 0.8, 0., 0., 0., 0., 0.],
            0.3,
            11,
        ),
        feature(
            RockKind::SeaStack,
            [6.0, 5.4, 38.0, 1.0, 0., 0., 0., 0., 0.],
            2.0,
            12,
        ),
        feature(
            RockKind::Arch,
            [14.0, 16.0, 7.5, 10.0, 3.0, 0., 0., 0., 0.],
            1.1,
            21,
        ),
        feature(
            RockKind::Arch,
            [7.0, 7.0, 4.0, 4.4, 1.6, 0., 0., 0., 0.],
            -0.7,
            22,
        ),
        feature(
            RockKind::Overhang,
            [6.0, 5.0, 2.5, 0.8, 0.7, 0., 0., 0., 0.],
            0.5,
            31,
        ),
        feature(
            RockKind::Ledges,
            [8.0, 2.0, 0.8, 2.6, 3.0, 0.0, -4.2, -8.9, 0.],
            4.0,
            41,
        ),
        feature(
            RockKind::KarstTower,
            [7.0, 3.5, 28.0, 11.0, 0.4, 0., 0., 0., 0.],
            0.0,
            51,
        ),
        feature(
            RockKind::KarstTower,
            [3.6, 1.6, 12.0, 8.0, 2.1, 0., 0., 0., 0.],
            5.5,
            52,
        ),
    ]
}

/// `n³` points evenly over the box `lo..hi` (corners included).
pub fn sample_points(lo: Vec3, hi: Vec3, n: usize) -> impl Iterator<Item = Vec3> {
    let step = (hi - lo) / (n - 1) as f32;
    (0..n * n * n).map(move |k| {
        let (i, j, l) = (k % n, (k / n) % n, k / (n * n));
        lo + step * Vec3::new(i as f32, j as f32, l as f32)
    })
}
