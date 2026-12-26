//! Hang Ca, the first of Tam Coc's three river caves at Trang An: a limestone ridge standing in
//! the rice, and the Ngo Dong river running straight through it under a low roof. `+x` runs down
//! the river.
use super::*;
use crate::sculpt::{carve, melt};

const HALF: Vec2 = Vec2::new(98., 62.);
const ROCK: Colour = [164, 164, 154];
const SHADOW: Colour = [118, 120, 112];
const DEEP: Colour = [80, 84, 78];
const RICE: Colour = [138, 166, 74];
const RIPE: Colour = [206, 182, 88];
/// The top of the water and of the fields beside it.
const RIVER: f32 = 1.;
const BANK: f32 = 1.5;

/// The middle of the passage: the river bends a little inside.
fn mid(x: f32) -> f32 {
    3.5 * (0.034 * x).sin()
}

fn rock(p: Vec3) -> f32 {
    let q = Vec2::new(p.x / 66., p.z / 60.);
    let out = (q.x.powi(4) + q.y.powi(4)).powf(0.25);
    let ragged = 1.7 * (0.16 * p.z + 1.2 * (0.11 * p.y).sin()).sin()
        + 1.1 * (0.24 * p.x + 0.12 * p.y).sin()
        + 0.6 * (0.51 * p.z - 0.37 * p.x + 0.4 * p.y).sin();
    // Steep to the foot, with a notch where the river once ran higher.
    let notch = 1.6 * (-((p.y - 2.6) / 1.5).powi(2)).exp();
    let side = (out - 1.) * 60. + 0.34 * p.y + ragged + 2.5 + notch;
    let top = 45. + 9. * (0.052 * p.z + 1.1).sin() + 5. * (0.09 * p.x + 0.05 * p.z).sin()
        - 0.004 * p.x * p.x;
    let d = -melt(-side, -(p.y - top) * 0.8, 9.);
    // The way through: twenty metres wide, and just high enough to sit up in a boat.
    let wide = 10.5 + 1.2 * (0.09 * p.x).sin();
    let mouth = (p.x.abs() - 38.).max(0.) * 0.09;
    let high = 4.4 + 1.4 * (0.07 * p.x + 0.8).sin().abs() + mouth;
    let u = (p.z - mid(p.x)) / (wide + mouth);
    let drip = 0.7 * (0.9 * p.x).sin() * (0.8 * p.z).sin();
    let hollow = (Vec2::new(u, (p.y - RIVER) / high).length() - 1.) * high + drip;
    carve(d, hollow, 1.2)
}

pub(super) fn ridge(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 1.9,
        Lod::Mid => 3.,
        Lod::Far => 5.6,
    };
    let (l, w) = (2. * HALF.x, HALF.y - 10.);
    s.block(WATER, [0., 0., l, 20.4], 0., RIVER);
    s.block(WATER, [0., 0., 96., 30.], 0., RIVER);
    for side in [-1., 1.] {
        let z = side * (10. + 0.5 * w);
        for end in [-1., 1.] {
            s.block(TURF, [end * 73., z, l - 146., w], 0., BANK);
        }
        // Under the ridge the water reaches the walls.
        s.block(TURF, [0., side * (15. + 0.5 * w), 96., w - 10.], 0., BANK);
    }
    let (lo, hi) = (point(-HALF, -3.), point(HALF, 64.));
    s.rock_skin(
        rock,
        [lo, hi],
        cell,
        [DEEP, SHADOW, ROCK],
        Some((14., TURF)),
    );
    s.solid_rock(Vec2::new(70., 62.), 62., 2., rock);
    // What daylight comes in over the water at the two mouths.
    let sky = Vec3::new(0.30, 0.34, 0.30);
    for x in [-26., 0., 26.] {
        let (lo, hi) = (Vec3::new(-46., 0., -16.), Vec3::new(46., 11., 16.));
        s.m.light_in(sky, Vec3::new(x, 3.4, mid(x)), 17., [lo, hi]);
    }
    paddies(s);
    drips(s);
    // Bushes hold on wherever there is a ledge.
    let mut trees = Vec::new();
    for i in 0..150 {
        let p = Vec2::new(
            112. * (spread(i * 13 + 5) - 0.5),
            108. * (spread(i * 7 + 2) - 0.5),
        );
        let y = (8..64)
            .rev()
            .map(|k| k as f32)
            .find(|&y| rock(point(p, y)) < 0.);
        if let Some(y) = y {
            trees.push((p, y - 0.4, 2.6 + 3. * spread(i)));
        }
    }
    s.scrub(&trees, s.steps(trees.len(), 60, 24));
    if s.phase == Some("boats") {
        for (x, z, yaw) in [
            (-78., -6., 0.1),
            (-70., -7.6, -0.1),
            (-6., 2., 0.),
            (76., 5., 0.2),
        ] {
            boat(s, Vec2::new(x, z), yaw);
        }
    }
}

/// Rice up to the river at both ends, green and gold.
fn paddies(s: &mut Site) {
    for side in [-1., 1.] {
        for end in [-1., 1.] {
            for i in 0..3 {
                let x = end * (HALF.x - 12.);
                let z = side * (20. + 14.6 * i as f32);
                let c = if (i % 2 == 0) == (end * side > 0.) {
                    RICE
                } else {
                    RIPE
                };
                s.block(c, [x, z, 21., 12.8], BANK, BANK + 0.4);
            }
        }
    }
}

/// Stone teeth that hang over the boats.
fn drips(s: &mut Site) {
    for i in 0..s.steps(44, 20, 0) {
        let x = 92. * (spread(i * 5 + 1) - 0.5);
        let p = Vec2::new(x, mid(x) + 15. * (spread(i * 11 + 4) - 0.5));
        let y = (6..40)
            .map(|k| 0.25 * k as f32)
            .find(|&y| rock(point(p, y)) < 0.);
        let Some(y) = y.filter(|&y| y > 4.) else {
            continue;
        };
        let h = 0.6 + 0.9 * spread(i);
        s.post(
            SHADOW,
            p,
            &[(0., y - h), (0.22 * h, y - 0.3 * h), (0.34 * h, y + 0.5)],
            s.steps(7, 5, 4),
        );
    }
}

/// A sampan of woven bamboo and tin, with its oars shipped.
fn boat(s: &mut Site, p: Vec2, yaw: f32) {
    const HULL: Colour = [96, 104, 96];
    s.placed(p, yaw, |s| {
        s.block(HULL, [0., 0., 3.6, 1.1], RIVER - 0.1, RIVER + 0.12);
        for z in [-0.55, 0.55] {
            let line = [
                Vec3::new(-2.4, RIVER + 0.55, 0.3 * z),
                Vec3::new(-1.6, RIVER + 0.32, z),
                Vec3::new(1.6, RIVER + 0.32, z),
                Vec3::new(2.4, RIVER + 0.6, 0.3 * z),
            ];
            for w in line.windows(2) {
                s.beam(HULL, w[0], w[1], 0.13);
            }
            let oar = Vec3::new(-1., RIVER + 0.5, z);
            s.beam(TIMBER, oar, oar + Vec3::new(2.4, 0.05, 0.4 * z), 0.05);
        }
        for x in [-1., 0.2, 1.3] {
            s.block(TIMBER, [x, 0., 0.3, 1.1], RIVER + 0.2, RIVER + 0.34);
        }
    });
}
