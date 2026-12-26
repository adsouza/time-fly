//! Shared clock-face helper lifted from `world/stations.rs`.

use super::*;

pub fn clock(s: &mut Site, x: f32, z: f32, y: f32, r: f32) {
    let p = Vec3::new(x, y, z);
    let rim: Vec<_> = (0..24)
        .map(|i| p + (radial(i, 24) * r).extend(0.))
        .collect();
    face(s.m.part(WHITE), &rim, Vec3::Z);
    for d in [Vec3::new(0.2, 0.8, 0.05), Vec3::new(-0.5, 0.2, 0.05)] {
        s.rod(DARK, p + Vec3::Z * 0.08, p + d * r, r * 0.065);
    }
}
