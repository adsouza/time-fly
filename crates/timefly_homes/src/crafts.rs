//! What the workshops and the market stalls of before 1840 hold: pots, cauldrons, candles and
//! scrolls, and the tools they were made with. Each stands as the shops' goods do
//! ([`crate::goods`]).

use bevy_math::Vec3;
use timefly_core::deep_time::YearCe;

use crate::goods::{Ware, ball, fill};
use crate::patch::{Surface as S, mix, shade, skin, tint};
use crate::people::To;
use crate::services::{bar, disc, hoop};
use crate::stock::{FLAME, Maker};

/// How wide (m) one of `ware` stands.
pub(crate) fn wide(ware: Ware) -> f32 {
    match ware {
        Ware::Candles => 0.26,
        Ware::Scrolls => 0.24,
        Ware::Kettles | Ware::Heaps => 0.32,
        _ => 0.24,
    }
}

/// One of `ware` on `foot`.
pub(crate) fn one(m: &mut Maker, ware: Ware, foot: [f32; 3], deep: f32) {
    match ware {
        Ware::Candles => candles(m, foot),
        Ware::Scrolls => scrolls(m, foot, deep),
        Ware::Kettles => kettle(m, foot),
        Ware::Heaps => heap(m, foot),
        _ => pot(m, foot),
    }
}

/// A bundle of candles lying, their ends to the front.
fn candles(m: &mut Maker, [x, y, z]: [f32; 3]) {
    let wax = tint(m.dice.pick(&[0xe9dfc0, 0xd8c48a, 0xf0ead8]));
    for (dx, up) in [
        (-0.055, 0),
        (0.0, 0),
        (0.055, 0),
        (-0.028, 1),
        (0.028, 1),
        (0.0, 2),
    ] {
        let at = [x + dx, y + 0.026 + 0.046 * up as f32];
        let c = shade(wax, m.dice.between(0.88, 1.05));
        bar(
            m,
            c,
            [[at[0], at[1], z - 0.1], [at[0], at[1], z + 0.1]],
            [0.026, 0.022],
        );
    }
}

/// Rolls of papyrus or paper in a heap, their ends to the front.
fn scrolls(m: &mut Maker, [x, y, z]: [f32; 3], deep: f32) {
    let d = (deep / 2.0).min(0.14);
    for (dx, up) in [
        (-0.066, 0),
        (0.0, 0),
        (0.066, 0),
        (-0.033, 1),
        (0.033, 1),
        (0.0, 2),
    ] {
        let c = shade(tint(0xdcc99a), m.dice.between(0.85, 1.08));
        let at = [x + dx, y + 0.032 + 0.056 * up as f32];
        bar(
            m,
            c,
            [[at[0], at[1], z - d], [at[0], at[1], z + d]],
            [0.031; 2],
        );
        let knob = tint(0x5a3a20);
        m.block(
            S::Plain,
            knob,
            [at[0] - 0.008, at[1] - 0.008, z + d],
            [at[0] + 0.008, at[1] + 0.008, z + d + 0.022],
        );
    }
}

/// A cauldron, a ewer or a dish on its edge, of copper or bronze.
fn kettle(m: &mut Maker, [x, y, z]: [f32; 3]) {
    let c = tint(m.dice.pick(&[0xb8703a, 0xa8803c, 0xc08a4a, 0x8a5a34]));
    match m.dice.pick(&[0, 1, 2]) {
        0 => {
            let shape = [
                [0.05, 0.0],
                [0.12, 0.05],
                [0.135, 0.13],
                [0.11, 0.19],
                [0.125, 0.2],
                [0.1, 0.19],
                [0.0, 0.08],
            ];
            m.turned(S::Plain, c, [x, y, z], 12, &shape);
            for s in [-1.0, 1.0] {
                let grip = [[x + 0.105 * s, y + 0.18, z], [x + 0.145 * s, y + 0.23, z]];
                bar(m, shade(c, 0.8), grip, [0.01; 2]);
            }
        }
        1 => {
            let shape = [
                [0.05, 0.0],
                [0.03, 0.03],
                [0.085, 0.1],
                [0.075, 0.17],
                [0.025, 0.23],
                [0.04, 0.29],
                [0.0, 0.29],
            ];
            m.turned(S::Plain, c, [x, y, z], 10, &shape);
            let spout = [[x + 0.07, y + 0.12, z], [x + 0.14, y + 0.24, z]];
            bar(m, c, spout, [0.016, 0.009]);
        }
        _ => {
            disc(m, shade(c, 1.25), [x, y + 0.13, z], 0.13);
            disc(m, c, [x, y + 0.13, z + 0.003], 0.115);
            disc(m, shade(c, 0.7), [x, y + 0.13, z + 0.006], 0.045);
        }
    }
}

/// A flat basket heaped with spice, grain, beans or dried fruit.
fn heap(m: &mut Maker, [x, y, z]: [f32; 3]) {
    let straw = shade(tint(0xb08a50), m.dice.between(0.8, 1.15));
    let rim = [[0.1, 0.0], [0.145, 0.07], [0.13, 0.07], [0.0, 0.05]];
    m.turned(S::Matting, straw, [x, y, z], 10, &rim);
    let c = tint(m.dice.pick(&[
        0xc9862c, 0xa8391f, 0x7a4a22, 0xd9c98a, 0x5a3a20, 0xc9b06a, 0x7a7a3a, 0x3a2418,
    ]));
    let cone = [[0.13, 0.0], [0.075, 0.06], [0.0, 0.1]];
    m.turned(S::Plain, c, [x, y + 0.058, z], 10, &cone);
}

/// A jug, a jar or a bowl, glazed or bare.
fn pot(m: &mut Maker, [x, y, z]: [f32; 3]) {
    let glaze = m.dice.pick(&[0x3a5a7a, 0x5a7a4a, 0xd8ccb0, 0x7a4a2a]);
    let c = mix(m.style.pot, tint(glaze), m.dice.between(0.0, 0.6));
    match m.dice.pick(&[0, 1, 2]) {
        0 => {
            for k in 0..3 {
                m.bowl([x, y + 0.035 * k as f32, z], 0.1, shade(c, 1.1));
            }
        }
        1 => {
            let shape = [
                [0.045, 0.0],
                [0.095, 0.1],
                [0.085, 0.17],
                [0.04, 0.22],
                [0.05, 0.27],
                [0.04, 0.27],
                [0.0, 0.2],
            ];
            m.turned(S::Plain, c, [x, y, z], 10, &shape);
            let grip = [[x + 0.045, y + 0.245, z], [x + 0.1, y + 0.13, z]];
            bar(m, c, grip, [0.01, 0.01]);
        }
        _ => {
            let shape = [
                [0.055, 0.0],
                [0.1, 0.07],
                [0.09, 0.15],
                [0.06, 0.17],
                [0.07, 0.19],
                [0.0, 0.2],
            ];
            m.turned(S::Plain, c, [x, y, z], 10, &shape);
        }
    }
}

/// Two-handled jars leaning in a rack, `w` wide, in one row before another.
pub(crate) fn amphorae(m: &mut Maker, w: f32) {
    let wood = m.style.wood;
    for (z, y) in [(0.08, 0.72), (0.5, 0.46)] {
        m.mid(S::Wood, wood, w, [y, 0.05], [z, 0.04]);
        for x in [-w / 2.0, w / 2.0 - 0.06] {
            m.block(S::Wood, wood, [x, 0.0, z], [x + 0.06, y, z + 0.04]);
        }
    }
    let n = (w / 0.36) as i32;
    for (row, z) in [0.25, 0.62].into_iter().enumerate() {
        for k in 0..n - row as i32 {
            let x = (k as f32 - (n - 1 - row as i32) as f32 / 2.0) * 0.36;
            let clay = mix(m.style.pot, tint(0xc98a5a), 0.5);
            let c = shade(clay, m.dice.between(0.85, 1.12));
            let shape = [
                [0.02, 0.0],
                [0.09, 0.14],
                [0.15, 0.42],
                [0.14, 0.58],
                [0.05, 0.7],
                [0.045, 0.84],
                [0.06, 0.88],
                [0.0, 0.87],
            ];
            m.turned(S::Plain, c, [x, 0.0, z], 10, &shape);
            for s in [-1.0, 1.0] {
                let (a, b) = ([x + s * 0.05, 0.83, z], [x + s * 0.12, 0.76, z]);
                bar(m, c, [a, b], [0.014; 2]);
                bar(m, c, [b, [x + s * 0.12, 0.62, z]], [0.014; 2]);
            }
        }
    }
    m.solid(w, [0.0, 0.9], [0.05, 0.78]);
}

/// A forge under its hood with a fire of coals, and the anvil on its block before it.
pub(crate) fn forge(m: &mut Maker) {
    let (stone, iron) = (tint(0x857a6c), tint(0x2c2d31));
    m.mid(S::Brick, stone, 1.3, [0.0, 0.72], [0.0, 0.75]);
    m.mid(S::Plain, tint(0x1a1614), 0.9, [0.72, 0.02], [0.12, 0.55]);
    m.mid(S::Brick, shade(stone, 0.7), 1.3, [0.72, 1.0], [0.0, 0.08]);
    // The hood draws in to its flue.
    let ring = |w: f32, d: f32, y: f32| {
        [
            Vec3::new(w, y, 0.0),
            Vec3::new(w, y, d),
            Vec3::new(-w, y, d),
            Vec3::new(-w, y, 0.0),
        ]
        .to_vec()
    };
    let hood = [ring(0.65, 0.7, 1.5), ring(0.24, 0.3, 2.0)];
    skin(S::Plaster, shade(stone, 0.8), &hood, &mut m.out.patches);
    m.fire([0.0, 0.73, 0.38], 0.2);
    m.light([0.0, 1.0, 0.8], FLAME, 0.9);
    // Tongs and hammers lean on its front.
    for (k, x) in [-0.5_f32, -0.42, 0.44].into_iter().enumerate() {
        let c = if k == 1 { m.style.wood } else { iron };
        bar(m, c, [[x, 0.0, 0.86], [x, 0.78, 0.77]], [0.012; 2]);
    }
    m.solid(1.3, [0.0, 1.0], [0.0, 0.78]);
}

/// An anvil on a block of oak.
pub(crate) fn anvil(m: &mut Maker) {
    let iron = tint(0x3a3c42);
    let oak = shade(m.style.wood, 0.9);
    let block = [[0.24, 0.0], [0.22, 0.5], [0.0, 0.5]];
    m.turned(S::Wood, oak, [0.0, 0.0, 0.0], 10, &block);
    m.mid(S::Plain, iron, 0.28, [0.5, 0.05], [-0.11, 0.22]);
    m.mid(S::Plain, iron, 0.16, [0.55, 0.11], [-0.05, 0.1]);
    m.mid(S::Plain, shade(iron, 1.3), 0.36, [0.66, 0.1], [-0.07, 0.14]);
    let horn = [[0.18, 0.71, 0.0], [0.4, 0.74, 0.0]];
    bar(m, shade(iron, 1.3), horn, [0.06, 0.008]);
    m.solid(0.5, [0.0, 0.8], [-0.24, 0.24]);
    let to = To::Strike {
        at: Vec3::new(0.44, 0.76, 0.0),
        anvil: true,
    };
    m.perch([0.02, -0.44], to);
}

/// A round of a trunk to chop meat on.
pub(crate) fn chopping_block(m: &mut Maker) {
    let wood = tint(0xa07a4e);
    let trunk = [[0.31, 0.0], [0.31, 0.74], [0.0, 0.74]];
    m.turned(S::Wood, wood, [0.0, 0.0, 0.33], 14, &trunk);
    let to = To::Strike {
        at: Vec3::new(0.46, 0.75, 0.0),
        anvil: false,
    };
    m.perch([0.0, -0.16], to);
    m.solid(0.62, [0.0, 0.8], [0.02, 0.64]);
}

/// A potter's wheel with a jar half thrown, and the bench beside it.
pub(crate) fn potters_wheel(m: &mut Maker) {
    let (wood, clay) = (m.style.wood, tint(0x9a7258));
    let fly = [[0.4, 0.0], [0.4, 0.07], [0.0, 0.07]];
    m.turned(S::Wood, wood, [0.0, 0.06, 0.0], 14, &fly);
    let axle = [[0.035, 0.0], [0.035, 0.52]];
    m.turned(S::Wood, wood, [0.0, 0.06, 0.0], 6, &axle);
    let head = [[0.19, 0.0], [0.19, 0.035], [0.0, 0.035]];
    m.turned(S::Wood, shade(wood, 1.2), [0.0, 0.58, 0.0], 12, &head);
    let jar = [
        [0.1, 0.0],
        [0.13, 0.1],
        [0.1, 0.22],
        [0.115, 0.26],
        [0.09, 0.25],
        [0.0, 0.05],
    ];
    m.turned(S::Plain, clay, [0.0, 0.615, 0.0], 12, &jar);
    // Lumps of clay on the bench behind.
    m.block(S::Wood, wood, [-0.5, 0.4, -0.72], [0.5, 0.46, -0.44]);
    for x in [-0.46, 0.4] {
        m.block(S::Wood, wood, [x, 0.0, -0.68], [x + 0.06, 0.4, -0.5]);
    }
    let to = To::Wheel {
        seat: 0.46,
        at: Vec3::new(0.56, 0.615, 0.0),
    };
    m.perch([0.0, -0.56], to);
    for x in [-0.4, -0.3, 0.4] {
        ball(m, shade(clay, 0.9), [x, 0.46, -0.58], 0.09);
    }
    m.solid(0.8, [0.0, 0.9], [-0.4, 0.4]);
    m.solid(1.0, [0.0, 0.62], [-0.72, -0.44]);
}

/// Candles hung by their wicks from rods, over the vat they are dipped in.
pub(crate) fn dipping_frame(m: &mut Maker, w: f32) {
    let (wood, wax) = (m.style.wood, tint(0xe6d9b2));
    for x in [-w / 2.0, w / 2.0 - 0.06] {
        m.block(S::Wood, wood, [x, 0.0, 0.0], [x + 0.06, 1.62, 0.06]);
        m.block(S::Wood, wood, [x, 0.0, 0.5], [x + 0.06, 1.62, 0.56]);
        m.block(S::Wood, wood, [x, 1.56, 0.06], [x + 0.06, 1.62, 0.5]);
    }
    let n = ((w - 0.2) / 0.07) as i32;
    for z in [0.08, 0.28, 0.48] {
        m.mid(
            S::Wood,
            shade(wood, 1.2),
            w,
            [1.62, 0.025],
            [z - 0.012, 0.025],
        );
        for k in 0..n {
            let x = (k as f32 - (n - 1) as f32 / 2.0) * 0.07;
            let c = shade(wax, m.dice.between(0.9, 1.06));
            let stick = [[0.0, 0.0], [0.015, 0.02], [0.011, 0.26], [0.0, 0.3]];
            m.turned(S::Plain, c, [x, 1.32, z], 5, &stick);
        }
    }
    let vat = [[0.24, 0.0], [0.27, 0.5], [0.24, 0.5], [0.0, 0.44]];
    m.turned(S::Plain, tint(0x5a4a3a), [0.0, 0.0, 0.28], 12, &vat);
    let top = [[0.235, 0.0], [0.0, 0.002]];
    m.turned(S::Plain, wax, [0.0, 0.46, 0.28], 12, &top);
    m.solid(w, [1.3, 1.65], [0.0, 0.56]);
    m.solid(0.55, [0.0, 0.5], [0.0, 0.55]);
}

/// A masonry bench with jars of hot food sunk in its top, `w` wide, and the fire under its end.
pub(crate) fn sunk_jars(m: &mut Maker, w: f32) {
    let stone = m.style.wall.1;
    let marble = tint(0xcfc4b0);
    m.mid(S::Plaster, shade(stone, 0.9), w, [0.0, 0.84], [0.0, 0.6]);
    m.mid(S::Tiles, marble, w + 0.06, [0.84, 0.05], [-0.02, 0.66]);
    let n = (w / 0.5).floor().max(1.0) as i32;
    for k in 0..n {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * 0.5;
        let rim = [[0.19, 0.0], [0.19, 0.035], [0.145, 0.035], [0.13, 0.01]];
        m.turned(S::Plain, m.style.pot, [x, 0.89, 0.3], 12, &rim);
        let food = tint(m.dice.pick(&[0x8a5a2a, 0xa8742c, 0x6a4a2a, 0x7a7a3a]));
        let stew = [[0.14, 0.0], [0.06, 0.012], [0.0, 0.014]];
        m.turned(S::Plain, food, [x, 0.9, 0.3], 12, &stew);
    }
    m.mid(S::Plain, tint(0x14100e), 0.4, [0.08, 0.36], [0.6, 0.004]);
    m.fire([0.0, 0.08, 0.66], 0.13);
    m.light([0.0, 0.5, 1.0], FLAME, 0.5);
    m.solid(w, [0.0, 0.95], [0.0, 0.64]);
}

/// A hand press: two posts with a beam, the screw between them, and a sheet on the bed.
pub(crate) fn press(m: &mut Maker) {
    let (oak, iron) = (tint(0x5a3c22), tint(0x4a4a4e));
    for x in [-0.42, 0.3] {
        m.block(S::Wood, oak, [x, 0.0, 0.2], [x + 0.12, 1.85, 0.36]);
        m.block(S::Wood, oak, [x, 0.0, 0.0], [x + 0.12, 0.12, 0.7]);
    }
    m.mid(S::Wood, oak, 1.0, [1.66, 0.2], [0.17, 0.22]);
    m.mid(S::Wood, oak, 0.62, [1.24, 0.12], [0.2, 0.16]);
    let screw = [[0.04, 0.0], [0.04, 0.62], [0.0, 0.62]];
    m.turned(S::Plain, iron, [0.0, 1.04, 0.28], 8, &screw);
    let lever = [[0.0, 1.16, 0.28], [0.55, 1.18, 0.62]];
    bar(m, iron, lever, [0.016, 0.022]);
    m.mid(S::Wood, shade(oak, 1.2), 0.5, [0.96, 0.08], [0.08, 0.4]);
    m.mid(S::Wood, oak, 0.6, [0.72, 0.1], [0.0, 1.2]);
    for z in [0.04, 1.08] {
        m.mid(S::Wood, oak, 0.5, [0.0, 0.72], [z, 0.08]);
    }
    m.mid(S::Plain, tint(0xeee4c8), 0.42, [0.82, 0.004], [0.62, 0.5]);
    for k in 0..7 {
        let z = 0.67 + 0.06 * k as f32;
        m.mid(S::Plain, tint(0x3a342c), 0.32, [0.824, 0.001], [z, 0.02]);
    }
    m.solid(1.0, [0.0, 1.9], [0.14, 0.42]);
    m.solid(0.62, [0.0, 0.84], [0.0, 1.2]);
}

/// Sheets hung to dry on lines across the room, `w` long, under the ceiling.
pub(crate) fn drying_sheets(m: &mut Maker, w: f32) {
    let paper = tint(0xeee4c8);
    m.mid(S::Plain, tint(0x6a5a44), w, [0.0, 0.008], [0.0, 0.008]);
    let n = (w / 0.36) as i32;
    for k in 0..n {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * 0.36;
        let y = -0.32 - m.dice.between(0.0, 0.03);
        m.block(
            S::Plain,
            paper,
            [x - 0.14, y, 0.002],
            [x + 0.14, 0.012, 0.006],
        );
        for r in 0..6 {
            let y = -0.06 - 0.04 * r as f32;
            for z in [0.0012, 0.0062] {
                m.block(
                    S::Plain,
                    tint(0x4a4438),
                    [x - 0.1, y, z],
                    [x + 0.1, y + 0.014, z + 0.0006],
                );
            }
        }
    }
}

/// Casks and buckets standing about, a cart's wheel against the wall, and a shaving horse.
pub(crate) fn cooperage(m: &mut Maker, w: f32) {
    let wood = shade(m.style.wood, 1.15);
    let n = (w / 0.72).floor().max(1.0) as i32;
    for k in 0..n {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * 0.72;
        let grown = m.dice.between(0.8, 1.0);
        let high = if m.dice.chance(0.45) { 2 } else { 1 };
        for up in 0..high {
            let g = grown * (1.0 - 0.18 * up as f32);
            let y = 0.92 * grown * up as f32;
            let staves = [
                [0.25 * g, 0.0],
                [0.32 * g, 0.44 * g],
                [0.25 * g, 0.9 * g],
                [0.23 * g, 0.9 * g],
                [0.0, 0.86 * g],
            ];
            let c = shade(wood, m.dice.between(0.85, 1.1));
            m.turned(S::Boards, c, [x, y, 0.36], 12, &staves);
            for at in [0.12, 0.7] {
                let band = [[0.285 * g, 0.0], [0.295 * g, 0.045 * g]];
                m.turned(S::Plain, tint(0x3b3a3a), [x, y + at * g, 0.36], 12, &band);
            }
        }
    }
    m.solid(w, [0.0, 1.0], [0.04, 0.68]);
}

/// A cart's wheel, leaning on the wall behind it.
pub(crate) fn cart_wheel(m: &mut Maker) {
    let wood = m.style.wood;
    let (r, y, z) = (0.55, 0.57, 0.09);
    hoop(m, tint(0x3a3634), [0.0, y, z], r, 0.018);
    hoop(m, wood, [0.0, y, z], r - 0.045, 0.034);
    for k in 0..10 {
        let a = bevy_math::Vec2::from_angle(k as f32 / 10.0 * std::f32::consts::TAU);
        let ends = [
            [a.x * 0.06, y + a.y * 0.06, z],
            [a.x * (r - 0.05), y + a.y * (r - 0.05), z],
        ];
        bar(m, shade(wood, 1.1), ends, [0.022, 0.018]);
    }
    let hub = [[0.0, y, z - 0.06], [0.0, y, z + 0.09]];
    bar(m, shade(wood, 0.8), hub, [0.09, 0.07]);
    disc(m, shade(wood, 0.6), [0.0, y, z + 0.091], 0.07);
}

/// A changer's table: a cloth, heaps of coin and a strongbox.
pub(crate) fn money_table(m: &mut Maker, w: f32) {
    m.table(w, 0.6, 0.78, 0.0);
    let cloth = m.style.cloth[0];
    m.mid(S::Cloth, cloth, w - 0.1, [0.78, 0.008], [0.04, 0.52]);
    for k in 0..((w / 0.13) as i32) {
        let x = -w / 2.0 + 0.12 + 0.13 * k as f32;
        let coin = tint(m.dice.pick(&[0xc9a24a, 0xb8b8b4, 0xa86a3a]));
        let h = m.dice.between(0.02, 0.09);
        let z = m.dice.between(0.14, 0.46);
        let heap = [[0.022, 0.0], [0.022, h], [0.0, h]];
        if x < w / 2.0 - 0.4 {
            m.turned(S::Plain, coin, [x, 0.788, z], 8, &heap);
        }
    }
    let x = w / 2.0 - 0.34;
    m.block(
        S::Wood,
        tint(0x4a2f1a),
        [x, 0.788, 0.1],
        [x + 0.28, 0.95, 0.3],
    );
    for dx in [0.03, 0.23] {
        m.block(
            S::Plain,
            tint(0x3a3a3c),
            [x + dx, 0.786, 0.095],
            [x + dx + 0.025, 0.955, 0.305],
        );
    }
}

/// Bunches of herbs, hides or skeins hung from a pole along the wall, `w` wide and `up` metres
/// over the floor.
pub(crate) fn hung(m: &mut Maker, w: f32, up: f32, what: Ware) {
    let wood = m.style.wood;
    bar(
        m,
        wood,
        [[-w / 2.0, up, 0.14], [w / 2.0, up, 0.14]],
        [0.018; 2],
    );
    let n = (w / 0.24) as i32;
    for k in 0..n {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * 0.24;
        match what {
            Ware::Bolts => {
                // Lengths of cloth or skeins of dyed wool.
                let c = m.style.cloth[(m.dice.roll() * 2.99) as usize];
                let h = m.dice.between(0.45, 0.62);
                m.block(
                    S::Cloth,
                    c,
                    [x - 0.1, up - h, 0.115],
                    [x + 0.1, up + 0.02, 0.165],
                );
            }
            Ware::Shoes => {
                let c = shade(tint(0x8a5a34), m.dice.between(0.7, 1.2));
                let hide = [[0.0, 0.0], [0.09, 0.1], [0.07, 0.34], [0.02, 0.4]];
                m.turned(S::Plain, c, [x, up - 0.4, 0.14], 5, &hide);
            }
            _ => {
                let c = shade(tint(0x6a7a3c), m.dice.between(0.6, 1.2));
                let bunch = [[0.03, 0.0], [0.085, 0.06], [0.05, 0.22], [0.012, 0.32]];
                m.turned(S::Matting, c, [x, up - 0.32, 0.14], 7, &bunch);
            }
        }
    }
}

/// An oil lamp, or a lantern with a candle since there were such, hung `down` metres under the
/// ceiling.
pub(crate) fn hung_lamp(m: &mut Maker, down: f32) {
    let metal = m.style.metal;
    bar(
        m,
        shade(metal, 0.7),
        [[0.0, -down, 0.0], [0.0; 3]],
        [0.006; 2],
    );
    let y = -down - 0.24;
    if m.style.year < YearCe(1200.0) {
        let boat = [
            [0.02, 0.1],
            [0.1, 0.14],
            [0.11, 0.18],
            [0.03, 0.17],
            [0.0, 0.24],
        ];
        m.turned(S::Plain, metal, [0.0, y, 0.0], 9, &boat);
    } else {
        let foot = [[0.08, 0.0], [0.08, 0.02], [0.0, 0.02]];
        m.turned(S::Plain, metal, [0.0, y, 0.0], 6, &foot);
        let cap = [[0.095, 0.0], [0.015, 0.06], [0.0, 0.06]];
        m.turned(S::Plain, metal, [0.0, y + 0.18, 0.0], 6, &cap);
        for k in 0..6 {
            let a = bevy_math::Vec2::from_angle(k as f32 / 6.0 * std::f32::consts::TAU) * 0.075;
            let ends = [[a.x, y + 0.02, a.y], [a.x, y + 0.18, a.y]];
            bar(m, metal, ends, [0.005; 2]);
        }
    }
    let from = m.out.patches.len();
    let flame = [[0.012, 0.0], [0.018, 0.03], [0.0, 0.08]];
    let lit = if m.style.year < YearCe(1200.0) {
        [0.1, 0.17]
    } else {
        [0.0, 0.05]
    };
    m.turned(
        S::Plain,
        [3.0, 1.6, 0.5],
        [lit[0], y + lit[1], 0.0],
        6,
        &flame,
    );
    m.glow(from);
    m.light([0.0, y - 0.05, 0.0], [1.0, 0.72, 0.42], 0.8);
}

/// Goods heaped along a street counter's top at the height `y`, from `x[0]` to `x[1]`.
pub(crate) fn on_counter(m: &mut Maker, ware: Ware, x: [f32; 2], y: f32) {
    // Sacks are for the floor: from them it is sold by the bowl.
    let ware = if ware == Ware::Sacks {
        Ware::Heaps
    } else {
        ware
    };
    fill(m, ware, x, y, [0.04, 0.42]);
}
