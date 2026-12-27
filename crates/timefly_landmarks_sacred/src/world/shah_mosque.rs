//! The Shah Mosque of Isfahan (1611–1630). Its gate opens on the great square, and behind it the
//! mosque turns to face Mecca: a court between four iwans, winter halls and two schools round it,
//! and at its head a chamber under two shells, the dome seen inside 38 m up and the turquoise bulb
//! over it at 52 m. Every wall within is tiled, over a dado of pale stone.
//!
//! In the model's frame `-z` is the way to Mecca and `+z` the way to the square; the dome stands
//! on `x = 0`. The plan follows the mapped outline.

use super::super::carved::Arches;
use super::super::doors::Door;
use super::super::interiors::{column, deco_box, guard, solid_box, wall};
use super::super::ornament::{Faces, Panel, Quarter, lining};
use super::super::parts::lathe_sides;
use super::*;
use castles::GOLD;

const BRICK_PALE: Colour = [205, 170, 122];
const LAPIS: Colour = [34, 72, 146];
const TURQUOISE: Colour = [52, 158, 176];
const COBALT: Colour = [26, 52, 112];
const CREAM: Colour = [236, 226, 196];
const YELLOW: Colour = [224, 180, 72];
const LEAF: Colour = [112, 146, 84];
const DADO: Colour = [214, 196, 158];
const PAVING: Colour = [186, 168, 138];
const OAK: Colour = [104, 70, 44];

/// The floor, a step over the pad.
const FLOOR: f32 = 1.0;
/// The middle of the dome (`z`), half the chamber and how thick its upper walls are.
const DOME_Z: f32 = -54.6;
const HALF: f32 = 11.2;
const SHELL: f32 = 3.4;
/// The heights the chamber's square turns round at, the inner dome springs at and crowns at.
const SQUARE_TOP: f32 = 14.0;
const SPRING: f32 = 23.5;
const CROWN: f32 = 38.0;
/// The sanctuary's low wings: their outer side, back, front and roof.
const WING: [f32; 4] = [20.0, -74.0, -33.3, 12.0];
/// The winter halls' outer sides (`x`) and roof.
const HALLS: [f32; 2] = [-43.0, 36.0];
const HALL_TOP: f32 = 9.0;
/// The arches from the chamber: to the iwan, half its width and its springing, and to each side.
const FRONT: [f32; 2] = [6.0, 7.2];
const SIDE: [f32; 2] = [2.4, 5.0];
/// The winter halls' doorways from the court: half their width, and their head.
const DOOR: [f32; 2] = [1.1, 4.2];

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn round_dome(turn: f32, r: f32, y: f32) -> Vec3 {
    v(r * turn.cos(), y, DOME_Z + r * turn.sin())
}

const ARCH: Arches = Arches {
    wall: LAPIS,
    under: TURQUOISE,
    point: 0.7,
    segs: 10,
};

/// Lapis tiles with a scatter of flowers: the ground most walls have.
fn garden(k: usize, j: usize, q: Quarter) -> Colour {
    match ((k + 2 * (j % 2)) % 4, q) {
        (0, Quarter::Foot | Quarter::Head) => YELLOW,
        (0, _) => CREAM,
        (1, Quarter::Back) | (3, Quarter::On) => TURQUOISE,
        (2, Quarter::Foot | Quarter::Head) => COBALT,
        _ => LAPIS,
    }
}

/// The winter halls' yellower, greener tiles.
fn autumn(k: usize, j: usize, q: Quarter) -> Colour {
    match ((k + j) % 2, q) {
        (0, Quarter::Foot | Quarter::Head) => YELLOW,
        (0, _) => LEAF,
        (_, Quarter::Foot | Quarter::Head) => CREAM,
        _ => TURQUOISE,
    }
}

pub(super) fn shah_mosque(s: &mut Site) {
    s.block(PAVING, [-3.5, -25., 79., 98.], 0., FLOOR);
    court(s);
    schools(s);
    gate(s);
    if s.near() {
        chamber(&mut s.0.m, s.0.lod);
        winter_halls(&mut s.0.m, s.0.lod);
        sanctuary_iwan(s);
    } else {
        s.block(LAPIS, [0., DOME_Z, 40., 40.6], 0., WING[3]);
        s.block(LAPIS, [0., DOME_Z, 29., 29.], WING[3], 22.);
        s.block(BRICK_PALE, [-3.5, -54., 79., 40.], 0., HALL_TOP);
        s.block(LAPIS, [0., -37.5, 27., 8.], 0., 27.);
        outer_dome(&mut s.m, 16);
    }
    for x in [-16.5, 16.5] {
        timefly_landmarks_kit::world::masonry::mosques_kit::minaret(
            s,
            TURQUOISE,
            [x, -35.5],
            48.,
            2.6,
        );
    }
}

/// The arcaded ranges round the court, its pool, and the iwans in the middle of three sides.
fn court(s: &mut Site) {
    for [x, z, l, w] in [
        [-39.5, -4.7, 7., 57.2],
        [32.5, -4.7, 7., 57.2],
        [-3.5, 20., 65., 8.],
    ] {
        s.block(BRICK_PALE, [x, z, l, w], 0., 10.);
        s.block(TURQUOISE, [x, z, l + 0.3, w + 0.3], 9.2, 10.4);
    }
    s.block(WATER, [-3.5, -8., 26., 16.], FLOOR, FLOOR + 0.3);
    s.block(PALE, [-3.5, -8., 28., 18.], 0., FLOOR + 0.2);
    if s.near() {
        let v2 = Vec2::new;
        for (a, b, out, n) in [
            (v2(-36., -32.), v2(-36., 15.), Vec2::X, 10),
            (v2(29., -32.), v2(29., 15.), Vec2::NEG_X, 10),
            (v2(-34., 16.), v2(27., 16.), Vec2::NEG_Y, 12),
        ] {
            timefly_landmarks_kit::world::masonry::mosques_kit::niches(&mut s.0, a, b, out, n);
        }
    }
    for (at, turn, h) in [
        ([-3.5, 17.], PI, 22.),
        ([-37., -4.], -PI * 0.5, 20.),
        ([30., -6.], PI * 0.5, 20.),
    ] {
        let mut side = beside(s);
        timefly_landmarks_kit::world::masonry::mosques_kit::iwan(&mut side, 0., 0., h);
        s.m.extend_placed(side.0.m, at.into(), turn);
    }
    // The domed halls behind the side iwans.
    for x in [-58.4, 51.7] {
        s.block(BRICK_PALE, [x, -5., 30., 24.], 0., 12.);
        s.turn(LAPIS, [x, -5.], &[(9.4, 12.), (9.2, 15.5)]);
        s.dome_on(TURQUOISE, [x, -5.], 15.5, 9.4, 7.5);
    }
}

/// An empty site like `s`, for a part to be turned into place.
pub(super) fn beside<'a>(s: &Site<'a>) -> Site<'a> {
    Site::new(s.lod, None, false)
}

/// The two schools, each a garden court within low arcades.
fn schools(s: &mut Site) {
    for [x0, x1] in [[-73.5, -43.2], [36.2, 68.]] {
        let (x, l) = (0.5 * (x0 + x1), x1 - x0);
        let (z0, z1) = (-74., -17.2);
        s.block(GRASS, [x, 0.5 * (z0 + z1), l - 4., z1 - z0 - 4.], 0., 0.75);
        s.block(WATER, [x, 0.5 * (z0 + z1), 5., 28.], 0., 0.95);
        for z in [z0 + 2.5, z1 - 2.5] {
            s.block(BRICK_PALE, [x, z, l, 5.], 0., 6.);
        }
        for x in [x0 + 2.5, x1 - 2.5] {
            s.block(BRICK_PALE, [x, 0.5 * (z0 + z1), 5., z1 - z0], 0., 6.);
        }
    }
}

/// The passage that turns from the square to the court, and the great gate on the square.
fn gate(s: &mut Site) {
    let bend = [
        [-12., 23.],
        [35., 23.],
        [35., 33.],
        [25., 45.5],
        [11., 58.],
        [-3.5, 44.],
        [-12., 36.],
    ];
    s.polygon(BRICK_PALE, &bend.map(Vec2::from), 0., 10.);
    let mut front = beside(s);
    timefly_landmarks_kit::world::masonry::mosques_kit::iwan(&mut front, 0., 0., 27.);
    for x in [-14.5, 14.5] {
        timefly_landmarks_kit::world::masonry::mosques_kit::minaret(
            &mut front,
            TURQUOISE,
            [x, 0.],
            42.,
            2.3,
        );
        front.block(BRICK_PALE, [1.45 * x, -1., 13., 5.], 0., 11.);
    }
    s.m.extend_placed(front.0.m, Vec2::new(17.4, 51.), -PI * 0.25);
}

/// The outer shell: a drum of script and the swelling dome, arabesques over turquoise.
fn outer_dome(m: &mut Model, n: usize) {
    let drum = [(13.6, 20.0), (13.6, 28.5)];
    lathe_sides(m.round_part(LAPIS), Vec2::new(0., DOME_Z), &drum, n, 0.);
    for (y, c) in [(21.5, CREAM), (27.0, YELLOW)] {
        let band = [(13.7, y), (13.7, y + 0.8)];
        lathe_sides(m.part(c), Vec2::new(0., DOME_Z), &band, n, 0.);
    }
    let rows = if n > 24 { 14 } else { 5 };
    let at = |u: f32, w: f32| bulb(u, w);
    let skin = |k: usize, j: usize, q: Quarter| match ((k + 2 * j) % 4, q) {
        (0, Quarter::Foot | Quarter::Head) => LAPIS,
        (2, Quarter::Back | Quarter::On) if j.is_multiple_of(2) => CREAM,
        (2, Quarter::Foot) => YELLOW,
        _ => TURQUOISE,
    };
    lining(m, [n, rows], &at, Faces::Away(v(0., 33., DOME_Z)), &skin);
    guard(m, Vec2::new(0., DOME_Z), [16, 6], -1.2, &at);
    let ring = |u: f32, w: f32| round_dome(TAU * u, 13.6, 20.0 + 8.5 * w);
    guard(m, Vec2::new(0., DOME_Z), [16, 1], -1.2, &ring);
    let ball = [(0.9, 49.6), (0.25, 51.), (0.5, 51.6), (0.0, 53.)];
    castles::round(m, GOLD, Vec2::new(0., DOME_Z), &ball, 8);
}

/// The outer dome's skin: out over its drum, then in to a point.
fn bulb(u: f32, w: f32) -> Vec3 {
    let table = [
        (0.0, 13.2, 28.5),
        (0.2, 14.4, 32.5),
        (0.4, 13.9, 36.8),
        (0.6, 11.4, 41.4),
        (0.8, 6.8, 46.0),
        (1.0, 0.4, 50.2),
    ];
    let k = ((w * 5.0) as usize).min(4);
    let ((a, r0, y0), (_, r1, y1)) = (table[k], table[k + 1]);
    let t = (w - a) * 5.0;
    round_dome(TAU * u, r0 + (r1 - r0) * t, y0 + (y1 - y0) * t)
}

/// The dome chamber: its walls, the turn from the square to the round, and the inner dome.
fn chamber(m: &mut Model, lod: Lod) {
    let [side, back, front, low] = WING;
    let (z0, z1) = (DOME_Z - HALF, DOME_Z + HALF);
    let ground = Arches { wall: DADO, ..ARCH };
    // Thick below, where the wings lean on it.
    let way = [DOME_Z - SIDE[0], DOME_Z + SIDE[0], SIDE[1]];
    for s in [-1., 1.] {
        let across = |a: f32, b: f32| [f32::min(s * a, s * b), f32::max(s * a, s * b)];
        ground.wall(m, false, [back, z1], across(HALF, side), [0., low], &[way]);
        solid_box(
            m,
            LAPIS,
            v(f32::min(s * 13.4, s * side), 0., z1),
            v(f32::max(s * 13.4, s * side), low, front + 0.1),
        );
        let up = across(HALF, HALF + SHELL);
        wall(
            m,
            LAPIS,
            false,
            [z0 - SHELL, z1 + SHELL],
            up,
            [low, SPRING],
            &[],
        );
    }
    wall(m, LAPIS, true, [-HALF, HALF], [back, z0], [0., low], &[]);
    wall(
        m,
        LAPIS,
        true,
        [-HALF, HALF],
        [z0 - SHELL, z0],
        [low, SPRING],
        &[],
    );
    let arch = [-FRONT[0], FRONT[0], FRONT[1]];
    ARCH.wall(
        m,
        true,
        [-HALF, HALF],
        [z1, z1 + SHELL],
        [0., SPRING],
        &[arch],
    );
    s_paving(m);
    let n = if lod == Lod::Full { 40 } else { 20 };
    turn_round(m, n);
    inner_dome(m, n, if lod == Lod::Full { 12 } else { 6 });
    outer_dome(m, if lod == Lod::Full { 48 } else { 24 });
    chamber_tiles(m, if lod == Lod::Full { 1.1 } else { 2.8 });
    mihrab(m);
    let room = [
        v(-HALF - 0.2, 0.5, z0 - 1.6),
        v(HALF + 0.2, CROWN + 0.5, z1 + 0.6),
    ];
    for (y, reach) in [(6.5, 9.), (18., 9.), (30., 8.)] {
        m.light(v(0., y, DOME_Z), reach, room);
    }
}

/// The chamber's floor, a star under the dome where the echo answers.
fn s_paving(m: &mut Model) {
    let p = Panel::floor(v(0., FLOOR, DOME_Z), Vec3::X);
    p.fill(m, DADO, 0.02, Vec2::splat(-HALF), Vec2::splat(HALF));
    p.star(m, PAVING, 0.04, Vec2::ZERO, [5.4, 7.], 16);
    p.star(m, CREAM, 0.05, Vec2::ZERO, [3.6, 4.8], 16);
    p.star(m, COBALT, 0.06, Vec2::ZERO, [0.7, 0.7], 8);
}

/// Where the square's side stands along `turn`, half the chamber out.
fn square(turn: f32) -> f32 {
    HALF / turn.cos().abs().max(turn.sin().abs())
}

/// The tiled squinches that carry the round dome on the square chamber, and the windows of the
/// drum over them.
fn turn_round(m: &mut Model, n: usize) {
    let at = |u: f32, w: f32| {
        // Corners of the lining fall in the corners of the square.
        let turn = TAU * u + 0.25 * PI;
        let ease = (w * 1.12).min(1.0);
        let ease = ease * ease * (3.0 - 2.0 * ease);
        let r = square(turn) + (HALF - square(turn)) * ease;
        round_dome(turn, r - 0.05, SQUARE_TOP + (SPRING - SQUARE_TOP) * w)
    };
    let paint = |k: usize, j: usize, q: Quarter| match (j, q) {
        (0, _) => CREAM,
        (_, Quarter::Foot) => TURQUOISE,
        (_, Quarter::Head) => YELLOW,
        _ if (k + j).is_multiple_of(2) => LAPIS,
        _ => COBALT,
    };
    let toward = v(0., 0.5 * (SQUARE_TOP + SPRING), DOME_Z);
    lining(m, [n, 7], &at, Faces::Toward(toward), &paint);
    guard(m, Vec2::new(0., DOME_Z), [24, 4], 2.0, &at);
    // Latticed windows, daylight behind them.
    for k in 0..16 {
        let turn = TAU * (k as f32 + 0.5) / 16.;
        let out = round_dome(turn, 1., 0.) - v(0., 0., DOME_Z);
        let p = Panel::wall(round_dome(turn, HALF - 0.32, SPRING - 1.9), -out);
        let arch = [[-0.6, 0.], [0.6, 0.], [0.6, 1.1], [0., 1.7], [-0.6, 1.1]];
        let pane = arch.map(|q| p.point(q.into()));
        face(m.glass_part([206, 226, 214]), &pane, -out);
        for x in [-0.3, 0., 0.3] {
            p.fill(
                m,
                LAPIS,
                0.02,
                Vec2::new(x - 0.04, 0.),
                Vec2::new(x + 0.04, 1.2),
            );
        }
        for y in [0.4, 0.8] {
            p.fill(
                m,
                LAPIS,
                0.02,
                Vec2::new(-0.6, y - 0.04),
                Vec2::new(0.6, y + 0.04),
            );
        }
    }
}

/// The inner dome: rings of medallions on lapis, growing smaller up to a golden rose.
fn inner_dome(m: &mut Model, n: usize, rows: usize) {
    let at = |u: f32, w: f32| {
        let phi = 0.5 * PI * w;
        // A shallow point rather than a half round.
        let r = HALF * phi.cos().max(0.).powf(0.92);
        round_dome(TAU * u, r, SPRING + (CROWN - SPRING) * phi.sin())
    };
    let gold = rows * 3 / 4;
    let paint = |k: usize, j: usize, q: Quarter| {
        if j >= gold {
            return match q {
                Quarter::Foot if k.is_multiple_of(2) => LAPIS,
                _ => YELLOW,
            };
        }
        if j == 0 { CREAM } else { garden(k, j, q) }
    };
    let toward = Faces::Toward(v(0., SPRING, DOME_Z));
    lining(m, [n, rows], &at, toward, &paint);
    guard(m, Vec2::new(0., DOME_Z), [24, 7], 1.6, &at);
}

/// The tiles on the chamber's walls over their stone dado.
fn chamber_tiles(m: &mut Model, cell: f32) {
    let (dado, top) = (3.2, SQUARE_TOP);
    for (k, out) in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z]
        .into_iter()
        .enumerate()
    {
        let p = Panel::wall(v(0., 0., DOME_Z) - out * HALF, out);
        let [half, spring] = if k < 2 { SIDE } else { FRONT };
        // The arch in the wall: none toward Mecca, but the prayer niche stands there.
        let (half, crown) = match k {
            2 => (2.4, 9.6),
            _ => (half, ARCH.crown([-half, half, spring])),
        };
        let v2 = Vec2::new;
        for [a, b] in [[-HALF, -half - 0.3], [half + 0.3, HALF]] {
            p.tiles(m, [v2(a, dado), v2(b, top)], cell, &garden);
            p.fill(m, DADO, 0.03, v2(a, FLOOR), v2(b, dado));
            p.fill(m, YELLOW, 0.05, v2(a, dado - 0.1), v2(b, dado + 0.1));
        }
        p.tiles(
            m,
            [v2(-half - 0.3, crown + 0.3), v2(half + 0.3, top)],
            cell,
            &garden,
        );
        // A band of script under the squinches.
        p.fill(m, COBALT, 0.06, v2(-HALF, top - 1.0), v2(HALF, top));
        if cell < 2. {
            let n = 26;
            for i in 0..n {
                let x = HALF * (2. * (i as f32 + 0.5) / n as f32 - 1.);
                let tall = 0.25 + 0.4 * ((i * 7 % 5) as f32 / 4.);
                p.fill(
                    m,
                    CREAM,
                    0.08,
                    v2(x - 0.3, top - 0.8),
                    v2(x + 0.24, top - 0.66),
                );
                p.fill(
                    m,
                    CREAM,
                    0.08,
                    v2(x, top - 0.8),
                    v2(x + 0.11, top - 0.8 + tall),
                );
            }
        }
    }
}

/// The marble prayer niche in the chamber's head, in its tall tiled frame, and the pulpit.
fn mihrab(m: &mut Model) {
    let z = DOME_Z - HALF;
    let p = Panel::wall(v(0., 0., z), Vec3::Z);
    let v2 = Vec2::new;
    p.fill(m, CREAM, 0.04, v2(-2.7, FLOOR), v2(2.7, 9.9));
    p.tiles(m, [v2(-2.4, FLOOR), v2(2.4, 9.6)], 0.6, &autumn);
    for (w, h, lift, c) in [
        (1.7, 7.6, 0.08, DADO),
        (1.4, 6.9, 0.1, COBALT),
        (1.1, 6.2, 0.12, TURQUOISE),
    ] {
        let arch = [
            [-w, FLOOR],
            [w, FLOOR],
            [w, h - 1.6 * w],
            [0.6 * w, h - 0.6 * w],
            [0., h],
            [-0.6 * w, h - 0.6 * w],
            [-w, h - 1.6 * w],
        ];
        p.paint(m, c, lift, &arch.map(Vec2::from));
    }
    p.star(m, GOLD, 0.15, v2(0., 3.9), [0.5, 0.9], 8);
    // Fourteen steps cut from one block of marble.
    for k in 0..14 {
        let (y, dz) = (FLOOR + 0.3 * k as f32, 0.36 * k as f32);
        let (lo, hi) = (
            v(4.2, FLOOR, z + 5.0 - dz - 0.36),
            v(5.4, y + 0.3, z + 5.0 - dz),
        );
        deco_box(m, DADO, lo, hi);
    }
    m.collide(v(4.8, 2.2, z + 1.8), v(1.2, 2.4, 3.6));
}

/// The great iwan before the chamber, open to the court.
fn sanctuary_iwan(s: &mut Site) {
    let (z0, z1) = (WING[2] - 8.0, WING[2] + 0.4);
    let lod = s.lod;
    let m = &mut s.m;
    let open = [-7.4, 7.4, 13.0];
    ARCH.wall(m, true, [-13.5, 13.5], [z0, z1], [0., 27.], &[open]);
    let p = Panel::wall(v(0., 0., z1), Vec3::Z);
    let v2 = Vec2::new;
    let crown = ARCH.crown(open);
    let cell = if lod == Lod::Full { 1.2 } else { 3. };
    for s in [-1., 1.] {
        let (a, b) = (f32::min(s * 8.6, s * 13.2), f32::max(s * 8.6, s * 13.2));
        p.tiles(m, [v2(a, 3.2), v2(b, 26.)], cell, &garden);
        p.fill(m, DADO, 0.04, v2(a, FLOOR), v2(b, 3.2));
        let edge = [f32::min(s * 7.9, s * 8.4), f32::max(s * 7.9, s * 8.4)];
        p.fill(
            m,
            YELLOW,
            0.05,
            v2(edge[0], FLOOR),
            v2(edge[1], crown + 0.8),
        );
    }
    p.tiles(m, [v2(-8.4, crown + 1.2), v2(8.4, 26.)], cell, &garden);
    p.fill(m, YELLOW, 0.05, v2(-8.4, crown + 0.4), v2(8.4, crown + 0.9));
    // The passage's reveals, and its lit way in.
    for side in [-1., 1.] {
        let wall = Panel::wall(v(side * 7.4, 0., 0.5 * (z0 + z1)), v(-side, 0., 0.));
        wall.tiles(m, [v2(-4., 3.2), v2(4., 13.)], cell, &garden);
        wall.fill(m, DADO, 0.04, v2(-4., FLOOR), v2(4., 3.2));
    }
    m.light(
        v(0., 9., -37.),
        9.,
        [v(-7.6, 0.5, z0 - 0.2), v(7.6, 26., z1 + 0.3)],
    );
    m.ways_in.push(crate::beckon::WayIn {
        at: Vec2::new(0., z1),
        inward: Vec2::NEG_Y,
        y: [FLOOR, crown],
    });
}

/// The winter halls either side: low bays of tiled vaults on stone pillars.
fn winter_halls(m: &mut Model, lod: Lod) {
    let [back, front] = [WING[1], WING[2]];
    for (x0, x1, bays) in [(HALLS[0], -WING[0], 3), (WING[0], HALLS[1], 2)] {
        let (lo, hi) = (
            Vec2::new(x0 + 1.2, back + 1.2),
            Vec2::new(x1 - 1.0, front - 1.2),
        );
        let (lo, hi) = if x0 > 0. {
            (Vec2::new(x0, lo.y), Vec2::new(x1 - 1.2, hi.y))
        } else {
            (lo, Vec2::new(x1, hi.y))
        };
        let c = BRICK_PALE;
        let y = [0., HALL_TOP];
        wall(m, c, true, [x0, x1], [back, lo.y], y, &[]);
        let out = if x0 < 0. { [x0, lo.x] } else { [hi.x, x1] };
        wall(m, c, false, [lo.y, hi.y], out, y, &[]);
        let mid = 0.5 * (lo.x + hi.x);
        let door = [mid - DOOR[0], mid + DOOR[0], DOOR[1]];
        wall(m, c, true, [x0, x1], [hi.y, front], y, &[door]);
        solid_box(m, c, v(x0, 7.9, back), v(x1, HALL_TOP, front));
        bays_of(m, [lo, hi], [bays, 5], lod);
        let door = Door {
            at: Vec2::new(mid, 0.5 * (hi.y + front)),
            inward: Vec2::NEG_Y,
            half_m: DOOR[0],
            y: [FLOOR, DOOR[1]],
            colour: OAK,
        };
        m.hang_door(door);
        m.light_doorway(&door);
        let room = [
            v(lo.x - 0.1, 0.5, lo.y - 0.1),
            v(hi.x + 0.1, 8., hi.y + 0.1),
        ];
        for t in [0.27, 0.75] {
            m.light(v(mid, 4.8, lo.y + (hi.y - lo.y) * t), 9., room);
        }
    }
}

/// A hall's `n` bays over `[lo, hi]`: a pillar where four meet and a tiled vault over each.
fn bays_of(m: &mut Model, [lo, hi]: [Vec2; 2], n: [usize; 2], lod: Lod) {
    let step = (hi - lo) / Vec2::new(n[0] as f32, n[1] as f32);
    let cells = if lod == Lod::Full { 8 } else { 4 };
    for i in 0..n[0] {
        for k in 0..n[1] {
            let foot = lo + step * Vec2::new(i as f32, k as f32);
            let at = |u: f32, w: f32| {
                let q = foot + step * Vec2::new(u, w);
                let rise = ((PI * u).sin() * (PI * w).sin()).max(0.).powf(0.6);
                v(q.x, 5.1 + 2.6 * rise, q.y)
            };
            let toward = Faces::Toward(v(foot.x, -900., foot.y));
            lining(m, [cells, cells], &at, toward, &autumn);
            if i > 0 && k > 0 {
                column(m, DADO, foot, 0.55, [FLOOR, 5.2], 8);
            }
        }
    }
    // Tiled over the dado on the long walls.
    let mid = 0.5 * (lo.y + hi.y);
    let half = 0.5 * (hi.y - lo.y);
    let v2 = Vec2::new;
    for (x, out) in [(lo.x, 1.), (hi.x, -1.)] {
        let p = Panel::wall(v(x, 0., mid), v(out, 0., 0.));
        let inner = x.abs() < WING[0] + 0.1;
        let gap = if inner { SIDE[0] + 0.3 } else { 0. };
        // The way through to the chamber.
        let at = (DOME_Z - mid) * -out;
        for [a, b] in [[-half, at - gap], [at + gap, half]] {
            p.tiles(m, [v2(a, 2.6), v2(b, 5.2)], 1.3, &autumn);
            p.fill(m, DADO, 0.03, v2(a, FLOOR), v2(b, 2.6));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::{blocked, hits};

    fn mosque(lod: Lod) -> Model {
        let mut s = Site::new(lod, None, false);
        shah_mosque(&mut s);
        s.0.m
    }

    #[test]
    fn the_fly_goes_from_the_court_to_the_crown_of_the_dome() {
        for lod in [Lod::Full, Lod::Mid] {
            let m = mosque(lod);
            let open = |a: Vec3, b: Vec3| assert_eq!(blocked(&m, a, b), None, "{lod:?}");
            open(v(0., 6., -20.), v(0., 6., DOME_Z));
            open(v(0., 3., DOME_Z), v(0., CROWN - 1.2, DOME_Z));
            open(v(0., 6., DOME_Z), v(9., 21., DOME_Z));
            // Through the chamber's side into the winter halls.
            open(v(-24., 3., DOME_Z), v(24., 3., DOME_Z));
            for p in [
                v(0., CROWN + 0.8, DOME_Z),
                v(12.3, 20., DOME_Z),
                v(9., 21., DOME_Z - 9.),
                v(-30., 8.5, -50.),
                v(0., 5., -69.),
            ] {
                assert!(hits(&m.colliders, p, 0.3), "{lod:?}: {p} is open");
            }
        }
    }

    #[test]
    fn the_outer_dome_stands_over_the_inner() {
        let m = mosque(Lod::Full);
        assert!(hits(&m.colliders, v(13.6, 34., DOME_Z), 0.5));
        assert!(!hits(&m.colliders, v(16.5, 34., DOME_Z), 0.3));
        let down = blocked(&m, v(0.3, 70., DOME_Z), v(0.3, 45., DOME_Z));
        assert!((down.expect("the crown").y - 52.).abs() < 2.);
    }
}
