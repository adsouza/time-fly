//! Surveyed waterfront buildings surrounding Shanghai's Oriental Pearl.
use super::models::{Lod, Model};
use super::parts::{lathe, prism};
use crate::prelude::*;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};
use timefly_core::landmarks::params::sites::PudongBuilding;

#[derive(Deserialize)]
struct Building {
    ring: Vec<[f32; 2]>,
    cladding: [u8; 3],
    wall_m: f32,
    floor_pitch_m: f32,
    globes: Vec<[f32; 3]>,
}

static BUILDINGS: LazyLock<BTreeMap<String, Building>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../timefly/assets/landmarks/pudong-waterfront.json"
    ))
    .expect("surveyed Pudong waterfront")
});

// Horizontal strips follow the mapped outline, including the convention centre's recesses.
fn floor_collision(model: &mut Model, ring: &[Vec2], height: f32) {
    let min = ring.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let max = ring.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    let strips = ((max - min) / 3.).ceil() as usize;
    let depth = (max - min) / strips as f32;
    for row in 0..strips {
        let z = min + (row as f32 + 0.5) * depth;
        let mut cuts: Vec<_> = ring
            .iter()
            .zip(ring.iter().cycle().skip(1))
            .filter(|(a, b)| (a.y > z) != (b.y > z))
            .map(|(a, b)| a.x + (b.x - a.x) * (z - a.y) / (b.y - a.y))
            .collect();
        cuts.sort_by(f32::total_cmp);
        for pair in cuts.as_chunks::<2>().0 {
            model.collide(
                Vec3::new((pair[0] + pair[1]) * 0.5, height * 0.5, z),
                Vec3::new(pair[1] - pair[0], height, depth),
            );
        }
    }
}

pub(super) fn build(p: &PudongBuilding, lod: Lod) -> Option<Model> {
    let b = BUILDINGS.get(p.building.as_str())?;
    let ring: Vec<_> = b.ring.iter().copied().map(Vec2::from_array).collect();
    let mut m = Model::default();
    prism(m.part(b.cladding), &ring, 0., b.wall_m, false);
    floor_collision(&mut m, &ring, b.wall_m);
    if lod != Lod::Far {
        let band: Vec<_> = ring.iter().map(|v| v * 1.008).collect();
        let mullion = b.cladding.map(|v| v.saturating_sub(25));
        let step = b.floor_pitch_m * if lod == Lod::Mid { 4. } else { 2. };
        let mut y = step;
        while y < b.wall_m - 0.5 {
            prism(m.part(mullion), &band, y, y + 0.45, false);
            y += step;
        }
    }
    for &[x, z, top] in &b.globes {
        // Both globes have a 50 m equator. Their lower faces intersect the hall.
        let mut profile = Vec::new();
        for i in 0..=12 {
            let a = i as f32 * std::f32::consts::PI / 12.;
            let y = top - 25. + 25. * a.cos();
            let r = if i == 0 || i == 12 { 0. } else { 25. * a.sin() };
            profile.push((r, y));
        }
        profile.reverse();
        lathe(
            m.part([100, 155, 170]),
            Vec2::new(x, z),
            &profile,
            if lod == Lod::Far { 16 } else { 32 },
            0.,
        );
        for band in profile.windows(2) {
            let ((r, y), (s, h)) = (band[0], band[1]);
            let d = (r + s) * 0.74;
            m.collide(Vec3::new(x, (h + y) * 0.5, z), Vec3::new(d, h - y, d));
        }
    }
    m.batch_flat_parts();
    Some(m)
}
