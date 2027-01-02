//! Two bare hills where people looked for the oldest people. At Hadar, in 1974, a bone of an arm stuck
//! out of a slope: Lucy, 3.2 million years old. At Kibish, on the Omo, a skull of our own kind came out
//! of the banded cliffs: 233,000 years old, as far as anyone can tell.
//!
//! `+x` is east, `+z` south.
use super::*;
use crate::sculpt::surface;

/// One hill's height, its bands' colours, and how it is cut by gullies.
struct Hill {
    half: Vec2,
    top: f32,
    seed: f32,
    bands: [Colour; 5],
    each: f32,
}

const HADAR: Hill = Hill {
    half: Vec2::new(66., 56.),
    top: 21.,
    seed: 0.4,
    bands: [
        [172, 142, 108],
        [150, 118, 90],
        [186, 160, 124],
        [138, 112, 92],
        [196, 174, 140],
    ],
    each: 2.6,
};
const KIBISH: Hill = Hill {
    half: Vec2::new(70., 58.),
    top: 26.,
    seed: 2.1,
    bands: [
        [188, 164, 122],
        [158, 128, 92],
        [212, 196, 164],
        [172, 144, 100],
        [130, 108, 84],
    ],
    each: 3.4,
};

impl Hill {
    fn height(&self, p: Vec2) -> f32 {
        let q = p / self.half;
        let turn = q.y.atan2(q.x);
        let far = q.length() * (1. + 0.1 * (3. * turn + self.seed).sin());
        // Gullies run down every side, deeper toward the foot.
        let cut = (11. * turn + 1.4 * (9. * far + self.seed).sin())
            .sin()
            .abs();
        let fall = (1. - far).clamp(0., 1.);
        let body = (fall / 0.62).min(1.);
        let shape = body * body * (3. - 2. * body);
        self.top * shape * (1. - 0.42 * (1. - cut) * (1.1 - shape)) - 0.5
    }

    fn draw(&self, s: &mut Site) {
        let cell = [2.6, 4.2, 9.][s.steps(0, 1, 2)];
        let solid = |p: Vec3| {
            // The harder beds stick out a little.
            let ledge = 0.5 * (std::f32::consts::TAU * p.y / self.each).sin();
            0.62 * (p.y - self.height(p.xz() * (1. - 0.004 * ledge)))
        };
        let (lo, hi) = (point(-self.half, -2.), point(self.half, self.top + 3.));
        let skin = surface(solid, lo, hi, cell);
        for tone in skin.by_openness(solid, 2.6) {
            for t in tone {
                let y = (t[0].y + t[1].y + t[2].y) / 3.;
                let k = (y.max(0.) / self.each) as usize % 5;
                s.m.part(self.bands[k]).add(&t, &[[0, 1, 2]]);
            }
        }
        s.solid_rock(self.half, self.top + 2., 6., solid);
        for i in 0..s.steps(40, 22, 8) {
            let p = Vec2::from_angle(2.4 * i as f32) * self.half * (0.5 + 0.45 * spread(i * 3));
            s.boulder(
                [122, 104, 88],
                p,
                self.height(p) - 0.2,
                0.5 + 0.8 * spread(i),
            );
        }
    }
}

pub(super) fn hadar(s: &mut Site) {
    HADAR.draw(s);
    let at = Vec2::new(14., 34.);
    let lo = HADAR.height(at);
    match s.phase {
        // The slope swept and sieved, stake by stake.
        Some("dig") => {
            grid(s, at, |p| HADAR.height(p));
            for k in 0..3 {
                let p = at + Vec2::new(-9. - 2.6 * k as f32, 7.);
                sieve(s, p, HADAR.height(p));
            }
            for k in 0..4 {
                let p = Vec2::new(-34. + 7. * k as f32, 51.);
                tent(
                    s,
                    [p.x, p.y, 4.4, 3.4],
                    (HADAR.height(p) - 0.1).max(0.),
                    [92, 104, 74],
                );
            }
        }
        // A plain stone says where.
        _ => {
            s.taper(PALE, [at.x, at.y, 1.5, 1.1], lo - 0.6, lo + 1., [1.1, 0.8]);
            s.block(GREY, [at.x, at.y + 0.46, 0.7, 0.1], lo + 0.3, lo + 0.8);
        }
    }
}

pub(super) fn kibish(s: &mut Site) {
    KIBISH.draw(s);
    let at = Vec2::new(-10., 36.);
    if s.phase == Some("dig") {
        grid(s, at, |p| KIBISH.height(p));
        for k in 0..2 {
            let p = at + Vec2::new(9. + 3. * k as f32, 6.);
            sieve(s, p, KIBISH.height(p));
        }
        for k in 0..5 {
            let p = Vec2::new(8. + 7. * k as f32, 51. - 1.4 * k as f32);
            tent(
                s,
                [p.x, p.y, 4.4, 3.4],
                (KIBISH.height(p) - 0.1).max(0.),
                [206, 196, 164],
            );
        }
    } else {
        cairn(s, at, KIBISH.height(at));
    }
}

fn cairn(s: &mut Site, p: Vec2, lo: f32) {
    for k in 0..s.steps(14, 9, 5) {
        let q = p + radial(k * 2, 7) * (0.7 - 0.045 * k as f32);
        s.boulder(GREY, q, lo - 0.1 + 0.09 * k as f32, 0.42);
    }
}

/// Stakes and string over a slope, and little flags where a bone lay.
fn grid(s: &mut Site, at: Vec2, height: impl Fn(Vec2) -> f32) {
    let n = 5;
    let on = |i: usize, k: usize| {
        let p = at + Vec2::new(i as f32 - 2., k as f32 - 2.) * 2.4;
        point(p, height(p))
    };
    for i in 0..n {
        for k in 0..n {
            let a = on(i, k);
            s.rod(PALE, a - Vec3::Y * 0.3, a + Vec3::Y * 0.9, 0.05);
            if s.near() {
                for (u, v) in [(i + 1, k), (i, k + 1)] {
                    if u < n && v < n {
                        s.rod(PALE, a + Vec3::Y * 0.8, on(u, v) + Vec3::Y * 0.8, 0.02);
                    }
                }
            }
        }
    }
    for k in 0..s.steps(12, 6, 0) {
        let p = at + Vec2::new(9. * (spread(k * 3) - 0.5), 9. * (spread(k * 5) - 0.5));
        let lo = height(p);
        s.rod(GREY, point(p, lo), point(p, lo + 0.7), 0.025);
        s.m.flags.push(timefly_landmarks_kit::flags::Flag::new(
            point(p, lo + 0.7),
            0.3,
            0.2,
            0.03,
            timefly_landmarks_kit::flags::Pattern::Solid([214, 62, 48]),
        ));
    }
}

/// A sieve that hangs from three poles over a heap of dust.
fn sieve(s: &mut Site, p: Vec2, lo: f32) {
    for k in 0..3 {
        s.rod(
            WOOD,
            point(p + radial(k, 3) * 1.1, lo - 0.2),
            point(p, lo + 2.3),
            0.06,
        );
    }
    s.block(WOOD, [p.x, p.y, 1.1, 0.8], lo + 0.95, lo + 1.12);
    s.post(
        PALE,
        p,
        &[(0.8, lo - 0.2), (0., lo + 0.6)],
        s.steps(8, 6, 4),
    );
}
