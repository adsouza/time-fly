//! A game of running and jumping: a hero runs through hills to the right, over pits, crates and
//! snails, and picks up coins on the way.

use std::sync::OnceLock;

use timefly_texgen::{hash3, unit};

use super::canvas::{Canvas, GAME_HZ};
use super::{HIGH, WIDE};

/// Where the hero is in the picture, and how high the ground is.
const HERO_X: i32 = 36;
const GROUND: i32 = 78;
/// How far (dots) it runs in a picture, and in all.
const SPEED: f32 = 1.3;
const COURSE: i32 = 2600;
/// Half the length of a jump, and how high it is.
const JUMP: f32 = 24.0;
const JUMP_HIGH: f32 = 25.0;
/// How many pictures the dark lasts between one run and the next.
const DARK: u32 = 24;

#[derive(Copy, Clone, Debug, PartialEq)]
enum Hurdle {
    Pit,
    Crate,
    Snail,
}

/// What is jumped over, and where its middle is when the hero is over it.
fn hurdles() -> &'static [(Hurdle, i32)] {
    static COURSE_OF: OnceLock<Vec<(Hurdle, i32)>> = OnceLock::new();
    COURSE_OF.get_or_init(|| {
        let mut all = Vec::new();
        let mut x = 150;
        for k in 0.. {
            if x > COURSE - 120 {
                break;
            }
            let kinds = [Hurdle::Crate, Hurdle::Snail, Hurdle::Pit];
            all.push((kinds[hash3(k, 0, 1985) as usize % 3], x));
            x += 58 + (unit(hash3(k, 1, 1985)) * 60.0) as i32;
        }
        all
    })
}

/// How high over the ground the hero is at `x`.
fn height(x: f32) -> f32 {
    let over = hurdles().iter().map(|h| (x - h.1 as f32) / JUMP);
    let off = over.fold(f32::INFINITY, |a, b| if b.abs() < a.abs() { b } else { a });
    (JUMP_HIGH * (1.0 - off * off)).max(0.0)
}

/// Three coins over every other hurdle, on the jump's way.
fn coins() -> impl Iterator<Item = [i32; 2]> {
    let over = hurdles().iter().step_by(2);
    over.flat_map(|h| {
        [-12, 0, 12].map(|d| {
            let x = h.1 + d;
            [x, GROUND - 7 - height(x as f32) as i32]
        })
    })
}

const HERO: [&str; 8] = [
    "...rrrr.", ".rrrrrr.", "..skks..", "..ssss..", "wbbbbbw.", "..bbbb..", "..bbbb..", "........",
];
const FEET: [&str; 4] = [".kk..kk.", "...kkk..", "..kkkk..", "...kkk.."];
const SNAIL: [&str; 6] = [
    "...ooo....",
    "..oyyyo..g",
    ".oyoooyo.g",
    ".oyyyoyogg",
    "..ooooo.gg",
    ".ggggggggg",
];

/// A bump of the land: how high the hills are at `x`.
fn hills(x: f32, seed: u32, long: f32, high: f32) -> i32 {
    let k = (x / long).floor();
    let peak = 0.45 + 0.55 * unit(hash3(k as u32, 0, seed));
    let off = 2.0 * (x / long - k) - 1.0;
    (high * peak * (1.0 - off * off)) as i32
}

/// The land behind, at the hero's `x`: it goes by the slower the farther it is.
fn land(c: &mut Canvas, x: f32) {
    for k in 0..7_u32 {
        let own = unit(hash3(k, 1, 40));
        let round = 200.0;
        let at = (k as f32 * 31.0 + own * 14.0 - x * 0.12).rem_euclid(round) - 30.0;
        let y = 14 + (unit(hash3(k, 2, 40)) * 20.0) as i32;
        c.block([at as i32, y + 3], [20, 4], 0xf4f8ff);
        c.block([at as i32 + 4, y], [11, 4], 0xf4f8ff);
    }
    for u in 0..WIDE as i32 {
        let far = hills(u as f32 + x * 0.25, 41, 70.0, 34.0);
        c.block([u, GROUND - far], [1, far], 0x7cc0a0);
        let near = hills(u as f32 + x * 0.5 + 30.0, 42, 46.0, 20.0);
        c.block([u, GROUND - near], [1, near], 0x4ca860);
        // The ground, with its grass, and the pits in it.
        let at = u - HERO_X + x as i32;
        let pit = (hurdles().iter()).any(|h| h.0 == Hurdle::Pit && (at - h.1).abs() < 9);
        if pit {
            c.block([u, GROUND], [1, HIGH as i32], 0x182038);
            continue;
        }
        c.block([u, GROUND], [1, HIGH as i32], 0xa86838);
        let blade = 3 + i32::from(at.rem_euclid(4) < 2);
        c.block([u, GROUND], [1, blade], 0x58d048);
        for y in (GROUND + 6..HIGH as i32).step_by(6) {
            if (at + y).rem_euclid(12) < 2 {
                c.dot(u, y, 0x7c4824);
            }
        }
    }
}

/// The game `t` seconds in.
pub fn picture(t: f32) -> Canvas {
    let runs = (COURSE as f32 / SPEED) as u32;
    let n = (t.max(0.0) * GAME_HZ) as u32 % (runs + DARK);
    if n >= runs {
        return Canvas::new(0x000000);
    }
    let x = n as f32 * SPEED;
    let shown = |at: i32| at - x as i32 + HERO_X;
    let mut c = Canvas::new(0x78b8f0);
    land(&mut c, x);
    for (hurdle, at) in hurdles() {
        let at = shown(*at);
        match hurdle {
            Hurdle::Pit => {}
            Hurdle::Crate => {
                c.block([at - 6, GROUND - 12], [12, 12], 0x6c3c18);
                c.block([at - 5, GROUND - 11], [10, 10], 0xd89850);
                for k in 0..10 {
                    c.block([at - 5 + k, GROUND - 11 + k], [1, 1], 0x6c3c18);
                    c.block([at + 4 - k, GROUND - 11 + k], [1, 1], 0x6c3c18);
                }
            }
            Hurdle::Snail => c.figure(&SNAIL, [at - 5, GROUND - 6], |letter| match letter {
                b'o' => Some(0x8c3020),
                b'y' => Some(0xf0b050),
                b'g' => Some(0xe8e078),
                _ => None,
            }),
        }
    }
    let turn = [4, 3, 1, 3][(t * 8.0) as usize % 4];
    let mut got = 0;
    for [at, y] in coins() {
        if (at as f32) <= x + 3.0 {
            got += 1;
            continue;
        }
        let left = shown(at) - turn / 2;
        c.block([left, y - 3], [turn, 6], 0xffd830);
        c.block([left + turn / 2, y - 2], [1, 4], 0xb07810);
    }
    let up = height(x);
    let feet = if up > 0.0 { 0 } else { n as usize / 3 % 4 };
    let mut hero = HERO;
    hero[7] = FEET[feet];
    let corner = [HERO_X - 4, GROUND - 8 - up as i32];
    c.figure(&hero, corner, |letter| match letter {
        b'r' => Some(0xf09028),
        b's' => Some(0xf0b888),
        b'b' => Some(0x8038a8),
        b'w' => Some(0xf8f8f8),
        b'k' => Some(0x281810),
        _ => None,
    });
    c.block([18, 5], [4, 6], 0xffd830);
    c.number(got, [34, 5], 0xffffff);
    c.number(got * 100 + n / 6 * 10, [108, 5], 0xffffff);
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hero is well over whatever it comes to, and on the ground between.
    #[test]
    fn the_hero_clears_every_hurdle() {
        let kinds = [Hurdle::Pit, Hurdle::Crate, Hurdle::Snail];
        assert!(kinds.iter().all(|k| hurdles().iter().any(|h| h.0 == *k)));
        for (hurdle, at) in hurdles() {
            let (half, high) = match hurdle {
                Hurdle::Pit => (9.0, 1.0),
                Hurdle::Crate => (6.0, 12.0),
                Hurdle::Snail => (5.0, 6.0),
            };
            for side in [-1.0, 1.0] {
                let edge = *at as f32 + side * (half + 3.0);
                assert!(height(edge) >= high, "{hurdle:?} {}", height(edge));
                assert_eq!(height(*at as f32 + side * (JUMP + 1.0)), 0.0);
            }
        }
        assert!(coins().count() > 20);
    }
}
