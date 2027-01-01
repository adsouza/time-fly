//! Five that are mostly left to get on with it.
use super::*;

/// The mountain of the spirits. They say there's a garden on top, and that they won't have you in it.
pub(super) fn garet(s: &mut Site) {
    let climb = s.phase == Some("rope");
    let peak = |p: Vec2| {
        let q = p - Vec2::new(0., -18.);
        let r = (q / Vec2::new(1.25, 1.)).length()
            + 2.4 * (5. * q.y.atan2(q.x)).sin()
            + 1.4 * (11. * q.y.atan2(q.x)).sin();
        ease(38., 18., r) * 44. + 10. * ease(20., 4., r) + 9. * ease(64., 36., r)
    };
    let high = |p: Vec2| LOW + 0.6 + peak(p) + 0.5 * slow(p, 0.07);
    ground(s, [112., 100.], [120, 108], high, |p, _, steep| {
        let c = mix([216, 176, 126], [196, 152, 106], 0.5 + 0.8 * slow(p, 0.07));
        let streak = if (0.9 * p.x + 2. * (0.3 * p.y).sin()).sin() > 0.3 {
            12
        } else {
            -8
        };
        mix(c, tone([176, 126, 102], streak), 1.4 * steep - 0.2)
    });
    let top = Vec2::new(0., -18.);
    s.boulder([186, 138, 112], top, high(top) - 1., 2.);
    for i in 0..5 {
        let p = top + Vec2::from_angle(1.3 * i as f32 + 0.5) * 3.6;
        bush(s, p, high(p), 2.2, i);
    }
    for i in 0..s.steps(60, 40, 16) {
        let p = top + Vec2::from_angle(TAU * odd(i)) * (48. + 30. * odd(i + 80));
        if p.y < 50. || p.x.abs() > 30. {
            s.boulder(
                tone([186, 138, 108], (24. * odd(i)) as i32 - 12),
                p,
                high(p) - 0.6,
                0.8 + 2. * odd(i + 160),
            );
        }
    }
    let camp = Vec2::new(-6., 62.);
    for i in 0..5 {
        let p = camp + Vec2::new(5. * i as f32, 4. + 2. * odd(i));
        camel(s, p, 1.4 + 0.3 * i as f32, high(p));
    }
    if climb {
        tent(s, [232, 222, 196], camp + Vec2::new(-10., 0.), high(camp));
        let mut old = None;
        for (x, z) in [(3., 22.), (2., 15.), (4., 9.), (1., 4.), (0., -2.)] {
            let p = Vec2::new(x, z);
            let here = Vec3::new(x, high(p) + 1., z);
            if let Some(before) = old {
                s.rod([236, 226, 206], before, here, 0.07);
            }
            old = Some(here);
            folk(s, &[(x, z)], high(p));
        }
        folk(s, &[(-10., 66.)], high(camp));
    } else {
        // They've stopped here, and they've stopped talking. You can hear it drumming. It's the rock, getting cold.
        folk(s, &[(-10., 62.), (-8., 61.), (-12., 60.6)], high(camp));
        s.boulder([236, 132, 62], Vec2::new(-9.6, 59.), high(camp) + 0.1, 0.4);
    }
}

/// Lake Tonga, with lilies.
pub(super) fn tonga(s: &mut Site) {
    let phase = s.phase.unwrap_or("lilies");
    let cut = phase == "ditch";
    let edge = |p: Vec2| (p / Vec2::new(78., 62.)).length() + 0.07 * (4. * p.y.atan2(p.x)).sin();
    let high = |p: Vec2| {
        let e = edge(p);
        let wet = LOW + 0.1 + 1.5 * ease(0.94, 1.06, e) + 9. * ease(1.1, 1.7, e);
        let mud = ease(6., 9., (p.x - 0.2 * p.y).abs()) * ease(0.44, 0.56, e);
        wet + if cut {
            0.7 * mud * ease(1.06, 0.94, e)
        } else {
            0.
        } + 0.3 * slow(p, 0.08) * ease(1., 1.2, e)
    };
    ground(s, [112., 96.], [112, 96], high, |p, y, _| {
        if y < LOW + 0.3 {
            mix([72, 122, 126], [56, 102, 112], 0.5 + 0.6 * slow(p, 0.08))
        } else if edge(p) < 0.97 {
            mix([146, 132, 92], [116, 126, 76], 0.5 + 0.8 * slow(p, 0.12))
        } else {
            mix([106, 132, 72], [146, 146, 86], 0.5 + 0.8 * slow(p, 0.07))
        }
    });
    for i in 0..s.steps(if cut { 40 } else { 260 }, if cut { 24 } else { 150 }, 20) {
        let a = Vec2::from_angle(TAU * odd(i)) * (0.3 + 0.62 * odd(i + 300));
        let p = a * Vec2::new(72., 56.);
        if (p - Vec2::new(8., 6.)).length() < 15. || high(p) > LOW + 0.3 {
            continue;
        }
        s.post([92, 146, 82], p, &[(1., LOW + 0.05), (0.9, LOW + 0.24)], 7);
        if i % 3 == 0 {
            s.boulder([246, 242, 236], p, LOW + 0.2, 0.3);
        }
    }
    for i in 0..s.steps(150, 90, 30) {
        let p = Vec2::from_angle(TAU * odd(i + 600))
            * Vec2::new(72., 57.)
            * (0.86 + 0.16 * odd(i + 650));
        let h = 1.8 + 1.2 * odd(i);
        s.post(
            [146, 156, 86],
            p,
            &[
                (0.5, high(p) - 0.2),
                (0.7, high(p) + 0.7 * h),
                (0.1, high(p) + h),
            ],
            5,
        );
    }
    for i in 0..s.steps(16, 12, 0) {
        let p = Vec2::new(8., 6.) + Vec2::from_angle(2.4 * i as f32) * (2. + 0.6 * i as f32);
        if i % 4 == 0 {
            s.post([172, 146, 92], p, &[(0.9, LOW), (0.6, LOW + 0.5)], 8);
        }
        // Ducks with blue noses. They've been told.
        bird(
            s,
            if i % 3 == 0 {
                [236, 232, 226]
            } else {
                [126, 82, 62]
            },
            p,
            i as f32,
            LOW + 0.1 + if i % 4 == 0 { 0.4 } else { 0. },
            0.,
        );
    }
    for i in 0..7 {
        let p = Vec2::new(-46. + 9. * i as f32, 42. + 3. * odd(i));
        bird(s, [226, 230, 234], p, 0.9 * i as f32, high(p), 0.9);
    }
    if cut {
        for i in 0..8 {
            let z = -30. + 9. * i as f32;
            let p = Vec2::new(0.2 * z + 10.5, z);
            folk(s, &[(p.x, p.y)], high(p));
        }
    } else if phase == "lilies" {
        let (p, v) = (Vec2::new(-20., 68.), high(Vec2::new(-20., 68.)));
        for (a, b) in [(-1.6, -1.6), (-1.6, 1.6), (1.6, -1.6), (1.6, 1.6)] {
            s.rod(
                OAK,
                Vec3::new(p.x + a, v - 0.4, p.y + b),
                Vec3::new(p.x + a, v + 6.4, p.y + b),
                0.14,
            );
        }
        s.block(OAK, [p.x, p.y, 4., 4.], v + 3.8, v + 4.1);
        s.ridged([126, 102, 76], [p.x, p.y, 5., 5.], v + 6.3, 1.4);
        folk(s, &[(p.x, p.y), (p.x + 0.9, p.y - 0.6)], v + 4.1);
    }
    wood(s, [110., 94.], 190, 8., high, |p| {
        edge(p) < 1.13 || (p - Vec2::new(-20., 68.)).length() < 8.
    });
}

/// A Barbary macaque. They haven't got a tail and they'd rather you didn't look.
fn ape(s: &mut Site, p: Vec2, turn: f32, lo: f32, k: f32) {
    if !s.full() {
        return;
    }
    s.placed(p, turn, |s| {
        s.boulder([172, 142, 96], Vec2::ZERO, lo - 0.05, 0.34 * k);
        if s.near() {
            s.boulder(
                [182, 152, 106],
                Vec2::new(0.14 * k, 0.),
                lo + 0.44 * k,
                0.2 * k,
            );
            s.boulder(
                [212, 166, 142],
                Vec2::new(0.27 * k, 0.),
                lo + 0.47 * k,
                0.11 * k,
            );
        }
    });
}

/// Tikjda, in the Djurdjura: a row of teeth with snow on.
pub(super) fn tikjda(s: &mut Site) {
    let skis = s.phase == Some("chalet");
    let crest = |x: f32| 7. * (0.13 * x).sin() + 5. * (0.29 * x + 1.).sin() + 3. * (0.53 * x).sin();
    let high = |p: Vec2| {
        let up = ease(20., -74., p.y);
        let wall = ease(-44., -60. - 3. * (0.2 * p.x).sin(), p.y) * ease(-98., -76., p.y);
        LOW + 0.6 + 22. * up + wall * (17. + crest(p.x)) + 0.6 * slow(p, 0.08)
    };
    ground(s, [112., 100.], [112, 100], high, |p, y, steep| {
        let c = mix([122, 136, 82], [156, 152, 102], 0.5 + 0.8 * slow(p, 0.07));
        let rock = mix(c, [186, 182, 172], 1.6 * steep - 0.3);
        let snow = ease(20., 27., y - LOW + 3. * slow(p, 0.15)) * ease(2.4, 1.2, steep);
        mix(rock, [242, 244, 246], snow)
    });
    for i in 0..s.steps(120, 80, 30) {
        let p = Vec2::new(-104. + 208. * odd(i), 84. - 124. * odd(i + 150));
        if p.x.abs() < 24. && p.y > -4. || skis && p.y > 20. && p.x.abs() < 46. {
            continue;
        }
        cedar(s, p, high(p), 9. + 5. * odd(i + 300));
    }
    for i in 0..14 {
        let p = Vec2::new(-13. + 26. * odd(i), 12. + 20. * odd(i + 20));
        ape(
            s,
            p,
            6. * odd(i + 40),
            high(p),
            if i % 4 == 3 { 0.6 } else { 1.1 },
        );
    }
    s.boulder(
        [176, 172, 162],
        Vec2::new(2., 16.),
        high(Vec2::new(2., 16.)) - 0.8,
        1.7,
    );
    ape(
        s,
        Vec2::new(2., 16.),
        1.6,
        high(Vec2::new(2., 16.)) + 1.6,
        1.3,
    );
    if skis {
        for (i, (x, z)) in [(-26., 44.), (0., 52.), (27., 45.)].into_iter().enumerate() {
            let v = high(Vec2::new(x, z));
            s.block([206, 186, 152], [x, z, 13., 9.], v - 1.4, v + 4.);
            s.ridged([142, 72, 56], [x, z, 15., 12.], v + 3.9, 5.4);
            door(s, [x, z + 4.5], v, [1.3, 2.2]);
            for d in [-4., 4.] {
                door(s, [x + d, z + 4.5], v + 1., [1.6, 1.4]);
            }
            s.block(
                [146, 136, 126],
                [x + 4., z - 2., 1., 1.],
                v + 5.,
                v + 9. + 0.4 * i as f32,
            );
        }
        folk(
            s,
            &[(-8., 36.), (6., 37.), (9., 38.), (16., 60.)],
            high(Vec2::new(0., 37.)),
        );
    }
}

/// The stags at El Feija.
pub(super) fn feija(s: &mut Site) {
    let fence = s.phase == Some("fence");
    let high = |p: Vec2| {
        LOW + 0.6 + 11. * ease(34., 110., (p / Vec2::new(1.2, 1.)).length()) + 0.6 * slow(p, 0.07)
    };
    ground(s, [112., 98.], [74, 64], high, |p, _, _| {
        mix([116, 136, 72], [162, 152, 92], 0.5 + 0.8 * slow(p, 0.07))
    });
    let y = high(Vec2::ZERO);
    let n = if fence { 7 } else { 12 };
    for i in 0..n {
        let p = Vec2::new(-16. + 32. * odd(i), -10. + 20. * odd(i + 30));
        let b = if i % 4 == 0 {
            STAG
        } else {
            Beast {
                size: [1.6, 1.1, 0.42],
                horns: 0.,
                ..STAG
            }
        };
        beast(s, b, p, 6. * odd(i + 60), high(p));
        if i % 4 == 0 && s.near() {
            let a = Vec2::from_angle(-6. * odd(i + 60));
            let (q, v) = (p + 1. * Vec2::new(a.x, -a.y), high(p));
            for d in [-1., 1.] {
                let from = Vec3::new(q.x, v + 2.1, q.y);
                s.rod(
                    [176, 146, 112],
                    from,
                    from + Vec3::new(0.5 * d * a.y, 0.7, 0.5 * d * a.x),
                    0.04,
                );
            }
        }
    }
    if fence {
        let m = 30;
        for i in 0..m {
            let at = |k: usize| Vec2::from_angle(TAU * k as f32 / m as f32) * Vec2::new(27., 21.);
            let (p, q) = (at(i), at(i + 1));
            s.rod(
                OAK,
                Vec3::new(p.x, high(p) - 0.5, p.y),
                Vec3::new(p.x, high(p) + 2.4, p.y),
                0.1,
            );
            for v in [0.8, 1.6, 2.3] {
                s.rod(
                    [176, 166, 152],
                    Vec3::new(p.x, high(p) + v, p.y),
                    Vec3::new(q.x, high(q) + v, q.y),
                    0.04,
                );
            }
        }
        let (x, z) = (-4., 44.);
        let v = high(Vec2::new(x, z));
        s.block(WHITE, [x, z, 15., 8.], v - 1., v + 4.);
        s.ridged([186, 92, 66], [x, z, 16.4, 9.8], v + 3.9, 3.);
        for d in [-4.6, 0., 4.6] {
            door(s, [x + d, z + 4.], v, [1.3, 2.3]);
        }
        folk(s, &[(4., 24.), (6., 25.)], high(Vec2::new(5., 24.)));
    } else {
        for i in 0..6 {
            let p = Vec2::new(18. + 1.6 * i as f32, 16. + 1.5 * odd(i));
            s.boulder([136, 126, 112], p, y - 0.4, 0.8 + 0.5 * odd(i));
        }
    }
    wood(s, [110., 96.], 330, 13., high, |p| {
        (p / Vec2::new(31., 25.)).length() < 1. || p.x.abs() < 16. && p.y > 0. && p.y < 66.
    });
}

/// Bou Hedma: thorn trees, and something white standing under them, or not.
pub(super) fn hedma(s: &mut Site) {
    let phase = s.phase.unwrap_or("back");
    let high = |p: Vec2| {
        LOW + 0.6 + 24. * ease(-50., -92., p.y + 5. * (0.08 * p.x).sin()) + 0.5 * slow(p, 0.06)
    };
    ground(s, [112., 100.], [90, 80], high, |p, y, steep| {
        let c = mix([206, 172, 122], [176, 162, 102], 0.5 + 0.8 * slow(p, 0.06));
        let band = if (0.5 * y).sin() > 0. { 9 } else { -9 };
        mix(c, tone([186, 146, 112], band), 1.5 * steep - 0.2)
    });
    let n = if phase == "none" { 26 } else { 52 };
    for i in 0..n {
        let p =
            Vec2::from_angle(2.4 * i as f32) * Vec2::new(98., 62.) * ((i as f32 + 2.) / 54.).sqrt()
                + Vec2::new(0., 22.);
        if p.y < 84. && (p - Vec2::new(0., 24.)).length() > 13. {
            thorn(s, p, high(p), 5. + 2.4 * odd(i));
        }
    }
    if phase == "none" {
        for i in 0..s.steps(28, 18, 0) {
            let p = Vec2::new(-18. + 36. * odd(i), 14. + 20. * odd(i + 40));
            s.boulder(
                if i % 3 == 0 { [96, 82, 72] } else { WHITE },
                p,
                high(p),
                0.4,
            );
        }
        folk(s, &[(21., 24.)], high(Vec2::new(21., 24.)));
        return;
    }
    for i in 0..s.steps(if phase == "herd" { 34 } else { 10 }, 8, 0) {
        let p = Vec2::new(-24. + 48. * odd(i), 12. + 26. * odd(i + 50));
        beast(s, ORYX, p, 0.4 + 0.9 * odd(i + 90), high(p));
    }
    for i in 0..3 {
        let p = Vec2::new(28. + 5. * i as f32, 34. + 4. * odd(i));
        s.placed(p, i as f32, |s| {
            let v = LOW + 0.6;
            s.boulder([62, 56, 54], Vec2::ZERO, v + 1.1, 0.6);
            for z in [-0.2, 0.2] {
                s.rod(
                    [216, 142, 132],
                    Vec3::new(0., v - 0.2, z),
                    Vec3::new(0., v + 1.3, z),
                    0.07,
                );
            }
            s.rod(
                [216, 142, 132],
                Vec3::new(0.4, v + 1.7, 0.),
                Vec3::new(0.7, v + 2.8, 0.),
                0.07,
            );
            s.boulder([206, 136, 126], Vec2::new(0.75, 0.), v + 2.7, 0.14);
        });
    }
    if phase == "back" {
        for i in 0..4 {
            let p = Vec2::new(-34. + 4. * i as f32, 42.);
            s.block(
                [186, 152, 106],
                [p.x, p.y, 2.6, 1.3],
                high(p) - 0.2,
                high(p) + 1.9,
            );
            door(s, [p.x, p.y + 0.65], high(p) + 0.1, [1., 1.5]);
        }
        folk(
            s,
            &[(-34., 46.), (-31., 47.), (-25., 45.)],
            high(Vec2::new(-30., 46.)),
        );
    }
}
