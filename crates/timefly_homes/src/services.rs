//! What stands in the shops that sell neither food, books nor toys, and in the places that sell
//! none of their goods over a counter: the barber, the bank, the dentist, the laundry. Each stands
//! as the other goods do ([`crate::goods`]).

use std::f32::consts::TAU;
use std::ops::Range;

use bevy_math::{Vec2, Vec3};
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::world_parts::WorldPart;

use crate::broadcast::{FLAT_FROM_CE, Programme};
use crate::goods::{self, COUNTER_M, Ware, ball, fill, year};
use crate::patch::{Stand, Surface as S, Tint, mix, shade, skin, tint};
use crate::pear;
use crate::people::{Table, To};
use crate::stock::{Maker, SOFT_WHITE};

const LEATHER: [u32; 5] = [0x2a1a12, 0x5a3420, 0x7a4a2a, 0x17120f, 0x8a2a22];
const CLOTHS: [u32; 9] = [
    0x7c2f38, 0x2f4a6b, 0x3f6a4c, 0xc9a85a, 0xe6dcc6, 0x5a3a5e, 0xb56a3a, 0x31353c, 0x9ab0b8,
];
const BLOOMS: [u32; 7] = [
    0xd8324a, 0xf2c230, 0xf3efe6, 0xe07ab0, 0x8a4ab0, 0xe8762c, 0x5a7ad0,
];
const CHROME: u32 = 0xc6ccd0;
const BRASS: u32 = 0xb8923f;

/// A round bar from `a` to `b`, `r` thick at the first end and `s` at the other.
pub(crate) fn bar(m: &mut Maker, c: Tint, [a, b]: [[f32; 3]; 2], [r, s]: [f32; 2]) {
    const SIDES: u32 = 7;
    let (a, b) = (Vec3::from(a), Vec3::from(b));
    let along = (b - a).normalize_or(Vec3::Y);
    let side = along.any_orthonormal_vector();
    let up = side.cross(along);
    let ring = |at: Vec3, r: f32| -> Vec<Vec3> {
        (0..SIDES)
            .map(|k| k as f32 / SIDES as f32 * TAU)
            .map(|t| at + (side * t.cos() + up * t.sin()) * r)
            .collect()
    };
    let rings = [ring(a, 0.0), ring(a, r), ring(b, s), ring(b, 0.0)];
    skin(S::Plain, c, &rings, &mut m.out.patches);
}

/// A hoop standing across the room, `r` from its middle and `thick` through.
pub(crate) fn hoop(m: &mut Maker, c: Tint, middle: [f32; 3], r: f32, thick: f32) {
    let at = |k: u32| {
        let t = k as f32 / 14.0 * TAU;
        [middle[0] + r * t.cos(), middle[1] + r * t.sin(), middle[2]]
    };
    for k in 0..14 {
        bar(m, c, [at(k), at(k + 1)], [thick, thick]);
    }
}

/// A round plate that faces the front, `r` from its middle.
pub(crate) fn disc(m: &mut Maker, c: Tint, middle: [f32; 3], r: f32) {
    let ring = |r: f32| -> Vec<Vec3> {
        (0..18)
            .map(|k| k as f32 / 18.0 * TAU)
            .map(|t| Vec3::from(middle) + Vec3::new(r * t.cos(), -r * t.sin(), 0.0))
            .collect()
    };
    skin(S::Plain, c, &[ring(r), ring(0.0)], &mut m.out.patches);
}

/// How wide (m) one of `ware` stands.
pub(crate) fn wide(ware: Ware) -> f32 {
    match ware {
        Ware::Shoes => 0.24,
        Ware::Bolts => 0.2,
        Ware::Hats => 0.32,
        Ware::Glasses => 0.18,
        Ware::Tools => 0.2,
        Ware::Records => 0.33,
        Ware::Tapes => 0.034,
        Ware::Screens => 0.5,
        Ware::Cameras => 0.24,
        Ware::Flowers => 0.34,
        _ => 0.09,
    }
}

/// One of `ware` on `foot`, on a shelf `deep` metres deep.
pub(crate) fn one(m: &mut Maker, ware: Ware, foot: [f32; 3], deep: f32) {
    match ware {
        Ware::Shoes => shoes(m, foot),
        Ware::Bolts => bolts(m, foot, deep),
        Ware::Hats => hat(m, foot),
        Ware::Glasses => glasses(m, foot),
        Ware::Tools => tool(m, foot),
        Ware::Records => record(m, foot),
        Ware::Tapes => tape(m, foot, deep),
        Ware::Screens => screen(m, foot, deep),
        Ware::Cameras => camera(m, foot),
        Ware::Flowers => flowers(m, foot),
        _ => scent(m, foot),
    }
}

/// A pair of shoes, toes to the front: boots, laced shoes, or trainers.
fn shoes(m: &mut Maker, [x, y, z]: [f32; 3]) {
    let sporty = year(m) >= YearCe(1974.0) && m.dice.chance(0.5);
    let c = if sporty {
        tint(m.dice.pick(&[0xeceae4, 0xb23a2e, 0x2f5f8a, 0x3a3c40]))
    } else {
        tint(m.dice.pick(&LEATHER))
    };
    let boots = m
        .dice
        .chance(if year(m) < YearCe(1920.0) { 0.6 } else { 0.2 });
    let sole = if sporty {
        tint(0xf4f4f0)
    } else {
        shade(c, 0.5)
    };
    for s in [-1.0, 1.0] {
        let x = x + s * 0.052;
        let mut part = |c: Tint, half: f32, [lo, hi]: [f32; 2], [a, b]: [f32; 2]| {
            m.block(
                S::Plain,
                c,
                [x - half, y + lo, z + a],
                [x + half, y + hi, z + b],
            );
        };
        part(sole, 0.04, [0.0, 0.015], [-0.12, 0.13]);
        part(c, 0.036, [0.015, 0.055], [-0.02, 0.125]);
        part(
            c,
            0.034,
            [0.015, if boots { 0.24 } else { 0.095 }],
            [-0.115, -0.02],
        );
        part(shade(c, 1.5), 0.012, [0.055, 0.06], [-0.01, 0.07]);
    }
}

/// Rolls of cloth lying in a heap, their ends to the front.
fn bolts(m: &mut Maker, [x, y, z]: [f32; 3], deep: f32) {
    let (r, d) = (0.047, (deep / 2.0).min(0.14));
    for (dx, up) in [(-0.05, 0), (0.05, 0), (0.0, 1), (-0.05, 2), (0.05, 2)] {
        let c = tint(m.dice.pick(&CLOTHS));
        let at = [x + dx, y + r + 0.082 * up as f32];
        bar(m, c, [[at[0], at[1], z - d], [at[0], at[1], z + d]], [r, r]);
        // The card it is wound on.
        let card = tint(0xc9b48a);
        m.block(
            S::Plain,
            card,
            [at[0] - 0.012, at[1] - 0.012, z + d],
            [at[0] + 0.012, at[1] + 0.012, z + d + 0.002],
        );
    }
}

/// The hats of the world: each its shape from the brim up, and whether it has a band.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Hat {
    Topper,
    Bowler,
    Felt,
    /// A plain felt cap, as Greeks and Romans wore.
    Pileus,
    /// A low broad-brimmed one of straw or felt for the sun.
    Brimmed,
    /// Asia's cone of bamboo and straw.
    Cone,
    /// The round silk cap of China with its knot.
    SilkCap,
    /// The low round cap and the tall felt one of the lands of Islam and of India.
    RoundCap,
    Tarbush,
    /// A felt cap with a rim of fur.
    FurCap,
}

impl Hat {
    /// Those sold in `part` of the world in `year`.
    fn sold(part: WorldPart, year: YearCe) -> &'static [Self] {
        use WorldPart as P;
        match part {
            _ if year >= YearCe(1912.0) => &[Self::Topper, Self::Bowler, Self::Felt],
            P::China => &[Self::Cone, Self::SilkCap, Self::SilkCap],
            P::JapanKorea | P::SoutheastAsia | P::IslandSoutheastAsia => {
                &[Self::Cone, Self::Brimmed]
            }
            P::MiddleEast | P::WestAfrica | P::SouthernAfrica => &[Self::RoundCap, Self::Tarbush],
            P::NorthIndia | P::Bengal | P::SouthIndia => &[Self::RoundCap],
            P::Steppe | P::Himalaya => &[Self::FurCap, Self::RoundCap],
            _ if year < YearCe(800.0) => &[Self::Pileus, Self::Brimmed],
            // Toppers came at the end of the 18th century, and bowlers in 1849.
            _ if year < YearCe(1797.0) => &[Self::Felt],
            _ if year < YearCe(1849.0) => &[Self::Topper, Self::Felt],
            _ => &[Self::Topper, Self::Bowler, Self::Felt],
        }
    }

    fn colours(self) -> &'static [u32] {
        match self {
            Self::Topper | Self::Bowler | Self::Felt => {
                &[0x17171a, 0x3a2f28, 0x6b5a48, 0x8a8478, 0x4a2a2e]
            }
            Self::Pileus => &[0xb9a27c, 0x8a6a48, 0xd8ccb0],
            Self::Brimmed | Self::Cone => &[0xd2b06a, 0xc49a52, 0xdcc48a],
            Self::SilkCap => &[0x17171a, 0x1d2440, 0x4a1f22],
            Self::RoundCap => &[0xe9e2d0, 0x2f5a4a, 0x7c2f28, 0x2c3f66],
            Self::Tarbush => &[0x9a2320, 0x7c1f22],
            Self::FurCap => &[0x7c2f28, 0x2c3f66, 0x5a4632],
        }
    }

    /// Its crown and brim, turned about its middle: how far out and how high.
    fn shape(self) -> &'static [[f32; 2]] {
        match self {
            Self::Topper => &[
                [0.145, 0.0],
                [0.145, 0.008],
                [0.085, 0.01],
                [0.09, 0.16],
                [0.0, 0.16],
            ],
            Self::Bowler => &[
                [0.135, 0.0],
                [0.135, 0.01],
                [0.085, 0.012],
                [0.08, 0.07],
                [0.045, 0.11],
                [0.0, 0.12],
            ],
            Self::Felt => &[
                [0.15, 0.0],
                [0.15, 0.008],
                [0.088, 0.01],
                [0.075, 0.1],
                [0.03, 0.09],
                [0.0, 0.085],
            ],
            Self::Pileus => &[[0.09, 0.0], [0.088, 0.06], [0.05, 0.13], [0.0, 0.16]],
            Self::Brimmed => &[
                [0.155, 0.0],
                [0.155, 0.008],
                [0.085, 0.018],
                [0.07, 0.055],
                [0.0, 0.07],
            ],
            Self::Cone => &[[0.155, 0.0], [0.15, 0.008], [0.0, 0.12]],
            Self::SilkCap => &[[0.09, 0.0], [0.088, 0.05], [0.055, 0.095], [0.0, 0.11]],
            Self::RoundCap => &[[0.088, 0.0], [0.086, 0.065], [0.05, 0.08], [0.0, 0.082]],
            Self::Tarbush => &[[0.09, 0.0], [0.072, 0.13], [0.0, 0.13]],
            Self::FurCap => &[[0.088, 0.03], [0.07, 0.1], [0.0, 0.15]],
        }
    }
}

/// A hat on a stand, as they were worn there and then.
fn hat(m: &mut Maker, [x, y, z]: [f32; 3]) {
    let hat = m.dice.pick(Hat::sold(m.style.part, m.style.year));
    let c = tint(m.dice.pick(hat.colours()));
    let stand = [[0.06, 0.0], [0.012, 0.02], [0.012, 0.1]];
    m.turned(S::Wood, m.style.wood, [x, y, z], 7, &stand);
    let foot = y + 0.1;
    m.turned(S::Plain, c, [x, foot, z], 12, hat.shape());
    let (colour, at, trim): (u32, f32, &[[f32; 2]]) = match hat {
        Hat::Topper | Hat::Bowler | Hat::Felt => {
            let band = m.dice.pick(&[0x0f0f10, 0x7c2f28, 0xc9b48a]);
            (band, 0.012, &[[0.091, 0.0], [0.09, 0.025]])
        }
        Hat::SilkCap => (
            0xa8241f,
            0.105,
            &[[0.014, 0.0], [0.014, 0.018], [0.0, 0.024]],
        ),
        Hat::RoundCap => (0xc9a24a, 0.004, &[[0.09, 0.0], [0.09, 0.016]]),
        Hat::Tarbush => (0x17171a, 0.13, &[[0.012, 0.0], [0.03, 0.004], [0.0, 0.012]]),
        Hat::FurCap => {
            let fur = [[0.1, 0.0], [0.115, 0.02], [0.1, 0.045], [0.08, 0.045]];
            m.turned(S::Plain, tint(0x4a3524), [x, foot, z], 12, &fur);
            return;
        }
        Hat::Pileus | Hat::Brimmed | Hat::Cone => return,
    };
    m.turned(S::Plain, tint(colour), [x, foot + at, z], 12, trim);
}

/// Spectacles on a little rest.
fn glasses(m: &mut Maker, [x, y, z]: [f32; 3]) {
    let c = tint(
        m.dice
            .pick(&[0xb8923f, 0x17171a, 0x6b3a22, 0x9aa0a6, 0x8a2a3a]),
    );
    m.block(
        S::Plain,
        tint(0xe8e2d4),
        [x - 0.02, y, z - 0.02],
        [x + 0.02, y + 0.05, z + 0.01],
    );
    for s in [-1.0_f32, 1.0] {
        let ring = |r: f32| -> Vec<Vec3> {
            (0..10)
                .map(|k| k as f32 / 10.0 * TAU)
                .map(|t| (x + s * 0.035 + r * t.cos(), y + 0.07 - r * t.sin()))
                .map(|(x, y)| Vec3::new(x, y, z + 0.02))
                .collect()
        };
        skin(S::Plain, c, &[ring(0.028), ring(0.021)], &mut m.out.patches);
    }
    m.block(
        S::Plain,
        c,
        [x - 0.012, y + 0.072, z + 0.017],
        [x + 0.012, y + 0.078, z + 0.023],
    );
}

/// A hammer, a saw, a spanner or a pot of paint, stood up.
fn tool(m: &mut Maker, [x, y, z]: [f32; 3]) {
    let (steel, wood) = (tint(0x8d9499), tint(0xb08d5c));
    match m.dice.pick(if year(m) < YearCe(1840.0) {
        &[0, 1, 2]
    } else {
        &[0, 1, 2, 3] as &[_]
    }) {
        0 => {
            bar(m, wood, [[x, y, z], [x, y + 0.26, z]], [0.013, 0.01]);
            m.block(
                S::Plain,
                steel,
                [x - 0.055, y + 0.24, z - 0.014],
                [x + 0.045, y + 0.275, z + 0.014],
            );
        }
        1 => {
            m.block(
                S::Plain,
                wood,
                [x - 0.045, y, z - 0.012],
                [x + 0.045, y + 0.09, z + 0.012],
            );
            m.block(
                S::Plain,
                steel,
                [x - 0.035, y + 0.09, z - 0.002],
                [x + 0.03, y + 0.31, z + 0.002],
            );
        }
        2 => {
            bar(m, steel, [[x, y, z], [x, y + 0.2, z]], [0.012, 0.012]);
            for s in [-1.0_f32, 1.0] {
                m.block(
                    S::Plain,
                    steel,
                    [x + s * 0.018 - 0.01, y + 0.2, z - 0.008],
                    [x + s * 0.018 + 0.01, y + 0.24, z + 0.008],
                );
            }
        }
        _ => {
            let c = tint(m.dice.pick(&[0x3f6fa0, 0xb23a2e, 0xe3c23a, 0x3f7a4c]));
            m.turned(
                S::Plain,
                steel,
                [x, y, z],
                10,
                &[[0.07, 0.0], [0.07, 0.15], [0.0, 0.15]],
            );
            m.turned(
                S::Plain,
                c,
                [x, y + 0.03, z],
                10,
                &[[0.0715, 0.0], [0.0715, 0.08]],
            );
        }
    }
}

/// A record in its sleeve, face out, or a row of cylinders and shellacs before there were any.
fn record(m: &mut Maker, [x, y, z]: [f32; 3]) {
    let c = tint(m.dice.pick(&CLOTHS));
    let w = 0.145;
    let early = year(m) < YearCe(1945.0);
    let c = if early {
        tint(m.dice.pick(&[0xb79a6a, 0xa88a5a, 0x8a7a5e]))
    } else {
        c
    };
    m.block(
        S::Plain,
        c,
        [x - w, y, z - 0.012],
        [x + w, y + 2.0 * w, z + 0.012],
    );
    let mid = y + w;
    let mark = tint(m.dice.pick(&[0xf2e6c4, 0x17171a, 0xe8762c, 0xf2c230]));
    if early || m.dice.chance(0.4) {
        disc(m, tint(0x151517), [x, mid, z + 0.013], 0.1);
        disc(m, mark, [x, mid, z + 0.014], 0.045);
    } else {
        let z = z + 0.012;
        m.block(
            S::Plain,
            mark,
            [x - w * 0.8, y + w * 1.5, z],
            [x + w * 0.8, y + w * 1.75, z + 0.001],
        );
        m.block(
            S::Plain,
            mark,
            [x - w * 0.5, y + w * 0.3, z],
            [x + w * 0.4, y + w * 1.2, z + 0.001],
        );
    }
}

/// A video tape in its box, its back to the front.
fn tape(m: &mut Maker, [x, y, z]: [f32; 3], deep: f32) {
    let c = tint(
        m.dice
            .pick(&[0x1a1a1e, 0x2f4a8a, 0xb23a2e, 0xe8e4d8, 0x3f7a4c, 0xe3a52e]),
    );
    let front = z + deep / 2.0 - 0.02;
    m.block(
        S::Plain,
        c,
        [x - 0.014, y, front - 0.1],
        [x + 0.014, y + 0.19, front],
    );
    let label = mix(c, tint(0xf6f0dc), 0.8);
    m.block(
        S::Plain,
        label,
        [x - 0.01, y + 0.05, front],
        [x + 0.01, y + 0.15, front + 0.001],
    );
}

/// A wireless, a television, a computer or a flat screen, as the year has them, switched on.
fn screen(m: &mut Maker, [x, y, z]: [f32; 3], deep: f32) {
    let t = year(m);
    let d = (deep / 2.0).min(0.17);
    let (body, w, h, foot, back) = match t {
        t if t < YearCe(1984.0) => (shade(m.style.wood, 0.9), 0.21, 0.3, 0.02, d),
        t if t < FLAT_FROM_CE => (tint(0xcfc8b4), 0.17, 0.27, 0.05, d),
        _ => (tint(0x17181a), 0.23, 0.27, 0.05, 0.015),
    };
    m.block(
        S::Plain,
        body,
        [x - w, y + foot, z + d - 2.0 * back],
        [x + w, y + foot + h, z + d],
    );
    m.block(
        S::Plain,
        shade(body, 0.7),
        [x - 0.07, y, z + d - 0.12],
        [x + 0.07, y + foot, z + d - 0.02],
    );
    let right = if t < YearCe(1984.0) { 0.45 } else { 0.86 };
    let lo = [x - w * 0.88, y + foot + h * 0.14];
    let hi = [x + w * right, y + foot + h * 0.9];
    m.shows(lo, hi, z + d + 0.002);
    if t < YearCe(1984.0) {
        for up in [0.3, 0.6] {
            let at = [x + w * 0.72, y + foot + h * up, z + d];
            bar(
                m,
                tint(BRASS),
                [at, [at[0], at[1], at[2] + 0.015]],
                [0.017, 0.015],
            );
        }
        for s in [-1.0, 1.0] {
            let top = y + foot + h;
            bar(
                m,
                tint(CHROME),
                [[x, top, z], [x + s * 0.12, top + 0.1, z]],
                [0.003, 0.002],
            );
        }
    }
}

/// When Pear's computers are sold, and how much room (m) one takes with its sign.
pub(crate) const PEAR_YEARS: Range<YearCe> = YearCe(1984.0)..FLAT_FROM_CE;
pub(crate) const PEAR_M: f32 = 1.0;

/// A Pear on a shelf `y` up: a flat case with the screen on it, its keys and mouse before it, and
/// a card with the maker's sign beside it.
pub(crate) fn pear_computer(m: &mut Maker, y: f32) {
    let (case, dark) = (tint(0xd9d3c1), tint(0x55524b));
    let x = -0.17;
    let boxed = |m: &mut Maker, c: Tint, [lo, hi]: [[f32; 3]; 2]| {
        let from_shelf = |[u, v, z]: [f32; 3]| [x + u, y + v, z];
        m.block(S::Plain, c, from_shelf(lo), from_shelf(hi));
    };
    boxed(m, case, [[-0.2, 0.006, 0.02], [0.2, 0.09, 0.34]]);
    boxed(
        m,
        shade(case, 0.6),
        [[-0.19, 0.0, 0.03], [0.19, 0.006, 0.33]],
    );
    // The slot for a disk, and the lamp that says it is on.
    boxed(m, dark, [[0.06, 0.055, 0.34], [0.165, 0.061, 0.342]]);
    boxed(m, dark, [[0.1, 0.05, 0.34], [0.125, 0.066, 0.3415]]);
    boxed(
        m,
        tint(0x4fd05a),
        [[0.17, 0.02, 0.34], [0.178, 0.024, 0.342]],
    );
    // The screen on its foot: a deep box that is narrower behind.
    boxed(
        m,
        shade(case, 0.8),
        [[-0.1, 0.09, 0.08], [0.1, 0.108, 0.28]],
    );
    boxed(m, case, [[-0.13, 0.13, 0.03], [0.13, 0.37, 0.16]]);
    boxed(m, case, [[-0.185, 0.108, 0.16], [0.185, 0.412, 0.31]]);
    boxed(
        m,
        shade(case, 0.55),
        [[-0.16, 0.148, 0.31], [0.16, 0.396, 0.312]],
    );
    let shown = m.dice.pick(&[Programme::Files, Programme::Table]);
    let from = m.out.patches.len();
    m.picture(
        S::OnAir(shown),
        [1.2, 1.25, 1.3],
        [[x - 0.152, y + 0.156], [x + 0.152, y + 0.388]],
        0.314,
        [0.0, 0.0, 1.0, 1.0],
    );
    m.glow(from);
    // The sign is printed on the case and under the screen: its paper takes the case's colour.
    let paper = tint(pear::PAPER);
    let on_case = [0, 1, 2].map(|k| case[k] / paper[k]);
    for (u, v, high, z) in [
        (-0.165, 0.018, 0.052, 0.3405),
        (-0.012, 0.114, 0.028, 0.3105),
    ] {
        let lo = [x + u, y + v];
        let hi = [lo[0] + high, lo[1] + high];
        m.picture(S::Pear, on_case, [lo, hi], z, pear::PEAR_ONLY);
    }
    // Rows of keys, a little higher behind.
    boxed(m, case, [[-0.2, 0.0, 0.37], [0.2, 0.018, 0.49]]);
    for row in 0..4 {
        let (z, up) = (0.38 + 0.026 * row as f32, 0.028 - 0.002 * row as f32);
        let long = if row == 3 { 0.1 } else { 0.185 };
        let keys = if row == 3 { 1 } else { 14 };
        let each = 2.0 * long / keys as f32;
        for k in 0..keys {
            let u = -long + each * k as f32;
            boxed(
                m,
                shade(case, 1.1),
                [[u + 0.0015, 0.018, z], [u + each - 0.0015, up, z + 0.022]],
            );
        }
    }
    boxed(m, case, [[0.245, 0.0, 0.39], [0.3, 0.026, 0.48]]);
    boxed(
        m,
        shade(case, 0.85),
        [[0.252, 0.026, 0.395], [0.293, 0.028, 0.42]],
    );
    // The card.
    let (lo, hi) = ([0.17, y], [0.47, y + 0.3]);
    m.block(
        S::Plain,
        tint(0x3a3c42),
        [lo[0], lo[1], 0.2],
        [hi[0], hi[1], 0.215],
    );
    let inner = [
        [lo[0] + 0.008, lo[1] + 0.008],
        [hi[0] - 0.008, hi[1] - 0.008],
    ];
    m.picture(S::Pear, [1.0; 3], inner, 0.2165, [0.0, 0.0, 1.0, 1.0]);
}

/// A camera: a bellows on its board, or a little one with a flash.
fn camera(m: &mut Maker, [x, y, z]: [f32; 3]) {
    let (black, brass) = (tint(0x1b1a1a), tint(BRASS));
    if year(m) < YearCe(1935.0) {
        let wood = tint(0x7a4524);
        m.block(
            S::Wood,
            wood,
            [x - 0.08, y, z - 0.09],
            [x + 0.08, y + 0.016, z + 0.1],
        );
        m.block(
            S::Wood,
            wood,
            [x - 0.08, y + 0.016, z - 0.09],
            [x + 0.08, y + 0.19, z - 0.06],
        );
        for k in 0..4 {
            let (k, half) = (k as f32, 0.068 - 0.008 * k as f32);
            let z = z - 0.06 + 0.028 * k;
            m.block(
                S::Plain,
                black,
                [x - half, y + 0.1 - half, z],
                [x + half, y + 0.1 + half, z + 0.02],
            );
        }
        m.block(
            S::Wood,
            wood,
            [x - 0.05, y + 0.016, z + 0.05],
            [x + 0.05, y + 0.16, z + 0.065],
        );
        bar(
            m,
            brass,
            [[x, y + 0.1, z + 0.065], [x, y + 0.1, z + 0.11]],
            [0.028, 0.03],
        );
        return;
    }
    let body = tint(m.dice.pick(&[0x1d1d1f, 0xb9bdc0]));
    m.block(
        S::Plain,
        black,
        [x - 0.07, y, z - 0.02],
        [x + 0.07, y + 0.07, z + 0.02],
    );
    m.block(
        S::Plain,
        body,
        [x - 0.07, y + 0.055, z - 0.021],
        [x + 0.07, y + 0.085, z + 0.021],
    );
    m.block(
        S::Plain,
        body,
        [x - 0.025, y + 0.085, z - 0.02],
        [x + 0.025, y + 0.105, z + 0.02],
    );
    bar(
        m,
        tint(0x2a2a2c),
        [[x, y + 0.04, z + 0.02], [x, y + 0.04, z + 0.07]],
        [0.032, 0.029],
    );
    m.block(
        S::Plain,
        brass,
        [x + 0.075, y, z - 0.02],
        [x + 0.11, y + 0.05, z + 0.02],
    );
}

/// A bucket of cut flowers.
fn flowers(m: &mut Maker, [x, y, z]: [f32; 3]) {
    let pail = if year(m) < YearCe(1960.0) {
        tint(0x8d9499)
    } else {
        tint(0x3f5f4c)
    };
    m.turned(
        S::Plain,
        pail,
        [x, y, z],
        9,
        &[[0.08, 0.0], [0.115, 0.22], [0.1, 0.22], [0.0, 0.18]],
    );
    let (c, leaf) = (tint(m.dice.pick(&BLOOMS)), tint(0x3f7a34));
    m.turned(
        S::Plain,
        leaf,
        [x, y + 0.2, z],
        7,
        &[[0.05, 0.0], [0.14, 0.12], [0.09, 0.2], [0.0, 0.2]],
    );
    for k in 0..7 {
        let (t, r) = (k as f32 * 2.4, 0.045 * (k as f32).sqrt());
        let up = y + 0.41 - r * 0.6 + 0.03 * m.dice.roll();
        let c = shade(c, m.dice.between(0.85, 1.15));
        ball(m, c, [x + r * t.cos(), up, z + r * t.sin()], 0.03);
    }
}

/// A flask of scent or a pot of paint for the face.
fn scent(m: &mut Maker, [x, y, z]: [f32; 3]) {
    let c = tint(
        m.dice
            .pick(&[0xe9b0b8, 0xe8c67a, 0x9ab8c9, 0xb090c0, 0xf0ece4, 0x2a2a30]),
    );
    let w = m.dice.between(0.022, 0.034);
    let h = m.dice.between(0.05, 0.11);
    m.block(
        S::Plain,
        c,
        [x - w, y, z - 0.015],
        [x + w, y + h, z + 0.015],
    );
    m.block(
        S::Plain,
        tint(BRASS),
        [x - w * 0.4, y + h, z - 0.009],
        [x + w * 0.4, y + h + 0.03, z + 0.009],
    );
}

/// Big chairs before a long looking glass on the wall, `w` wide.
pub(crate) fn barber(m: &mut Maker, w: f32) {
    let (wood, marble) = (m.style.wood, tint(0xe6e3dc));
    m.mid(S::Wood, wood, w, [0.55, 0.28], [0.0, 0.34]);
    m.mid(S::Plain, marble, w, [0.83, 0.03], [0.0, 0.38]);
    let n = (w / 1.25).floor().max(1.0) as i32;
    let red = tint(m.dice.pick(&[0x7c2028, 0x20304a, 0x1c1c1e, 0x2f5a4a]));
    for k in 0..n {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * w / n as f32;
        // The glass gives back the pale room and the lamps.
        m.block(S::Wood, wood, [x - 0.44, 1.0, 0.0], [x + 0.44, 2.05, 0.03]);
        m.block(
            S::Plain,
            tint(0xc4d2d6),
            [x - 0.4, 1.04, 0.03],
            [x + 0.4, 2.01, 0.032],
        );
        m.block(
            S::Plain,
            tint(0xdfe8ea),
            [x - 0.2, 1.04, 0.032],
            [x + 0.02, 2.01, 0.033],
        );
        for j in 0..4 {
            scent(m, [x - 0.24 + 0.15 * j as f32, 0.86, 0.14]);
        }
        // The one in use is swung round from the glass, a little toward the street.
        if k == n / 2 {
            swung(m, [x, 1.15], if x > 0.3 { -0.7 } else { 0.7 }, red);
        } else {
            barber_chair(m, x, 1.15, red);
        }
    }
    m.solid(w, [0.0, 2.05], [0.0, 0.4]);
}

/// A barber's chair at (`x`, `z`) turned `aside` (radians) from facing the street, with places for
/// whoever sits in it and whoever stands behind it.
fn swung(m: &mut Maker, [x, z]: [f32; 2], aside: f32, c: Tint) {
    let from = m.out.patches.len();
    barber_chair(m, 0.0, 0.0, c);
    let faces = Vec2::new(aside.sin(), aside.cos());
    let stand = Stand {
        at: Vec3::new(x, 0.0, z),
        front: -faces,
    };
    for p in &mut m.out.patches[from..] {
        p.at = p.at.map(|v| stand.place(v));
        p.normal = p.normal.map(|v| stand.turn(v));
    }
    let (seat, back) = (0.56, 0.1);
    m.faces([x, z], faces, To::Chair { seat, back });
    let behind = Vec2::new(x, z) - 0.6 * faces;
    m.faces(behind.into(), faces, To::Tend(Vec3::new(0.56, 1.32, 0.0)));
}

/// A chair on a pillar with a rest for the feet, its back to the street.
fn barber_chair(m: &mut Maker, x: f32, z: f32, c: Tint) {
    let chrome = tint(if year(m) < YearCe(1925.0) {
        BRASS
    } else {
        CHROME
    });
    m.turned(
        S::Plain,
        chrome,
        [x, 0.0, z],
        12,
        &[[0.27, 0.0], [0.25, 0.05], [0.06, 0.09], [0.06, 0.42]],
    );
    m.block(
        S::Plain,
        c,
        [x - 0.27, 0.42, z - 0.22],
        [x + 0.27, 0.56, z + 0.24],
    );
    m.block(
        S::Plain,
        c,
        [x - 0.26, 0.56, z + 0.2],
        [x + 0.26, 1.16, z + 0.32],
    );
    m.block(
        S::Plain,
        c,
        [x - 0.13, 1.19, z + 0.22],
        [x + 0.13, 1.36, z + 0.31],
    );
    m.block(
        S::Plain,
        chrome,
        [x - 0.02, 1.1, z + 0.25],
        [x + 0.02, 1.2, z + 0.28],
    );
    for s in [-1.0_f32, 1.0] {
        let x = x + s * 0.3;
        m.block(
            S::Plain,
            chrome,
            [x - 0.03, 0.5, z - 0.22],
            [x + 0.03, 0.72, z + 0.24],
        );
        m.block(
            S::Plain,
            c,
            [x - 0.04, 0.72, z - 0.24],
            [x + 0.04, 0.77, z + 0.24],
        );
    }
    m.block(
        S::Plain,
        chrome,
        [x - 0.2, 0.18, z - 0.56],
        [x + 0.2, 0.22, z - 0.4],
    );
}

/// The clerks' counter of a bank, `w` wide, with bars or a glass before each.
pub(crate) fn tellers(m: &mut Maker, w: f32) {
    let (wood, brass) = (m.style.wood, tint(BRASS));
    let panels = (w / 0.6).round().max(1.0) as u32;
    m.cabinet(wood, w, [0.0, 1.02], 0.5, panels, 1);
    m.mid(
        S::Plain,
        tint(0xd8d4ca),
        w + 0.06,
        [1.02, 0.04],
        [-0.02, 0.58],
    );
    goods::counter_places(m, w, (1.06, [0.0, 0.58]));
    let n = (w / 1.1).floor().max(1.0) as i32;
    let barred = year(m) < YearCe(1960.0);
    m.mid(S::Wood, wood, w, [1.98, 0.08], [0.22, 0.08]);
    for k in 0..=n {
        let x = -w / 2.0 + 0.04 + (w - 0.08) * k as f32 / n as f32;
        m.block(S::Wood, wood, [x - 0.04, 1.06, 0.22], [x + 0.04, 1.98, 0.3]);
    }
    for k in 0..n {
        let step = (w - 0.08) / n as f32;
        let x = -w / 2.0 + 0.04 + step * (k as f32 + 0.5);
        if barred {
            for b in 0..7 {
                let x = x + (b as f32 - 3.0) * step * 0.12;
                bar(m, brass, [[x, 1.26, 0.26], [x, 1.98, 0.26]], [0.008, 0.008]);
            }
            m.block(
                S::Plain,
                brass,
                [x - step * 0.42, 1.24, 0.25],
                [x + step * 0.42, 1.27, 0.27],
            );
        } else {
            let from = m.out.patches.len();
            m.block(
                S::Plain,
                [0.9, 1.1, 1.3],
                [x - 0.13, 1.1, 0.06],
                [x + 0.13, 1.32, 0.08],
            );
            m.glow(from);
        }
        m.block(
            S::Plain,
            tint(0x2f5a3a),
            [x - 0.1, 2.0, 0.3],
            [x + 0.1, 2.05, 0.305],
        );
    }
    m.solid(w, [0.0, 2.05], [0.0, 0.58]);
}

/// The round steel door of a strongroom in the wall.
pub(crate) fn vault(m: &mut Maker) {
    let (steel, dark, brass) = (tint(0xa9b0b5), tint(0x5a6166), tint(BRASS));
    let y = 1.15;
    let ring = |r: f32, z: f32| -> Vec<Vec3> {
        (0..24)
            .map(|k| k as f32 / 24.0 * TAU)
            .map(|t| Vec3::new(r * t.cos(), y - r * t.sin(), z))
            .collect()
    };
    m.mid(S::Plain, shade(steel, 0.7), 2.1, [0.05, 2.2], [0.0, 0.03]);
    let door = [
        ring(0.95, 0.03),
        ring(0.95, 0.1),
        ring(0.82, 0.1),
        ring(0.8, 0.16),
        ring(0.0, 0.16),
    ];
    skin(S::Plain, steel, &door, &mut m.out.patches);
    let hub = [ring(0.3, 0.16), ring(0.28, 0.19), ring(0.0, 0.19)];
    skin(S::Plain, dark, &hub, &mut m.out.patches);
    for k in 0..12 {
        let t = k as f32 / 12.0 * TAU;
        let at = |z: f32| [0.88 * t.cos(), y + 0.88 * t.sin(), z];
        bar(m, dark, [at(0.1), at(0.125)], [0.03, 0.028]);
    }
    for k in 0..5 {
        let t = k as f32 / 5.0 * TAU + 0.3;
        let at = |r: f32| [r * t.cos(), y + r * t.sin(), 0.24];
        bar(m, brass, [at(0.03), at(0.36)], [0.016, 0.014]);
        ball(m, brass, [at(0.38)[0], at(0.38)[1] - 0.03, 0.24], 0.03);
    }
    bar(m, brass, [[0.0, y, 0.18], [0.0, y, 0.27]], [0.06, 0.05]);
}

/// A dentist's or a doctor's chair with its lamp and its tray, side on to the street.
pub(crate) fn surgery_chair(m: &mut Maker) {
    let c = tint(m.dice.pick(&[0x2f6a6a, 0x5a2a28, 0x34506e, 0x9ac0b8]));
    let steel = tint(if year(m) < YearCe(1925.0) {
        BRASS
    } else {
        CHROME
    });
    let z = 0.45;
    m.turned(
        S::Plain,
        steel,
        [0.0, 0.0, z],
        12,
        &[[0.3, 0.0], [0.28, 0.05], [0.08, 0.1], [0.08, 0.45]],
    );
    bar(m, c, [[-0.32, 0.56, z], [0.2, 0.52, z]], [0.13, 0.13]);
    bar(m, c, [[-0.3, 0.56, z], [-0.72, 1.12, z]], [0.13, 0.1]);
    bar(m, c, [[-0.74, 1.14, z], [-0.86, 1.3, z]], [0.07, 0.06]);
    bar(m, c, [[0.22, 0.52, z], [0.72, 0.26, z]], [0.11, 0.08]);
    for s in [-1.0_f32, 1.0] {
        let z = z + s * 0.24;
        bar(m, steel, [[-0.3, 0.74, z], [0.06, 0.74, z]], [0.03, 0.03]);
        bar(m, steel, [[-0.1, 0.5, z], [-0.1, 0.74, z]], [0.018, 0.018]);
    }
    let (seat, back) = (0.6, 0.62);
    m.faces([-0.22, z], Vec2::X, To::Chair { seat, back });
    // Beyond it, so that both are seen from the street.
    m.faces([-0.55, -0.1], Vec2::Y, To::Tend(Vec3::new(0.52, 1.28, 0.0)));
    // The lamp on its arm.
    bar(
        m,
        steel,
        [[0.55, 0.0, z - 0.3], [0.55, 1.75, z - 0.3]],
        [0.03, 0.022],
    );
    bar(
        m,
        steel,
        [[0.55, 1.75, z - 0.3], [-0.3, 1.95, z]],
        [0.02, 0.016],
    );
    let from = m.out.patches.len();
    m.turned(
        S::Plain,
        [1.8, 1.7, 1.4],
        [-0.3, 1.8, z],
        12,
        &[[0.0, 0.0], [0.13, 0.0]],
    );
    m.glow(from);
    m.turned(
        S::Plain,
        steel,
        [-0.3, 1.8, z],
        12,
        &[[0.14, 0.0], [0.12, 0.1], [0.03, 0.15], [0.0, 0.15]],
    );
    bar(
        m,
        steel,
        [[0.55, 1.05, z - 0.3], [0.1, 1.05, z + 0.02]],
        [0.016, 0.014],
    );
    m.block(
        S::Plain,
        tint(0xe4e8ea),
        [-0.1, 1.05, z - 0.1],
        [0.24, 1.07, z + 0.14],
    );
    m.solid(1.5, [0.0, 1.2], [z - 0.3, z + 0.3]);
}

/// A bicycle, side on, its wheels on the floor or hung with them at the height it is put at.
pub(crate) fn bicycle(m: &mut Maker, z: f32) {
    let c = tint(
        m.dice
            .pick(&[0xb23a2e, 0x1d1d1f, 0x2f6a8a, 0x3f7a4c, 0xe3a52e, 0xd8dcde]),
    );
    let (tyre, steel, r) = (tint(0x1a1a1b), tint(CHROME), 0.33);
    let (back, front) = ([-0.5, r, z], [0.52, r, z]);
    for hub in [back, front] {
        hoop(m, tyre, hub, r - 0.015, 0.016);
        for k in 0..8 {
            let t = k as f32 / 8.0 * TAU;
            let rim = [
                hub[0] + (r - 0.03) * t.cos(),
                hub[1] + (r - 0.03) * t.sin(),
                z,
            ];
            bar(m, steel, [hub, rim], [0.003, 0.003]);
        }
    }
    let (pedals, seat, head) = ([-0.06, 0.3, z], [-0.2, 0.82, z], [0.36, 0.86, z]);
    let low = [0.39, 0.72, z];
    for pair in [
        [pedals, seat],
        [seat, head],
        [pedals, low],
        [back, pedals],
        [back, seat],
        [head, front],
    ] {
        bar(m, c, pair, [0.015, 0.015]);
    }
    bar(m, steel, [seat, [-0.23, 0.95, z]], [0.012, 0.012]);
    bar(
        m,
        tint(0x2a1a12),
        [[-0.36, 0.96, z], [-0.1, 0.97, z]],
        [0.05, 0.02],
    );
    bar(m, steel, [head, [0.35, 0.99, z]], [0.013, 0.013]);
    bar(
        m,
        steel,
        [[0.36, 0.99, z - 0.24], [0.36, 0.99, z + 0.24]],
        [0.012, 0.012],
    );
    bar(
        m,
        steel,
        [[-0.06, 0.3, z + 0.02], [-0.06, 0.3, z + 0.03]],
        [0.09, 0.09],
    );
    bar(
        m,
        steel,
        [[-0.06, 0.3, z + 0.05], [0.04, 0.17, z + 0.05]],
        [0.01, 0.01],
    );
}

/// A washing machine or a drier in a row along the wall, `w` wide, with their round doors.
pub(crate) fn washers(m: &mut Maker, w: f32) {
    let n = (w / 0.72).floor().max(1.0) as i32;
    for (row, k) in (0..2).flat_map(|r| (0..n).map(move |k| (r, k))) {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * 0.72;
        let y = 0.06 + 0.95 * row as f32;
        let c = tint(if row == 0 { 0xe9ecec } else { 0xd5dadc });
        m.block(S::Plain, c, [x - 0.34, y, 0.0], [x + 0.34, y + 0.9, 0.62]);
        m.block(
            S::Plain,
            tint(0x3a5f7a),
            [x - 0.3, y + 0.76, 0.62],
            [x + 0.3, y + 0.86, 0.625],
        );
        let ring = |r: f32, z: f32| -> Vec<Vec3> {
            (0..16)
                .map(|k| k as f32 / 16.0 * TAU)
                .map(|t| Vec3::new(x + r * t.cos(), y + 0.4 - r * t.sin(), z))
                .collect()
        };
        let rim = [ring(0.24, 0.62), ring(0.24, 0.65), ring(0.19, 0.655)];
        skin(S::Plain, tint(CHROME), &rim, &mut m.out.patches);
        let wash = tint(m.dice.pick(&[0x26323a, 0x4a6a8a, 0x8a5a5a, 0x7a8a5a]));
        skin(
            S::Plain,
            wash,
            &[ring(0.19, 0.653), ring(0.0, 0.64)],
            &mut m.out.patches,
        );
    }
    m.solid(w, [0.0, 1.95], [0.0, 0.66]);
    goods::before_goods(m, w, 0.66);
}

/// A desk with a chair on either side, a screen or a book of tickets, and a globe on it.
pub(crate) fn desk(m: &mut Maker) {
    m.table(1.3, 0.7, 0.74, 0.0);
    let (wood, t) = (m.style.wood, year(m));
    m.mid(S::Wood, wood, 1.2, [0.2, 0.5], [0.08, 0.02]);
    m.block(
        S::Plain,
        tint(0xf0ece0),
        [-0.2, 0.74, 0.3],
        [0.1, 0.75, 0.52],
    );
    let foot = [0.44, 0.74, 0.3];
    m.turned(
        S::Plain,
        tint(BRASS),
        foot,
        10,
        &[[0.07, 0.0], [0.012, 0.02], [0.012, 0.07]],
    );
    m.turned(
        S::Plain,
        tint(0x3a6f9a),
        [0.44, 0.8, 0.3],
        12,
        &[
            [0.0, 0.0],
            [0.08, 0.04],
            [0.115, 0.115],
            [0.08, 0.19],
            [0.0, 0.23],
        ],
    );
    let telephone = tint(if t < YearCe(1965.0) {
        0x17171a
    } else {
        0xb23a2e
    });
    if t >= YearCe(1900.0) {
        m.block(S::Plain, telephone, [-0.52, 0.74, 0.25], [-0.36, 0.8, 0.42]);
        m.block(S::Plain, telephone, [-0.55, 0.81, 0.3], [-0.33, 0.84, 0.35]);
    }
    let c = m.style.cloth[1];
    for (z, back) in [(-0.45, false), (0.9, true)] {
        m.chair(0.0, z, back, c);
    }
    let table = Table {
        top: 0.74,
        edge: 0.24,
    };
    let (seat, keys) = (0.47, None);
    m.perch([0.0, -0.24], To::Desk { seat, table, keys });
    m.faces([0.0, 1.11], Vec2::NEG_Y, To::Sit(0.47));
}

/// A gramophone with a brass horn, on a cabinet.
pub(crate) fn gramophone(m: &mut Maker) {
    let (wood, brass) = (m.style.wood, tint(BRASS));
    m.cabinet(wood, 0.6, [0.0, 0.75], 0.5, 1, 1);
    m.block(
        S::Wood,
        shade(wood, 1.1),
        [-0.2, 0.75, 0.06],
        [0.2, 0.93, 0.44],
    );
    m.turned(
        S::Plain,
        tint(0x151517),
        [0.0, 0.93, 0.26],
        16,
        &[[0.15, 0.0], [0.15, 0.014], [0.0, 0.014]],
    );
    bar(
        m,
        brass,
        [[0.0, 0.95, 0.06], [0.0, 1.22, 0.05]],
        [0.02, 0.03],
    );
    let ring = |r: f32, y: f32, z: f32| -> Vec<Vec3> {
        (0..12)
            .map(|k| k as f32 / 12.0 * TAU)
            .map(|t| Vec3::new(r * t.cos(), y - r * t.sin() * 0.85, z - r * t.sin() * 0.5))
            .collect()
    };
    let horn = [
        ring(0.03, 1.22, 0.05),
        ring(0.07, 1.3, 0.14),
        ring(0.15, 1.38, 0.26),
        ring(0.29, 1.44, 0.38),
    ];
    let from = m.out.patches.len();
    skin(S::Plain, brass, &horn, &mut m.out.patches);
    // The bell is seen from inside too.
    let inside: Vec<_> = m.out.patches[from..]
        .iter()
        .map(|p| {
            let mut p = *p;
            p.at.reverse();
            p.uv.reverse();
            p.normal = p.normal.map(|n| -n);
            p.normal.reverse();
            p.colour = shade(brass, 0.7);
            p
        })
        .collect();
    m.out.patches.extend(inside);
    m.solid(0.6, [0.0, 1.5], [0.0, 0.6]);
}

/// A bin of records to leaf through, `w` wide.
pub(crate) fn record_bin(m: &mut Maker, w: f32) {
    let wood = m.style.wood;
    m.legs(wood, w, 0.0, 0.7, 0.62, 0.06);
    m.mid(S::Wood, wood, w, [0.6, 0.04], [0.0, 0.7]);
    m.mid(S::Wood, wood, w, [0.64, 0.24], [0.68, 0.02]);
    m.mid(S::Wood, wood, w, [0.64, 0.3], [0.0, 0.02]);
    let n = (w / 0.36).floor().max(1.0) as i32;
    for (k, r) in (0..n).flat_map(|k| (0..9).map(move |r| (k, r))) {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * w / n as f32;
        let c = tint(m.dice.pick(&CLOTHS));
        let (z, up) = (0.07 + 0.065 * r as f32, m.dice.between(0.27, 0.33));
        m.block(
            S::Plain,
            c,
            [x - 0.15, 0.64, z],
            [x + 0.15, 0.64 + up, z + 0.012],
        );
    }
    m.solid(w, [0.0, 1.0], [0.0, 0.7]);
}

/// Clothes on a rail, `w` wide.
pub(crate) fn rail(m: &mut Maker, w: f32) {
    let steel = tint(if year(m) < YearCe(1930.0) {
        BRASS
    } else {
        CHROME
    });
    let (y, z) = (1.5, 0.25);
    bar(
        m,
        steel,
        [[-w / 2.0, y, z], [w / 2.0, y, z]],
        [0.014, 0.014],
    );
    for s in [-1.0_f32, 1.0] {
        let x = s * (w / 2.0 - 0.02);
        bar(m, steel, [[x, 0.0, z], [x, y, z]], [0.016, 0.014]);
        bar(
            m,
            steel,
            [[x, 0.03, z - 0.22], [x, 0.03, z + 0.22]],
            [0.016, 0.016],
        );
    }
    let n = ((w - 0.16) / 0.085) as i32;
    let mut c = tint(m.dice.pick(&CLOTHS));
    for k in 0..n {
        if m.dice.chance(0.45) {
            c = tint(m.dice.pick(&CLOTHS));
        }
        let x = -w / 2.0 + 0.1 + 0.085 * k as f32;
        let long = m.dice.between(0.7, 1.05);
        m.block(
            S::Cloth,
            c,
            [x - 0.025, y - 0.08 - long, z - 0.2],
            [x + 0.025, y - 0.08, z + 0.2],
        );
        m.block(
            S::Cloth,
            c,
            [x - 0.02, y - 0.08, z - 0.09],
            [x + 0.02, y - 0.03, z + 0.09],
        );
    }
    m.solid(w, [0.0, 1.55], [0.0, 0.5]);
}

/// A dressmaker's figure in a dress or a coat.
pub(crate) fn figure(m: &mut Maker) {
    let (c, skirt) = (
        tint(m.dice.pick(&CLOTHS)),
        year(m) < YearCe(1965.0) || m.dice.chance(0.4),
    );
    let wood = tint(0x4a3020);
    m.turned(
        S::Wood,
        wood,
        [0.0, 0.0, 0.3],
        9,
        &[[0.17, 0.0], [0.15, 0.03], [0.02, 0.06], [0.02, 0.8]],
    );
    let hem = if year(m) < YearCe(1920.0) { 0.12 } else { 0.5 };
    if skirt {
        let wide = if year(m) < YearCe(1910.0) { 0.36 } else { 0.24 };
        m.turned(
            S::Cloth,
            c,
            [0.0, 0.0, 0.3],
            14,
            &[[wide, hem], [wide * 0.8, 0.7], [0.125, 1.04]],
        );
    } else {
        m.turned(
            S::Cloth,
            shade(c, 0.6),
            [0.0, 0.0, 0.3],
            12,
            &[[0.13, 0.3], [0.16, 0.85], [0.13, 1.04]],
        );
    }
    let body = [
        [0.12, 1.03],
        [0.15, 1.14],
        [0.165, 1.28],
        [0.15, 1.42],
        [0.05, 1.49],
        [0.045, 1.55],
        [0.0, 1.56],
    ];
    m.turned(S::Cloth, c, [0.0, 0.0, 0.3], 14, &body);
    m.turned(
        S::Plain,
        tint(BRASS),
        [0.0, 1.55, 0.3],
        7,
        &[[0.02, 0.0], [0.03, 0.03], [0.0, 0.07]],
    );
    m.solid(0.5, [0.0, 1.6], [0.05, 0.55]);
}

/// Pigeonholes full of forms and telegrams, `w` wide.
pub(crate) fn pigeonholes(m: &mut Maker, w: f32) {
    m.case(w, 2.0, 0.28, 8);
    let n = (w / 0.24).floor().max(1.0) as i32;
    for (r, k) in (0..8).flat_map(|r| (0..n).map(move |k| (r, k))) {
        let step = w / n as f32;
        let x = -w / 2.0 + step * (k as f32 + 0.5);
        let y = 0.085 + 0.239 * r as f32;
        if k > 0 {
            let x = x - step / 2.0;
            m.block(
                S::Wood,
                m.style.wood,
                [x - 0.006, y, 0.0],
                [x + 0.006, y + 0.21, 0.27],
            );
        }
        if m.dice.chance(0.8) {
            let (paper, h) = (
                tint(m.dice.pick(&[0xf0e6c8, 0xe6d2a0, 0xf4f0e6])),
                m.dice.between(0.02, 0.14),
            );
            m.block(
                S::Plain,
                paper,
                [x - 0.08, y, 0.05],
                [x + 0.08, y + h, 0.25],
            );
        }
    }
}

/// A typewriter on the counter with a sheet in it.
pub(crate) fn typewriter(m: &mut Maker) {
    let (black, y) = (tint(0x17171a), COUNTER_M);
    m.mid(S::Plain, black, 0.36, [y, 0.05], [0.12, 0.34]);
    m.mid(S::Plain, black, 0.34, [y + 0.05, 0.11], [0.12, 0.16]);
    bar(
        m,
        shade(black, 1.6),
        [[-0.21, y + 0.18, 0.17], [0.21, y + 0.18, 0.17]],
        [0.026, 0.026],
    );
    m.mid(
        S::Plain,
        tint(0xf4f0e4),
        0.22,
        [y + 0.18, 0.15],
        [0.15, 0.004],
    );
    for (r, k) in (0..3).flat_map(|r| (0..9).map(move |k| (r, k))) {
        let (x, z) = (-0.14 + 0.035 * k as f32, 0.44 - 0.045 * r as f32);
        let up = y + 0.055 + 0.018 * r as f32;
        m.block(
            S::Plain,
            tint(0xe8e2d0),
            [x - 0.011, up, z - 0.011],
            [x + 0.011, up + 0.012, z + 0.011],
        );
    }
}

/// A telegraph key and its sounder with a reel of tape.
pub(crate) fn telegraph(m: &mut Maker) {
    let (y, brass) = (COUNTER_M, tint(BRASS));
    m.block(S::Wood, m.style.wood, [-0.2, y, 0.2], [0.2, y + 0.03, 0.45]);
    bar(
        m,
        brass,
        [[-0.14, y + 0.06, 0.34], [0.05, y + 0.065, 0.34]],
        [0.01, 0.008],
    );
    m.turned(
        S::Plain,
        tint(0x17171a),
        [-0.15, y + 0.065, 0.34],
        9,
        &[[0.03, 0.0], [0.03, 0.014], [0.0, 0.016]],
    );
    for x in [0.08, 0.15] {
        m.turned(
            S::Plain,
            tint(0x2f5a3a),
            [x, y + 0.03, 0.34],
            9,
            &[[0.026, 0.0], [0.026, 0.09], [0.0, 0.09]],
        );
    }
    hoop(m, tint(0xf0e6c8), [0.12, y + 0.2, 0.26], 0.06, 0.016);
}

/// Two tall flasks of coloured water, a chemist's sign.
pub(crate) fn carboys(m: &mut Maker) {
    let y = COUNTER_M;
    for (x, c) in [(-0.16, [0.75, 0.06, 0.05]), (0.16, [0.05, 0.3, 0.6])] {
        m.turned(
            S::Plain,
            c,
            [x, y, 0.3],
            12,
            &[
                [0.05, 0.0],
                [0.03, 0.03],
                [0.1, 0.12],
                [0.11, 0.2],
                [0.035, 0.3],
                [0.03, 0.34],
            ],
        );
        m.turned(
            S::Plain,
            tint(BRASS),
            [x, y + 0.34, 0.3],
            9,
            &[[0.034, 0.0], [0.02, 0.06], [0.0, 0.1]],
        );
    }
}

/// A camera on three legs before a painted cloth and a chair to sit for it.
pub(crate) fn studio(m: &mut Maker) {
    let sky = tint(0x8a97a0);
    m.mid(S::Cloth, sky, 1.7, [0.02, 2.1], [0.02, 0.01]);
    m.block(
        S::Cloth,
        shade(sky, 0.7),
        [-0.85, 0.02, 0.031],
        [0.85, 0.75, 0.034],
    );
    m.block(
        S::Cloth,
        shade(sky, 1.25),
        [0.25, 0.75, 0.031],
        [0.6, 1.8, 0.034],
    );
    let c = m.style.cloth[0];
    m.chair(0.0, 0.55, false, c);
    let (x, z) = (-0.75, 1.5);
    let wood = tint(0x7a4524);
    for t in [0.4_f32, 2.5, 4.6] {
        let foot = [x + 0.32 * t.cos(), 0.0, z + 0.32 * t.sin()];
        bar(m, wood, [foot, [x, 1.2, z]], [0.018, 0.014]);
    }
    m.block(
        S::Wood,
        wood,
        [x - 0.14, 1.2, z - 0.02],
        [x + 0.14, 1.52, z + 0.2],
    );
    m.block(
        S::Plain,
        tint(0x1b1a1a),
        [x - 0.1, 1.24, z - 0.14],
        [x + 0.1, 1.48, z - 0.02],
    );
    bar(
        m,
        tint(BRASS),
        [[x, 1.36, z - 0.14], [x, 1.36, z - 0.24]],
        [0.05, 0.055],
    );
    m.block(
        S::Cloth,
        tint(0x17171a),
        [x - 0.17, 1.1, z + 0.18],
        [x + 0.17, 1.56, z + 0.24],
    );
}

/// A model airliner hung from the ceiling, its foot at the height it is hung at.
pub(crate) fn airliner(m: &mut Maker) {
    let (white, red, z) = (
        tint(0xf0f0ec),
        tint(m.dice.pick(&[0xb23a2e, 0x2f5f8a, 0xe3a52e])),
        0.4,
    );
    bar(m, white, [[-0.5, 0.0, z], [0.38, 0.0, z]], [0.05, 0.065]);
    bar(m, white, [[0.38, 0.0, z], [0.54, -0.01, z]], [0.065, 0.015]);
    m.block(
        S::Plain,
        red,
        [-0.5, -0.008, z + 0.05],
        [0.4, 0.012, z + 0.066],
    );
    m.block(
        S::Plain,
        white,
        [-0.12, -0.03, z - 0.55],
        [0.08, -0.018, z + 0.55],
    );
    m.block(
        S::Plain,
        red,
        [-0.52, 0.0, z - 0.008],
        [-0.4, 0.2, z + 0.008],
    );
    m.block(
        S::Plain,
        white,
        [-0.5, 0.02, z - 0.2],
        [-0.41, 0.03, z + 0.2],
    );
    for s in [-1.0, 1.0] {
        bar(
            m,
            tint(CHROME),
            [[-0.08, -0.06, z + s * 0.26], [0.1, -0.06, z + s * 0.26]],
            [0.028, 0.03],
        );
    }
    bar(
        m,
        tint(0x3a3a3c),
        [[0.0, 0.05, z], [0.0, 0.5, z]],
        [0.002, 0.002],
    );
}

/// A row of plain chairs along a wall to wait on, `w` wide, with a low table of papers.
pub(crate) fn waiting(m: &mut Maker, w: f32) {
    let n = (w / 0.62).floor().max(1.0) as i32;
    let c = m.style.cloth[2];
    for k in 0..n {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * 0.62;
        m.chair(x, 0.06, false, c);
        m.perch([x, 0.27], To::Sit(0.47));
    }
}

/// The soft light over a dressing table.
pub(crate) fn vanity(m: &mut Maker, w: f32) {
    m.mid(S::Plain, tint(0xd8e2e4), w, [1.05, 0.95], [0.0, 0.02]);
    let from = m.out.patches.len();
    let n = (w / 0.3) as i32;
    for k in 0..n {
        let x = (k as f32 - (n - 1) as f32 / 2.0) * 0.3;
        ball(m, SOFT_WHITE, [x, 2.02, 0.05], 0.035);
    }
    m.glow(from);
    m.mid(S::Plain, tint(0xf2e8e4), w, [0.78, 0.04], [0.0, 0.42]);
    m.mid(S::Plain, tint(0xe6d4d0), w, [0.0, 0.78], [0.0, 0.36]);
    fill(
        m,
        Ware::Scents,
        [-w / 2.0 + 0.05, w / 2.0 - 0.05],
        0.82,
        [0.05, 0.35],
    );
}
