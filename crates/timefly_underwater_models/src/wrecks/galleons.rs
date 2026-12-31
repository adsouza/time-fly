//! Two treasure ships of the 1620s: what the sea left of them, and what the divers left after it.

use std::f32::consts::{PI, TAU};

use crate::prelude::*;
use timefly_core::landmarks::wrecks::State;

use super::hulk::{Hulk, Lines, Stuff, about, chance};
use super::stow::{Stow, tries};
use super::timber::{GUN, gunports, planks};

/// A low oval heap of stones or sand.
fn heap(h: &mut Hulk, stuff: Stuff, at: Vec3, [long, wide, high]: [f32; 3], seed: usize) {
    let (rings, round) = (
        (0.5 * wide / 0.45) as usize,
        (0.5 * (long + wide) / 0.45) as usize,
    );
    h.solid(stuff, |b| {
        b.sheet(rings.max(5), round.max(12), |turn, out| {
            let (s, c) = (TAU * turn).sin_cos();
            let k = seed + ((turn * 997.0) as usize % 997) * 131 + (out * 997.0) as usize;
            let rough = if out == 0.0 {
                1.0
            } else {
                0.75 + 0.5 * chance(k)
            };
            let y = high * (1.0 - out * out).powf(0.6) * rough - 0.14 * out;
            let edge = out * (1.0 + 0.09 * (3.0 * TAU * turn + seed as f32).sin());
            at + Vec3::new(0.5 * long * edge * c, y, -0.5 * wide * edge * s)
        });
    });
}

/// A ridge of coral round a hole in the reef, open at both ends of the lee side toward the bow.
fn reef(h: &mut Hulk, [long, wide]: [f32; 2]) {
    h.solid(Stuff::Limestone, |b| {
        b.sheet(12, 150, |turn, across| {
            let angle = 0.35 + 5.6 * turn;
            let (s, c) = angle.sin_cos();
            let k = (turn * 1511.0) as usize * 61 + (across * 97.0) as usize;
            let swell = 1.0 + 0.45 * (7.0 * angle).sin() * (3.0 * angle + 1.0).cos();
            let ends = (turn * (1.0 - turn) * 24.0).min(1.0);
            let high = 1.25 * swell * ends * (PI * across).sin().max(0.0).powf(0.7);
            let out = (4.6 + 1.3 * (5.0 * angle).sin()) * (across - 0.35);
            let x = (long + out) * c;
            let z = (wide + out) * s;
            Vec3::new(x, high * (0.7 + 0.6 * chance(k)) - 0.15, -z)
        });
    });
}

/// Lays guns down where there is room for them: `spot` gives a gun's breech and bearing by its
/// seed.
fn guns(
    h: &mut Hulk,
    stow: &mut Stow,
    (count, seed): (usize, usize),
    stuff: impl Fn(usize) -> Stuff,
    spot: impl Fn(usize, usize) -> (Vec3, f32),
) {
    for k in 0..count {
        let own = seed + 17 * k;
        let long = 2.4 + 0.7 * chance(own + 6);
        let spots = tries(own).map(|s| {
            let (at, yaw) = spot(k, s);
            let tilt = Quat::from_rotation_z(about(s + 4, 0.07));
            (at, Quat::from_rotation_y(yaw) * tilt)
        });
        let round = GUN.map(|p| p * long);
        if let Some((at, lay)) = stow.find(h, round, (Vec3::Y, 0.9), spots) {
            h.cannon(stuff(k), at, lay * Vec3::X, long);
        }
    }
}

/// Small blocks strewn or stacked: ingots, chests, bricks.
fn lumps(
    h: &mut Hulk,
    stow: &mut Stow,
    stuff: Stuff,
    (count, seed): (usize, usize),
    size: Vec3,
    spot: impl Fn(usize) -> Vec3,
) {
    for k in 0..count {
        let spots = tries(seed + 11 * k).map(|s| {
            let turn = Quat::from_euler(
                EulerRot::YXZ,
                TAU * chance(s + 2),
                about(s + 3, 0.16),
                about(s + 4, 0.16),
            );
            (spot(s), turn)
        });
        let round = [-size / 2.0, size / 2.0];
        if let Some((at, turn)) = stow.find(h, round, (Vec3::Y, 1.1), spots) {
            h.block(stuff, at, size, turn);
        }
    }
}

/// The almiranta of the fleet of 1622: her lower hull under its ballast and her silver, once the
/// second hurricane had carried off the rest.
pub fn atocha(state: State) -> Hulk {
    let lines = Lines {
        length: 34.0,
        beam: 10.0,
        depth: 6.4,
        full: [2.5, 3.4],
        sheer: [1.8, 3.0],
        rake: [4.0, 2.0],
        counter: 0.35,
        bilge: 0.66,
    };
    let mut h = Hulk::default();
    let mut stow = Stow::default();
    if state == State::Broken {
        // The upper works tore away along the gun deck.
        let torn = |u: f32, z: f32| {
            let k = (u * 19.0 + 60.0) as usize + usize::from(z > 0.0) * 71;
            4.0 + 1.8 * chance(k) + 1.6 * (-u - 0.5).max(0.0)
        };
        h.hull(&lines, 0.9, |_| Stuff::Timber, |u, y, z| y > torn(u, z));
        h.ribs(&lines, [-14.5, 13.0], (0.9, 0.26), Stuff::Timber, |x, z| {
            4.6 + 2.0 * chance((x * 3.0 + 70.0) as usize + usize::from(z > 0.0) * 37)
        });
        h.deck(&lines, 2.7, Stuff::Planks, 1.0, |x, z| {
            let hatch = z.abs() < 1.2 && (x - 2.0).abs() < 1.6;
            hatch || chance((x * 1.2 + 50.0) as usize * 17 + (z + 9.0) as usize) < 0.3
        });
        gunports(&mut h, &lines, 4.3, [-9.0, 9.0], 7, &[-1.0, 1.0]);
        // The stump of the mizzen, to which five people clung.
        for (x, high, r) in [(-11.0, 14.4, 0.24), (0.5, 6.4, 0.42), (9.5, 5.6, 0.36)] {
            let foot = Vec3::new(x, 0.6, 0.0);
            h.spar(Stuff::Timber, foot, Vec3::new(x - 0.3, high, 0.1), r);
        }
        h.spar(
            Stuff::Timber,
            Vec3::new(4.0, 3.9, -3.0),
            Vec3::new(9.0, 0.4, -13.0),
            0.32,
        );
        guns(
            &mut h,
            &mut stow,
            (12, 400),
            |_| Stuff::Bronze,
            |k, s| {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let along = -9.0 + 3.2 * (k / 2) as f32 + about(s, 0.8);
                (Vec3::new(along, 4.0, 1.4 * side), -side * 1.45)
            },
        );
    } else {
        let few = state == State::Dug;
        let [long, wide, high] = if few {
            [17.0, 7.4, 0.5]
        } else {
            [21.0, 8.6, 1.15]
        };
        let middle = Vec3::new(-1.0, 0.0, 0.0);
        heap(&mut h, Stuff::Stone, middle, [long, wide, high], 311);
        if !few {
            // The floors of the hull that the ballast held down.
            h.ribs(
                &lines,
                [-11.0, 9.0],
                (0.95, 0.26),
                Stuff::BlackOak,
                |x, z| 0.7 + 0.9 * chance((x * 3.0 + 80.0) as usize + usize::from(z > 0.0) * 41),
            );
            // The silver: a wall of bars, chests of coins and discs of copper.
            for row in 0..4 {
                for k in 0..(14 - row) {
                    let x = -6.0 + 0.44 * (k as f32 + 0.5 * row as f32) + about(k + 90 * row, 0.03);
                    let turn = Quat::from_rotation_y(about(k + 50 * row, 0.12));
                    for z in [0.9, 1.35] {
                        let at = Vec3::new(x, 1.12 + 0.15 * row as f32, z);
                        h.block(Stuff::Silver, at, Vec3::new(0.38, 0.13, 0.15), turn);
                    }
                }
            }
            lumps(
                &mut h,
                &mut stow,
                Stuff::Silver,
                (70, 2_000),
                Vec3::new(0.38, 0.13, 0.15),
                |s| Vec3::new(-1.0 + about(s, 8.0), 0.3, about(s + 1, 3.0)),
            );
            lumps(
                &mut h,
                &mut stow,
                Stuff::Silver,
                (9, 3_000),
                Vec3::new(0.95, 0.4, 0.45),
                |s| Vec3::new(1.5 + about(s, 5.0), 0.7, about(s + 1, 2.2)),
            );
        }
        let count = if few { 8 } else { 14 };
        planks(
            &mut h,
            &mut stow,
            Stuff::BlackOak,
            (count, 640),
            [4.2, 2.0],
            |s| {
                let at = Vec3::new(about(s, 15.0), 0.05, about(s + 1, 6.0));
                (at, about(s + 2, 0.5))
            },
        );
        // Most of her guns broke through and lie a trail away.
        guns(
            &mut h,
            &mut stow,
            (if few { 2 } else { 5 }, 900),
            |_| Stuff::Bronze,
            |_, s| {
                let at = Vec3::new(about(s, 11.0), 0.2, about(s + 1, 5.0));
                (at, TAU * chance(s + 3))
            },
        );
        // Ballast rolled out over the sand.
        lumps(
            &mut h,
            &mut stow,
            Stuff::Stone,
            (90, 4_000),
            Vec3::new(0.34, 0.24, 0.28),
            |s| Vec3::new(about(s, 16.0), 0.08, about(s + 1, 7.0)),
        );
    }
    let ring = Vec3::new(14.0, 0.35, 3.0);
    h.anchor(Stuff::Crust, ring, Vec3::new(1.0, -0.05, 0.4), 4.0);
    h
}

/// The Dutch East India Company's new ship, on Morning Reef on her first voyage: heeled to port in
/// the hole she broke in the coral, then her guns, anchors and cargo in it.
pub fn batavia(state: State) -> Hulk {
    let lines = Lines {
        length: 52.0,
        beam: 10.5,
        depth: 9.0,
        full: [2.6, 3.8],
        sheer: [1.6, 3.0],
        rake: [7.0, 2.4],
        counter: 0.3,
        bilge: 0.66,
    };
    let mut h = Hulk::default();
    let mut stow = Stow::default();
    // The reef stands round the hole on every side but the lee.
    reef(&mut h, [31.0, 12.5]);
    if state == State::Broken {
        let mut hull = Hulk::default();
        // The surf has beaten her down to the orlop.
        let torn = |u: f32, z: f32| {
            let k = (u * 23.0 + 60.0) as usize + usize::from(z > 0.0) * 67;
            if z > 0.0 {
                1.4 + 0.6 * chance(k)
            } else {
                2.5 + 0.9 * chance(k)
            }
        };
        hull.hull(&lines, 0.95, |_| Stuff::Timber, |u, y, z| y > torn(u, z));
        hull.ribs(&lines, [-22.0, 19.0], (1.0, 0.3), Stuff::Timber, |x, z| {
            torn(lines.u(x), z) + 0.2
        });
        hull.deck(&lines, 7.2, Stuff::Planks, 1.1, |x, z| {
            x.abs() > 17.0 || chance((x * 1.1 + 50.0) as usize * 17 + (z + 9.0) as usize) < 0.42
        });
        for x in [-13.0, 1.0, 13.0] {
            let foot = Vec3::new(x, 0.6, 0.0);
            hull.spar(Stuff::Timber, foot, foot + Vec3::Y * 2.2, 0.42);
        }
        let heel = Quat::from_rotation_x(-0.2);
        h.add(&hull, |p| heel * p);
    } else {
        let few = state == State::Dug;
        let middle = Vec3::new(-6.0, 0.0, 0.5);
        let size = if few {
            [24.0, 8.0, 0.45]
        } else {
            [33.0, 10.0, 0.85]
        };
        heap(&mut h, Stuff::Stone, middle, size, 812);
        if !few {
            // The stern's port side, sunk into the coral, and the blocks of a gateway for the
            // castle of Batavia, stowed as ballast.
            h.ribs(
                &lines,
                [-23.0, -7.0],
                (0.9, 0.3),
                Stuff::BlackOak,
                |x, z| {
                    if z < 0.0 {
                        1.9 + 0.7 * chance((x * 3.0 + 80.0) as usize)
                    } else {
                        0.7
                    }
                },
            );
            lumps(
                &mut h,
                &mut stow,
                Stuff::Limestone,
                (56, 2_400),
                Vec3::new(0.95, 0.42, 0.55),
                |s| Vec3::new(3.0 + about(s, 4.2), 0.4, about(s + 1, 2.6)),
            );
            // Bricks for the same castle.
            lumps(
                &mut h,
                &mut stow,
                Stuff::Clay,
                (80, 3_600),
                Vec3::new(0.24, 0.06, 0.12),
                |s| Vec3::new(-9.0 + about(s, 8.0), 0.3, about(s + 1, 3.4)),
            );
        }
        planks(
            &mut h,
            &mut stow,
            Stuff::BlackOak,
            (if few { 6 } else { 15 }, 640),
            [4.4, 2.2],
            |s| {
                let at = Vec3::new(-6.0 + about(s, 16.0), 0.05, about(s + 1, 5.0));
                (at, about(s + 2, 0.4))
            },
        );
    }
    // The crew threw guns out through the ports on the side she lay on: they are in a line there.
    let count = match state {
        State::Dug => 15,
        _ => 26,
    };
    guns(
        &mut h,
        &mut stow,
        (count, 1_300),
        |k| {
            if k % 6 == 2 && state != State::Dug {
                Stuff::Bronze
            } else {
                Stuff::Crust
            }
        },
        |k, s| {
            let along = -20.0 + 40.0 * (k as f32 + 0.5) / count as f32;
            let at = Vec3::new(along + about(s, 1.6), 0.2, -7.6 + about(s + 1, 1.3));
            (at, TAU * chance(s + 3))
        },
    );
    // Three great anchors at the bow, and four she carried amidships.
    for (x, z, way, long) in [
        (21.0, 1.5, Vec3::new(1.0, -0.05, 0.5), 4.2),
        (22.5, -3.5, Vec3::new(0.8, -0.05, -0.7), 4.0),
        (17.5, 4.5, Vec3::new(0.3, -0.05, 1.0), 4.3),
        (4.0, 7.0, Vec3::new(-1.0, -0.05, 0.15), 3.6),
        (1.0, 8.6, Vec3::new(1.0, -0.05, 0.2), 3.4),
        (-3.0, 7.4, Vec3::new(-0.7, -0.05, 0.6), 3.6),
        (8.0, 8.2, Vec3::new(0.7, -0.05, 0.5), 3.2),
    ] {
        h.anchor(Stuff::Crust, Vec3::new(x, 0.35, z), way, long);
    }
    h
}
