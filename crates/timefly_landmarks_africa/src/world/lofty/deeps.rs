//! A river that goes indoors, a ditch that goes all the way round, and some trees that stand in the sea.
use super::*;

/// Sof Omar: the river comes along `-z` and goes into the hill, through the front door.
pub(super) fn omar(s: &mut Site) {
    let phase = s.phase.unwrap_or("lamps");
    let bend = |z: f32| 5. * (0.05 * z).sin();
    let high = |p: Vec2| {
        let side = ease(19., 27. + 3. * (0.2 * p.y).sin(), (p.x - bend(p.y)).abs());
        let back = ease(-15., -18., p.y);
        let bed = 1.6 * ease(7., 10., (p.x - bend(p.y)).abs());
        LOW + 0.2 + bed + 24. * side.max(back) + 0.5 * slow(p, 0.09)
    };
    ground(s, [132., 116.], [132, 116], high, |p, y, steep| {
        if (p.x - bend(p.y)).abs() < 7.4 && p.y > -16. {
            return mix([132, 112, 82], [156, 138, 102], 0.5 + 0.6 * slow(p, 0.16));
        }
        let band = if (1.3 * y).sin() > 0. { 8 } else { -10 };
        let top = mix([176, 146, 102], [132, 142, 82], 0.5 + 0.8 * slow(p, 0.07));
        mix(top, tone([216, 200, 170], band), 2. * steep - 0.3)
    });
    let y = LOW + 2.;
    let c: Colour = [214, 198, 168];
    // The front door. It's as tall as a house, and then there are forty-one more doors, and one way out.
    for (i, x) in [-17., -5.6, 6.8, 18.].into_iter().enumerate() {
        s.taper(
            tone(c, -6 * (i % 2) as i32),
            [x, -12., 5., 11.],
            y - 2.4,
            y + 9.,
            [3.2, 10.],
        );
        s.taper(c, [x, -12., 3.2, 10.], y + 9., y + 14., [11.4, 12.]);
    }
    s.block(tone(c, 6), [0., -12.4, 46., 12.], y + 13., y + 23.);
    s.block(DARK, [0., -17., 44., 2.], y - 2., y + 14.);
    s.block([142, 122, 90], [0.5, -12., 9., 11.], LOW, LOW + 0.75);
    let here = high(Vec2::new(13., 8.));
    match phase {
        "omar" => {
            // He lived in there, with his daughter. The river did the talking.
            folk(s, &[(12., 2.), (13.2, 3.)], here);
            s.boulder([222, 122, 52], Vec2::new(14., 1.6), here, 0.3);
        }
        "market" => {
            let top = high(Vec2::new(44., 20.));
            for i in 0..6 {
                camel(
                    s,
                    Vec2::new(36. + 4. * i as f32, 22. + 6. * odd(i)),
                    1. + i as f32,
                    top,
                );
            }
            for i in 0..s.steps(24, 14, 0) {
                folk(s, &[(34. + 24. * odd(i), 4. + 15. * odd(i + 30))], top);
            }
            for i in 0..5 {
                s.block(
                    [196, 156, 96],
                    [36. + 5. * i as f32, 8., 2.4, 1.6],
                    top - 0.1,
                    top + 0.3,
                );
            }
            folk(s, &[(12., 0.), (13.2, 1.), (14., 2.6)], here);
        }
        _ => {
            folk(s, &[(12., 0.), (13.2, 1.), (-12., 3.)], here);
            s.polygon(
                [222, 92, 52],
                &[[-1.6, 6.], [1.6, 6.], [1.6, 10.], [0., 11.4], [-1.6, 10.]].map(Vec2::from),
                LOW + 0.2,
                LOW + 0.9,
            );
            folk(s, &[(0., 7.4), (0., 9.)], LOW + 0.8);
            tent(s, [222, 132, 52], Vec2::new(14., 20.), here);
        }
    }
    wood(s, [126., 110.], 60, 6., high, |p| {
        (p.x - bend(p.y)).abs() < 33. || p.y < -10. && p.y > -24.
    });
}

/// The Iya at Benin: a ditch and a bank, for twelve kilometres. The way in's along `z`, and outside is `+z`.
pub(super) fn benin(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let line = |x: f32| 0.0012 * x * x;
    let full = if phase == "now" { 0.7 } else { 1. };
    let high = |p: Vec2| {
        let d = p.y - line(p.x);
        let through = ease(4.4, 8., p.x.abs());
        let bank = 8.6 * full * (1. - ((d + 11.) / 10.).powi(2)).max(0.) * through;
        let ditch = 8.2 * full * (1. - ((d - 7.) / 9.).powi(2)).max(0.).powf(0.7) * through;
        LOW + 8.6 + bank - ditch + 0.3 * slow(p, 0.08)
    };
    ground(s, [132., 112.], [110, 94], high, |p, _, steep| {
        let red = mix([186, 102, 66], [162, 86, 58], 0.5 + 0.6 * slow(p, 0.1));
        let green = mix([96, 126, 66], [132, 142, 76], 0.5 + 0.8 * slow(p, 0.07));
        match phase {
            "dig" => mix(
                mix(green, red, 0.3),
                red,
                2. * steep + ease(24., 20., (p.y - line(p.x)).abs()),
            ),
            _ if p.x.abs() < 4. => red,
            _ => mix(green, red, 0.6 * steep),
        }
    });
    let y = LOW + 8.8;
    match phase {
        "dig" => {
            for i in 0..s.steps(80, 50, 0) {
                // Five thousand people could do it in ninety-seven days. That's with baskets.
                let x = -50. + 100. * odd(i);
                let p = Vec2::new(x, line(x) - 14. + 24. * odd(i + 100));
                let v = high(p);
                folk(s, &[(p.x, p.y)], v);
                if i % 2 == 0 {
                    s.post(
                        [196, 152, 92],
                        p,
                        &[(0.2, v + 1.66), (0.36, v + 1.96), (0., v + 2.1)],
                        7,
                    );
                }
            }
        }
        "gate" => {
            let red: Colour = [172, 86, 56];
            for d in [-1., 1.] {
                s.taper(red, [7. * d, -11., 4.6, 9.], y - 1., y + 10., [4., 8.]);
            }
            s.block(OAK, [0., -11., 11., 7.], y + 6., y + 7.);
            s.ridged(THATCH, [0., -11., 20., 12.], y + 9.8, 4.);
            s.block([116, 76, 50], [-2.9, -7.8, 2.6, 0.4], y - 0.3, y + 5.6);
            for i in 0..10 {
                let p = Vec2::new(
                    -45. + 18. * (i % 5) as f32 + if i % 5 > 1 { 9. } else { 0. },
                    -34. - 10. * (i / 5) as f32,
                );
                let v = high(p);
                // Every wall's been polished, with a shell. You can nearly see your face in the side of a house.
                s.block(red, [p.x, p.y, 10., 6.], v - 0.6, v + 3.);
                s.ridged(THATCH, [p.x, p.y, 12., 8.], v + 2.9, 2.8);
            }
            folk(
                s,
                &[
                    (0., 4.),
                    (1.4, 8.),
                    (-1., 14.),
                    (1., 22.),
                    (3.4, -6.),
                    (-4., -18.),
                ],
                y,
            );
        }
        _ => {
            for i in 0..14 {
                let p = Vec2::new(-52. + 17.3 * (i % 7) as f32, if i < 7 { -38. } else { 40. });
                if p.x.abs() < 5. || (p / Vec2::new(64., 54.)).length() > 0.94 {
                    continue;
                }
                let v = high(p);
                s.block(
                    [[226, 212, 176], [206, 176, 142], [186, 202, 196]][i % 3],
                    [p.x, p.y, 11., 8.],
                    v - 0.6,
                    v + 3.4,
                );
                s.ridged([162, 96, 72], [p.x, p.y, 13., 10.], v + 3.3, 2.2);
            }
            folk(s, &[(0., 6.), (1.4, 10.), (-1., -14.)], y);
        }
    }
    let n = if phase == "dig" { 50 } else { 130 };
    wood(s, [128., 108.], n, 12., high, |p| {
        let d = p.y - line(p.x);
        p.x.abs() < 9.
            || (d.abs() > 24. && (d.abs() - 39.).abs() < 9.)
            || phase == "dig" && d.abs() < 26.
            || phase == "gate" && d < -20.
    });
}

/// A mangrove: a tree that's standing on its fingers so as not to get its feet wet.
fn mangrove(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize) {
    let bark: Colour = [132, 112, 90];
    let knee = Vec3::new(p.x, lo + 0.36 * h, p.y);
    s.rod(
        bark,
        knee - Vec3::Y * 0.3,
        knee + Vec3::Y * 0.4 * h,
        0.03 * h,
    );
    if s.near() {
        for k in 0..5 {
            let a = Vec2::from_angle(TAU * k as f32 / 5. + i as f32) * 0.24 * h;
            s.rod(
                bark,
                knee,
                Vec3::new(p.x + a.x, lo - 0.3, p.y + a.y),
                0.014 * h,
            );
        }
    }
    let c = tone([82, 116, 62], (30. * odd(i)) as i32 - 15);
    s.post(
        c,
        p,
        &[
            (0.16 * h, lo + 0.56 * h),
            (0.36 * h, lo + 0.72 * h),
            (0.26 * h, lo + 0.9 * h),
            (0., lo + h),
        ],
        7,
    );
}

/// A creek in the Niger delta. It's land in the morning. The creek runs along `x`.
pub(super) fn delta(s: &mut Site) {
    let phase = s.phase.unwrap_or("oil");
    let off = |p: Vec2| (p.y - 8. * (0.045 * p.x).sin()).abs();
    let high = |p: Vec2| LOW + 0.1 + 1.1 * ease(13., 18., off(p)) + 0.15 * slow(p, 0.2);
    ground(s, [132., 112.], [100, 84], high, |p, _, _| {
        if off(p) < 14.4 {
            let c = mix([112, 116, 86], [132, 132, 96], 0.5 + 0.6 * slow(p, 0.08));
            let slick = phase == "oil" && slow(p * Vec2::new(0.5, 1.), 0.1) > 0.1;
            if slick {
                mix(
                    [52, 46, 52],
                    [122, 92, 132],
                    0.5 + 0.5 * (0.16 * p.x + 0.3 * p.y + 2. * slow(p, 0.2)).sin(),
                )
            } else {
                c
            }
        } else {
            mix([112, 96, 74], [92, 82, 66], 0.5 + 0.6 * slow(p, 0.12))
        }
    });
    let mut n = 0;
    for i in 0..s.steps(210, 130, 60) {
        let p = Vec2::from_angle(TAU * odd(i + 11))
            * Vec2::new(64., 54.)
            * (0.92 * odd(i + 511).sqrt());
        let room = p.y > 0. && (p.x - 6.).abs() < 30. && off(p) < 34.;
        if off(p) < 17. || room && phase != "quiet" {
            continue;
        }
        n += 1;
        let y = high(p);
        if phase != "quiet" && p.x < -8. && n % 2 == 0 {
            nipa(s, p, y, i);
        } else if phase == "oil" && p.x > 20. && off(p) < 30. {
            s.rod(
                [122, 112, 102],
                Vec3::new(p.x, y - 0.2, p.y),
                Vec3::new(p.x + 0.6, y + 5., p.y),
                0.16,
            );
        } else {
            mangrove(s, p, y, 9. + 3. * odd(i + 77), i);
        }
    }
    let y = LOW + 0.3;
    for i in 0..s.steps(18, 10, 0) {
        // Mudskippers. They're fish, and they've gone for a walk.
        let p = Vec2::new(-30. + 60. * odd(i + 5), 0.);
        let p = p + Vec2::Y * (8. * (0.045 * p.x).sin() - 16.4 - odd(i + 25));
        s.block(
            [132, 122, 92],
            [p.x, p.y, 0.44, 0.16],
            high(p),
            high(p) + 0.17,
        );
    }
    if phase == "quiet" {
        canoe(s, Vec2::new(-6., -2.), 0.2, y);
        folk(s, &[(-6., -2.)], y);
        return;
    }
    for i in 0..8 {
        let p = Vec2::new(-16. + 13. * (i % 4) as f32, 23. + 9. * (i / 4) as f32);
        let p = p + Vec2::Y * 4. * (0.045 * p.x).sin();
        for (a, b) in [(-2., -1.6), (2., -1.6), (-2., 1.6), (2., 1.6)] {
            s.rod(
                OAK,
                Vec3::new(p.x + a, LOW, p.y + b),
                Vec3::new(p.x + a, y + 2.4, p.y + b),
                0.12,
            );
        }
        s.block(OAK, [p.x, p.y, 6., 5.], y + 2.2, y + 2.5);
        s.block([196, 162, 112], [p.x, p.y + 0.4, 5., 3.6], y + 2.5, y + 4.7);
        let roof: Colour = if phase == "oil" {
            [152, 126, 112]
        } else {
            THATCH
        };
        s.ridged(roof, [p.x, p.y + 0.4, 6.4, 5.], y + 4.6, 1.9);
        s.patch(
            DARK,
            Vec3::new(p.x, y + 2.5, p.y - 1.42),
            -Vec2::Y,
            [-0.5, 0.5],
            [0., 1.7],
        );
    }
    for (x, t) in [(-14., 0.2), (4., 0.), (18., 0.3)] {
        canoe(s, Vec2::new(x, 5. + 8. * (0.045 * x).sin()), t, y);
    }
    folk(s, &[(4., 5.6 + 8. * 0.179)], y);
    if phase == "oil" {
        s.rod(
            [142, 92, 66],
            Vec3::new(34., y + 0.9, -46.),
            Vec3::new(34., y + 0.9, 40.),
            0.4,
        );
    } else {
        folk(s, &[(-24., 20.), (-25.4, 20.6)], high(Vec2::new(-24., 20.)));
    }
}

/// A palm with no trunk. It's all leaves, straight up out of the mud.
fn nipa(s: &mut Site, p: Vec2, lo: f32, i: usize) {
    let c = tone([126, 156, 72], (24. * odd(i + 3)) as i32 - 12);
    for k in 0..s.steps(7, 5, 3) {
        let a = Vec2::from_angle(0.9 * k as f32 + i as f32);
        let mid = Vec3::new(p.x + 1. * a.x, lo + 3.6, p.y + 1. * a.y);
        s.beam(c, Vec3::new(p.x, lo - 0.2, p.y), mid, 0.3);
        s.beam(
            c,
            mid,
            Vec3::new(p.x + 3. * a.x, lo + 5.8, p.y + 3. * a.y),
            0.44,
        );
    }
}
