//! Two ways of going to work downwards: one under a hill, and one, which is worse, under the sea.
use super::*;

/// A wheel up in the air with a rope over it, facing along x.
fn wheel(s: &mut Site, c: Colour, hub: Vec3, r: f32) {
    let n = s.steps(18, 12, 8);
    let rim = |k: usize| {
        let a = TAU * k as f32 / n as f32;
        hub + r * Vec3::new(a.cos(), a.sin(), 0.)
    };
    for k in 0..n {
        s.beam(c, rim(k), rim(k + 1), 0.09);
        if k % 3 == 0 && s.near() {
            s.rod(c, hub, rim(k), 0.04);
        }
    }
    s.beam(DARK, hub - Vec3::Z * 0.5, hub + Vec3::Z * 0.5, 0.14);
}

/// Big Pit, at Blaenavon. It isn't the biggest, it's only the widest at the top, but they'd painted the sign.
pub(super) fn big_pit(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    s.block([96, 90, 84], [0., 0., 84., 56.], 0., y);
    let old = phase == "new";
    let steel: Colour = if old { OAK } else { [52, 58, 64] };
    let top = if old { 13. } else { 18. };
    // The frame with the wheels on. One cage goes up when the other one goes down, and they wave.
    for z in [-2.4, 2.4] {
        for x in [-2.2, 2.2] {
            s.beam(
                steel,
                Vec3::new(1.3 * x, 0.2, 1.1 * z),
                Vec3::new(0.7 * x, top, 0.8 * z),
                0.22,
            );
        }
        s.beam(
            steel,
            Vec3::new(13., 0.2, 1.4 * z),
            Vec3::new(0.6, top - 0.6, 0.8 * z),
            0.24,
        );
        for k in 0..4 {
            let h = 0.24 * k as f32 * top + 0.6;
            let w = |h: f32| 2.86 - 1.32 * h / top;
            s.rod(
                steel,
                Vec3::new(-w(h), h, z),
                Vec3::new(w(h + 0.22 * top), h + 0.22 * top, z),
                0.09,
            );
            s.rod(
                steel,
                Vec3::new(w(h), h, z),
                Vec3::new(-w(h + 0.22 * top), h + 0.22 * top, z),
                0.09,
            );
        }
    }
    s.block(steel, [0., 0., 5., 5.6], top - 0.2, top + 0.2);
    for z in [-1.1, 1.1] {
        let hub = Vec3::new(0., top + 1.9, z);
        wheel(s, steel, hub, 1.7);
        s.rod(
            DARK,
            hub + Vec3::new(-1.7, 0., 0.),
            Vec3::new(-1.7, 1., z),
            0.03,
        );
        s.rod(
            DARK,
            hub + Vec3::new(1., 1.3, 0.),
            Vec3::new(27., 5., z),
            0.03,
        );
    }
    // The house the rope comes from, and the shed where the coal gets out.
    shed(s, WET, [31., 0., 13., 9.], y, [1., 6.4], 3.);
    let tin: Colour = if old { OAK } else { [122, 62, 50] };
    s.block(tin, [-9., 0., 12., 13.], 0., 6.4);
    s.ridged(tone(tin, -12), [-9., 0., 12.6, 13.8], 6.4, 2.6);
    s.light(
        DARK,
        Vec3::new(-15.02, y, 0.),
        Vec2::NEG_X,
        [3., 3.6],
        false,
    );
    s.post(
        [146, 78, 62],
        Vec2::new(36., 12.),
        &[(1.7, 0.), (1.1, 21.), (1.3, 21.4), (1.3, 22.)],
        s.steps(16, 11, 7),
    );
    // Trams, on a little railway that goes round in a loop, so it never has to say it's arrived.
    let n = s.steps(28, 18, 10);
    let at = |k: usize| {
        Vec2::from_angle(TAU * k as f32 / n as f32) * Vec2::new(15., 10.) + Vec2::new(-24., 0.)
    };
    for k in 0..n {
        s.walling(DARK, [at(k), at(k + 1)], 0.7, [0.3, y + 0.12]);
    }
    if s.near() {
        for k in [3, 5, 7, 9, 18] {
            let [a, b] = [at(k), at(k + 1)];
            let v = (b - a).normalize();
            s.placed(0.5 * (a + b), -v.y.atan2(v.x), |s| {
                s.block([112, 72, 52], [0., 0., 1.9, 1.2], y + 0.4, y + 1.4);
                s.block([42, 42, 44], [0., 0., 1.6, 0.9], y + 1.3, y + 1.6);
            });
        }
    }
    if phase != "new" {
        // The baths, up the bank. Before this you went home black and got into a tin tub in the kitchen, in turns.
        let white: Colour = [226, 220, 206];
        s.block(white, [14., -21., 34., 11.], 0., 5.2);
        s.block(white, [30., -21., 6., 7.], 5., 9.6);
        s.block(tone(white, -12), [14., -21., 34.6, 11.6], 5., 5.4);
        for i in 0..9 {
            s.light(
                [136, 170, 182],
                Vec3::new(0.6 + 3.3 * i as f32, 2.2, -15.46),
                Vec2::Y,
                [2.4, 1.9],
                false,
            );
        }
        s.light(
            [72, 112, 92],
            Vec3::new(30., y, -15.46),
            Vec2::Y,
            [1.8, 2.8],
            false,
        );
    }
    if phase == "now" {
        // They have to hand in their watches. The lamp's on their hat, so they shine it in your eyes to say hello.
        folk(
            s,
            &[
                (-3., 7.),
                (-1.6, 7.6),
                (0.2, 7.2),
                (1.6, 8.),
                (3., 7.4),
                (22., -13.),
                (24., -13.6),
            ],
            y,
        );
        if s.near() {
            for (x, z) in [(-3., 7.), (-1.6, 7.6), (0.2, 7.2), (1.6, 8.), (3., 7.4)] {
                s.boulder([238, 238, 230], Vec2::new(x, z), y + 1.76, 0.17);
            }
        }
    } else {
        folk(
            s,
            &[
                (-18., 13.),
                (-16., 14.),
                (-30., 12.),
                (-4., 9.),
                (8., 10.),
                (22., 9.),
            ],
            y,
        );
        smoke(s, Vec2::new(36., 12.), 22.4, 1.7);
        // A horse, who's got a name, and a day off a year.
        s.block([92, 70, 54], [-33., 14., 1.8, 0.6], y + 0.8, y + 1.5);
        s.block([92, 70, 54], [-34.1, 14., 0.5, 0.34], y + 1.3, y + 2.);
        for dx in [-0.7, 0.7] {
            s.block([72, 54, 42], [-33. + dx, 14., 0.2, 0.5], y - 0.1, y + 0.9);
        }
    }
    // What they'd brought up and didn't want. It's got grass on it now and it thinks it's a hill.
    let c = if phase == "now" {
        [118, 132, 82]
    } else {
        [74, 70, 70]
    };
    s.post(
        c,
        Vec2::new(-26., -21.),
        &[(13., 0.), (8.4, 3.6), (2.4, 7.), (0., 7.4)],
        s.steps(18, 12, 8),
    );
    for i in 0..5 {
        sheep(s, Vec2::new(-39. + 4. * i as f32, 24. - 1.6 * odd(i)), i);
    }
}

/// The Crowns, at Botallack: two engine houses halfway down a cliff, as if they'd slipped, and stayed out of pride.
pub(super) fn crowns(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [96., 80.];
    // -x is the sea, and there's no more land that way until Newfoundland.
    let high = |p: Vec2| {
        let edge = -34. + 13. * (0.07 * p.y + 0.6).sin() + 7. * (0.19 * p.y).sin();
        let d = p.x - edge;
        let steps = 64. * ease(0., 92., d) + 5. * wobble(p, 0.13, 0.16) * ease(4., 24., d);
        let raw = -5. + 11. * ease(-3., 5., d) + steps.max(0.);
        // Somebody had flattened two bits, just big enough, and you wouldn't want to step back to look.
        let flat = |at: Vec2, y: f32, raw: f32| raw + (y - raw) * ease(13.5, 8.6, p.distance(at));
        flat(UPPER, 27., flat(LOWER, 11., raw))
    };
    const LOWER: Vec2 = Vec2::new(-24., 15.);
    const UPPER: Vec2 = Vec2::new(4., -15.);
    s.land(
        half.into(),
        [s.steps(120, 74, 40), s.steps(100, 62, 34)],
        high,
        |p, steep| {
            let y = high(p);
            if y < 0.7 {
                let near = (0..6).any(|k| high(p + 6. * Vec2::from_angle(1.05 * k as f32)) > 1.);
                return Some(if near {
                    [206, 222, 222]
                } else {
                    [62, 104, 122]
                });
            }
            let rock = tone([112, 104, 98], (26. * wobble(p, 0.31, 0.22)) as i32);
            Some(mix(
                rock,
                [122, 138, 76],
                (1.3 - 1.1 * steep) * ease(16., 34., y),
            ))
        },
    );
    s.block([62, 104, 122], [-68., 0., 56., 160.], -3., 0.66);
    let work = phase == "working" || phase == "royal";
    let house = |s: &mut Site, p: Vec2, y: f32, turn: f32| {
        s.placed(p, turn, |s| {
            let c: Colour = [152, 138, 124];
            // One wall's twice as thick, to hold up the beam. That's the only reason there's anything here to look at.
            let hi = y + 11.;
            s.block(
                c,
                [0., 0., 1., 6.6],
                y - 5.,
                hi - if work { 0. } else { 2. },
            );
            s.block(
                c,
                [7., 0., 0.9, 6.6],
                y - 5.,
                hi - if work { 0. } else { 1. },
            );
            for z in [-2.95, 2.95] {
                s.walling(
                    c,
                    [Vec2::new(0., z), Vec2::new(7., z)],
                    0.8,
                    [y - 5., hi - if work { 0. } else { 1.6 }],
                );
                for [x, h] in [[2.4, 1.2], [2.4, 6.2], [5., 6.2]] {
                    s.light(
                        DARK,
                        Vec3::new(x, y + h, 1.15 * z),
                        Vec2::Y * z.signum(),
                        [1., 2.2],
                        true,
                    );
                }
            }
            for h in [1., 5.] {
                s.light(DARK, Vec3::new(7.47, y + h, 0.), Vec2::X, [1.4, 2.6], true);
            }
            for x in [-1., 1.] {
                s.gable(
                    c,
                    [3.5 + 3.5 * x, 0., 0.8, 6.6],
                    hi - if work { 0. } else { 1. },
                    2.4,
                );
            }
            s.post(
                c,
                Vec2::new(6.4, 4.4),
                &[(1.5, y - 5.), (1.2, y + 8.)],
                s.steps(14, 10, 7),
            );
            s.post(
                [146, 88, 68],
                Vec2::new(6.4, 4.4),
                &[
                    (1.1, y + 8.),
                    (0.95, y + 13.),
                    (1.15, y + 13.2),
                    (1.15, y + 13.8),
                ],
                s.steps(14, 10, 7),
            );
            if work {
                s.ridged(SLATE, [3.5, 0., 8.2, 7.4], hi, 2.6);
                s.beam(
                    [52, 56, 60],
                    Vec3::new(-4.4, hi - 2.2, 0.),
                    Vec3::new(2., hi - 1.2, 0.),
                    0.42,
                );
                s.rod(
                    OAK,
                    Vec3::new(-4.2, hi - 2.4, 0.),
                    Vec3::new(-4.2, y - 1., 0.),
                    0.14,
                );
            }
        });
        if work {
            smoke(s, p + Vec2::new(6.4, 4.4), y + 14.4, 1.5);
        }
    };
    house(s, LOWER - Vec2::X * 2., 11., 0.);
    house(s, UPPER - Vec2::X * 2., 27., 0.);
    if work {
        // A wooden railway, straight down a hole, out under the sea. You could hear the stones rolling about overhead.
        let at = |t: f32| Vec3::new(-33. + 88. * t, 13. + 46. * t, 24. - 2. * t);
        for k in 0..12 {
            let [a, b] = [k, k + 1].map(|k| at(k as f32 / 12.));
            for z in [-0.7, 0.7] {
                s.beam(OAK, a + Vec3::Z * z, b + Vec3::Z * z, 0.14);
                s.rod(
                    OAK,
                    a + Vec3::Z * z,
                    Vec3::new(a.x, high(Vec2::new(a.x, a.z)).min(a.y - 0.5) - 1., a.z + z),
                    0.12,
                );
            }
            s.beam(OAK, a - Vec3::Z * 0.9, a + Vec3::Z * 0.9, 0.09);
        }
        let p = at(0.42);
        s.placed(Vec2::new(p.x, p.z), 0., |s| {
            s.block([132, 96, 66], [0., 0., 2.8, 1.3], p.y + 0.3, p.y + 1.5);
        });
        if phase == "royal" {
            // The princess had a white flannel cloak on and a straw hat. She'd got the best seat, which was a box.
            folk(s, &[(p.x, p.z)], p.y + 0.9);
            if s.near() {
                s.figure([236, 232, 222], Vec2::new(p.x + 0.8, p.z), p.y + 0.9, 1.5);
            }
            for i in 0..8 {
                let q = Vec2::new(44. + 2. * i as f32, 17. - 2. * odd(i));
                folk(s, &[q.into()], high(q));
            }
        }
    }
    let q = Vec2::new(58., -6.);
    folk(s, &[q.into(), (59.6, -5.)], high(q));
}
