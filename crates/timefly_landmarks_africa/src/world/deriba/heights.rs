//! High up. One of them's got a lake in it, and it's a hole that went bang.
use super::*;

/// The inner crater at Deriba. It went off three and a half thousand years ago, and now it's just holding some water. Very still. `-z` is north.
pub(super) fn deriba(s: &mut Site) {
    let half = [760., 720.];
    let lake = |p: Vec2| {
        (p / Vec2::new(400., 480.)).length()
            + 0.05 * (3. * p.y.atan2(p.x) + 0.6).sin()
            + 0.02 * (7. * p.y.atan2(p.x)).cos()
    };
    let high = |p: Vec2| {
        let r = lake(p);
        let gully = 0.5 + 0.5 * (23. * p.y.atan2(p.x) + 0.01 * p.length()).sin();
        let rim = 108. * ease(1.02, 1.46, r) * ease(1.95, 1.5, r);
        LOW + 4. * ease(1., 1.03, r)
            + rim * (0.86 + 0.14 * gully)
            + 14. * ease(1.4, 1.9, r) * ease(2.2, 1.9, r)
    };
    ground(s, half, [136, 128], high, |p, y, _| {
        let r = lake(p);
        if y < LOW + 0.5 {
            return mix([22, 52, 46], [42, 86, 72], ease(0.7, 1., r));
        }
        let rock = mix(
            [146, 112, 88],
            [112, 88, 74],
            0.5 + 0.5 * (23. * p.y.atan2(p.x) + 0.01 * p.length()).sin(),
        );
        let ash = mix([196, 182, 158], [172, 152, 128], 0.5 + 0.8 * slow(p, 0.01));
        let c = mix([222, 214, 192], rock, ease(1.03, 1.12, r));
        mix(c, ash, ease(1.5, 1.75, r))
    });
    for i in 0..s.steps(70, 40, 16) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(400., 480.) * (1.08 + 0.26 * odd(i));
        bush(s, p, high(p), 6. + 4. * odd(i + 3), i);
    }
    let now = s.phase == Some("now");
    for i in 0..if now { 12 } else { 4 } {
        let p = Vec2::from_angle(0.9 + 0.02 * i as f32) * Vec2::new(400., 480.) * 1.1;
        if now {
            folk(s, &[(p.x, p.y)], high(p));
        } else {
            beast(
                s,
                Beast {
                    coat: [176, 132, 92],
                    size: [1.5, 1., 0.5],
                    horns: 0.8,
                },
                p,
                odd(i),
                high(p),
            );
        }
    }
}

/// Jebel al-Dair. It's one big lump of granite in the middle of a flat place, and everything that likes climbing's gone to live on it.
pub(super) fn dair(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [172., 150.];
    let bed = |p: Vec2| (p.x - 12. * (0.04 * p.y).sin()).abs();
    let high = |p: Vec2| {
        let side = ease(12., 92., bed(p));
        let lump = 0.5 + 0.5 * slow(p, 0.045);
        let back = ease(150., 60., p.length());
        LOW + 1. + side * (34. + 34. * lump) * back.max(0.12) + 9. * ease(20., -110., p.y) * back
    };
    ground(s, half, [122, 108], high, |p, _, steep| {
        let grass = mix([172, 162, 92], [132, 146, 76], 0.5 + 0.8 * slow(p, 0.06));
        let rock = mix([172, 128, 104], [146, 106, 90], 0.5 + 0.8 * slow(p, 0.08));
        let c = mix(grass, rock, ease(0.35, 0.7, steep));
        mix([206, 182, 142], c, ease(5., 9., bed(p)))
    });
    let granite: Colour = [176, 134, 110];
    let pile = Vec2::new(62., -22.);
    let y = high(pile);
    for (k, r) in [(0, 9.), (1, 6.4), (2, 4.)] {
        // Somebody's balanced those. Nobody's balanced those. They just stayed.
        let lo = y - 2. + [0., 6., 10.6][k as usize];
        s.boulder(
            tone(granite, k * 7),
            pile + Vec2::new(0.8 * k as f32, 0.),
            lo,
            r,
        );
    }
    for i in 0..s.steps(54, 30, 12) {
        let p = Vec2::from_angle(2.4 * i as f32) * (26. + 96. * odd(i));
        if bed(p) > 14. && p.distance(pile) > 16. {
            s.boulder(
                tone(granite, (i % 4) as i32 * 6 - 9),
                p,
                high(p) - 1.2,
                1.6 + 2.6 * odd(i + 7),
            );
        }
    }
    for i in 0..9 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let p = Vec2::new(side * (34. + 24. * odd(i)), -50. + 13. * i as f32);
        // A baboon. It's sitting like somebody at a bus stop.
        super::super::congo::ape(s, p, TAU * odd(i), high(p), 0.5, [146, 126, 92]);
    }
    for i in 0..5 {
        let p = Vec2::new(-4. + 8. * odd(i), 30. + 9. * i as f32);
        let kudu = Beast {
            coat: [156, 128, 106],
            size: [1.9, 1.4, 0.6],
            horns: 1.1,
        };
        beast(s, kudu, p, 4.7 + 0.6 * odd(i), high(p));
    }
    for i in 0..s.steps(60, 44, 20) {
        let p = Vec2::from_angle(0.5 + 2.4 * i as f32) * (20. + 110. * odd(i + 3));
        if bed(p) > 10. && p.distance(pile) > 20. {
            bush(s, p, high(p), 4. + 4. * odd(i), i);
        }
    }
    if now {
        for i in 0..6 {
            let p = Vec2::new(-12. + 9. * (i % 3) as f32, 104. + 12. * (i / 3) as f32);
            hut(s, p, high(p) - 0.1, 2.8);
        }
        folk(
            s,
            &[(0., 92.), (2., 94.), (-6., 95.), (8., 96.)],
            high(Vec2::new(0., 94.)),
        );
    }
}
