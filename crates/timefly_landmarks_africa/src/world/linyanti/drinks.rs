//! Three places where there's a drink, or there used to be, or there's too much.
use super::*;

/// Okaukuejo, in Etosha. It's a pond with lights, and everybody comes, and nobody talks to each other. `+z` is where the people sit.
pub(super) fn okaukuejo(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 116.];
    let wet = |p: Vec2| {
        let q = p / Vec2::new(25., 17.);
        q.length() / (1. + 0.12 * (3. * q.to_angle()).sin())
    };
    let high = |p: Vec2| {
        LOW + 0.9 * ease(0.96, 1.5, wet(p)) + 0.3 * slow(p, 0.05) * ease(1.6, 2.4, wet(p))
    };
    ground(s, half, [110, 98], high, |p, y, _| {
        if y < LOW + 0.08 {
            return [122, 142, 132];
        }
        let c = mix([232, 224, 202], [212, 198, 168], 0.5 + 0.8 * slow(p, 0.05));
        mix([176, 164, 142], c, ease(0.1, 0.8, y - LOW))
    });
    for i in 0..26 {
        let p = Vec2::from_angle(TAU * i as f32 / 26.) * Vec2::new(32., 23.) * (1. + 0.1 * odd(i));
        if p.y > -14. {
            s.boulder([206, 198, 182], p, high(p) - 0.3, 0.6 + 0.7 * odd(i + 4));
        }
    }
    for i in 0..9 {
        let p = Vec2::new(-34. + 7.6 * i as f32, -27. - 7. * odd(i));
        elephant(
            s,
            p,
            1.57 + 0.5 * (odd(i) - 0.5),
            high(p),
            [1., 0.95, 0.5, 0.9, 0.4][i % 5],
        );
    }
    for i in 0..16 {
        let p = Vec2::new(-80. + 40. * odd(i), -30. + 44. * odd(i + 30));
        zebra(s, p, 6. + 0.8 * odd(i), high(p));
    }
    for i in 0..18 {
        let p = Vec2::new(42. + 38. * odd(i), -44. + 50. * odd(i + 30));
        beast(
            s,
            if i % 3 == 0 { GEMSBOK } else { SPRINGBOK },
            p,
            2.6 + odd(i),
            high(p),
        );
    }
    for i in 0..4 {
        let p = Vec2::new(-22. + 13. * i as f32, -62. - 5. * odd(i));
        giraffe(s, p, 1.2 + 0.6 * odd(i), high(p));
    }
    for i in 0..s.steps(30, 30, 14) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(106., 94.) * (0.84 + 0.16 * odd(i));
        if p.y < 30. {
            thorn(s, p, high(p), 4. + 2.4 * odd(i + 2));
        }
    }
    let at = Vec2::new(36., 76.);
    if !now {
        thorn(s, at, high(at), 9.);
        return;
    }
    let y = LOW + 0.9;
    s.block([186, 172, 148], [0., 44., 96., 1.], y - 1., y + 1.3);
    for i in 0..8 {
        let x = -42. + 12. * i as f32;
        s.block(OAK, [x, 48., 5., 0.8], y + 0.2, y + 0.7);
        folk(s, &[(x - 1., 48.2), (x + 1.2, 48.2)], y + 0.2);
    }
    // It's a round tower and you go up it to see if anybody's coming. They are.
    let c: Colour = [222, 208, 178];
    s.post(
        c,
        at,
        &[
            (5.2, y - 1.),
            (4.4, y + 16.),
            (4.4, y + 16.1),
            (5.2, y + 16.8),
            (5.2, y + 18.),
        ],
        18,
    );
    for k in 0..5 {
        let a = 1.1 * k as f32 - 2.4;
        let p = at + Vec2::from_angle(a) * 4.7;
        let v = y + 2. + 2.8 * k as f32;
        s.placed(p, -a, |s| s.block(DARK, [0., 0., 0.5, 0.9], v, v + 1.4));
    }
    for i in 0..6 {
        let p = Vec2::new(-52. + 15. * i as f32, 72.);
        s.block([226, 214, 186], [p.x, p.y, 10., 7.], y - 0.6, y + 2.9);
        s.ridged(THATCH, [p.x, p.y, 11.6, 8.6], y + 2.8, 2.6);
        s.block([86, 72, 62], [p.x, p.y - 3.5, 1.2, 0.3], y, y + 2.1);
    }
}

/// Deception Valley. It looks like there's water in it. That's the deception.
pub(super) fn deception(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [140., 124.];
    let pan =
        |p: Vec2| ((p - Vec2::new(8., 6.)) / Vec2::new(64., 36.)).length() + 0.1 * slow(p, 0.05);
    let dune = |p: Vec2| ease(-44., -76., p.y + 9. * (0.03 * p.x).sin());
    let high = |p: Vec2| {
        LOW + 0.7
            + 0.5 * ease(0.94, 1.2, pan(p))
            + 7. * dune(p)
            + 0.4 * slow(p, 0.05) * ease(1.1, 1.5, pan(p))
    };
    ground(s, half, [112, 100], high, |p, _, _| {
        let grass = mix(gold(p), [206, 156, 108], dune(p));
        mix([214, 212, 202], grass, ease(0.94, 1.1, pan(p)))
    });
    for i in 0..13 {
        let p = Vec2::new(-34. + 80. * odd(i), -14. + 40. * odd(i + 20));
        beast(s, GEMSBOK, p, TAU * odd(i + 7), high(p));
    }
    for i in 0..26 {
        let p = Vec2::new(-52. + 120. * odd(i + 40), 30. + 34. * odd(i + 70));
        beast(s, SPRINGBOK, p, TAU * odd(i + 2), high(p));
    }
    // His hair's black. He's very pleased about it.
    for i in 0..4 {
        let p = Vec2::new(-84. + 4. * i as f32, 18. + 5. * odd(i));
        let y = high(p);
        beast(s, LION, p, 0.3 * i as f32, y);
        if i == 1 && s.near() {
            let v = Vec2::from_angle(0.3) * 0.7;
            s.boulder([62, 50, 44], p + v, y + 0.5, 0.52);
        }
    }
    for i in 0..s.steps(54, 54, 22) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(112., 99.) * (0.5 + 0.5 * odd(i));
        if pan(p) > 1.5 && p.distance(Vec2::new(-80., 20.)) > 14. && p.y < 62. {
            thorn(s, p, high(p), 4. + 2.5 * odd(i + 3));
        }
    }
    if now {
        for i in 0..3 {
            let p = Vec2::new(40. + 9. * i as f32, 82.);
            super::super::grassland::tent(s, [152, 156, 118], p, high(p));
        }
        folk(s, &[(44., 77.), (46., 78.)], high(Vec2::new(45., 78.)));
    } else {
        for i in 0..3 {
            grass_house(
                s,
                Vec2::new(44. + 8. * i as f32, 82. + 3. * odd(i)),
                high(Vec2::new(50., 82.)),
                1.7,
            );
        }
        folk(
            s,
            &[(42., 76.), (47., 77.), (50., 76.), (56., 78.)],
            high(Vec2::new(48., 77.)),
        );
    }
}

/// The Linyanti. It's the edge. On that side it's all water and on this side it's all dust, and the elephants go backwards and forwards. `-z` is the wet.
pub(super) fn linyanti(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 134.];
    let bank = |p: Vec2| p.y + 4. + 9. * (0.03 * p.x).sin();
    let isle = |p: Vec2| {
        let q = Vec2::from_angle(0.7).rotate(p)
            + 9. * Vec2::new((0.06 * p.y).sin(), (0.07 * p.x).sin());
        slow(q + Vec2::new(33., 80.), 0.05)
    };
    let high = |p: Vec2| {
        let b = bank(p);
        let green = 0.7 * ease(0.06, 0.24, isle(p)) * ease(-16., -26., b);
        LOW + green + 2.6 * ease(-5., 8., b) + 0.4 * slow(p, 0.05) * ease(10., 24., b)
    };
    ground(s, half, [122, 110], high, |p, y, _| {
        let b = bank(p);
        if y < LOW + 0.12 {
            return [62, 92, 106];
        }
        let dusty = mix([196, 168, 132], [172, 152, 106], 0.5 + 0.8 * slow(p, 0.05));
        mix([112, 148, 72], dusty, ease(-2., 9., b))
    });
    for i in 0..s.steps(150, 90, 40) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::from(half) * (0.8 * odd(i + 300).sqrt());
        if bank(p) < -22. && isle(p) > 0.02 {
            let (y, h) = (high(p), 1.8 + 1.4 * odd(i + 60));
            s.post(
                [126, 146, 82],
                p,
                &[(0.5, y - 0.3), (0.34, y + 0.7 * h), (1., y + h)],
                5,
            );
        }
    }
    for i in 0..if now { 24 } else { 14 } {
        let p = Vec2::new(
            -70. + 9. * (i % 12) as f32 + 4. * odd(i),
            8. + 13. * (i / 12) as f32 + 7. * odd(i + 30),
        );
        elephant(
            s,
            p,
            4.5 + 0.7 * (odd(i + 4) - 0.5),
            high(p),
            [1., 0.9, 0.5, 0.95, 0.42][i % 5],
        );
    }
    for i in 0..9 {
        let p = Vec2::new(-50. + 96. * odd(i), -14. - 3. * odd(i + 9));
        hippo(s, p, TAU * odd(i), LOW);
    }
    for i in 0..18 {
        let p = Vec2::new(44. + 44. * odd(i), 16. + 30. * odd(i + 20));
        if i % 2 == 0 {
            zebra(s, p, 4. + odd(i), high(p));
        } else {
            let b = Beast {
                coat: [72, 62, 58],
                ..WILDEBEEST
            };
            beast(s, b, p, 4. + odd(i), high(p));
        }
    }
    for i in 0..s.steps(24, 12, 0) {
        let x = -90. + 180. * odd(i);
        let p = Vec2::new(x, -7. - 9. * (0.03 * x).sin());
        bird(
            s,
            if i % 3 == 0 { DARK } else { [232, 228, 218] },
            p,
            TAU * odd(i),
            high(p),
            0.8,
        );
    }
    let dead = Vec2::new(-10., 52.);
    // Somebody's leaned on that. It was having a nice life and somebody leaned on it.
    s.post(
        [172, 156, 138],
        dead,
        &[(0.6, high(dead) - 0.3), (0.3, high(dead) + 6.)],
        7,
    );
    wood(s, half, 90, 12., high, |p| {
        bank(p) < 38. || p.distance(dead) < 8.
    });
}

/// A little round house made of grass. It takes a morning. And then you go somewhere else, and you make another one.
pub(super) fn grass_house(s: &mut Site, p: Vec2, y: f32, r: f32) {
    s.post(
        [192, 168, 112],
        p,
        &[
            (r, y - 0.2),
            (0.96 * r, y + 0.6 * r),
            (0.6 * r, y + 1.14 * r),
            (0., y + 1.36 * r),
        ],
        9,
    );
    s.block(
        [82, 66, 52],
        [p.x, p.y + 0.84 * r, 0.7 * r, 0.3 * r],
        y - 0.1,
        y + 0.8 * r,
    );
}
