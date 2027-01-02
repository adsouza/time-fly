//! Apes, birds, elephants and cows, and how much water each of them's got.
use super::*;

const GREEN: Colour = [112, 146, 76];

/// Bafing. It's the hottest place there is for chimpanzees. They don't like it either, so they sit by the water.
pub(super) fn bafing(s: &mut Site) {
    let now = s.phase == Some("now");
    let wet = |p: Vec2| (p.y - 26. - 12. * (0.035 * p.x).sin()).abs();
    let high = |p: Vec2| {
        let bank = ease(7., 15., wet(p));
        let flat = 17. * ease(-20., -42., p.y + 6. * (0.06 * p.x).sin());
        LOW + 2.2 * bank + flat + 0.4 * slow(p, 0.06) * bank
    };
    ground(s, [114., 102.], [108, 96], high, |p, _, steep| {
        if wet(p) < 8.4 {
            return [102, 132, 112];
        }
        let dry = mix([212, 172, 98], [176, 142, 82], 0.5 + 0.9 * slow(p, 0.05));
        let dry = mix(GREEN, dry, ease(11., 24., wet(p)));
        mix(dry, [172, 106, 78], ease(0.3, 0.9, steep))
    });
    for i in 0..s.steps(64, 64, 34) {
        let x = -104. + 3.3 * i as f32;
        let d = [-1., 1.][i % 2] * (17. + 5. * odd(i));
        let p = Vec2::new(x, 26. + 12. * (0.035 * x).sin() + d);
        let open = (x + 6.).abs() < 24. && d > 0. || (x - 20.).abs() < 14.;
        if (p / Vec2::new(114., 102.)).length() < 0.92 && !open {
            bush(s, p, high(p), 10. + 4. * odd(i + 3), i);
        }
    }
    for (i, (x, z, k)) in [
        (14., 9., 1.),
        (17., 7., 0.9),
        (20., 10., 1.1),
        (23., 8., 0.6),
        (11., 6., 0.8),
        (26., 11., 0.95),
        (20., 5., 0.55),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        ape(s, p, 0.9 * i as f32, high(p), k, [56, 50, 48]);
    }
    for (x, t) in [(-34., 0.4), (-28., 1.6), (-31., 2.6), (48., 0.9)] {
        let p = Vec2::new(x, 26. + 12. * (0.035_f32 * x).sin());
        hippo(s, p, t, LOW);
    }
    let p = Vec2::new(-4., 38.);
    croc(s, p, 0.3, high(p));
    for i in 0..9 {
        // They're giant elands. They've got a screw on each side.
        let p = Vec2::new(-22. + 6. * i as f32, 58. + 9. * odd(i));
        let b = Beast {
            coat: [192, 132, 86],
            size: [2.4, 1.75, 0.66],
            horns: 1.1,
        };
        beast(s, b, p, 0.4 * odd(i + 3), high(p));
    }
    for i in 0..s.steps(22, 22, 12) {
        let p = Vec2::new(-98. + 196. * odd(i), -48. - 40. * odd(i + 9));
        if (p / Vec2::new(114., 102.)).length() < 0.88 {
            thorn(s, p, high(p), 5. + 2. * odd(i));
        }
    }
    if now {
        for (x, z) in [(-58., -8.), (-66., -3.), (-61., 1.), (-70., -9.)] {
            hut(s, Vec2::new(x, z), high(Vec2::new(x, z)) - 0.1, 2.7);
        }
        for k in 0..8 {
            let z = -14. + 2.2 * k as f32;
            let v = high(Vec2::new(-38., z));
            s.block([122, 152, 72], [-40., z, 16., 0.8], v - 0.5, v + 0.6);
        }
        folk(
            s,
            &[(-52., 2.), (-50., -4.), (-34., 4.)],
            high(Vec2::new(-50., 0.)),
        );
    } else {
        for i in 0..7 {
            // Painted dogs. Every one's got a different paint.
            let p = Vec2::new(-58. + 3. * i as f32, -4. + 6. * odd(i));
            let coat: Colour = [[82, 66, 54], [206, 162, 98], [226, 216, 196]][i % 3];
            beast(
                s,
                Beast {
                    coat,
                    size: [0.95, 0.72, 0.28],
                    horns: 0.,
                },
                p,
                0.3,
                high(p),
            );
        }
    }
    let p = Vec2::new(66., -62.);
    baobab(s, Vec3::new(p.x, high(p) - 0.4, p.y), 15., 2.2, true);
}

/// Lac Magui. The lake's at `+z`. It goes up by as much as a house and then it goes down by as much as a house.
pub(super) fn magui(s: &mut Site) {
    let low = s.phase == Some("low");
    let line = if low { 34. } else { -14. };
    let bank = |p: Vec2| p.y + 6. * (0.05 * p.x).sin();
    // The ground doesn't move. It's only the water, and it takes its time.
    let high = |p: Vec2| {
        let slope = 4.4 - 0.05 * (bank(p) + 90.).max(0.);
        let top = if low {
            slope.max(0.)
        } else {
            1.3 * ease(2., -12., bank(p) - line) + 0.02 * (-bank(p)).max(0.)
        };
        LOW + if bank(p) > line { 0. } else { top }
            + 0.1 * slow(p, 0.08) * ease(2., -8., bank(p) - line)
    };
    ground(s, [114., 100.], [104, 92], high, |p, _, _| {
        let b = bank(p);
        if b > line {
            return [132, 142, 112];
        }
        let dry = mix([212, 156, 106], [186, 142, 92], 0.5 + 0.8 * slow(p, 0.06));
        if low {
            mix(
                [122, 102, 78],
                mix(GREEN, dry, ease(-2., -22., b)),
                ease(line, line - 12., b),
            )
        } else {
            mix([146, 142, 86], dry, ease(line, line - 12., b))
        }
    });
    for i in 0..9 {
        let p = Vec2::new(-72. + 18. * i as f32, -48. - 13. * odd(i));
        hut(s, p, high(p) - 0.1, 2.8);
    }
    for i in 0..s.steps(20, 20, 12) {
        let p = Vec2::new(-96. + 192. * odd(i), -34. - 52. * odd(i + 7));
        if (p / Vec2::new(114., 100.)).length() < 0.9 && p.y > -45.
            || p.y < -66. && p.length() < 84.
        {
            bush(s, p, high(p), 8. + 3. * odd(i), i);
        }
    }
    baobab(
        s,
        Vec3::new(40., high(Vec2::new(40., -66.)) - 0.4, -66.),
        15.,
        2.1,
        true,
    );
    let (n, out) = if low { (110, 12.) } else { (70, 30.) };
    for i in 0..s.steps(n, 50, 0) {
        // Twenty-six thousand. Somebody counted, and then one of them moved.
        let c: Colour = [WHITE, [122, 92, 72], [92, 72, 82], [206, 196, 182]][i % 4];
        let p = Vec2::new(-84. + 168. * odd(i), line + out + 34. * odd(i + 130));
        if (p / Vec2::new(114., 100.)).length() < 0.92 {
            bird(
                s,
                c,
                p,
                6. * odd(i + 7),
                LOW - 0.15,
                if i % 4 == 0 { 0.7 } else { 0.1 },
            );
        }
    }
    for i in 0..8 {
        let x = -70. + 20. * i as f32;
        let p = Vec2::new(
            x,
            line + if low && i % 2 == 0 {
                -3.
            } else {
                7. + 5. * odd(i)
            },
        );
        canoe(s, p, 1.5 * odd(i), high(p).max(LOW) + 0.05);
    }
    if low {
        for i in 0..s.steps(42, 42, 20) {
            // The water's just gone, so quick, plant something before it's back.
            let (a, b) = (i % 14, i / 14);
            let p = Vec2::new(-65. + 10. * a as f32, 6. + 7. * b as f32 - 6.);
            let v = high(p);
            s.block([92, 142, 66], [p.x, p.y, 7.6, 2.], v - 0.5, v + 0.6);
            s.block(
                [122, 162, 76],
                [p.x, p.y + 2.6, 7.6, 1.4],
                v - 0.5,
                v + 0.57,
            );
            if i % 4 == 0 {
                folk(s, &[(p.x + 4.4, p.y)], v);
            }
        }
        for i in 0..22 {
            let p = Vec2::new(-60. + 130. * odd(i), 24. + 9. * odd(i + 8));
            cow(s, p, 1.2 + 0.6 * odd(i), high(p), i);
        }
    } else {
        for i in 0..12 {
            let p = Vec2::new(-60. + 11. * i as f32, -30. - 5. * odd(i));
            folk(s, &[(p.x, p.y)], high(p));
        }
    }
}

/// Banzena. There's three hundred and fifty elephants, and this is the only tap.
pub(super) fn gourma(s: &mut Site) {
    let phase = s.phase.unwrap_or("full");
    let dry = phase == "dry";
    let pond = |p: Vec2| (p / Vec2::new(74., 40.)).length() + 0.08 * (0.08 * p.x).sin();
    let high = |p: Vec2| {
        LOW + 1.9 * ease(0.94, 1.25, pond(p)) + 0.5 * slow(p, 0.05) * ease(1., 1.3, pond(p))
    };
    ground(s, [116., 104.], [104, 92], high, |p, _, _| {
        let r = pond(p);
        if r < 0.99 {
            return if dry {
                mix([176, 148, 122], [152, 126, 104], 0.5 + 0.9 * slow(p, 0.1))
            } else {
                [132, 166, 122]
            };
        }
        let sand = mix([232, 142, 82], [214, 162, 102], 0.5 + 0.8 * slow(p, 0.05));
        mix([142, 142, 82], sand, ease(1.02, 1.3, r))
    });
    for i in 0..s.steps(24, 24, 14) {
        let small = i % 4 == 3;
        let k = if small { 0.5 } else { 0.9 + 0.2 * odd(i) };
        let a = 2.4 * i as f32;
        let r = if dry {
            0.3 + 0.5 * odd(i + 2)
        } else {
            0.66 + 0.5 * odd(i + 2)
        };
        let p = Vec2::from_angle(a) * Vec2::new(74., 40.) * r;
        let deep = if !dry && pond(p) < 0.9 { 1.2 * k } else { 0. };
        elephant(s, p, 6. * odd(i + 20), high(p) - deep, k);
    }
    match phase {
        "full" => {
            for i in 0..30 {
                let p = Vec2::new(-64. + 128. * odd(i), 50. + 18. * odd(i + 9));
                cow(s, p, 3. + odd(i), high(p), i);
            }
        }
        "dry" => {
            // They've dug it with their feet, and then they've waited, and it's come up. It's mostly mud but they're polite about it.
            for (x, z) in [(-20., 4.), (16., -8.), (34., 10.)] {
                s.ring(
                    [136, 108, 86],
                    Vec2::new(x, z),
                    [2.6, 4.2],
                    high(Vec2::new(x, z)) - 0.3,
                    LOW + 0.6,
                );
            }
            folk(
                s,
                &[(-76., 48.), (-73., 50.), (-70., 47.)],
                high(Vec2::new(-73., 48.)),
            );
        }
        _ => {
            for i in 0..40 {
                let p = Vec2::new(-40. + 80. * odd(i), -24. + 46. * odd(i + 50));
                bird(s, WHITE, p, 6. * odd(i), LOW - 0.1, 0.4);
            }
        }
    }
    if phase != "back" {
        for i in 0..6 {
            let p = Vec2::new(-66. + 26. * i as f32, 76. - 9. * (i as f32 - 2.5).abs());
            tent(s, [172, 122, 86], p, high(p));
        }
    }
    for i in 0..s.steps(52, 52, 28) {
        let p =
            Vec2::from_angle(2.4 * i as f32 + 0.5) * Vec2::new(106., 95.) * (0.62 + 0.34 * odd(i));
        if pond(p) > 1.3 && p.y < 44. {
            thorn(s, p, high(p), 5. + 2.4 * odd(i + 4));
        }
    }
}

/// Lake Débo. The lake's at `+z`. It's what the Niger does when it forgets it's a river.
pub(super) fn debo(s: &mut Site) {
    let old = s.phase == Some("boats");
    let bank = |p: Vec2| p.y + 20. + 7. * (0.045 * p.x).sin();
    let rock = |p: Vec2| ((p - Vec2::new(66., -52.)) / Vec2::new(36., 26.)).length();
    let high = |p: Vec2| {
        LOW + 1.8 * ease(2., -12., bank(p))
            + 15. * ease(1., 0.3, rock(p))
            + 0.3 * slow(p, 0.07) * ease(0., -12., bank(p))
    };
    ground(s, [116., 104.], [106, 94], high, |p, _, _| {
        if bank(p) > 0. {
            return mix([122, 148, 122], [102, 136, 132], ease(10., 60., bank(p)));
        }
        let sand = mix([236, 196, 132], [214, 168, 112], 0.5 + 0.8 * slow(p, 0.06));
        mix([142, 108, 92], sand, ease(0.7, 1.05, rock(p)))
    });
    for i in 0..s.steps(20, 20, 12) {
        let p = Vec2::new(-82. + 13. * (i % 9) as f32, -46. - 13. * (i / 9) as f32);
        if rock(p) > 1.2 && (p / Vec2::new(116., 104.)).length() < 0.88 {
            if i % 2 == 0 {
                mudhouse(
                    s,
                    tone(MUD, (i % 3) as i32 * 7 - 7),
                    [p.x, p.y, 8., 6.4],
                    high(p),
                    2.9,
                );
            } else {
                hut(s, p, high(p) - 0.1, 2.7);
            }
        }
    }
    for (i, (x, z, t)) in [(-50., 34., 0.4), (-44., 38., 1.8), (-54., 41., 2.9)]
        .into_iter()
        .enumerate()
    {
        hippo(s, Vec2::new(x, z), t + 0.1 * i as f32, LOW);
    }
    // That's a manatee. It's shy, so it's only doing its back.
    s.boulder([122, 112, 106], Vec2::new(-16., 52.), LOW - 0.7, 1.3);
    for i in 0..11 {
        let p = Vec2::new(-92. + 18. * i as f32, 8. + 58. * odd(i + 3));
        if (p / Vec2::new(116., 104.)).length() < 0.86 {
            canoe(s, p, 1. + 2. * odd(i), LOW + 0.05);
        }
    }
    for i in 0..s.steps(90, 50, 0) {
        let p = Vec2::new(-90. + 180. * odd(i), 52. + 34. * odd(i + 100));
        if (p / Vec2::new(116., 104.)).length() < 0.9 {
            bird(
                s,
                if i % 3 == 0 { [72, 62, 62] } else { WHITE },
                p,
                6. * odd(i),
                LOW - 0.15,
                0.4,
            );
        }
    }
    if old {
        for (x, z, t) in [(20., 18., 0.2), (-22., 20., 0.1)] {
            barge(s, Vec2::new(x, z), t);
        }
    } else {
        for i in 0..46 {
            // They've got to swim. The little ones hold on to somebody's tail.
            let t = i as f32 / 46.;
            let p = Vec2::new(62. - 44. * t + 7. * odd(i), -16. + 62. * t);
            let deep = if bank(p) > 2. { 0.9 } else { 0. };
            cow(s, p, 2. + 0.3 * odd(i), high(p) - deep, i);
        }
        for i in 0..5 {
            let p = Vec2::new(66. - 9. * i as f32, -26. + 2. * odd(i));
            folk(s, &[(p.x, p.y)], high(p));
        }
        barge(s, Vec2::new(-20., 18.), 0.1);
    }
    for i in 0..9 {
        let p = Vec2::new(-90. + 17. * i as f32, -32. - 4. * odd(i));
        palm(s, p, high(p), 8. + 4. * odd(i));
    }
}

/// A long boat with a roof on made of mats. It's got salt in, and somebody's gran.
fn barge(s: &mut Site, p: Vec2, turn: f32) {
    s.placed(p, turn, |s| {
        let side = [
            (-13., 0.),
            (-9., 1.7),
            (9., 1.7),
            (13., 0.),
            (9., -1.7),
            (-9., -1.7),
        ];
        s.polygon([82, 62, 50], &side.map(Vec2::from), LOW - 0.4, LOW + 1.1);
        s.block(OAK, [0., 0., 17., 2.8], LOW + 1., LOW + 1.2);
        s.block([206, 172, 116], [-1., 0., 12., 3.2], LOW + 2.8, LOW + 3.1);
        for x in [-6.6, -1., 4.6] {
            for d in [-1.4, 1.4] {
                s.rod(
                    OAK,
                    Vec3::new(x, LOW + 1., d),
                    Vec3::new(x, LOW + 2.9, d),
                    0.07,
                );
            }
        }
        for k in 0..4 {
            s.block(
                [236, 232, 226],
                [-5. + 2.6 * k as f32, 0., 1.6, 1.2],
                LOW + 1.1,
                LOW + 1.9,
            );
        }
        folk(s, &[(7., 0.), (10., 0.), (-9.4, 0.)], LOW + 1.1);
        s.rod(
            OAK,
            Vec3::new(9.8, LOW - 0.4, 1.9),
            Vec3::new(10.4, LOW + 4.6, 0.3),
            0.06,
        );
    });
}
