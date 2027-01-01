//! A river with no water in it, and a river with fourteen islands in it.
use super::*;

/// A doum palm. It's the only palm that can't make its mind up, so it goes both ways.
fn doum(s: &mut Site, p: Vec2, lo: f32, h: f32, turn: f32) {
    let c: Colour = [132, 112, 90];
    let fork = Vec3::new(p.x, lo + 0.45 * h, p.y);
    s.post(c, p, &[(0.34, lo - 0.4), (0.26, lo + 0.47 * h)], 5);
    for d in [-1., 1.] {
        let v = Vec2::from_angle(turn) * 0.16 * h * d;
        let tip = Vec3::new(p.x + v.x, lo + (0.86 + 0.05 * d) * h, p.y + v.y);
        s.rod(c, fork, tip, 0.17);
        let q = p + v;
        s.post(
            [112, 142, 82],
            q,
            &[
                (0.2, tip.y - 0.9),
                (0.2 * h, tip.y - 0.3),
                (0.15 * h, tip.y + 0.07 * h),
                (0., tip.y + 0.1 * h),
            ],
            7,
        );
        if s.near() {
            s.boulder([166, 96, 52], q, tip.y - 1.1, 0.42);
        }
    }
}

/// Tamazalak. The river's that stripe of sand. It comes about three times a year, and it doesn't ring first.
pub(super) fn tamazalak(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [112., 98.];
    let bed = |p: Vec2| (p.y - 4. - 15. * (0.028 * p.x).sin()).abs();
    let hill = |p: Vec2| -p.y - 62. - 6. * (0.06 * p.x + 1.).sin();
    let high = |p: Vec2| {
        LOW + 0.7
            + 1.1 * ease(8., 13., bed(p))
            + 17. * ease(0., 20., hill(p)) * (0.75 + 0.25 * (0.07 * p.x).sin())
            + 0.3 * slow(p, 0.07) * ease(12., 20., bed(p))
    };
    ground(s, half, [104, 90], high, |p, _, _| {
        if bed(p) < 10. {
            return [236, 206, 160];
        }
        let soil = mix([206, 146, 102], [182, 116, 80], 0.5 + 0.8 * slow(p, 0.05));
        let soil = mix([146, 142, 82], soil, ease(12., 32., bed(p)));
        mix(soil, [122, 82, 68], ease(-3., 9., hill(p)))
    });
    let n = s.steps(96, 96, 46);
    for i in 0..n {
        let x = -102. + 204. * (i as f32 + 0.5) / 96.;
        let side = [-1., 1.][i % 2];
        let z = 4. + 15. * (0.028 * x).sin() + side * (14. + 15. * odd(i));
        let p = Vec2::new(x, z);
        if !inside(p, half, 0.9) || (x.abs() < 15. && side > 0.) {
            continue;
        }
        if now && i % 3 == 0 {
            // Somebody needed a door.
            s.post(
                [142, 116, 90],
                p,
                &[(0.34, high(p) - 0.3), (0.3, high(p) + 0.9)],
                6,
            );
        } else if i % 7 == 3 {
            thorn(s, p, high(p), 6.);
        } else {
            doum(s, p, high(p), 8. + 3. * odd(i + 5), TAU * odd(i + 9));
        }
    }
    for i in 0..7 {
        let p = Vec2::new(
            -34. + 10. * i as f32,
            3. + 15. * (0.028 * (-34. + 10. * i as f32)).sin(),
        );
        camel(s, p, 0.3, high(p));
        folk(s, &[(p.x + 2.4, p.y + 0.9)], high(p));
    }
    for i in 0..5 {
        // They're making mats out of the leaves. And rope. And then lunch, out of the nuts.
        let p = Vec2::new(-10. + 5. * i as f32, 25. + 3. * odd(i));
        let y = high(p);
        s.block(
            [[206, 182, 112], [182, 152, 92]][i % 2],
            [p.x, p.y, 3., 1.8],
            y - 0.3,
            y + 0.1,
        );
        folk(s, &[(p.x - 0.8, p.y), (p.x + 0.9, p.y + 0.2)], y);
    }
    for i in 0..4 {
        let p = Vec2::new(-22. + 15. * i as f32, 42. + 3. * odd(i));
        let y = high(p);
        s.post(
            [196, 162, 106],
            p,
            &[(2.9, y - 0.2), (2.6, y + 1.5), (0.2, y + 2.7)],
            10,
        );
    }
    if now {
        for i in 0..18 {
            // These are the new ones. Each one's got a little fence on, because of goats.
            let p = Vec2::new(28. + 6. * (i % 6) as f32, 30. + 6. * (i / 6) as f32);
            let p = p + Vec2::new(0., 15. * (0.028 * p.x).sin() - 6.);
            let y = high(p);
            s.ring([176, 142, 102], p, [0.75, 0.9], y - 0.2, y + 0.9);
            s.post(
                [122, 162, 82],
                p,
                &[(0.1, y - 0.1), (0.6, y + 1.), (0., y + 1.7)],
                6,
            );
        }
        for i in 0..6 {
            let x = -84. + 9. * i as f32;
            let p = Vec2::new(x, 24. + 15. * (0.028 * x).sin());
            let y = high(p);
            s.block([92, 142, 66], [p.x, p.y, 7.4, 5.], y - 0.5, y + 0.58);
        }
    } else {
        for i in 0..8 {
            let p = Vec2::new(50. + 24. * odd(i), 42. + 14. * odd(i + 9));
            let goat = Beast {
                coat: [[226, 216, 196], [72, 60, 56], [166, 112, 76]][i % 3],
                size: [0.95, 0.72, 0.3],
                horns: 0.2,
            };
            beast(s, goat, p, TAU * odd(i + 3), high(p));
        }
    }
}

/// The islands at Ayorou. Every house has been painted by the lady who lives in it, so you can always find yours.
pub(super) fn ayorou(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [114., 100.];
    let isle = |p: Vec2| {
        [
            (0., -4., 46., 27.),
            (-70., -34., 24., 17.),
            (66., -40., 27., 15.),
            (-58., 42., 20., 12.),
            (62., 34., 23., 15.),
        ]
        .into_iter()
        .map(|(x, z, a, b)| {
            let q = (p - Vec2::new(x, z)) / Vec2::new(a, b);
            q.length() + 0.06 * (4. * q.y.atan2(q.x) + x).sin()
        })
        .fold(9., f32::min)
    };
    let high = |p: Vec2| LOW + (1.7 + 0.25 * slow(p, 0.08)) * ease(1.03, 0.84, isle(p));
    ground(s, half, [116, 102], high, |p, _, _| {
        let t = isle(p);
        if t > 1. {
            return mix([88, 122, 112], [102, 136, 118], 0.5 + 0.8 * slow(p, 0.06));
        }
        let sand = mix([222, 174, 122], [202, 146, 96], 0.5 + 0.8 * slow(p, 0.07));
        mix(sand, [126, 152, 76], ease(0.82, 0.96, t))
    });
    for i in 0..18 {
        let p = Vec2::new(-32. + 13. * (i % 6) as f32, -18. + 12.4 * (i / 6) as f32);
        let p = p + Vec2::new(3. * odd(i) - 1.5, 2. * odd(i + 50) - 1.);
        if isle(p) > 0.8 {
            continue;
        }
        let c = tone(MUD, (i % 4) as i32 * 8 - 8);
        let y = high(p);
        mudhouse(s, c, [p.x, p.y, 8.4, 6.6], y, 3.3);
        let paint: Colour = [WHITE, [156, 62, 46], [52, 46, 44], [226, 176, 76]][i % 4];
        for (k, u) in [-2.6, 2.9].into_iter().enumerate() {
            pattern(
                s,
                paint,
                Vec3::new(p.x + u, y + 1.5, p.y + 3.36),
                0.85,
                i + k,
            );
        }
        folk(s, &[(p.x + 2.2, p.y + 4.4)], y);
    }
    for i in 0..9 {
        let at = [(-70., -34.), (66., -40.), (62., 34.)][i % 3];
        let p = Vec2::from(at) + Vec2::from_angle(2.1 * i as f32) * 6.5;
        hut(s, p, high(p) - 0.1, 2.4);
    }
    for (i, (x, z)) in [
        (-41., -10.),
        (40., 2.),
        (-76., -28.),
        (76., -37.),
        (69., 41.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        bush(s, p, high(p), 11. - 0.5 * i as f32, i);
    }
    for i in 0..if now { 11 } else { 6 } {
        let p = Vec2::new(-28. + 44. * odd(i), 42. + 26. * odd(i + 8));
        hippo(s, p, TAU * odd(i + 5), LOW);
    }
    let n = if now { 5 } else { 13 };
    for i in 0..n {
        let p = Vec2::new(-60. + 120. * odd(i + 2), 28. + 5. * odd(i + 21));
        canoe(s, p, 0.4 * odd(i), LOW + 0.05);
    }
    for i in 0..s.steps(60, 34, 14) {
        // Rice. It's planted in the wet bit, and the hippos think it's for them.
        let p = Vec2::from_angle(TAU * i as f32 / 60.) * Vec2::new(50., 30.5) + Vec2::new(0., -4.);
        if p.y < 12. {
            s.post(
                [142, 172, 82],
                p,
                &[(0.8, LOW - 0.3), (1.1, LOW + 0.8), (0., LOW + 1.3)],
                5,
            );
        }
    }
    if now {
        for i in 0..14 {
            let p = Vec2::new(-90. + 180. * odd(i), -68. + 16. * odd(i + 6));
            if isle(p) > 1.1 && inside(p, half, 0.9) {
                bird(s, WHITE, p, 6. * odd(i), LOW - 0.1, 0.8);
            }
        }
        return;
    }
    // It's Sunday, so everybody's going to market, and the bull's going too, and he's got to swim.
    for i in 0..9 {
        let p = Vec2::new(-20. + 5. * i as f32, 35. + 1.4 * (i % 2) as f32);
        cow(s, p, 0.1, LOW - 1.05, i);
    }
    for i in 0..18 {
        let p = Vec2::new(-20. + 40. * odd(i), 16. + 2. * odd(i + 31));
        folk(s, &[(p.x, p.y)], high(p));
    }
}
