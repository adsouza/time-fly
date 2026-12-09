//! Moai on their ahu (landmark plan D5 "Masonry", Task 16): a row of Rapa Nui's carved tuff
//! figures standing on a basalt platform with their backs to the sea, some crowned with red
//! scoria topknots (pukao); or, after the islanders toppled them, lying face down in front of
//! it, and at Tongariki scattered inland by the 1960 tsunami (`moai_row`).
//!
//! Each figure is drawn from Rapa Nui's canonical proportions as a few convex blocks (the
//! torso, the long head with its heavy brow and chin, the nose and the ears), scaled to its own
//! height. Model space as [`super::models`]: `+x` along the ahu (the entry's yaw), `+z` to its
//! right, `+y` up from the pad.

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::models::{Lod, Model, num, text};
use super::parts::{block, face};
use crate::geometry::taper;

/// Rano Raraku's lapilli tuff, weathered grey-brown.
const TUFF: [u8; 3] = [124, 112, 98];
/// The topknots' red scoria from Puna Pau.
const SCORIA: [u8; 3] = [146, 76, 54];
/// The ahu's dressed basalt facing.
const BASALT: [u8; 3] = [88, 86, 82];

/// The figure's proportions as shares of its height: the torso's half-width, the head's.
const TORSO_HALF_W: f32 = 0.2;
const HEAD_HALF_W: f32 = 0.16;
/// Where the head starts (its chin), as a share of the height.
const CHIN: f32 = 0.53;
/// How far in from the ahu's ends (m) the outer figures stand.
const END_MARGIN_M: f32 = 4.0;
/// How far (m) the scattered figures were carried inland, at most, and how far they turned
/// (radians) at most.
const SCATTER_M: f32 = 30.0;
const SCATTER_TURN: f32 = 0.7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pose {
    Standing,
    /// Fallen forward off the ahu, face down, their bases at its front edge.
    Toppled,
    /// Toppled and then carried inland and turned (Tongariki after the 1960 tsunami).
    Scattered,
}

struct Row {
    ahu: Vec3,
    /// The low wings either side of the platform: each one's length and height (m).
    wings: Vec2,
    heights: Vec<f32>,
    pukao: Vec<usize>,
    pose: Pose,
    /// `+1` where the figures face `+z`, `-1` where they face `-z`.
    facing: f32,
}

impl Row {
    fn from_params(params: &Map<String, Value>) -> Option<Row> {
        let floats = |key: &str| -> Option<Vec<f32>> {
            params
                .get(key)?
                .as_array()?
                .iter()
                .map(|v| v.as_f64().map(|x| x as f32))
                .collect()
        };
        let ahu: [f32; 3] = floats("ahu_m")?.try_into().ok()?;
        let heights = floats("moai_m")?;
        let wings = match params.get("wings_m") {
            None => Vec2::ZERO,
            Some(_) => Vec2::from(<[f32; 2]>::try_from(floats("wings_m")?).ok()?),
        };
        let pukao: Vec<usize> = match params.get("pukao") {
            None => Vec::new(),
            Some(v) => v
                .as_array()?
                .iter()
                .map(|i| i.as_u64().map(|i| i as usize))
                .collect::<Option<_>>()?,
        };
        let pose = match text(params, "pose")? {
            "standing" => Pose::Standing,
            "toppled" => Pose::Toppled,
            "scattered" => Pose::Scattered,
            _ => return None,
        };
        let facing = match text(params, "face")? {
            "right" => 1.0,
            "left" => -1.0,
            _ => return None,
        };
        let row = Row {
            ahu: Vec3::from(ahu),
            wings,
            heights,
            pukao,
            pose,
            facing,
        };
        let n = row.heights.len();
        let valid = row.ahu.min_element() > 0.0
            && row.ahu.is_finite()
            && row.wings.is_finite()
            && row.wings.x >= 0.0
            && (row.wings.x == 0.0 || (row.wings.y > 0.0 && row.wings.y <= row.ahu.y))
            && n >= 1
            && row
                .heights
                .iter()
                .all(|h| h.is_finite() && *h > 0.5 && *h < 25.0)
            && row.pukao.iter().all(|&i| i < n)
            && row.ahu.x >= 2.0 * END_MARGIN_M
            && num(params, "seed").is_none_or(f32::is_finite);
        valid.then_some(row)
    }

    /// Where along the ahu figure `i` stands.
    fn x(&self, i: usize) -> f32 {
        let n = self.heights.len();
        if n == 1 {
            return 0.0;
        }
        let span = self.ahu.x - 2.0 * END_MARGIN_M;
        -span / 2.0 + span * i as f32 / (n - 1) as f32
    }
}

/// A convex polygon in the figure's `(z, y)` plane (`z` forward, the way it faces) extruded
/// across from `x0` to `x1`, its points taken through `to` into model space.
fn prism(
    b: &mut crate::geometry::Builder,
    x0: f32,
    x1: f32,
    poly: &[Vec2],
    to: &dyn Fn(Vec3) -> Vec3,
) {
    let at = |x: f32, q: Vec2| Vec3::new(x, q.y, q.x);
    // A local direction's image: where `to` takes the point one unit along it from the centre.
    let mid2 = poly.iter().copied().sum::<Vec2>() / poly.len() as f32;
    let centre = at((x0 + x1) / 2.0, mid2);
    let dir = |d: Vec3| to(centre + d) - to(centre);
    let front: Vec<Vec3> = poly.iter().map(|q| to(at(x0, *q))).collect();
    let back: Vec<Vec3> = poly.iter().map(|q| to(at(x1, *q))).collect();
    face(b, &front, dir(Vec3::NEG_X));
    face(b, &back, dir(Vec3::X));
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let e = q - p;
        let mut n = Vec2::new(e.y, -e.x);
        if n.dot((p + q) / 2.0 - mid2) < 0.0 {
            n = -n;
        }
        face(
            b,
            &[to(at(x0, p)), to(at(x0, q)), to(at(x1, q)), to(at(x1, p))],
            dir(Vec3::new(0.0, n.y, n.x)),
        );
    }
}

/// One figure of height `h`, its points taken through `to` (figure space: `x` across, `y` up
/// from its base, `z` the way it faces).
fn figure(m: &mut Model, h: f32, pukao: bool, lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
    let v = |z: f32, y: f32| Vec2::new(z * h, y * h);
    let b = m.part(TUFF);
    // The torso, a little deeper at the belly, its hands carved flat on it.
    let torso = [
        v(-0.14, 0.0),
        v(0.14, 0.0),
        v(0.15, 0.3),
        v(0.13, CHIN + 0.02),
        v(-0.13, CHIN + 0.02),
        v(-0.15, 0.3),
    ];
    prism(b, -TORSO_HALF_W * h, TORSO_HALF_W * h, &torso, to);
    // The long head: the jutting chin, the heavy brow, the flat crown.
    let head = [
        v(-0.14, CHIN),
        v(0.12, CHIN),
        v(0.15, 0.62),
        v(0.17, 0.9),
        v(0.14, 1.0),
        v(-0.12, 1.0),
    ];
    prism(b, -HEAD_HALF_W * h, HEAD_HALF_W * h, &head, to);
    if lod != Lod::Far {
        // The nose, hanging from the brow, and the long ears.
        let nose = [v(0.14, 0.88), v(0.14, 0.66), v(0.22, 0.68)];
        prism(b, -0.045 * h, 0.045 * h, &nose, to);
        let ear = [v(-0.05, 0.62), v(0.03, 0.62), v(0.03, 0.88), v(-0.05, 0.88)];
        for s in [-1.0, 1.0] {
            let (a, c) = (s * HEAD_HALF_W * h, s * (HEAD_HALF_W + 0.025) * h);
            prism(b, a.min(c), a.max(c), &ear, to);
        }
    }
    if pukao {
        // The topknot: a squat red cylinder, wider than the crown.
        let base = to(Vec3::new(0.0, h, 0.01 * h));
        let top = to(Vec3::new(0.0, 1.22 * h, 0.01 * h));
        taper(m.part(SCORIA), base, top, 0.19 * h, 0.17 * h);
    }
}

/// A seeded number in `[-1, 1]`.
fn wobble(seed: u32, k: u32) -> f32 {
    let h = (seed ^ k.wrapping_mul(0x9E37_79B9))
        .wrapping_mul(0x85EB_CA6B)
        .rotate_left(13)
        .wrapping_mul(0xC2B2_AE35);
    (h >> 8) as f32 / (1u32 << 23) as f32 - 1.0
}

/// Moai on their ahu from the parameters ([module docs](self)).
pub fn moai_row(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let row = Row::from_params(params)?;
    let seed = num(params, "seed").unwrap_or(0.0) as u32;
    let mut m = Model::default();
    let Vec3 { x: l, y: ah, z: w } = row.ahu;
    // The ahu: a long platform of dressed basalt, set a little into its pad.
    let (lo, hi) = (
        Vec3::new(-l / 2.0, -0.5, -w / 2.0),
        Vec3::new(l / 2.0, ah, w / 2.0),
    );
    block(m.part(BASALT), lo, hi);
    m.collide((lo + hi) / 2.0, hi - lo);
    // Its wings: lower, narrower runs of stone out from either end.
    let Vec2 { x: wl, y: wh } = row.wings;
    if wl > 0.0 {
        for side in [-1.0, 1.0] {
            let (a, b) = (side * l / 2.0, side * (l / 2.0 + wl));
            let lo = Vec3::new(a.min(b), -0.5, -0.4 * w);
            let hi = Vec3::new(a.max(b), wh, 0.4 * w);
            block(m.part(BASALT), lo, hi);
            m.collide((lo + hi) / 2.0, hi - lo);
        }
    }
    let f = row.facing;
    for (i, &h) in row.heights.iter().enumerate() {
        let x = row.x(i);
        let crowned = row.pukao.contains(&i) && row.pose == Pose::Standing;
        match row.pose {
            Pose::Standing => {
                // Figure space onto the ahu's top, facing `f`.
                let to = move |p: Vec3| Vec3::new(x + p.x * f, ah + p.y, p.z * f);
                figure(&mut m, h, crowned, lod, &to);
                let top = if crowned { 1.22 * h } else { h };
                m.collide(
                    Vec3::new(x, ah + top / 2.0, 0.0),
                    Vec3::new(2.0 * TORSO_HALF_W * h, top, 0.36 * h),
                );
            }
            Pose::Toppled | Pose::Scattered => {
                // Fallen forward: the figure's up runs the way it faced, its front down.
                let (shift, turn) = if row.pose == Pose::Scattered {
                    (
                        SCATTER_M * (0.5 + 0.5 * wobble(seed, i as u32)),
                        SCATTER_TURN * wobble(seed, 100 + i as u32),
                    )
                } else {
                    (0.0, 0.0)
                };
                let edge = w / 2.0 + shift;
                let (s, c) = turn.sin_cos();
                let to = move |p: Vec3| {
                    // Lying: up becomes forward, forward becomes down; it rests on its face.
                    let lying = Vec3::new(p.x, 0.22 * h - p.z, p.y);
                    let turned = Vec3::new(
                        lying.x * c + lying.z * s,
                        lying.y,
                        lying.z * c - lying.x * s,
                    );
                    Vec3::new(x + turned.x * f, turned.y, (edge + turned.z) * f)
                };
                figure(&mut m, h, false, lod, &to);
                let reach = h + 2.0 * TORSO_HALF_W * h * s.abs();
                let wide = 2.0 * TORSO_HALF_W * h * c.abs() + h * s.abs();
                m.collide(
                    Vec3::new(x + f * h / 2.0 * s, 0.18 * h, f * (edge + h / 2.0 * c)),
                    Vec3::new(wide, 0.36 * h, reach.min(h + wide)),
                );
            }
        }
    }
    Some(m)
}

#[cfg(test)]
#[path = "moai_tests.rs"]
mod tests;
