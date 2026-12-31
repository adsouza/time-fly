//! What bookshops and toy shops hold: books on shelves and in piles, and the toys of the time.
//! Each stands as the other goods do ([`crate::goods`]).

use std::f32::consts::TAU;
use timefly_core::deep_time::YearCe;

use bevy_math::{Vec2, Vec3};
use timefly_core::settlement::city::books::{Binding, Print, board, corners, written};
use timefly_core::settlement::city::newspapers::opens_from_right;

use crate::goods::{Ware, ball, fill, year};
use crate::patch::{Surface as S, Tint, flat, mix, shade, skin, tint};
use crate::stock::Maker;

/// The bright paints of toys.
const PAINTS: [u32; 6] = [0xc4342b, 0x2f6fb0, 0xe3b52e, 0x3f8a4c, 0xe8762c, 0x7a4a9a];
const FUR: [u32; 3] = [0xb07a44, 0xc99a5e, 0x7a4f2c];

/// The colours books were bound in: calf and vellum, then cloth, then printed jackets.
fn binding(m: &mut Maker) -> Tint {
    const CALF: &[u32] = &[0x6b3f22, 0x8a5a30, 0x54301c, 0xc9b48a, 0x7a2a22, 0x3a2a1e];
    const CLOTH: &[u32] = &[
        0x5f2a26, 0x2a4436, 0x26324e, 0x7a5a2e, 0x3a2e2a, 0x7a3b30, 0x4a5a3a,
    ];
    const JACKETS: &[u32] = &[
        0xb23a2e, 0x2f5f8a, 0xe3c23a, 0xe8dfc8, 0x3f7a4c, 0xd9702f, 0x31474f, 0xf0ece0, 0x7a3b62,
    ];
    let from = match year(m) {
        t if t < YearCe(1830.0) => CALF,
        t if t < YearCe(1935.0) => CLOTH,
        _ => JACKETS,
    };
    tint(m.dice.pick(from))
}

/// How wide (m) one of `ware` stands, a book, a pile of them or a toy.
pub(crate) fn wide(ware: Ware) -> f32 {
    match ware {
        Ware::Books => 0.046,
        Ware::Piles => 0.2,
        _ => 0.31,
    }
}

/// A book on its shelf, its back to the front.
pub(crate) fn book(m: &mut Maker, [x, y, z]: [f32; 3], deep: f32) {
    let c = binding(m);
    let c = shade(c, m.dice.between(0.85, 1.1));
    let (half, high) = (m.dice.between(0.014, 0.022), m.dice.between(0.19, 0.29));
    let front = z + deep / 2.0 - m.dice.between(0.0, 0.03);
    m.block(
        S::Plain,
        c,
        [x - half, y, front - 0.15],
        [x + half, y + high, front],
    );
    // Its title, on a label or stamped in gold.
    let label = mix(c, tint(0xf0dfa8), 0.75);
    m.block(
        S::Plain,
        label,
        [x - half * 0.8, y + high * 0.68, front],
        [x + half * 0.8, y + high * 0.82, front + 0.001],
    );
}

/// A book's size (m), as wide for its height as its cover's cell of a sheet, and how thick its
/// boards are.
const WIDE_M: f32 = 0.157;
const HIGH_M: f32 = 0.2355;
const THICK_M: f32 = 0.034;
const BOARD_M: f32 = 0.004;

/// How a shop's copies of one title look.
#[derive(Clone, Copy)]
struct Edition {
    boards: Tint,
    /// The sheet its cover is on and the cell there; none for one with only a label.
    cover: Option<(Print, u8)>,
    /// The way from its middle to its spine, seen from the front.
    spine: f32,
}

/// Piles of the books that the region wrote, from `x[0]` to `x[1]` at height `y`, `z[0]` to `z[1]`
/// deep.
pub(crate) fn piles(m: &mut Maker, x: [f32; 2], y: f32, z: [f32; 2]) {
    let year = m.style.year;
    let shelf = m.style.shelf.map(|voice| (voice, written(voice, year)));
    let shelf = shelf.filter(|(_, cells)| !cells.is_empty());
    let each = wide(Ware::Piles);
    let n = ((x[1] - x[0]) / each).floor() as usize;
    let slack = (x[1] - x[0] - n as f32 * each) / 2.0;
    // Neighbours are of different books, all of the shelf's before one comes again.
    let first = m.dice.between(0.0, 64.0) as usize;
    for k in 0..n {
        let edition = match &shelf {
            Some((voice, cells)) => {
                let (cell, binding) = (cells[(first + k) % cells.len()], Binding::of(year));
                let [r, g, b] = board(*voice, cell, binding);
                Edition {
                    boards: tint(u32::from_be_bytes([0, r, g, b])),
                    cover: Some((Print::Covers(*voice, binding), cell)),
                    spine: if opens_from_right(*voice) { 1.0 } else { -1.0 },
                }
            }
            None => Edition {
                boards: binding(m),
                cover: None,
                spine: -1.0,
            },
        };
        let at = x[0] + slack + (k as f32 + 0.5) * each;
        pile(m, [at, y, (z[0] + z[1]) / 2.0], z[1] - z[0], edition);
    }
}

/// What is on the front of a book, on the rectangle with the corners `at` from its lower left one
/// round by the right.
fn front(m: &mut Maker, book: Edition, at: [Vec3; 4]) {
    let from = |u: f32, v: f32| at[0] + (at[1] - at[0]) * u + (at[3] - at[0]) * v;
    if let Some((print, cell)) = book.cover {
        let [a, b, c, d] = corners(cell).map(Vec2::from);
        let mut cover = flat(S::Printed(print), [1.0; 3], at, Vec2::ZERO);
        cover.uv = [d, c, b, a];
        m.out.patches.push(cover);
        return;
    }
    let pale = mix(book.boards, tint(0xf5ead0), 0.8);
    for [lo, hi] in [[0.66, 0.86], [0.18, 0.5]] {
        let label = [[0.15, lo], [0.85, lo], [0.85, hi], [0.15, hi]].map(|[u, v]| from(u, v));
        let label = flat(S::Plain, pale, label, Vec2::ZERO);
        m.out.patches.push(label);
    }
}

/// A pile of one book on `foot`, the way up to be read from the front, and often a copy stood up
/// at the back of it to be seen. Where it is too shallow for that the books are cut short, behind
/// what stands on them.
fn pile(m: &mut Maker, [x, y, z]: [f32; 3], deep: f32, book: Edition) {
    /// How far (m) a cover is before its board.
    const PROUD_M: f32 = 0.001;
    let page = tint(0xe9e0c6);
    let (w, d) = (WIDE_M / 2.0, (deep / 2.0).min(HIGH_M / 2.0));
    let whole = d > HIGH_M / 2.0 - 0.01;
    let n = m.dice.pick(&[2, 3, 4]);
    let mut dx = 0.0;
    for k in 0..n {
        let at = y + THICK_M * k as f32;
        dx = m.dice.between(-0.008, 0.008);
        let x = x + dx;
        m.block(
            S::Plain,
            page,
            [x - w + 0.004, at + BOARD_M, z - d + 0.004],
            [x + w - 0.004, at + THICK_M - BOARD_M, z + d - 0.004],
        );
        for up in [at, at + THICK_M - BOARD_M] {
            m.block(
                S::Plain,
                book.boards,
                [x - w, up, z - d],
                [x + w, up + BOARD_M, z + d],
            );
        }
        let back = x + book.spine * (w - 0.002);
        m.block(
            S::Plain,
            book.boards,
            [back - 0.002, at, z - d],
            [back + 0.002, at + THICK_M, z + d],
        );
    }
    let top = y + THICK_M * n as f32;
    if whole {
        let (x, y) = (x + dx, top + PROUD_M);
        let at = [[-w, d], [w, d], [w, -d], [-w, -d]];
        front(m, book, at.map(|[a, b]| Vec3::new(x + a, y, z + b)));
    }
    if whole && m.dice.chance(0.4) {
        return;
    }
    // The copy that stands: its boards, its pages between them and its spine.
    let back = z - d + 0.01;
    let ahead = back + THICK_M;
    let (lo, hi) = (top + PROUD_M, top + PROUD_M + HIGH_M);
    m.block(
        S::Plain,
        page,
        [x - w + 0.004, lo + 0.004, back + BOARD_M],
        [x + w - 0.004, hi - 0.004, ahead - BOARD_M],
    );
    for z in [back, ahead - BOARD_M] {
        m.block(
            S::Plain,
            book.boards,
            [x - w, lo, z],
            [x + w, hi, z + BOARD_M],
        );
    }
    let side = x + book.spine * (w - 0.002);
    m.block(
        S::Plain,
        book.boards,
        [side - 0.002, lo, back],
        [side + 0.002, hi, ahead],
    );
    let at = [[-w, lo], [w, lo], [w, hi], [-w, hi]];
    front(
        m,
        book,
        at.map(|[a, y]| Vec3::new(x + a, y, ahead + PROUD_M)),
    );
}

/// Makes one toy on its foot, on a shelf so deep.
type Toy = fn(&mut Maker, [f32; 3], f32);

/// A toy of the time.
pub(crate) fn toy(m: &mut Maker, foot: [f32; 3], deep: f32) {
    let t = year(m);
    let all: [(f64, Toy); 9] = [
        (f64::MIN, rubber_ball),
        (f64::MIN, doll),
        (f64::MIN, top),
        (1700.0, bricks),
        (1775.0, soldiers),
        (1840.0, train),
        (1880.0, games),
        (1903.0, bear),
        (1950.0, robot),
    ];
    let sold = all.iter().filter(|(from, _)| t >= YearCe(*from)).count();
    let (_, make) = all[((m.dice.roll() * sold as f32) as usize).min(sold - 1)];
    make(m, foot, deep);
}

fn paint(m: &mut Maker) -> Tint {
    let c = tint(m.dice.pick(&PAINTS));
    // Aniline and plastic are brighter than what came before.
    if year(m) < YearCe(1900.0) {
        shade(c, 0.8)
    } else {
        c
    }
}

fn rubber_ball(m: &mut Maker, [x, y, z]: [f32; 3], _: f32) {
    let r = m.dice.between(0.07, 0.11);
    let (a, b) = (paint(m), paint(m));
    let at = |k: usize| {
        let a = k as f32 / 6.0 * TAU / 2.0;
        [r * a.sin(), r - r * a.cos()]
    };
    for (c, from, to) in [(a, 0, 2), (b, 2, 4), (a, 4, 6)] {
        let part: Vec<[f32; 2]> = (from..=to).map(at).collect();
        m.turned(S::Plain, c, [x, y, z], 10, &part);
    }
}

fn doll(m: &mut Maker, [x, y, z]: [f32; 3], _: f32) {
    let (dress, hair) = (paint(m), tint(m.dice.pick(&[0x3a2417, 0x8a5a2c, 0x17130f])));
    let skin_tone = tint(m.dice.pick(&[0xe9c4a4, 0xc98f62, 0x8a5a3c]));
    let skirt = [
        [0.075, 0.0],
        [0.065, 0.05],
        [0.028, 0.14],
        [0.036, 0.19],
        [0.0, 0.2],
    ];
    m.turned(S::Plain, dress, [x, y, z], 9, &skirt);
    ball(m, skin_tone, [x, y + 0.19, z + 0.006], 0.036);
    ball(m, hair, [x, y + 0.2, z - 0.008], 0.039);
    for s in [-1.0_f32, 1.0] {
        let arm = [x + s * 0.045, y + 0.09, z + 0.012];
        m.turned(
            S::Plain,
            skin_tone,
            arm,
            5,
            &[[0.012, 0.0], [0.014, 0.08], [0.0, 0.085]],
        );
    }
}

fn top(m: &mut Maker, [x, y, z]: [f32; 3], _: f32) {
    let foot = [x, y, z];
    let [a, b] = [paint(m), paint(m)];
    m.turned(
        S::Plain,
        a,
        foot,
        10,
        &[[0.004, 0.0], [0.05, 0.05], [0.08, 0.085]],
    );
    m.turned(
        S::Plain,
        b,
        foot,
        10,
        &[[0.08, 0.085], [0.07, 0.115], [0.02, 0.13]],
    );
    m.turned(
        S::Wood,
        tint(0xb08d5c),
        foot,
        6,
        &[[0.012, 0.125], [0.012, 0.19], [0.0, 0.195]],
    );
}

fn soldiers(m: &mut Maker, [x, y, z]: [f32; 3], deep: f32) {
    let coat = tint(m.dice.pick(&[0xb0281f, 0x27407a, 0x2f5a3a]));
    let ranks = (deep / 0.09).floor().clamp(1.0, 2.0) as i32;
    for (r, k) in (0..ranks).flat_map(|r| (0..4).map(move |k| (r, k))) {
        let x = x - 0.09 + 0.06 * k as f32;
        let z = z + 0.04 - 0.08 * r as f32;
        m.block(
            S::Plain,
            tint(0x3f6a34),
            [x - 0.02, y, z - 0.02],
            [x + 0.02, y + 0.006, z + 0.02],
        );
        let body = [
            (tint(0xe9e4d8), 0.006, 0.05, 0.011),
            (coat, 0.05, 0.095, 0.015),
            (tint(0xe2b48c), 0.095, 0.115, 0.009),
            (tint(0x17171a), 0.113, 0.145, 0.011),
        ];
        for (c, lo, hi, r) in body {
            m.block(S::Plain, c, [x - r, y + lo, z - r], [x + r, y + hi, z + r]);
        }
    }
}

fn bricks(m: &mut Maker, [x, y, z]: [f32; 3], _: f32) {
    let s = 0.034;
    for (row, n) in [3, 2, 1].into_iter().enumerate() {
        for k in 0..n {
            let (c, mark) = (paint(m), tint(0xf4ead0));
            let x = x + (k as f32 - (n - 1) as f32 / 2.0) * 0.074;
            let y = y + 0.07 * row as f32;
            m.block(S::Plain, c, [x - s, y, z - s], [x + s, y + 0.068, z + s]);
            m.block(
                S::Plain,
                mark,
                [x - s * 0.6, y + 0.014, z + s],
                [x + s * 0.6, y + 0.054, z + s + 0.001],
            );
        }
    }
}

fn wheel(m: &mut Maker, c: Tint, [x, y, z]: [f32; 3], r: f32) {
    let ring = |z: f32, r: f32| -> Vec<Vec3> {
        let round = |k: u32| k as f32 / 8.0 * TAU;
        (0..8)
            .map(|k| Vec3::new(x + r * round(k).cos(), y - r * round(k).sin(), z))
            .collect()
    };
    let rings = [ring(z - 0.006, r), ring(z + 0.006, r), ring(z + 0.007, 0.0)];
    skin(S::Plain, c, &rings, &mut m.out.patches);
}

fn train(m: &mut Maker, [x, y, z]: [f32; 3], _: f32) {
    let (body, dark, brass) = (paint(m), tint(0x232326), tint(0xc9a24a));
    let part = |m: &mut Maker, c: Tint, [a, b]: [f32; 2], [lo, hi]: [f32; 2], half: f32| {
        m.block(
            S::Plain,
            c,
            [x + a, y + lo, z - half],
            [x + b, y + hi, z + half],
        );
    };
    part(m, dark, [-0.12, 0.12], [0.025, 0.04], 0.03);
    part(m, body, [-0.03, 0.11], [0.04, 0.095], 0.026);
    part(m, body, [-0.115, -0.03], [0.04, 0.135], 0.034);
    part(m, dark, [-0.12, -0.025], [0.135, 0.145], 0.04);
    part(m, brass, [-0.1, -0.05], [0.095, 0.125], 0.035);
    m.turned(
        S::Plain,
        dark,
        [x + 0.085, y + 0.095, z],
        7,
        &[[0.01, 0.0], [0.016, 0.05], [0.0, 0.05]],
    );
    m.turned(
        S::Plain,
        brass,
        [x + 0.035, y + 0.095, z],
        7,
        &[[0.014, 0.0], [0.012, 0.02], [0.0, 0.028]],
    );
    for (dx, r) in [(-0.075, 0.03), (0.01, 0.022), (0.075, 0.022)] {
        wheel(m, brass, [x + dx, y + r, z + 0.036], r);
    }
}

fn games(m: &mut Maker, [x, y, z]: [f32; 3], deep: f32) {
    let d = (deep / 2.0).min(0.12);
    let mut at = y;
    for _ in 0..m.dice.pick(&[2, 3, 4]) {
        let (c, h) = (paint(m), m.dice.between(0.035, 0.06));
        let w = m.dice.between(0.1, 0.125);
        m.block(S::Plain, c, [x - w, at, z - d], [x + w, at + h, z + d]);
        let label = mix(c, tint(0xfbf3dc), 0.85);
        m.block(
            S::Plain,
            label,
            [x - w * 0.7, at + h * 0.25, z + d],
            [x + w * 0.7, at + h * 0.75, z + d + 0.001],
        );
        at += h;
    }
}

fn bear(m: &mut Maker, foot: [f32; 3], _: f32) {
    let c = tint(m.dice.pick(&FUR));
    teddy(m, foot, 1.0, c);
}

/// A sitting teddy bear, `size` times as big as one for a shelf.
fn teddy(m: &mut Maker, [x, y, z]: [f32; 3], size: f32, c: Tint) {
    let (pale, black) = (mix(c, tint(0xf3e2c0), 0.6), tint(0x15110e));
    let round = |m: &mut Maker, c: Tint, [dx, dy, dz]: [f32; 3], r: f32| {
        let foot = [x + dx * size, y + dy * size, z + dz * size];
        if r < 0.01 {
            // An eye or a nose.
            let [x, y, z] = foot;
            let r = r * size;
            m.block(S::Plain, c, [x - r, y, z - r], [x + r, y + r * 2.0, z + r]);
        } else {
            ball(m, c, foot, r * size);
        }
    };
    round(m, c, [0.0, 0.0, 0.0], 0.065);
    round(m, c, [0.0, 0.11, 0.004], 0.052);
    round(m, pale, [0.0, 0.125, 0.042], 0.022);
    round(m, black, [0.0, 0.15, 0.06], 0.007);
    for s in [-1.0, 1.0] {
        round(m, c, [s * 0.042, 0.19, 0.0], 0.019);
        round(m, black, [s * 0.02, 0.168, 0.045], 0.006);
        round(m, c, [s * 0.05, 0.0, 0.06], 0.028);
        round(m, pale, [s * 0.052, 0.008, 0.078], 0.018);
        round(m, c, [s * 0.066, 0.055, 0.025], 0.023);
    }
}

fn robot(m: &mut Maker, [x, y, z]: [f32; 3], _: f32) {
    let c = m.dice.pick(&[0x9aa4ac, 0xb23a2e, 0x3f6f9a]);
    let (c, eyes) = (tint(c), tint(0xf2c230));
    let part = |m: &mut Maker, c: Tint, dx: f32, half: f32, [lo, hi]: [f32; 2], d: f32| {
        m.block(
            S::Plain,
            c,
            [x + dx - half, y + lo, z - d],
            [x + dx + half, y + hi, z + d],
        );
    };
    for s in [-1.0, 1.0] {
        part(m, shade(c, 0.7), s * 0.028, 0.02, [0.0, 0.07], 0.028);
        part(m, shade(c, 0.8), s * 0.062, 0.012, [0.07, 0.15], 0.016);
        part(m, eyes, s * 0.014, 0.007, [0.19, 0.203], 0.031);
    }
    part(m, c, 0.0, 0.048, [0.07, 0.16], 0.035);
    part(m, eyes, 0.0, 0.028, [0.1, 0.13], 0.036);
    part(m, shade(c, 1.15), 0.0, 0.032, [0.165, 0.22], 0.03);
    part(m, shade(c, 0.6), 0.0, 0.004, [0.22, 0.26], 0.004);
}

/// A table of piles of books, `w` wide.
pub(crate) fn book_table(m: &mut Maker, w: f32) {
    m.table(w, 0.75, 0.74, 0.0);
    for z in [0.04, 0.39] {
        fill(
            m,
            Ware::Piles,
            [-w / 2.0 + 0.05, w / 2.0 - 0.05],
            0.74,
            [z, z + 0.3],
        );
    }
}

/// A ladder leant on the shelves behind it.
pub(crate) fn ladder(m: &mut Maker) {
    let c = shade(m.style.wood, 1.15);
    let (high, out) = (2.3, 0.62);
    let at = |t: f32| [t * high, 0.36 + out * (1.0 - t)];
    for x in [-0.19_f32, 0.19] {
        let ring = |t: f32| -> Vec<Vec3> {
            let [y, z] = at(t);
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .map(|(a, b)| Vec3::new(x - a * 0.018, y, z + b * 0.03))
                .to_vec()
        };
        skin(S::Wood, c, &[ring(0.0), ring(1.0)], &mut m.out.patches);
    }
    for k in 1..8 {
        let [y, z] = at(k as f32 / 8.0);
        m.mid(S::Wood, c, 0.36, [y - 0.012, 0.024], [z - 0.035, 0.07]);
    }
}

/// A child's rocking horse, side on to the street.
pub(crate) fn rocking_horse(m: &mut Maker) {
    let coat = tint(m.dice.pick(&[0xe9e4d8, 0x8a5a30, 0xb9b4ac]));
    let (red, mane) = (tint(0xb0281f), tint(0x2b1d15));
    let z = 0.25;
    // A limb from one place to another, thick at the first end.
    let limb = |m: &mut Maker, c: Tint, [a, b]: [[f32; 3]; 2], [r, s]: [f32; 2]| {
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        let along = (b - a).normalize();
        let side = along.cross(Vec3::Z).normalize_or(Vec3::X);
        let up = side.cross(along);
        let ring = |at: Vec3, r: f32| -> Vec<Vec3> {
            let turn = |k: u32| k as f32 / 8.0 * TAU;
            (0..8)
                .map(|k| at + (side * turn(k).cos() + up * turn(k).sin()) * r)
                .collect()
        };
        let mut rings = vec![ring(a, 0.0), ring(a, r), ring(b, s), ring(b, 0.0)];
        rings.dedup();
        skin(S::Plain, c, &rings, &mut m.out.patches);
    };
    limb(m, coat, [[-0.3, 0.62, z], [0.26, 0.64, z]], [0.12, 0.13]);
    limb(m, coat, [[0.22, 0.66, z], [0.4, 0.94, z]], [0.1, 0.06]);
    limb(m, coat, [[0.36, 0.96, z], [0.58, 0.86, z]], [0.07, 0.045]);
    limb(m, mane, [[0.12, 0.76, z], [0.34, 1.02, z]], [0.03, 0.04]);
    limb(m, mane, [[-0.3, 0.66, z], [-0.5, 0.38, z]], [0.05, 0.02]);
    m.block(
        S::Plain,
        red,
        [-0.16, 0.735, z - 0.11],
        [0.08, 0.78, z + 0.11],
    );
    m.block(
        S::Plain,
        red,
        [-0.06, 0.5, z + 0.115],
        [0.0, 0.76, z + 0.13],
    );
    for s in [-1.0_f32, 1.0] {
        let z = z + s * 0.11;
        limb(m, coat, [[0.22, 0.6, z], [0.44, 0.17, z]], [0.05, 0.028]);
        limb(
            m,
            coat,
            [[-0.26, 0.58, z], [-0.46, 0.17, z]],
            [0.055, 0.028],
        );
        let rail = [
            [-0.72, 0.2],
            [-0.4, 0.09],
            [0.0, 0.05],
            [0.4, 0.09],
            [0.72, 0.2],
        ];
        for w in rail.windows(2) {
            let ends = [w[0], w[1]].map(|[x, y]| [x, y, z]);
            limb(m, red, ends, [0.028, 0.028]);
        }
        ball(m, mane, [0.43, 0.94, z - s * 0.055], 0.012);
    }
    m.solid(1.4, [0.0, 1.0], [z - 0.15, z + 0.15]);
}

/// A dolls' house open at the front, on a stand.
pub(crate) fn dolls_house(m: &mut Maker) {
    let (wood, wall) = (
        m.style.wood,
        tint(m.dice.pick(&[0xe6d3b0, 0xd9b8b0, 0xbccad2])),
    );
    m.table(0.9, 0.45, 0.5, 0.0);
    let (w, d, foot) = (0.74, 0.34, 0.5);
    m.mid(S::Plain, shade(wall, 0.85), w, [foot, 0.62], [0.04, 0.012]);
    for x in [-w / 2.0, -0.007, w / 2.0 - 0.014] {
        m.block(
            S::Plain,
            wall,
            [x, foot, 0.04],
            [x + 0.014, foot + 0.62, 0.04 + d],
        );
    }
    for up in [0.0, 0.31, 0.61] {
        m.mid(S::Wood, wood, w, [foot + up, 0.012], [0.04, d]);
    }
    let roof = tint(0x8a3a2c);
    for k in 0..5 {
        let (half, up) = (0.41 - 0.075 * k as f32, foot + 0.622 + 0.055 * k as f32);
        m.block(
            S::Plain,
            shade(roof, 0.92 + 0.04 * k as f32),
            [-half, up, 0.02],
            [half, up + 0.056, 0.4],
        );
    }
    for (x, y) in [(-0.19, 0.012), (0.18, 0.012), (-0.19, 0.322), (0.18, 0.322)] {
        let (c, y) = (paint(m), foot + y);
        m.block(S::Plain, c, [x - 0.08, y, 0.12], [x + 0.06, y + 0.07, 0.22]);
        m.block(
            S::Plain,
            shade(c, 1.2),
            [x - 0.08, y + 0.07, 0.12],
            [x - 0.05, y + 0.13, 0.22],
        );
        m.block(
            S::Plain,
            tint(0xf0e6c4),
            [x - 0.05, y + 0.15, 0.052],
            [x + 0.05, y + 0.24, 0.054],
        );
    }
}

/// A train on a round of track, on a low green table `w` wide.
pub(crate) fn train_table(m: &mut Maker, w: f32) {
    let high = 0.66;
    m.table(w, 0.9, high, 0.0);
    m.mid(
        S::Cloth,
        tint(0x4f7d3a),
        w - 0.04,
        [high, 0.006],
        [0.02, 0.86],
    );
    let (rx, rz) = (w / 2.0 - 0.16, 0.3);
    let steel = tint(0x9aa0a4);
    let place = |k: i32| {
        let a = k as f32 / 28.0 * TAU;
        [rx * a.cos(), 0.45 + rz * a.sin()]
    };
    for k in 0..28 {
        let [x, z] = place(k);
        m.block(
            S::Plain,
            tint(0x4a3524),
            [x - 0.022, high + 0.006, z - 0.022],
            [x + 0.022, high + 0.012, z + 0.022],
        );
        let [a, b] = [place(k), place(k + 1)];
        let (lo, hi) = (
            [a[0].min(b[0]), a[1].min(b[1])],
            [a[0].max(b[0]), a[1].max(b[1])],
        );
        m.block(
            S::Plain,
            steel,
            [lo[0], high + 0.012, lo[1]],
            [hi[0] + 0.004, high + 0.017, hi[1] + 0.004],
        );
    }
    train(m, [0.05, high + 0.016, 0.45 + rz], 0.1);
    for k in 0..2 {
        let (c, x) = (paint(m), -0.16 - 0.2 * k as f32);
        let y = high + 0.03;
        m.block(
            S::Plain,
            c,
            [x - 0.085, y, 0.72],
            [x + 0.085, y + 0.08, 0.78],
        );
        m.block(
            S::Plain,
            tint(0xf4e6b0),
            [x - 0.07, y + 0.035, 0.78],
            [x + 0.07, y + 0.06, 0.781],
        );
    }
    // A station and a few trees inside the loop.
    m.block(
        S::Plain,
        tint(0xb5694a),
        [-0.12, high, 0.38],
        [0.14, high + 0.09, 0.5],
    );
    m.block(
        S::Plain,
        tint(0x4a4f58),
        [-0.15, high + 0.09, 0.35],
        [0.17, high + 0.105, 0.53],
    );
    for (x, z) in [(-0.28, 0.36), (0.3, 0.52), (0.26, 0.36)] {
        let tree = [[0.006, 0.0], [0.045, 0.03], [0.0, 0.14]];
        m.turned(S::Plain, tint(0x2f5f34), [x, high, z], 7, &tree);
    }
}

/// A bear as big as a child, sitting on the floor.
pub(crate) fn great_bear(m: &mut Maker) {
    let c = tint(m.dice.pick(&FUR));
    teddy(m, [0.0, 0.0, 0.3], 4.0, c);
    m.solid(0.6, [0.0, 0.9], [0.05, 0.6]);
}

/// Kites hung over the shelves, `w` metres apart.
pub(crate) fn kites(m: &mut Maker, w: f32) {
    for s in [-1.0_f32, 1.0] {
        let (x, y, z) = (s * w / 2.0, 2.5, 0.33);
        let c = [paint(m), paint(m)];
        let (up, down, side) = (0.22, 0.3, 0.2);
        let middle = Vec3::new(x, y, z + 0.02);
        let tips = [
            Vec3::new(x, y + up, z),
            Vec3::new(x - side, y, z),
            Vec3::new(x, y - down, z),
            Vec3::new(x + side, y, z),
        ];
        for k in 0..4 {
            let rings = [vec![tips[k], tips[(k + 1) % 4]], vec![middle; 2]];
            skin(S::Cloth, c[k % 2], &rings, &mut m.out.patches);
        }
        for k in 0..4 {
            let (c, y) = (paint(m), y - down - 0.07 * k as f32);
            m.block(
                S::Plain,
                c,
                [x - 0.03, y - 0.03, z],
                [x + 0.03, y, z + 0.004],
            );
        }
    }
}
