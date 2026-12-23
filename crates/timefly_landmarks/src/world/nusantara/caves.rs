//! Two caves where the first people of Malaysia lived: a small one in the Lenggong valley, and the
//! vast West Mouth of the Great Cave of Niah on Borneo. In both `+x` looks out of the mouth.
use super::*;
use crate::sculpt::{carve, melt};

const ROCK: Colour = [176, 172, 158];
const SHADOW: Colour = [140, 134, 120];
const DEEP: Colour = [112, 102, 88];
const EARTH: Colour = [142, 114, 86];

/// The highest rock under `top` at `p`, on whole metres.
fn crown(rock: impl Fn(Vec3) -> f32, p: Vec2, top: usize) -> Option<f32> {
    let mut heights = (4..top).rev().map(|k| k as f32);
    heights.find(|&y| rock(point(p, y)) < 0.)
}

/// Bushes and trees wherever the rock leaves a ledge.
fn overgrown(s: &mut Site, half: Vec2, top: usize, n: usize, rock: impl Fn(Vec3) -> f32) {
    let mut trees = Vec::new();
    for i in 0..n {
        let p = 1.84 * half * Vec2::new(spread(i * 13 + 5) - 0.5, spread(i * 7 + 2) - 0.5);
        if let Some(y) = crown(&rock, p, top) {
            trees.push((p, y - 0.8, 4. + 5. * spread(i)));
        }
    }
    let highest = trees.iter().map(|t| t.1 + t.2).fold(0., f32::max);
    let shown = s.steps(n, n / 2, n / 5);
    for (i, t) in trees.into_iter().enumerate() {
        if i < shown || t.1 + t.2 == highest {
            s.tree(t.0, t.1, t.2);
        }
    }
}

const SMALL: Vec2 = Vec2::new(34., 32.);
/// The small cave's floor.
const FLOOR: f32 = 1.6;

fn knoll(p: Vec3) -> f32 {
    let q = Vec2::new((p.x + 5.) / 26., p.z / 30.);
    let ragged = 1.2 * (0.31 * p.z + (0.3 * p.y).sin()).sin()
        + 0.8 * (0.43 * p.x + 0.2 * p.y).sin()
        + 0.4 * (0.9 * p.y + 0.3 * p.z).sin();
    let side = (q.length() - 1.) * 26. + 0.42 * p.y + ragged + 1.6;
    let top = 27. - 0.012 * p.x * p.x + 2. * (0.16 * p.z + 1.).sin();
    let d = -melt(-side, -(p.y - top) * 0.8, 6.);
    // One room, with a low sill of boulders at its mouth and a hole in the roof for light.
    let room = (Vec3::new((p.x + 1.) / 14., (p.y - FLOOR) / 6.4, p.z / 9.).length() - 1.) * 6.4;
    let mouth = (Vec2::new((p.y - FLOOR - 1.2) / 4., p.z / 4.6).length() - 1.) * 4.;
    let mouth = mouth.max(2. - p.x);
    let shaft = (Vec2::new(p.x + 6. + 0.2 * p.y, p.z - 2.).length() - 1.7).max(3. - p.y);
    carve(carve(carve(d, room, 1.), mouth, 0.8), shaft, 0.6)
}

pub(super) fn small_cave(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let cell = [1.2, 2., 3.6][s.steps(0, 1, 2)];
    s.block(TURF, [0., 0., 68., 64.], 0., LOW);
    s.block(EARTH, [0., 0., 28., 18.], 0.3, FLOOR);
    s.rock_skin(
        knoll,
        [point(-SMALL, -2.), point(SMALL, 34.)],
        cell,
        [DEEP, SHADOW, ROCK],
        Some((9., TURF)),
    );
    s.solid_rock(SMALL, 32., 1.7, knoll);
    let y = FLOOR;
    s.m.light(
        Vec3::new(-2., 5.4, 1.),
        14.,
        [Vec3::new(-15., 0.8, -9.), Vec3::new(13., 8.4, 9.)],
    );
    let bone: Colour = [214, 200, 170];
    let shell: Colour = [196, 188, 172];
    match phase {
        "grave" => {
            // River snails lie in heaps beside the hearth, and a low mound covers the grave.
            for (x, z, r) in [(4., -4., 1.4), (6., -2.6, 1.), (2., 5., 1.1)] {
                s.cupola(shell, Vec2::new(x, z), y, r, 0.4 * r);
            }
            s.cupola(EARTH, Vec2::new(-5., -1.), y, 1.5, 0.5);
            for i in 0..6 {
                let p = Vec2::new(7., 2.) + radial(i, 6) * 0.6;
                s.block(STONE, [p.x, p.y, 0.4, 0.4], y, y + 0.26);
            }
            s.cupola([222, 120, 48], Vec2::new(7., 2.), y, 0.4, 0.7);
        }
        "dug" => {
            // The pit where he lay with his knees drawn up, and the strings of the grid.
            let pit = [-5., -1., 3.6, 3.];
            s.slab_round(EARTH, [-5., -1., 6., 5.4], &[pit], y, y + 0.9);
            let x = -5.4;
            s.cupola(bone, Vec2::new(x - 0.7, -1.3), y, 0.16, 0.24);
            s.beam(
                bone,
                Vec3::new(x - 0.5, y + 0.1, -1.2),
                Vec3::new(x + 0.2, y + 0.1, -0.8),
                0.09,
            );
            s.beam(
                bone,
                Vec3::new(x + 0.2, y + 0.1, -0.8),
                Vec3::new(x - 0.2, y + 0.1, -1.4),
                0.06,
            );
            s.beam(
                bone,
                Vec3::new(x - 0.2, y + 0.1, -1.4),
                Vec3::new(x + 0.3, y + 0.1, -1.6),
                0.05,
            );
        }
        "quiet" => (),
        _ => {
            s.block(TIMBER, [4., 0., 12., 1.8], y, y + 0.4);
            for z in [-0.9, 0.9] {
                s.beam(
                    TIMBER,
                    Vec3::new(-2., y + 1.4, z),
                    Vec3::new(10., y + 1.4, z),
                    0.05,
                );
            }
        }
    }
    for i in 0..5 {
        let p = Vec2::new(17. + 2.4 * spread(i), 2.6 * i as f32 - 5.2);
        if p.y.abs() > 2. {
            s.taper(
                ROCK,
                [p.x, p.y, 2., 1.8],
                0.3,
                1.8 + 1.4 * spread(i + 3),
                [0.8, 0.7],
            );
        }
    }
    overgrown(s, SMALL, 32, 60, knoll);
}

const HALF: Vec2 = Vec2::new(120., 120.);
/// The West Mouth's floor, and the top of the cliff over it.
const SILL: f32 = 3.;
const CLIFF: f32 = 118.;

fn mountain(p: Vec3) -> f32 {
    let q = Vec2::new((p.x + 22.) / 98., p.z / 116.);
    let out = (q.x.powi(4) + q.y.powi(4)).powf(0.25);
    let ragged = 3.2 * (0.06 * p.z + 1.2 * (0.05 * p.y).sin()).sin()
        + 1.8 * (0.13 * p.x + 0.07 * p.y).sin()
        + 1.1 * (0.3 * p.y + 0.8 * (0.05 * p.z).sin()).sin();
    let side = (out - 1.) * 96. + 0.12 * p.y + ragged + 5.;
    let top = CLIFF - 8. + 7. * (0.034 * p.z + 0.8).sin() + 5. * (0.05 * p.x + 0.03 * p.z).sin();
    let d = -melt(-side, -(p.y - top) * 0.8, 12.);
    // The mouth is 150 m wide and 75 m high. Behind it the hall narrows into the dark.
    let t = ((74. - p.x) / 176.).clamp(-0.1, 1.);
    let half = 75. - 44. * t;
    let high = 75. - 40. * t;
    let drip = 1.6 * (0.17 * p.x).sin() * (0.14 * p.z).sin();
    let u = Vec2::new(p.z / half, (p.y - SILL).max(0.) / high);
    let hall = ((u.x.abs().powf(2.6) + u.y.powf(2.6)).powf(1. / 2.6) - 1.) * high * 0.8 + drip;
    let end = (-94. - p.x) * 0.9;
    carve(d, hall.max(end), 3.)
}

pub(super) fn west_mouth(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let cell = [5.2, 8., 13.][s.steps(0, 1, 2)];
    s.block(TURF, [0., 0., 240., 240.], 0., LOW);
    s.block(EARTH, [-8., 0., 176., 148.], 0.3, SILL);
    s.rock_skin(
        mountain,
        [point(-HALF, -6.), point(HALF, 132.)],
        cell,
        [DEEP, SHADOW, ROCK],
        Some((90., TURF)),
    );
    s.solid_rock(HALF, 128., 6., mountain);
    let room = [Vec3::new(-96., 1., -70.), Vec3::new(70., 80., 70.)];
    for (x, y) in [(40., 40.), (-10., 34.), (-60., 26.)] {
        s.m.light(Vec3::new(x, y, 0.), 70., room);
    }
    // Boulders and stalagmites on the floor.
    for i in 0..s.steps(26, 16, 7) {
        let p = Vec2::new(
            -80. + 140. * spread(i * 3 + 1),
            100. * (spread(i * 7 + 2) - 0.5),
        );
        let clear = p.distance(Vec2::new(34., -34.)) > 26. && p.y.abs() > 8.;
        if clear && mountain(point(p, SILL + 9.)) > 2. {
            let h = 2. + 6. * spread(i * 5);
            s.post(
                SHADOW,
                p,
                &[(0.5 * h, 1.), (0.3 * h, 0.5 * h), (0.12 * h, SILL + h)],
                s.steps(8, 6, 4),
            );
        }
    }
    match phase {
        "first" => camp(s),
        "boats" => coffins(s),
        "quiet" => nest_poles(s),
        _ => dig(s, phase == "now"),
    }
    overgrown(s, HALF, 128, 170, mountain);
}

/// The place by the north wall where people lived, dug and were buried.
const PLACE: Vec2 = Vec2::new(34., -34.);

/// Fires and shelters of leaves at the mouth.
fn camp(s: &mut Site) {
    for i in 0..4 {
        let p = PLACE + radial(i, 4) * 8.;
        s.placed(p, radial(i, 4).to_angle(), |s| {
            for z in [-1.6, 1.6] {
                s.beam(
                    TIMBER,
                    Vec3::new(1.4, SILL, z),
                    Vec3::new(-0.8, SILL + 2.2, z),
                    0.08,
                );
            }
            let leaf = [
                Vec3::new(1.5, SILL + 0.1, -2.),
                Vec3::new(1.5, SILL + 0.1, 2.),
                Vec3::new(-1., SILL + 2.4, 2.),
                Vec3::new(-1., SILL + 2.4, -2.),
            ];
            face(s.m.part([112, 124, 66]), &leaf, Vec3::new(1., 1., 0.));
            face(s.m.part([112, 124, 66]), &leaf, Vec3::new(-1., -1., 0.));
        });
    }
    for i in 0..7 {
        let p = PLACE + radial(i, 7) * 1.2;
        s.block(STONE, [p.x, p.y, 0.6, 0.6], SILL, SILL + 0.4);
    }
    s.cupola([226, 124, 48], PLACE, SILL, 0.8, 1.6);
}

/// Coffins hollowed out of logs, like boats for the dead.
fn coffins(s: &mut Site) {
    for i in 0..9 {
        let p = PLACE + Vec2::new(5. * (i % 3) as f32 - 5., 5. * (i / 3) as f32 - 5.);
        s.placed(p, 0.12 * i as f32, |s| {
            s.block(TIMBER, [0., 0., 2.6, 0.8], SILL + 0.1, SILL + 0.6);
            for side in [-1., 1.] {
                s.taper(
                    TIMBER,
                    [side * 1.6, 0., 0.8, 0.7],
                    SILL + 0.2,
                    SILL + 1.,
                    [0.3, 0.3],
                );
            }
        });
        let jar = [
            (0.2, SILL),
            (0.5, SILL + 0.4),
            (0.24, SILL + 0.8),
            (0.32, SILL + 0.9),
        ];
        s.post(
            [156, 96, 66],
            p + Vec2::new(2.6, 1.2),
            &jar,
            s.steps(9, 7, 5),
        );
    }
}

/// The trenches where the Deep Skull was found, and the diggers' house on stilts.
fn dig(s: &mut Site, now: bool) {
    let pits = [
        [PLACE.x - 6., PLACE.y - 2., 6., 9.],
        [PLACE.x + 4., PLACE.y - 4., 8., 4.],
        [PLACE.x + 5., PLACE.y + 4., 5., 5.],
    ];
    s.slab_round(
        EARTH,
        [PLACE.x, PLACE.y, 26., 20.],
        &pits,
        SILL - 0.2,
        SILL + 1.6,
    );
    for at in pits {
        s.block(DEEP, at, SILL - 0.2, SILL + 0.1);
    }
    let (x, z) = (PLACE.x - 4., PLACE.y + 24.);
    for i in 0..8 {
        let q = [
            x - 4.5 + 3. * (i % 4) as f32,
            z + if i < 4 { 2.4 } else { -2.4 },
        ];
        s.block(TIMBER, [q[0], q[1], 0.26, 0.26], SILL, SILL + 2.);
    }
    s.room(
        TIMBER,
        [x, z, 10., 5.6],
        0.2,
        [SILL + 2., SILL + 4.6],
        [[0., 0.], [1.2, 2.], [0., 0.], [0., 0.]],
    );
    s.block(TIMBER, [x, z, 10., 5.6], SILL + 1.8, SILL + 2.02);
    s.gable([150, 146, 138], [x, z, 11.4, 7.], SILL + 4.6, 1.8);
    nest_poles(s);
    if now {
        // A boarded walk goes on into the dark.
        s.block(TIMBER, [10., 0., 170., 2.4], SILL, SILL + 0.6);
        for side in [-1.2, 1.2] {
            s.beam(
                TIMBER,
                Vec3::new(-75., SILL + 1.6, side),
                Vec3::new(75., SILL + 1.6, side),
                0.06,
            );
        }
    }
}

/// The poles of the men who gather swifts' nests from the roof.
fn nest_poles(s: &mut Site) {
    for i in 0..s.steps(9, 6, 3) {
        let p = Vec2::new(-14. - 7. * i as f32, 26. * (spread(i * 3) - 0.5));
        let high = (SILL as usize + 6..90)
            .map(|k| k as f32)
            .find(|&y| mountain(point(p, y)) < 0.);
        if let Some(y) = high {
            s.rod(TIMBER, point(p, SILL), point(p, y + 0.5), 0.14);
        }
    }
}
