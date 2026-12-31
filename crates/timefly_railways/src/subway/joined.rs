//! What Grand Central and Times Square have of their own: tiled piers in their concourses, the
//! mosaics in their friezes, signs from line to line, and the art on Times Square's walls.
//!
//! The locomotives and the name in cream on brown at Grand Central, and the monograms at Times
//! Square, are after the stations' own mosaics. The mural and the revellers stand where Roy
//! Lichtenstein's "Times Square Mural" (installed in 2002) and Jane Dickson's "Revelers" (2008)
//! are, but they are drawn afresh here, not copied.

use bevy_math::{Vec2, Vec3};
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::subway::{Chamber, Design, STAIR_WALL_M};

use super::interior::{Light, Works, up};
use super::letters::{self, Board};
use super::paint::{ALL, Colour, Paint, dim, rgb};
use super::{Era, Plan, Use, Wall, inside, spaced};

/// Half the side of a pier (m).
pub(super) const PIER_HALF_M: f32 = 0.42;
/// How far apart the piers of a concourse stand, along it and across (m).
const PIERS_EVERY_M: [f32; 2] = [7.6, 6.4];

/// A square pier clad in tiles.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pier {
    pub at: Vec2,
    pub along: Vec2,
    pub floor: f32,
    pub top: f32,
}

/// The piers of a joined station: in rows down its concourses, and along the edges of Grand
/// Central's express platforms, where they carry the Terminal's towers.
pub(super) fn piers(plan: &Plan, chambers: &[(Vec2, Vec2, Vec2)]) -> Vec<Pier> {
    let mut found: Vec<Pier> = Vec::new();
    if plan.design == Design::GrandCentral {
        let hall = &plan.halls[0];
        for [left, right] in &hall.platforms {
            for (edge, other) in [(left, right), (right, left)] {
                for ((p, along), (q, _)) in spaced(edge, 9.14).zip(spaced(other, 9.14)) {
                    found.push(Pier {
                        at: p + (q - p).normalize() * (0.95 + PIER_HALF_M),
                        along,
                        floor: hall.floor,
                        top: hall.floor + hall.height,
                    });
                }
            }
        }
    }
    let stairs: Vec<[Vec2; 4]> = plan
        .runs
        .iter()
        .map(|r| {
            let half = r.half + STAIR_WALL_M as f32 + PIER_HALF_M + 0.75;
            r.plan(-2.6, r.length + 0.8, half)
        })
        .collect();
    let halls: Vec<_> = plan
        .spaces
        .iter()
        .filter(|s| s.kind == Use::TicketHall)
        .collect();
    for (space, (centre, dir, half)) in halls.iter().zip(chambers) {
        let count = |i: usize, every: f32| ((half[i] * 2.0 / every).round() as usize).max(1);
        let (along, across) = (count(0, PIERS_EVERY_M[0]), count(1, PIERS_EVERY_M[1]));
        for i in 0..along {
            for j in 1..across {
                let s = ((i as f32 + 0.5) / along as f32 * 2.0 - 1.0) * half.x;
                let t = (j as f32 / across as f32 * 2.0 - 1.0) * half.y;
                let at = *centre + *dir * s + dir.perp() * t;
                let within = |quad: &[Vec2; 4]| inside(at, at + Vec2::splat(1e-3), quad).is_some();
                let near = |p: &Pier| p.floor == space.floor && p.at.distance(at) < 4.2;
                let in_passage = plan.spaces.iter().filter(|s| s.kind == Use::Passage);
                if stairs.iter().any(within)
                    || in_passage.into_iter().any(|s| within(&s.corners))
                    || found.iter().any(near)
                {
                    continue;
                }
                found.push(Pier {
                    at,
                    along: *dir,
                    floor: space.floor,
                    top: space.floor + space.height,
                });
            }
        }
    }
    found
}

/// The rooms' middles, directions and half sides in the plan's metres.
pub(super) fn placed(
    chambers: &[Chamber],
    place: impl Fn([f64; 2]) -> Vec2,
) -> Vec<(Vec2, Vec2, Vec2)> {
    let of = |c: &Chamber| {
        let half = Vec2::new(c.half[0] as f32, c.half[1] as f32);
        (place(c.centre), place(c.dir).normalize(), half)
    };
    chambers.iter().map(of).collect()
}

/// What stands in the frieze over a hall's platforms, again and again.
enum Mark {
    Locomotive,
    Letters(&'static str),
}

/// The mark of a station's hall `index`.
fn mark(design: Design, index: usize) -> Option<Mark> {
    match (design, index) {
        (Design::GrandCentral, _) => Some(Mark::Locomotive),
        // The Seventh Avenue Line's, the Flushing Line's, the shuttle's and the Broadway Line's.
        (Design::TimesSquare, 0 | 2) => Some(Mark::Letters("T")),
        (Design::TimesSquare, 1) => Some(Mark::Letters("TS")),
        (Design::TimesSquare, _) => Some(Mark::Letters("42")),
        _ => None,
    }
}

/// A sign over the way into or out of a concourse, by the end of it where it hangs: what is that
/// way, as one reads it going in and coming out.
struct Way {
    chamber: usize,
    far_end: bool,
    texts: [(&'static str, &'static [&'static str]); 2],
}

const LEXINGTON: (&str, &[&str]) = ("LEXINGTON AV LINE", &["4", "5", "6"]);
const FLUSHING: (&str, &[&str]) = ("FLUSHING LINE", &["7"]);
const SHUTTLE: (&str, &[&str]) = ("SHUTTLE", &["S"]);
const SEVENTH: (&str, &[&str]) = ("7 AV LINE", &["1", "2", "3"]);
const BROADWAY: (&str, &[&str]) = ("BROADWAY LINE", &["N", "Q", "R", "W"]);

const fn way(
    chamber: usize,
    far_end: bool,
    texts: [(&'static str, &'static [&'static str]); 2],
) -> Way {
    Way {
        chamber,
        far_end,
        texts,
    }
}

/// The concourses are in the order of `tools/bakers/subway_joined.py`.
const GRAND_CENTRAL: [Way; 4] = [
    way(1, false, [LEXINGTON, SHUTTLE]),
    way(1, true, [SHUTTLE, LEXINGTON]),
    way(2, false, [FLUSHING, LEXINGTON]),
    way(2, true, [LEXINGTON, FLUSHING]),
];
const TIMES_SQUARE: [Way; 4] = [
    way(4, false, [SEVENTH, SHUTTLE]),
    way(4, true, [SHUTTLE, SEVENTH]),
    way(5, false, [SEVENTH, BROADWAY]),
    way(5, true, [BROADWAY, SEVENTH]),
];

/// Everything of a joined station that a plain one has not.
pub(super) fn build(w: &mut Works) {
    let plan = w.plan;
    for pier in &plan.piers {
        clad(w, pier);
    }
    let design = plan.design;
    for wall in &plan.walls {
        if let Use::Hall(index) = wall.kind
            && let Some(mark) = mark(design, index)
        {
            frieze(w, wall, &mark);
        }
    }
    let ways: &[Way] = match design {
        Design::GrandCentral => &GRAND_CENTRAL,
        Design::TimesSquare => &TIMES_SQUARE,
        _ => &[],
    };
    for way in ways {
        hang(w, way);
    }
    if design == Design::TimesSquare {
        if let Some(wall) = mural_wall(plan, w.era) {
            mural(&mut w.plain, &face(&wall, 1.42));
        }
        if let Some(wall) = revel_wall(plan, w.era) {
            revel(&mut w.plain, &wall);
        }
    }
}

/// A sign's face at the middle of a wall, `y` over the floor.
fn face(wall: &Wall, y: f32) -> Board {
    let out = up(wall.inward, 0.0);
    Board {
        centre: up((wall.from + wall.to) / 2.0, wall.floor + y) + out * 0.012,
        along: Vec3::Y.cross(out),
        out,
    }
}

fn clad(w: &mut Works, pier: &Pier) {
    let h = PIER_HALF_M;
    let l = Light::WALL;
    let white = dim(rgb(0xf1efe6), l);
    let (band, edge) = (dim(w.look.band, l), dim(w.look.edge, l));
    let foot = dim(rgb(0x77736a), l);
    let side = pier.along.perp();
    let (f, top) = (pier.floor, pier.top);
    for (out, along) in [
        (pier.along, side),
        (-pier.along, side),
        (side, pier.along),
        (-side, pier.along),
    ] {
        let (a, b) = (pier.at + out * h - along * h, pier.at + out * h + along * h);
        for (low, high, c) in [
            (f, f + 0.22, foot),
            (f + 0.22, top - 0.62, white),
            (top - 0.62, top - 0.58, edge),
            (top - 0.58, top - 0.32, band),
            (top - 0.32, top - 0.28, edge),
            (top - 0.28, top, white),
        ] {
            w.tiled.band((a, b), (low, high), [c, c], 0.0, out);
        }
        let facing = up(out, 0.0);
        let board = Board {
            centre: up(pier.at + out * (h + 0.006), f + 1.75),
            along: Vec3::Y.cross(facing),
            out: facing,
        };
        let ink = dim(rgb(0x4b4436), l);
        board.write(&mut w.plain, "42", Vec2::ZERO, 0.16, 0.0, ink);
    }
}

fn frieze(w: &mut Works, wall: &Wall, mark: &Mark) {
    const EVERY_M: f32 = 4.57;
    let line = [wall.from, wall.to];
    let [low, high] = w.band(wall.kind);
    let middle = (low + high) / 2.0;
    for (p, _) in spaced(&line, EVERY_M) {
        let out = up(wall.inward, 0.0);
        let board = Board {
            centre: up(p, wall.floor + middle) + out * 0.012,
            along: Vec3::Y.cross(out),
            out,
        };
        let half = (high - low) / 2.0 + 0.03;
        let l = Light::WALL;
        let edge = dim(w.look.edge, l);
        let panel = |paint: &mut Paint, half: f32, out: f32, c: Colour| {
            board.panel(paint, Vec2::ZERO, Vec2::splat(half), out, c);
        };
        panel(&mut w.plain, half, 0.0, edge);
        match mark {
            Mark::Letters(text) => {
                panel(&mut w.plain, half - 0.04, 0.004, dim(rgb(0xf0ead6), l));
                let ink = dim(w.look.tablet[0], l);
                let height = if text.len() > 1 { 0.2 } else { 0.26 };
                board.write(&mut w.plain, text, Vec2::ZERO, height, 0.008, ink);
            }
            Mark::Locomotive => locomotive(&mut w.plain, &board, half - 0.04),
        }
    }
}

fn shape(paint: &mut Paint, board: &Board, points: &[[f32; 2]], out: f32, colour: Colour) {
    let corners: Vec<_> = points
        .iter()
        .map(|&p| (board.at(p.into(), out), colour, Vec2::ZERO))
        .collect();
    paint.face(&corners, board.out);
}

fn disc(paint: &mut Paint, board: &Board, at: [f32; 2], r: f32, out: f32, colour: Colour) {
    let rim: Vec<[f32; 2]> = (0..18)
        .map(|i| {
            let (s, c) = (i as f32 / 18.0 * std::f32::consts::TAU).sin_cos();
            [at[0] + r * c, at[1] + r * s]
        })
        .collect();
    shape(paint, board, &rim, out, colour);
}

/// A locomotive head on, in a burst of steam: `r` is half the panel's side.
fn locomotive(paint: &mut Paint, board: &Board, r: f32) {
    let l = Light::WALL;
    let [buff, gold, grey, dark, bright] =
        [0xcdbb7e, 0xb39a4c, 0x7f8790, 0x3b3f45, 0xf3e7b5].map(|c| dim(rgb(c), l));
    board.panel(paint, Vec2::ZERO, Vec2::splat(r), 0.003, buff);
    for i in 0..12 {
        let turn = |x: f32| {
            let (s, c) = ((i as f32 + x) / 12.0 * std::f32::consts::TAU).sin_cos();
            // Out to the panel's edge.
            let k = r / s.abs().max(c.abs());
            [c * k, s * k]
        };
        shape(
            paint,
            board,
            &[[0.0, 0.0], turn(-0.22), turn(0.22)],
            0.005,
            gold,
        );
    }
    let at = |points: &[[f32; 2]]| -> Vec<[f32; 2]> {
        points.iter().map(|p| [p[0] * r, p[1] * r]).collect()
    };
    // The chimney, the boiler's front with its lamp, the beam, and the pilot over the rails.
    let chimney = at(&[[-0.13, 0.4], [0.13, 0.4], [0.24, 0.86], [-0.24, 0.86]]);
    shape(paint, board, &chimney, 0.007, dark);
    disc(paint, board, [0.0, 0.1 * r], 0.44 * r, 0.009, dark);
    disc(paint, board, [0.0, 0.1 * r], 0.36 * r, 0.011, grey);
    disc(paint, board, [0.0, 0.14 * r], 0.13 * r, 0.013, bright);
    let beam = at(&[[-0.56, -0.42], [0.56, -0.42], [0.56, -0.28], [-0.56, -0.28]]);
    shape(paint, board, &beam, 0.012, dark);
    for i in -3..=3 {
        let (x0, x1) = (i as f32 * 0.13, i as f32 * 0.2);
        let bar = at(&[
            [x0 - 0.04, -0.42],
            [x1 - 0.045, -0.9],
            [x1 + 0.045, -0.9],
            [x0 + 0.04, -0.42],
        ]);
        shape(paint, board, &bar, 0.01, dark);
    }
}

/// A sign on two rods under the ceiling.
fn hang(w: &mut Works, way: &Way) {
    let Some(&(centre, dir, half)) = w.plan.chambers.get(way.chamber) else {
        return;
    };
    let end = if way.far_end { 1.0 } else { -1.0 };
    let floor = w.plan.spaces_floor();
    let y = floor + 2.32;
    // Going in, one looks from the end to the middle; the sign's front looks back at the end.
    let out = up(dir * end, 0.0);
    let across = Vec3::Y.cross(out);
    let black = w.era.black_signs();
    let ground = rgb(if black { 0x111111 } else { 0x16325c });
    let wide = 1.75;
    // One either side of the piers down its middle.
    for side in [-0.52, 0.52] {
        let p = centre + dir * (end * (half.x - 7.0)) + dir.perp() * (side * half.y);
        let middle = up(p, y);
        w.plain
            .block(middle, across, Vec3::new(wide, 0.19, 0.03), ground, ALL);
        for e in [-0.8, 0.8] {
            let q = middle + across * (e * wide);
            let (low, high) = (q + Vec3::Y * 0.19, q.with_y(floor + 2.8));
            w.plain.bar(low, high, [0.012; 2], 5, rgb(0x303030));
        }
        let front = Board {
            centre: middle + out * 0.034,
            along: across,
            out,
        };
        // What lies ahead for those going in is what they read last on coming out the other way.
        for (board, (text, routes)) in [front, front.back(0.068)].into_iter().zip(way.texts) {
            let ink = rgb(0xf6f6f2);
            let height = 0.15;
            let discs = if black { routes.len() } else { 0 };
            let total = letters::width(text, height) + discs as f32 * 0.33;
            let mut x = -total / 2.0 + 0.13;
            for r in routes.iter().take(discs) {
                let ink = letters::route(r).map(rgb);
                board.disc(&mut w.plain, Vec2::new(x, 0.0), 0.13, r, ink);
                x += 0.33;
            }
            let at = Vec2::new(total / 2.0 - letters::width(text, height) / 2.0, 0.0);
            board.write(&mut w.plain, text, at, height, 0.004, ink);
        }
    }
}

/// The longest stretch of wall along the concourse `chamber`.
fn long_wall(plan: &Plan, chamber: usize) -> Option<Wall> {
    let &(centre, dir, half) = plan.chambers.get(chamber)?;
    let beside = |w: &&Wall| {
        let mid = (w.from + w.to) / 2.0 - centre;
        let along = (w.to - w.from).normalize().dot(dir).abs() > 0.99;
        w.kind == Use::TicketHall
            && along
            && (mid.dot(dir.perp()).abs() - half.y).abs() < 0.1
            && mid.dot(dir).abs() < half.x
    };
    let length = |w: &Wall| w.from.distance(w.to);
    let mut all: Vec<Wall> = plan.walls.iter().filter(beside).copied().collect();
    all.sort_by(|a, b| length(b).total_cmp(&length(a)));
    all.first().copied()
}

/// Where the mural hangs under 42nd Street, since 2002.
pub(super) fn mural_wall(plan: &Plan, era: Era) -> Option<Wall> {
    let shown = plan.design == Design::TimesSquare && era.year >= CalendarYear(2002);
    let wall = shown.then(|| long_wall(plan, 4))??;
    (wall.from.distance(wall.to) > MURAL_M[0] + 1.0).then_some(wall)
}

/// The wall under 41st Street with the revellers, since 2008.
pub(super) fn revel_wall(plan: &Plan, era: Era) -> Option<Wall> {
    let shown = plan.design == Design::TimesSquare && era.year >= CalendarYear(2008);
    shown.then(|| long_wall(plan, 5))?
}

/// The mural's length and height (m): 53 feet by 6.
const MURAL_M: [f32; 2] = [16.2, 1.83];

/// Trains of tomorrow under a city of tomorrow, in flat colours, black lines and dots.
fn mural(paint: &mut Paint, board: &Board) {
    let [wide, high] = MURAL_M.map(|v| v / 2.0);
    let [black, white, yellow, blue, red, pale] =
        [0x141414, 0xf7f5ec, 0xf6cf2f, 0x2456a8, 0xd4322b, 0xa9c4e6].map(|c| dim(rgb(c), 1.0));
    let rim = Vec2::new(wide + 0.05, high + 0.05);
    board.panel(paint, Vec2::ZERO, rim, 0.0, black);
    board.panel(paint, Vec2::ZERO, Vec2::new(wide, high), 0.004, white);
    // Dots in rows over the sky.
    let (rows, columns) = (9, 118);
    for i in 0..columns {
        for j in 0..rows {
            let x = -wide + 0.08 + (i as f32 + 0.5 * (j % 2) as f32) * 0.137;
            let y = high - 0.09 - j as f32 * 0.1;
            if x < wide - 0.06 {
                board.panel(paint, Vec2::new(x, y), Vec2::splat(0.027), 0.006, blue);
            }
        }
    }
    // Towers, stepped back, with a mast on every third.
    for i in 0..15 {
        let x = -wide + 0.75 + i as f32 * 1.05;
        let tall = 0.55 + 0.5 * ((i * 7) % 5) as f32 / 4.0;
        let colour = [yellow, pale, white][i % 3];
        for (k, (half, share)) in [(0.36, 0.55), (0.25, 0.82), (0.13, 1.0)]
            .into_iter()
            .enumerate()
        {
            let top = -0.35 + tall * share;
            let at = Vec2::new(x, (top - 0.35) / 2.0);
            let size = Vec2::new(half, (top + 0.35) / 2.0);
            let out = 0.014 - k as f32 * 0.002;
            board.panel(paint, at, size + 0.022, out - 0.001, black);
            board.panel(paint, at, size, out, colour);
        }
        if i % 3 == 0 {
            let y = -0.35 + tall;
            let mast = [
                [x - 0.025, y],
                [x + 0.025, y],
                [x, (y + 0.4).min(high - 0.03)],
            ];
            shape(paint, board, &mast, 0.014, black);
        }
    }
    // The viaduct, and two bullet-nosed trains on it that pass each other.
    let deck = Vec2::new(wide, 0.05);
    board.panel(paint, Vec2::new(0.0, -0.36), deck, 0.018, black);
    for i in 0..13 {
        let x = -wide + 0.65 + i as f32 * 1.24;
        let pier = [
            [x - 0.09, -high],
            [x + 0.09, -high],
            [x + 0.22, -0.4],
            [x - 0.22, -0.4],
        ];
        shape(paint, board, &pier, 0.017, black);
    }
    for (nose, way, y, coat) in [(-0.6, -1.0, -0.12, red), (1.3, 1.0, -0.66, yellow)] {
        let x = |back: f32| nose - way * back;
        let long = if way < 0.0 {
            wide - 0.3 + nose
        } else {
            nose + wide - 1.6
        };
        let long = long.abs().min(7.2);
        let hull = |grow: f32| {
            [
                [x(-grow * 1.6), y - 0.12],
                [x(0.12), y + 0.02 + grow * 0.4],
                [x(0.55), y + 0.17 + grow],
                [x(1.05), y + 0.22 + grow],
                [x(long + grow), y + 0.22 + grow],
                [x(long + grow), y - 0.2 - grow],
                [x(0.2), y - 0.2 - grow],
            ]
        };
        shape(paint, board, &hull(0.03), 0.022, black);
        shape(paint, board, &hull(0.0), 0.025, coat);
        let stripe = Vec2::new((x(0.9) + x(long)) / 2.0, y - 0.12);
        let half = Vec2::new((long - 0.9) / 2.0, 0.03);
        board.panel(paint, stripe, half, 0.028, white);
        let windows = ((long - 1.2) / 0.42) as usize;
        for i in 0..windows {
            let at = Vec2::new(x(1.3 + i as f32 * 0.42), y + 0.07);
            board.panel(paint, at, Vec2::new(0.155, 0.08), 0.028, black);
            board.panel(paint, at, Vec2::new(0.135, 0.06), 0.031, pale);
        }
        let screen = [
            [x(0.42), y + 0.07],
            [x(0.62), y + 0.15],
            [x(0.98), y + 0.15],
            [x(0.98), y + 0.02],
        ];
        shape(paint, board, &screen, 0.028, pale);
        for i in 0..4 {
            let at = Vec2::new(x(long + 0.45), y - 0.14 + i as f32 * 0.1);
            board.panel(
                paint,
                at,
                Vec2::new(0.3 - 0.05 * i as f32, 0.012),
                0.022,
                black,
            );
        }
    }
}

/// People on their way home from a party, one beside the other in glass mosaic.
fn revel(paint: &mut Paint, wall: &Wall) {
    const EVERY_M: f32 = 1.5;
    let length = wall.from.distance(wall.to);
    let board = face(wall, 0.28);
    let count = ((length - 2.0) / EVERY_M) as usize;
    let coats = [0xb3282d, 0x2b4c8c, 0x7a3f86, 0x2d7a55, 0xd08a26, 0x37383d];
    let skins = [0x8a5a3c, 0xe0b08c, 0xb98058, 0x5f3d28, 0xf0c8a4];
    for i in 0..count {
        let x = (i as f32 - (count - 1) as f32 / 2.0) * EVERY_M;
        let dress = i % 3 == 1;
        let c = |hex: u32| dim(rgb(hex), 0.96);
        let coat = c(coats[(i * 5 + i / 7 * 2) % coats.len()]);
        let skin = c(skins[(i * 3 + 1) % skins.len()]);
        let dark = c(0x22242a);
        let gold = c(0xe8bf3a);
        let tall = 0.82 + 0.05 * ((i * 7) % 4) as f32 / 3.0;
        let at = |points: &[[f32; 2]]| -> Vec<[f32; 2]> {
            points.iter().map(|p| [x + p[0], p[1] * tall]).collect()
        };
        let mut part = |points: &[[f32; 2]], out: f32, colour: Colour| {
            shape(paint, &board, &at(points), out, colour);
        };
        // Legs, a coat or a dress, and arms: one down, one up with a horn or a glass.
        let stride = if i % 2 == 0 { 0.1 } else { 0.03 };
        for side in [-1.0, 1.0] {
            let foot = side * (0.09 + stride);
            let leg = [
                [side * 0.02, 0.8],
                [side * 0.16, 0.8],
                [foot + side * 0.05, 0.0],
                [foot - side * 0.05, 0.0],
            ];
            part(&leg, 0.003, if dress { skin } else { dark });
        }
        let hem = if dress { (0.32, 0.55) } else { (0.23, 0.72) };
        let body = [
            [-hem.0, hem.1],
            [hem.0, hem.1],
            [0.13, 1.05],
            [0.21, 1.42],
            [-0.21, 1.42],
            [-0.13, 1.05],
        ];
        // Two convex halves: the waist is narrow.
        part(&[body[0], body[1], body[2], body[5]], 0.006, coat);
        part(&[body[5], body[2], body[3], body[4]], 0.006, coat);
        let up_side = if i % 4 < 2 { 1.0 } else { -1.0 };
        part(
            &[
                [up_side * 0.14, 1.4],
                [up_side * 0.2, 1.3],
                [up_side * 0.5, 1.62],
                [up_side * 0.44, 1.68],
            ],
            0.009,
            coat,
        );
        part(
            &[
                [-up_side * 0.15, 1.4],
                [-up_side * 0.22, 1.38],
                [-up_side * 0.34, 0.9],
                [-up_side * 0.26, 0.88],
            ],
            0.009,
            coat,
        );
        if i % 2 == 0 {
            part(
                &[
                    [up_side * 0.44, 1.62],
                    [up_side * 0.5, 1.66],
                    [up_side * 0.6, 1.96],
                    [up_side * 0.42, 1.94],
                ],
                0.012,
                gold,
            );
        }
        let head = 1.6 * tall;
        disc(paint, &board, [x, head], 0.115, 0.012, skin);
        let hat = [
            [x - 0.12, head + 0.07],
            [x + 0.12, head + 0.07],
            [x, head + 0.36],
        ];
        shape(
            paint,
            &board,
            &hat,
            0.015,
            if i % 2 == 0 { coat } else { gold },
        );
    }
    // Paper streamers and confetti over them.
    for i in 0..(count * 9) {
        let x = (i as f32 / (count * 9) as f32 - 0.5) * (count as f32 * EVERY_M);
        let y = 0.25 + ((i * 37) % 100) as f32 / 100.0 * 1.6;
        let colour = rgb([0xb3282d, 0x2b4c8c, 0xe8bf3a, 0x2d7a55][i % 4]);
        board.panel(paint, Vec2::new(x, y), Vec2::splat(0.018), 0.002, colour);
    }
}
