//! Hair: one moulded piece over the skull, as a toy's is, with its own hem all round, that hangs
//! where it is long.
use std::f32::consts::{PI, TAU};

use bevy_math::prelude::*;

use super::hats::Hat;
use super::look::{Curl, Front, HAIR, Length, Look};
use super::paint::{Layers, Surface};
use super::skull::{Skull, high};

const COLS: usize = 28;
/// Rows down the skull, down what hangs from it, and back up inside.
const ON: usize = 7;
const HANG: usize = 5;

/// 0 at `a`, 1 at `b`, smoothly.
pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The surface of hair with `curl`.
pub fn hair_surface(curl: Curl) -> Surface {
    match curl {
        Curl::Straight | Curl::Wavy => Surface::Strands,
        Curl::Curly => Surface::Curls,
        Curl::Coily => Surface::Coils,
    }
}

/// A head of hair's shape.
struct Cut {
    curl: Curl,
    front: Front,
    length: Length,
    /// How thick (m) it lies.
    thick: f32,
    /// How far (m) it hangs below where it leaves the skull.
    hang_m: f32,
    /// Where on the skull it starts: 1, or under a hat's edge.
    top: f32,
}

impl Cut {
    fn new(look: &Look, hat: Hat) -> Self {
        let length = look.length;
        let grown = match length {
            Length::Bald | Length::Ring | Length::Cropped => 0.0,
            Length::Short => 0.25,
            Length::Bob => 0.45,
            Length::Shoulder => 0.65,
            Length::Long => 0.85,
            Length::Flowing => 1.0,
        };
        let thick: f32 = match (length, look.curl) {
            (Length::Ring | Length::Cropped, Curl::Coily | Curl::Curly) => 0.009,
            (Length::Ring | Length::Cropped, _) => 0.006,
            (_, Curl::Straight) => 0.016 + 0.004 * grown,
            (_, Curl::Wavy) => 0.021 + 0.006 * grown,
            (_, Curl::Curly) => 0.026 + 0.024 * grown,
            // Coils stand out from the head, and rather than hang grow into a globe.
            (_, Curl::Coily) => 0.022 + 0.088 * grown,
        };
        let straight = match length {
            Length::Bob => 0.05,
            Length::Shoulder => 0.15,
            Length::Long => 0.29,
            Length::Flowing => 0.46,
            _ => 0.0,
        };
        let springs = match look.curl {
            Curl::Straight => 1.0,
            Curl::Wavy => 0.94,
            Curl::Curly => 0.78,
            Curl::Coily => 0.12,
        };
        let top = hat.edge().unwrap_or(1.0);
        Cut {
            curl: look.curl,
            front: look.front,
            length,
            thick: if top < 1.0 { thick.min(0.045) } else { thick },
            hang_m: straight * springs,
            top: if length == Length::Ring {
                top.min(0.42)
            } else {
                top
            },
        }
    }

    /// How low on the skull it comes toward `round`: 1 the crown.
    fn hem(&self, round: f32) -> f32 {
        let away = round.abs();
        let brow = match self.front {
            Front::Swept => 0.6 - 0.16 * (round * 2.2).sin(),
            Front::Fringe => 0.47,
            Front::Parted => 0.42 + 0.34 * (1.0 - ease(0.0, 0.55, away)),
            Front::High => 0.84 - 0.14 * ease(0.0, 0.8, away),
            Front::Quiff => 0.66,
        };
        let short = self.length <= Length::Cropped;
        let brow = if short { brow.max(0.56) } else { brow };
        // Down before the ear, over it, and to the nape.
        let (side, over, nape) = match self.length {
            Length::Bald | Length::Ring | Length::Cropped | Length::Short => (0.02, 0.27, -0.62),
            _ => (-0.12, -0.12, -0.3),
        };
        let to_side = ease(0.78, 1.18, away);
        let to_ear = ease(1.28, 1.42, away);
        let to_nape = ease(1.8, 2.1, away);
        let ahead = brow + (side - brow) * to_side;
        let beside = ahead + (over - ahead) * to_ear;
        beside + (nape - beside) * to_nape
    }

    /// How far (m) it hangs toward `round`: not before the face.
    fn hangs(&self, round: f32) -> f32 {
        // The hem is a little lower behind.
        let behind = 0.86 + 0.14 * ease(1.6, 2.8, round.abs());
        self.hang_m * ease(0.98, 1.3, round.abs()) * behind
    }

    /// How thick (m) it is toward `round`, `down` from the crown (0) to the hem (1).
    fn thick_at(&self, round: f32, down: f32) -> f32 {
        let away = round.abs();
        let mut thick = self.thick;
        // A globe is a globe all round, but never over the eyes.
        let face = 1.0 - ease(0.7, 1.25, away);
        if self.curl == Curl::Coily {
            thick *= 1.0 - 0.45 * face * down;
        }
        if self.front == Front::Quiff && self.length > Length::Cropped && self.top == 1.0 {
            thick += 0.036 * face * ease(0.15, 0.75, down);
        }
        if self.front == Front::Parted && self.length > Length::Cropped {
            // The parting is a groove down the middle.
            thick *= 1.0 - 0.5 * (1.0 - ease(0.0, 0.16, away)) * (1.0 - down);
        }
        // Hair under a hat is pressed flat at its edge.
        let pressed = if self.top < 1.0 && self.length != Length::Ring {
            0.15 + 0.85 * ease(0.0, 0.5, down)
        } else {
            1.0
        };
        thick * pressed + self.bumps(round, down)
    }

    /// The locks' own relief (m).
    fn bumps(&self, round: f32, down: f32) -> f32 {
        let much = (self.thick / 0.03).min(1.0);
        match self.curl {
            Curl::Straight => 0.0012 * (round * 15.0).cos() * much,
            Curl::Wavy => 0.004 * (down * 9.0 + 0.7 * (round * 4.0).sin()).sin() * much,
            Curl::Curly => 0.0065 * (round * 9.0 + down * 5.0).sin() * (down * 17.0).cos() * much,
            Curl::Coily => 0.003 * (round * 15.0).sin() * (down * 21.0).cos() * much,
        }
    }

    /// The place toward `round` in the `row`th row, which goes down over the hair, under its hem
    /// and up inside it.
    fn at(&self, skull: &Skull, round: f32, row: usize) -> Vec3 {
        let hem = self.hem(round).min(self.top);
        let hang = self.hangs(round);
        let on = |down: f32, thick: f32| {
            let up = self.top - (self.top - hem) * down.powf(1.45);
            skull.at(round, up, thick)
        };
        if self.top - hem < 0.02 {
            // Nothing shows below the hat here.
            return on(1.0, -0.004);
        }
        let hangs = |share: f32, thick: f32| {
            let from = on(1.0, thick);
            let out = Vec3::new(round.cos(), 0.0, round.sin());
            let d = hang * share;
            let mut p = from - Vec3::Y * d + out * 0.1 * d;
            if self.curl == Curl::Wavy {
                p += out * 0.007 * (d * 42.0 + round).sin();
            } else if self.curl == Curl::Curly {
                p += out * 0.012 * (d * 40.0 + round * 9.0).sin();
            }
            // Past the shoulders it lies down the back.
            let past = ease(0.05, -0.1, p.y);
            let back = -0.135 - 0.1 * d;
            p.x += (p.x.min(back) - p.x) * past;
            p.z *= 1.0 - 0.18 * past;
            p
        };
        let hem_m = self.thick_at(round, 1.0) * if hang > 0.01 { 1.0 } else { 0.72 };
        if row <= ON {
            let down = row as f32 / ON as f32;
            let thick = self.thick_at(round, down);
            on(down, thick + (hem_m - thick) * ease(0.8, 1.0, down))
        } else if row <= ON + HANG {
            hangs((row - ON) as f32 / HANG as f32, hem_m)
        } else {
            // Inside.
            let up = (row - ON - HANG - 1) as f32;
            let inner = hem_m - 0.03_f32.min(hem_m + 0.004);
            hangs(1.0 - up, inner)
        }
    }
}

pub fn draw(l: &mut Layers, look: &Look, hat: Hat) {
    if look.length == Length::Bald || hat.covers_hair() {
        return;
    }
    let skull = Skull::new(look.face);
    let cut = Cut::new(look, hat);
    let paint = (hair_surface(look.curl), HAIR);
    let turns = match look.curl {
        Curl::Coily => 7.0,
        _ => 5.0,
    };
    let far = l.is_far();
    let rows: Vec<usize> = (0..=ON + HANG + 2)
        .filter(|row| !far || [0, 2, 4, ON, ON + 2, ON + HANG, ON + HANG + 1].contains(row))
        .collect();
    let cols = if far { COLS / 2 } else { COLS };
    l.combed(paint, [rows.len() - 1, cols], |u, k| {
        let row = rows[k];
        // From behind, so that the seam is there.
        let round = TAU * u - PI;
        let p = cut.at(&skull, round, row);
        // Along the lock: straight down past the hem, and round the crown down to it.
        let on = row.min(ON) as f32 / ON as f32;
        let along = 0.24 * on + (high(-0.1) - p.y).max(0.0) * ease(0.9, 1.0, on);
        let sway = if look.curl == Curl::Wavy {
            0.05 * (along * 40.0).sin()
        } else {
            0.0
        };
        (p, Vec2::new(u * turns + sway, along / 0.2))
    });
}
