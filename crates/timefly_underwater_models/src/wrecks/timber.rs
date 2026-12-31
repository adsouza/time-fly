//! The wooden ships: what is left of their hulls, and what they carried.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::prelude::*;
use timefly_core::landmarks::wrecks::State;

use super::hulk::{Hulk, Lines, Stuff, about, chance, disc, mound, quad, turned};
use super::stow::{Stow, tries};

/// A two-handled jar for wine or oil, `high` metres tall. Its foot at `foot`, leaning as `lay` says.
/// Silt fills it to the neck.
fn jar(h: &mut Hulk, stuff: Stuff, foot: Vec3, lay: Quat, high: f32) {
    let profile = [
        [0.0, 0.0],
        [0.03, 0.0],
        [0.12, 0.14],
        [0.22, 0.38],
        [0.23, 0.58],
        [0.15, 0.72],
        [0.07, 0.8],
        [0.07, 0.95],
        [0.1, 1.0],
        [0.05, 0.99],
        [0.05, 0.86],
        [0.0, 0.86],
    ]
    .map(|[r, y]| [r * high, y * high]);
    h.solid(stuff, |b| {
        turned(b, foot, lay, &profile, 9);
        for side in [-1.0, 1.0] {
            let at = |r: f32, y: f32| foot + lay * Vec3::new(side * r * high, y * high, 0.0);
            b.prism(at(0.07, 0.93), at(0.17, 0.9), 0.022 * high);
            b.prism(at(0.17, 0.9), at(0.19, 0.68), 0.022 * high);
        }
    });
}

/// The box round a [`jar`] 1 m high.
const JAR: [Vec3; 2] = [Vec3::new(-0.23, 0.0, -0.23), Vec3::new(0.23, 1.0, 0.23)];

/// A jar where there is room for it: lying in the silt or against something, or now and then leaning
/// with its foot sunk in. `spot` says where, by a seed.
pub(super) fn strewn_jar(
    h: &mut Hulk,
    stow: &mut Stow,
    stuff: Stuff,
    high: f32,
    seed: usize,
    spot: impl Fn(usize) -> Vec3,
) {
    let leans = chance(seed) < 0.25;
    let (tip, up) = if leans { (0.5, -0.1) } else { (1.45, 0.17) };
    let spots = tries(seed).map(|s| {
        let lay = Quat::from_rotation_y(TAU * chance(s + 1))
            * Quat::from_rotation_z(tip + about(s + 2, 0.2));
        (spot(s) + Vec3::Y * up * high, lay)
    });
    let lift_m = if leans { 0.0 } else { 0.15 };
    if let Some((foot, lay)) = stow.find(h, JAR.map(|p| p * high), (Vec3::Y, lift_m), spots) {
        jar(h, stuff, foot, lay, high);
    }
}

/// A storage jar as tall as a boy, open at its mouth and hollow.
fn pithos(h: &mut Hulk, foot: Vec3, lay: Quat) {
    let profile = [
        [0.0, 0.0],
        [0.2, 0.0],
        [0.38, 0.3],
        [0.52, 0.75],
        [0.5, 1.05],
        [0.34, 1.3],
        [0.3, 1.38],
        [0.36, 1.45],
        [0.27, 1.44],
        [0.29, 1.3],
        [0.44, 1.03],
        [0.46, 0.75],
        [0.32, 0.33],
        [0.16, 0.07],
        [0.0, 0.06],
    ];
    h.solid(Stuff::PaleClay, |b| turned(b, foot, lay, &profile, 24));
}

/// The box round a [`pithos`].
const PITHOS: [Vec3; 2] = [Vec3::new(-0.52, 0.0, -0.52), Vec3::new(0.52, 1.45, 0.52)];

/// A copper ingot in the shape of an ox's hide, 0.7 m long.
fn oxhide(h: &mut Hulk, at: Vec3, turn: Quat) {
    h.solid(Stuff::Copper, |b| {
        b.cuboid(at, Vec3::new(0.5, 0.05, 0.32), turn);
        for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let leg = at + turn * Vec3::new(0.29 * x, 0.0, 0.18 * z);
            b.cuboid(
                leg,
                Vec3::new(0.2, 0.05, 0.12),
                turn * Quat::from_rotation_y(-0.6 * x * z),
            );
        }
    });
}

/// A slab of stone with a hole through its narrow end, for an anchor.
pub(super) fn stone_anchor(h: &mut Hulk, at: Vec3, turn: Quat) {
    let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    h.solid(Stuff::Stone, |b| {
        let (low, high) = (-0.12, 0.12);
        let ring = |y: f32| {
            [
                p(-0.45, y, -0.38),
                p(-0.45, y, 0.38),
                p(0.45, y, 0.2),
                p(0.45, y, -0.2),
            ]
        };
        let (foot, top) = (ring(low), ring(high));
        quad(b, top, false);
        quad(b, foot, true);
        for k in 0..4 {
            let j = (k + 1) % 4;
            quad(b, [foot[k], foot[j], top[j], top[k]], false);
        }
    });
    h.slight(Stuff::Dark, |b| {
        disc(b, p(0.32, 0.125, 0.0), turn * Vec3::Y, 0.07)
    });
}

/// `count` planks half in the silt, each with a slight twist, where there is room for them: `spot`
/// gives a plank's middle and bearing by its seed, and the whole is `long` metres, more or less.
pub(super) fn planks(
    h: &mut Hulk,
    stow: &mut Stow,
    stuff: Stuff,
    (count, seed): (usize, usize),
    [long, spread]: [f32; 2],
    spot: impl Fn(usize) -> (Vec3, f32),
) {
    for k in 0..count {
        let s = seed + 13 * k;
        let size = Vec3::new(long + about(s + 5, spread), 0.09, 0.28);
        let spots = tries(s).map(|s| {
            let (at, yaw) = spot(s);
            let twist =
                Quat::from_euler(EulerRot::XYZ, about(s + 6, 0.12), 0.0, about(s + 7, 0.02));
            (at, Quat::from_rotation_y(yaw) * twist)
        });
        let round = [-size / 2.0, size / 2.0];
        if let Some((at, turn)) = stow.find(h, round, (Vec3::Y, 0.12), spots) {
            h.block(stuff, at, size, turn);
        }
    }
}

/// The box round a [`statue`], its plinth and all.
const STATUE: [Vec3; 2] = [Vec3::new(-0.35, -0.06, -0.42), Vec3::new(0.5, 2.0, 0.42)];

/// A marble or bronze figure, larger than life, eaten by the sea: a youth, an arm lost.
fn statue(h: &mut Hulk, stuff: Stuff, foot: Vec3, lay: Quat, seed: usize) {
    let p = |x: f32, y: f32, z: f32| foot + lay * Vec3::new(x, y, z);
    h.solid(stuff, |b| {
        use timefly_geom::taper;
        // Weight on one leg, the other bent.
        taper(b, p(0.0, 0.08, 0.13), p(0.02, 0.55, 0.12), 0.07, 0.1);
        taper(b, p(0.02, 0.55, 0.12), p(0.0, 1.0, 0.1), 0.1, 0.13);
        taper(b, p(-0.12, 0.08, -0.16), p(0.1, 0.55, -0.15), 0.065, 0.095);
        taper(b, p(0.1, 0.55, -0.15), p(0.0, 1.0, -0.1), 0.095, 0.13);
        for z in [0.13, -0.16] {
            b.cuboid(p(0.05, 0.05, z), Vec3::new(0.3, 0.09, 0.12), lay);
        }
        taper(b, p(0.0, 0.96, 0.0), p(0.0, 1.22, 0.0), 0.2, 0.17);
        taper(b, p(0.0, 1.22, 0.0), p(0.02, 1.52, 0.0), 0.17, 0.25);
        taper(b, p(0.02, 1.52, 0.0), p(0.02, 1.66, 0.0), 0.24, 0.09);
        taper(b, p(0.02, 1.64, 0.0), p(0.03, 1.74, 0.0), 0.075, 0.075);
        turned(
            b,
            p(0.03, 1.7, 0.0),
            lay,
            &[
                [0.0, 0.0],
                [0.05, 0.0],
                [0.115, 0.09],
                [0.125, 0.18],
                [0.09, 0.27],
                [0.0, 0.3],
            ],
            9,
        );
        taper(b, p(0.0, 1.56, 0.25), p(-0.06, 1.24, 0.33), 0.075, 0.06);
        let hand = if chance(seed) < 0.5 { 0.3 } else { -0.05 };
        taper(
            b,
            p(-0.06, 1.24, 0.33),
            p(0.12 + hand, 1.02, 0.3),
            0.055,
            0.04,
        );
        // The other arm is broken off below the shoulder.
        taper(b, p(0.0, 1.56, -0.25), p(-0.02, 1.38, -0.3), 0.075, 0.062);
        b.cuboid(p(0.0, 0.0, 0.0), Vec3::new(0.6, 0.12, 0.55), lay);
    });
}

/// The merchantman of the Late Bronze Age: rows of copper ingots, jars and stone anchors, with some
/// of her cedar planks under them.
pub fn uluburun(state: State) -> Hulk {
    let mut h = Hulk::default();
    let mut stow = Stow::default();
    let fresh = state == State::Broken;
    if fresh {
        let lines = Lines {
            length: 15.0,
            beam: 5.0,
            depth: 2.4,
            full: [2.2, 2.2],
            sheer: [1.2, 1.2],
            rake: [0.8, 0.8],
            counter: 0.0,
            bilge: 0.75,
        };
        h.hull(
            &lines,
            0.6,
            |_| Stuff::Timber,
            |u, y, z| {
                y > 1.0 + 0.5 * chance((u * 40.0 + 90.0) as usize + usize::from(z > 0.0) * 77)
            },
        );
    }
    // Four rows of ingots across the hull, laid like shingles: each leans on the one before.
    let sag = |z: f32| 0.018 * z * z;
    for row in 0..4 {
        let x = -4.2 + 2.3 * row as f32;
        for layer in 0..if fresh { 5 } else { 4 } {
            for k in 0..10 {
                let s = 500 * row + 50 * layer + k;
                if chance(s + 3) < 0.05 + 0.07 * layer as f32 {
                    continue;
                }
                let z = 0.42 * (k as f32 - 4.5) + about(s, 0.02);
                let y = 0.24 + sag(z) + 0.127 * layer as f32;
                let turn = Quat::from_euler(
                    EulerRot::YXZ,
                    FRAC_PI_2 + about(s + 1, 0.1),
                    0.0,
                    0.15 - 0.036 * z,
                );
                oxhide(&mut h, Vec3::new(x + about(s + 4, 0.1), y, z), turn);
            }
        }
    }
    if !fresh {
        planks(&mut h, &mut stow, Stuff::Timber, (9, 97), [7.0, 2.5], |s| {
            let z = about(s, 2.4);
            (Vec3::new(about(s + 1, 1.8), 0.02, z), about(s + 2, 0.06))
        });
    }
    for (k, [x, z]) in [
        [5.6, -1.4],
        [6.6, 1.6],
        [-6.6, 0.8],
        [-6.2, -1.9],
        [8.4, 0.2],
        [4.6, 3.2],
    ]
    .into_iter()
    .enumerate()
    {
        // Two stand sunk in the silt, the rest have fallen over.
        let (tip, up) = if k % 3 == 0 {
            (0.25, -0.15)
        } else {
            (1.4, 0.4)
        };
        let spots = tries(6000 + k).map(|s| {
            let lay = Quat::from_rotation_y(1.9 * k as f32 + about(s + 2, 1.0))
                * Quat::from_rotation_z(tip);
            let off = Vec3::new(about(s, 0.8), up, about(s + 1, 0.8));
            (Vec3::new(x, 0.0, z) + off, lay)
        });
        if let Some((foot, lay)) = stow.find(&h, PITHOS, (Vec3::Y, 0.15), spots) {
            pithos(&mut h, foot, lay);
        }
    }
    let slab = Vec3::new(0.45, 0.12, 0.38);
    for k in 0..24 {
        // Eight between the ingots, the rest in a heap at the bow.
        let spots = tries(4000 + 5 * k).map(|s| {
            let at = if k < 8 {
                Vec3::new(-3.05 + 2.3 * (k % 3) as f32, 0.14, about(s, 1.9))
            } else {
                Vec3::new(8.0 + about(s, 2.4), 0.14, about(s + 1, 2.6))
            };
            let turn = Quat::from_rotation_y(TAU * chance(s + 2))
                * Quat::from_rotation_z(about(s + 3, 0.05));
            (at, turn)
        });
        if let Some((at, turn)) = stow.find(&h, [-slab, slab], (Vec3::Y, 0.6), spots) {
            stone_anchor(&mut h, at, turn);
        }
    }
    for k in 0..64 {
        let s = 3000 + 7 * k;
        let high = 0.5 + 0.12 * chance(s + 2);
        strewn_jar(&mut h, &mut stow, Stuff::PaleClay, high, s + 3, |s| {
            Vec3::new(2.0 + about(s + 4, 7.0), 0.0, about(s + 5, 4.0))
        });
    }
    h
}

/// The Roman freighter: a long mound of jars, with the marbles and bronzes that made it famous.
pub fn antikythera(state: State) -> Hulk {
    let mut h = Hulk::default();
    let mut stow = Stow::default();
    if state == State::Broken {
        let lines = Lines {
            length: 40.0,
            beam: 11.0,
            depth: 5.0,
            full: [2.4, 2.4],
            sheer: [1.8, 2.0],
            rake: [2.5, 1.5],
            counter: 0.0,
            bilge: 0.65,
        };
        h.hull(
            &lines,
            1.1,
            |_| Stuff::Timber,
            |u, y, z| {
                y > 1.6 + 1.6 * chance((u * 23.0 + 60.0) as usize + usize::from(z > 0.0) * 91)
            },
        );
        h.ribs(&lines, [-16.0, 16.0], (1.1, 0.22), Stuff::Timber, |x, z| {
            2.2 + 1.8 * chance((x * 2.0 + 80.0) as usize + usize::from(z > 0.0) * 55)
        });
    } else {
        planks(
            &mut h,
            &mut stow,
            Stuff::BlackOak,
            (16, 75),
            [4.0, 2.0],
            |s| {
                let at = Vec3::new(about(s, 15.0), 0.06, about(s + 1, 5.5));
                (at, about(s + 2, 0.3))
            },
        );
    }
    // A horse of the marble team: its trunk, neck and stumps of legs.
    let at = Vec3::new(3.0, 0.75, -6.6);
    h.solid(Stuff::Marble, |b| {
        use timefly_geom::{oval, taper};
        oval(b, at, Vec3::new(1.0, 0.45, 0.42));
        taper(
            b,
            at + Vec3::new(0.75, 0.15, 0.0),
            at + Vec3::new(1.35, 0.95, 0.0),
            0.34,
            0.19,
        );
        taper(
            b,
            at + Vec3::new(1.25, 0.95, 0.0),
            at + Vec3::new(1.75, 0.72, 0.0),
            0.2,
            0.11,
        );
        for (x, z) in [(0.6, 0.2), (0.6, -0.2), (-0.65, 0.2), (-0.65, -0.2)] {
            let hip = at + Vec3::new(x, -0.2, z);
            taper(b, hip, hip + Vec3::new(0.12, -0.55, 0.0), 0.17, 0.1);
        }
    });
    // Lead anchor stocks, and a set of millstones.
    for (x, z, yaw) in [(16.0, 1.5, 0.6), (17.5, -2.0, 1.4), (-16.5, 0.5, 2.4)] {
        let turn = Quat::from_rotation_y(yaw);
        let at = Vec3::new(x, 0.12, z);
        h.block(Stuff::Plate, at, Vec3::new(1.5, 0.18, 0.2), turn);
        h.block(Stuff::Plate, at, Vec3::new(0.34, 0.24, 0.34), turn);
    }
    for k in 0..4 {
        let at = Vec3::new(-14.0 + 0.7 * k as f32, 0.12, -3.6 + 0.4 * (k % 2) as f32);
        h.drum(Stuff::Stone, at, at + Vec3::new(0.03, 0.24, 0.02), 0.36);
    }
    // The figures lie as they rolled out, two of them on their feet still.
    for k in 0..11 {
        let own = 2600 + 9 * k;
        let stuff = if k % 3 == 0 {
            Stuff::Bronze
        } else {
            Stuff::Marble
        };
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let (tip, up) = if k == 3 || k == 8 {
            (0.12, 0.05)
        } else {
            (1.5, 0.3)
        };
        let spots = tries(own).map(|s| {
            let at = Vec3::new(
                -11.0 + 2.2 * k as f32 + about(s + 3, 0.5),
                up,
                side * (4.9 + 1.6 * chance(s)),
            );
            let lay = Quat::from_rotation_y(TAU * chance(s + 1)) * Quat::from_rotation_z(tip);
            (at, lay * Quat::from_rotation_y(TAU * chance(s + 2)))
        });
        if let Some((at, lay)) = stow.find(&h, STATUE, (Vec3::Y, 0.3), spots) {
            statue(&mut h, stuff, at, lay, own);
        }
    }
    for k in 0..170 {
        let s = 100 + 11 * k;
        let stuff = if chance(s + 2) < 0.7 {
            Stuff::Clay
        } else {
            Stuff::PaleClay
        };
        let high = 0.75 + 0.3 * chance(s + 3);
        strewn_jar(&mut h, &mut stow, stuff, high, s + 4, |s| {
            let (x, z) = (about(s + 5, 14.0), about(s + 6, 4.6));
            let heap = ((1.0 - (x / 14.0).powi(2)) * (1.0 - (z / 4.8).powi(2)))
                .max(0.0)
                .sqrt();
            Vec3::new(x, 0.75 * heap, z)
        });
    }
    // The stones and silt under them, last: the jars lie in it.
    mound(&mut h, Stuff::Stone, Vec3::ZERO, [27.0, 7.5, 0.8], 11);
    h
}

/// The Song merchant junk: thirteen bulkheads, and bowls stacked to their tops between them.
pub fn nanhai(state: State) -> Hulk {
    let lines = Lines {
        length: 30.4,
        beam: 9.8,
        depth: 4.0,
        full: [2.8, 5.0],
        sheer: [1.6, 1.4],
        rake: [3.0, 0.8],
        counter: 0.2,
        bilge: 0.75,
    };
    let mut h = Hulk::default();
    let whole = state == State::Whole;
    // Later only the top of what the mud keeps shows over it: the ship is sunk in to there.
    let rim = |u: f32, z: f32| {
        2.75 + 0.45 * chance((u * 30.0 + 70.0) as usize + usize::from(z > 0.0) * 63)
    };
    h.hull(
        &lines,
        0.8,
        |_| Stuff::Timber,
        |u, y, z| !whole && y > rim(u, z),
    );
    let high = if whole { 0.5 } else { 1.05 };
    for k in 0..13 {
        h.bulkhead(&lines, -12.6 + 2.0 * k as f32, high, Stuff::Timber);
    }
    // The cargo: stacks of bowls on their sides, jars, and rusted bundles of iron pans.
    for hold in 0..12 {
        let from = -12.4 + 2.0 * hold as f32;
        let wide = lines.half_deck(from + 1.0) - 1.0;
        for k in 0..(2.0 * wide / 0.42) as usize {
            let s = 900 * hold + 17 * k;
            let z = -wide + 0.42 * (k as f32 + 0.5);
            for (j, x) in [0.45, 1.15].into_iter().enumerate() {
                let foot = Vec3::new(
                    from + x + about(s + j, 0.06),
                    2.45 + 0.35 * chance(s + j + 2),
                    z,
                );
                match (hold + j) % 4 {
                    3 if k % 2 == 0 => {
                        h.solid(Stuff::Clay, |b| {
                            let jar = [
                                [0.0, 0.0],
                                [0.12, 0.0],
                                [0.24, 0.2],
                                [0.26, 0.4],
                                [0.14, 0.56],
                                [0.15, 0.62],
                                [0.0, 0.58],
                            ];
                            turned(b, foot, Quat::from_rotation_z(about(s, 0.2)), &jar, 10);
                        });
                    }
                    3 => {}
                    1 if hold % 3 == 0 => {
                        h.drum(Stuff::Crust, foot, foot + Vec3::Y * 0.4, 0.2);
                    }
                    kind => {
                        let glaze = if kind == 0 {
                            Stuff::Celadon
                        } else {
                            Stuff::Porcelain
                        };
                        let lay = Quat::from_rotation_z(about(s + 5, 0.15));
                        h.solid(glaze, |b| {
                            // A stack of bowls, one in another: each lip shows.
                            let mut stack = vec![[0.0, 0.0], [0.05, 0.0]];
                            for lip in 0..7 {
                                let y = 0.09 + 0.06 * lip as f32;
                                stack.extend([[0.12, y], [0.165, y + 0.035]]);
                            }
                            stack.push([0.0, 0.47]);
                            turned(b, foot, lay, &stack, 8);
                        });
                    }
                }
            }
        }
    }
    if whole {
        h.deck(&lines, 0.45, Stuff::Planks, 0.9, |x, z| {
            let hold = (x + 12.4).rem_euclid(4.0);
            (0.4..3.6).contains(&hold) && z.abs() < 1.7
        });
        for (x, high) in [(7.0, 9.0), (-3.5, 4.5)] {
            h.spar(
                Stuff::Timber,
                Vec3::new(x, 0.4, 0.0),
                Vec3::new(x - 0.6, 4.0 + high, 0.2),
                0.26,
            );
        }
        h.house(
            Stuff::Timber,
            Vec3::new(-14.4, 4.6, -3.0),
            Vec3::new(-10.6, 6.6, 3.0),
            true,
        );
    }
    // The stone stock of her anchor, on the bed beside her.
    h.block(
        Stuff::Stone,
        Vec3::new(11.0, if whole { 0.9 } else { 2.6 }, 7.5),
        Vec3::new(2.9, 0.3, 0.4),
        Quat::from_rotation_y(0.7),
    );
    h
}

/// A row of gunports along the `sides` (-1 for port, 1 for starboard): dark, their lids up.
pub(super) fn gunports(
    h: &mut Hulk,
    lines: &Lines,
    y: f32,
    [from, to]: [f32; 2],
    count: usize,
    sides: &[f32],
) {
    for k in 0..count {
        let x = from + (to - from) * k as f32 / (count - 1) as f32;
        let u = lines.u(x);
        for &z in sides {
            let p = lines.side(u, y);
            let q = lines.side(u + 0.02, y);
            let along = Vec3::new(q.x - p.x, 0.0, z * (q.y - p.y)).normalize();
            let out = along.cross(Vec3::Y) * z;
            let at = Vec3::new(p.x, y, z * p.y) + out * 0.06;
            h.slight(Stuff::Dark, |b| {
                let (a, up) = (along * 0.36, Vec3::Y * 0.36);
                quad(
                    b,
                    [at - a - up, at + a - up, at + a + up, at - a + up],
                    z < 0.0,
                );
            });
            let hinge = at + Vec3::Y * 0.4;
            let lid = hinge + out * 0.34 + Vec3::Y * 0.12;
            let turn = Quat::from_mat3(&Mat3::from_cols(along, out.cross(along) * z, out * z));
            h.block(Stuff::Timber, lid, Vec3::new(0.76, 0.07, 0.72), turn);
        }
    }
}

/// Henry VIII's great ship, over on her starboard side. The side that lay up in the current was gone
/// within a lifetime; the one in the mud lasted till she was raised.
pub fn mary_rose(state: State) -> Hulk {
    let lines = Lines {
        length: 40.0,
        beam: 11.7,
        depth: 9.0,
        full: [2.6, 3.4],
        sheer: [2.2, 3.4],
        rake: [6.0, 3.0],
        counter: 0.35,
        bilge: 0.72,
    };
    let mut h = Hulk::default();
    let whole = state == State::Whole;
    let eaten = |u: f32, y: f32, z: f32| {
        let k = (u * 26.0 + 60.0) as usize;
        if whole {
            // The upper planks of the port side have started to go.
            z < 0.0 && y > 7.2 && chance(k * 7 + (y * 2.0) as usize) < 0.5
        } else if z < 0.0 {
            y > 0.9 + 0.7 * chance(k)
        } else {
            u > 0.62 + 0.1 * chance(k) || y > 8.4 + 1.6 * chance(k + 40)
        }
    };
    h.hull(&lines, 0.9, |_| Stuff::BlackOak, eaten);
    h.ribs(
        &lines,
        [-17.0, 14.0],
        (0.8, 0.3),
        Stuff::BlackOak,
        |x, z| {
            let k = (x * 3.0 + 90.0) as usize;
            match (whole, z < 0.0) {
                (true, _) => 8.6,
                (false, true) => 1.0 + 1.3 * chance(k),
                (false, false) => 8.0 + 1.4 * chance(k + 9),
            }
        },
    );
    let gone =
        |x: f32, z: f32| !whole && (z < 1.4 + 1.2 * chance((x * 2.0 + 70.0) as usize) || x > 13.0);
    for (down, stuff) in [
        (6.2, Stuff::BlackOak),
        (3.9, Stuff::BlackOak),
        (1.6, Stuff::Planks),
    ] {
        h.deck(&lines, down, stuff, 1.0, |x, z| {
            gone(x, z) || (z.abs() < 1.2 && (x + 40.0).rem_euclid(7.0) < 1.8)
        });
    }
    let sides: &[f32] = if whole { &[-1.0, 1.0] } else { &[1.0] };
    gunports(&mut h, &lines, 4.6, [-13.0, 5.0], 6, sides);
    // Bronze and iron guns, on the main deck and slid to the low side.
    for k in 0..9 {
        let stuff = if k % 2 == 0 {
            Stuff::Bronze
        } else {
            Stuff::Crust
        };
        let x = -14.0 + 3.1 * k as f32;
        let at = Vec3::new(x, 5.7, 2.4 + about(k + 20, 0.4));
        h.cannon(stuff, at, Vec3::new(about(k + 30, 0.25), -0.06, 1.0), 2.6);
    }
    if whole {
        h.house(
            Stuff::BlackOak,
            Vec3::new(-19.0, 9.6, -3.6),
            Vec3::new(-7.0, 12.4, 3.6),
            true,
        );
        h.house(
            Stuff::BlackOak,
            Vec3::new(9.0, 9.6, -3.4),
            Vec3::new(17.0, 12.6, 3.4),
            true,
        );
        // The masts stood out of the water when she lay down, and were soon cut away.
        for (x, high, r) in [(1.5, 15.0, 0.45), (12.0, 14.0, 0.34), (-13.0, 13.5, 0.26)] {
            h.spar(
                Stuff::Timber,
                Vec3::new(x, 1.0, 0.0),
                Vec3::new(x - 0.4, high, 0.0),
                r,
            );
        }
        h.spar(
            Stuff::Timber,
            Vec3::new(17.0, 11.0, 0.0),
            Vec3::new(24.0, 13.5, 0.0),
            0.3,
        );
    }
    h
}

/// Sweden's pride, upright in the mud of the Baltic, whole to her carvings.
pub fn vasa(_: State) -> Hulk {
    let lines = Lines {
        length: 47.5,
        beam: 11.7,
        depth: 11.2,
        full: [2.6, 4.2],
        sheer: [2.2, 5.6],
        rake: [8.0, 3.2],
        counter: 0.3,
        bilge: 0.7,
    };
    let mut h = Hulk::default();
    h.hull(&lines, 0.95, |_| Stuff::BlackOak, |_, _, _| false);
    // Wales run along her sides, thicker planks that carry the guns.
    for y in [4.9, 6.2, 7.5, 9.0, 10.4] {
        for z in [-1.0, 1.0] {
            let at = |k: usize| {
                let u = -0.94 + 1.86 * k as f32 / 34.0;
                let lift = 1.0 + 0.16 * u.abs().powf(2.4) * if u < 0.0 { 1.6 } else { 1.0 };
                let y = (y * lift).min(lines.top(u) - 0.1);
                let p = lines.side(u, y);
                Vec3::new(p.x, y, z * (p.y + 0.05))
            };
            for k in 0..34 {
                h.solid(Stuff::BlackOak, |b| b.prism(at(k), at(k + 1), 0.13));
            }
        }
    }
    for (down, stuff) in [
        (1.1, Stuff::Planks),
        (3.6, Stuff::BlackOak),
        (6.0, Stuff::BlackOak),
    ] {
        h.deck(&lines, down, stuff, 1.1, |x, z| {
            z.abs() < 1.1 && (x + 50.0).rem_euclid(6.0) < 2.2 && x < 14.0
        });
    }
    // Two rows of ports, empty: her bronze guns were fished up in the 1660s.
    gunports(&mut h, &lines, 5.5, [-17.0, 13.0], 12, &[-1.0, 1.0]);
    gunports(&mut h, &lines, 8.1, [-17.5, 14.0], 12, &[-1.0, 1.0]);
    // The sterncastle, narrowing as it rises, and the flat stern with its lions and kings.
    let steps = [(-22.6, -9.0, 15.0, 3.7), (-23.4, -14.0, 17.2, 3.1)];
    for (from, to, top, half) in steps {
        let lo = Vec3::new(from, top - 2.6, -half);
        h.house(Stuff::BlackOak, lo, Vec3::new(to, top, half), true);
    }
    for row in 0..7 {
        let y = 9.0 + 1.35 * row as f32;
        let half = 4.1 - 0.24 * row as f32;
        let x = -22.2 - 0.32 * row as f32;
        h.block(
            Stuff::BlackOak,
            Vec3::new(x, y, 0.0),
            Vec3::new(0.3, 1.3, 2.0 * half),
            Quat::from_rotation_z(0.22),
        );
        h.block(
            Stuff::Carving,
            Vec3::new(x - 0.3, y + 0.55, 0.0),
            Vec3::new(0.28, 0.2, 2.0 * half + 0.3),
            Quat::IDENTITY,
        );
        let count = 9 - row / 2;
        for k in 0..count {
            let z = half * (2.0 * k as f32 / (count - 1) as f32 - 1.0);
            let foot = Vec3::new(x - 0.32, y - 0.5, z);
            h.solid(Stuff::Carving, |b| {
                use timefly_geom::taper;
                taper(b, foot, foot + Vec3::Y * 0.5, 0.11, 0.17);
                taper(b, foot + Vec3::Y * 0.5, foot + Vec3::Y * 0.78, 0.16, 0.07);
                b.cuboid(
                    foot + Vec3::Y * 0.88,
                    Vec3::splat(0.19),
                    Quat::from_rotation_y(0.6),
                );
            });
        }
    }
    // Quarter galleries with their little domes.
    for z in [-1.0, 1.0] {
        for (x, y) in [(-19.5, 9.6), (-19.8, 12.4)] {
            let at = Vec3::new(x, y, z * 4.5);
            h.block(
                Stuff::BlackOak,
                at,
                Vec3::new(4.6, 1.6, 1.1),
                Quat::IDENTITY,
            );
            h.solid(Stuff::Carving, |b| {
                for k in 0..4 {
                    let foot = at + Vec3::new(1.2 * k as f32 - 1.8, 0.75, z * 0.2);
                    turned(
                        b,
                        foot,
                        Quat::IDENTITY,
                        &[
                            [0.0, 0.0],
                            [0.5, 0.0],
                            [0.45, 0.3],
                            [0.2, 0.55],
                            [0.05, 0.95],
                            [0.0, 1.0],
                        ],
                        8,
                    );
                }
            });
        }
    }
    // The beakhead under the bowsprit, and the lion that leaps from it.
    let stem = Vec3::new(22.6, 10.6, 0.0);
    let tip = Vec3::new(32.0, 13.2, 0.0);
    for z in [-1.0, 1.0] {
        h.spar(
            Stuff::BlackOak,
            stem + Vec3::new(-1.5, 0.0, 2.6 * z),
            tip,
            0.2,
        );
        h.spar(
            Stuff::BlackOak,
            stem + Vec3::new(-1.0, -1.8, 1.6 * z),
            tip - Vec3::Y * 0.5,
            0.2,
        );
    }
    for k in 0..7 {
        let at = stem.lerp(tip, 0.12 * k as f32);
        let half = 2.2 * (1.0 - 0.13 * k as f32);
        h.spar(
            Stuff::BlackOak,
            at - Vec3::Z * half,
            at + Vec3::Z * half,
            0.1,
        );
    }
    h.solid(Stuff::Carving, |b| {
        use timefly_geom::{oval, taper};
        let at = tip + Vec3::new(0.3, 0.7, 0.0);
        oval(b, at, Vec3::new(1.5, 0.5, 0.45));
        oval(
            b,
            at + Vec3::new(1.35, 0.5, 0.0),
            Vec3::new(0.65, 0.62, 0.55),
        );
        taper(
            b,
            at + Vec3::new(1.7, 0.45, 0.0),
            at + Vec3::new(2.15, 0.35, 0.0),
            0.3,
            0.2,
        );
        for z in [-0.3, 0.3] {
            taper(
                b,
                at + Vec3::new(1.0, 0.0, z),
                at + Vec3::new(1.9, -0.45, z),
                0.2,
                0.14,
            );
            taper(
                b,
                at + Vec3::new(-1.1, 0.0, z),
                at + Vec3::new(-1.0, -0.8, z),
                0.24,
                0.14,
            );
        }
    });
    h.spar(
        Stuff::Timber,
        Vec3::new(17.0, 11.6, 0.0),
        Vec3::new(37.0, 19.0, 0.0),
        0.36,
    );
    // The masts were broken off above the deck: the stumps, and spars across her waist.
    for (x, high, r) in [(2.0, 19.0, 0.55), (14.0, 17.5, 0.46), (-13.5, 20.5, 0.3)] {
        h.spar(
            Stuff::Timber,
            Vec3::new(x, 1.5, 0.0),
            Vec3::new(x - 0.3, high, 0.0),
            r,
        );
    }
    h.spar(
        Stuff::Timber,
        Vec3::new(9.5, 11.5, -5.4),
        Vec3::new(-7.0, 12.4, 4.8),
        0.24,
    );
    h.spar(
        Stuff::Timber,
        Vec3::new(-4.0, 2.2, 9.0),
        Vec3::new(14.0, 2.1, 11.5),
        0.26,
    );
    // The rudder, and an anchor by her bow.
    h.block(
        Stuff::BlackOak,
        Vec3::new(-22.2, 4.6, 0.0),
        Vec3::new(1.5, 8.6, 0.4),
        Quat::from_rotation_z(0.18),
    );
    h.anchor(
        Stuff::Crust,
        Vec3::new(20.0, 2.5, 8.0),
        Vec3::new(1.0, -0.08, 0.5),
        4.2,
    );
    h
}

/// The box round a gun 1 m long, its trunnions and all.
pub(super) const GUN: [Vec3; 2] = [Vec3::new(-0.07, -0.1, -0.145), Vec3::new(1.0, 0.1, 0.145)];

/// Blackbeard's ship: a hull on a sandbar, then a mound of guns, ballast and anchors.
pub fn queen_annes_revenge(state: State) -> Hulk {
    let lines = Lines {
        length: 31.4,
        beam: 7.5,
        depth: 5.4,
        full: [2.6, 3.6],
        sheer: [1.2, 2.2],
        rake: [3.0, 1.4],
        counter: 0.35,
        bilge: 0.6,
    };
    let mut h = Hulk::default();
    let mut stow = Stow::default();
    if state == State::Broken {
        let k = |u: f32, z: f32| (u * 21.0 + 60.0) as usize + usize::from(z > 0.0) * 83;
        h.hull(
            &lines,
            0.85,
            |_| Stuff::Timber,
            |u, y, z| y > 2.8 + 1.6 * chance(k(u, z)),
        );
        h.ribs(&lines, [-13.0, 12.0], (0.9, 0.24), Stuff::Timber, |x, z| {
            3.0 + 2.2 * chance((x * 3.0 + 70.0) as usize + usize::from(z > 0.0) * 31)
        });
        h.deck(&lines, 2.6, Stuff::Planks, 1.0, |x, z| {
            chance((x * 1.3 + 50.0) as usize * 17 + (z + 9.0) as usize) < 0.45
        });
        for (x, tip) in [
            (1.0, Vec3::new(7.0, 6.0, 9.0)),
            (9.0, Vec3::new(14.0, 5.0, 8.0)),
        ] {
            h.spar(Stuff::Timber, Vec3::new(x, 1.0, 0.0), tip, 0.3);
        }
    } else {
        planks(
            &mut h,
            &mut stow,
            Stuff::BlackOak,
            (10, 45),
            [5.0, 2.0],
            |s| {
                let at = Vec3::new(-11.0 + about(s, 5.0), 0.05, about(s + 1, 2.4));
                (at, about(s + 2, 0.15))
            },
        );
    }
    mound(
        &mut h,
        Stuff::Stone,
        Vec3::new(1.0, 0.0, 0.0),
        [11.0, 5.0, 0.9],
        77,
    );
    for (x, y, z, way, long) in [
        (3.2, 1.3, 0.4, Vec3::new(-0.8, -0.1, 0.6), 3.4),
        (-1.4, 1.2, -0.8, Vec3::new(0.5, -0.12, -0.8), 3.6),
        (15.5, 0.3, 1.0, Vec3::new(1.0, -0.02, 0.2), 3.0),
        (-16.0, 0.3, -1.0, Vec3::new(-0.7, -0.02, 0.6), 2.4),
    ] {
        h.anchor(Stuff::Crust, Vec3::new(x, y, z), way, long);
    }
    for k in 0..30 {
        let own = 700 + 9 * k;
        // Crossed over each other on the mound, or flung out along the bar.
        let near = k < 19;
        let long = 1.9 + 0.7 * chance(own + 6);
        let spots = tries(own).map(|s| {
            let ([far, wide], y) = if near {
                ([5.0, 2.2], 0.5)
            } else {
                ([15.0, 5.5], 0.16)
            };
            let at = Vec3::new(1.0 + about(s, far), y, about(s + 1, wide));
            let lay = Quat::from_rotation_y(TAU * chance(s + 3))
                * Quat::from_rotation_z(about(s + 4, 0.08));
            (at, lay)
        });
        let round = GUN.map(|p| p * long);
        if let Some((at, lay)) = stow.find(&h, round, (Vec3::Y, 0.9), spots) {
            h.cannon(Stuff::Crust, at, lay * Vec3::X, long);
        }
    }
    // Rigging irons, barrel hoops and shot in their crusts.
    for k in 0..60 {
        let s = 1500 + 7 * k;
        let at = Vec3::new(about(s, 9.0), 0.1, about(s + 1, 4.0));
        let turn = Quat::from_euler(EulerRot::YXZ, PI * chance(s + 2), about(s + 3, 0.4), 0.0);
        let size = Vec3::new(0.25 + 0.5 * chance(s + 4), 0.2, 0.2 + 0.2 * chance(s + 5));
        h.block(Stuff::Crust, at, size, turn);
    }
    h
}
