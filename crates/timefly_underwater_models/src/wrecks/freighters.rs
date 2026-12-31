//! Freighters and a mail steamer that lie in warm water: a P&O ship of 1862, a Japanese aircraft
//! ferry and an American cargo ship of the First World War.

use std::f32::consts::{PI, TAU};

use crate::prelude::*;
use timefly_core::landmarks::wrecks::State;
use timefly_geom::{oval, taper};

use super::hulk::{Hulk, Lines, Stuff, about, chance, disc, quad};
use super::steel::{
    Gap, bollards, coaming, davits, derricks, in_gap, painted, rudder, set, winch, wreckage,
};
use super::stow::{Stow, tries};

/// The mail steamer of 1862: iron frames planked with wood, a clipper's bow and brig's masts. She
/// broke in two on the reef and lies along its foot on her port side; the middle has fallen in.
pub fn carnatic(_: State) -> Hulk {
    let lines = Lines {
        length: 89.4,
        beam: 11.6,
        depth: 7.8,
        full: [2.3, 2.9],
        sheer: [1.7, 1.1],
        rake: [5.0, 3.4],
        counter: 0.55,
        bilge: 0.62,
    };
    let holed = |u: f32, y: f32| {
        let k = ((u + 1.0) * 27.0) as usize * 29 + (y * 0.9) as usize;
        chance(k + 3) < 0.1 && y > 1.5
    };
    // The deck's planks are gone from every beam.
    let beams = |h: &mut Hulk, from: f32, count: usize| {
        for k in 0..count {
            let x = from + 1.5 * k as f32;
            for down in [0.35, 3.1] {
                let y = lines.top(lines.u(x)) - down;
                let z = lines.side(lines.u(x), y).y - 0.1;
                if z > 0.5 && chance(k * 7 + down as usize) < 0.9 {
                    h.spar(Stuff::Rust, Vec3::new(x, y, -z), Vec3::new(x, y, z), 0.1);
                }
            }
        }
    };
    let mut fore = Hulk::default();
    fore.hull(
        &lines,
        1.4,
        |_| Stuff::Rust,
        |u, y, _| u < 0.27 + 0.05 * (1.6 * y).sin() || (u < 0.85 && holed(u, y)),
    );
    fore.ribs(&lines, [12.0, 40.0], (1.3, 0.14), Stuff::Rust, |_, _| 9.5);
    beams(&mut fore, 12.5, 19);
    fore.ports(&lines, 5.9, [16.0, 36.0], 2.8);
    // The curved head under the bowsprit, with the ring that held it.
    let stem = Vec3::new(43.0, lines.top(0.97), 0.0);
    fore.solid(Stuff::Rust, |b| {
        taper(
            b,
            stem - Vec3::Y * 2.6,
            stem + Vec3::new(3.0, -0.9, 0.0),
            0.5,
            0.3,
        );
        taper(
            b,
            stem + Vec3::new(3.0, -0.9, 0.0),
            stem + Vec3::new(5.0, 0.7, 0.0),
            0.3,
            0.12,
        );
    });
    fore.tube(
        Stuff::Copper,
        stem + Vec3::new(-0.6, 0.6, 0.0),
        stem + Vec3::new(0.3, 0.9, 0.0),
        Vec2::splat(0.55),
    );
    winch(&mut fore, Vec3::new(34.0, lines.top(0.76), 0.0));

    let mut aft = Hulk::default();
    aft.hull(
        &lines,
        1.4,
        |_| Stuff::Rust,
        |u, y, _| u > -0.36 + 0.05 * (1.4 * y).cos() || (u > -0.85 && holed(u, y)),
    );
    aft.ribs(&lines, [-41.0, -17.0], (1.3, 0.14), Stuff::Rust, |_, _| 9.0);
    beams(&mut aft, -42.0, 17);
    // Seven square windows round the counter.
    for k in -3..=3_i32 {
        let turn = k as f32 / 3.0;
        let u = -0.995 + 0.075 * turn * turn;
        let y = lines.top(u) - 1.7;
        let p = lines.side(u, y);
        let z = if k == 0 { 0.0 } else { turn.signum() * p.y };
        let out = Vec3::new(-1.0, 0.0, 1.4 * turn).normalize();
        // The middle one stands clear of the ridge where the two sides meet.
        let clear = if k == 0 { 0.45 } else { 0.12 };
        let at = Vec3::new(p.x, y, z) + out * clear;
        let across = out.cross(Vec3::Y);
        let square = |half: f32| {
            let (a, up) = (across * half, Vec3::Y * half);
            [at - a - up, at + a - up, at + a + up, at - a + up]
        };
        aft.block(
            Stuff::Rust,
            at - out * 0.05,
            Vec3::new(0.95, 0.95, 0.08),
            Quat::from_rotation_arc(Vec3::Z, out),
        );
        aft.slight(Stuff::Dark, |b| quad(b, square(0.36), false));
    }
    aft.spar(
        Stuff::Rust,
        Vec3::new(-40.0, 1.5, 0.0),
        Vec3::new(-20.0, 1.5, 0.0),
        0.2,
    );
    aft.screw(Stuff::Bronze, Vec3::new(-40.6, 1.7, 0.0), 2.1, 3);
    rudder(&mut aft, 42.0, 4.4, 1.4);
    // Her boats' davits are swung out on both sides.
    for (h, from) in [(&mut fore, 14.0), (&mut aft, -34.0)] {
        for z in [-1.0, 1.0] {
            let deck = lines.top(lines.u(from));
            let half = lines.half_deck(from) - 0.2;
            davits(h, Vec3::new(from, deck, z * half), 1, 8.0, z);
        }
    }

    let mut h = Hulk::default();
    // Her decks look to port of where her bow points, -z.
    let lay = |yaw: f32, roll: f32, to: Vec3| {
        let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(roll);
        move |p: Vec3| turn * p + to
    };
    h.add(&fore, lay(-0.03, -1.46, Vec3::new(1.5, 5.7, 3.4)));
    h.add(&aft, lay(0.05, -1.4, Vec3::new(-1.0, 5.6, 3.8)));
    // What is left of the middle: the lower side's ribs, the boilers and the engine.
    let mut middle = Hulk::default();
    middle.ribs(&lines, [-16.0, 12.0], (1.4, 0.16), Stuff::Rust, |x, z| {
        let k = (x * 3.0 + 80.0) as usize;
        if z < 0.0 {
            6.5 + 1.4 * chance(k)
        } else {
            1.6 * chance(k)
        }
    });
    middle.hull(
        &lines,
        1.4,
        |_| Stuff::Rust,
        |u, y, z| !(-0.36..0.3).contains(&u) || z > 0.0 || y > 5.0 || holed(u, y),
    );
    h.add(&middle, lay(0.0, -1.5, Vec3::new(0.0, 5.7, 3.8)));
    for (k, [x, z]) in [[6.5, -1.6], [2.0, 1.0], [-2.6, -2.2], [-6.4, 1.2]]
        .into_iter()
        .enumerate()
    {
        let turn = Quat::from_rotation_y(about(k + 210, 0.3));
        let at = Vec3::new(x, 1.9, z);
        h.block(Stuff::Rust, at, Vec3::new(3.2, 3.0, 2.8), turn);
        // The furnaces' mouths.
        for s in [-0.7, 0.7] {
            let mouth = at + turn * Vec3::new(1.63, -0.5, s);
            h.slight(Stuff::Dark, |b| disc(b, mouth, turn * Vec3::X, 0.45));
        }
    }
    // Her engine: four cylinders, two upon two.
    for x in [-11.5, -14.0] {
        let at = Vec3::new(x, 0.9, 0.4);
        h.drum(Stuff::Rust, at, at + Vec3::Y * 1.5, 1.15);
        h.drum(Stuff::Rust, at + Vec3::Y * 1.5, at + Vec3::Y * 2.5, 0.6);
    }
    // The masts lie out over the sand with their yards.
    for (x, long, lean) in [(17.0, 19.0, 0.35), (-15.0, 17.0, -0.3)] {
        let heel = Vec3::new(x, 2.0, -5.0);
        let head = Vec3::new(x + lean * long, 0.45, -5.0 - long);
        h.spar(Stuff::Rust, heel, head, 0.3);
        let at = heel.lerp(head, 0.6);
        let yard = Vec3::new(4.8, 0.05, 2.2);
        h.spar(Stuff::Rust, at - yard, at + yard, 0.14);
    }
    wreckage(
        &mut h,
        Vec3::new(-2.0, 0.1, -2.5),
        Vec2::new(17.0, 8.0),
        52,
        5_200,
    );
    h
}

/// A naval fighter without its wings, its nose toward `+x`.
fn fighter() -> Hulk {
    let mut h = Hulk::default();
    let p = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    h.drum(Stuff::Rust, p(2.6, 0.0), p(3.9, 0.0), 0.62);
    h.solid(Stuff::Plate, |b| {
        taper(b, p(2.6, 0.0), p(0.4, 0.02), 0.58, 0.6);
        taper(b, p(0.4, 0.02), p(-2.0, 0.08), 0.6, 0.42);
        taper(b, p(-2.0, 0.08), p(-4.6, 0.2), 0.42, 0.12);
        // The roots of the wings, the fin and the tail plane.
        b.cuboid(p(0.7, -0.35), Vec3::new(2.3, 0.2, 3.4), Quat::IDENTITY);
        b.cuboid(
            p(-4.1, 0.75),
            Vec3::new(1.0, 1.1, 0.07),
            Quat::from_rotation_z(0.2),
        );
        b.cuboid(p(-4.0, 0.25), Vec3::new(0.95, 0.07, 3.0), Quat::IDENTITY);
    });
    // The open cockpit, and the frames of its glass.
    h.slight(Stuff::Dark, |b| {
        oval(b, p(0.1, 0.52), Vec3::new(0.85, 0.12, 0.34));
    });
    for x in [-0.6, 0.1, 0.8] {
        for z in [-0.34, 0.34] {
            let foot = Vec3::new(x, 0.5, z);
            h.slight(Stuff::Plate, |b| b.prism(foot, p(x, 0.98), 0.03));
        }
    }
    let hub = p(4.1, 0.0);
    h.drum(Stuff::Rust, p(3.9, 0.0), p(4.3, 0.0), 0.16);
    for k in 0..3 {
        let turn = Quat::from_rotation_x(TAU * k as f32 / 3.0 + 0.3);
        let blade = hub + turn * Vec3::Y * 0.75;
        h.block(Stuff::Plate, blade, Vec3::new(0.07, 1.4, 0.2), turn);
    }
    h
}

/// A fighter's outer wing, its root at the origin and its tip toward `+z`.
fn wing() -> Hulk {
    let mut h = Hulk::default();
    h.solid(Stuff::Plate, |b| {
        for y in [-0.08, 0.08] {
            b.sheet(5, 2, |across, out| {
                let half = 1.1 * (1.0 - 0.55 * out * out);
                let bend = 1.0 - (2.0 * across - 1.0).powi(2);
                Vec3::new(half * (2.0 * across - 1.0), y * bend, 4.2 * out)
            });
        }
    });
    h
}

/// An aircraft engine: its cylinders in a ring round the shaft.
fn radial() -> Hulk {
    let mut h = Hulk::default();
    h.drum(Stuff::Rust, Vec3::X * -0.4, Vec3::X * 0.4, 0.3);
    for k in 0..9 {
        let turn = Quat::from_rotation_x(TAU * k as f32 / 9.0);
        let foot = turn * Vec3::Y * 0.28;
        h.drum(Stuff::Rust, foot, foot * 2.2, 0.1);
    }
    h
}

/// A ship's gun of six inches on its pedestal, looking `yaw` from the bow.
fn old_gun(h: &mut Hulk, foot: Vec3, yaw: f32) {
    let turn = Quat::from_rotation_y(yaw);
    h.drum(Stuff::Rust, foot, foot + Vec3::Y * 0.25, 1.5);
    h.drum(Stuff::Rust, foot, foot + Vec3::Y * 1.2, 0.55);
    let at = |x: f32, y: f32| foot + turn * Vec3::new(x, y, 0.0);
    h.block(Stuff::Rust, at(-0.2, 1.5), Vec3::new(1.7, 0.7, 0.9), turn);
    h.solid(Stuff::Rust, |b| {
        taper(b, at(-1.2, 1.55), at(1.6, 1.75), 0.3, 0.26);
        taper(b, at(1.6, 1.75), at(5.2, 2.05), 0.2, 0.13);
    });
    let out = (at(5.2, 2.05) - at(1.6, 1.75)).normalize();
    h.slight(Stuff::Dark, |b| disc(b, at(5.22, 2.05), out, 0.09));
    h.spar(
        Stuff::Rust,
        at(-0.4, 1.4) - turn * Vec3::Z * 0.9,
        at(-0.4, 1.4) + turn * Vec3::Z * 0.9,
        0.08,
    );
}

/// The aircraft ferry of 1938, upright in Chuuk's lagoon under her masts: fighters in the second
/// hold, their engines in the first.
pub fn fujikawa(_: State) -> Hulk {
    let lines = Lines {
        length: 133.3,
        beam: 17.8,
        depth: 13.8,
        full: [3.6, 3.8],
        sheer: [2.0, 1.0],
        rake: [3.4, 5.0],
        counter: 0.45,
        bilge: 0.36,
    };
    // Forecastle, bridge and poop stand one deck over the wells between them.
    let raised = |x: f32| x > 49.0 || (-14.0..12.0).contains(&x) || x < -52.0;
    let lower = 2.5;
    let mut h = Hulk::default();
    h.hull(&lines, 1.8, painted(6.6, Stuff::Rust), |u, y, z| {
        let x = lines.length / 2.0 * u;
        let well = !raised(x) && y > lines.depth - lower + 0.3;
        // The torpedo came in by the engine room.
        let struck = z > 0.0
            && (y - 4.6).powi(2) + (0.9 * (x + 16.5)).powi(2) < 15.0 + 5.0 * (2.3 * x + y).sin();
        well || struck
    });
    let holds: [Gap; 6] = [
        [43.0, 0.0, 3.8, 2.9],
        [29.0, 0.0, 4.6, 3.1],
        [17.0, 0.0, 2.6, 2.6],
        [-20.0, 0.0, 3.6, 2.9],
        [-32.0, 0.0, 4.4, 3.1],
        [-45.0, 0.0, 3.8, 2.9],
    ];
    let skylight: Gap = [-8.0, 0.0, 2.6, 1.8];
    let open = |x: f32, z: f32| in_gap(&holds, x, z) || in_gap(&[skylight], x, z);
    h.deck(&lines, 0.1, Stuff::Rust, 1.9, |x, z| {
        !raised(x) || open(x, z)
    });
    h.deck(&lines, lower, Stuff::Rust, 1.9, |x, z| {
        raised(x) || open(x, z)
    });
    // A tween deck round the holds, and the floor of the holds.
    h.deck(&lines, 6.4, Stuff::Rust, 2.6, |x, z| {
        open(x, z) || x.abs() > 58.0 || (x + 16.5).abs() < 3.0
    });
    let floor = 2.0;
    h.deck(&lines, lines.depth - floor, Stuff::Rust, 3.0, |x, _| {
        x.abs() > 52.0 || (x + 16.5).abs() < 4.0
    });
    for hatch in &holds {
        coaming(&mut h, &lines, lower, *hatch, 1);
    }
    coaming(&mut h, &lines, 0.1, skylight, 2);
    for x in [49.0, 36.2, 22.5, 12.0, -14.0, -25.6, -38.6, -52.0] {
        let down = if matches!(x, 49.0 | 12.0 | -14.0 | -52.0) {
            0.1
        } else {
            lower
        };
        h.bulkhead(&lines, x, down, Stuff::Rust);
    }
    h.ports(&lines, 12.4, [-12.0, 10.0], 2.6);
    h.ports(&lines, 12.8, [50.0, 60.0], 2.6);
    h.ports(&lines, 12.8, [-62.0, -53.0], 2.6);

    // The house amidships. Its fore part was blown open; the funnel has fallen.
    let deck = lines.depth - 0.1;
    h.house(
        Stuff::White,
        Vec3::new(-12.6, deck, -6.2),
        Vec3::new(3.0, deck + 2.5, 6.2),
        false,
    );
    h.house(
        Stuff::White,
        Vec3::new(3.0, deck, -7.0),
        Vec3::new(10.6, deck + 2.5, 7.0),
        true,
    );
    h.house(
        Stuff::White,
        Vec3::new(4.0, deck + 2.5, -5.6),
        Vec3::new(10.0, deck + 4.9, 5.6),
        false,
    );
    h.house(
        Stuff::White,
        Vec3::new(5.0, deck + 4.9, -3.0),
        Vec3::new(9.6, deck + 7.1, 3.0),
        false,
    );
    let foot = Vec3::new(-1.6, deck, 0.0);
    h.tube(Stuff::Rust, foot, foot + Vec3::Y * 3.4, Vec2::new(2.2, 1.7));
    let fallen = Vec3::new(-7.0, 2.0, -13.0);
    h.tube(
        Stuff::Rust,
        fallen,
        fallen + Vec3::new(-7.4, 0.0, -2.6),
        Vec2::new(1.9, 1.3),
    );
    for z in [-1.0, 1.0] {
        davits(&mut h, Vec3::new(-12.0, deck, 7.6 * z), 2, 8.0, z);
        for (x, s) in [(-10.6, 1.4), (-10.6, 3.4), (-4.4, 3.8)] {
            let at = Vec3::new(x, deck, s * z);
            h.drum(Stuff::White, at, at + Vec3::Y * 1.5, 0.3);
            // The cowls look forward.
            let cowl = at + Vec3::new(0.15, 1.7, 0.0);
            h.solid(Stuff::White, |b| oval(b, cowl, Vec3::new(0.5, 0.42, 0.42)));
            h.slight(Stuff::Dark, |b| {
                disc(b, cowl + Vec3::X * 0.47, Vec3::X, 0.24);
            });
        }
    }
    // Her masts reach nearly to the surface, and a goalpost stands before the bridge.
    let well = lines.depth - lower;
    derricks(
        &mut h,
        Vec3::new(36.2, well, 0.0),
        16.6,
        &[[8.6, 2.4], [-8.6, -2.4]],
    );
    derricks(
        &mut h,
        Vec3::new(-38.6, well, 0.0),
        16.0,
        &[[8.0, -2.2], [-8.0, 2.2]],
    );
    for x in [22.4, -25.4] {
        for z in [-5.0, 5.0] {
            let foot = Vec3::new(x, well, z);
            h.spar(Stuff::Rust, foot, foot + Vec3::Y * 12.6, 0.42);
        }
        let at = Vec3::new(x, well + 12.0, 0.0);
        h.block(Stuff::Rust, at, Vec3::new(0.5, 0.6, 10.6), Quat::IDENTITY);
    }
    for x in [38.4, 34.0, 24.4, 20.6, -23.4, -27.4, -36.4, -40.8] {
        for z in [-2.4, 2.4] {
            winch(&mut h, Vec3::new(x, well, 1.4 * z));
        }
    }
    old_gun(&mut h, Vec3::new(58.6, 15.0, 0.0), 0.12);
    old_gun(&mut h, Vec3::new(-59.0, deck + 0.7, 0.0), PI);
    winch(&mut h, Vec3::new(52.6, 14.2, 0.0));
    bollards(&mut h, Vec3::new(54.0, 14.3, 3.4));
    bollards(&mut h, Vec3::new(54.0, 14.3, -3.4));
    h.bulwark_rail(&lines, Stuff::Rust, [49.0, 63.0]);
    h.bulwark_rail(&lines, Stuff::Rust, [-64.0, -52.0]);
    h.bulwark_rail(&lines, Stuff::Rust, [-13.0, 11.0]);
    for z in [-3.2, 3.2] {
        h.anchor(
            Stuff::Crust,
            Vec3::new(59.6, 11.6, z),
            Vec3::new(-0.1, -1.0, 0.0),
            2.9,
        );
    }
    h.screw(Stuff::Bronze, Vec3::new(-60.0, 2.9, 0.0), 2.6, 4);
    rudder(&mut h, 62.0, 6.0, 2.0);

    stow_fighters(&mut h, floor);
    h
}

/// The Fujikawa's cargo on the floors of her holds.
fn stow_fighters(h: &mut Hulk, floor: f32) {
    let mut stow = Stow::default();
    let (plane, spare, engine) = (fighter(), wing(), radial());
    // Fuselages side by side in the second hold, one tipped over another.
    for (k, [x, z, yaw, roll]) in [
        [30.6, -4.6, 0.06, 0.1],
        [28.0, 0.2, 3.0, -0.35],
        [30.4, 4.8, -0.1, 0.3],
        [27.0, 2.6, 0.7, 2.6],
    ]
    .into_iter()
    .enumerate()
    {
        let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(roll);
        let lowest = plane
            .points()
            .map(|p| (turn * p).y)
            .fold(f32::INFINITY, f32::min);
        let spots = tries(6_100 + 50 * k).map(|s| {
            let at = Vec3::new(
                x + about(s, 1.0),
                floor + 0.1 - lowest,
                z + about(s + 1, 0.7),
            );
            (at, turn)
        });
        if let Some((at, turn)) = stow.find(h, plane.span(), (Vec3::Y, 4.0), spots) {
            set(h, &plane, at, turn);
        }
    }
    let mut strew = |thing: &Hulk, [x, wide]: [f32; 2], count: usize, seed: usize, upright: f32| {
        for k in 0..count {
            let spots = tries(seed + 31 * k).map(|s| {
                let at = Vec3::new(x + about(s, wide), floor + 0.75, about(s + 1, 6.0));
                let turn = Quat::from_euler(
                    EulerRot::YXZ,
                    TAU * chance(s + 2),
                    about(s + 3, upright),
                    about(s + 4, 0.12),
                );
                (at, turn)
            });
            if let Some((at, turn)) = stow.find(h, thing.span(), (Vec3::Y, 2.6), spots) {
                set(h, thing, at, turn);
            }
        }
    };
    strew(&spare, [29.0, 4.0], 6, 6_500, 0.2);
    strew(&engine, [43.0, 4.6], 9, 6_800, 0.4);
    let mut drum = Hulk::default();
    drum.drum(Stuff::Rust, Vec3::Y * -0.45, Vec3::Y * 0.45, 0.29);
    strew(&drum, [43.0, 5.0], 26, 7_100, 1.5);
    strew(&drum, [17.0, 3.6], 22, 8_100, 1.5);
    // Bottles of gas for welders, further aft.
    let mut bottle = Hulk::default();
    bottle.solid(Stuff::Rust, |b| {
        taper(b, Vec3::X * -0.7, Vec3::X * 0.6, 0.13, 0.13);
        taper(b, Vec3::X * 0.6, Vec3::X * 0.8, 0.13, 0.04);
    });
    strew(&bottle, [-32.0, 5.0], 34, 9_100, 0.3);
}

/// The cargo ship of 1918 that lay on the beach at Tulamben till a volcano pushed her into the sea:
/// on her starboard side, broken, her upper side open to the fish.
pub fn liberty(_: State) -> Hulk {
    let lines = Lines {
        length: 125.4,
        beam: 17.0,
        depth: 11.0,
        full: [3.8, 4.0],
        sheer: [2.4, 1.6],
        rake: [1.4, 4.4],
        counter: 0.5,
        bilge: 0.38,
    };
    let holds: [Gap; 5] = [
        [44.0, 0.0, 4.4, 3.0],
        [30.0, 0.0, 4.8, 3.2],
        [15.0, 0.0, 2.8, 2.8],
        [-24.0, 0.0, 4.8, 3.2],
        [-39.0, 0.0, 4.4, 3.0],
    ];
    let holed = |u: f32, y: f32, z: f32| {
        // Big doorways where whole strakes have rusted out of the side that looks up.
        let bay = ((u + 1.0) * 17.0) as usize;
        let strake = (y / 2.6) as usize;
        let k = bay * 13 + strake;
        z < 0.0 && u.abs() < 0.82 && chance(k + 41) < 0.36
            || z > 0.0 && u.abs() < 0.7 && y > 6.0 && chance(k + 90) < 0.12
    };
    let part = |from: f32, to: f32| {
        let mut h = Hulk::default();
        let inside = move |x: f32, y: f32| {
            let rag = 1.6 * (1.1 * y).sin() + 0.8 * (2.9 * y).cos();
            x > from + rag && x < to + rag
        };
        h.hull(
            &lines,
            1.7,
            |_| Stuff::Rust,
            |u, y, z| !inside(lines.length / 2.0 * u, y) || holed(u, y, z),
        );
        h.deck(&lines, 0.3, Stuff::Rust, 2.0, |x, z| {
            let k = ((x + 70.0) / 4.0) as usize * 5 + ((z + 9.0) / 4.0) as usize;
            !inside(x, z) || in_gap(&holds, x, z) || chance(k + 17) < 0.22
        });
        h.deck(&lines, 4.4, Stuff::Rust, 2.6, |x, z| {
            let k = ((x + 70.0) / 5.0) as usize * 5 + ((z + 9.0) / 5.0) as usize;
            !inside(x, z)
                || in_gap(&holds, x, z)
                || !(-54.0..54.0).contains(&x)
                || (-12.0..8.0).contains(&x)
                || chance(k + 57) < 0.4
        });
        h.ribs(
            &lines,
            [from.max(-54.0) + 2.0, to.min(54.0) - 2.0],
            (2.3, 0.18),
            Stuff::Rust,
            |_, _| 11.0,
        );
        for hatch in holds
            .iter()
            .filter(|g| g[0] > from + 5.0 && g[0] < to - 5.0)
        {
            coaming(&mut h, &lines, 0.3, *hatch, 2);
        }
        for x in [53.0, 37.0, 22.0, 9.0, -13.0, -31.5, -47.0] {
            if x > from + 3.0 && x < to - 3.0 {
                h.bulkhead(&lines, x, 0.5, Stuff::Rust);
            }
        }
        h
    };
    let deck = lines.depth - 0.3;
    let mut bow = part(26.0, 90.0);
    old_gun(&mut bow, Vec3::new(55.0, deck + 1.6, 0.0), 0.0);
    winch(&mut bow, Vec3::new(50.6, deck + 1.2, 0.0));
    derricks(
        &mut bow,
        Vec3::new(37.0, deck, 0.0),
        15.0,
        &[[8.0, 2.0], [-7.0, 2.4]],
    );
    bow.anchor(
        Stuff::Crust,
        Vec3::new(56.0, 9.4, -3.6),
        Vec3::new(-0.1, -1.0, -0.1),
        2.8,
    );
    let mut middle = part(-19.0, 25.0);
    middle.house(
        Stuff::Rust,
        Vec3::new(-10.0, deck, -6.0),
        Vec3::new(10.0, deck + 2.5, 6.0),
        false,
    );
    // Three boilers across her and the engine behind them.
    for z in [-4.6, 0.0, 4.6] {
        middle.drum(
            Stuff::Rust,
            Vec3::new(1.0, 3.4, z),
            Vec3::new(5.0, 3.4, z),
            2.15,
        );
        for s in [-0.9, 0.9] {
            middle.slight(Stuff::Dark, |b| {
                disc(b, Vec3::new(5.05, 2.7, z + s), Vec3::X, 0.5);
            });
        }
    }
    for k in 0..3 {
        let foot = Vec3::new(-4.0 - 2.3 * k as f32, 1.6, 0.0);
        let radius = 0.7 + 0.25 * k as f32;
        middle.drum(
            Stuff::Rust,
            foot + Vec3::Y * 4.0,
            foot + Vec3::Y * 6.0,
            radius,
        );
        for z in [-1.2, 1.2] {
            middle.spar(
                Stuff::Rust,
                foot + Vec3::Z * z,
                foot + Vec3::new(0.0, 4.2, 0.5 * z),
                0.22,
            );
        }
    }
    let mut stern = part(-90.0, -21.0);
    old_gun(&mut stern, Vec3::new(-53.0, deck + 3.4, 0.0), PI);
    stern.house(
        Stuff::Rust,
        Vec3::new(-57.0, deck + 0.7, -4.4),
        Vec3::new(-49.0, deck + 3.2, 4.4),
        true,
    );
    derricks(
        &mut stern,
        Vec3::new(-31.5, deck, 0.0),
        14.0,
        &[[7.6, 2.0], [-7.6, 2.0]],
    );
    // The screw was taken for its bronze while she lay on the beach.
    rudder(&mut stern, 59.0, 6.0, 1.9);

    let mut h = Hulk::default();
    for (piece, yaw, roll, to) in [
        (&bow, 0.05, 1.5, Vec3::new(1.6, 8.5, -6.6)),
        (&middle, 0.0, 1.44, Vec3::new(0.0, 8.2, -5.5)),
        (&stern, -0.05, 1.36, Vec3::new(-1.6, 8.4, -6.4)),
    ] {
        let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(roll);
        h.add(piece, |p| turn * p + to);
    }
    // Her upper works slid off on the side her deck looks to (+z).
    let mut cabin = Hulk::default();
    cabin.house(
        Stuff::Rust,
        Vec3::new(-5.0, 0.0, -4.0),
        Vec3::new(5.0, 2.6, 4.0),
        true,
    );
    let tipped = Quat::from_euler(EulerRot::YXZ, 0.4, 1.0, 0.1);
    set(&mut h, &cabin, Vec3::new(3.0, 3.1, 11.5), tipped);
    let funnel = Vec3::new(-7.0, 1.4, 11.0);
    h.tube(
        Stuff::Rust,
        funnel,
        funnel + Vec3::new(-2.0, -0.3, 8.0),
        Vec2::new(1.6, 1.1),
    );
    wreckage(
        &mut h,
        Vec3::new(4.0, 0.2, 9.0),
        Vec2::new(48.0, 6.5),
        74,
        7_700,
    );
    // The anchor's chain runs off down the slope.
    for k in 0..22 {
        let at = |k: usize| {
            let t = k as f32;
            Vec3::new(57.0 + 0.55 * t, (3.4 - 0.5 * t).max(0.6), 3.0 + 0.7 * t)
        };
        h.spar(Stuff::Crust, at(k), at(k + 1), 0.09);
    }
    h
}
