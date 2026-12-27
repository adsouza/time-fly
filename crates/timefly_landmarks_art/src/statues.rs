//! Colossal statues on their pedestals (landmark plan D5 "Figures", Task 13): the Statue of
//! Liberty (`liberty`), carved to the published sizes ([`figure`]), on Hunt's granite [`pedestal`],
//! the concrete foundation and Fort Wood's eleven-pointed star, on Liberty Island's lawn and
//! sea wall.
//!
//! Model space as [`super::models`]: `+x` the way the figure faces (the entry's yaw), `+z` to
//! her right, `+y` up from the water (the entry's fixed ground height).

mod figure;
mod pedestal;

use crate::prelude::*;
use timefly_core::landmarks::params::monuments::{Copper, Flame, Liberty};

use super::models::{Lod, Model};
use super::parts::{block, prism};
use crate::geometry::Builder;

/// The island's lawn, its sea wall and the fort's granite.
const LAWN: [u8; 3] = [92, 118, 64];
const SEA_WALL: [u8; 3] = [128, 124, 116];
const FORT: [u8; 3] = [150, 142, 128];
/// The fort's paved top and the foundation's concrete.
const PAVING: [u8; 3] = [178, 172, 160];
/// The copper as new (1886), and the verdigris that covered it by 1906.
const COPPER: [u8; 3] = [176, 104, 58];
const VERDIGRIS: [u8; 3] = [108, 166, 146];
/// The flame's gold leaf (1986).
const GILT: [u8; 3] = [220, 176, 76];

/// How far (m) the sea wall reaches below the water.
const WALL_FOOT_M: f32 = 6.0;

fn outline(points: &[[f32; 2]]) -> Option<Vec<Vec2>> {
    (points.len() >= 3).then(|| points.iter().copied().map(Vec2::from).collect())
}

/// The Statue of Liberty: `island_m` (the island's outline, `[along, across]` metres) and
/// `island_height_m`; `fort_m` (Fort Wood's star) and `fort_height_m`; `foundation_m`
/// `[base, top]` (square sides) rising to `pedestal_base_m` above the island; `pedestal_m`
/// `[base, top, height]`; `statue_m` (base to torch tip); `copper` (`new` or `verdigris`);
/// `flame` (`copper` or `gilt`).
pub fn liberty(params: &Liberty, lod: Lod) -> Option<Model> {
    let island = outline(&params.island_m)?;
    let ground = params.island_height_m;
    let fort = outline(&params.fort_m)?;
    let fort_h = params.fort_height_m;
    let [f0, f1] = params.foundation_m;
    let pedestal_base = ground + params.pedestal_base_m;
    let [p0, p1, ph] = params.pedestal_m;
    let height = params.statue_m;
    let copper = match params.copper {
        Copper::New => COPPER,
        Copper::Verdigris => VERDIGRIS,
    };
    let flame = match params.flame {
        Flame::Gilt => GILT,
        Flame::Copper => copper,
    };
    if !(ground > 0.0 && fort_h > 0.0 && f0 >= f1 && p0 >= p1 && ph > 0.0 && height > 0.0)
        || pedestal_base <= ground + fort_h
    {
        return None;
    }
    let mut m = Model::default();
    // The island: its lawn, and the sea wall round it down into the water.
    prism(m.part(SEA_WALL), &island, -WALL_FOOT_M, ground - 0.3, false);
    prism(m.part(LAWN), &island, ground - 0.3, ground, false);
    // Fort Wood's star, its walls granite and its top paved.
    let fort_top = ground + fort_h;
    prism(m.part(FORT), &fort, ground - 0.5, fort_top - 0.2, false);
    prism(m.part(PAVING), &fort, fort_top - 0.2, fort_top, false);
    // The foundation, a stepped frustum from the fort's top to the pedestal.
    let b = m.part(PAVING);
    frustum(b, fort_top - 0.2, pedestal_base, f0 / 2.0, f1 / 2.0);
    let top = pedestal_base + ph;
    pedestal::build(&mut m, pedestal_base, [p0, p1, ph], lod);
    figure::build(&mut m, top, height, copper, flame, lod);
    // Colliders: the fort's core, the foundation, the pedestal and the figure in a few boxes.
    let fort_r = fort
        .iter()
        .map(|p| p.length())
        .fold(f32::INFINITY, f32::min);
    m.collide(
        Vec3::new(0.0, (ground + fort_top) / 2.0, 0.0),
        Vec3::new(1.4 * fort_r, fort_h, 1.4 * fort_r),
    );
    m.collide(
        Vec3::new(0.0, (fort_top + pedestal_base) / 2.0, 0.0),
        Vec3::new(f0, pedestal_base - fort_top, f0),
    );
    m.collide(
        Vec3::new(0.0, (pedestal_base + top) / 2.0, 0.0),
        Vec3::new(p0 * 0.9, ph, p0 * 0.9),
    );
    let s = height / 46.0;
    for (y0, y1, half) in [(0.0, 15.0, 5.4), (15.0, 26.0, 5.2), (26.0, 34.0, 2.2)] {
        m.collide(
            Vec3::new(0.0, top + s * (y0 + y1) / 2.0, 0.0),
            Vec3::new(2.0 * half * s, (y1 - y0) * s, 2.0 * half * s),
        );
    }
    m.collide(
        Vec3::new(0.6 * s, top + s * 35.5, 5.2 * s),
        Vec3::new(3.0 * s, 21.0 * s, 3.4 * s),
    );
    Some(m)
}

/// A square frustum from half-side `s0` at `y0` to `s1` at `y1`, its top closed.
fn frustum(b: &mut Builder, y0: f32, y1: f32, s0: f32, s1: f32) {
    let sq = |s: f32| {
        vec![
            Vec2::new(-s, -s),
            Vec2::new(s, -s),
            Vec2::new(s, s),
            Vec2::new(-s, s),
        ]
    };
    if (s0 - s1).abs() < 1e-3 {
        prism(b, &sq(s0), y0, y1, false);
        return;
    }
    let (lo, hi) = (sq(s0), sq(s1));
    for k in 0..4 {
        let j = (k + 1) % 4;
        let p = |v: Vec2, y: f32| Vec3::new(v.x, y, v.y);
        let mid = (lo[k] + lo[j]) / 2.0;
        super::parts::face(
            b,
            &[p(lo[k], y0), p(lo[j], y0), p(hi[j], y1), p(hi[k], y1)],
            Vec3::new(mid.x, 0.0, mid.y),
        );
    }
    block(b, Vec3::new(-s1, y1 - 0.01, -s1), Vec3::new(s1, y1, s1));
}

#[cfg(test)]
#[path = "statues_tests.rs"]
mod tests;
