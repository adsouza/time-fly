//! Four lots of water, and none of it stays where you put it.
use super::*;

const GREEN: Colour = [106, 138, 72];

/// The Mare d'Ounsolo. There's trees standing in it up to their knees, and they like it.
pub(super) fn ounsolo(s: &mut Site) {
    let fish = s.phase == Some("fish");
    let half = [112., 98.];
    let pond = |p: Vec2| {
        let q = (p - Vec2::new(0., 6.)) / Vec2::new(84., 40.);
        q.length() + 0.09 * (3. * q.y.atan2(q.x) + 0.6).sin()
    };
    let edge = if fish { 0.66 } else { 1. };
    let high = |p: Vec2| {
        LOW + 1.5 * ease(edge, edge + 0.3, pond(p))
            + (0.5 + 0.4 * slow(p, 0.06)) * ease(edge + 0.1, edge + 0.5, pond(p))
    };
    ground(s, half, [104, 90], high, |p, _, _| {
        let t = pond(p);
        if t < edge + 0.02 {
            return [118, 128, 102];
        }
        let sand = mix([218, 158, 106], [198, 132, 84], 0.5 + 0.8 * slow(p, 0.05));
        let mud = if fish { [142, 116, 88] } else { GREEN };
        mix(mud, sand, ease(edge, edge + 0.55, t))
    });
    for i in 0..s.steps(70, 70, 34) {
        let a = TAU * i as f32 / 70.;
        let r = 0.9 + 0.3 * odd(i);
        let p = Vec2::new(0., 6.) + Vec2::from_angle(a) * Vec2::new(84., 40.) * r;
        if inside(p, half, 0.92) && !(p.y > 28. && p.x.abs() < 26.) {
            thorn(s, p, high(p) - 0.2, 7. + 3. * odd(i + 9));
        }
    }
    thorn(s, Vec2::new(-34., 44.), high(Vec2::new(-34., 44.)), 11.);
    for i in 0..s.steps(40, 30, 0) {
        let q = Vec2::from_angle(2.4 * i as f32) * Vec2::new(44., 18.) * odd(i + 4).sqrt();
        let c: Colour = [WHITE, [122, 106, 96], [72, 66, 68]][i % 3];
        bird(s, c, q + Vec2::new(0., 4.), 6. * odd(i), LOW - 0.1, 0.5);
    }
    if fish {
        for i in 0..5 {
            canoe(
                s,
                Vec2::new(-34. + 17. * i as f32, 8. + 9. * (odd(i) - 0.5)),
                2. * odd(i),
                LOW + 0.05,
            );
        }
        for i in 0..6 {
            // You smoke a fish so it'll keep. Then it's got to go all the way to Téra on somebody's head.
            let p = Vec2::new(-20. + 8. * i as f32, 46. + 3. * odd(i));
            let y = high(p);
            s.post([172, 116, 82], p, &[(1.2, y - 0.3), (1.05, y + 1.)], 9);
            s.post([62, 52, 46], p, &[(1.15, y + 0.95), (1.15, y + 1.05)], 9);
            for k in 0..4 {
                s.block(
                    [172, 142, 112],
                    [p.x - 0.6 + 0.4 * k as f32, p.y, 0.16, 1.3],
                    y + 1.04,
                    y + 1.16,
                );
            }
            folk(s, &[(p.x + 1.9, p.y + 0.5)], y);
        }
        for i in 0..8 {
            let p = Vec2::new(-42. + 12. * i as f32, 64. + 7. * odd(i));
            if inside(p, half, 0.84) {
                hut(s, p, high(p) - 0.1, 2.5);
            }
        }
        for i in 0..9 {
            let p = Vec2::new(-74. + 15. * odd(i), 44. + 12. * odd(i + 7));
            cow(s, p, TAU * odd(i + 2), high(p), i);
        }
        return;
    }
    for i in 0..14 {
        let p = Vec2::new(-22. + 44. * odd(i), 48. + 16. * odd(i + 12));
        // Those are hartebeests. Their faces go on for ages.
        let b = Beast {
            coat: [188, 122, 74],
            size: [1.7, 1.25, 0.46],
            horns: 0.5,
        };
        beast(s, b, p, PI + TAU * 0.2 * odd(i), high(p));
    }
    for (x, z) in [(52., 54.), (55., 56.), (50., 58.)] {
        let p = Vec2::new(x, z);
        beast(s, LION, p, 3.3, high(p));
    }
    for i in 0..5 {
        let p = Vec2::new(-52. + 4. * i as f32, 52. + 4. * odd(i));
        let hog = Beast {
            coat: [112, 92, 82],
            size: [1.1, 0.72, 0.4],
            horns: 0.,
        };
        beast(s, hog, p, 0.4, high(p));
    }
}

/// A boat made of a lot of reeds tied together. It's got a nose that curls up.
fn reed_boat(s: &mut Site, p: Vec2, turn: f32, lo: f32, load: bool) {
    s.placed(p, turn, |s| {
        let c: Colour = [206, 182, 112];
        for z in [-0.55, 0., 0.55] {
            s.beam(
                c,
                Vec3::new(-3.4, lo + 0.3, z),
                Vec3::new(2.2, lo + 0.3, z),
                0.6,
            );
        }
        s.beam(
            c,
            Vec3::new(2., lo + 0.3, 0.),
            Vec3::new(3.6, lo + 1.3, 0.),
            0.7,
        );
        s.beam(
            tone(c, -16),
            Vec3::new(3.5, lo + 1.2, 0.),
            Vec3::new(4., lo + 2.5, 0.),
            0.4,
        );
        folk(s, &[(-2.4, 0.)], lo + 0.5);
        if load && s.near() {
            s.block([142, 102, 72], [0.3, 0., 1.6, 1.], lo + 0.5, lo + 1.1);
        }
    });
}

/// N'Guigmi, which was at the seaside. The water's at `+z`, when there's any.
pub(super) fn nguigmi(s: &mut Site) {
    let phase = s.phase.unwrap_or("lake");
    let half = [114., 100.];
    let shore = |p: Vec2| p.y - 12. - 7. * (0.05 * p.x).sin() - 3. * (0.13 * p.x).sin();
    let isle = |p: Vec2| ((p - Vec2::new(44., 64.)) / Vec2::new(26., 13.)).length();
    let wet = phase == "lake";
    let high = |p: Vec2| {
        let up = ease(0., -13., shore(p)) + ease(1., 0.75, isle(p));
        let bed = if wet { 0. } else { 0.45 + 0.3 * slow(p, 0.12) };
        let dune = 1.6 * ease(-30., -60., shore(p)) * (0.5 + 0.5 * slow(p, 0.06));
        LOW + bed + 1.8 * up.min(1.) + dune
    };
    ground(s, half, [114, 100], high, |p, _, _| {
        let t = shore(p);
        let sand = mix([238, 200, 142], [222, 172, 112], 0.5 + 0.8 * slow(p, 0.05));
        if t < 0. || isle(p) < 0.96 {
            return if wet {
                mix([136, 152, 84], sand, ease(0., -12., t))
            } else {
                sand
            };
        }
        match phase {
            "lake" => [96, 132, 132],
            "dry" => mix([226, 214, 190], [196, 176, 146], 0.5 + 0.9 * slow(p, 0.09)),
            _ => mix([196, 168, 126], [142, 142, 88], 0.5 + 0.9 * slow(p, 0.09)),
        }
    });
    for i in 0..26 {
        let p = Vec2::new(-78. + 20. * (i % 9) as f32, -24. - 17. * (i / 9) as f32);
        let p = p + Vec2::new(4. * odd(i) - 2., 4. * odd(i + 50) - 2.);
        if !inside(p, half, 0.82) {
            continue;
        }
        let y = high(p);
        if i % 3 == 0 {
            hut(s, p, y - 0.1, 2.8);
        } else {
            mudhouse(
                s,
                tone([214, 176, 132], (i % 4) as i32 * 7 - 10),
                [p.x, p.y, 9., 7.],
                y,
                3.1,
            );
        }
    }
    for (x, z) in [(-58., -12.), (6., -16.), (64., -18.)] {
        s.tree(Vec2::new(x, z), high(Vec2::new(x, z)) - 0.2, 9.);
    }
    match phase {
        "lake" => lake_day(s, &high),
        "dry" => {
            for i in 0..7 {
                // They've parked. They're waiting. It's been a few years.
                let p = Vec2::new(-64. + 21. * i as f32, 24. + 12. * odd(i));
                let q = Vec2::new(p.x + 1.2, p.y);
                s.beam(
                    [176, 152, 102],
                    Vec3::new(p.x - 3., high(p), p.y),
                    Vec3::new(p.x + 3., high(q) + 0.5, p.y + 1.6),
                    1.1,
                );
            }
            for i in 0..11 {
                let p = Vec2::new(-52. + 104. * odd(i), 46. + 26. * odd(i + 9));
                camel(s, p, 0.5 * odd(i), high(p));
            }
            folk(
                s,
                &[(-12., 14.), (-10., 15.), (20., 20.), (38., 30.)],
                high(Vec2::new(-10., 15.)),
            );
        }
        _ => {
            for i in 0..s.steps(150, 96, 40) {
                let p = Vec2::new(-100. + 200. * odd(i), 14. + 78. * odd(i + 200));
                if shore(p) > 4. && inside(p, half, 0.9) {
                    bush(s, p, high(p), 2.6 + 1.7 * odd(i + 3), i);
                }
            }
            for i in 0..9 {
                let p = Vec2::new(-36. + 9. * i as f32, 9. + 3. * odd(i));
                cow(s, p, 1.4, high(p), i);
            }
            folk(s, &[(-40., 6.), (30., 6.)], high(Vec2::new(-40., 6.)));
        }
    }
}

/// An ordinary day at the lake. The cows can swim. Nobody taught them, they just had to.
fn lake_day(s: &mut Site, high: &dyn Fn(Vec2) -> f32) {
    for i in 0..9 {
        let p = Vec2::new(-82. + 19. * i as f32, 34. + 15. * odd(i));
        if p.x < 30. || p.y < 44. {
            reed_boat(s, p, 2.6 * odd(i + 5), LOW - 0.1, i % 2 == 0);
        }
    }
    for i in 0..3 {
        let p = Vec2::new(-30. + 11. * i as f32, 17. + 2. * odd(i));
        reed_boat(s, p, 1.5, high(p), false);
    }
    for i in 0..10 {
        let p = Vec2::new(4. + 3.4 * i as f32, 44. + 2.2 * i as f32);
        cow(s, p, 0.5, LOW - 1.05, i);
    }
    for i in 0..s.steps(90, 50, 18) {
        let p = Vec2::new(-98. + 196. * odd(i), 26. + 60. * odd(i + 120));
        let near = ((p - Vec2::new(44., 64.)) / Vec2::new(26., 13.)).length();
        if (1. ..1.35).contains(&near) && inside(p, [114., 100.], 0.9) {
            s.post(
                [122, 146, 76],
                p,
                &[(0.5, LOW - 0.3), (0.9, LOW + 2.2), (0., LOW + 3.)],
                5,
            );
        }
    }
    for (x, z) in [(38., 62.), (48., 66.), (43., 68.)] {
        let p = Vec2::new(x, z);
        hut(s, p, high(p) - 0.1, 2.3);
    }
    for i in 0..16 {
        let p = Vec2::new(-58. + 104. * odd(i), 2. + 5. * odd(i + 31));
        folk(s, &[(p.x, p.y)], high(p));
    }
}

/// Madarounfa. There's ninety-nine saints, and some of them are in the lake, and they're fine about it. The lake's at `-z`.
pub(super) fn madarounfa(s: &mut Site) {
    let light = s.phase == Some("light");
    let half = [106., 94.];
    let shore = |p: Vec2| -p.y - 4. - 7. * (0.055 * p.x).sin();
    let high = |p: Vec2| {
        LOW + 1.4 * ease(1., -15., shore(p))
            + (0.3 + 0.3 * slow(p, 0.07)) * ease(-6., -26., shore(p))
    };
    ground(s, half, [98, 88], high, |p, _, _| {
        let t = shore(p);
        if t > 0. {
            return [112, 136, 112];
        }
        let sand = mix([206, 162, 108], [176, 136, 86], 0.5 + 0.8 * slow(p, 0.06));
        mix([132, 146, 82], sand, ease(0., -24., t))
    });
    let c: Colour = [162, 136, 118];
    let n = if light { 1 } else { 9 };
    for i in 0..n {
        // That one's fifteen metres, and nobody's fifteen metres, so it must be what he was like.
        let (p, l, w) = if i == 0 {
            (Vec2::new(0., 22.), 15., 5.)
        } else {
            let p = Vec2::new(
                -62. + 31. * ((i - 1) % 5) as f32,
                9. + 31. * ((i - 1) / 5) as f32,
            );
            (p + Vec2::new(4. * odd(i), 5. * odd(i + 4)), 6.5, 3.)
        };
        tomb(s, c, [p.x, p.y, l, w], high(p));
    }
    if !light {
        for (i, (x, z)) in [(-34., -14.), (10., -17.), (38., -15.)]
            .into_iter()
            .enumerate()
        {
            tomb(s, tone(c, -12), [x, z, 6. + i as f32, 3.], LOW + 0.2);
        }
    }
    for i in 0..s.steps(40, 40, 22) {
        let p = Vec2::new(-96. + 192. * odd(i), 42. + 42. * odd(i + 90));
        if inside(p, half, 0.88) && p.x.abs() > 9. {
            bush(s, p, high(p), 7. + 4. * odd(i + 3), i);
        }
    }
    for (x, z) in [(-22., 32.), (28., 34.)] {
        let p = Vec2::new(x, z);
        bush(s, p, high(p), 12., 3);
    }
    for i in 0..s.steps(44, 30, 0) {
        let q = Vec2::new(-74. + 148. * odd(i), -26. - 44. * odd(i + 61));
        if inside(q, half, 0.9) {
            let c: Colour = [WHITE, [226, 206, 196], [82, 76, 78]][i % 3];
            bird(s, c, q, 6. * odd(i), LOW - 0.1, [0.1, 0.1, 0.9][i % 3]);
        }
    }
    if light {
        // That's him. He comes as a light, and you wait and see where it sits down.
        let p = Vec2::new(0., 22.);
        let y = high(p);
        for (r, v) in [(0.9, 3.2), (0.3, 5.), (0.2, 5.8)] {
            s.boulder([255, 242, 178], p, y + v, r);
        }
        for i in 0..24 {
            let a = 0.2 + 2.8 * i as f32 / 24.;
            let q = p + Vec2::from_angle(a) * (11. + 2. * (i % 2) as f32);
            folk(s, &[(q.x, q.y)], high(q));
        }
        for i in 0..5 {
            let q = Vec2::new(-52. + 8. * i as f32, 24. + 7. * odd(i));
            hut(s, q, high(q) - 0.1, 2.4);
        }
        return;
    }
    for i in 0..3 {
        canoe(
            s,
            Vec2::new(-48. + 40. * i as f32, -34. - 6. * odd(i)),
            0.5 + i as f32,
            LOW + 0.05,
        );
    }
    for i in 0..18 {
        let q = Vec2::new(-16. + 32. * odd(i), 28. + 9. * odd(i + 9));
        folk(s, &[(q.x, q.y)], high(q));
    }
}

/// A rectangle of stones with a saint in. The head's at the end with the big one.
fn tomb(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y: f32) {
    for d in [-1., 1.] {
        s.block(c, [x, z + 0.5 * w * d, l, 0.6], y - 0.5, y + 0.6);
        s.block(c, [x + 0.5 * l * d, z, 0.6, w + 0.6], y - 0.5, y + 0.6);
    }
    s.block([226, 206, 166], [x, z, l - 0.6, w - 0.6], y - 0.5, y + 0.12);
    s.boulder(tone(c, 14), Vec2::new(x + 0.5 * l, z), y + 0.2, 0.7);
}

/// The Mare aux Hippopotames. It says on the sign what's in it.
pub(super) fn hippos(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [116., 100.];
    let pond = |p: Vec2| {
        let z = p.y - 2. - 9. * (0.03 * p.x).sin();
        ((z / 31.).powi(2) + (p.x / 101.).powi(4)).sqrt()
    };
    let high = |p: Vec2| {
        LOW + 1.5 * ease(0.96, 1.25, pond(p))
            + (0.6 + 0.4 * slow(p, 0.06)) * ease(1.1, 1.6, pond(p))
    };
    ground(s, half, [106, 92], high, |p, _, _| {
        let t = pond(p);
        if t < 0.97 {
            return [84, 116, 102];
        }
        let wood = mix([96, 126, 66], [142, 142, 78], 0.5 + 0.8 * slow(p, 0.05));
        mix([122, 152, 72], wood, ease(1., 1.4, t))
    });
    for i in 0..s.steps(190, 130, 62) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(106., 91.) * (0.28 + 0.7 * odd(i));
        let front = p.y > 30. && p.x.abs() < 34.;
        if pond(p) > 1.22 && !front && inside(p, half, 0.9) {
            bush(s, p, high(p), 8. + 5. * odd(i + 3), i);
        }
    }
    for (x, z) in [(-44., -50.), (40., -48.)] {
        let p = Vec2::new(x, z);
        bush(s, p, high(p), 15., 2);
    }
    for i in 0..if now { 13 } else { 17 } {
        let p = Vec2::new(-26. + 46. * odd(i), -11. + 24. * odd(i + 17));
        hippo(s, p, TAU * odd(i + 5), LOW);
    }
    let p = Vec2::new(18., 40.);
    hippo(s, p, 2.4, high(p));
    for i in 0..s.steps(120, 60, 0) {
        // Lilies. They go all round the edge, and there's a bird that can walk on them.
        let a = TAU * odd(i);
        let p = Vec2::from_angle(a) * Vec2::new(92., 30.) * (0.72 + 0.2 * odd(i + 40));
        let p = Vec2::new(p.x, p.y + 2. + 9. * (0.03 * p.x).sin());
        if pond(p) < 0.93 {
            s.post(
                [[112, 152, 82], [132, 166, 92], [236, 206, 216]][i % 3],
                p,
                &[(0.8, LOW - 0.1), (0.8, LOW + 0.07)],
                7,
            );
        }
    }
    for i in 0..14 {
        let p = Vec2::new(
            -82. + 164. * odd(i),
            24. + 4. * odd(i + 9) + 9. * (0.03 * (-82. + 164. * odd(i))).sin(),
        );
        bird(s, WHITE, p, 6. * odd(i), LOW - 0.1, 0.8);
    }
    if now {
        for i in 0..3 {
            let p = Vec2::new(36. + 9. * i as f32, 8. + 7. * odd(i));
            canoe(s, p, 2. + odd(i), LOW + 0.05);
        }
        for (x, z) in [(-16., 50.), (-5., 54.), (7., 51.)] {
            let p = Vec2::new(x, z);
            hut(s, p, high(p) - 0.1, 2.6);
        }
        folk(
            s,
            &[(-10., 42.), (-8., 43.), (-6., 42.), (-3., 43.5), (2., 43.)],
            high(Vec2::new(-6., 43.)),
        );
        return;
    }
    for (x, z, k) in [(-20., 46., 1.), (-27., 48., 0.9), (-14., 49., 0.5)] {
        let p = Vec2::new(x, z);
        elephant(s, p, 0.9, high(p), k);
    }
    for i in 0..5 {
        let p = Vec2::new(4. + 4. * i as f32, 54. + 4. * odd(i));
        ape(s, p, 1.1 * i as f32, high(p), 0.5, [142, 122, 76]);
    }
}
