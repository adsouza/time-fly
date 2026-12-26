//! Two temples of Mount Wutai: the great white pagoda of Tayuan, and Foguang, whose hall of 857
//! has never burnt, fallen or been made over.
use super::colossus::{Paint, Pose};
use super::*;

const CLAY: Colour = [168, 150, 118];
const COURT: Colour = [176, 164, 142];
const WHITEWASH: Colour = [236, 232, 222];
const COPPER: Colour = [176, 134, 70];

/// The White Pagoda. `+x` runs east; the temple looks south, along `+z`.
pub(super) fn white_pagoda(s: &mut Site) {
    let first = s.phase == Some("first");
    let ground = if first { CLAY } else { COURT };
    s.block(ground, [0., 0., 66., 112.], 0., LOW);
    pagoda(s);
    if first {
        s.pines(Vec2::new(31., 54.), 60, [6., 11.], |p| {
            (p.x.abs() > 18. || p.y.abs() > 20.).then_some(LOW)
        });
        return;
    }
    // The halls stand on one line before and behind it.
    for (z, l, w, bays, size) in [
        (43., 15., 9., 3, [4.2, 3.2]),
        (22.5, 21., 13., 5, [5.4, 4.4]),
    ] {
        s.block(GRANITE, [0., z, l + 4., w + 4.], 0., LOW + 0.7);
        s.hall(TEMPLE, [0., z, l, w], LOW + 0.7, bays, size);
    }
    // The library: two storeys round a turning bookcase as tall as the house.
    s.block(GRANITE, [0., -40., 25., 15.], 0., LOW + 0.7);
    let low = LOW + 0.7;
    s.block(OCHRE, [0., -40., 21., 11.], low, low + 9.6);
    let p = Vec2::new(0., -40.);
    s.cliff_free_eaves(p, Vec2::new(10.5, 5.5), low + 4.4);
    if s.near() {
        for i in 0..6 {
            let x = 4. * i as f32 - 10.;
            for y in [low + 0.2, low + 5.8] {
                s.block(RED, [x, -34.3, 0.4, 0.4], y, y + 3.8);
                if i < 5 {
                    s.block(LIME, [x + 2., -34.45, 2.4, 0.1], y + 1.2, y + 3.2);
                }
            }
        }
    }
    s.swept_roof(GREY_TILE, p, Vec2::new(12.4, 7.4), 6., [low + 9.6, 4.]);
    s.ridge(GREY_TILE, p, 6., low + 13.6, 0.7);
    for side in [-1., 1.] {
        // Bell and drum towers by the gate, and long side rooms.
        let q = Vec2::new(side * 24., 43.);
        s.block(OCHRE, [q.x, q.y, 5., 5.], 0., 7.2);
        s.cliff_free_eaves(q, Vec2::splat(2.5), 3.8);
        s.swept_roof(GREY_TILE, q, Vec2::splat(4.), 0.8, [7.2, 3.]);
        for z in [22., -34.] {
            s.block(OCHRE, [side * 27., z, 6., 24.], 0., 3.8);
            let part = Vec2::new(side * 27., z);
            s.placed(part, 0.5 * PI, |s| {
                s.swept_roof(GREY_TILE, Vec2::ZERO, Vec2::new(12.8, 4.), 10., [3.8, 2.4]);
            });
        }
        s.block(OCHRE, [side * 32., 0., 0.8, 110.], 0., 3.2);
    }
    s.block(OCHRE, [0., -54.6, 64., 0.8], 0., 3.2);
    for i in 0..8 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let z = [32., 32.5, 12., 13., -16., -15., -28., -27.][i];
        s.old_pine(Vec2::new(side * 16.5, z), LOW - 0.1, 8. + 3. * spread(i), i);
    }
}

/// The pagoda: a square cloister, a stepped foot, a bowl upside down, thirteen rings, and a
/// canopy hung with bells.
fn pagoda(s: &mut Site) {
    let o = Vec2::ZERO;
    s.block(GREY_BRICK, [0., 0., 25., 25.], 0., 1.6);
    s.block(WHITEWASH, [0., 0., 20.8, 20.8], 1.6, 6.4);
    // The covered walk with its prayer wheels.
    if s.near() {
        for i in 0..9 {
            let u = 2.9 * i as f32 - 11.6;
            for [x, z] in [[u, 11.8], [u, -11.8], [11.8, u], [-11.8, u]] {
                s.block(RED, [x, z, 0.36, 0.36], 1.6, 4.6);
            }
        }
    }
    s.cliff_free_eaves(o, Vec2::splat(10.6), 4.6);
    for (w, lo, hi) in [
        (18.6, 6.4, 7.6),
        (17., 7.6, 10.6),
        (18.8, 10.6, 11.6),
        (17.4, 11.6, 12.6),
    ] {
        s.block(WHITEWASH, [0., 0., w, w], lo, hi);
        s.block(WHITEWASH, [0., 0., 0.7 * w, w + 1.8], lo, hi);
        s.block(WHITEWASH, [0., 0., w + 1.8, 0.7 * w], lo, hi);
    }
    let bowl = [
        (8., 12.6),
        (8.5, 14.),
        (8.2, 14.4),
        (9.4, 20.),
        (10.1, 25.),
        (9.8, 28.),
        (8.2, 30.4),
        (4.6, 31.6),
    ];
    let line = if s.near() {
        &bowl[..]
    } else {
        &[bowl[0], bowl[4], bowl[6], bowl[7]]
    };
    s.turn(WHITEWASH, [0., 0.], line);
    s.block(WHITEWASH, [0., 0., 6.4, 6.4], 31.4, 33.8);
    let n = s.steps(13, 13, 1);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let (lo, h) = (33.8 + 13.2 * t, 13.2 / n as f32);
        let r = 3.6 - 1.5 * t;
        let last = if n == 1 { 2.2 } else { r - 0.12 };
        let ring = [
            (r, lo),
            (r, lo + 0.62 * h),
            (last - 0.2, lo + 0.7 * h),
            (last - 0.2, lo + h),
        ];
        s.post(WHITEWASH, o, &ring, s.steps(18, 10, 7));
    }
    let y = 47.;
    let canopy = [(2.2, y), (5.4, y + 0.3), (5.2, y + 0.9), (1.4, y + 1.9)];
    s.post(COPPER, o, &canopy, s.steps(24, 14, 8));
    for i in 0..s.steps(36, 12, 0) {
        let p = radial(i, s.steps(36, 12, 1)) * 5.2;
        s.post(COPPER, p, &[(0.17, y - 0.7), (0.06, y + 0.3)], 4);
    }
    let tip = [
        (0.9, y + 1.8),
        (1.5, y + 3.4),
        (1.3, y + 5.),
        (0.5, y + 6.),
        (0.8, y + 7.2),
        (0., y + 9.4),
    ];
    s.post(GILDED, o, &tip, s.steps(14, 9, 6));
}

impl Site<'_> {
    /// A narrow roof round all four sides of a storey `half` across, its eaves at `y`.
    pub(super) fn cliff_free_eaves(&mut self, p: Vec2, half: Vec2, y: f32) {
        let out = 1.7;
        self.taper(
            GREY_TILE,
            [p.x, p.y, 2. * (half.x + out), 2. * (half.y + out)],
            y,
            y + 1.1,
            [2. * half.x, 2. * half.y],
        );
    }
}

/// Foguang. `+z` is where its great hall looks, west down the valley; `+x` runs south.
pub(super) fn foguang(s: &mut Site) {
    const HIGH: f32 = 12.6;
    let court = s.phase != Some("hall");
    s.block(CLAY, [0., 13., 92., 84.], 0., LOW);
    // The terrace, cut from the hill and faced with stone.
    s.block(CLAY, [0., -42., 92., 26.], 0., HIGH - 0.7);
    s.block(GRANITE, [0., -29.4, 92., 1.2], 0., HIGH);
    let steps = (Vec3::new(0., LOW, -17.), Vec3::new(0., HIGH, -28.8));
    s.climb(GRANITE, steps.0, steps.1, 4.4, 0.);
    s.block(GRANITE, [0., -44., 37., 20.4], HIGH - 0.8, HIGH + 0.75);
    let old = Look {
        post: [140, 62, 48],
        wall: [206, 190, 164],
        tile: [104, 104, 100],
    };
    let y = HIGH + 0.75;
    s.hall(old, [0., -44., 34., 17.66], y, 7, [5., 4.4]);
    // On the altar: three Buddhas and those who wait on them, in clay and colour.
    s.block(LIME, [0., -47., 27., 5.4], y, y + 0.74);
    let clay = Paint {
        skin: [222, 186, 142],
        robe: [176, 78, 56],
        hair: [60, 78, 98],
        fold: [98, 124, 96],
    };
    for (i, x) in [-8.8, 0., 8.8].into_iter().enumerate() {
        let at = Vec3::new(x, y + 1.5, -48.);
        s.block([98, 124, 96], [x, -48., 2.6, 2.2], y + 0.7, y + 1.5);
        let pose = if i == 1 { Pose::Crossed } else { Pose::Feet };
        s.carved_figure(pose, clay, at, Vec2::Y, 3.2, [24, 12, 6]);
        for side in [-1., 1.] {
            let at = Vec3::new(x + side * 2.5, y + 0.74, -46.4);
            s.carved_figure(Pose::Standing, clay, at, Vec2::Y, 2.6, [18, 9, 5]);
        }
    }
    let room = [Vec3::new(-17., y, -53.), Vec3::new(17., y + 6., -34.)];
    s.m.light(Vec3::new(0., y + 3.6, -40.), 17., room);
    // The pillar of 857 that says who paid for it.
    pillar(s, Vec2::new(0., -31.6), HIGH, 3.24);
    founder(s, Vec2::new(26., -43.), HIGH);
    if court {
        // The hall of Wenshu, on the north side of the court.
        s.placed(Vec2::new(-29., 26.), -0.5 * PI, |s| {
            s.block(GRANITE, [0., 0., 35., 20.], 0., LOW + 0.83);
            let look = Look {
                post: RED,
                wall: [196, 150, 118],
                tile: [92, 106, 90],
            };
            s.hall(look, [0., 0., 31.6, 17.6], LOW + 0.83, 7, [4.6, 4.6]);
        });
        pillar(s, Vec2::new(0., 20.), LOW, 4.9);
        for side in [-1., 1.] {
            // Rooms like caves under the terrace.
            for i in 0..5 {
                let x = side * (9. + 6.6 * i as f32);
                s.block(GREY_BRICK, [x, -26.4, 6., 5.], 0., 5.);
                if s.near() {
                    s.block(SHADE, [x, -23.86, 2.4, 0.12], LOW, 3.4);
                }
            }
        }
    }
    s.pines(Vec2::new(45., 53.), 70, [8., 14.], |p| {
        let hall = p.x.abs() < 22. && p.y < -28.;
        let wing = p.x < -14. && p.y > 4. && p.y < 48.;
        let way = p.x.abs() < 9. || (p.y < -14. && p.y > -30.);
        let edge = p.x.abs() > 34. || p.y > 40. || p.y < -30.;
        let y = if p.y < -30. { HIGH - 0.8 } else { LOW };
        (!hall && !wing && !way && edge && p.distance(Vec2::new(26., -43.)) > 6.).then_some(y)
    });
}

/// An eight-sided stone pillar cut all over with a prayer.
fn pillar(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let line = [
        (0.75, lo - 0.3),
        (0.7, lo + 0.14 * h),
        (0.36, lo + 0.18 * h),
        (0.34, lo + 0.72 * h),
        (0.68, lo + 0.75 * h),
        (0.6, lo + 0.82 * h),
        (0.28, lo + 0.86 * h),
        (0., lo + h),
    ];
    s.post(GRANITE, p, &line, 8);
}

/// The white tomb pagoda of the temple's founder, two storeys on six sides.
fn founder(s: &mut Site, p: Vec2, lo: f32) {
    let line = [
        (2.3, lo - 0.5),
        (2.3, lo + 0.6),
        (1.7, lo + 0.65),
        (1.7, lo + 2.6),
        (2.4, lo + 2.9),
        (1.9, lo + 3.3),
        (1., lo + 3.4),
        (1.5, lo + 3.8),
        (0.95, lo + 4.),
        (0.95, lo + 5.2),
        (1.4, lo + 5.4),
        (0.5, lo + 5.8),
        (0., lo + 6.6),
    ];
    s.post(WHITEWASH, p, &line, 6);
    if s.near() {
        s.block(SHADE, [p.x, p.y + 1.5, 0.8, 0.2], lo + 0.65, lo + 2.1);
    }
}
