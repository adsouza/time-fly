//! The sign: the script, a bottle 50 feet tall leaning at its right, and the steel behind them.
//!
//! The grid is 49 feet by 150 and the letters' feet stand 20 feet up, after the city's landmark
//! report of 2016. The bottle's shape and the bracing are read off photographs.
use super::letters::Lettering;
use super::*;

const HALF: f32 = 22.86;
/// The grid's height, and how far below the letters' feet it starts (m).
const TALL: f32 = 14.9;
const SKIRT: f32 = 1.3;
/// The rails' plane, and the back of the trusses that hold them (m).
const RAILS: f32 = -0.55;
const TRUSS: f32 = -2.2;
const CREAM: Colour = [238, 234, 222];
const COLA: Colour = [92, 46, 28];
const FUR: Colour = [142, 148, 156];
const NOSE: Colour = [34, 34, 38];

/// Which bottle leans beside the words.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Bottle {
    /// The embossed bottle of the 1930s.
    Embossed,
    /// The swirled bottle that took its place.
    Swirled,
}

/// The sign on its own legs by the water: eight steel tubes in pairs, and one laid across them.
pub(super) fn in_the_park(s: &mut Site) {
    let foot = 6.1;
    let head = foot - SKIRT;
    for pair in [-15.4, -5.1, 5.1, 15.4] {
        for x in [pair - 0.9, pair + 0.9] {
            s.beam(
                STEEL,
                Vec3::new(x, 0., TRUSS / 2.),
                Vec3::new(x, head, TRUSS / 2.),
                0.36,
            );
        }
    }
    s.beam(
        STEEL,
        Vec3::new(-17.5, head, TRUSS / 2.),
        Vec3::new(17.5, head, TRUSS / 2.),
        0.34,
    );
    draw(s, foot, Bottle::Swirled);
}

/// The sign with its letters' feet at `foot`, about `x = 0`, facing `+z`.
pub(super) fn draw(s: &mut Site, foot: f32, bottle: Bottle) {
    frame(s, foot - SKIRT);
    script::write(s, foot);
    draw_bottle(s, foot - 0.4, bottle);
    if s.near() {
        notice(s, foot - SKIRT);
    }
}

/// Rails on trusses, open to the sky between them.
fn frame(s: &mut Site, foot: f32) {
    let head = foot + TALL;
    let rows = s.steps(14, 7, 3);
    for i in 0..=rows {
        let y = foot + TALL * i as f32 / rows as f32;
        s.rod(
            STEEL,
            Vec3::new(-HALF, y, RAILS),
            Vec3::new(HALF, y, RAILS),
            0.06,
        );
    }
    let bays = s.steps(12, 12, 4);
    let post = |i: usize| HALF * (2. * i as f32 / bays as f32 - 1.);
    for i in 0..=bays {
        let x = post(i);
        for z in [RAILS, TRUSS] {
            s.beam(STEEL, Vec3::new(x, foot, z), Vec3::new(x, head, z), 0.09);
        }
        if s.near() {
            braces(s, x, [foot, head]);
        }
    }
    for y in [foot, foot + TALL / 2., head] {
        s.beam(
            STEEL,
            Vec3::new(-HALF, y, TRUSS),
            Vec3::new(HALF, y, TRUSS),
            0.09,
        );
    }
    if s.near() {
        for i in 0..bays {
            let (y0, y1) = if i % 2 == 0 {
                (foot, head)
            } else {
                (head, foot)
            };
            s.rod(
                STEEL,
                Vec3::new(post(i), y0, TRUSS),
                Vec3::new(post(i + 1), y1, TRUSS),
                0.07,
            );
        }
    }
}

/// A truss's web, zigzag from its back chord to its front one.
fn braces(s: &mut Site, x: f32, [foot, head]: [f32; 2]) {
    let n = s.steps(8, 4, 1);
    for i in 0..n {
        let y = |i: usize| foot + (head - foot) * i as f32 / n as f32;
        let (a, b) = if i % 2 == 0 {
            (RAILS, TRUSS)
        } else {
            (TRUSS, RAILS)
        };
        s.rod(
            STEEL,
            Vec3::new(x, y(i), a),
            Vec3::new(x, y(i + 1), b),
            0.05,
        );
    }
}

/// The black board under the words. The real one says "Reg. U.S. Pat. Off.".
fn notice(s: &mut Site, foot: f32) {
    let x = -3.1;
    s.block(NOSE, [x, 0., 4.6, 0.12], foot - 0.1, foot + 1.25);
    for (word, y) in [("TRADE MARK", foot + 0.68), ("NO REFUNDS", foot + 0.08)] {
        let lettering = Lettering {
            colour: CREAM,
            size: [0.27, 0.42],
            pitch: 0.42,
            stroke: 0.035,
        };
        lettering.spell(s, word, [x, y, 0.1], false);
    }
}

/// A bottle's outline: how far up, as a share of its height, and its radius (m).
const EMBOSSED: &[(f32, f32)] = &[
    (0., 1.7),
    (0.03, 1.9),
    (0.52, 1.9),
    (0.6, 1.8),
    (0.72, 1.15),
    (0.84, 0.78),
    (0.93, 0.7),
    (0.94, 0.9),
    (1., 0.86),
];
const SWIRLED: &[(f32, f32)] = &[
    (0., 1.6),
    (0.03, 1.8),
    (0.12, 1.85),
    (0.3, 1.6),
    (0.4, 1.62),
    (0.55, 1.75),
    (0.64, 1.6),
    (0.76, 0.98),
    (0.86, 0.74),
    (0.93, 0.68),
    (0.94, 0.9),
    (1., 0.86),
];
/// The bottle's height, and how far its top leans to the right of its foot (m).
const BOTTLE: f32 = 15.;
const LEAN: f32 = 2.7;
/// Where its foot stands.
const STAND: f32 = 18.8;

fn radius(outline: &[(f32, f32)], t: f32) -> f32 {
    outline
        .windows(2)
        .find(|w| t <= w[1].0)
        .map_or(outline[outline.len() - 1].1, |w| {
            let [(a, r), (b, q)] = [w[0], w[1]];
            r + (q - r) * ((t - a) / (b - a)).max(0.)
        })
}

fn draw_bottle(s: &mut Site, foot: f32, bottle: Bottle) {
    let outline = match bottle {
        Bottle::Embossed => EMBOSSED,
        Bottle::Swirled => SWIRLED,
    };
    let height = BOTTLE - LEAN * LEAN / (2. * BOTTLE);
    // On the glass: `t` up the bottle, `turn` round it from its left edge over the front.
    let at = |t: f32, turn: f32, out: f32| {
        let (sin, cos) = (turn * TAU / 2.).sin_cos();
        let r = radius(outline, t) + out;
        Vec3::new(
            STAND + LEAN * t - r * cos,
            foot + height * t + r * cos * LEAN / BOTTLE,
            0.5 * r * sin,
        )
    };
    let round = s.steps(20, 12, 8);
    // The drink stands to the shoulder, under a frosted neck and a cap.
    for (colour, lo, hi, rows) in [
        (COLA, 0., 0.7, s.steps(14, 8, 4)),
        (CREAM, 0.7, 1., s.steps(8, 5, 3)),
    ] {
        s.shell(colour, rows, round, |u, v| {
            at(lo + (hi - lo) * u, 2. * v, 0.)
        });
    }
    if !s.near() {
        return;
    }
    if bottle == Bottle::Swirled {
        // White streaks that wind round the glass.
        let steps = s.steps(10, 5, 1);
        for k in 0..7 {
            let from = -0.35 + 0.17 * k as f32;
            for i in 0..steps {
                let [t0, t1] = [i, i + 1].map(|i| 0.04 + 0.44 * i as f32 / steps as f32);
                let [a, b] = [t0, t1].map(|t| from + 1.05 * (t - 0.04));
                if a > 0.06 && b < 0.92 {
                    let streak = [
                        at(t0, a, 0.04),
                        at(t0, a + 0.05, 0.04),
                        at(t1, b + 0.05, 0.04),
                        at(t1, b, 0.04),
                    ];
                    face(s.m.part(CREAM), &streak, Vec3::Z);
                }
            }
        }
    }
    let label = at(0.58, 0.5, 0.);
    koala(s, label + Vec3::Z * 0.05);
}

/// The round label: a koala's face on white, in a red ring.
fn koala(s: &mut Site, middle: Vec3) {
    // Each disc's colour, middle and radii (m), one in front of the last.
    let discs = [
        (script::RED, [0., 0.], [1.42, 1.42]),
        (CREAM, [0., 0.], [1.26, 1.26]),
        (FUR, [-0.68, 0.42], [0.42, 0.42]),
        (FUR, [0.68, 0.42], [0.42, 0.42]),
        (CREAM, [-0.68, 0.4], [0.22, 0.24]),
        (CREAM, [0.68, 0.4], [0.22, 0.24]),
        (FUR, [0., -0.08], [0.74, 0.7]),
        (NOSE, [-0.36, 0.12], [0.09, 0.1]),
        (NOSE, [0.36, 0.12], [0.09, 0.1]),
        (NOSE, [0., -0.12], [0.17, 0.3]),
    ];
    let n = s.steps(24, 14, 8);
    for (i, (colour, [x, y], [w, h])) in discs.into_iter().enumerate() {
        let lift = Vec3::new(x, y, 0.04 * i as f32);
        let disc: Vec<_> = (0..n)
            .map(|k| middle + lift + (radial(k, n) * Vec2::new(w, h)).extend(0.))
            .collect();
        face(s.m.part(colour), &disc, Vec3::Z);
    }
}
