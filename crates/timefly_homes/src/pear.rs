//! Pear, a maker of computers in the years about 1991 that never was: its sign, a pear with a
//! bite out of its left side.

use bevy_math::{Vec2, vec2};
use timefly_texgen::ramp;

use crate::patch::{Tint, mix, tint};

/// The word under the sign, a byte a texel.
const WORD: &[u8] = include_bytes!("pear.a8");
const WORD_SIZE: [usize; 2] = [120, 44];

/// The colours of the pear's stripes, from the stalk down.
const STRIPES: [u32; 5] = [0x5fa83c, 0x9cc43a, 0xe8c832, 0xe8963a, 0xc8583c];
/// The card it is printed on.
pub const PAPER: u32 = 0xf4f1e8;

/// The part of the sign's texture that the pear alone takes up: left, top, right and bottom.
pub const PEAR_ONLY: [f32; 4] = [0.16, 0.02, 0.84, 0.70];

/// How far `p` is from the pear, less than 0 on it, in shares of the picture's side; its middle
/// is at 0 and down is up in numbers.
fn body(p: Vec2) -> f32 {
    // A small round top over a large round belly, with a waist between them.
    let (top, belly) = (vec2(0.0, -0.13), vec2(0.0, 0.1));
    let (a, b) = (p.distance(top) - 0.098, p.distance(belly) - 0.185);
    let soft = 0.11;
    let near = (soft - (a - b).abs()).max(0.0) / soft;
    a.min(b) - near * near * soft / 4.0
}

/// How far `p` is from the whole sign: the pear without its bite, its stalk and its leaf.
fn sign(p: Vec2) -> f32 {
    // Two teeth's marks in the belly's left side, deep enough to be seen from over the street.
    let bite = (p.distance(vec2(-0.2, 0.04)) - 0.108).min(p.distance(vec2(-0.2, 0.145)) - 0.096);
    let bitten = body(p).max(-bite);
    // The leaf is where two rounds meet, and leans to the right.
    let q = p - vec2(0.075, -0.272);
    let across = vec2(0.45, 0.9).normalize() * 0.075;
    let leaf = (q - across).length().max((q + across).length()) - 0.1;
    let along = ((p.y + 0.3) / 0.09).clamp(0.0, 1.0);
    let stalk = p.distance(vec2(0.018 * (1.0 - along), -0.3 + 0.09 * along)) - 0.011;
    bitten.min(leaf).min(stalk)
}

/// The sign at `u` and `v` across and down its picture: the pear in stripes, its name under it.
pub fn paint(u: f32, v: f32) -> Tint {
    let p = vec2(u - 0.5, v - 0.39);
    let stripe = ((p.y + 0.31) / 0.6 * STRIPES.len() as f32).clamp(0.0, 4.99) as usize;
    let pear = 1.0 - ramp(-0.003, 0.003, sign(p));
    let c = mix(tint(PAPER), tint(STRIPES[stripe]), pear);
    let [wide, high] = WORD_SIZE;
    // The word is 0.6 wide.
    let q = vec2(u - 0.2, v - 0.74) / 0.6 * wide as f32;
    let on = q.min_element() >= 0.0 && q.x < wide as f32 && q.y < high as f32;
    let ink = if on {
        f32::from(WORD[q.y as usize * wide + q.x as usize]) / 255.0
    } else {
        0.0
    };
    mix(c, tint(0x2c2c30), ink)
}

/// Whether the dot `x`, `y` of the smallest sign, 9 by 11 dots, is on the pear.
pub fn small(x: usize, y: usize) -> bool {
    SMALL
        .get(y)
        .is_some_and(|row| row.as_bytes().get(x) == Some(&b'#'))
}

const SMALL: [&str; 11] = [
    ".....##..",
    "....##...",
    "...###...",
    "..#####..",
    "..#####..",
    "..#####..",
    "...######",
    "....#####",
    "...######",
    ".########",
    "..#####..",
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The bite is on the left, and the right side is whole.
    #[test]
    fn the_bite_is_on_the_left() {
        assert_eq!(WORD.len(), WORD_SIZE[0] * WORD_SIZE[1]);
        let on = |x: f32, y: f32| sign(vec2(x, y)) < 0.0;
        assert!(on(0.15, 0.08) && !on(-0.15, 0.08));
        // All else is the same on both sides but for the leaf.
        for y in [-0.2, -0.13, 0.22, 0.27] {
            for x in [0.02, 0.06, 0.1, 0.14] {
                assert_eq!(on(x, y), on(-x, y), "{x} {y}");
            }
        }
        // It is narrower above than below.
        let half = |y: f32| (0..40).filter(|k| on(*k as f32 * 0.01, y)).count();
        assert!(half(-0.13) + 5 < half(0.1), "{} {}", half(-0.13), half(0.1));
    }
}
