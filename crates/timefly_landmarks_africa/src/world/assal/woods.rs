//! Where the animals are. Mostly they're behind a tree, laughing.
use super::*;

/// Bossou. The bridge is made of knitting. It's all vines, and nobody's allowed to see them make it, and you've got to
/// take your shoes off.
pub(super) fn bossou(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 96.];
    let stream = |p: Vec2| (p.x - 6. * (0.05 * p.y).sin()).abs() - 9.;
    let high = move |p: Vec2| {
        LOW + 4.6 * ease(0., 9., stream(p)) + 0.5 * slow(p, 0.06) * ease(6., 16., stream(p))
    };
    ground(s, half, [108, 92], high, |p, _, steep| {
        if stream(p) < 0.6 {
            return [122, 112, 76];
        }
        if steep > 0.3 {
            return [132, 96, 70];
        }
        if p.y.abs() < 2.6 {
            return [176, 122, 84];
        }
        mix([92, 122, 62], [122, 126, 72], 0.5 + 0.8 * slow(p, 0.07))
    });
    let y = high(Vec2::new(17., 0.)) + 2.4;
    let c: Colour = [132, 106, 76];
    let sag = |x: f32| y - 3. + 3. * (x / 17.).powi(2);
    let n = s.steps(26, 16, 8);
    let at = |i: usize| -17. + 34. * i as f32 / n as f32;
    for i in 0..n {
        let (a, b) = (at(i), at(i + 1));
        s.beam(c, Vec3::new(a, sag(a), 0.), Vec3::new(b, sag(b), 0.), 0.5);
        for side in [-1., 1.] {
            let up = |x: f32| Vec3::new(x, sag(x) + 1.5, side * 1.1);
            s.rod(c, up(a), up(b), 0.09);
            if s.full() {
                let low = Vec3::new(a, sag(a), 0.2 * side);
                s.rod(tone(c, 8), low, up(b), 0.045);
                s.rod(tone(c, 8), Vec3::new(b, sag(b), 0.2 * side), up(a), 0.045);
            }
        }
    }
    for x in [-19., 19.] {
        for z in [-2.6, 2.6] {
            let p = Vec2::new(x, z);
            giant(
                s,
                p,
                high(p),
                19. + 0.4 * z,
                (x + 30.) as usize + z as usize,
            );
            for k in 0..s.steps(3, 2, 0) {
                let q = Vec3::new(0.55 * x, sag(0.55 * x) + 1.5, 0.4 * z);
                let to = Vec3::new(x, high(p) + 6. + 1.5 * k as f32, z);
                s.rod(c, q, to, 0.06);
            }
        }
        for i in 0..5 {
            let t = i as f32 / 5.;
            let w = 17. + 5. * t;
            let y = y - 2.3 * t;
            s.block(c, [x.signum() * w, 0., 1.1, 1.2], y - 1.6, y + 0.2);
        }
    }
    folk(s, &[(-4., 0.)], sag(-4.) + 0.25);
    folk(s, &[(25., 0.), (27., 1.)], high(Vec2::new(26., 0.)));
    // These two are doing nuts. You put the nut on the big stone and hit it with the little stone. It takes seven years to
    // learn. I've watched it twice and I've got it.
    for (i, (x, z)) in [(30., 24.), (34., 26.), (32., 29.)].into_iter().enumerate() {
        let p = Vec2::new(x, z);
        let y = high(p);
        ape(
            s,
            p,
            2. * i as f32,
            y,
            if i == 2 { 0.5 } else { 0.9 },
            [52, 46, 44],
        );
        s.boulder([156, 146, 132], p + Vec2::new(0.9, 0.2), y - 0.1, 0.42);
    }
    // The catfish in here are somebody's grandmothers, so you can't have one.
    for i in 0..6 {
        let p = Vec2::new(-3. + 2.2 * i as f32, 30. + 3. * odd(i));
        let a = Vec3::new(p.x, LOW + 0.02, p.y);
        s.beam([72, 66, 60], a, a + Vec3::new(1.3, 0., 0.3), 0.26);
    }
    if now {
        for i in 0..3 {
            let p = Vec2::new(-46. - 10. * i as f32, 9. + 5. * odd(i));
            let y = high(p);
            s.block([206, 166, 126], [p.x, p.y, 7.5, 5.6], y - 0.6, y + 2.7);
            s.ridged(TIN, [p.x, p.y, 8.8, 7.], y + 2.6, 1.6);
        }
    } else {
        for i in 0..5 {
            let p = Vec2::new(-44. - 7. * i as f32, 10. + 8. * odd(i));
            hut(s, p, high(p), 2.8);
        }
    }
    forest(s, half, 120, high, |p| {
        stream(p) < 9.
            || p.y.abs() < 9.
            || (p.x < -34. && p.y > 0. && p.y < 26.)
            || (p - Vec2::new(32., 26.)).length() < 11.
    });
}

/// Badiar. It's the same park as the one in Senegal. The hippos know there's a border and they think it's ever so funny.
pub(super) fn badiar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 150.];
    let pool = |p: Vec2| {
        ((p - Vec2::new(10., 24.)) / Vec2::new(1.5, 1.)).length() - 40. + 6. * slow(p, 0.05)
    };
    let high = move |p: Vec2| {
        LOW + 1.9 * ease(0., 14., pool(p))
            + 9. * ease(-30., -120., p.y)
            + 0.6 * slow(p, 0.05) * ease(6., 20., pool(p))
    };
    ground(s, half, [110, 98], high, |p, _, _| {
        let d = pool(p);
        if d < 0. {
            return mix([126, 126, 92], [92, 112, 96], ease(0., -24., d));
        }
        if d < 7. {
            return [146, 112, 82];
        }
        mix([176, 156, 86], [142, 142, 76], 0.5 + 0.8 * slow(p, 0.04))
    });
    for i in 0..if now { 4 } else { 9 } {
        let p = Vec2::new(
            -16. + 12. * (i % 5) as f32,
            14. + 13. * (i / 5) as f32 + 5. * odd(i),
        );
        hippo(s, p, 6. * odd(i), LOW);
    }
    for i in 0..if now { 9 } else { 22 } {
        let p = Vec2::from_angle(3.3 + 0.13 * i as f32) * Vec2::new(86. + 20. * odd(i), 62.)
            + Vec2::new(10., 24.);
        beast(s, KOB, p, 6. * odd(i), high(p));
    }
    for i in 0..3 {
        let p = Vec2::new(66. + 5. * i as f32, 44. + 7. * i as f32);
        croc(s, p, 2.4, high(p));
    }
    if !now {
        for i in 0..4 {
            let p = Vec2::new(-86. + 11. * i as f32, 36. + 9. * odd(i));
            elephant(s, p, 0.3 * odd(i), high(p), if i == 3 { 0.5 } else { 1. });
        }
    } else {
        // That's somebody from the park with a notebook. He's counting. He lost count at the kobs.
        folk(s, &[(-70., 52.), (-68., 52.6)], high(Vec2::new(-69., 52.)));
    }
    for i in 0..8 {
        let p = Vec2::new(-46. + 5. * i as f32, 66. + 5. * odd(i));
        bird(
            s,
            if i % 2 == 0 { WHITE } else { [62, 58, 62] },
            p,
            6. * odd(i),
            high(p),
            0.5,
        );
    }
    wood(s, half, 170, 9., high, |p| {
        pool(p) < 16.
            || (slow(p, 0.03) > 0.2 && p.y > -40.)
            || (p.y > 20. && p.x < -60. && p.y < 60.)
    });
    let p = Vec2::new(64., -50.);
    bush(s, p, high(p), 17., 1);
}

/// Fazao. There's a big stone in the middle that all the hunters sharpened their knives on. And there's elephants. I
/// don't think anybody introduced them.
pub(super) fn fazao(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 170.];
    let rock = Vec2::new(26., -6.);
    let high = move |p: Vec2| {
        let q = p - rock;
        let dome = 17. * ease(44., 12., (q / Vec2::new(1.4, 1.)).length());
        let ridge = 32. * ease(-50., -116., p.y) * ease(180., 110., p.x.abs());
        LOW + 0.5 + dome + ridge * (1. + 0.15 * slow(p, 0.03)) + 0.6 * slow(p, 0.05)
    };
    ground(s, half, [122, 110], high, move |p, _, steep| {
        let q = p - rock;
        if (q / Vec2::new(1.4, 1.)).length() < 36. {
            return mix([156, 142, 132], [122, 110, 104], 0.5 + 0.9 * slow(p, 0.09));
        }
        if steep > 1. {
            return [142, 112, 86];
        }
        mix([122, 142, 72], [166, 152, 86], 0.5 + 0.8 * slow(p, 0.04))
    });
    // Grooves. Each one's a hundred hunters going swish, swish, swish.
    for i in 0..s.steps(9, 9, 0) {
        let p = Vec2::new(8. + 4. * i as f32, 30. - 0.6 * (i as f32 - 4.).powi(2));
        let q = p - Vec2::Y * 2.6;
        let a = Vec3::new(p.x, high(p) + 0.06, p.y);
        s.beam(
            [206, 192, 176],
            a,
            Vec3::new(q.x + 0.3, high(q) + 0.06, q.y),
            0.2,
        );
    }
    let herd = if now { 5 } else { 13 };
    for i in 0..herd {
        let p = Vec2::new(
            -90. + 13. * (i % 7) as f32,
            44. + 17. * (i / 7) as f32 + 8. * odd(i),
        );
        elephant(
            s,
            p,
            0.3 * odd(i),
            high(p),
            if i % 4 == 3 { 0.55 } else { 1. },
        );
    }
    for i in 0..5 {
        // A hornbill. It walks about like it's lost its glasses.
        let p = Vec2::new(34. + 6. * i as f32, 58. + 6. * odd(i));
        bird(s, [46, 44, 48], p, 6. * odd(i), high(p), 0.5);
    }
    if now {
        let p = Vec2::new(60., 40.);
        folk(s, &[(60., 40.), (61.4, 40.6)], high(p));
    } else {
        folk(
            s,
            &[(16., 34.), (24., 35.), (25., 34.4)],
            high(Vec2::new(20., 35.)),
        );
    }
    wood(s, half, 260, 11., high, move |p| {
        (p - rock).length() < 60. || (p.y > 32. && p.y < 82. && p.x < 30. && p.x > -108.)
    });
    let p = Vec2::new(-40., -104.);
    bush(s, p, high(p), 19., 1);
}
