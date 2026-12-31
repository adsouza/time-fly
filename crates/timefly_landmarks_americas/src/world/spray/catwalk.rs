//! The walk to the Devil's Throat. `-x` is where the river stops being a river. `y` is measured from the
//! water.
use super::*;

const STEEL: Colour = [150, 156, 158];
const CEMENT: Colour = [176, 170, 158];
const LONG: f32 = 96.;

pub(super) fn walk(s: &mut Site) {
    let phase = s.phase.unwrap_or("steel");
    match phase {
        "concrete" => {
            legs(s, 6., 1.9, |_| true);
            s.block(CEMENT, [0., 0., LONG, 1.8], 1.7, 2.1);
            s.block(CEMENT, [-44., 0., 9., 9.], 1.7, 2.1);
            rails(s, &path(1.8, [9., 9.], -44.), 2.1, [196, 188, 172]);
            folk(s, &[(-45., 2.), (-42., -2.), (-20., 0.3), (12., -0.3)], 2.1);
        }
        "swept" => {
            legs(s, 6., 1.4, |i| i % 5 != 3);
            for x in [-30., 6., 30.] {
                s.block(CEMENT, [x, 0.4, 5.6, 1.8], 1.3, 1.7);
            }
            // One piece got as far as a tree and then stopped.
            s.placed(Vec2::new(-8., 11.), 0.7, |s| {
                s.block(CEMENT, [0., 0., 7., 1.8], -0.3, 0.7);
            });
            for (x, z, turn) in [(16., -8., 0.4), (-24., 9., 2.), (-38., -7., 1.1)] {
                s.placed(Vec2::new(x, z), turn, |s| {
                    s.beam(
                        [124, 98, 76],
                        Vec3::new(-5., 0.2, 0.),
                        Vec3::new(5., 0.4, 0.),
                        0.4,
                    );
                    s.boulder(LEAF, Vec2::new(5.4, 0.), 0.4, 1.3);
                });
            }
            boat(s, Vec2::new(26., 12.), 0.3);
            boat(s, Vec2::new(38., 9.), -0.2);
        }
        _ => {
            legs(s, 8., 1.9, |_| true);
            s.block(STEEL, [2., 0., LONG, 2.4], 1.7, 1.95);
            s.block(STEEL, [-41., 0., 16., 24.], 1.7, 1.95);
            for z in [-9., 9.] {
                for x in [-47., -36.] {
                    s.post(CEMENT, Vec2::new(x, z), &[(0.7, -4.), (0.6, 1.8)], 7);
                }
            }
            rails(s, &path(2.4, [16., 24.], -41.), 1.95, [92, 104, 96]);
            folk(
                s,
                &[
                    (-47.6, 3.),
                    (-47.4, 0.),
                    (-47., -6.),
                    (-46.8, 8.),
                    (-41., 4.),
                    (-38., -7.),
                    (-26., 0.5),
                    (-12., -0.5),
                    (-10., 0.5),
                    (8., 0.),
                    (30., 0.5),
                ],
                1.95,
            );
            // The rail's wet, and there's a butterfly on it. There always is.
            if s.near() {
                for (z, c) in [(5., [226, 148, 52]), (-2.4, [88, 148, 206])] {
                    for q in [-0.14, 0.14] {
                        s.block(c, [-48.8, z + q, 0.05, 0.22], 3.05, 3.3);
                    }
                }
            }
        }
    }
    // Rocks in the water, with a bit of green on that's holding on as hard as it can.
    for i in 0..9 {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let p = Vec2::new(-34. + 9.4 * i as f32, side * (15. + 7. * odd(i)));
        let r = 1.6 + 2. * odd(i + 5);
        s.boulder([82, 66, 58], p, -0.2, r);
        s.boulder(LEAF, p + Vec2::splat(0.2), 0.4 * r, 0.7 * r);
    }
}

/// Both edges of the walk and round the balcony at its end, as one line.
fn path(wide: f32, [l, w]: [f32; 2], at: f32) -> Vec<Vec2> {
    let [a, b, far] = [at + 0.5 * l, at - 0.5 * l, 0.5 * LONG];
    [
        (far, -0.5 * wide),
        (a, -0.5 * wide),
        (a, -0.5 * w),
        (b, -0.5 * w),
        (b, 0.5 * w),
        (a, 0.5 * w),
        (a, 0.5 * wide),
        (far, 0.5 * wide),
    ]
    .map(|(x, z)| Vec2::new(x, z))
    .to_vec()
}

fn legs(s: &mut Site, gap: f32, top: f32, there: impl Fn(usize) -> bool) {
    let n = (LONG / gap) as usize;
    for i in 0..=n {
        if there(i) {
            let x = -0.5 * LONG + gap * i as f32;
            s.block(CEMENT, [x, 0., 0.7, 1.3], -4., top);
        }
    }
}

fn rails(s: &mut Site, line: &[Vec2], y: f32, c: Colour) {
    for w in line.windows(2) {
        for h in if s.near() { vec![0.55, 1.1] } else { vec![1.1] } {
            s.rod(c, point(w[0], y + h), point(w[1], y + h), 0.05);
        }
        let n = (w[0].distance(w[1]) / if s.near() { 2. } else { 6. }).ceil() as usize;
        for i in 0..n {
            let p = w[0].lerp(w[1], i as f32 / n as f32);
            s.rod(c, point(p, y - 0.1), point(p, y + 1.1), 0.05);
        }
    }
}

/// A rowing boat full of people who've been told not to stand up.
fn boat(s: &mut Site, p: Vec2, turn: f32) {
    s.placed(p, turn, |s| {
        let hull = [
            (-3., 0.),
            (-2.2, 0.9),
            (2.2, 0.9),
            (3.2, 0.),
            (2.2, -0.9),
            (-2.2, -0.9),
        ]
        .map(|(x, z)| Vec2::new(x, z));
        s.polygon([178, 62, 50], &hull, -0.3, 0.6);
        let inside = hull.map(|p| 0.8 * p);
        s.polygon([212, 186, 142], &inside, 0.5, 0.64);
        folk(s, &[(-1.4, 0.), (0., 0.3), (1.3, -0.2)], 0.4);
    });
}
