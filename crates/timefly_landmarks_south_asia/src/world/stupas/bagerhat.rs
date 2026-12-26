//! The Sixty Dome Mosque of Bagerhat: seven rows of eleven low domes on sixty stone pillars, with
//! a round tower at each corner. `+x` runs east, out of its eleven doors.
use super::*;

const WALL: [f32; 2] = [30.9, 45.3];
const THICK: f32 = 1.8;
const TOP: f32 = 6.6;
const SPRING: f32 = 4.4;
/// How far apart the bays stand, across the hall and along it.
const BAY: [f32; 2] = [3.9, 3.86];

pub(super) fn mosque(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c = if phase == "new" { BRICK } else { OLD_BRICK };
    let lost = phase == "lost";
    s.block(c, [0., 0., WALL[0], WALL[1]], 0., 0.6);
    walls(s, c);
    roof(s, c, lost);
    pillars(s);
    for (i, j) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
        let p = Vec2::new(i * 0.5 * WALL[0], j * 0.5 * WALL[1]);
        tower(s, c, p, i > 0.);
    }
    if lost {
        s.forest([0., 0., 58., 76.], s.steps(46, 30, 14), [5., 11.], |p| {
            (p.x.abs() > 20. || p.y.abs() > 28.).then_some(0.)
        });
        for i in 0..s.steps(14, 9, 4) {
            let p = [25. * (spread(i * 5) - 0.5), 40. * (spread(i * 3 + 2) - 0.5)];
            s.taper(LEAF, [p[0], p[1], 2.6, 2.6], TOP, TOP + 2.2, [1., 1.2]);
        }
    }
}

/// Doors in the east, north and south walls, and a blind west wall with its niches inside.
fn walls(s: &mut Site, c: Colour) {
    let [l, w] = WALL;
    let along = |n: usize, wide: f32, gap: f32| -> Vec<[f32; 3]> {
        (0..n)
            .map(|i| {
                let u = gap * (i as f32 - 0.5 * (n - 1) as f32);
                let mid = i == n / 2;
                [
                    u,
                    if mid { 1.25 * wide } else { wide },
                    if mid { 4.3 } else { 3.6 },
                ]
            })
            .collect()
    };
    let x = 0.5 * (l - THICK);
    s.gateway(
        c,
        Vec2::new(x, 0.),
        [0., TOP],
        [w, THICK],
        &along(11, 1.7, BAY[1]),
    );
    for side in [-1., 1.] {
        s.placed(
            Vec2::new(0., side * 0.5 * (w - THICK)),
            side * 0.5 * PI,
            |s| {
                let doors = along(7, 1.6, BAY[0]);
                s.gateway(c, Vec2::ZERO, [0., TOP], [l - 2. * THICK, THICK], &doors);
            },
        );
    }
    s.block(c, [-x, 0., THICK, w], 0., TOP);
    s.block(c, [-x - 1.2, 0., 0.8, 3.4], 0., TOP);
    if s.near() {
        for i in 0..11 {
            let u = BAY[1] * (i as f32 - 5.);
            let tall = if i == 5 { 3.4 } else { 2.6 };
            let at = Vec3::new(-x + 0.5 * THICK + 0.02, 0.9, u);
            s.lights(SAND, at, Vec2::X, [1., 1.], [1.7, tall + 0.3]);
            s.lights(SHADE, at + Vec3::X * 0.07, Vec2::X, [1., 1.], [1.2, tall]);
        }
    }
    // The curved cornice, highest over the middle, with a small gable on the east.
    for side in [-1., 1.] {
        s.block(c, [side * (x + 0.2), 0., THICK, w + 0.6], TOP, TOP + 0.5);
        s.block(c, [0., side * (0.5 * w - 0.7), l, THICK], TOP, TOP + 0.5);
    }
    s.taper(c, [x + 0.2, 0., 1.4, 6.], TOP + 0.5, TOP + 2., [1.4, 0.4]);
}

fn roof(s: &mut Site, c: Colour, lost: bool) {
    let [l, w] = WALL;
    let inner = [0., 0., l - 2. * THICK, w - 2. * THICK];
    s.block(c, inner, TOP - 0.5, TOP);
    for i in 0..7 {
        for j in 0..11 {
            let p = Vec2::new(BAY[0] * (i as f32 - 3.), BAY[1] * (j as f32 - 5.));
            if lost && spread(i * 13 + j * 5) < 0.08 {
                s.block(SHADE, [p.x, p.y, 2.4, 2.4], TOP, TOP + 0.1);
                continue;
            }
            if i == 3 {
                // The middle row has pitched roofs like a Bengal hut's.
                s.taper(c, [p.x, p.y, 3.5, 3.5], TOP, TOP + 1.9, [0.4, 1.6]);
            } else {
                let n = s.steps(12, 8, 5);
                let line = [
                    (1.66, TOP),
                    (1.5, TOP + 0.8),
                    (0.9, TOP + 1.5),
                    (0., TOP + 1.8),
                ];
                s.post(c, p, &line, n);
            }
        }
    }
}

/// Sixty slender pillars, carrying arches both ways.
fn pillars(s: &mut Site) {
    for i in 0..6 {
        for j in 0..10 {
            let p = Vec2::new(BAY[0] * (i as f32 - 2.5), BAY[1] * (j as f32 - 4.5));
            s.block(SAND, [p.x, p.y, 0.8, 0.8], 0.6, 1.3);
            s.block(SAND, [p.x, p.y, 0.5, 0.5], 1.3, SPRING - 0.4);
            if s.near() {
                s.block(SAND, [p.x, p.y, 0.8, 0.8], SPRING - 0.4, SPRING);
            }
            if s.full() {
                for y in [2.2, 3.] {
                    s.block(SAND, [p.x, p.y, 0.6, 0.6], y, y + 0.16);
                }
            }
            s.taper(
                OLD_BRICK,
                [p.x, p.y, 0.8, 0.8],
                SPRING,
                TOP - 0.5,
                [2.8, 2.8],
            );
        }
    }
}

/// A round tower with a cupola; stairs climb the two in front to a lookout.
fn tower(s: &mut Site, c: Colour, p: Vec2, front: bool) {
    let h = if front { 11.4 } else { 8.4 };
    let n = s.steps(24, 14, 8);
    s.post(c, p, &[(2.1, 0.), (1.8, h - 0.4)], n);
    s.post(c, p, &[(2.1, h - 0.4), (2.1, h)], n);
    if s.near() {
        for y in [2.6, 5.4] {
            s.post(c, p, &[(2.12, y), (2.06, y + 0.35)], n);
        }
    }
    s.cupola(c, p, h, 1.75, 1.5);
    if front && s.near() {
        for k in 0..4 {
            let out = radial(k, 4);
            let at = point(p + out * 1.78, h - 2.9);
            s.lights(SHADE, at, out, [1., 1.], [0.9, 1.7]);
        }
    }
}
