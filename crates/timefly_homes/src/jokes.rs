//! What some shops keep because of their name.

use bevy_math::Vec3;

use crate::goods::{COUNTER_M, ball};
use crate::pastimes;
use crate::patch::{Surface as S, Tint, mix, shade, tint};
use crate::services::{bar, disc, hoop};
use crate::stock::Maker;

/// Something that fits a shop's name.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Joke {
    Cat,
    Cow,
    Shark,
    Train,
    Bear,
    Hen,
    Crown,
    Whale,
    /// A table laid on the ceiling.
    Turvy,
    Saucer,
    Fly,
    BrokenRecord,
    Alarm,
}

/// Where a joke is put.
pub(crate) enum Spot {
    /// On the counter, or where one would be.
    Counter,
    /// On the floor behind the window.
    Floor,
    /// Under the ceiling.
    Ceiling,
    /// On the back wall.
    Wall,
}

impl Joke {
    pub const ALL: [Joke; 13] = [
        Joke::Cat,
        Joke::Cow,
        Joke::Shark,
        Joke::Train,
        Joke::Bear,
        Joke::Hen,
        Joke::Crown,
        Joke::Whale,
        Joke::Turvy,
        Joke::Saucer,
        Joke::Fly,
        Joke::BrokenRecord,
        Joke::Alarm,
    ];

    /// What the shop called `name` in the catalogue keeps.
    pub fn of(name: &str) -> Option<Self> {
        Some(match name {
            "Cat-on-the-Counter Deli" => Joke::Cat,
            "Cash Cow Credit" => Joke::Cow,
            "Loan Sharks & Minnows" | "Something's Fishy" => Joke::Shark,
            "The Molar Express" => Joke::Train,
            "Thread Bear" => Joke::Bear,
            "Cluckingham Palace" => Joke::Hen,
            "Burger Monarch" | "Crown Royal Dental" => Joke::Crown,
            "Moby Thick Books" => Joke::Whale,
            "The Tipsy Turvy" => Joke::Turvy,
            "Family Martians" => Joke::Saucer,
            "Buzz Kill" => Joke::Fly,
            "Broken Record" => Joke::BrokenRecord,
            "Brewed Awakening" => Joke::Alarm,
            _ => return None,
        })
    }

    pub(crate) fn spot(self) -> Spot {
        match self {
            Joke::Cat | Joke::Bear | Joke::Hen => Spot::Counter,
            Joke::Cow | Joke::Train => Spot::Floor,
            Joke::Shark | Joke::Whale | Joke::Turvy | Joke::Saucer | Joke::Crown => Spot::Ceiling,
            Joke::Fly | Joke::BrokenRecord | Joke::Alarm => Spot::Wall,
        }
    }

    /// Makes it: what hangs from the ceiling or on the wall has its middle at the height 0.
    pub(crate) fn make(self, m: &mut Maker) {
        match self {
            Joke::Cat => cat(m),
            Joke::Cow => cow(m),
            Joke::Shark => shark(m),
            Joke::Train => pastimes::train_table(m, 1.3),
            Joke::Bear => {
                let from = m.out.patches.len();
                pastimes::great_bear(m);
                for at in m.out.patches[from..].iter_mut().flat_map(|p| &mut p.at) {
                    at.y += COUNTER_M;
                }
            }
            Joke::Hen => hen(m),
            Joke::Crown => {
                crown(m, [0.0, -0.2, 0.0], 0.34);
                wires(m, [-0.3, 0.3], 0.0);
            }
            Joke::Whale => whale(m),
            Joke::Turvy => turvy(m),
            Joke::Saucer => saucer(m),
            Joke::Fly => fly(m),
            Joke::BrokenRecord => broken_record(m),
            Joke::Alarm => alarm(m),
        }
    }
}

const GOLD: u32 = 0xd2a23a;

/// A round body along x: its radius at each of a few places, `flat` times as high as wide.
fn body(m: &mut Maker, c: Tint, middle: [f32; 3], spots: &[(f32, f32)], flat: f32) {
    const SIDES: u32 = 12;
    let rings: Vec<Vec<Vec3>> = spots
        .iter()
        .map(|(x, r)| {
            (0..SIDES)
                .map(|k| k as f32 / SIDES as f32 * std::f32::consts::TAU)
                .map(|t| {
                    let (up, out) = (r * flat * t.sin(), r * t.cos());
                    Vec3::from(middle) + Vec3::new(*x, up, out)
                })
                .collect()
        })
        .collect();
    crate::patch::skin(S::Plain, c, &rings, &mut m.out.patches);
}

/// A cat asleep in the day's takings.
fn cat(m: &mut Maker) {
    let c = tint(m.dice.pick(&[0xc9813a, 0x2a2826, 0x8f8a84, 0xe6ddd0]));
    let (y, z, dark) = (COUNTER_M, 0.3, shade(c, 0.65));
    let back = [
        (-0.2, 0.0),
        (-0.17, 0.09),
        (-0.03, 0.125),
        (0.1, 0.1),
        (0.17, 0.0),
    ];
    body(m, c, [0.0, y + 0.09, z], &back, 0.8);
    for x in [-0.1, -0.03, 0.04] {
        body(
            m,
            dark,
            [x, y + 0.095, z],
            &[(-0.012, 0.118), (0.012, 0.12)],
            0.8,
        );
    }
    ball(m, c, [0.2, y + 0.06, z + 0.03], 0.066);
    for s in [-1.0_f32, 1.0] {
        let ear = [0.2, y + 0.17, z + 0.03 + s * 0.035];
        m.turned(S::Plain, dark, ear, 4, &[[0.022, 0.0], [0.0, 0.045]]);
    }
    bar(
        m,
        dark,
        [[-0.18, y + 0.03, z], [-0.02, y + 0.025, z + 0.17]],
        [0.024, 0.017],
    );
}

/// A cow of gold, as big as a calf.
fn cow(m: &mut Maker) {
    let (gold, dark) = (tint(GOLD), tint(0x8a6420));
    let z = 0.4;
    let trunk = [
        (-0.55, 0.0),
        (-0.52, 0.2),
        (-0.2, 0.26),
        (0.25, 0.24),
        (0.45, 0.17),
        (0.5, 0.0),
    ];
    body(m, gold, [0.0, 0.88, z], &trunk, 1.1);
    bar(m, gold, [[0.4, 0.98, z], [0.62, 1.16, z]], [0.14, 0.1]);
    bar(m, gold, [[0.58, 1.2, z], [0.86, 1.06, z]], [0.11, 0.075]);
    bar(m, dark, [[-0.53, 1.0, z], [-0.62, 0.5, z]], [0.018, 0.028]);
    for s in [-1.0_f32, 1.0] {
        for x in [-0.38, 0.32] {
            bar(
                m,
                gold,
                [[x, 0.75, z + s * 0.13], [x, 0.0, z + s * 0.14]],
                [0.075, 0.05],
            );
        }
        bar(
            m,
            dark,
            [[0.6, 1.27, z + s * 0.07], [0.62, 1.43, z + s * 0.16]],
            [0.022, 0.008],
        );
        bar(
            m,
            gold,
            [[0.56, 1.24, z + s * 0.09], [0.52, 1.2, z + s * 0.24]],
            [0.03, 0.045],
        );
        ball(m, dark, [0.7, 1.19, z + s * 0.082], 0.018);
    }
    m.solid(1.4, [0.0, 1.4], [z - 0.25, z + 0.25]);
}

/// A shark on two wires.
fn shark(m: &mut Maker) {
    let (grey, pale) = (tint(0x5f7480), tint(0xe4e8e6));
    let z = 0.0;
    let trunk = [
        (-0.95, 0.03),
        (-0.6, 0.1),
        (-0.1, 0.2),
        (0.35, 0.21),
        (0.7, 0.13),
        (0.92, 0.0),
    ];
    body(m, grey, [0.0, 0.0, z], &trunk, 1.0);
    let belly = [
        (-0.6, 0.06),
        (-0.1, 0.17),
        (0.35, 0.185),
        (0.66, 0.1),
        (0.75, 0.0),
    ];
    body(m, pale, [0.0, -0.045, z], &belly, 1.0);
    let fin = |m: &mut Maker, [a, b]: [[f32; 3]; 2], r: f32| bar(m, grey, [a, b], [r, 0.012]);
    fin(m, [[0.12, 0.15, z], [-0.06, 0.42, z]], 0.085);
    fin(m, [[-0.93, 0.0, z], [-1.14, 0.32, z]], 0.05);
    fin(m, [[-0.93, 0.0, z], [-1.06, -0.2, z]], 0.045);
    for s in [-1.0_f32, 1.0] {
        fin(
            m,
            [[0.3, -0.1, z + s * 0.14], [0.08, -0.22, z + s * 0.46]],
            0.07,
        );
        ball(m, tint(0x101214), [0.66, 0.03, z + s * 0.128], 0.022);
        for k in 0..5 {
            let x = 0.52 + 0.055 * k as f32;
            let out = 0.15 - 0.022 * k as f32;
            m.turned(
                S::Plain,
                tint(0xffffff),
                [x, -0.1, z + s * out],
                4,
                &[[0.0, 0.0], [0.014, 0.04]],
            );
        }
    }
    wires(m, [-0.4, 0.4], 0.17);
}

/// Wires up to the ceiling from the height `y`.
fn wires(m: &mut Maker, at: [f32; 2], y: f32) {
    for x in at {
        bar(
            m,
            tint(0x3a3a3c),
            [[x, y, 0.0], [x, 0.62, 0.0]],
            [0.004, 0.004],
        );
    }
}

/// A crown standing at `foot`, `r` across.
fn crown(m: &mut Maker, [x, y, z]: [f32; 3], r: f32) {
    let gold = tint(GOLD);
    let band = [
        [r, 0.0],
        [r * 1.03, r * 0.35],
        [r * 0.9, r * 0.35],
        [r * 0.88, 0.0],
    ];
    m.turned(S::Plain, gold, [x, y, z], 16, &band);
    m.turned(
        S::Cloth,
        tint(0x8a1f2e),
        [x, y, z],
        16,
        &[[r * 0.86, r * 0.3], [r * 0.6, r * 0.75], [0.0, r * 0.8]],
    );
    for k in 0..8 {
        let t = k as f32 / 8.0 * std::f32::consts::TAU;
        let at = |out: f32, up: f32| [x + r * out * t.cos(), y + r * up, z + r * out * t.sin()];
        bar(
            m,
            gold,
            [at(0.98, 0.33), at(1.1, 0.95)],
            [r * 0.16, r * 0.03],
        );
        let gem = tint([0xc4243a, 0x2f6fc0, 0x3f9a5a][k % 3]);
        ball(m, gem, at(1.0, 0.06), r * 0.08);
        ball(m, tint(0xf6f0e0), at(1.1, 0.92), r * 0.07);
    }
}

/// A hen on a red cushion with a crown on her head.
fn hen(m: &mut Maker) {
    let (white, red, z) = (tint(0xf2ece0), tint(0xb0202c), 0.35);
    let from = m.out.patches.len();
    m.mid(
        S::Cloth,
        tint(0x7a1f38),
        0.56,
        [0.55, 0.1],
        [z - 0.28, 0.56],
    );
    let trunk = [
        (-0.34, 0.0),
        (-0.3, 0.09),
        (-0.08, 0.2),
        (0.12, 0.2),
        (0.24, 0.1),
        (0.27, 0.0),
    ];
    body(m, white, [0.0, 0.84, z], &trunk, 1.0);
    bar(m, white, [[-0.24, 0.9, z], [-0.42, 1.12, z]], [0.11, 0.05]);
    bar(m, white, [[0.15, 0.92, z], [0.24, 1.16, z]], [0.11, 0.07]);
    ball(m, white, [0.25, 1.1, z], 0.085);
    bar(
        m,
        tint(0xe8a02c),
        [[0.32, 1.18, z], [0.41, 1.16, z]],
        [0.03, 0.004],
    );
    bar(m, red, [[0.32, 1.13, z], [0.32, 1.05, z]], [0.02, 0.026]);
    for s in [-1.0_f32, 1.0] {
        ball(m, tint(0x141210), [0.3, 1.19, z + s * 0.062], 0.012);
        bar(
            m,
            shade(white, 0.88),
            [[0.12, 0.88, z + s * 0.18], [-0.24, 0.86, z + s * 0.14]],
            [0.1, 0.03],
        );
    }
    crown(m, [0.24, 1.26, z], 0.085);
    // Made as if on a stool, and put on the counter.
    for at in m.out.patches[from..].iter_mut().flat_map(|p| &mut p.at) {
        at.y += COUNTER_M - 0.55;
    }
}

/// A white whale.
fn whale(m: &mut Maker) {
    let (white, pale) = (tint(0xeceae2), tint(0xb9bfc2));
    let trunk = [
        (-0.95, 0.02),
        (-0.6, 0.09),
        (-0.1, 0.24),
        (0.4, 0.3),
        (0.75, 0.28),
        (0.8, 0.0),
    ];
    body(m, white, [0.0, 0.0, 0.0], &trunk, 1.0);
    bar(
        m,
        pale,
        [[0.2, -0.25, 0.0], [0.74, -0.24, 0.0]],
        [0.03, 0.045],
    );
    for s in [-1.0_f32, 1.0] {
        bar(
            m,
            white,
            [[-0.92, 0.02, 0.0], [-1.16, 0.1, s * 0.3]],
            [0.05, 0.03],
        );
        bar(
            m,
            white,
            [[0.24, -0.14, s * 0.24], [0.06, -0.3, s * 0.42]],
            [0.07, 0.03],
        );
        ball(m, tint(0x141414), [0.5, -0.1, s * 0.28], 0.02);
    }
    wires(m, [-0.4, 0.45], 0.22);
}

/// A table and two chairs standing on the ceiling, the glasses on it full.
fn turvy(m: &mut Maker) {
    let from = m.out.patches.len();
    m.table(0.9, 0.7, 0.72, 0.0);
    let c = m.style.cloth[0];
    m.chair(-0.21, -0.5, false, c);
    m.chair(-0.21, 0.78, true, c);
    for x in [-0.25, 0.2] {
        let glass = [[0.035, 0.0], [0.045, 0.14], [0.0, 0.14]];
        m.turned(S::Plain, tint(0xc98a2a), [x, 0.72, 0.35], 9, &glass);
        m.turned(
            S::Plain,
            tint(0xf6f0e0),
            [x, 0.86, 0.35],
            9,
            &[[0.045, 0.0], [0.04, 0.03], [0.0, 0.035]],
        );
    }
    // Turned over about its own front, so that all still faces outwards.
    for p in &mut m.out.patches[from..] {
        let over = |v: Vec3| Vec3::new(-v.x, -v.y, v.z);
        p.at = p.at.map(|v| over(v) + Vec3::Y * 0.6);
        p.normal = p.normal.map(over);
    }
    m.out.solids.clear();
}

/// A flying saucer with its lights on.
fn saucer(m: &mut Maker) {
    let steel = tint(0xa9b4bc);
    let hull = [
        [0.0, -0.12],
        [0.2, -0.1],
        [0.55, 0.0],
        [0.56, 0.02],
        [0.22, 0.1],
        [0.0, 0.11],
    ];
    m.turned(S::Plain, steel, [0.0, 0.0, 0.0], 20, &hull);
    m.turned(
        S::Plain,
        tint(0x7fd0a0),
        [0.0, 0.09, 0.0],
        14,
        &[[0.2, 0.0], [0.17, 0.1], [0.09, 0.17], [0.0, 0.19]],
    );
    let from = m.out.patches.len();
    for k in 0..12 {
        let t = k as f32 / 12.0 * std::f32::consts::TAU;
        let c = [[1.6, 0.3, 0.2], [0.3, 1.5, 0.5], [1.5, 1.2, 0.3]][k % 3];
        ball(m, c, [0.47 * t.cos(), -0.055, 0.47 * t.sin()], 0.028);
    }
    m.glow(from);
    wires(m, [-0.18, 0.18], 0.1);
}

/// A fly as long as an arm on the wall, and the swatter that did for it.
fn fly(m: &mut Maker) {
    let from = m.out.patches.len();
    let (black, wing) = (tint(0x1c2024), tint(0xb9c8cc));
    let z = 0.13;
    body(
        m,
        tint(0x2a4a44),
        [-0.13, 0.0, z],
        &[(-0.2, 0.0), (-0.12, 0.075), (0.02, 0.1), (0.1, 0.06)],
        0.9,
    );
    body(
        m,
        black,
        [0.05, 0.0, z],
        &[(-0.1, 0.05), (-0.02, 0.09), (0.08, 0.075), (0.11, 0.0)],
        0.9,
    );
    ball(m, black, [0.2, -0.05, z], 0.055);
    for s in [-1.0_f32, 1.0] {
        ball(
            m,
            tint(0x9a2a24),
            [0.23, s * 0.045 - 0.032, z + 0.02],
            0.034,
        );
        bar(
            m,
            wing,
            [[0.05, s * 0.05, z + 0.03], [-0.3, s * 0.21, z + 0.02]],
            [0.012, 0.06],
        );
        for x in [-0.04, 0.05, 0.13] {
            bar(
                m,
                black,
                [[x, s * 0.06, z], [x + (x - 0.05) * 1.6, s * 0.23, 0.02]],
                [0.01, 0.006],
            );
        }
    }
    let red = tint(0xc4342b);
    bar(
        m,
        tint(0xb08d5c),
        [[0.55, -0.4, 0.03], [0.55, 0.12, 0.03]],
        [0.012, 0.012],
    );
    for k in 0..6 {
        let x = 0.44 + 0.044 * k as f32;
        m.block(
            S::Plain,
            red,
            [x - 0.007, 0.1, 0.02],
            [x + 0.007, 0.4, 0.03],
        );
        let y = 0.1 + 0.058 * k as f32;
        m.block(
            S::Plain,
            red,
            [0.433, y - 0.007, 0.02],
            [0.667, y + 0.007, 0.031],
        );
    }
    for at in m.out.patches[from..].iter_mut().flat_map(|p| &mut p.at) {
        *at *= 1.45;
    }
}

/// A record as wide as a table, broken across.
fn broken_record(m: &mut Maker) {
    let (black, label) = (tint(0x17171a), tint(0xc4342b));
    for s in [-1.0_f32, 1.0] {
        let shift = Vec3::new(s * 0.05, s * 0.03, 0.0);
        let from = m.out.patches.len();
        disc(m, black, [0.0, 0.0, 0.02], 0.36);
        for r in [0.31, 0.26, 0.21] {
            hoop(m, tint(0x3a3a3e), [0.0, 0.0, 0.021], r, 0.002);
        }
        disc(m, label, [0.0, 0.0, 0.024], 0.13);
        disc(m, tint(0xf0ece0), [0.0, 0.0, 0.026], 0.014);
        // Only the half on its own side of the crack.
        let crack = |y: f32| 0.045 * (y * 23.0).sin();
        for v in m.out.patches[from..].iter_mut().flat_map(|p| &mut p.at) {
            let edge = crack(v.y);
            v.x = if s > 0.0 {
                v.x.max(edge)
            } else {
                v.x.min(edge)
            };
            *v += shift;
        }
    }
}

/// An alarm clock with two bells, always at seven.
fn alarm(m: &mut Maker) {
    let (red, brass) = (tint(0xc4342b), tint(GOLD));
    let z = 0.08;
    hoop(m, red, [0.0, 0.0, z], 0.27, 0.05);
    disc(m, tint(0xf6f2e6), [0.0, 0.0, z + 0.02], 0.25);
    let ink = tint(0x17171a);
    for k in 0..12 {
        let t = k as f32 / 12.0 * std::f32::consts::TAU;
        let at = |r: f32| [r * t.cos(), r * t.sin(), z + 0.025];
        bar(m, ink, [at(0.2), at(0.23)], [0.006, 0.006]);
    }
    bar(
        m,
        ink,
        [[0.0, 0.0, z + 0.03], [0.0, 0.18, z + 0.03]],
        [0.008, 0.005],
    );
    bar(
        m,
        ink,
        [[0.0, 0.0, z + 0.032], [-0.06, -0.105, z + 0.032]],
        [0.011, 0.008],
    );
    for s in [-1.0_f32, 1.0] {
        let bell = [s * 0.17, 0.27, z];
        m.turned(
            S::Plain,
            brass,
            bell,
            12,
            &[[0.1, 0.0], [0.085, 0.06], [0.04, 0.09], [0.0, 0.095]],
        );
        bar(
            m,
            brass,
            [[s * 0.15, -0.23, z], [s * 0.21, -0.34, z]],
            [0.025, 0.016],
        );
    }
    bar(
        m,
        mix(brass, red, 0.2),
        [[0.0, 0.28, z], [0.0, 0.39, z]],
        [0.012, 0.03],
    );
}
