//! Stones on top of stones with nothing in between. Nobody used any glue.
use super::*;

const QUARTZ: Colour = [186, 158, 132];

/// A wall that goes round: `at` says where it is, `hi` how high, and it's left out where that's nothing.
fn round_wall(
    s: &mut Site,
    c: Colour,
    n: usize,
    thick: f32,
    at: impl Fn(f32) -> Vec2,
    span: impl Fn(f32) -> [f32; 2],
) {
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|i| TAU * i as f32 / n as f32);
        let [lo, hi] = span(0.5 * (a + b));
        if hi > lo + 0.1 {
            let (p, q) = (at(a), at(b));
            let along = (q - p).normalize_or_zero() * 0.18 * thick;
            s.walling(
                tone(c, [0, 7, -6][i % 3]),
                [p - along, q + along],
                thick,
                [lo, hi],
            );
        }
    }
}

/// How far `a` is from `b`, going the short way round.
fn apart(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(TAU);
    d.min(TAU - d)
}

/// Palabek: a big ring and three more, with holes to look out of. The way in's at `+z`.
pub(super) fn palabek(s: &mut Site) {
    let king = s.phase == Some("king");
    let high = |p: Vec2| LOW + 1. + 5. * ease(70., 20., p.length()) + 0.5 * slow(p, 0.06);
    ground(s, [104., 92.], [92, 82], high, |p, _, _| {
        let c = mix([150, 150, 84], [122, 138, 74], 0.5 + 0.8 * slow(p, 0.06));
        let trod = if king { ease(30., 22., p.length()) } else { 0. };
        mix(c, [186, 142, 102], trod)
    });
    let big = |a: f32| Vec2::from_angle(a) * 24. * (1. + 0.05 * (3. * a).sin());
    let n = s.steps(48, 32, 16);
    let gate = 0.25 * TAU;
    round_wall(s, QUARTZ, n, 0.9, big, |a| {
        let y = high(big(a));
        let fallen = if king {
            0.
        } else {
            1.3 * odd((a * 9.) as usize)
        };
        let open = apart(a, gate) < 0.09;
        [y - 0.8, if open { y - 0.8 } else { y + 2. - fallen }]
    });
    if s.near() {
        // You can see out, and whoever's out there can only see a little bit of you.
        for i in 0..40 {
            let a = TAU * (i as f32 + 0.5) / 40.;
            if apart(a, gate) < 0.2 {
                continue;
            }
            let (p, out) = (big(a), Vec2::from_angle(a));
            let q = p + out * 0.52;
            let y = high(p);
            if king || odd((a * 9.) as usize) < 0.4 {
                s.patch(
                    DARK,
                    Vec3::new(q.x, y, q.y),
                    out,
                    [-0.16, 0.16],
                    [0.9, 1.25],
                );
            }
        }
    }
    for (k, (c, r)) in [
        (Vec2::new(-34., -22.), 11.),
        (Vec2::new(36., -14.), 12.5),
        (Vec2::new(4., -46.), 10.),
    ]
    .into_iter()
    .enumerate()
    {
        let at = move |a: f32| c + Vec2::from_angle(a) * r * (1. + 0.06 * (2. * a).cos());
        let way = [0.6, 2.6, 1.6][k];
        round_wall(s, tone(QUARTZ, -4), s.steps(28, 20, 10), 0.8, at, |a| {
            let y = high(at(a));
            let fallen = if king {
                0.2
            } else {
                1.5 * odd((a * 7.) as usize + k)
            };
            let open = apart(a, way) < 0.16;
            [y - 0.8, if open { y - 0.8 } else { y + 1.8 - fallen }]
        });
    }
    // Twenty-nine floors. That's twenty-nine front doors, and somebody in all of them.
    for i in 0..29 {
        let p = if i < 15 {
            Vec2::from_angle(2.4 * i as f32) * 4.9 * (i as f32).sqrt()
        } else {
            let c = [
                Vec2::new(-34., -22.),
                Vec2::new(36., -14.),
                Vec2::new(4., -46.),
            ][i % 3];
            c + Vec2::from_angle(1.3 * i as f32) * 5.4
        };
        let y = high(p);
        if king {
            hut(s, p, y, if i == 0 { 3. } else { 1.9 });
        } else if s.near() {
            s.post(
                [156, 138, 112],
                p,
                &[(1.9, y - 0.3), (1.8, y + 0.22), (1.5, y + 0.24)],
                10,
            );
        }
    }
    if king {
        folk(
            s,
            &[(-2., 30.), (2., 31.), (5., 28.), (-6., 33.)],
            high(Vec2::new(0., 30.)),
        );
        for i in 0..9 {
            let p = Vec2::new(-52. + 11. * i as f32, 46. + 10. * odd(i));
            cow(s, p, 6. * odd(i + 30), high(p), i);
        }
    } else {
        folk(
            s,
            &[(4., 27.), (6., 29.), (1., 20.)],
            high(Vec2::new(4., 27.)),
        );
        for i in 0..s.steps(60, 30, 0) {
            let p = big(2.4 * i as f32) * (1.06 + 0.06 * odd(i));
            s.boulder(QUARTZ, p, high(p) - 0.1, 0.25 + 0.2 * odd(i + 9));
        }
    }
    for i in 0..26 {
        // The shea trees like it here, because somebody once put them here.
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(92., 82.) * (0.62 + 0.3 * odd(i));
        if p.y > 26. && p.x.abs() < 34. {
            continue;
        }
        bush(s, p, high(p) + 0.8, 5. + 2. * odd(i + 3), i);
    }
}

const BRIGHT: Colour = [206, 192, 172];
const IRON: Colour = [122, 72, 58];

/// Naletale's front, a yard at a time. `a` is along the wall, `y` is up it.
fn pattern(s: &mut Site, which: usize, on: &dyn Fn(f32, f32) -> Vec3, [a, b]: [f32; 2]) {
    let n = 12;
    let at = |k: f32| a + (b - a) * k / n as f32;
    for k in 0..n {
        let k = k as f32;
        match which % 4 {
            // Zigzags, and zigzags the other way up.
            0 => {
                let up = (k as usize).is_multiple_of(2);
                let (v, w) = if up { (1.2, 1.9) } else { (1.9, 1.2) };
                s.rod(IRON, on(at(k), v), on(at(k + 1.), w), 0.09);
                s.rod(IRON, on(at(k), v - 0.45), on(at(k + 1.), w - 0.45), 0.09);
            }
            // A herring's bones.
            1 => {
                for (v, d) in [(0.7, 1.), (1.1, -1.), (1.5, 1.), (1.9, -1.)] {
                    s.rod(
                        BRIGHT,
                        on(at(k + 0.5 - 0.35 * d), v - 0.16),
                        on(at(k + 0.5 + 0.35 * d), v + 0.16),
                        0.07,
                    );
                }
            }
            // A rope, lying down.
            2 => {
                for v in [1., 1.7] {
                    s.rod(
                        BRIGHT,
                        on(at(k + 0.1), v - 0.14),
                        on(at(k + 0.7), v + 0.14),
                        0.1,
                    );
                }
            }
            // A draughts board. The king's winning.
            _ => {
                for j in 0..4 {
                    if (k as usize + j).is_multiple_of(2) {
                        let v = 0.7 + 0.36 * j as f32;
                        s.rod(DARK, on(at(k + 0.25), v), on(at(k + 0.75), v), 0.15);
                    }
                }
            }
        }
    }
}

/// Naletale, on top of its hill. The best side's at `+z`, so that's the side you come up.
pub(super) fn naletale(s: &mut Site) {
    let king = s.phase == Some("king");
    let high = |p: Vec2| {
        let d = (p / Vec2::new(1.12, 1.)).length();
        LOW + 17. * ease(98., 24., d).powf(0.8) + 1.1 * slow(p, 0.05) * ease(28., 44., d)
    };
    ground(s, [112., 100.], [112, 100], high, |p, _, steep| {
        let bald = ease(-0.1, 0.35, slow(p, 0.045) + 0.5 * steep);
        mix(
            mix([156, 148, 88], [132, 132, 76], 0.5 + 0.8 * slow(p, 0.08)),
            mix(GRANITE, [152, 138, 126], 0.5 + 0.8 * slow(p, 0.1)),
            bald,
        )
    });
    let half = Vec2::new(26.5, 20.);
    let line = move |a: f32| Vec2::from_angle(a) * half;
    let doors = [0.07 * TAU, 0.72 * TAU];
    let best = 0.25 * TAU;
    let y = high(Vec2::ZERO);
    let tall = |a: f32| {
        let full = 2.5 + 0.5 * ease(1.5, 0.9, apart(a, best));
        if king || apart(a, best) < 0.95 {
            full
        } else {
            full - 1.5 * odd((a * 8.) as usize)
        }
    };
    let n = s.steps(64, 40, 20);
    round_wall(s, GRANITE, n, 1.9, line, |a| {
        let open = doors.iter().any(|&d| apart(a, d) < 0.06);
        [y - 2., if open { y - 2. } else { y + tall(a) }]
    });
    let on = move |a: f32, v: f32| {
        let (p, out) = (line(a), (Vec2::from_angle(a) / half).normalize());
        let q = p + out * 1.;
        Vec3::new(q.x, y + v, q.y)
    };
    if s.steps(1, 1, 0) > 0 {
        for k in 0..8 {
            let [a, b] = [k, k + 1].map(|k| best - 0.92 + 0.23 * k as f32);
            if s.near() {
                pattern(s, k, &on, [a, b]);
            }
            // Two red stripes, top and bottom, to keep the patterns in.
            for j in 0..4 {
                let [c, d] = [j, j + 1].map(|j| a + (b - a) * j as f32 / 4.);
                for v in [0.36, 2.34] {
                    s.rod(IRON, on(c, v), on(d, v), 0.1);
                }
            }
        }
    }
    for k in 0..6 {
        // Little towers, all the same way apart, and every one's got a stone standing on it.
        let a = best - 0.92 + 1.84 * k as f32 / 5.;
        let p = line(a);
        s.post(
            tone(GRANITE, 8),
            p,
            &[(0.85, y + 2.6), (0.75, y + 3.9), (0.6, y + 4.)],
            9,
        );
        s.taper(
            [146, 134, 124],
            [p.x, p.y, 0.36, 0.3],
            y + 3.9,
            y + 5.4,
            [0.2, 0.18],
        );
    }
    // The king's floor. It's higher than your floor.
    s.post(
        tone(GRANITE, -6),
        Vec2::new(0., -3.),
        &[(8.4, y - 1.), (8., y + 2.5)],
        20,
    );
    if king {
        hut(s, Vec2::new(0., -3.), y + 2.4, 4.);
        for (x, z) in [(-16., 2.), (14., 6.), (15., -6.)] {
            hut(s, Vec2::new(x, z), y, 2.6);
        }
        folk(s, &[(-6., 9.), (-4., 11.), (4., 11.), (7., 10.)], y);
        folk(s, &[(5., 1.)], y + 2.5);
        for i in 0..7 {
            let p = Vec2::new(-9. + 3. * i as f32, 27. + 3. * odd(i));
            folk(s, &[(p.x, p.y)], high(p));
        }
    } else {
        for i in 0..5 {
            let p = Vec2::new(-5. + 2.6 * i as f32, 27. + 2. * odd(i));
            folk(s, &[(p.x, p.y)], high(p));
        }
        for i in 0..s.steps(70, 36, 0) {
            let a = 2.4 * i as f32;
            if apart(a, best) > 1. {
                let p = line(a) * (1.1 + 0.08 * odd(i));
                s.boulder(GRANITE, p, high(p) - 0.1, 0.25 + 0.25 * odd(i + 9));
            }
        }
        s.tree(Vec2::new(-15., -6.), y - 0.2, 7.);
    }
    for i in 0..s.steps(44, 28, 12) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(100., 90.) * (0.56 + 0.36 * odd(i));
        if p.y < 24. || p.x.abs() > 44. {
            s.tree(p, high(p) - 0.3, 5. + 3. * odd(i + 20));
        }
    }
    for i in 0..s.steps(16, 12, 5) {
        let p = Vec2::from_angle(2.4 * i as f32 + 1.) * (44. + 30. * odd(i + 60));
        s.boulder([156, 142, 130], p, high(p) - 0.8, 1.4 + 1.6 * odd(i + 5));
    }
}

/// Ziwa: a hill in steps, and a house with a hole in it, and some goats in the hole. Down's at `+z`.
pub(super) fn ziwa(s: &mut Site) {
    let busy = s.phase == Some("busy");
    let (home, r) = (Vec2::new(0., 34.), 13.0_f32);
    let pit = 3.6_f32;
    let step = 2.3_f32;
    let up = |p: Vec2| 13. - 0.34 * (p.y - 40.);
    let flat = up(Vec2::new(0., 34.)) + 1.4;
    let high = |p: Vec2| {
        let v = up(p).max(1.);
        // A step's mostly flat and then it's all up.
        let k = v / step;
        let stair = step * (k.floor() + ease(0.86, 1., k.fract()));
        let hill = 30. * ease(-52., -96., p.y - 6. * (0.05 * p.x).sin());
        let on = ease(r + 3., r + 0.6, (p - home).length());
        let dug = pit * ease(4.6, 3.4, (p - home).length());
        LOW + stair * (1. - on) + flat * on + hill - dug
    };
    ground(s, [112., 104.], [150, 138], high, |p, y, steep| {
        if (p - home).length() < 4.6 {
            return [122, 96, 76];
        }
        if steep > 0.5 && p.y > -56. && (p - home).length() > r - 1. {
            return [152, 140, 126];
        }
        if y > LOW + 48. || steep > 0.9 {
            return GRANITE;
        }
        let row = (0.9 * p.y).sin() > 0.3;
        if busy && p.y > -52. {
            if row { [112, 142, 66] } else { [156, 118, 84] }
        } else {
            mix([166, 156, 92], [136, 140, 78], 0.5 + 0.8 * slow(p, 0.07))
        }
    });
    let y = LOW + flat;
    // It's got stones all the way round, so the hole can't get any bigger by itself.
    s.ring(tone(GRANITE, -4), home, [3.3, 4.6], y - pit - 0.3, y + 0.35);
    s.patch(
        DARK,
        Vec3::new(home.x, y - pit, home.y - 3.24),
        Vec2::Y,
        [-0.6, 0.6],
        [0., 1.6],
    );
    s.ring(tone(GRANITE, 4), home, [r - 0.9, r], y - 3.4, y + 0.5);
    for k in 0..4 {
        let a = 0.7 + 1.45 * k as f32;
        let p = home + Vec2::from_angle(a) * 8.6;
        if busy {
            hut(s, p, y, 2.3);
        } else {
            s.ring([166, 152, 134], p, [1.8, 2.3], y - 0.3, y + 0.5);
        }
    }
    // The way in goes under the biggest house. It's low, so you've got to bow to the goats.
    let back = home.y - r;
    s.block(
        tone(GRANITE, 6),
        [home.x, back - 2.4, 3.4, 5.4],
        y - 2.,
        y + 1.3,
    );
    s.patch(
        DARK,
        Vec3::new(home.x, y, back - 5.14),
        Vec2::NEG_Y,
        [-0.7, 0.7],
        [-0.4, 1.],
    );
    if busy {
        let goat = Beast {
            coat: [122, 86, 62],
            size: [1.1, 0.8, 0.4],
            horns: 0.25,
        };
        for (i, (x, z)) in [(-1.4, 0.6), (1.2, -0.8), (0.6, 1.6)]
            .into_iter()
            .enumerate()
        {
            beast(s, goat, home + Vec2::new(x, z), 1.6 * i as f32, y - pit);
        }
        let p = home + Vec2::new(4., r + 9.);
        beast(s, goat, p, 1.7, high(p));
        folk(s, &[(6., 34.), (-5., 40.), (4., 27.)], y);
        for i in 0..14 {
            let p = Vec2::new(-80. + 160. * odd(i), -44. + 50. * odd(i + 20));
            folk(s, &[(p.x, p.y)], high(p));
        }
        for (x, z) in [(-58., 30.), (62., 22.), (-40., -12.), (44., -20.)] {
            let p = Vec2::new(x, z);
            let v = high(p);
            s.ring(GRANITE, p, [6.2, 7.], v - 3., v + 0.6);
            hut(s, p, v, 2.6);
        }
    } else {
        folk(s, &[(5., 42.), (7., 40.), (-3., 27.)], y);
        for i in 0..s.steps(46, 30, 12) {
            let p = Vec2::new(-96. + 192. * odd(i), -48. + 130. * odd(i + 60));
            if (p - home).length() > r + 12. && (p.y < 30. || p.x.abs() > 26.) {
                s.tree(p, high(p) - 0.3, 4. + 3. * odd(i + 20));
            }
        }
    }
    for i in 0..s.steps(22, 16, 6) {
        let p = Vec2::new(-80. + 160. * odd(i + 7), -58. - 30. * odd(i + 17));
        if (p / Vec2::new(112., 104.)).length() < 0.86 {
            s.boulder(GRANITE, p, high(p) - 1.4, 2. + 1.4 * odd(i));
        }
    }
    // One right at the top, so you can say you've been.
    let p = Vec2::new(0., -98.);
    s.boulder(tone(GRANITE, 6), p, high(p) - 1.2, 5.);
}
