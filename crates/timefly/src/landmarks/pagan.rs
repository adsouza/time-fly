//! A field of Pagan monuments (landmark plan Task 25): Bagan's temples and stupas scattered
//! over the plain by the Irrawaddy, each from its surveyed footprint (`temple_field`).
//!
//! Model space as [`super::models`]: `+x` along the entry's yaw (north), `+z` across it, `+y`
//! up from the entry's fixed height. The plain is drawn by the terrain, and each monument
//! stands on its own ground: the shell passes the drawn ground over the footprint
//! (`ground_grid_m`, [`super::injected`]) and each monument is seated on the lowest of its
//! middle and corners, on a plinth reaching down a little further. Each monument is a row
//! `[x, z, kind, side, height, finish, yaw_deg]` of its cell in the site file:
//!
//! - **Stupa** (`kind` 0, a zedi): square terraces (one, three or five by its size), then the
//!   bell, the rings and the spire to `height`.
//! - **Temple** (`kind` 1, a gu): a cubic shrine (with a porch on each face when large), its
//!   roof stepped up in terraces, crowned by a curved square spire (a sikhara) to `height`.
//!
//! `finish` 0 is bare brick, 1 whitewashed with a gilded tip, 2 gilded all over (the
//! Shwezigon). While the stage gives `ruin_share`, that share of the lesser monuments has lost
//! its spire's top and the terraces' crispness, chosen by each monument's own hash.
//!
//! The site's geometry lives in its own file under `data/landmarks/sites/`, named by `site`;
//! the stage names the `cell` of the field its entry draws.

use std::collections::HashMap;

use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::models::{Lod, Model, jitter};
use super::parts::lathe;
use crate::geometry::Builder;

/// The surveyed sites, by name.
const SITES: &[(&str, &str)] = &[(
    "bagan",
    include_str!("../../../../data/landmarks/sites/bagan.json"),
)];

/// Bagan's red-brown brick, the whitewash, the gilding, and weathered brick on a ruin.
pub const BRICK: [u8; 3] = [150, 84, 60];
pub const WHITE: [u8; 3] = [226, 220, 204];
pub const GOLD: [u8; 3] = [212, 170, 72];
const WEATHERED: [u8; 3] = [122, 84, 66];

/// How far (m) a monument's plinth reaches under its lowest ground.
const PLINTH_M: f32 = 1.5;
/// The tallest a monument counts as lesser (m): taller ones were kept up and never ruin here.
const LESSER_M: f32 = 30.0;
/// Of a ruined monument's spire, the share of its height that still stands.
const RUIN_KEEP: f32 = 0.72;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stage {
    site: String,
    cell: String,
    #[serde(default)]
    seed: u32,
    #[serde(default)]
    ruin_share: f32,
    /// Asks the shell for the ground grid.
    #[serde(default, rename = "ground_step_m")]
    _ground_step_m: Option<f32>,
    /// The drawn ground at the footprint's ends, which the shell adds to every fixed
    /// landmark's params: unused, each monument reads the ground grid.
    #[serde(default, rename = "approach_end_m")]
    _approach_end_m: Option<[f32; 2]>,
    #[serde(default)]
    ground_grid_m: Option<GroundGrid>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct GroundGrid {
    origin_m: [f32; 2],
    step_m: f32,
    cols: usize,
    rows: usize,
    heights_m: Vec<f32>,
}

impl GroundGrid {
    /// The drawn ground (m over the base) at `(x, z)`, bilinear, clamped to the grid.
    pub(super) fn at(&self, x: f32, z: f32) -> f32 {
        if self.cols < 2 || self.rows < 2 || self.heights_m.len() < self.cols * self.rows {
            return 0.0;
        }
        let fx = ((x - self.origin_m[0]) / self.step_m).clamp(0.0, (self.cols - 1) as f32 - 1e-4);
        let fz = ((z - self.origin_m[1]) / self.step_m).clamp(0.0, (self.rows - 1) as f32 - 1e-4);
        let (i, j) = (fx as usize, fz as usize);
        let (u, v) = (fx - i as f32, fz - j as f32);
        let h = |a: usize, b: usize| self.heights_m[(j + b) * self.cols + i + a];
        (h(0, 0) * (1.0 - u) + h(1, 0) * u) * (1.0 - v) + (h(0, 1) * (1.0 - u) + h(1, 1) * u) * v
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    cells: HashMap<String, Vec<Monument>>,
}

/// One row in the compact survey table. Earlier rows omit the final bearing.
#[derive(Deserialize)]
struct Monument {
    x: f32,
    z: f32,
    kind: u8,
    side: f32,
    height: f32,
    finish: u8,
    #[serde(default)]
    yaw_deg: f32,
}

impl Site {
    fn named(name: &str) -> Option<Self> {
        let (_, text) = SITES.iter().find(|(n, _)| *n == name)?;
        serde_json::from_str(text).ok()
    }
}

/// A monument's hash in `[0, 1)`.
fn unit(seed: u32, k: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// A square box centred on `c` (its foot), `half` wide, from `y0` to `y1`.
fn square(b: &mut Builder, c: Vec2, half: f32, y0: f32, y1: f32, rotation: Quat) {
    b.cuboid(
        Vec3::new(c.x, (y0 + y1) / 2.0, c.y),
        Vec3::new(2.0 * half, y1 - y0, 2.0 * half),
        rotation,
    );
}

struct Look {
    body: [u8; 3],
    tip: [u8; 3],
    ruined: bool,
    yaw: f32,
    rotation: Quat,
}

/// A stupa on its terraces from `y` up to `top`, `side` across at the foot.
fn stupa(m: &mut Model, c: Vec2, side: f32, y: f32, top: f32, look: &Look, lod: Lod) {
    let h = top - y;
    let terraces = if side > 40.0 {
        5
    } else if side > 15.0 {
        3
    } else {
        1
    };
    // The great stupas' five terraces carry their stairs, each taller than a lesser one's.
    let tier = if terraces == 5 { 0.075 } else { 0.06 } * h;
    let mut half = side / 2.0;
    let mut at = y;
    let b = m.part(look.body);
    for _ in 0..terraces {
        square(b, c, half, at, at + tier, look.rotation);
        at += tier;
        half *= if terraces == 1 { 0.9 } else { 0.86 };
    }
    // The bell, its rings and the spire, as a turned profile.
    let rb = half * 0.95;
    let rest = top - at;
    let full: Vec<(f32, f32)> = vec![
        (rb, at),
        (rb * 1.04, at + 0.12 * rest),
        (rb * 0.92, at + 0.32 * rest),
        (rb * 0.55, at + 0.45 * rest),
        (rb * 0.42, at + 0.5 * rest),
        (rb * 0.3, at + 0.62 * rest),
        (rb * 0.12, at + 0.85 * rest),
        (0.0, top),
    ];
    let n = match lod {
        Lod::Full => 16,
        Lod::Mid => 10,
        Lod::Far => 6,
    };
    let cut = if look.ruined {
        y + RUIN_KEEP * h
    } else {
        f32::MAX
    };
    let profile: Vec<(f32, f32)> = clip(&full, cut);
    // The bell in the body's finish; the spire over the rings in the tip's.
    let split = at + 0.5 * rest;
    let (low, high): (Vec<_>, Vec<_>) = (
        clip(&profile, split),
        profile
            .iter()
            .copied()
            .filter(|p| p.1 >= split - 1e-3)
            .collect(),
    );
    lathe(m.part(look.body), c, &low, n, 0.0);
    if high.len() >= 2 {
        lathe(m.part(look.tip), c, &high, n, 0.0);
    }
}

/// `profile` cut off at height `y` (its last band shortened to end there, open on top).
fn clip(profile: &[(f32, f32)], y: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for w in profile.windows(2) {
        let ((r0, y0), (r1, y1)) = (w[0], w[1]);
        if out.is_empty() {
            out.push((r0, y0));
        }
        if y1 <= y {
            out.push((r1, y1));
        } else {
            if y > y0 {
                let t = (y - y0) / (y1 - y0);
                out.push((r0 + (r1 - r0) * t, y));
            }
            break;
        }
    }
    out
}

/// A temple: its shrine, the porches, the roof terraces and the sikhara, from `y` to `top`.
fn temple(m: &mut Model, c: Vec2, side: f32, y: f32, top: f32, look: &Look, lod: Lod) {
    let h = top - y;
    let half = side / 2.0;
    // Large temples' footprints take in their porches: the shrine is the middle.
    let porches = side > 25.0;
    let core = if porches { half * 0.72 } else { half };
    let body_top = y + (0.32 * h).max(3.0);
    let b = m.part(look.body);
    square(b, c, core, y, body_top, look.rotation);
    if porches && lod != Lod::Far {
        let (deep, wide, tall) = (half - core, core * 0.45, (body_top - y) * 0.8);
        for (dx, dz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let mid =
                c + Vec2::from_angle(look.yaw).rotate(Vec2::new(dx, dz)) * (core + deep / 2.0);
            let size = if dx != 0.0 {
                Vec3::new(deep, tall, 2.0 * wide)
            } else {
                Vec3::new(2.0 * wide, tall, deep)
            };
            b.cuboid(Vec3::new(mid.x, y + tall / 2.0, mid.y), size, look.rotation);
        }
    }
    let terraces = if side > 20.0 { 3 } else { 1 };
    let tier = 0.05 * h;
    let (mut at, mut r) = (body_top, core * 0.86);
    for _ in 0..terraces {
        square(b, c, r, at, at + tier, look.rotation);
        at += tier;
        r *= 0.8;
    }
    // The sikhara: a curved square spire, its faces on the shrine's (a four-sided lathe turned
    // 45 degrees), then the finial.
    let rs = r * std::f32::consts::SQRT_2;
    let rest = top - at;
    let full = vec![
        (rs, at),
        (rs * 0.92, at + 0.3 * rest),
        (rs * 0.7, at + 0.55 * rest),
        (rs * 0.38, at + 0.75 * rest),
        (rs * 0.12, at + 0.9 * rest),
        (0.0, top),
    ];
    let cut = if look.ruined {
        y + RUIN_KEEP * h
    } else {
        f32::MAX
    };
    let spire = clip(&full, cut);
    let split = at + 0.75 * rest;
    lathe(
        m.part(look.body),
        c,
        &clip(&spire, split),
        4,
        std::f32::consts::FRAC_PI_4 + look.yaw,
    );
    let tip: Vec<(f32, f32)> = spire
        .iter()
        .copied()
        .filter(|p| p.1 >= split - 1e-3)
        .collect();
    if tip.len() >= 2 {
        lathe(
            m.part(look.tip),
            c,
            &tip,
            4,
            std::f32::consts::FRAC_PI_4 + look.yaw,
        );
    }
}

/// One cell of Bagan's monuments.
pub fn temple_field(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let st: Stage = serde_json::from_value(Value::Object(params.clone())).ok()?;
    let site = Site::named(&st.site)?;
    let rows = site.cells.get(&st.cell)?;
    let ground = |x: f32, z: f32| st.ground_grid_m.as_ref().map_or(0.0, |g| g.at(x, z));
    let mut m = Model::default();
    for (k, row) in rows.iter().enumerate() {
        let side = row.side;
        // At range, the smallest monuments go.
        if lod == Lod::Far && side < 8.0 {
            continue;
        }
        let half = side / 2.0;
        let c = Vec2::new(row.x, row.z);
        let yaw = row.yaw_deg.to_radians();
        let axis = Vec2::from_angle(yaw);
        let base = [
            (0.0, 0.0),
            (1.0, 1.0),
            (1.0, -1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
        ]
        .into_iter()
        .map(|(u, v)| {
            let corner = c + axis.rotate(Vec2::new(u, v)) * half;
            ground(corner.x, corner.y)
        })
        .fold(f32::INFINITY, f32::min);
        let ruined = row.height < LESSER_M && unit(st.seed, k as u32) < st.ruin_share;
        let body = match (row.finish, ruined) {
            (2, _) => GOLD,
            (1, _) => WHITE,
            (_, true) => jitter(WEATHERED, st.seed + k as u32, 8),
            _ => jitter(BRICK, st.seed + k as u32, 8),
        };
        let look = Look {
            body,
            tip: if row.finish >= 1 { GOLD } else { body },
            ruined,
            yaw,
            rotation: Quat::from_rotation_y(-yaw),
        };
        // The plinth, from under the lowest ground to the monument's foot.
        square(
            m.part(body),
            c,
            half * 1.04,
            base - PLINTH_M,
            base + 0.4,
            look.rotation,
        );
        let (y, top) = (base + 0.4, base + row.height);
        if row.kind == 0 {
            stupa(&mut m, c, side, y, top, &look, lod);
        } else {
            temple(&mut m, c, side, y, top, &look, lod);
        }
        if side > 12.0 {
            // Fit the axis-aligned collision box inside the turned footprint.
            let width = side * 0.8_f32.min(1.0 / (axis.x.abs() + axis.y.abs()));
            m.collide(
                Vec3::new(row.x, (base + top) / 2.0, row.z),
                Vec3::new(width, top - base, width),
            );
        }
    }
    Some(m)
}

#[cfg(test)]
#[path = "pagan_tests.rs"]
mod tests;
