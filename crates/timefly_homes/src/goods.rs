//! What shops hold: shelves and what is on them, counters, tills, ovens and tables. Like the
//! homes' furniture ([`crate::stock`]) each stands with its back at z = 0 and its front towards
//! +z, its middle at x = 0.

use std::f32::consts::TAU;
use timefly_core::deep_time::YearCe;

use bevy_math::{Vec2, Vec3};

use crate::crafts;
use crate::pastimes;
use crate::patch::{Surface as S, Tint, mix, shade, skin, tint};
use crate::people::{Table, To};
use crate::services;
use crate::stock::{FLAME, Maker, SOFT_WHITE};

/// What is laid out on a shelf, a counter or in the window.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Ware {
    Loaves,
    Cakes,
    Jars,
    Tins,
    Bottles,
    Packets,
    Cups,
    Fruit,
    Fish,
    Meat,
    Cheeses,
    Sacks,
    Bowls,
    Books,
    /// Books lying in piles.
    Piles,
    Toys,
    Shoes,
    /// Rolls of cloth.
    Bolts,
    Hats,
    Glasses,
    Tools,
    Records,
    Tapes,
    Screens,
    Cameras,
    Flowers,
    Scents,
    Candles,
    Scrolls,
    /// Vessels of copper and bronze.
    Kettles,
    /// Earthenware.
    Pots,
    /// Baskets of what is sold by weight.
    Heaps,
}

const CRUSTS: [u32; 4] = [0xb9783a, 0xc98d4b, 0x9c5f2c, 0xd6a567];
const LABELS: [u32; 8] = [
    0xb23a2e, 0x2f5f8a, 0xd9a93c, 0x3f7a4c, 0xe8dfc8, 0x7a3b62, 0xd9702f, 0x31474f,
];
const FRUITS: [u32; 7] = [
    0xc4342b, 0xe08a1e, 0x7fa636, 0xe3c23a, 0x6b3558, 0xd9c98a, 0x4f7d34,
];

/// Before mains light and machines, before shops where people serve themselves, and since.
pub(crate) fn year(m: &Maker) -> YearCe {
    m.style.year
}

/// A shape round an axis along x: its radius at each of a few places along it, `flat` as high as
/// it is deep.
fn lying(m: &mut Maker, s: S, c: Tint, at: Vec3, long: f32, radii: &[f32], flat: f32) {
    const SIDES: u32 = 7;
    let last = (radii.len() - 1).max(1) as f32;
    let rings: Vec<Vec<Vec3>> = radii
        .iter()
        .enumerate()
        .map(|(k, r)| {
            let x = at.x + long * (k as f32 / last - 0.5);
            let round = |n: u32| {
                let a = n as f32 / SIDES as f32 * TAU;
                Vec3::new(x, at.y + a.sin() * r * flat, at.z + a.cos() * r)
            };
            (0..SIDES).map(round).collect()
        })
        .collect();
    skin(s, c, &rings, &mut m.out.patches);
}

pub(crate) fn ball(m: &mut Maker, c: Tint, foot: [f32; 3], r: f32) {
    let profile = [
        [0.0, 0.0],
        [r * 0.8, r * 0.4],
        [r, r],
        [r * 0.7, r * 1.7],
        [0.0, r * 2.0],
    ];
    m.turned(S::Plain, c, foot, 6, &profile);
}

/// How wide (m) one of `ware` stands.
fn wide(ware: Ware) -> f32 {
    match ware {
        Ware::Loaves => 0.3,
        Ware::Cakes | Ware::Bowls => 0.3,
        Ware::Jars => 0.15,
        Ware::Tins => 0.1,
        Ware::Bottles => 0.095,
        Ware::Packets => 0.14,
        Ware::Cups => 0.13,
        Ware::Fruit => 0.5,
        Ware::Fish => 0.42,
        Ware::Meat => 0.36,
        Ware::Cheeses => 0.34,
        Ware::Sacks => 0.5,
        Ware::Books | Ware::Piles | Ware::Toys => pastimes::wide(ware),
        Ware::Candles | Ware::Scrolls | Ware::Kettles | Ware::Pots | Ware::Heaps => {
            crafts::wide(ware)
        }
        _ => services::wide(ware),
    }
}

/// Fills the strip from `x[0]` to `x[1]` at height `y`, `z[0]` to `z[1]` deep, with `ware`.
pub(crate) fn fill(m: &mut Maker, ware: Ware, x: [f32; 2], y: f32, z: [f32; 2]) {
    if ware == Ware::Piles {
        return pastimes::piles(m, x, y, z);
    }
    let each = wide(ware);
    let n = ((x[1] - x[0]) / each).floor() as i32;
    let slack = (x[1] - x[0] - n as f32 * each) / 2.0;
    let mut hue = m.dice.pick(&LABELS);
    for k in 0..n {
        let at = x[0] + slack + (k as f32 + 0.5) * each;
        // Shelves have gaps, and the same thing stands side by side.
        if m.dice.chance(0.07) {
            continue;
        }
        if m.dice.chance(0.3) {
            hue = m.dice.pick(&LABELS);
        }
        one(
            m,
            ware,
            [at, y, (z[0] + z[1]) / 2.0],
            z[1] - z[0],
            tint(hue),
        );
    }
}

/// One of `ware`, or one heap or row from front to back, on `foot`.
fn one(m: &mut Maker, ware: Ware, foot: [f32; 3], deep: f32, hue: Tint) {
    let [x, y, z] = foot;
    match ware {
        Ware::Loaves => {
            let rows = (deep / 0.2).floor().max(1.0) as i32;
            for r in 0..rows {
                let z = z + (r as f32 - (rows - 1) as f32 / 2.0) * 0.2;
                let crust = tint(m.dice.pick(&CRUSTS));
                let r = m.dice.between(0.065, 0.085);
                let at = Vec3::new(x, y + r * 0.75, z);
                let shape = [0.0, r * 0.85, r, r, r * 0.85, 0.0];
                lying(m, S::Plain, crust, at, 0.27, &shape, 0.8);
            }
        }
        Ware::Cakes => {
            let c = tint(
                m.dice
                    .pick(&[0xf0d9c4, 0x5a3320, 0xe9a9b4, 0xf3ead2, 0xc9803d]),
            );
            m.turned(
                S::Plain,
                tint(0xf4f2ec),
                foot,
                10,
                &[
                    [0.05, 0.0],
                    [0.02, 0.02],
                    [0.02, 0.08],
                    [0.14, 0.1],
                    [0.0, 0.1],
                ],
            );
            m.turned(
                S::Plain,
                c,
                [x, y + 0.1, z],
                10,
                &[[0.11, 0.0], [0.11, 0.08], [0.09, 0.1], [0.0, 0.1]],
            );
            ball(m, tint(0xb8202a), [x, y + 0.19, z], 0.015);
        }
        Ware::Jars => {
            let inside = mix(hue, tint(0xc9a86a), 0.4);
            m.turned(
                S::Plain,
                inside,
                foot,
                8,
                &[[0.055, 0.0], [0.06, 0.02], [0.06, 0.15], [0.04, 0.17]],
            );
            m.turned(
                S::Plain,
                tint(0x3a322b),
                [x, y + 0.17, z],
                8,
                &[[0.048, 0.0], [0.048, 0.03], [0.0, 0.035]],
            );
        }
        Ware::Tins => {
            let high = if m.dice.chance(0.5) { 2 } else { 1 };
            for k in 0..high {
                let y = y + 0.115 * k as f32;
                m.turned(
                    S::Plain,
                    hue,
                    [x, y, z],
                    8,
                    &[[0.042, 0.0], [0.042, 0.11], [0.0, 0.11]],
                );
            }
        }
        Ware::Bottles => {
            let glass = m
                .dice
                .pick(&[0x2f4a2a, 0x4a2a16, 0x8a5a1e, 0xb9c4b8, 0x6a1f22]);
            m.turned(
                S::Plain,
                tint(glass),
                foot,
                7,
                &[
                    [0.036, 0.0],
                    [0.036, 0.17],
                    [0.013, 0.22],
                    [0.013, 0.28],
                    [0.0, 0.28],
                ],
            );
            m.turned(
                S::Plain,
                mix(hue, tint(0xe8dfc8), 0.5),
                [x, y + 0.05, z],
                7,
                &[[0.0375, 0.0], [0.0375, 0.08]],
            );
        }
        Ware::Packets => {
            let (w, h) = (m.dice.between(0.09, 0.13), m.dice.between(0.16, 0.26));
            let d = deep.min(0.09) / 2.0;
            m.block(
                S::Plain,
                hue,
                [x - w / 2.0, y, z - d],
                [x + w / 2.0, y + h, z + d],
            );
            let label = shade(tint(0xf2ead8), 0.95);
            m.block(
                S::Plain,
                label,
                [x - w * 0.36, y + h * 0.45, z + d],
                [x + w * 0.36, y + h * 0.8, z + d + 0.002],
            );
        }
        Ware::Cups => {
            let china = tint(0xeeece6);
            for k in 0..2 {
                m.turned(
                    S::Plain,
                    china,
                    [x, y + 0.06 * k as f32, z],
                    8,
                    &[[0.025, 0.0], [0.045, 0.06], [0.04, 0.06], [0.02, 0.01]],
                );
            }
        }
        Ware::Fruit => crate_of(m, foot, deep, true),
        Ware::Sacks => crate_of(m, foot, deep, false),
        Ware::Fish => {
            let rows = (deep / 0.16).floor().max(1.0) as i32;
            for r in 0..rows {
                let z = z + (r as f32 - (rows - 1) as f32 / 2.0) * 0.16;
                let c = tint(m.dice.pick(&[0x9fb0ba, 0x7f8f98, 0xd98a6a, 0xb9c0c2]));
                let r = m.dice.between(0.045, 0.065);
                let at = Vec3::new(x, y + r * 0.6, z);
                let shape = [0.0, r * 0.8, r, r * 0.85, r * 0.5, r * 0.2];
                lying(m, S::Plain, c, at, 0.32, &shape, 0.6);
                m.block(
                    S::Plain,
                    shade(c, 0.8),
                    [x + 0.15, at.y - 0.01, z - 0.05],
                    [x + 0.2, at.y + 0.01, z + 0.05],
                );
            }
        }
        Ware::Meat => {
            let c = tint(m.dice.pick(&[0x9c2f2a, 0xb04a3f, 0x7f2420, 0xc7746a]));
            let r = m.dice.between(0.07, 0.1);
            let at = Vec3::new(x, y + r * 0.7, z);
            lying(m, S::Plain, c, at, 0.28, &[r * 0.6, r, r, r * 0.7], 0.7);
            let fat = tint(0xe9d6c4);
            lying(
                m,
                S::Plain,
                fat,
                at + Vec3::Y * 0.012,
                0.24,
                &[r * 0.5, r * 0.96, r * 0.94, r * 0.5],
                0.7,
            );
        }
        Ware::Cheeses => {
            let c = tint(m.dice.pick(&[0xd9a93c, 0xe8d28a, 0xb23a2e, 0xc99a4a]));
            for k in 0..m.dice.pick(&[1, 2, 3]) {
                m.turned(
                    S::Plain,
                    shade(c, 1.0 - 0.06 * k as f32),
                    [x, y + 0.09 * k as f32, z],
                    12,
                    &[[0.14, 0.0], [0.15, 0.045], [0.14, 0.088], [0.0, 0.088]],
                );
            }
        }
        Ware::Books => pastimes::book(m, foot, deep),
        // A row of its own ([`fill`]).
        Ware::Piles => {}
        Ware::Toys => pastimes::toy(m, foot, deep),
        Ware::Candles | Ware::Scrolls | Ware::Kettles | Ware::Pots | Ware::Heaps => {
            crafts::one(m, ware, foot, deep);
        }
        Ware::Shoes
        | Ware::Bolts
        | Ware::Hats
        | Ware::Glasses
        | Ware::Tools
        | Ware::Records
        | Ware::Tapes
        | Ware::Screens
        | Ware::Cameras
        | Ware::Flowers
        | Ware::Scents => services::one(m, ware, foot, deep),
        Ware::Bowls => {
            let c = tint(m.dice.pick(&[0xf0ede4, 0x2f4d7a, 0xa33327]));
            for k in 0..4 {
                m.bowl([x, y + 0.035 * k as f32, z], 0.1, c);
            }
        }
    }
}

/// A slatted crate of fruit, or an open sack of beans or spice.
fn crate_of(m: &mut Maker, [x, y, z]: [f32; 3], deep: f32, slats: bool) {
    if !slats {
        let cloth = tint(0xb49a6c);
        let heap = tint(
            m.dice
                .pick(&[0x7a4a22, 0xc9862c, 0xa8391f, 0xd9c98a, 0x4a2a16]),
        );
        m.turned(
            S::Cloth,
            cloth,
            [x, y, z],
            10,
            &[
                [0.17, 0.0],
                [0.22, 0.2],
                [0.19, 0.42],
                [0.22, 0.46],
                [0.18, 0.44],
            ],
        );
        m.turned(
            S::Plain,
            heap,
            [x, y + 0.4, z],
            10,
            &[[0.185, 0.0], [0.08, 0.1], [0.0, 0.12]],
        );
        return;
    }
    let wood = tint(0xb08d5c);
    let (w, d) = (0.23, deep.min(0.44) / 2.0);
    for s in [-1.0, 1.0] {
        let (a, b) = (z + s * d, z + s * (d - 0.015));
        m.block(
            S::Wood,
            wood,
            [x - w, y, a.min(b)],
            [x + w, y + 0.12, a.max(b)],
        );
        let (a, b) = (x + s * w, x + s * (w - 0.015));
        m.block(
            S::Wood,
            wood,
            [a.min(b), y, z - d],
            [a.max(b), y + 0.12, z + d],
        );
    }
    let hue = tint(m.dice.pick(&FRUITS));
    let r = 0.042;
    let (nx, nz) = ((2.0 * w / 0.088) as i32, (2.0 * d / 0.088) as i32);
    for i in 0..nx {
        for k in 0..nz {
            let at = |n: i32, of: i32| (n as f32 - (of - 1) as f32 / 2.0) * 0.086;
            let up = y + 0.05 + 0.02 * m.dice.roll();
            let c = shade(hue, m.dice.between(0.82, 1.12));
            ball(m, c, [x + at(i, nx), up, z + at(k, nz)], r);
        }
    }
}

/// Shelves `w` wide and `h` high against a wall, each with one of `wares`.
pub(crate) fn shelves(m: &mut Maker, w: f32, h: f32, wares: &[Ware]) {
    let deep = 0.3;
    let rows = ((h - 0.1) / 0.4).floor().max(1.0) as u32;
    m.case(w, h, deep, rows);
    // An upright every so often keeps the boards from sagging.
    let bays = (w / 1.1).ceil().max(1.0) as u32;
    let bay = w / bays as f32;
    let c = m.style.wood;
    for b in 1..bays {
        let x = -w / 2.0 + bay * b as f32;
        m.block(
            S::Wood,
            c,
            [x - 0.012, 0.06, 0.0],
            [x + 0.012, h, deep - 0.01],
        );
    }
    for r in 0..rows {
        let y = 0.085 + r as f32 * (h - 0.09) / rows as f32;
        for b in 0..bays {
            let ware = m.dice.pick(wares);
            let x = -w / 2.0 + bay * b as f32;
            fill(m, ware, [x + 0.04, x + bay - 0.04], y, [0.05, deep - 0.03]);
        }
    }
}

/// A counter `w` wide, panelled, tiled or, since glass cases came, with its wares behind a front
/// that is open to the eye.
pub(crate) fn counter(m: &mut Maker, w: f32, inside: Option<Ware>) {
    let (wood, metal) = (m.style.wood, m.style.metal);
    let marble = tint(0xe6e3dc);
    match inside {
        Some(ware) if year(m) >= YearCe(1900.0) => {
            let body = if year(m) >= YearCe(1960.0) {
                tint(0xdfe2e2)
            } else {
                wood
            };
            m.mid(S::Wood, body, w, [0.0, 0.42], [0.0, 0.62]);
            m.mid(S::Plain, marble, w, [0.42, 0.02], [0.0, 0.62]);
            m.mid(S::Plain, shade(body, 0.8), w, [0.44, 0.5], [0.0, 0.03]);
            for x in [-w / 2.0, w / 2.0 - 0.025] {
                m.block(S::Plain, metal, [x, 0.44, 0.59], [x + 0.025, 0.94, 0.615]);
            }
            m.mid(S::Plain, marble, w, [0.94, 0.035], [0.0, 0.62]);
            fill(
                m,
                ware,
                [-w / 2.0 + 0.05, w / 2.0 - 0.05],
                0.44,
                [0.12, 0.56],
            );
            m.mid(S::Plain, metal, w - 0.05, [0.69, 0.012], [0.08, 0.36]);
            fill(
                m,
                ware,
                [-w / 2.0 + 0.05, w / 2.0 - 0.05],
                0.702,
                [0.1, 0.4],
            );
        }
        _ => {
            let panels = (w / 0.55).round().max(1.0) as u32;
            m.cabinet(wood, w, [0.0, 0.92], 0.56, panels, 1);
            m.mid(S::Plain, marble, w + 0.06, [0.92, 0.04], [-0.02, 0.62]);
        }
    }
    m.solid(w, [0.0, 0.97], [0.0, 0.62]);
    counter_places(m, w, (COUNTER_M, [0.0, 0.62]));
}

/// Places behind and before a counter `w` wide whose top is `top` high and goes from `back` to
/// `front`.
pub(crate) fn counter_places(m: &mut Maker, w: f32, (top, [back, front]): (f32, [f32; 2])) {
    let n = (w / 0.8).floor().max(1.0) as i32;
    for k in 0..n {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * w / n as f32;
        let edge = 0.3;
        let to = |behind| To::Counter {
            table: Table { top, edge },
            behind,
        };
        m.perch([x, back - edge], to(true));
        m.faces([x, front + edge], Vec2::NEG_Y, to(false));
    }
}

/// Places before goods `w` wide that stand out to `z`.
pub(crate) fn before_goods(m: &mut Maker, w: f32, z: f32) {
    let n = (w / 0.8).floor().max(1.0) as i32;
    for k in 0..n {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * w / n as f32;
        let table = Table {
            top: 1.25,
            edge: 0.36,
        };
        let behind = false;
        m.faces(
            [x, z + table.edge],
            Vec2::NEG_Y,
            To::Counter { table, behind },
        );
    }
}

/// How high (m) a counter's top is.
pub(crate) const COUNTER_M: f32 = 0.975;

/// What the money goes in, on a counter's top.
pub(crate) fn till(m: &mut Maker) {
    let y = COUNTER_M;
    match year(m) {
        t if t < YearCe(1884.0) => {
            m.mid(S::Wood, m.style.wood, 0.36, [y, 0.1], [0.1, 0.26]);
        }
        t if t < YearCe(1965.0) => {
            // A brass register with its keys and its flag.
            let brass = tint(0xb08a3c);
            m.mid(S::Plain, shade(brass, 0.8), 0.42, [y, 0.12], [0.08, 0.38]);
            m.mid(S::Plain, brass, 0.38, [y + 0.12, 0.2], [0.08, 0.22]);
            m.mid(
                S::Plain,
                shade(brass, 1.2),
                0.42,
                [y + 0.32, 0.14],
                [0.08, 0.1],
            );
            for (r, k) in (0..3).flat_map(|r| (0..5).map(move |k| (r, k))) {
                let (x, up) = (-0.13 + 0.065 * k as f32, y + 0.14 + 0.05 * r as f32);
                let z = 0.36 - 0.03 * r as f32;
                m.block(
                    S::Plain,
                    tint(0xf0ece0),
                    [x - 0.018, up, z - 0.06],
                    [x + 0.018, up + 0.012, z],
                );
            }
        }
        t if t < YearCe(1995.0) => {
            m.mid(S::Plain, tint(0xb9b4a6), 0.42, [y, 0.14], [0.08, 0.4]);
            m.mid(S::Plain, tint(0x4a4a4a), 0.34, [y + 0.14, 0.1], [0.08, 0.2]);
            let from = m.out.patches.len();
            m.mid(
                S::Plain,
                [0.2, 1.4, 0.7],
                0.2,
                [y + 0.17, 0.04],
                [0.28, 0.003],
            );
            m.glow(from);
        }
        _ => {
            m.mid(S::Plain, tint(0x26282a), 0.06, [y, 0.16], [0.14, 0.06]);
            m.mid(
                S::Plain,
                tint(0x1c1d1f),
                0.34,
                [y + 0.14, 0.24],
                [0.2, 0.03],
            );
            let from = m.out.patches.len();
            m.mid(
                S::Plain,
                [0.9, 1.15, 1.4],
                0.31,
                [y + 0.155, 0.21],
                [0.23, 0.003],
            );
            m.glow(from);
        }
    }
}

/// A pair of pans on a beam, or a scale with a dial.
pub(crate) fn scales(m: &mut Maker) {
    let (y, z) = (COUNTER_M, 0.3);
    if year(m) >= YearCe(1975.0) {
        m.mid(S::Plain, tint(0xd6d9da), 0.32, [y, 0.09], [z - 0.16, 0.32]);
        return;
    }
    let brass = tint(0xb8923f);
    m.turned(
        S::Plain,
        brass,
        [0.0, y, z],
        8,
        &[[0.09, 0.0], [0.02, 0.04], [0.014, 0.36], [0.0, 0.4]],
    );
    m.mid(S::Plain, brass, 0.5, [y + 0.33, 0.015], [z - 0.008, 0.016]);
    for x in [-0.24, 0.24] {
        m.turned(
            S::Plain,
            brass,
            [x, y + 0.12, z],
            10,
            &[[0.03, 0.0], [0.11, 0.035], [0.1, 0.035], [0.0, 0.01]],
        );
        for dz in [-0.08, 0.08] {
            m.block(
                S::Plain,
                brass,
                [x - 0.003, y + 0.15, z + dz - 0.003],
                [x + 0.003, y + 0.34, z + dz + 0.003],
            );
        }
    }
}

/// Sides and strings of meat on hooks from a rail along the wall, `w` wide.
pub(crate) fn meat_rail(m: &mut Maker, w: f32) {
    let steel = tint(0x9aa0a4);
    m.mid(S::Plain, steel, w, [2.2, 0.03], [0.24, 0.03]);
    let n = (w / 0.36) as i32;
    for k in 0..n {
        let x = -w / 2.0 + (k as f32 + 0.5) * w / n as f32;
        m.block(
            S::Plain,
            steel,
            [x - 0.006, 2.08, 0.25],
            [x + 0.006, 2.2, 0.262],
        );
        let red = tint(m.dice.pick(&[0x9c2f2a, 0xa8453c, 0x842620]));
        let fat = tint(0xe6d2bd);
        match m.dice.pick(&[0, 1, 2]) {
            0 => m.turned(
                S::Plain,
                mix(red, fat, 0.35),
                [x, 1.2, 0.255],
                8,
                &[
                    [0.0, 0.0],
                    [0.1, 0.1],
                    [0.13, 0.35],
                    [0.09, 0.65],
                    [0.03, 0.88],
                ],
            ),
            1 => m.turned(
                S::Plain,
                tint(0x8a4a28),
                [x, 1.55, 0.255],
                8,
                &[
                    [0.0, 0.0],
                    [0.11, 0.1],
                    [0.1, 0.26],
                    [0.03, 0.46],
                    [0.02, 0.53],
                ],
            ),
            _ => {
                for s in 0..5 {
                    let y = 2.0 - 0.13 * s as f32;
                    m.turned(
                        S::Plain,
                        shade(red, 1.15),
                        [x, y - 0.12, 0.255],
                        6,
                        &[[0.0, 0.0], [0.03, 0.03], [0.03, 0.1], [0.0, 0.125]],
                    );
                }
            }
        }
    }
}

/// A slab with ice and fish on it, tilted to the street.
pub(crate) fn slab(m: &mut Maker, w: f32, ware: Ware) {
    let marble = tint(0xdfe4e6);
    m.mid(S::Tiles, marble, w, [0.0, 0.66], [0.0, 0.7]);
    m.mid(S::Plain, tint(0xf2f7fa), w, [0.66, 0.05], [0.0, 0.7]);
    fill(
        m,
        ware,
        [-w / 2.0 + 0.06, w / 2.0 - 0.06],
        0.71,
        [0.04, 0.66],
    );
    m.solid(w, [0.0, 0.75], [0.0, 0.7]);
}

/// A low stand behind the window with what the shop is proudest of.
pub(crate) fn display(m: &mut Maker, w: f32, ware: Ware) {
    display_beside(m, w, ware, 0.0);
}

/// A [`display`] with `free` metres in its middle left for something else to stand on, at
/// [`DISPLAY_M`].
pub(crate) fn display_beside(m: &mut Maker, w: f32, ware: Ware, free: f32) {
    let wood = m.style.wood;
    m.mid(S::Wood, wood, w, [0.0, 0.6], [0.0, 0.5]);
    m.mid(S::Cloth, tint(0xe8e2d4), w, [0.6, 0.012], [0.0, 0.5]);
    let sides: &[[f32; 2]] = if free > 0.0 {
        &[[-w / 2.0, -free / 2.0], [free / 2.0, w / 2.0]]
    } else {
        &[[-w / 2.0, w / 2.0]]
    };
    for &[from, to] in sides.iter().filter(|s| s[1] - s[0] > 0.1) {
        m.block(S::Wood, wood, [from, 0.6, 0.0], [to, 0.76, 0.2]);
        let along = [from + 0.05, to - 0.05];
        fill(m, ware, along, DISPLAY_M, [0.24, 0.48]);
        fill(m, ware, along, 0.76, [0.02, 0.19]);
    }
    m.solid(w, [0.0, 0.8], [0.0, 0.5]);
}

/// How high the front of a [`display`] is.
pub(crate) const DISPLAY_M: f32 = 0.612;

/// A stepped stand of `ware`, `w` wide.
pub(crate) fn stand_of(m: &mut Maker, w: f32, ware: Ware) {
    let wood = m.style.wood;
    for (y, z) in [(0.8, 0.0), (0.5, 0.45), (0.2, 0.9)] {
        m.mid(S::Wood, wood, w, [0.0, y], [z, 0.45]);
        fill(
            m,
            ware,
            [-w / 2.0 + 0.02, w / 2.0 - 0.02],
            y,
            [z + 0.01, z + 0.44],
        );
    }
    m.solid(w, [0.0, 1.1], [0.0, 1.35]);
}

/// A row of sacks and barrels on the floor, or crates on a stepped stand.
pub(crate) fn greens(m: &mut Maker, w: f32) {
    let wood = m.style.wood;
    for (k, (y, z)) in [(0.95, 0.0), (0.68, 0.45), (0.4, 0.9)]
        .into_iter()
        .enumerate()
    {
        m.mid(
            S::Wood,
            shade(wood, 0.9 + 0.05 * k as f32),
            w,
            [0.0, y],
            [z, 0.45],
        );
        // Dry goods stood open in sacks before they came in packets.
        let loose = k == 2 && year(m) < YearCe(1955.0);
        fill(
            m,
            if loose { Ware::Sacks } else { Ware::Fruit },
            [-w / 2.0 + 0.02, w / 2.0 - 0.02],
            y,
            [z + 0.01, z + 0.44],
        );
    }
    m.solid(w, [0.0, 1.1], [0.0, 1.35]);
}

/// A tall lit case of cold drinks.
pub(crate) fn cooler(m: &mut Maker) {
    let c = tint(m.dice.pick(&[0xb23a2e, 0x2f5f8a, 0xe8e8e4]));
    m.mid(S::Plain, c, 0.8, [0.0, 0.2], [0.0, 0.6]);
    for x in [-0.4, 0.36] {
        m.block(S::Plain, c, [x, 0.2, 0.0], [x + 0.04, 2.0, 0.6]);
    }
    m.mid(S::Plain, c, 0.8, [1.86, 0.2], [0.0, 0.62]);
    let from = m.out.patches.len();
    m.mid(S::Plain, [0.9, 1.0, 1.1], 0.72, [0.2, 1.66], [0.0, 0.02]);
    m.glow(from);
    for r in 0..4 {
        let y = 0.22 + 0.41 * r as f32;
        m.mid(
            S::Plain,
            tint(0xc8cccf),
            0.72,
            [y - 0.015, 0.012],
            [0.03, 0.5],
        );
        fill(m, Ware::Bottles, [-0.35, 0.35], y, [0.34, 0.5]);
    }
    m.solid(0.8, [0.0, 2.06], [0.0, 0.6]);
}

/// Two rows of shelves back to back, their ends to the street, `long` from front to back.
pub(crate) fn gondola(m: &mut Maker, long: f32) {
    let steel = tint(0xe4e6e6);
    m.block(S::Plain, steel, [-0.02, 0.0, 0.0], [0.02, 1.45, long]);
    m.block(S::Plain, steel, [-0.4, 0.0, 0.0], [0.4, 0.12, long]);
    for r in 0..4 {
        let y = 0.12 + 0.34 * r as f32;
        for s in [-1.0_f32, 1.0] {
            let (a, b) = (s * 0.02, s * 0.38);
            m.block(
                S::Plain,
                steel,
                [a.min(b), y, 0.0],
                [a.max(b), y + 0.02, long],
            );
            let n = (long / 0.15) as i32;
            let mut hue = m.dice.pick(&LABELS);
            for k in 0..n {
                if m.dice.chance(0.25) {
                    hue = m.dice.pick(&LABELS);
                }
                let (z, h) = (0.03 + 0.15 * k as f32, m.dice.between(0.14, 0.25));
                let (a, b) = (s * 0.16, s * 0.34);
                m.block(
                    S::Plain,
                    tint(hue),
                    [a.min(b), y + 0.02, z],
                    [a.max(b), y + 0.02 + h, z + 0.12],
                );
            }
        }
    }
    // A display at the end that faces the street.
    m.block(
        S::Plain,
        tint(m.dice.clone().pick(&LABELS)),
        [-0.4, 1.3, long],
        [0.4, 1.5, long + 0.02],
    );
    m.out
        .solids
        .push([Vec3::new(-0.4, 0.0, 0.0), Vec3::new(0.4, 1.5, long)]);
}

/// A bentwood chair, a plain one, or one of moulded plastic, turned by `turn` about its middle.
fn seat(m: &mut Maker, x: f32, z: f32, back: bool) {
    let c = match year(m) {
        t if t < YearCe(1950.0) => shade(m.style.wood, 0.8),
        _ => tint(
            m.dice
                .clone()
                .pick(&[0xc9502f, 0x2f5f6a, 0xe0b23a, 0x8a6a44]),
        ),
    };
    m.chair(x, z, back, c);
}

/// A small table with a chair before and behind it, laid for whoever comes.
pub(crate) fn table_for_two(m: &mut Maker) {
    let marble = tint(0xe9e6df);
    let top = if year(m) < YearCe(1950.0) {
        marble
    } else {
        shade(m.style.wood, 1.2)
    };
    let iron = tint(0x2c2a28);
    m.turned(
        S::Plain,
        iron,
        [0.0, 0.0, 0.0],
        8,
        &[[0.2, 0.0], [0.04, 0.05], [0.03, 0.7], [0.12, 0.72]],
    );
    let round = [[0.34, 0.0], [0.36, 0.01], [0.36, 0.03], [0.0, 0.035]];
    m.turned(S::Plain, top, [0.0, 0.72, 0.0], 16, &round);
    seat(m, 0.0, -0.82, false);
    seat(m, 0.0, 0.4, true);
    for (x, z) in [(-0.12, -0.14), (0.1, 0.13)] {
        one(m, Ware::Cups, [x, 0.755, z], 0.1, marble);
    }
    let flower = tint(m.dice.pick(&[0xc4342b, 0xe3c23a, 0xe9a9b4]));
    m.turned(
        S::Plain,
        tint(0x3f6a5a),
        [0.12, 0.755, -0.05],
        6,
        &[[0.02, 0.0], [0.03, 0.05], [0.012, 0.1]],
    );
    ball(m, flower, [0.12, 0.86, -0.05], 0.025);
    for (z, way) in [(-0.6, Vec2::Y), (0.6, Vec2::NEG_Y)] {
        let table = Table {
            top: 0.755,
            edge: 0.24,
        };
        m.faces([0.0, z], way, To::Table { seat: 0.47, table });
    }
}

/// A plain long table with a bench along each side, for a tavern.
pub(crate) fn board(m: &mut Maker, w: f32) {
    let wood = m.style.wood;
    m.table(w, 0.7, 0.76, -0.35);
    for z in [-0.72, 0.46] {
        m.legs(wood, w - 0.2, z, 0.26, 0.42, 0.06);
        m.mid(S::Wood, wood, w - 0.1, [0.42, 0.04], [z, 0.26]);
        for x in [-w / 4.0, w / 4.0] {
            let table = Table {
                top: 0.76,
                edge: 0.24,
            };
            let to = To::Table { seat: 0.46, table };
            m.faces([x, z + 0.13], Vec2::Y * -z.signum(), to);
        }
    }
    for k in 0..3 {
        let x = (k as f32 - 1.0) * w * 0.3;
        let pewter = tint(0x8a8c8c);
        m.turned(
            S::Plain,
            pewter,
            [x, 0.765, m.dice.clone().between(-0.15, 0.15)],
            8,
            &[
                [0.045, 0.0],
                [0.04, 0.12],
                [0.034, 0.12],
                [0.03, 0.02],
                [0.0, 0.02],
            ],
        );
    }
}

/// A booth: two padded benches with a table fast between them.
pub(crate) fn booth(m: &mut Maker) {
    let pad = tint(m.dice.pick(&[0xb23a2e, 0x2f6f6a, 0xe0b23a]));
    for (x, back) in [(-0.62, -0.84), (0.4, 0.62)] {
        m.block(S::Plain, pad, [x, 0.1, -0.5], [x + 0.44, 0.45, 0.5]);
        m.block(
            S::Plain,
            shade(pad, 0.9),
            [back, 0.1, -0.5],
            [back + 0.22, 1.05, 0.5],
        );
    }
    m.mid(S::Plain, tint(0xe9e6df), 0.62, [0.72, 0.035], [-0.48, 0.96]);
    m.mid(S::Plain, tint(0x9aa0a4), 0.08, [0.0, 0.72], [-0.04, 0.08]);
    m.turned(
        S::Plain,
        tint(0xb8202a),
        [0.0, 0.755, -0.3],
        6,
        &[[0.025, 0.0], [0.025, 0.12], [0.008, 0.17]],
    );
    m.turned(
        S::Plain,
        tint(0xe3b52a),
        [0.08, 0.755, -0.3],
        6,
        &[[0.025, 0.0], [0.025, 0.12], [0.008, 0.17]],
    );
    for (x, way) in [(-0.44, Vec2::X), (0.45, Vec2::NEG_X)] {
        for z in [-0.24, 0.24] {
            let table = Table {
                top: 0.755,
                edge: 0.13,
            };
            m.faces([x, z], way, To::Table { seat: 0.45, table });
        }
    }
}

/// Stools in a row before a counter `w` wide.
pub(crate) fn stools(m: &mut Maker, w: f32) {
    let n = (w / 0.62) as i32;
    let steel = tint(0xa9aeb2);
    let pad = if year(m) < YearCe(1930.0) {
        shade(m.style.wood, 0.9)
    } else {
        tint(m.dice.pick(&[0xb23a2e, 0x2f6f6a, 0x2a2a2c]))
    };
    for k in 0..n {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * 0.62;
        m.turned(
            S::Plain,
            steel,
            [x, 0.0, 0.0],
            8,
            &[[0.17, 0.0], [0.03, 0.04], [0.03, 0.66]],
        );
        m.turned(
            S::Plain,
            pad,
            [x, 0.66, 0.0],
            12,
            &[[0.12, 0.0], [0.17, 0.02], [0.17, 0.07], [0.0, 0.09]],
        );
        let table = Table {
            top: COUNTER_M,
            edge: 0.38,
        };
        m.faces([x, 0.0], Vec2::NEG_Y, To::Table { seat: 0.74, table });
    }
}

/// Bottles on shelves before a looking glass, the back of a bar `w` wide, over the wall's foot.
pub(crate) fn back_bar(m: &mut Maker, w: f32) {
    let wood = shade(m.style.wood, 0.9);
    m.cabinet(wood, w, [0.0, 0.9], 0.4, (w / 0.6) as u32, 1);
    m.mid(S::Plain, tint(0xaeb9bb), w - 0.1, [0.95, 1.05], [0.0, 0.01]);
    for x in [-w / 2.0, w / 2.0 - 0.1] {
        m.block(S::Wood, wood, [x, 0.9, 0.0], [x + 0.1, 2.15, 0.26]);
    }
    m.mid(S::Wood, wood, w + 0.1, [2.15, 0.14], [0.0, 0.32]);
    for y in [0.9, 1.3, 1.7] {
        m.mid(S::Wood, wood, w - 0.1, [y, 0.03], [0.01, 0.2]);
        fill(
            m,
            Ware::Bottles,
            [-w / 2.0 + 0.14, w / 2.0 - 0.14],
            y + 0.03,
            [0.06, 0.18],
        );
    }
}

/// Pump handles or taps on a bar.
pub(crate) fn taps(m: &mut Maker) {
    let (brass, y) = (tint(0xb8923f), COUNTER_M);
    for k in 0..3 {
        let x = (k as f32 - 1.0) * 0.16;
        m.turned(
            S::Plain,
            brass,
            [x, y, 0.4],
            8,
            &[[0.035, 0.0], [0.025, 0.1], [0.012, 0.14]],
        );
        m.turned(
            S::Wood,
            tint(0x3a2418),
            [x, y + 0.14, 0.4],
            8,
            &[[0.012, 0.0], [0.024, 0.16], [0.018, 0.24], [0.0, 0.26]],
        );
    }
}

/// Casks on their sides on a rack, their heads to the room.
pub(crate) fn casks(m: &mut Maker, w: f32) {
    let wood = tint(0x7a5230);
    let n = (w / 0.62) as i32;
    m.mid(S::Wood, shade(wood, 0.7), w, [0.0, 0.3], [0.0, 0.7]);
    for k in 0..n {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * 0.62;
        cask(m, [x, 0.58, 0.36], 0.28, wood);
    }
    for k in 0..n - 1 {
        let x = (k as f32 - (n - 2) as f32 / 2.0) * 0.62;
        cask(m, [x, 1.07, 0.36], 0.28, shade(wood, 0.92));
    }
    m.solid(w, [0.0, 1.4], [0.0, 0.75]);
}

/// A cask lying along z about `at`.
fn cask(m: &mut Maker, at: [f32; 3], r: f32, c: Tint) {
    const SIDES: usize = 12;
    let ring = |z: f32, r: f32| -> Vec<Vec3> {
        let point = |n: usize| {
            // From x downwards, so that the skin faces out along +z.
            let a = n as f32 / SIDES as f32 * TAU;
            Vec3::new(at[0] + a.cos() * r, at[1] + a.sin() * r, at[2] + z)
        };
        (0..SIDES).map(point).collect()
    };
    let bands = [
        (-0.34, 0.85),
        (-0.12, 1.0),
        (0.12, 1.0),
        (0.34, 0.85),
        (0.32, 0.8),
        (0.32, 0.0),
    ];
    for (k, pair) in bands.windows(2).enumerate() {
        let hoop = if k == 3 { tint(0x3a3634) } else { c };
        let rings = [
            ring(pair[0].0, r * pair[0].1),
            ring(pair[1].0, r * pair[1].1),
        ];
        skin(S::Wood, hoop, &rings, &mut m.out.patches);
    }
    m.turned(
        S::Plain,
        tint(0xb8923f),
        [at[0], at[1] - 0.2, at[2] + 0.38],
        6,
        &[[0.02, 0.0], [0.02, 0.08], [0.0, 0.1]],
    );
}

/// A machine for coffee, or an urn for tea before there were such.
pub(crate) fn urn(m: &mut Maker) {
    let (y, brass, steel) = (COUNTER_M, tint(0xb8923f), tint(0xc3c8cb));
    if year(m) < YearCe(1948.0) {
        m.turned(
            S::Plain,
            brass,
            [0.0, y, 0.3],
            12,
            &[
                [0.12, 0.0],
                [0.06, 0.05],
                [0.14, 0.16],
                [0.17, 0.4],
                [0.12, 0.5],
                [0.06, 0.54],
                [0.08, 0.6],
                [0.0, 0.64],
            ],
        );
        m.mid(S::Plain, brass, 0.03, [y + 0.14, 0.03], [0.44, 0.1]);
        return;
    }
    m.mid(S::Plain, steel, 0.76, [y, 0.1], [0.06, 0.46]);
    m.mid(S::Plain, steel, 0.76, [y + 0.28, 0.2], [0.06, 0.42]);
    m.mid(S::Plain, tint(0x2a2a2c), 0.7, [y + 0.1, 0.18], [0.06, 0.18]);
    for x in [-0.2, 0.2] {
        m.block(
            S::Plain,
            tint(0x1c1c1e),
            [x - 0.02, y + 0.22, 0.38],
            [x + 0.02, y + 0.26, 0.56],
        );
        m.turned(
            S::Plain,
            steel,
            [x, y + 0.2, 0.34],
            8,
            &[[0.03, 0.0], [0.04, 0.08]],
        );
    }
    fill(m, Ware::Cups, [-0.34, 0.34], y + 0.48, [0.1, 0.4]);
}

/// Cakes under a glass's rim, on a counter's top.
pub(crate) fn cakes(m: &mut Maker, w: f32) {
    fill(m, Ware::Cakes, [-w / 2.0, w / 2.0], COUNTER_M, [0.1, 0.5]);
}

/// What the food is cooked on at the back of an eating house.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Cooking {
    /// Woks and baskets of steam.
    Steam,
    /// A domed oven with its fire.
    Oven,
    /// Meat turning on upright spits.
    Spit,
    /// Large pots, and a clay oven.
    Pots,
    /// Fish on rice, behind the counter's edge.
    Raw,
    /// A flat iron and fryers.
    Griddle,
}

/// The cooking counter, `w` wide.
pub(crate) fn kitchen(m: &mut Maker, how: Cooking, w: f32) {
    let steel = if year(m) < YearCe(1950.0) {
        tint(0x55504a)
    } else {
        tint(0xb4babd)
    };
    m.mid(S::Plain, steel, w, [0.0, 0.9], [0.0, 0.62]);
    m.mid(S::Plain, shade(steel, 1.15), w, [0.9, 0.03], [0.0, 0.64]);
    m.solid(w, [0.0, 0.95], [0.0, 0.64]);
    let cooks = (w / 1.1) as i32;
    for k in 0..cooks {
        let x = (k as f32 - (cooks - 1) as f32 / 2.0) * w / cooks as f32;
        m.faces(
            [x, 0.97],
            Vec2::NEG_Y,
            To::Stove(Vec3::new(0.62, 1.12, 0.0)),
        );
    }
    let y = 0.93;
    let spots = |n: i32| (0..n).map(move |k| (k as f32 - (n - 1) as f32 / 2.0) * w / n as f32);
    match how {
        Cooking::Steam => {
            let cane = tint(0xc9a15f);
            for x in spots((w / 0.55) as i32) {
                for k in 0..m.dice.pick(&[2, 3, 4]) {
                    let y = y + 0.11 * k as f32;
                    m.turned(
                        S::Matting,
                        shade(cane, 1.0 - 0.05 * k as f32),
                        [x, y, 0.32],
                        14,
                        &[
                            [0.19, 0.0],
                            [0.19, 0.09],
                            [0.2, 0.09],
                            [0.2, 0.11],
                            [0.0, 0.115],
                        ],
                    );
                }
            }
        }
        Cooking::Oven => {
            let clay = tint(m.dice.pick(&[0xb85c38, 0xe2d6c2, 0x8a8d8c]));
            let from = m.out.patches.len();
            m.turned(
                S::Brick,
                clay,
                [0.0, y, 0.1],
                16,
                &[
                    [0.72, 0.0],
                    [0.7, 0.3],
                    [0.5, 0.65],
                    [0.2, 0.82],
                    [0.0, 0.85],
                ],
            );
            // Half of the dome is built into the wall.
            for at in m.out.patches[from..].iter_mut().flat_map(|p| &mut p.at) {
                at.z = at.z.max(0.0);
            }
            m.mid(S::Plain, tint(0x1a1310), 0.5, [y + 0.06, 0.26], [0.72, 0.1]);
            m.fire([0.0, y + 0.06, 0.8], 0.12);
            m.light([0.0, y + 0.3, 1.2], FLAME, 0.5);
        }
        Cooking::Spit => {
            for x in spots(2) {
                m.block(
                    S::Plain,
                    steel,
                    [x - 0.22, y, 0.02],
                    [x + 0.22, y + 0.85, 0.08],
                );
                let from = m.out.patches.len();
                m.block(
                    S::Plain,
                    [2.2, 0.6, 0.15],
                    [x - 0.16, y + 0.12, 0.08],
                    [x + 0.16, y + 0.72, 0.085],
                );
                m.glow(from);
                let meat = tint(0x9a5a34);
                m.turned(
                    S::Earth,
                    meat,
                    [x, y + 0.08, 0.32],
                    10,
                    &[
                        [0.08, 0.0],
                        [0.11, 0.05],
                        [0.17, 0.5],
                        [0.15, 0.62],
                        [0.0, 0.66],
                    ],
                );
                m.turned(
                    S::Plain,
                    steel,
                    [x, y, 0.32],
                    6,
                    &[[0.02, 0.0], [0.02, 0.85], [0.0, 0.86]],
                );
            }
            m.light([0.0, y + 0.4, 0.9], FLAME, 0.35);
        }
        Cooking::Pots => {
            for (k, x) in spots((w / 0.5) as i32).enumerate() {
                let c = if k % 2 == 0 {
                    tint(0xb87a3c)
                } else {
                    tint(0x9aa0a4)
                };
                let sauce = tint(m.dice.pick(&[0xc9761e, 0x9a3a16, 0x5f7a2c, 0xd9a93c]));
                m.turned(
                    S::Plain,
                    c,
                    [x, y, 0.32],
                    12,
                    &[
                        [0.13, 0.0],
                        [0.19, 0.1],
                        [0.17, 0.22],
                        [0.2, 0.24],
                        [0.17, 0.22],
                    ],
                );
                m.turned(
                    S::Plain,
                    sauce,
                    [x, y + 0.19, 0.32],
                    12,
                    &[[0.175, 0.0], [0.0, 0.01]],
                );
            }
        }
        Cooking::Raw => {
            m.mid(S::Wood, tint(0xd6b98a), w, [y, 0.12], [0.36, 0.28]);
            let n = (w / 0.13) as i32;
            for x in spots(n) {
                let c = tint(m.dice.pick(&[0xe2683c, 0xc43c34, 0xf0b9a4, 0xe8c34a]));
                let at = Vec3::new(x, y + 0.15, 0.5);
                m.block(
                    S::Plain,
                    tint(0xf6f3ea),
                    [x - 0.03, y + 0.12, 0.44],
                    [x + 0.03, y + 0.15, 0.56],
                );
                m.block(
                    S::Plain,
                    c,
                    [x - 0.035, at.y, 0.43],
                    [x + 0.035, at.y + 0.015, 0.57],
                );
            }
        }
        Cooking::Griddle => {
            m.mid(S::Plain, tint(0x2a2a2c), w * 0.6, [y, 0.03], [0.06, 0.5]);
            for x in spots(7).filter(|x| x.abs() < w * 0.27) {
                m.turned(
                    S::Plain,
                    tint(0x5a3320),
                    [x, y + 0.03, 0.32],
                    8,
                    &[[0.055, 0.0], [0.055, 0.02], [0.0, 0.02]],
                );
            }
            m.mid(
                S::Plain,
                shade(steel, 0.9),
                w * 0.9,
                [1.95, 0.3],
                [0.0, 0.6],
            );
        }
    }
}

/// What there is to eat, over the counter: written in chalk, or since 1950 lit from behind.
pub(crate) fn menu(m: &mut Maker, w: f32) {
    let lit = year(m) >= YearCe(1950.0) && m.dice.chance(0.75);
    let (y, h) = (1.98, 0.5);
    m.mid(
        S::Wood,
        shade(m.style.wood, 0.8),
        w + 0.06,
        [y - 0.03, h + 0.06],
        [0.0, 0.05],
    );
    let from = m.out.patches.len();
    let face = if lit {
        [1.5, 1.45, 1.25]
    } else {
        tint(0x23302a)
    };
    m.mid(S::Plain, face, w, [y, h], [0.05, 0.006]);
    let boards = (w / 0.62).max(1.0) as i32;
    for b in 0..boards {
        let x = -w / 2.0 + 0.04 + b as f32 * w / boards as f32;
        let wide = w / boards as f32 - 0.08;
        if lit {
            // A picture of the dish over its price.
            let c = tint(m.dice.pick(&[0xc9502f, 0x8a4a28, 0xd9a93c, 0x6f9a3c]));
            m.block(S::Plain, c, [x, y + 0.2, 0.056], [x + wide, y + 0.46, 0.06]);
        }
        let ink = if lit { tint(0x3a2a24) } else { tint(0xd8d8cc) };
        for r in 0..if lit { 2 } else { 6 } {
            let y = y + 0.05 + 0.07 * r as f32;
            let long = wide * m.dice.between(0.45, 0.75);
            m.block(S::Plain, ink, [x, y, 0.056], [x + long, y + 0.018, 0.058]);
            m.block(
                S::Plain,
                ink,
                [x + wide - 0.08, y, 0.056],
                [x + wide, y + 0.018, 0.058],
            );
        }
    }
    if lit {
        m.glow(from);
        m.light([0.0, y + 0.2, 0.5], SOFT_WHITE, 0.4);
    }
}

/// A globe of gas or of electric light, or, since 1955, a pair of tubes, under the ceiling.
pub(crate) fn shop_lamp(m: &mut Maker, tubes: bool) {
    if year(m) < YearCe(1815.0) {
        crafts::hung_lamp(m, 0.3);
        return;
    }
    let from = m.out.patches.len();
    if tubes {
        m.mid(S::Plain, [1.9, 2.0, 2.0], 1.2, [-0.09, 0.04], [-0.06, 0.12]);
        m.glow(from);
        m.mid(S::Plain, tint(0xd9dcdc), 1.26, [-0.05, 0.05], [-0.1, 0.2]);
        m.light([0.0, -0.2, 0.0], [0.95, 1.0, 1.0], 1.3);
        return;
    }
    m.turned(
        S::Plain,
        [2.0, 1.65, 1.15],
        [0.0, -0.62, 0.0],
        12,
        &[
            [0.0, 0.0],
            [0.1, 0.03],
            [0.14, 0.11],
            [0.1, 0.2],
            [0.04, 0.22],
        ],
    );
    m.glow(from);
    m.turned(
        S::Plain,
        tint(0x8a6d34),
        [0.0, -0.4, 0.0],
        6,
        &[[0.05, 0.0], [0.012, 0.03], [0.012, 0.4]],
    );
    m.light([0.0, -0.7, 0.0], SOFT_WHITE, 1.1);
}

/// A clock on the wall.
pub(crate) fn clock(m: &mut Maker) {
    m.mid(
        S::Wood,
        shade(m.style.wood, 0.7),
        0.36,
        [-0.18, 0.36],
        [0.0, 0.05],
    );
    m.mid(S::Plain, tint(0xf2eee2), 0.3, [-0.15, 0.3], [0.05, 0.004]);
    let ink = tint(0x1c1a18);
    m.block(S::Plain, ink, [-0.006, 0.0, 0.055], [0.006, 0.12, 0.058]);
    m.block(S::Plain, ink, [0.0, -0.006, 0.055], [0.08, 0.006, 0.058]);
}

/// A framed picture on the wall, its middle at the height it is hung at: a bill, a landscape or a
/// looking glass.
pub(crate) fn picture(m: &mut Maker) {
    let (w, h) = (m.dice.between(0.45, 0.8), m.dice.between(0.45, 0.7));
    let frame = tint(m.dice.pick(&[0x3a2416, 0xb08a3c, 0x1c1b1a, 0x7a4a26]));
    m.mid(
        S::Wood,
        frame,
        w + 0.08,
        [-h / 2.0 - 0.04, h + 0.08],
        [0.0, 0.03],
    );
    let part = |m: &mut Maker, c: u32, wide: f32, [lo, high]: [f32; 2], z: f32| {
        m.mid(
            S::Plain,
            tint(c),
            w * wide,
            [h * (lo - 0.5), h * high],
            [z, 0.001],
        );
    };
    if m.dice.chance(0.5) {
        let ground = m.dice.pick(&[0x4f7d3a, 0x8a7a3a, 0x3a5f7a]);
        let sky = m.dice.pick(&[0xa9c8dc, 0xe6c89a, 0xcfd6d2]);
        part(m, sky, 1.0, [0.0, 1.0], 0.03);
        part(m, 0x7f8f9a, 0.7, [0.3, 0.3], 0.031);
        part(m, ground, 1.0, [0.0, 0.38], 0.032);
        part(m, 0xe8dcc0, 0.16, [0.3, 0.2], 0.033);
    } else {
        let paper = m.dice.pick(&[0xf0e4c4, 0xb23a2e, 0x2f5f6a, 0xe3b53a]);
        let ink = if paper == 0xf0e4c4 {
            0x7c2f28
        } else {
            0xf6ecd2
        };
        part(m, paper, 1.0, [0.0, 1.0], 0.03);
        part(m, ink, 0.76, [0.74, 0.14], 0.031);
        part(m, ink, 0.4, [0.28, 0.36], 0.031);
        part(m, ink, 0.6, [0.1, 0.07], 0.031);
    }
}
