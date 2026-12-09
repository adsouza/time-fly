//! Colossal statues on their pedestals (landmark plan D5 "Figures", Task 13): the Statue of
//! Liberty (`liberty`), a code-made stand-in at the published sizes, on its granite pedestal,
//! the concrete foundation and Fort Wood's eleven-pointed star, on Liberty Island's lawn and
//! sea wall.
//!
//! Model space as [`super::models`]: `+x` the way the figure faces (the entry's yaw), `+z` to
//! her right, `+y` up from the water (the entry's fixed ground height).

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::models::{Lod, Model, num, text};
use super::parts::{block, prism};
use crate::geometry::{Builder, taper};

/// The island's lawn, its sea wall and the fort's granite.
const LAWN: [u8; 3] = [92, 118, 64];
const SEA_WALL: [u8; 3] = [128, 124, 116];
const FORT: [u8; 3] = [150, 142, 128];
/// The fort's paved top and the foundation's concrete.
const PAVING: [u8; 3] = [178, 172, 160];
/// The pedestal's Stony Creek granite, pinkish grey.
const GRANITE: [u8; 3] = [184, 166, 152];
/// The copper as new (1886), and the verdigris that covered it by 1906.
const COPPER: [u8; 3] = [176, 104, 58];
const VERDIGRIS: [u8; 3] = [108, 166, 146];
/// The flame's gold leaf (1986).
const GILT: [u8; 3] = [220, 176, 76];

/// How far (m) the sea wall reaches below the water.
const WALL_FOOT_M: f32 = 6.0;

/// A point of the figure, in metres from the top of the pedestal: forward, up, to her right.
fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A closed loft through horizontal elliptical sections `(height, centre (x, z), half sizes
/// (x, z))`, `around` points each, rippled by `folds` (count, depth in m) for a robe's pleats.
fn loft(b: &mut Builder, sections: &[(f32, Vec2, Vec2)], around: usize, folds: (u32, f32)) {
    let ring = |&(y, c, r): &(f32, Vec2, Vec2)| -> Vec<Vec3> {
        (0..around)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / around as f32;
                let pleat = 1.0 + folds.1 * (folds.0 as f32 * a).cos() / r.max_element();
                Vec3::new(c.x + r.x * a.cos() * pleat, y, c.y + r.y * a.sin() * pleat)
            })
            .collect()
    };
    let rings: Vec<Vec<Vec3>> = sections.iter().map(ring).collect();
    for w in rings.windows(2) {
        for k in 0..around {
            let j = (k + 1) % around;
            b.add(
                &[w[0][k], w[0][j], w[1][j], w[1][k]],
                &[[0, 2, 1], [0, 3, 2]],
            );
        }
    }
    // Close the top and the bottom.
    for (r, up) in [(&rings[rings.len() - 1], true), (&rings[0], false)] {
        let c = r.iter().copied().sum::<Vec3>() / around as f32;
        for k in 0..around {
            let j = (k + 1) % around;
            if up {
                b.add(&[c, r[j], r[k]], &[[0, 1, 2]]);
            } else {
                b.add(&[c, r[k], r[j]], &[[0, 1, 2]]);
            }
        }
    }
}

fn outline(params: &Map<String, Value>, key: &str) -> Option<Vec<Vec2>> {
    let pts: Option<Vec<Vec2>> = params
        .get(key)?
        .as_array()?
        .iter()
        .map(|p| {
            let p = p.as_array()?;
            Some(Vec2::new(
                p.first()?.as_f64()? as f32,
                p.get(1)?.as_f64()? as f32,
            ))
        })
        .collect();
    pts.filter(|p| p.len() >= 3)
}

/// The Statue of Liberty: `island_m` (the island's outline, `[along, across]` metres) and
/// `island_height_m`; `fort_m` (Fort Wood's star) and `fort_height_m`; `foundation_m`
/// `[base, top]` (square sides) rising to `pedestal_base_m` above the island; `pedestal_m`
/// `[base, top, height]`; `statue_m` (base to torch tip); `copper` (`new` or `verdigris`);
/// `flame` (`copper` or `gilt`).
pub fn liberty(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let island = outline(params, "island_m")?;
    let ground = num(params, "island_height_m")?;
    let fort = outline(params, "fort_m")?;
    let fort_h = num(params, "fort_height_m")?;
    let foundation = params.get("foundation_m")?.as_array()?;
    let (f0, f1) = (
        foundation.first()?.as_f64()? as f32,
        foundation.get(1)?.as_f64()? as f32,
    );
    let pedestal_base = ground + num(params, "pedestal_base_m")?;
    let pedestal = params.get("pedestal_m")?.as_array()?;
    let (p0, p1, ph) = (
        pedestal.first()?.as_f64()? as f32,
        pedestal.get(1)?.as_f64()? as f32,
        pedestal.get(2)?.as_f64()? as f32,
    );
    let height = num(params, "statue_m")?;
    let copper = match text(params, "copper").unwrap_or("verdigris") {
        "new" => COPPER,
        _ => VERDIGRIS,
    };
    let flame = match text(params, "flame").unwrap_or("copper") {
        "gilt" => GILT,
        _ => copper,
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
    // The pedestal: plinth, shaft, cornice, parapet.
    let b = m.part(GRANITE);
    let top = pedestal_base + ph;
    let plinth = pedestal_base + 0.18 * ph;
    let shaft_top = pedestal_base + 0.82 * ph;
    frustum(b, pedestal_base, plinth, p0 / 2.0, p0 / 2.0 * 0.94);
    frustum(b, plinth, shaft_top, p0 / 2.0 * 0.86, p1 / 2.0 * 1.04);
    frustum(
        b,
        shaft_top,
        shaft_top + 0.06 * ph,
        p1 / 2.0 * 1.2,
        p1 / 2.0 * 1.2,
    );
    frustum(b, shaft_top + 0.06 * ph, top, p1 / 2.0, p1 / 2.0);
    figure(&mut m, top, height, copper, flame, lod);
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

/// The robed figure, `height` from her feet on the pedestal at `base` to the torch's tip,
/// scaled from the published 46 m: the robe, head and crown, the raised right arm and torch,
/// and the tablet in her left hand.
fn figure(m: &mut Model, base: f32, height: f32, copper: [u8; 3], flame: [u8; 3], lod: Lod) {
    let s = height / 46.0;
    let (around, folds) = match lod {
        Lod::Full => (28, (11, 0.35)),
        Lod::Mid => (16, (11, 0.25)),
        Lod::Far => (8, (0, 0.0)),
    };
    let sec = |y: f32, cx: f32, cz: f32, rx: f32, rz: f32| {
        (base + y * s, Vec2::new(cx, cz) * s, Vec2::new(rx, rz) * s)
    };
    let b = m.smooth_part(copper);
    // The robe from the hem to the shoulders, heel to head 34 m.
    loft(
        b,
        &[
            sec(0.0, 0.4, 0.0, 5.6, 5.9),
            sec(3.0, 0.3, 0.0, 5.0, 5.4),
            sec(8.0, 0.2, 0.0, 4.5, 5.1),
            sec(12.0, 0.0, 0.0, 4.1, 5.0),
            sec(16.0, -0.1, 0.0, 3.9, 5.1),
            sec(21.0, -0.1, 0.0, 3.6, 5.0),
            sec(24.5, -0.2, 0.0, 3.0, 5.2),
            sec(26.3, -0.2, 0.0, 2.0, 3.6),
            sec(27.4, -0.1, 0.0, 1.2, 1.3),
        ],
        around,
        folds,
    );
    // The head, chin to cranium 5.26 m and 3.05 m ear to ear.
    let head = Vec3::new(0.2, base + 31.1 * s, 0.0);
    loft(
        b,
        &[
            sec(27.2, 0.1, 0.0, 1.0, 0.95),
            sec(28.6, 0.35, 0.0, 1.6, 1.2),
            sec(30.4, 0.3, 0.0, 1.95, 1.5),
            sec(32.3, 0.15, 0.0, 1.9, 1.5),
            sec(33.4, 0.0, 0.0, 1.4, 1.1),
            sec(33.9, 0.0, 0.0, 0.5, 0.45),
        ],
        around.min(16),
        (0, 0.0),
    );
    // The crown's band and its seven rays, fanned over the brow and the sides.
    let b = m.part(copper);
    let band = base + 32.2 * s;
    for k in 0..7 {
        let a = std::f32::consts::PI * (-0.75 + 1.5 * k as f32 / 6.0);
        let dir = Vec3::new(a.cos(), 0.85, a.sin()).normalize();
        let root = Vec3::new(head.x + 1.7 * s * a.cos(), band, 1.4 * s * a.sin());
        taper(b, root, root + dir * 3.6 * s, 0.4 * s, 0.04 * s);
    }
    // The right arm, 12.8 m from the shoulder, raised high, the torch in her hand.
    let shoulder = at(0.0, base + 25.2 * s, 4.3 * s);
    let hand = at(1.0 * s, base + 37.2 * s, 6.0 * s);
    taper(b, shoulder, hand, 1.5 * s, 0.9 * s);
    let grip = hand + Vec3::Y * 2.6 * s;
    taper(b, hand, grip, 0.7 * s, 0.6 * s);
    // The torch's cup, then its flame.
    taper(b, grip, grip + Vec3::Y * 1.6 * s, 0.7 * s, 1.9 * s);
    let flame_b = m.part(flame);
    let cup_top = grip + Vec3::Y * 1.6 * s;
    taper(
        flame_b,
        cup_top,
        at(cup_top.x, base + height, cup_top.z),
        1.4 * s,
        0.05 * s,
    );
    // The left arm down to the elbow and up to the tablet, 7.19 by 4.14 m, held at her side.
    let b = m.part(copper);
    let left = at(0.0, base + 24.4 * s, -4.4 * s);
    let elbow = at(1.4 * s, base + 18.8 * s, -5.4 * s);
    let wrist = at(2.6 * s, base + 20.6 * s, -4.6 * s);
    taper(b, left, elbow, 1.3 * s, 1.0 * s);
    taper(b, elbow, wrist, 1.0 * s, 0.8 * s);
    b.cuboid(
        at(1.8 * s, base + 21.4 * s, -5.3 * s),
        Vec3::new(4.14 * s, 7.19 * s, 0.61 * s),
        Quat::from_rotation_y(0.2) * Quat::from_rotation_z(0.18),
    );
}

#[cfg(test)]
#[path = "statues_tests.rs"]
mod tests;
