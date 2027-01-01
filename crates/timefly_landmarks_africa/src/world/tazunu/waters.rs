//! A pond that's nearly finished, a river that jumps in the sea, a cave with the front door wet, and an island that's all fish.
use super::*;
use crate::world::falls::Fall;

/// Waza. It hasn't rained since October, and everybody's come to the same puddle, and nobody's eating anybody until they've had a drink.
pub(super) fn waza(s: &mut Site) {
    let dry = s.phase == Some("dry");
    let half = [112., 98.];
    let edge = if dry { 0.46 } else { 1. };
    let pond = |p: Vec2| (p / Vec2::new(54., 34.)).length() + 0.08 * (3. * p.y.atan2(p.x)).sin();
    let high = |p: Vec2| {
        LOW + 1.5 * ease(edge, edge + 0.3, pond(p)) + 0.25 * slow(p, 0.06) * ease(1., 1.4, pond(p))
    };
    ground(s, half, [94, 82], high, |p, y, _| {
        if y < LOW + 0.14 {
            return [112, 126, 108];
        }
        let straw = mix([212, 186, 112], [186, 162, 92], 0.5 + 0.8 * slow(p, 0.05));
        if dry {
            mix([156, 138, 118], straw, ease(0.9, 1.25, pond(p)))
        } else {
            mix([116, 156, 72], straw, ease(1.1, 1.7, pond(p)))
        }
    });
    let ring = |a: f32, k: f32| Vec2::from_angle(a) * Vec2::new(54., 34.) * (edge + k);
    for i in 0..7 {
        let p = ring(0.5 + 0.16 * i as f32, 0.34 + 0.2 * odd(i));
        giraffe(s, p, PI + 0.9 + 0.4 * odd(i), high(p));
    }
    for (i, k) in [1., 0.9, 0.95, 0.5, 0.8, 0.4].into_iter().enumerate() {
        let p = ring(2.6 + 0.2 * i as f32, 0.3 + 0.1 * odd(i));
        elephant(s, p, 0.2 - 0.2 * i as f32, high(p), k);
    }
    for i in 0..22 {
        let p = ring(3.9 + 1.5 * odd(i), 0.3 + 0.5 * odd(i + 30));
        let kob = Beast {
            coat: [[206, 136, 78], [186, 116, 66]][i % 2],
            size: [1.5, 1., 0.5],
            horns: if i % 3 == 0 { 0.6 } else { 0. },
        };
        beast(s, kob, p, 1.6 + odd(i), high(p));
    }
    for (i, (x, z)) in [(70., 34.), (74., 30.), (67., 38.)].into_iter().enumerate() {
        let p = Vec2::new(x, z);
        beast(s, LION, p, 3.5 + 0.2 * i as f32, high(p));
    }
    for i in 0..5 {
        // An ostrich. It's a bird that's given up on the flying and gone in for legs.
        let p = ring(1.5 + 0.13 * i as f32, 0.5 + 0.2 * odd(i));
        ostrich(s, p, 4. + odd(i), high(p));
    }
    for i in 0..s.steps(70, 34, 0) {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::new(54., 34.) * (edge * 0.9 * odd(i).sqrt());
        bird(
            s,
            [[236, 234, 228], [72, 66, 62], [206, 172, 146]][i % 3],
            p,
            6. * odd(i),
            LOW - 0.1,
            [0.9, 0.1][i % 2],
        );
    }
    for i in 0..s.steps(36, 36, 18) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(90., 78.) * (0.82 + 0.16 * odd(i));
        let p = p.clamp_length_max(92.);
        if p.y < 40. || p.x.abs() > 50. {
            thorn(s, p, high(p), 5. + 3. * odd(i));
        }
    }
    let top = Vec2::new(-20., -66.);
    thorn(s, top, high(top), 9.5);
}

/// A big black bird with pink legs, going somewhere.
fn ostrich(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        let pink: Colour = [216, 156, 142];
        for z in [-0.16, 0.16] {
            s.rod(pink, Vec3::new(0., lo, z), Vec3::new(0., lo + 1.2, z), 0.05);
        }
        s.boulder([52, 46, 44], Vec2::ZERO, lo + 1.1, 0.5);
        s.boulder(WHITE, Vec2::new(-0.45, 0.), lo + 1.2, 0.22);
        s.rod(
            pink,
            Vec3::new(0.35, lo + 1.5, 0.),
            Vec3::new(0.55, lo + 2.4, 0.),
            0.06,
        );
        s.block(pink, [0.64, 0., 0.3, 0.14], lo + 2.34, lo + 2.5);
    });
}

/// The Lobé. Most rivers get to the sea and sort of go flat. This one jumps. The sea's at `+z`.
pub(super) fn lobe(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 118.];
    let lip = |x: f32| -8. + 7. * (0.045 * x).sin() + 3. * (0.13 * x).cos();
    let islands = [(-34., 13.), (2., 9.), (40., 14.)];
    let isle = |p: Vec2| {
        islands
            .iter()
            .map(|&(x, w)| ((p - Vec2::new(x, -34.)) / Vec2::new(w, 30.)).length())
            .fold(f32::MAX, f32::min)
    };
    let bank = |p: Vec2| p.x.abs() - 74. - 6. * (0.05 * p.y).sin();
    let high = |p: Vec2| {
        let step =
            7. * ease(1.5, -1.5, p.y - lip(p.x)) + 5. * ease(1.5, -1.5, p.y - lip(p.x) + 13.);
        let dry = 2. * ease(1.1, 0.86, isle(p)).max(ease(0., 5., bank(p)));
        let beach = ease(38., 24., p.y) * ease(0., 6., bank(p));
        LOW + step + dry * ease(6., 0., p.y - lip(p.x)) + 1.2 * beach
    };
    ground(s, half, [130, 102], high, |p, y, steep| {
        if bank(p) > 1. || isle(p) < 0.95 && p.y < lip(p.x) {
            return if p.y > 4. {
                [222, 196, 152]
            } else {
                mix([72, 102, 52], [112, 106, 98], ease(0.8, 1.6, steep))
            };
        }
        if y < LOW + 0.2 {
            return mix(
                [226, 232, 228],
                [72, 122, 132],
                ease(6., 20., p.y - lip(p.x)),
            );
        }
        if steep > 0.6 {
            [96, 88, 82]
        } else {
            [126, 100, 72]
        }
    });
    for (x, wide) in [(-60., 20.), (-16., 16.), (20., 16.), (62., 18.)] {
        for (top, back) in [(7., 0.), (12., 13.)] {
            s.waterfall(Fall {
                lip: Vec3::new(x, LOW + top + 0.2, lip(x) - back + 1.),
                out: Vec2::Y,
                wide,
                drop: if back > 0. { 5. } else { 7. },
                throw: 2.4,
            });
        }
    }
    for i in 0..s.steps(40, 24, 0) {
        let x = -72. + 144. * odd(i);
        let p = Vec2::new(x, lip(x) + 4. + 6. * odd(i + 30));
        s.boulder([92, 86, 82], p, LOW - 0.5, 0.8 + 0.9 * odd(i + 9));
    }
    super::super::congo::forest(s, half, 150, high, |p| {
        p.y > 2. || bank(p) < 4. && isle(p) > 0.8
    });
    for i in 0..10 {
        let p = Vec2::new(
            if i % 2 == 0 { -1. } else { 1. } * (88. + 22. * odd(i)),
            8. + 12. * odd(i + 9),
        );
        palm(s, p, high(p), 8. + 3. * odd(i));
    }
    let n = if now { 7 } else { 5 };
    for i in 0..n {
        let p = Vec2::new(-60. + 19. * i as f32, 30. + 20. * odd(i));
        canoe(s, p, -FRAC_PI_2 + 0.8 * (odd(i) - 0.5), LOW + 0.05);
    }
    if now {
        for i in 0..5 {
            let p = Vec2::new(-112. + 9. * i as f32, 15. + 3. * odd(i));
            let y = high(p);
            s.ridged(THATCH, [p.x, p.y, 5.4, 4.6], y + 2.1, 1.5);
            for (a, b) in [(-2.2, -1.8), (2.2, -1.8), (-2.2, 1.8), (2.2, 1.8)] {
                s.block(OAK, [p.x + a, p.y + b, 0.18, 0.18], y - 0.4, y + 2.2);
            }
        }
        folk(
            s,
            &[(-100., 21.), (-98., 22.), (-92., 20.), (-84., 22.)],
            high(Vec2::new(-95., 21.)),
        );
    } else {
        // That one's going to be the chief. He's got to stay here first, so the lady in the water can have a look at him.
        let y = high(Vec2::new(-90., 20.));
        s.figure([196, 46, 42], Vec2::new(-88., 21.), y, 1.9);
        folk(
            s,
            &[
                (-92., 18.),
                (-94., 20.),
                (-95., 22.),
                (-91., 23.),
                (-97., 19.),
                (-98., 21.5),
            ],
            y,
        );
    }
}

/// Shum Laka. It's a cave that's mostly porch. The same porch for thirty thousand years.
pub(super) fn shum(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [104., 92.];
    let back = |p: Vec2| -p.y - 14. - 5. * (0.05 * p.x).sin() * ease(26., 40., p.x.abs());
    let high = |p: Vec2| {
        let porch = ease(27., 23., p.x.abs()) * ease(-34., -30., p.y);
        LOW + 2. + 19. * ease(0., 8., back(p)) * (1. - porch) - 1.5 * ease(20., 60., p.y)
    };
    let green = phase != "now";
    ground(s, half, [112, 100], high, |p, _, steep| {
        let grass = if green {
            mix([92, 132, 66], [112, 146, 76], 0.5 + 0.8 * slow(p, 0.05))
        } else {
            mix([156, 172, 92], [186, 176, 106], 0.5 + 0.8 * slow(p, 0.05))
        };
        let inside = ease(27., 23., p.x.abs()) * ease(-10., -14., p.y) * ease(-34., -30., p.y);
        let c = mix(grass, [126, 112, 102], ease(0.6, 1.3, steep));
        mix(c, [172, 142, 112], inside)
    });
    let y = high(Vec2::new(0., -20.));
    let rock: Colour = [122, 110, 102];
    // The roof. It's been about to fall on everyone since the beginning.
    for k in 0..6 {
        let x = -22.5 + 9. * k as f32;
        let sag = 1.4 * ((k as f32 - 2.5) / 2.5).powi(2);
        s.taper(
            tone(rock, k % 3 * 7 - 7),
            [x, -23., 9.1, 20.],
            y + 9.4 - 2. * sag,
            y + 19.,
            [9.1, 17.],
        );
    }
    s.block([62, 52, 48], [0., -32.6, 50., 1.4], y - 0.6, y + 10.);
    for d in [-1., 1.] {
        s.taper(
            tone(rock, -6),
            [26.5 * d, -23., 6., 20.],
            y - 1.,
            y + 19.,
            [5., 17.],
        );
    }
    s.waterfall(Fall {
        lip: Vec3::new(9., y + 19.1, -13.6),
        out: Vec2::Y,
        wide: 2.,
        drop: 19.,
        throw: 2.,
    });
    for i in 0..9 {
        let p = Vec2::new(5. + 8. * odd(i), -12. + 4. * odd(i + 9));
        s.boulder(tone(rock, 8), p, high(p) - 0.3, 0.6 + 0.6 * odd(i + 4));
    }
    if phase == "now" {
        for i in 0..4 {
            let x = -18. + 6. * i as f32;
            for (a, b, c, d) in [
                (0., -26., 5., -26.),
                (0., -20., 5., -20.),
                (0., -26., 0., -20.),
                (5., -26., 5., -20.),
            ] {
                s.rod(
                    WHITE,
                    Vec3::new(x + a, y + 0.3, b),
                    Vec3::new(x + c, y + 0.3, d),
                    0.05,
                );
            }
        }
        folk(
            s,
            &[
                (-15., -22.),
                (-9., -24.),
                (-4., -21.),
                (-2., -10.),
                (0., -9.),
            ],
            y,
        );
        for i in 0..8 {
            let p = Vec2::new(-50. + 90. * odd(i), 24. + 22. * odd(i + 9));
            cow(s, p, TAU * odd(i + 3), high(p), i);
        }
    } else {
        let fire = Vec2::new(-10., -20.);
        for (r, v, c) in [(0.8, 1.1, [226, 122, 46]), (0.5, 1.8, [246, 192, 76])] {
            s.post(c, fire, &[(r, y - 0.2), (0., y + v)], 6);
        }
        folk(
            s,
            &[
                (-13., -21.),
                (-11.4, -17.8),
                (-8., -18.6),
                (-7.4, -21.6),
                (2., -12.),
                (-20., -24.),
                (-18., -25.),
            ],
            y,
        );
        if phase == "graves" {
            // They put everyone in curled up, with their knees under their chin. It's how you'd go in a small bed.
            for i in 0..6 {
                let p = Vec2::new(-4. + 3.8 * (i % 3) as f32, -28. + 3.4 * (i / 3) as f32);
                s.boulder([196, 166, 132], p, y - 0.5, 0.9);
                s.boulder(tone(rock, 16), p + Vec2::new(0.8, 0.5), y - 0.1, 0.34);
            }
        }
    }
    let n = if green { 130 } else { 26 };
    super::super::lofty::wood(s, half, n, 12., high, |p| {
        back(p) < 12. && p.x.abs() < 46. && p.y < 40. || p.x.abs() < 34. && p.y > -37.
    });
}

/// Darak. It wasn't an island and then it was. Everybody here's come for the fish.
pub(super) fn darak(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [116., 102.];
    let isle =
        |p: Vec2| (p / Vec2::new(66., 46.)).length() + 0.07 * (3. * p.y.atan2(p.x) + 1.).sin();
    let high = |p: Vec2| LOW + 1.4 * ease(1.03, 0.86, isle(p));
    ground(s, half, [96, 84], high, |p, y, _| {
        if y < LOW + 0.14 {
            return mix([92, 126, 112], [112, 138, 116], 0.5 + 0.8 * slow(p, 0.05));
        }
        mix([216, 186, 136], [132, 162, 82], ease(0.82, 1., isle(p)))
    });
    let y = LOW + 1.4;
    for i in 0..if now { 30 } else { 12 } {
        let (a, b) = (i % 8, i / 8);
        let p = Vec2::new(
            -43. + 12. * a as f32 + 3. * odd(i),
            -26. + 13. * b as f32 + 3. * odd(i + 50),
        );
        if isle(p) > 0.74 {
            continue;
        }
        match i % 3 {
            0 => hut(s, p, y - 0.1, 2.5),
            1 => mudhouse(s, tone(MUD, 10), [p.x, p.y, 6.4, 4.6], y, 2.8),
            _ if now => {
                s.block([196, 172, 126], [p.x, p.y, 6., 4.6], y - 0.5, y + 2.4);
                s.ridged(TIN, [p.x, p.y, 6.8, 5.4], y + 2.3, 0.9);
            }
            _ => hut(s, p, y - 0.1, 2.2),
        }
    }
    for i in 0..if now { 10 } else { 4 } {
        // That's where you smoke the fish. Nobody's told the smoke it's only for the fish.
        let p = Vec2::new(-30. + 7. * i as f32, 29. - 0.02 * (i as f32 - 4.).powi(2));
        if isle(p) > 0.84 {
            continue;
        }
        s.post([142, 104, 78], p, &[(1.2, y - 0.3), (1.2, y + 1.)], 9);
        s.ring(OAK, p, [0.2, 1.3], y + 1., y + 1.12);
        for k in 0..5 {
            let q = p + Vec2::from_angle(1.25 * k as f32) * 0.7;
            s.block([176, 142, 82], [q.x, q.y, 0.8, 0.2], y + 1.1, y + 1.26);
        }
        folk(s, &[(p.x + 1.9, p.y)], y);
    }
    for i in 0..if now { 18 } else { 8 } {
        let a = 0.5 + 0.13 * i as f32;
        let p = Vec2::from_angle(a) * Vec2::new(66., 46.) * (1.16 + 0.34 * odd(i));
        canoe(s, p, a + 0.9 * (odd(i + 3) - 0.5), LOW + 0.05);
    }
    for i in 0..s.steps(60, 30, 0) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(94., 82.) * (0.9 + 0.1 * odd(i));
        s.boulder([92, 146, 72], p, LOW - 0.6, 1.2);
    }
    for (x, z, h) in [(-34., -20., 9.), (30., -16., 7.), (38., 12., 6.)] {
        bush(s, Vec2::new(x, z), y, h, 2);
    }
    for i in 0..24 {
        let p = Vec2::new(-34. + 68. * odd(i), 16. + 14. * odd(i + 70));
        if isle(p) < 0.8 {
            folk(s, &[(p.x, p.y)], y);
        }
    }
}
