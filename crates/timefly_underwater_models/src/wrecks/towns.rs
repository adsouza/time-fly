//! The two towns that sank off the Nile's Canopic mouth: what the divers found of their temples,
//! about the middle of each, `+x` toward the bearing in the list, `+z` to the right of it.
//!
//! Most of both lies under sand and clay. What is known to be there is drawn as if it had been laid
//! bare and left where it was.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::prelude::*;
use timefly_geom::taper;

use super::hulk::{Hulk, Lines, Stuff, about, chance, mound, turned};
use super::stow::{Stow, tries};
use super::timber::{stone_anchor, strewn_jar};

/// A stretch of wall `wide` across from `from` to `to`, in courses of big blocks: `left(t)` of them
/// are left at the share `t` of its length.
fn wall(h: &mut Hulk, [from, to]: [Vec2; 2], wide: f32, seed: usize, left: impl Fn(f32) -> f32) {
    const HIGH_M: f32 = 0.62;
    let way = to - from;
    let long = way.length();
    let turn = Quat::from_rotation_y(-way.to_angle());
    let ahead = turn * Vec3::X;
    let count = (long / 1.7).round().max(1.0) as usize;
    let each = long / count as f32;
    for course in 0..5 {
        // Every other course is shifted by half a block, as masons lay them.
        let shift = if course % 2 == 0 { 0.0 } else { 0.5 };
        for k in 0..count - course % 2 {
            let t = (k as f32 + 0.5 + shift) / count as f32;
            let s = seed + 211 * course + k;
            if left(t) + about(s, 0.9) < course as f32 {
                continue;
            }
            let at = Vec3::new(from.x, 0.0, from.y) + ahead * long * t;
            let y = 0.18 + (HIGH_M + 0.01) * course as f32;
            let slip = turn * Vec3::new(0.0, 0.0, about(s + 1, 0.05 + 0.04 * course as f32));
            let size = Vec3::new(each - 0.05, HIGH_M, wide - 0.3 * chance(s + 2));
            let twist = Quat::from_rotation_y(about(s + 3, 0.025));
            h.block(
                Stuff::Limestone,
                at + Vec3::Y * y + slip,
                size,
                turn * twist,
            );
        }
    }
}

/// `count` blocks fallen from the walls, heaped no more than `high_m` where they are thick. `spot`
/// says where, by a seed.
fn rubble(
    h: &mut Hulk,
    stow: &mut Stow,
    (count, seed, high_m): (usize, usize, f32),
    spot: impl Fn(usize) -> Vec2,
) {
    for k in 0..count {
        let s = seed + 17 * k;
        let long = 0.8 + 1.1 * chance(s + 1);
        let size = long
            * Vec3::new(
                1.0,
                0.42 + 0.16 * chance(s + 2),
                0.55 + 0.25 * chance(s + 3),
            );
        let spots = tries(s).map(|s| {
            let at = spot(s);
            let turn = Quat::from_euler(
                EulerRot::YXZ,
                TAU * chance(s + 4),
                about(s + 5, 0.3),
                about(s + 6, 0.3),
            );
            (Vec3::new(at.x, 0.12, at.y), turn)
        });
        let round = [-size / 2.0, size / 2.0];
        if let Some((at, turn)) = stow.find(h, round, (Vec3::Y, high_m), spots) {
            h.block(Stuff::Limestone, at, size, turn);
        }
    }
}

/// A column's shaft, `long` metres, lying from `foot` toward `yaw`, its lower end the thicker.
fn fallen_shaft(h: &mut Hulk, stuff: Stuff, foot: Vec2, yaw: f32, [radius, long]: [f32; 2]) {
    let lay = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-FRAC_PI_2);
    let foot = Vec3::new(foot.x, 0.7 * radius, foot.y);
    h.solid(stuff, |b| turned(b, foot, lay, &shaft(radius, long), 16));
}

/// The stump of a column that still stands.
fn stump(h: &mut Hulk, stuff: Stuff, at: Vec2, [radius, high]: [f32; 2], seed: usize) {
    let lay = Quat::from_rotation_z(about(seed, 0.06));
    let foot = Vec3::new(at.x, -0.2, at.y);
    h.solid(stuff, |b| turned(b, foot, lay, &shaft(radius, high), 16));
}

fn shaft(r: f32, long: f32) -> [[f32; 2]; 6] {
    [
        [0.0, 0.0],
        [1.08 * r, 0.0],
        [1.08 * r, 0.12],
        [r, 0.16],
        [0.88 * r, long],
        [0.0, long - 0.03],
    ]
}

/// The parts a colossus broke into.
#[derive(Clone, Copy)]
enum Part {
    /// The feet on their plinth, up to the hem.
    Legs,
    Body,
    Head,
}

/// Which of the three before the temple.
#[derive(Clone, Copy, PartialEq)]
enum Who {
    King,
    Queen,
    /// The Nile's flood, a stout man with a tray of loaves.
    Hapy,
}

/// A part of a figure 5 m high in red granite, a leg put forward, that looks along `+x`. `foot` is
/// where the middle of its plinth's underside is, or would be.
fn colossus(h: &mut Hulk, who: Who, part: Part, foot: Vec3, lay: Quat) {
    let p = |x: f32, y: f32, z: f32| foot + lay * Vec3::new(x, y, z);
    h.solid(Stuff::Granite, |b| match part {
        Part::Legs => {
            b.cuboid(p(0.1, 0.2, 0.0), Vec3::new(1.8, 0.4, 1.3), lay);
            b.cuboid(p(-0.42, 1.25, 0.0), Vec3::new(0.34, 1.8, 0.62), lay);
            for (z, x) in [(-0.24, 0.42), (0.24, -0.06)] {
                let hem = if who == Who::Queen { 0.17 } else { 0.21 };
                taper(b, p(x, 0.4, z), p(0.55 * x, 1.2, z), 0.15, 0.2);
                taper(b, p(0.55 * x, 1.2, z), p(0.2 * x, 2.1, z), 0.2, hem + 0.08);
                b.cuboid(p(x + 0.2, 0.48, z), Vec3::new(0.62, 0.17, 0.24), lay);
            }
        }
        Part::Body => {
            b.cuboid(p(-0.42, 2.9, 0.0), Vec3::new(0.3, 1.5, 0.6), lay);
            for z in [-0.2, 0.2] {
                taper(b, p(0.02, 1.75, z), p(0.0, 2.55, 0.7 * z), 0.37, 0.27);
            }
            let stout = if who == Who::Hapy { 0.42 } else { 0.32 };
            taper(b, p(0.0, 2.4, 0.0), p(0.04, 2.9, 0.0), 0.33, stout);
            taper(b, p(0.04, 2.9, 0.0), p(0.0, 3.5, 0.0), stout, 0.44);
            taper(b, p(0.0, 3.5, 0.0), p(0.0, 3.78, 0.0), 0.44, 0.16);
            for z in [-1.0, 1.0] {
                b.prism(p(0.0, 3.55, 0.36 * z), p(0.0, 3.5, 0.62 * z), 0.17);
                b.prism(p(0.0, 3.55, 0.6 * z), p(-0.03, 2.75, 0.64 * z), 0.14);
                let hand = match who {
                    Who::Hapy => p(0.75, 2.72, 0.42 * z),
                    // The king's hands are at his sides; the queen's too.
                    _ => p(0.06, 2.0, 0.6 * z),
                };
                b.prism(p(-0.03, 2.75, 0.64 * z), hand, 0.12);
            }
            if who == Who::Hapy {
                b.cuboid(p(0.85, 2.82, 0.0), Vec3::new(0.75, 0.14, 1.2), lay);
                for (x, z) in [(0.75, -0.35), (0.95, 0.0), (0.75, 0.35)] {
                    taper(b, p(x, 2.88, z), p(x, 3.08, z), 0.15, 0.1);
                }
            }
        }
        Part::Head => {
            let face = [
                [0.0, 0.0],
                [0.14, 0.0],
                [0.16, 0.12],
                [0.25, 0.24],
                [0.29, 0.42],
                [0.27, 0.6],
                [0.15, 0.72],
                [0.0, 0.74],
            ];
            turned(b, p(0.05, 3.7, 0.0), lay, &face, 14);
            // A nose, and the headcloth or wig behind the ears.
            taper(b, p(0.3, 4.2, 0.0), p(0.36, 4.02, 0.0), 0.03, 0.06);
            b.cuboid(p(-0.14, 4.0, 0.0), Vec3::new(0.32, 0.8, 0.72), lay);
            match who {
                Who::King => {
                    taper(b, p(-0.02, 4.32, 0.0), p(-0.06, 4.72, 0.0), 0.31, 0.36);
                    taper(b, p(-0.04, 4.6, 0.0), p(-0.12, 5.2, 0.0), 0.24, 0.1);
                }
                Who::Queen => {
                    taper(b, p(-0.04, 4.36, 0.0), p(-0.04, 4.6, 0.0), 0.24, 0.28);
                    taper(b, p(-0.1, 4.95, 0.0), p(0.0, 4.95, 0.0), 0.34, 0.34);
                }
                Who::Hapy => {
                    for z in [-0.18, 0.0, 0.18] {
                        taper(
                            b,
                            p(-0.04, 4.36, 0.5 * z),
                            p(-0.04, 5.0, 1.5 * z),
                            0.08,
                            0.14,
                        );
                    }
                }
            }
        }
    });
}

/// Lays one part of a colossus down on its back: its middle, `mid` metres up the figure, comes to
/// lie at `at`, its head toward `yaw`, rolled a little.
fn lie(h: &mut Hulk, (who, part): (Who, Part), at: Vec2, [yaw, roll]: [f32; 2]) {
    let mid = match part {
        Part::Legs => 1.0,
        Part::Body => 2.8,
        Part::Head => 4.3,
    };
    let lay = Quat::from_rotation_y(yaw)
        * Quat::from_rotation_x(roll)
        * Quat::from_rotation_z(-FRAC_PI_2)
        * Quat::from_rotation_y(std::f32::consts::PI);
    let foot = Vec3::new(at.x, 0.42, at.y) - lay * Vec3::Y * mid;
    colossus(h, who, part, foot, lay);
}

/// A flat stone `thick` through whose edge runs through the points, its top at `y`.
fn slab(h: &mut Hulk, stuff: Stuff, edge: &[Vec2], [y, thick]: [f32; 2]) {
    let middle = edge.iter().sum::<Vec2>() / edge.len() as f32;
    h.solid(stuff, |b| {
        for (k, &p) in edge.iter().enumerate() {
            let q = edge[(k + 1) % edge.len()];
            let up = |p: Vec2| Vec3::new(p.x, y, p.y);
            let down = |p: Vec2| Vec3::new(p.x, y - thick, p.y);
            // Whichever way round the edge runs.
            let out = (p - middle).perp_dot(q - middle) > 0.0;
            let (p, q) = if out { (p, q) } else { (q, p) };
            b.add(
                &[up(middle), up(p), up(q), down(p), down(q)],
                &[[0, 2, 1], [1, 2, 4], [1, 4, 3]],
            );
        }
    });
}

/// The stele of Ptolemy VIII, 6 m by 3 m with a round head, face up in the pieces it broke into.
fn great_stele(h: &mut Hulk, at: Vec2, yaw: f32) {
    let half = 1.55;
    let row = |k: usize, x: f32| {
        let bend = |j: usize| x + about(900 + 10 * k + j, 0.35);
        [
            Vec2::new(bend(0), -half),
            Vec2::new(bend(1), about(k, 0.4)),
            Vec2::new(bend(2), half),
        ]
    };
    let rows = [
        [-half, 0.0, half].map(|z| Vec2::new(-3.0, z)),
        row(1, -1.5),
        row(2, 0.1),
        row(3, 1.4),
    ];
    let mut pieces: Vec<Vec<Vec2>> = Vec::new();
    for w in rows.windows(2) {
        for side in 0..2 {
            pieces.push(vec![w[0][side], w[1][side], w[1][side + 1], w[0][side + 1]]);
        }
    }
    let head = (0..=10).map(|k| Vec2::from_angle(-FRAC_PI_2 + 0.1 * k as f32 * 2.0 * FRAC_PI_2));
    let head = head.map(|v| Vec2::new(1.5 + 1.5 * v.x, half * v.y));
    pieces.push(rows[3].iter().rev().copied().chain(head).collect());
    let turn = Vec2::from_angle(-yaw);
    for (k, piece) in pieces.iter().enumerate() {
        let middle = piece.iter().sum::<Vec2>() / piece.len() as f32;
        // The pieces have come a hand's breadth apart.
        let shift = middle * 0.12 + Vec2::new(about(k + 40, 0.06), about(k + 60, 0.06));
        let edge: Vec<Vec2> = piece.iter().map(|p| at + turn.rotate(*p + shift)).collect();
        slab(
            h,
            Stuff::Granite,
            &edge,
            [0.3 + 0.05 * chance(k + 80), 0.42],
        );
    }
}

/// A shrine cut from one block, `[deep, high, wide]`, its niche open to `+x`, under a low pyramid.
fn naos(h: &mut Hulk, stuff: Stuff, foot: Vec3, lay: Quat, size: Vec3) {
    let p = |x: f32, y: f32, z: f32| foot + lay * (Vec3::new(x, y, z) * size);
    let top = 0.84;
    h.solid(stuff, |b| {
        let mut part = |lo: Vec3, hi: Vec3| {
            let mid = (lo + hi) / 2.0;
            b.cuboid(p(mid.x, mid.y, mid.z), (hi - lo) * size, lay);
        };
        part(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 0.26, 0.5));
        part(Vec3::new(-0.5, 0.74, -0.5), Vec3::new(0.5, top, 0.5));
        part(Vec3::new(-0.5, 0.26, -0.5), Vec3::new(-0.3, 0.74, 0.5));
        part(Vec3::new(-0.3, 0.26, -0.5), Vec3::new(0.5, 0.74, -0.28));
        part(Vec3::new(-0.3, 0.26, 0.28), Vec3::new(0.5, 0.74, 0.5));
        let ring = [(-0.5, -0.5), (-0.5, 0.5), (0.5, 0.5), (0.5, -0.5)];
        for k in 0..4 {
            let ((x0, z0), (x1, z1)) = (ring[k], ring[(k + 1) % 4]);
            let roof = [p(x0, top, z0), p(x1, top, z1), p(0.0, 1.0, 0.0)];
            b.add(&roof, &[[0, 1, 2]]);
        }
    });
}

/// A sphinx on its plinth, its face gone, that looks along `yaw`.
fn sphinx(h: &mut Hulk, at: Vec2, yaw: f32, tip: f32) {
    let lay = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(tip);
    let p = |x: f32, y: f32, z: f32| Vec3::new(at.x, 0.0, at.y) + lay * Vec3::new(x, y, z);
    h.solid(Stuff::Limestone, |b| {
        b.cuboid(p(0.0, 0.15, 0.0), Vec3::new(2.3, 0.5, 0.85), lay);
        taper(b, p(-0.9, 0.72, 0.0), p(0.35, 0.86, 0.0), 0.36, 0.33);
        for z in [-0.24, 0.24] {
            b.cuboid(p(0.65, 0.5, z), Vec3::new(0.95, 0.2, 0.2), lay);
            taper(
                b,
                p(-0.95, 0.6, 1.2 * z),
                p(-0.3, 0.52, 1.4 * z),
                0.24,
                0.14,
            );
        }
        taper(b, p(0.4, 0.8, 0.0), p(0.5, 1.25, 0.0), 0.3, 0.24);
        taper(b, p(0.5, 1.2, 0.0), p(0.52, 1.62, 0.0), 0.31, 0.2);
    });
}

/// The bottom of a river ship of 27 m on her side of the canal, a load of temple blocks on her.
fn crushed_ship(h: &mut Hulk, stow: &mut Stow, at: Vec2, yaw: f32) {
    let lines = Lines {
        length: 27.0,
        beam: 8.0,
        depth: 2.6,
        full: [2.4, 2.4],
        sheer: [1.4, 1.4],
        rake: [1.6, 1.6],
        counter: 0.0,
        bilge: 0.8,
    };
    let mut ship = Hulk::default();
    ship.hull(
        &lines,
        0.7,
        |_| Stuff::BlackOak,
        |u, y, z| {
            let port = usize::from(z > 0.0);
            let left = [0.55, 1.35][port] + 0.7 * chance((u * 30.0 + 60.0) as usize + 91 * port);
            y > left
        },
    );
    let high = |x: f32, z: f32| {
        let s = (x * 3.0 + 80.0) as usize;
        [1.0, 1.9][usize::from(z > 0.0)] + about(s, 0.4)
    };
    ship.ribs(&lines, [-11.0, 11.0], (1.15, 0.2), Stuff::BlackOak, high);
    ship.spar(
        Stuff::BlackOak,
        Vec3::new(-11.5, 0.35, 0.0),
        Vec3::new(11.5, 0.35, 0.0),
        0.16,
    );
    let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.1);
    let middle = Vec3::new(at.x, -0.25, at.y);
    h.add(&ship, |p| middle + turn * p);
    let ahead = Vec2::from_angle(-yaw);
    rubble(h, stow, (34, 7_000, 1.6), |s| {
        at + ahead * (3.0 + about(s + 8, 6.5)) + ahead.perp() * about(s + 9, 2.6)
    });
    for k in 0..9 {
        strewn_jar(h, stow, Stuff::Clay, 0.75, 7_900 + 31 * k, |s| {
            let p = at + ahead * (about(s + 3, 3.5) - 9.5) + ahead.perp() * about(s + 4, 3.8);
            Vec3::new(p.x, 0.0, p.y)
        });
    }
}

/// The temple of Amun-Gereb at Thonis, fallen when the clay under it gave way, and what lay round
/// it: `+x` is the holy of holies' end, and the gate stood at the other.
pub fn thonis() -> Hulk {
    let mut h = Hulk::default();
    let mut stow = Stow::default();
    let v = Vec2::new;
    // The precinct's walls, 130 by 58 m, highest at the corners.
    let ends = |t: f32| 0.2 + 2.6 * (2.0 * t - 1.0).abs().powi(3);
    wall(&mut h, [v(-62.0, -28.0), v(-6.0, -28.0)], 2.4, 100, ends);
    wall(&mut h, [v(6.0, -28.0), v(64.0, -28.0)], 2.4, 1_300, ends);
    wall(&mut h, [v(-34.0, 28.0), v(24.0, 28.0)], 2.4, 2_500, |t| {
        2.2 - 2.4 * t
    });
    wall(&mut h, [v(64.0, -26.0), v(64.0, 20.0)], 2.4, 3_700, |t| {
        2.4 - 2.0 * t
    });
    // The gate's two towers.
    for (z, high) in [(-11.0, 4.2), (11.0, 2.4)] {
        for x in [-64.4, -60.8] {
            let seed = 4_900 + (x + 80.0) as usize * 40 + (z + 20.0) as usize;
            wall(&mut h, [v(x, z - 6.4), v(x, z + 6.4)], 3.4, seed, |t| {
                high - 2.0 * (2.0 * t - 1.0).abs()
            });
        }
    }
    // The hall and the sanctuary: walls inside the wall.
    wall(&mut h, [v(-8.0, 13.2), v(38.0, 13.2)], 1.6, 6_100, |t| {
        3.6 - 3.0 * t
    });
    wall(&mut h, [v(-8.0, -13.2), v(24.0, -13.2)], 1.6, 6_700, |t| {
        0.8 + 1.4 * t
    });
    wall(&mut h, [v(38.6, -11.0), v(38.6, 12.0)], 1.6, 7_300, |t| {
        1.0 + 2.4 * t
    });
    wall(&mut h, [v(14.0, -11.6), v(14.0, -2.6)], 1.4, 7_700, |_| 1.4);
    for k in 0..12 {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let at = v(-51.0 + 6.2 * (k / 2) as f32, 13.0 * side);
        if chance(k + 77) < 0.55 {
            let high = 0.9 + 2.2 * chance(k + 31);
            stump(&mut h, Stuff::Limestone, at, [0.75, high], k);
        } else {
            let yaw = -FRAC_PI_2 * side + about(k + 9, 0.5);
            let long = 3.0 + 3.0 * chance(k + 5);
            fallen_shaft(&mut h, Stuff::Limestone, at, yaw, [0.72, long]);
        }
    }
    // The shrine where a new king was given his titles still stands, a little out of true.
    let tilt = Quat::from_euler(EulerRot::YXZ, 3.0, 0.07, -0.05);
    let foot = Vec3::new(27.0, -0.3, 1.0);
    naos(&mut h, Stuff::Granite, foot, tilt, Vec3::new(2.2, 4.0, 2.4));
    // King, queen and the flood fell on their backs before the gate.
    for (part, at, turn) in [
        (Part::Legs, v(-68.6, -21.0), [2.9, 0.1]),
        (Part::Body, v(-71.4, -20.0), [2.6, -0.15]),
        (Part::Head, v(-73.6, -17.6), [2.1, 0.7]),
    ] {
        lie(&mut h, (Who::King, part), at, turn);
    }
    for (part, at, turn) in [
        (Part::Legs, v(-68.4, -4.0), [3.3, 0.0]),
        (Part::Body, v(-71.0, -3.4), [3.4, 0.1]),
        (Part::Head, v(-73.0, -2.0), [3.9, -0.5]),
    ] {
        lie(&mut h, (Who::Queen, part), at, turn);
    }
    for (part, at, turn) in [
        (Part::Legs, v(-68.0, 20.6), [2.8, 0.0]),
        (Part::Body, v(-70.9, 19.4), [2.8, 0.08]),
        (Part::Head, v(-73.5, 18.0), [2.4, -0.3]),
    ] {
        lie(&mut h, (Who::Hapy, part), at, turn);
    }
    great_stele(&mut h, v(-46.0, -1.0), 0.35);
    // A smaller stele, whole, with the taxes on Greek ships.
    let small = [
        [-0.95, -0.44],
        [0.75, -0.44],
        [0.95, 0.0],
        [0.75, 0.44],
        [-0.95, 0.44],
    ];
    let small = small.map(|[x, z]| v(-24.0, 6.5) + Vec2::from_angle(0.6).rotate(v(x, z)));
    slab(&mut h, Stuff::Basalt, &small, [0.22, 0.3]);
    for (at, yaw, tip) in [
        (v(-55.0, 6.4), 0.4, 0.05),
        (v(-33.0, -7.2), 1.9, 0.3),
        (v(-57.0, -17.0), 2.7, -0.1),
    ] {
        sphinx(&mut h, at, yaw, tip);
    }
    crushed_ship(&mut h, &mut stow, v(6.0, 35.5), 0.12);
    // Blocks: thick where the hall stood and along the south wall, which slid toward the canal.
    rubble(&mut h, &mut stow, (120, 10_000, 0.6), |s| {
        v(12.0 + about(s + 8, 28.0), about(s + 9, 14.0))
    });
    rubble(&mut h, &mut stow, (70, 20_000, 0.6), |s| {
        v(-20.0 + about(s + 8, 45.0), 24.0 + about(s + 9, 7.0))
    });
    rubble(&mut h, &mut stow, (60, 30_000, 0.6), |s| {
        v(-62.0 + about(s + 8, 9.0), about(s + 9, 24.0))
    });
    rubble(&mut h, &mut stow, (60, 40_000, 0.6), |s| {
        v(about(s + 8, 66.0), about(s + 9, 33.0))
    });
    for k in 0..14 {
        let s = 50_000 + 23 * k;
        let turn =
            Quat::from_rotation_y(TAU * chance(s)) * Quat::from_rotation_z(about(s + 1, 0.2));
        let size = [Vec3::new(-0.45, -0.12, -0.38), Vec3::new(0.45, 0.13, 0.38)];
        let spots = tries(s).map(|s| {
            let at = Vec3::new(20.0 + about(s + 2, 40.0), 0.1, 35.5 + about(s + 3, 4.5));
            (at, turn)
        });
        if let Some((at, turn)) = stow.find(&h, size, (Vec3::Y, 0.2), spots) {
            stone_anchor(&mut h, at, turn);
        }
    }
    for k in 0..26 {
        let stuff = if k % 3 == 0 {
            Stuff::PaleClay
        } else {
            Stuff::Clay
        };
        strewn_jar(
            &mut h,
            &mut stow,
            stuff,
            0.6 + 0.3 * chance(k),
            60_000 + 37 * k,
            |s| Vec3::new(about(s + 3, 66.0), 0.0, about(s + 4, 36.0)),
        );
    }
    h
}

/// The sanctuary at Canopus: the long wall with its paved landing, the row of ruins with shafts of
/// red granite, and what was built from the temple's stones. `+x` is north, `+z` east.
pub fn canopus() -> Hulk {
    let mut h = Hulk::default();
    let mut stow = Stow::default();
    let v = Vec2::new;
    // 3 m thick for its first 38 m, then 2.2 m.
    let x = -51.0;
    wall(&mut h, [v(x, -20.0), v(x + 12.0, -20.0)], 3.0, 100, |t| {
        2.4 - 1.0 * t
    });
    wall(
        &mut h,
        [v(x + 22.0, -20.0), v(x + 38.0, -20.0)],
        3.0,
        700,
        |t| 1.2 + 1.8 * t,
    );
    wall(
        &mut h,
        [v(x + 38.0, -20.0), v(51.0, -20.0)],
        2.2,
        1_300,
        |t| 0.6 + 1.6 * (9.0 * t).sin().abs(),
    );
    // Flagstones, 34 m from the south corner.
    for k in 0..49 {
        let (i, j) = (k % 7, k / 7);
        let at = v(
            x + 17.0 + 1.43 * (i as f32 - 3.0),
            -23.4 + 1.43 * (j as f32 - 3.0),
        );
        if chance(k + 210) < 0.12 {
            continue;
        }
        let turn =
            Quat::from_rotation_z(about(k + 220, 0.04)) * Quat::from_rotation_x(about(k, 0.04));
        let size = Vec3::new(1.38, 0.24, 1.38);
        let at = Vec3::new(at.x, 0.12 + 0.08 * chance(k + 230), at.y);
        h.block(Stuff::Limestone, at, size, turn);
    }
    // The row of ruins east of the wall, with the shafts that fell across it.
    wall(&mut h, [v(-54.0, 1.0), v(-22.0, 2.0)], 1.5, 3_000, |t| {
        0.4 + 1.4 * t
    });
    wall(&mut h, [v(4.0, 3.0), v(56.0, 4.0)], 1.5, 3_600, |t| {
        1.6 - 1.4 * t
    });
    for k in 0..15 {
        let at = v(-52.0 + 7.4 * k as f32, -5.5 + about(k + 300, 3.5));
        if k % 4 == 1 {
            let high = 0.8 + 1.7 * chance(k + 310);
            stump(&mut h, Stuff::Granite, at, [0.44, high], k + 320);
            continue;
        }
        let long = [5.4, 3.1, 4.4, 2.0][k % 4] * (0.9 + 0.2 * chance(k + 330));
        fallen_shaft(
            &mut h,
            Stuff::Granite,
            at,
            0.4 + about(k + 340, 1.2),
            [0.43, long],
        );
    }
    // The church, 30 m long: the feet of its walls, and the round basin beside it.
    for z in [13.0, 27.0] {
        wall(
            &mut h,
            [v(-16.0, z), v(14.0, z)],
            1.0,
            4_000 + z as usize * 50,
            |t| 1.4 - 1.2 * (t - 0.3).abs(),
        );
    }
    for x in [-16.5, 14.5] {
        let seed = 5_600 + (x + 20.0) as usize * 20;
        wall(&mut h, [v(x, 13.5), v(x, 26.5)], 1.0, seed, |_| 0.8);
    }
    for k in 0..10 {
        let at = v(-12.0 + 5.4 * (k / 2) as f32, [17.2, 22.8][k % 2]);
        if chance(k + 410) < 0.6 {
            stump(
                &mut h,
                Stuff::Marble,
                at,
                [0.3, 0.6 + 1.2 * chance(k)],
                k + 420,
            );
        }
    }
    let n = 14;
    for k in 0..n {
        let out = Vec2::from_angle(TAU * k as f32 / n as f32);
        let at = v(-36.0, 20.0) + out * 1.6;
        let turn = Quat::from_rotation_y(-out.to_angle());
        for course in 0..[2, 3, 1][k % 3] {
            let y = 0.12 + 0.3 * course as f32;
            let size = Vec3::new(0.36, 0.29, 0.72);
            h.block(Stuff::Clay, Vec3::new(at.x, y, at.y), size, turn);
        }
    }
    // The shrine with the calendar of the decades, whole again; and a queen without her head.
    let tilt = Quat::from_euler(EulerRot::YXZ, -0.7, -0.1, 0.06);
    let foot = Vec3::new(-6.0, -0.12, -12.0);
    naos(
        &mut h,
        Stuff::Basalt,
        foot,
        tilt,
        Vec3::new(0.9, 1.78, 0.88),
    );
    lie(&mut h, (Who::Queen, Part::Body), v(26.0, -12.0), [0.7, 0.1]);
    lie(&mut h, (Who::Queen, Part::Legs), v(23.0, -9.0), [0.9, 0.0]);
    for (at, yaw, tip) in [(v(-30.0, -10.5), 1.4, 0.0), (v(38.0, 12.0), 2.6, 0.5)] {
        sphinx(&mut h, at, yaw, tip);
    }
    mound(
        &mut h,
        Stuff::Stone,
        Vec3::new(38.0, 0.0, 22.0),
        [14.0, 9.0, 0.7],
        6_600,
    );
    rubble(&mut h, &mut stow, (80, 10_000, 0.6), |s| {
        v(about(s + 8, 54.0), -16.0 + about(s + 9, 7.0))
    });
    rubble(&mut h, &mut stow, (60, 20_000, 0.6), |s| {
        v(about(s + 8, 54.0), 3.0 + about(s + 9, 6.0))
    });
    rubble(&mut h, &mut stow, (60, 30_000, 0.6), |s| {
        v(38.0 + about(s + 8, 12.0), 20.0 + about(s + 9, 9.0))
    });
    for k in 0..16 {
        strewn_jar(
            &mut h,
            &mut stow,
            Stuff::Clay,
            0.6 + 0.3 * chance(k),
            40_000 + 37 * k,
            |s| Vec3::new(about(s + 3, 52.0), 0.0, about(s + 4, 28.0)),
        );
    }
    h
}
