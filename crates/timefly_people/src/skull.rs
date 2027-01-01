//! The shape under a face: between a toy figure's rounded cylinder and an egg, sculpted per
//! hominin lineage.
use bevy_math::prelude::*;
use timefly_core::culture::hominins::Hominin;

use super::look::Look;

/// The middle of the head over the foot of the neck, and half its depth, height and breadth (m).
const MIDDLE: Vec3 = Vec3::new(0.012, 0.176, 0.0);
const HALF: Vec3 = Vec3::new(0.122, 0.15, 0.113);

/// The height (m) on a head at `up`, from -1 under the chin to 1 at the crown, and the other way
/// about.
pub fn high(up: f32) -> f32 {
    MIDDLE.y + HALF.y * up
}

pub fn up(high: f32) -> f32 {
    (high - MIDDLE.y) / HALF.y
}

fn gauss(x: f32, centre: f32, width: f32) -> f32 {
    let d = (x - centre) / width;
    (-d * d).exp()
}

/// Species-specific cranial deformation applied to `from` (before outward normal projection).
fn deform_archaic(kind: Hominin, from: &mut Vec3, c: f32, s: f32, up: f32) {
    let front = c.max(0.0);
    let back = (-c).max(0.0);
    match kind {
        Hominin::Sapiens => {}
        Hominin::Neanderthal => {
            // Double-arched supraorbital brow ridge, sloping forehead, occipital bun, receding chin.
            let orbit = 0.72 + 0.36 * gauss(s.abs(), 0.36, 0.22);
            from.x += 0.020 * gauss(up, 0.36, 0.11) * front.powf(1.4) * orbit;
            from.x -= 0.016 * gauss(up, 0.68, 0.24) * front;
            from.x -= 0.022 * gauss(up, 0.08, 0.26) * back.powf(1.5);
            from.x += 0.012 * gauss(up, -0.05, 0.22) * front.powf(1.8);
            from.x -= 0.014 * gauss(up, -0.78, 0.20) * front;
        }
        Hominin::Denisovan => {
            // Broad heavy continuous brow ridge, wide jaw/cheekbones, receding chin.
            from.x += 0.018 * gauss(up, 0.36, 0.11) * front.powf(1.3);
            from.x -= 0.010 * gauss(up, 0.70, 0.24) * front;
            from.z *= 1.0 + 0.08 * gauss(up, -0.25, 0.45);
            from.x -= 0.012 * gauss(up, -0.78, 0.20) * front;
        }
        Hominin::Erectus => {
            // Prominent continuous supraorbital torus, low sloping forehead, prognathic lower face.
            from.x += 0.022 * gauss(up, 0.35, 0.10) * front.powf(1.2);
            from.x -= 0.022 * gauss(up, 0.66, 0.24) * front;
            from.x += 0.015 * gauss(up, -0.35, 0.24) * front.powf(1.5);
            from.x -= 0.014 * gauss(up, -0.82, 0.16) * front;
        }
        Hominin::Floresiensis => {
            // Petite low-vaulted cranium, clear brow ridge, receding chin.
            from.x += 0.014 * gauss(up, 0.36, 0.11) * front.powf(1.3);
            from.x -= 0.014 * gauss(up, 0.68, 0.24) * front;
            from.x -= 0.014 * gauss(up, -0.78, 0.20) * front;
        }
        Hominin::Australopithecus => {
            // Strong continuous brow, very low sloping forehead, pronounced muzzle/prognathism, no chin.
            from.x += 0.022 * gauss(up, 0.35, 0.10) * front.powf(1.2);
            from.x -= 0.026 * gauss(up, 0.66, 0.24) * front;
            from.x += 0.026 * gauss(up, -0.36, 0.26) * front.powf(1.4);
            from.x -= 0.018 * gauss(up, -0.85, 0.15) * front;
        }
    }
}

/// A head's shape.
#[derive(Clone, Copy, Debug)]
pub struct Skull {
    half: Vec3,
    pub kind: Hominin,
}

impl Skull {
    /// One whose face is `long`, in percent of the usual: it is as much narrower.
    pub fn new(long: u8) -> Self {
        let broad = HALF.z * 100.0 / f32::from(long);
        Skull {
            half: HALF.with_z(broad),
            kind: Hominin::Sapiens,
        }
    }

    /// The skull for `look`, incorporating lineage cranial proportions.
    pub fn of(look: &Look) -> Self {
        let broad = HALF.z * 100.0 / f32::from(look.face);
        let scale = match look.kind {
            Hominin::Sapiens => Vec3::ONE,
            Hominin::Neanderthal => Vec3::new(1.05, 0.96, 1.03),
            Hominin::Denisovan => Vec3::new(1.02, 0.95, 1.10),
            Hominin::Erectus => Vec3::new(1.04, 0.90, 1.00),
            Hominin::Floresiensis => Vec3::new(0.90, 0.86, 0.90),
            Hominin::Australopithecus => Vec3::new(1.02, 0.85, 0.86),
        };
        Skull {
            half: Vec3::new(HALF.x, HALF.y, broad) * scale,
            kind: look.kind,
        }
    }

    /// The place on it toward `round` (0 ahead, a quarter turn to the right) at the height `up`,
    /// `off` it (m).
    pub fn at(&self, round: f32, up: f32, off: f32) -> Vec3 {
        let up = up.clamp(-1.0, 1.0);
        let (s, c) = round.sin_cos();
        // Squarer than an oval, round it and up it.
        let across = (s.abs().powf(2.3) + c.abs().powf(2.3)).powf(-1.0 / 2.3);
        let mut wide = (1.0 - up.abs().powf(2.7)).powf(1.0 / 2.4);
        if up < 0.0 {
            // The jaw; Denisovans keep a broader mandible.
            let taper = if self.kind == Hominin::Denisovan {
                0.06
            } else {
                0.14
            };
            wide *= 1.0 - taper * up * up;
        }
        let r = wide * across;
        let mut from = self.half * Vec3::new(r * c, up, r * s);
        let out = (from / (self.half * self.half)).normalize_or(Vec3::Y);
        deform_archaic(self.kind, &mut from, c, s, up);
        MIDDLE + from + out * off
    }

    /// The place on its face at the height `y`, `z` to the right, `off` it (m).
    pub fn face(&self, y: f32, z: f32, off: f32) -> Vec3 {
        let up = up(y);
        let mut round = 0.0;
        for _ in 0..6 {
            round += (z - self.at(round, up, off).z) / self.half.x;
        }
        self.at(round, up, off)
    }
}
