//! The Lincoln Memorial (Henry Bacon, 1922), in the National Park Service's measures: a temple
//! 57.3 m by 36.1 m round thirty-six fluted Doric columns 13.4 m tall, two more in its entrance,
//! under a frieze of wreaths and state names and an attic hung with garlands; a terrace held by a
//! granite wall; and the steps up to it from the reflecting pool. The chamber is 18.3 m wide,
//! 22.6 m deep and 18.3 m high, open to the east and to the two side chambers between Ionic
//! columns, with Lincoln ([`seated`]) facing the door.
//!
//! The temple is laid out about its own middle (`+x` north, `+z` east, the way it faces) and
//! then moved to its place on the site, whose middle lies out on the steps.

use std::f32::consts::{PI, TAU};

use crate::prelude::*;

use super::beckon::WayIn;
use super::geometry::taper;
use super::interiors::{deco_box, solid_box, wall};
use super::models::{Lod, Model};
use super::parts::{lathe, wire};

mod seated;

type Colour = [u8; 3];
/// Colorado marble outside; the same in its own shade.
const MARBLE: Colour = [234, 230, 218];
const SHADE: Colour = [206, 200, 186];
/// The walls behind the columns, which stand in their shade.
const WALL: Colour = [188, 180, 164];
/// Milford granite in the terrace's wall and the lower steps.
const GRANITE: Colour = [198, 186, 176];
/// Indiana limestone inside, over a floor and a pedestal of pink Tennessee marble.
const LIMESTONE: Colour = [214, 204, 182];
const PINK: Colour = [196, 170, 156];
const LETTERS: Colour = [142, 130, 112];
const BRONZE: Colour = [104, 84, 58];
const CEILING: Colour = [232, 214, 176];
const GRASS: Colour = [98, 124, 66];

/// The temple's middle on the site (`+z`).
const TEMPLE_Z: f32 = -25.0;
/// The terrace's top, the temple's floor, the columns' tops, the cornice's and the attic's.
const TERRACE_Y: f32 = 4.3;
const FLOOR_Y: f32 = 6.7;
const COLUMN_Y: f32 = 20.1;
const CORNICE_Y: f32 = 23.8;
const ATTIC_Y: f32 = 29.6;
/// The colonnade's corner columns, from the middle.
const COLONNADE: Vec2 = Vec2::new(27.3, 17.0);
/// The walls' outer faces, their thickness, and the chamber's ceiling.
const WALLS: Vec2 = Vec2::new(21.0, 12.2);
const THICK_M: f32 = 1.2;
const CEILING_Y: f32 = 25.0;
/// Half the way in, between its two columns' far sides.
const DOOR_HALF_M: f32 = 6.85;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The memorial, about the middle of its site.
pub(super) fn memorial(m: &mut Model, lod: Lod) {
    let mut t = Model::default();
    terrace(&mut t);
    colonnade(&mut t, lod);
    attic(&mut t, lod);
    if lod == Lod::Far {
        solid_box(
            &mut t,
            SHADE,
            v(-WALLS.x, FLOOR_Y, -WALLS.y),
            v(WALLS.x, CORNICE_Y, WALLS.y),
        );
    } else {
        chamber(&mut t, lod);
        seated::statue(&mut t, v(0.0, FLOOR_Y, -5.2), lod);
        lights(&mut t);
    }
    m.extend_placed(t, Vec2::new(0.0, TEMPLE_Z), 0.0);
}

/// A flight of steps up toward `-z` between `x`, from `z[0]` at `y[0]` to `z[1]` at `y[1]`.
fn flight(m: &mut Model, colour: Colour, x: f32, [z0, z1]: [f32; 2], [y0, y1]: [f32; 2]) {
    let n = ((y1 - y0) / 0.2).round().max(1.0) as usize;
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let (front, top) = (z0 + (z1 - z0) * a, y0 + (y1 - y0) * b);
        solid_box(m, colour, v(-x, -1.0, z1), v(x, top, front));
    }
}

/// The terrace and its granite wall, the steps from the pool, and the temple's own three steps.
fn terrace(m: &mut Model) {
    let (hx, back, front) = (39.0, -28.5, 28.5);
    solid_box(m, GRANITE, v(-hx, -1.0, back), v(hx, TERRACE_Y, front));
    let kerb = 1.2;
    deco_box(
        m,
        GRASS,
        v(-hx + kerb, TERRACE_Y, back + kerb),
        v(hx - kerb, TERRACE_Y + 0.06, front - kerb),
    );
    deco_box(
        m,
        GRANITE,
        v(-11.0, TERRACE_Y, 19.0),
        v(11.0, TERRACE_Y + 0.12, front - kerb),
    );
    // The wall's coping.
    for (lo, hi) in [
        ([-hx, front - kerb], [-20.0, front]),
        ([20.0, front - kerb], [hx, front]),
        ([-hx, back], [hx, back + kerb]),
        ([-hx, back], [-hx + kerb, front]),
        ([hx - kerb, back], [hx, front]),
    ] {
        solid_box(
            m,
            GRANITE,
            v(lo[0], TERRACE_Y - 0.4, lo[1]),
            v(hi[0], TERRACE_Y + 0.5, hi[1]),
        );
    }
    // Three flights and two landings up from the circle.
    solid_box(m, GRANITE, v(-20.0, -1.0, 28.5), v(20.0, 0.7, 79.0));
    flight(m, GRANITE, 20.0, [71.0, 66.6], [0.7, 1.9]);
    solid_box(m, GRANITE, v(-20.0, -1.0, 28.5), v(20.0, 1.9, 66.6));
    flight(m, GRANITE, 18.0, [54.0, 49.6], [1.9, 3.1]);
    solid_box(m, GRANITE, v(-18.0, -1.0, 28.5), v(18.0, 3.1, 49.6));
    flight(m, GRANITE, 16.0, [34.4, 30.0], [3.1, TERRACE_Y]);
    solid_box(m, GRANITE, v(-16.0, -1.0, 28.0), v(16.0, TERRACE_Y, 30.0));
    for s in [-1.0_f32, 1.0] {
        let cheek = |x: f32, z: [f32; 2], y: f32| {
            let (a, b) = (s * x, s * (x + 2.4));
            (v(a.min(b), -1.0, z[0]), v(a.max(b), y, z[1]))
        };
        for (x, z, y) in [
            (20.0, [64.0, 72.5], 2.6),
            (18.0, [47.5, 55.5], 3.8),
            (16.0, [27.0, 36.0], 5.0),
        ] {
            let (lo, hi) = cheek(x, z, y);
            solid_box(m, GRANITE, lo, hi);
        }
    }
    // The temple's three great steps, and the climb cut through them in front.
    for (i, out) in [2.6, 1.6, 0.6].into_iter().enumerate() {
        let edge = COLONNADE + 1.1 + out;
        let top = TERRACE_Y + (FLOOR_Y - TERRACE_Y) * (i + 1) as f32 / 3.0;
        solid_box(m, MARBLE, v(-edge.x, 0.0, -edge.y), v(edge.x, top, edge.y));
    }
    flight(m, MARBLE, 6.6, [24.5, 18.7], [TERRACE_Y, FLOOR_Y]);
    for s in [-1.0_f32, 1.0] {
        let (a, b) = (s * 6.6, s * 9.8);
        solid_box(
            m,
            MARBLE,
            v(a.min(b), 0.0, 18.0),
            v(a.max(b), FLOOR_Y - 0.3, 24.8),
        );
        tripod(m, v(s * 8.2, FLOOR_Y - 0.3, 22.8));
    }
}

/// One of the pink marble tripods either side of the steps, 3.4 m tall.
fn tripod(m: &mut Model, foot: Vec3) {
    let c = foot.xz();
    let bowl = [(0.35, 2.5), (0.95, 2.8), (1.1, 3.2), (1.1, 3.4), (0.9, 3.4)];
    let stem = [
        (0.95, 0.0),
        (0.95, 0.3),
        (0.3, 0.5),
        (0.24, 2.0),
        (0.4, 2.6),
    ];
    for profile in [&bowl[..], &stem[..]] {
        let rows: Vec<(f32, f32)> = profile.iter().map(|&(r, y)| (r, foot.y + y)).collect();
        lathe(m.part(PINK), c, &rows, 14, 0.0);
    }
    for k in 0..3 {
        let d = Vec2::from_angle(TAU * k as f32 / 3.0);
        let at = |r: f32, y: f32| foot + v(r * d.x, y, r * d.y);
        taper(m.part(PINK), at(0.85, 0.3), at(0.8, 2.9), 0.16, 0.12);
    }
    m.collide(foot + Vec3::Y * 1.7, v(2.0, 3.4, 2.0));
}

/// A Doric column with twenty flutes, `r` at its foot, tapering and leaning on nothing.
fn doric(m: &mut Model, c: Vec2, r: f32, [y0, y1]: [f32; 2], lod: Lod) {
    let neck = 0.8 * r;
    let cap = y1 - 1.5 * r;
    let rows = [(r, y0), (0.965 * r, y0 + 0.4 * (cap - y0)), (neck, cap)];
    let b = m.part(MARBLE);
    if lod == Lod::Full {
        const FLUTES: usize = 20;
        let at = |i: usize, (r, y): (f32, f32)| {
            // Sharp ridges with a hollow between each two.
            let deep = if i.is_multiple_of(2) { 1.0 } else { 0.9 };
            let d = Vec2::from_angle(PI * i as f32 / FLUTES as f32) * r * deep;
            v(c.x + d.x, y, c.y + d.y)
        };
        for pair in rows.windows(2) {
            for i in 0..2 * FLUTES {
                let q = [
                    at(i, pair[0]),
                    at(i + 1, pair[0]),
                    at(i + 1, pair[1]),
                    at(i, pair[1]),
                ];
                let out = (q[0] + q[1]) * 0.5 - v(c.x, y0, c.y);
                super::parts::face(b, &q, out);
            }
        }
    } else {
        let n = if lod == Lod::Mid { 14 } else { 7 };
        lathe(b, c, &rows, n, 0.0);
    }
    if lod != Lod::Far {
        let echinus = [
            (neck, cap),
            (0.86 * r, cap + 0.5 * r),
            (1.22 * r, y1 - 0.55 * r),
        ];
        lathe(b, c, &echinus, 16, 0.0);
    }
    let half = Vec2::splat(1.26 * r);
    let (lo, hi) = (c - half, c + half);
    deco_box(m, MARBLE, v(lo.x, y1 - 0.55 * r, lo.y), v(hi.x, y1, hi.y));
    m.collide(v(c.x, (y0 + y1) / 2.0, c.y), v(1.9 * r, y1 - y0, 1.9 * r));
}

/// A rectangular ring of stone between the half-sizes `inner` and `outer`.
fn ring(m: &mut Model, colour: Colour, inner: Vec2, outer: Vec2, [y0, y1]: [f32; 2]) {
    for s in [-1.0_f32, 1.0] {
        let (a, b) = (s * inner.y, s * outer.y);
        solid_box(
            m,
            colour,
            v(-outer.x, y0, a.min(b)),
            v(outer.x, y1, a.max(b)),
        );
        let (a, b) = (s * inner.x, s * outer.x);
        solid_box(
            m,
            colour,
            v(a.min(b), y0, -inner.y),
            v(a.max(b), y1, inner.y),
        );
    }
}

/// The four sides of a rectangle `half` across: a point `out` of each, `u` along it.
fn sides(half: Vec2) -> [(f32, impl Fn(f32, f32, f32) -> Vec3); 4] {
    [
        (0.0_f32, half.x),
        (1.0, half.y),
        (2.0, half.x),
        (3.0, half.y),
    ]
    .map(|(k, reach)| {
        let turn = Quat::from_rotation_y(k * PI / 2.0);
        let depth = if reach == half.x { half.y } else { half.x };
        let at = move |u: f32, y: f32, out: f32| turn * v(u, y, depth + out);
        (reach, at)
    })
}

/// A thin plate on a side from `u[0]` to `u[1]` and `y[0]` to `y[1]`, standing `out` of it.
fn plate(
    m: &mut Model,
    colour: Colour,
    at: &impl Fn(f32, f32, f32) -> Vec3,
    u: [f32; 2],
    y: [f32; 2],
    out: f32,
) {
    let (a, b) = (at(u[0], y[0], -0.05), at(u[1], y[1], out));
    deco_box(m, colour, a.min(b), a.max(b));
}

/// A carved stroke or word: a [`plate`]'s front alone.
fn stroke(
    m: &mut Model,
    colour: Colour,
    at: &impl Fn(f32, f32, f32) -> Vec3,
    u: [f32; 2],
    y: [f32; 2],
    out: f32,
) {
    let q = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(i, k): (usize, usize)| at(u[i], y[k], out));
    let front = at(u[0], y[0], out + 1.0) - q[0];
    super::parts::face(m.part(colour), &q, front);
}

/// The columns, what they carry, and the roof over the walk behind them.
fn colonnade(m: &mut Model, lod: Lod) {
    let step = 2.0 * COLONNADE / Vec2::new(11.0, 7.0);
    for i in 0..12 {
        for j in 0..8 {
            if i == 0 || i == 11 || j == 0 || j == 7 {
                let c = Vec2::new(i as f32, j as f32) * step - COLONNADE;
                doric(m, c, 1.13, [FLOOR_Y, COLUMN_Y], lod);
            }
        }
    }
    let face = COLONNADE + 1.0;
    ring(m, MARBLE, COLONNADE - 1.0, face, [COLUMN_Y, 21.4]);
    ring(m, MARBLE, COLONNADE - 1.0, face + 0.08, [21.4, 21.65]);
    ring(m, MARBLE, COLONNADE - 1.0, face - 0.05, [21.65, 23.1]);
    ring(m, SHADE, WALLS - 0.1, COLONNADE - 0.8, [21.7, 22.2]);
    ring(m, MARBLE, WALLS - 0.1, face + 0.5, [23.1, 23.45]);
    ring(m, MARBLE, WALLS - 0.1, face + 0.75, [23.45, CORNICE_Y]);
    if lod != Lod::Full {
        return;
    }
    for (reach, at) in sides(face - 0.05) {
        // Between each two columns a state's name; over each column a pair of wreaths.
        let n = if reach > 20.0 { 11 } else { 7 };
        let bay = 2.0 * (reach - 0.95) / n as f32;
        for i in 0..=n {
            let u = -reach + 0.95 + bay * i as f32;
            for du in [-0.42, 0.42] {
                wreath(m, &at, [u + du, 22.38], 0.36);
            }
            if i < n {
                let mid = u + bay / 2.0;
                let half = 0.8 + 0.25 * ((i * 7 % 4) as f32 / 3.0);
                letters(m, SHADE, &at, [mid - half, mid + half], [22.1, 22.6]);
            }
        }
        // The guttae under the cornice.
        let n = (reach / 0.8) as usize;
        for i in 0..n {
            let u = -reach + 2.0 * reach * (i as f32 + 0.5) / n as f32;
            plate(m, SHADE, &at, [u - 0.3, u + 0.3], [22.92, 23.1], 0.3);
        }
    }
}

/// A wreath of leaves carved on a side, `r` across from its middle.
fn wreath(m: &mut Model, at: &impl Fn(f32, f32, f32) -> Vec3, [u, y]: [f32; 2], r: f32) {
    let point = |k: usize| {
        let a = Vec2::from_angle(TAU * k as f32 / 8.0) * r;
        at(u + a.x, y + a.y, 0.05)
    };
    for k in 0..8 {
        wire(m.part(SHADE), point(k), point(k + 1), 0.09);
    }
}

/// A line of carved capitals across `u`, as tall as `y`.
fn letters(
    m: &mut Model,
    colour: Colour,
    at: &impl Fn(f32, f32, f32) -> Vec3,
    u: [f32; 2],
    y: [f32; 2],
) {
    let wide = 0.62 * (y[1] - y[0]);
    let n = ((u[1] - u[0]) / wide).round().max(1.0) as usize;
    for i in 0..n {
        let a = u[0] + (u[1] - u[0]) * (i as f32 + 0.18) / n as f32;
        let b = u[0] + (u[1] - u[0]) * (i as f32 + 0.82) / n as f32;
        stroke(m, colour, at, [a, b], y, 0.02);
    }
}

/// The attic over the chamber: names, eagles and garlands under a crown of palmettes.
fn attic(m: &mut Model, lod: Lod) {
    let half = WALLS;
    solid_box(
        m,
        MARBLE,
        v(-half.x, CEILING_Y, -half.y),
        v(half.x, ATTIC_Y - 0.9, half.y),
    );
    ring(
        m,
        MARBLE,
        half - 1.0,
        half + 0.25,
        [CORNICE_Y, CORNICE_Y + 0.9],
    );
    ring(
        m,
        MARBLE,
        half - 0.6,
        half + 0.35,
        [ATTIC_Y - 1.1, ATTIC_Y - 0.6],
    );
    ring(
        m,
        MARBLE,
        half - 0.6,
        half + 0.1,
        [ATTIC_Y - 0.6, ATTIC_Y - 0.3],
    );
    if lod != Lod::Full {
        return;
    }
    for (reach, at) in sides(half) {
        let n = if reach > 20.0 { 14 } else { 8 };
        let bay = 2.0 * (reach - 0.8) / n as f32;
        for i in 0..=n {
            let u = -reach + 0.8 + bay * i as f32;
            // An eagle, its wings half spread, where each two garlands are tied.
            plate(m, SHADE, &at, [u - 0.16, u + 0.16], [26.9, 27.9], 0.22);
            plate(m, SHADE, &at, [u - 0.6, u + 0.6], [27.3, 27.65], 0.14);
            if i == n {
                break;
            }
            let hang = |k: usize| {
                let t = k as f32 / 6.0;
                at(u + bay * t, 27.2 - 3.6 * t * (1.0 - t), 0.1)
            };
            for k in 0..6 {
                wire(m.part(SHADE), hang(k), hang(k + 1), 0.13);
            }
            let mid = u + bay / 2.0;
            letters(m, SHADE, &at, [mid - 0.9, mid + 0.9], [25.1, 25.55]);
        }
        let n = (reach / 0.9) as usize;
        for i in 0..n {
            let u = -reach + 2.0 * reach * (i as f32 + 0.5) / n as f32;
            let (from, to) = (at(u, ATTIC_Y - 0.35, 0.0), at(u, ATTIC_Y, 0.0));
            taper(m.part(MARBLE), from, to, 0.24, 0.05);
        }
    }
}

/// The three chambers: the walls, the way in between two more columns, the Ionic screens, the
/// bronze-beamed ceiling and the words on the walls.
fn chamber(m: &mut Model, lod: Lod) {
    let (hx, hz) = (WALLS.x, WALLS.y);
    let (ix, iz) = (hx - THICK_M, hz - THICK_M);
    let y = [FLOOR_Y, CEILING_Y];
    let door = [[-DOOR_HALF_M, DOOR_HALF_M, COLUMN_Y]];
    let skin = 0.3;
    // Each wall is marble outside and limestone inside.
    for (colour, a, b) in [(WALL, skin, THICK_M), (LIMESTONE, 0.0, skin)] {
        wall(m, colour, true, [-hx, hx], [iz + a, iz + b], y, &door);
        wall(m, colour, true, [-hx, hx], [-iz - b, -iz - a], y, &[]);
        wall(m, colour, false, [-iz, iz], [ix + a, ix + b], y, &[]);
        wall(m, colour, false, [-iz, iz], [-ix - b, -ix - a], y, &[]);
    }
    for x in [-2.75, 2.75] {
        doric(m, Vec2::new(x, hz - 0.6), 1.05, [FLOOR_Y, COLUMN_Y], lod);
    }
    deco_box(m, PINK, v(-ix, FLOOR_Y, -iz), v(ix, FLOOR_Y + 0.04, iz));
    // Bronze beams under panels of marble soaked in wax to let the light through.
    deco_box(
        m,
        CEILING,
        v(-ix, CEILING_Y - 0.1, -iz),
        v(ix, CEILING_Y, iz),
    );
    for i in 0..9 {
        let z = -iz + 2.0 * iz * (i as f32 + 0.5) / 9.0;
        solid_box(m, BRONZE, v(-ix, 24.2, z - 0.25), v(ix, 24.9, z + 0.25));
    }
    for s in [-1.0_f32, 1.0] {
        let x = 9.15 * s;
        for z in [-8.1, -2.7, 2.7, 8.1] {
            ionic(m, Vec2::new(x, z), lod);
        }
        solid_box(m, LIMESTONE, v(x - 0.75, 21.9, -iz), v(x + 0.75, 24.2, iz));
        if lod == Lod::Full {
            speech(m, s);
        }
    }
    if lod == Lod::Full {
        // "In this temple, as in the hearts of the people…", over his head.
        let back = |u: f32, y: f32, out: f32| v(u, y, -iz + out);
        for (k, half) in [3.6, 3.2, 3.9, 3.0, 1.5].into_iter().enumerate() {
            let y = 19.8 - 0.62 * k as f32;
            letters(m, LETTERS, &back, [-half, half], [y, y + 0.36]);
        }
    }
}

/// The lamps in the three chambers, and the way in to them.
fn lights(m: &mut Model) {
    let reach = Vec2::new(WALLS.x - THICK_M, WALLS.y - THICK_M);
    let room = |x0: f32, x1: f32, y: f32| [v(x0, FLOOR_Y, -reach.y), v(x1, y, reach.y)];
    m.light(v(0.0, 19.0, 3.0), 18.0, room(-9.15, 9.15, CEILING_Y));
    for s in [-1.0_f32, 1.0] {
        let (a, b) = (s * 9.15, s * reach.x);
        m.light(
            v(s * 14.5, 17.0, 0.0),
            15.0,
            room(a.min(b), a.max(b), CEILING_Y),
        );
    }
    m.ways_in.push(WayIn {
        at: Vec2::new(0.0, WALLS.y),
        inward: Vec2::NEG_Y,
        y: [FLOOR_Y, COLUMN_Y],
    });
}

/// An Ionic column of the screens, 15.2 m tall.
fn ionic(m: &mut Model, c: Vec2, lod: Lod) {
    let n = if lod == Lod::Full { 20 } else { 10 };
    let profile = [
        (1.15, FLOOR_Y),
        (1.15, FLOOR_Y + 0.25),
        (0.86, FLOOR_Y + 0.6),
        (0.72, 21.0),
        (0.85, 21.3),
    ];
    lathe(m.part(LIMESTONE), c, &profile, n, 0.0);
    // The scrolls look along the screen, and the slab they carry.
    for s in [-1.0, 1.0] {
        let end = |d: f32| v(c.x + d, 21.25, c.y + 0.8 * s);
        wire(m.part(LIMESTONE), end(-0.8), end(0.8), 0.36);
    }
    deco_box(
        m,
        LIMESTONE,
        v(c.x - 0.9, 21.5, c.y - 1.1),
        v(c.x + 0.9, 21.9, c.y + 1.1),
    );
    m.collide(v(c.x, 14.3, c.y), v(1.6, 15.2, 1.6));
}

/// A side chamber's end wall: the Gettysburg Address (south, `s` −1) or the Second Inaugural in
/// carved lines between pilasters, and Jules Guerin's painting over it.
fn speech(m: &mut Model, s: f32) {
    let ix = WALLS.x - THICK_M;
    let at = move |u: f32, y: f32, out: f32| v(s * (ix - out), y, u);
    let columns: &[[f32; 2]] = if s < 0.0 {
        &[[-3.6, 3.6]]
    } else {
        &[[-7.6, -2.9], [-2.4, 2.4], [2.9, 7.6]]
    };
    for &[a, b] in columns {
        plate(m, CEILING, &at, [a - 0.2, b + 0.2], [9.2, 17.6], 0.03);
        for k in 0..17 {
            let y = 17.0 - 0.45 * k as f32;
            let short = if k % 6 == 5 { 0.45 } else { 0.96 };
            // A line of the speech, in words.
            let (mut u, mut w) = (a, k * 2);
            while u < a + (b - a) * short {
                let long = 0.35 + 0.17 * (w * 3 % 5) as f32;
                stroke(m, LETTERS, &at, [u, (u + long).min(b)], [y, y + 0.2], 0.05);
                u += long + 0.16;
                w += 1;
            }
        }
    }
    for u in [-9.0, 9.0] {
        plate(m, LIMESTONE, &at, [u - 0.7, u + 0.7], [FLOOR_Y, 18.0], 0.35);
    }
    plate(m, LIMESTONE, &at, [-10.9, 10.9], [18.0, 18.5], 0.45);
    // The painting: an angel among groups of figures before dark cypresses.
    plate(m, [120, 128, 108], &at, [-9.2, 9.2], [18.6, 22.2], 0.06);
    for i in 0..15 {
        let u = -8.6 + 17.2 * i as f32 / 14.0;
        let (from, to) = (at(u, 18.7, 0.06), at(u, 21.9, 0.06));
        taper(m.part([64, 78, 62]), from, to, 0.42, 0.05);
    }
    let robes = [
        [186, 146, 96],
        [168, 104, 82],
        [206, 190, 156],
        [112, 120, 142],
    ];
    for i in 0..13 {
        let u = -6.6 + 13.2 * i as f32 / 12.0;
        let tall = if i == 6 {
            2.7
        } else {
            1.7 + 0.3 * (i % 3) as f32
        };
        let colour = if i == 6 { robes[2] } else { robes[i % 4] };
        let (from, to) = (at(u, 18.7, 0.14), at(u, 18.7 + tall, 0.14));
        taper(m.part(colour), from, to, 0.34, 0.12);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe;

    fn at(lod: Lod) -> Model {
        let mut m = Model::default();
        memorial(&mut m, lod);
        m
    }

    /// A point of the temple on the site.
    fn on_site(x: f32, y: f32, z: f32) -> Vec3 {
        v(x, y, z + TEMPLE_Z)
    }

    #[test]
    fn a_fly_can_go_in_to_lincoln_and_round_both_side_chambers() {
        for lod in [Lod::Full, Lod::Mid] {
            let m = at(lod);
            let way = [
                on_site(0.0, 10.0, 45.0),
                on_site(0.0, 12.0, 20.0),
                on_site(0.0, 12.0, 6.0),
                on_site(6.0, 12.0, 0.0),
                on_site(15.0, 12.0, 0.0),
                on_site(6.0, 12.0, 0.0),
                on_site(-15.0, 12.0, 0.0),
            ];
            for pair in way.windows(2) {
                let hit = probe::blocked(&m, pair[0], pair[1]);
                assert_eq!(hit, None, "{lod:?} {pair:?}");
            }
            for solid in [
                on_site(0.0, 12.0, -5.2),
                on_site(0.0, 8.0, -4.0),
                on_site(20.4, 12.0, 0.0),
                on_site(0.0, 27.0, 0.0),
            ] {
                assert!(probe::hits(&m.colliders, solid, 0.1), "{lod:?} {solid}");
            }
        }
    }

    #[test]
    fn the_temple_keeps_its_height_and_grows_simpler_far_off() {
        let top = |m: &Model| m.triangles().flatten().map(|p| p.y).fold(0.0, f32::max);
        let [full, mid, far] = [Lod::Full, Lod::Mid, Lod::Far].map(at);
        for m in [&full, &mid, &far] {
            assert!((top(m) - ATTIC_Y).abs() < 0.5, "{}", top(m));
        }
        let n = |m: &Model| m.triangles().count();
        assert!(n(&full) > n(&mid) && n(&mid) > n(&far));
        assert!(
            n(&full) <= 90_000 && n(&far) <= 4_500,
            "{} {}",
            n(&full),
            n(&far)
        );
    }
}
