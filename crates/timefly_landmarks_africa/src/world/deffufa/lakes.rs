//! Water in places where you wouldn't think there'd be any. One of them's stopped.
use super::*;

/// Zakouma. There were four thousand elephants, and then there weren't, and now there's more again, and some of them are very small.
pub(super) fn zakouma(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [132., 118.];
    let pond = |p: Vec2| (p / Vec2::new(70., 34.)).length() + 0.07 * (3. * p.y.atan2(p.x)).sin();
    let high = |p: Vec2| {
        LOW + 1.4 * ease(1., 1.3, pond(p)) + 0.2 * slow(p, 0.05) * ease(1.2, 1.6, pond(p))
    };
    ground(s, half, [110, 98], high, |p, y, _| {
        if y < LOW + 0.14 {
            return [112, 132, 112];
        }
        let straw = mix([202, 182, 106], [176, 162, 88], 0.5 + 0.8 * slow(p, 0.05));
        mix([122, 158, 76], straw, ease(1.15, 1.8, pond(p)))
    });
    let n = match phase {
        "herd" => 42,
        "few" => 13,
        _ => 26,
    };
    for i in 0..n {
        let p = Vec2::new(
            -52. + 11. * (i % 10) as f32 + 5. * odd(i),
            -54. - 9. * (i / 10) as f32 + 4. * odd(i + 50),
        );
        let k = match (phase, i % 4) {
            ("now", 1 | 2) => 0.42,
            ("herd", 2) => 0.5,
            _ => 0.9 + 0.15 * odd(i + 9),
        };
        elephant(s, p, 0.3 * (odd(i) - 0.5), high(p), k);
    }
    for i in 0..6 {
        let p = Vec2::new(70. + 7. * i as f32, 40. + 8. * odd(i));
        giraffe(s, p, PI + odd(i), high(p));
    }
    for i in 0..4 {
        let p = Vec2::new(-30. + 12. * i as f32, 8. * odd(i));
        hippo(s, p, TAU * odd(i), LOW);
    }
    for i in 0..18 {
        // A tiang. It's an antelope that's been colouring in its knees.
        let p = Vec2::new(-92. + 42. * odd(i), 44. + 30. * odd(i + 20));
        let b = Beast {
            coat: [136, 76, 56],
            size: [1.8, 1.25, 0.56],
            horns: 0.5,
        };
        beast(s, b, p, 5. + odd(i), high(p));
    }
    for i in 0..s.steps(120, 50, 0) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(64., 31.) * odd(i).sqrt();
        bird(
            s,
            [[240, 236, 228], [92, 90, 96], [236, 206, 196]][i % 3],
            p,
            6. * odd(i + 5),
            LOW - 0.1,
            [0.9, 0.5][i % 2],
        );
    }
    if phase != "herd" {
        for i in 0..3 {
            let p = Vec2::new(36. + 12. * i as f32, 78.);
            hut(s, p, high(p) - 0.1, 3.);
        }
        folk(
            s,
            &[(34., 70.), (38., 69.), (46., 71.), (50., 70.), (58., 72.)],
            high(Vec2::new(46., 70.)),
        );
    }
    let top = Vec2::new(-20., -92.);
    thorn(s, top, high(top), 10.);
    for i in 0..s.steps(44, 44, 22) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(114., 101.) * (0.8 + 0.18 * odd(i));
        if p.y < 50. || p.x.abs() > 66. {
            thorn(s, p, high(p), 5. + 3. * odd(i));
        }
    }
}

/// The islands at Bol. They're sand hills, only somebody's poured a lake in. And the cows can swim. Look at their horns. They're armbands.
pub(super) fn bol(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 132.];
    let isles: [(f32, f32, f32, f32); 4] = [
        (-112., -26., 25., 92.),
        (-22., -30., 28., 78.),
        (74., 12., 30., 90.),
        (136., -60., 20., 58.),
    ];
    let isle = |p: Vec2| {
        isles
            .iter()
            .map(|&(x, z, l, w)| {
                ((p - Vec2::new(x + 7. * (0.04 * p.y).sin(), z)) / Vec2::new(l, w)).length()
            })
            .fold(f32::MAX, f32::min)
    };
    let field = |p: Vec2| {
        if now {
            ease(20., 16., (p.x - 27.).abs()) * ease(52., 48., (p.y + 30.).abs())
        } else {
            0.
        }
    };
    let high = |p: Vec2| LOW + (4. * ease(1.02, 0.5, isle(p))).max(0.5 * field(p));
    ground(s, half, [126, 112], high, |p, y, _| {
        if field(p) > 0.5 && isle(p) > 1. {
            let strip = (0.5 * (p.y + 80.)).rem_euclid(6.) < 3.;
            return if strip {
                [122, 166, 72]
            } else {
                [156, 176, 88]
            };
        }
        if y < LOW + 0.14 {
            return mix([62, 92, 86], [82, 112, 98], 0.5 + 0.8 * slow(p, 0.04));
        }
        mix([92, 142, 66], sand(p), ease(0.3, 1.2, y - LOW))
    });
    for i in 0..s.steps(150, 80, 30) {
        // Papyrus. It's what paper was before it was paper.
        let (x, z, l, w) = isles[i % 4];
        let q = Vec2::from_angle(2.4 * i as f32) * Vec2::new(l, w) * 1.08;
        let p = Vec2::new(x + 7. * (0.04 * (z + q.y)).sin(), z) + q;
        if p.x.abs() > 144. || p.y.abs() > 124. || isle(p) < 1. || field(p) > 0.1 {
            continue;
        }
        s.post(
            [102, 152, 72],
            p,
            &[
                (0.2, LOW - 0.4),
                (0.14, LOW + 2.2),
                (1., LOW + 3.),
                (0., LOW + 3.3),
            ],
            6,
        );
    }
    for i in 0..9 {
        let p = Vec2::new(-82. + 5. * i as f32, 20. + 7. * odd(i));
        kuri(s, p, 0.1 + 0.2 * odd(i), LOW - 0.9, i);
    }
    for i in 0..14 {
        let p = Vec2::new(-30. + 22. * odd(i), -60. + 84. * odd(i + 30));
        kuri(s, p, TAU * odd(i), high(p), i);
    }
    for i in 0..if now { 22 } else { 9 } {
        let p = Vec2::new(66. + 18. * odd(i), -48. + 5.4 * i as f32);
        hut(s, p, high(p) - 0.1, 2.5);
    }
    for i in 0..if now { 30 } else { 16 } {
        let p = Vec2::new(54. + 34. * odd(i), -40. + 100. * odd(i + 60));
        folk(s, &[(p.x, p.y)], high(p));
    }
    for i in 0..7 {
        let p = Vec2::new(-62. + 15. * i as f32, 74. + 30. * odd(i));
        if isle(p) > 1.12 {
            if now {
                canoe(s, p, odd(i), LOW + 0.05)
            } else {
                reed_boat(s, p, odd(i))
            }
        }
    }
    for (x, z, h) in [(-112., -40., 9.), (72., 40., 7.), (-20., -74., 6.)] {
        let p = Vec2::new(x, z);
        thorn(s, p, high(p), h);
    }
}

/// A Kuri cow. The horns are full of nothing. That's the clever bit.
fn kuri(s: &mut Site, p: Vec2, turn: f32, lo: f32, i: usize) {
    cow(s, p, turn, lo, 3 * i);
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        for z in [-1., 1.] {
            s.post(
                [226, 216, 196],
                Vec2::new(1.3, 0.34 * z),
                &[
                    (0.1, lo + 1.5),
                    (0.24, lo + 1.8),
                    (0.2, lo + 2.2),
                    (0., lo + 2.5),
                ],
                6,
            );
        }
    });
}

/// A boat made of papyrus. It gets soggy, and then you make another one.
fn reed_boat(s: &mut Site, p: Vec2, turn: f32) {
    s.placed(p, turn, |s| {
        let c: Colour = [186, 172, 102];
        for z in [-0.4, 0., 0.4] {
            s.rod(
                c,
                Vec3::new(-2.6, LOW + 0.1, z),
                Vec3::new(2., LOW + 0.1, z),
                0.3,
            );
        }
        s.rod(
            c,
            Vec3::new(1.9, LOW + 0.1, 0.),
            Vec3::new(3.6, LOW + 1.5, 0.),
            0.26,
        );
        s.figure([62, 92, 142], Vec2::new(-1., 0.), LOW + 0.3, 1.7);
    });
}

/// Wadi Howar. It was a river, and it went all the way to the Nile, and there were cows and hippos. And then it just sort of didn't.
pub(super) fn howar(s: &mut Site) {
    let wet = s.phase == Some("wet");
    let half = [132., 118.];
    let bed = |p: Vec2| (p.y - 14. * (0.022 * p.x).sin()).abs();
    let high = |p: Vec2| {
        let bank = if wet { 1.5 } else { 2.4 };
        LOW + if wet { 0. } else { 0.7 }
            + bank * ease(18., 32., bed(p))
            + if wet {
                0.
            } else {
                4. * ease(0.3, 1., slow(p, 0.035)) * ease(36., 60., bed(p))
            }
    };
    ground(s, half, [110, 98], high, |p, y, _| {
        if !wet {
            return mix([216, 192, 156], sand(p), ease(16., 34., bed(p)));
        }
        if y < LOW + 0.14 {
            return [82, 122, 122];
        }
        mix([112, 152, 72], [186, 172, 98], ease(28., 70., bed(p)))
    });
    if wet {
        for i in 0..6 {
            hippo(
                s,
                Vec2::new(-40. + 11. * i as f32, -12. + 7. * odd(i)),
                TAU * odd(i),
                LOW,
            );
        }
        for i in 0..18 {
            let p = Vec2::new(-70. + 90. * odd(i), 48. + 18. * odd(i + 20));
            cow(s, p, TAU * odd(i + 5), high(p), i);
        }
        for i in 0..6 {
            let p = Vec2::new(46. + 11. * (i % 3) as f32, 54. + 12. * (i / 3) as f32);
            hut(s, p, high(p) - 0.1, 2.6);
        }
        for i in 0..14 {
            let p = Vec2::new(30. + 40. * odd(i), 44. + 8. * odd(i + 8));
            folk(s, &[(p.x, p.y)], high(p));
        }
        for i in 0..5 {
            let p = Vec2::new(-70. + 9. * i as f32, -50. - 8. * odd(i));
            giraffe(s, p, 1.2 + odd(i), high(p));
        }
    } else {
        for i in 0..9 {
            let p = Vec2::new(-60. + 90. * odd(i), -10. + 20. * odd(i + 20));
            let b = Beast {
                coat: [222, 182, 132],
                size: [0.95, 0.6, 0.3],
                horns: 0.3,
            };
            beast(s, b, p, TAU * odd(i), high(p));
        }
        for i in 0..5 {
            let p = Vec2::new(20. + 6. * i as f32, 40. - 2. * i as f32);
            camel(s, p, 0.3, high(p));
        }
        folk(s, &[(14., 44.), (16., 43.)], high(Vec2::new(15., 43.)));
    }
    // One tree's always been here. It's the same height either way, because it's not fussy.
    let top = Vec2::new(-26., -34.);
    thorn(s, top, high(top) - if wet { 0. } else { 1.6 }, 11.);
    for i in 0..s.steps(40, 40, 18) {
        let x = -118. + 236. * i as f32 / 40.;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let p = Vec2::new(x, 14. * (0.022 * x).sin() + side * (31. + 9. * odd(i)));
        if wet || i % 4 == 0 {
            thorn(s, p, high(p), if wet { 6. } else { 4. } + 2. * odd(i));
        }
    }
}
