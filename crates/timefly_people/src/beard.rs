//! Beards and moustaches.
use bevy_math::prelude::*;

use super::face::MOUTH_M;
use super::hair::{ease, hair_surface};
use super::look::{Beard, Curl, Look};
use super::paint::{Layers, Surface, mix};
use super::shape::cord;
use super::skull::{Skull, up};

const COLS: usize = 20;
const ON: usize = 5;
const HANG: usize = 3;
/// How far round (radians) a beard goes, to the ears, and a goatee.
const TO_EARS: f32 = 1.42;
const GOATEE: f32 = 0.46;

/// A beard's shape.
struct Cut {
    round: f32,
    thick: f32,
    hang_m: f32,
}

impl Cut {
    fn of(beard: Beard) -> Option<Cut> {
        let (round, thick, hang_m) = match beard {
            Beard::None | Beard::Moustache => return None,
            Beard::Stubble => (TO_EARS, 0.0016, 0.0),
            Beard::Goatee => (GOATEE, 0.014, 0.03),
            Beard::Short => (TO_EARS, 0.009, 0.0),
            Beard::Full => (TO_EARS, 0.021, 0.035),
            Beard::Long => (TO_EARS, 0.023, 0.15),
        };
        Some(Cut {
            round,
            thick,
            hang_m,
        })
    }

    /// The top of it on the skull toward `round`: below the lip, up beside the mouth, and up the
    /// cheek to the ear.
    fn top(&self, round: f32) -> f32 {
        let away = round.abs();
        let lip = up(MOUTH_M - 0.021);
        let cheek = -0.28 + 0.4 * ease(0.62, 1.3, away);
        lip + (cheek - lip) * ease(0.3, 0.46, away)
    }

    fn at(&self, skull: &Skull, across: f32, row: usize) -> Vec3 {
        let round = across * self.round;
        // Thin where it ends, but for a goatee's blunt sides.
        let edge = 1.0 - ease(0.82, 1.0, across.abs());
        let thick = self.thick * (0.25 + 0.75 * edge);
        let top = self.top(round);
        let on = |down: f32, thick: f32| {
            let grown = 0.35 + 0.65 * ease(0.0, 0.45, down);
            skull.at(round, top + (-0.93 - top) * down, thick * grown)
        };
        let hang = self.hang_m * (1.0 - ease(0.35, 1.05, round.abs() / 1.05));
        let hangs = |share: f32, thick: f32| {
            let narrow = 1.0 - 0.45 * share * (self.hang_m / 0.15);
            (on(1.0, thick) - Vec3::Y * hang * share + Vec3::X * 0.12 * hang * share)
                * Vec3::new(1.0, 1.0, narrow)
        };
        if row <= ON {
            on(row as f32 / ON as f32, thick)
        } else if row <= ON + HANG {
            hangs((row - ON) as f32 / HANG as f32, thick)
        } else {
            let share = 1.0 - (row - ON - HANG - 1) as f32;
            hangs(share, -0.004) - Vec3::X * 0.03 * share
        }
    }
}

pub fn draw(l: &mut Layers, look: &Look) {
    let skull = Skull::of(look);
    let hair_rgb = look.hair_colour();
    let paint = match look.beard {
        // Skin with the hair just through.
        Beard::Stubble => (Surface::Coils, mix(look.skin(), hair_rgb, 0.5)),
        _ => (hair_surface(look.curl), hair_rgb),
    };
    if let Some(cut) = Cut::of(look.beard) {
        let cols = if l.is_far() { COLS / 2 } else { COLS };
        l.combed(paint, [ON + HANG + 2, cols], |u, row| {
            let p = cut.at(&skull, 2.0 * u - 1.0, row);
            let uv = Vec2::new(p.z / 0.13, (0.2 - p.y) / 0.16);
            (p, uv)
        });
    }
    let bushy = match look.beard {
        Beard::None | Beard::Stubble => return,
        Beard::Moustache => 0.0125,
        Beard::Goatee => 0.0075,
        Beard::Short => 0.008,
        Beard::Full | Beard::Long => 0.011,
    };
    // A straight one droops, a curly one turns up at its ends.
    let ends = match look.curl {
        Curl::Straight => -0.012,
        Curl::Wavy => 0.0,
        Curl::Curly | Curl::Coily => 0.007,
    };
    let lips = 0.0045 * f32::from(look.lips);
    for side in [-1.0, 1.0] {
        let point = |z: f32, y: f32, r: f32| {
            let at = skull.face(MOUTH_M + 0.0175 + lips + y, side * z, r * 0.45);
            (at, r)
        };
        cord(
            l.on(paint.0, hair_rgb),
            &[
                point(0.003, 0.006, bushy * 0.8),
                point(0.02, 0.003, bushy),
                point(0.038, -0.006, bushy * 0.75),
                point(0.052, -0.012 + ends, bushy * 0.3),
            ],
            7,
        );
    }
}
