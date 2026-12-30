//! The Blockhouse of 1814, the oldest building in the park: four walls of rubble on a crag over
//! Harlem, built in a hurry against the British, who never came. It has had no roof since.
use super::*;

const RUBBLE: [Colour; 3] = [[148, 128, 106], [152, 118, 94], [120, 110, 98]];
/// The upper courses, which were laid later in redder stone.
const LATER: Colour = [130, 92, 76];
const CAP: Colour = [98, 94, 90];
const EARTH: Colour = [122, 112, 82];
const PORT: Colour = [36, 34, 34];
const POLE: Colour = [232, 232, 226];

/// The outside of its walls, seen from above.
const WALLS: [[f32; 2]; 5] = [
    [4.3, -2.5],
    [1.8, -6.9],
    [-7., -2.],
    [-2.1, 6.8],
    [6.8, 1.9],
];
const HIGH_M: f32 = 5.2;
const THICK_M: f32 = 1.2;

pub(super) fn blockhouse(s: &mut Site) {
    let y = GRASS;
    let ring = WALLS.map(Vec2::from);
    let mid = ring.iter().sum::<Vec2>() / ring.len() as f32;
    let inward = |p: Vec2, by: f32| p + (mid - p).normalize() * by;
    s.polygon(EARTH, &ring.map(|p| inward(p, THICK_M)), 0., y + 0.9);
    let rows = s.steps(12, 6, 1);
    let parts = s.steps(7, 4, 1);
    for i in 0..ring.len() {
        let [a, b] = [ring[i], ring[(i + 1) % ring.len()]];
        s.with_finish(Finish::Stone, |s| {
            for k in 0..rows {
                let [lo, hi] = [k, k + 1].map(|k| HIGH_M * k as f32 / rows as f32);
                // The walls lean in a little as they rise.
                let lean = 0.07 * lo;
                let [p, q] = [inward(a, lean), inward(b, lean)];
                let [r, t] = [inward(a, THICK_M), inward(b, THICK_M)];
                let foot = if k == 0 { -1.2 } else { y + lo };
                let cut = |n: usize| match n {
                    0 => 0.,
                    n if n == parts => 1.,
                    n => (n as f32 + 0.5 * (k % 2) as f32 - 0.25) / parts as f32,
                };
                for n in 0..parts {
                    let [u, v] = [cut(n), cut(n + 1)];
                    let c = if lo > 0.8 * HIGH_M {
                        LATER
                    } else {
                        RUBBLE[(k * 5 + n * 7 + i) % 3]
                    };
                    let ring = [p.lerp(q, u), p.lerp(q, v), r.lerp(t, v), r.lerp(t, u)];
                    prism(s.m.part(c), &ring, foot, y + hi, false);
                }
            }
            let [p, q] = [inward(a, 0.3), inward(b, 0.3)];
            // The stones are for looks: one plain wall stops the fly.
            let n = (a.distance(b) / 1.2).ceil() as usize;
            for k in 0..n {
                let at = inward(a, 0.6).lerp(inward(b, 0.6), (k as f32 + 0.5) / n as f32);
                s.m.collide(
                    point(at, 0.5 * (y + HIGH_M)),
                    Vec3::new(1.4, y + HIGH_M, 1.4),
                );
            }
            s.strip(
                CAP,
                [p.lerp(q, -0.04), p.lerp(q, 1.04)],
                [y + HIGH_M, y + HIGH_M + 0.2],
                1.1,
            );
        });
        let out = (0.5 * (a + b) - mid).normalize();
        let square = (b - a).perp().normalize();
        let square = if square.dot(out) < 0. {
            -square
        } else {
            square
        };
        let wall = Wall::new((0.5 * (a + b)).into(), square.into(), s.lod);
        for u in [-0.28, 0.28].map(|u| u * a.distance(b)) {
            wall.pane(
                s.m.part(PORT),
                Opening::new(u, 0.7, y + 2.1, y + 2.75, Head::Flat),
                0.02,
            );
        }
        if i == 3 {
            // The way in, up a few steps.
            wall.pane(
                s.m.part(PORT),
                Opening::new(0., 1.1, y + 0.9, y + 3.1, Head::Flat),
                0.03,
            );
            for k in 0..4 {
                let at = 0.5 * (a + b) + square * (1.5 - 0.35 * k as f32);
                let along = (b - a).normalize() * 0.9;
                s.strip(
                    CAP,
                    [at - along, at + along],
                    [-1., y + 0.22 * (k + 1) as f32],
                    0.4,
                );
            }
        }
    }
    let foot = point(mid, y + 0.9);
    s.beam(POLE, foot, foot + 17. * Vec3::Y, 0.11);
    s.roundel(
        [206, 172, 84],
        mid.into(),
        &[(0.18, y + 17.9), (0., y + 18.2)],
    );
    // Stars and stripes.
    let high = y + 15.6;
    for k in 0..7 {
        let c = if k % 2 == 0 {
            [178, 44, 52]
        } else {
            [236, 234, 226]
        };
        s.block(
            c,
            [mid.x + 1.6, mid.y, 3., 0.04],
            high + 0.26 * k as f32,
            high + 0.26 * (k + 1) as f32,
        );
    }
    s.block(
        [46, 60, 112],
        [mid.x + 0.7, mid.y, 1.25, 0.07],
        high + 0.78,
        high + 1.83,
    );
}
