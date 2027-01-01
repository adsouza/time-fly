//! A wall you could drive a cow along, a hut where all the words are kept, and a town that had dogs instead of an army.
use super::*;

/// How far out Sikasso's wall is, if you're standing on the hill.
const ROUND: [f32; 2] = [96., 84.];

/// Sikasso. The hill's in the middle, and the king made it himself. Well. He said to make it.
pub(super) fn sikasso(s: &mut Site) {
    let phase = s.phase.unwrap_or("siege");
    let hill = |p: Vec2| (p - Vec2::new(0., -14.)).length();
    let high = |p: Vec2| LOW + 0.9 + 21. * ease(50., 15., hill(p)) + 0.2 * slow(p, 0.07);
    ground(s, [112., 100.], [104, 94], high, |p, _, steep| {
        let soil = mix([206, 122, 82], [186, 142, 92], 0.5 + 0.8 * slow(p, 0.06));
        mix(
            soil,
            [136, 146, 82],
            if phase == "now" {
                ease(0.2, 0.7, steep)
            } else {
                0.
            },
        )
    });
    let y = LOW + 0.9;
    let c: Colour = [192, 122, 82];
    let n = 44;
    let at = |k: usize| Vec2::from_angle(TAU * k as f32 / n as f32) * Vec2::from(ROUND);
    for k in 0..n {
        // It's six metres at the bottom and two at the top, like a good cake.
        let (a, b) = (at(k), at(k + 1));
        let gate = k == 10 || k == 11;
        let hole = phase == "fell" && (k == 14 || k == 15);
        let left = phase != "now" || matches!(k, 2..=5 | 19..=22 | 31..=33);
        if gate || hole || !left {
            continue;
        }
        let h = if phase == "now" {
            2.2 + 1.8 * odd(k)
        } else {
            5.4
        };
        s.walling(tone(c, -8), [a, b], 5.4, [y - 1., y + 0.34 * h]);
        s.walling(c, [a, b], 3.6, [y - 1., y + 0.68 * h]);
        s.walling(tone(c, 8), [a, b], 2., [y - 1., y + h]);
        if phase != "now" && k % 4 == 0 {
            s.post(c, a, &[(3.8, y - 1.), (3., y + 6.6)], 10);
        }
    }
    for k in [10, 12] {
        if phase != "now" || k == 10 {
            s.post(tone(c, 6), at(k), &[(4., y - 1.), (3.2, y + 7.4)], 12);
        }
    }
    castle(s, high(Vec2::new(0., -14.)), phase);
    if phase != "now" {
        for i in 0..s.steps(46, 46, 24) {
            let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(80., 68.) * (0.72 + 0.26 * odd(i));
            if hill(p) > 50. && !(p.x.abs() < 9. && p.y > 0.) {
                hut(s, p, high(p) - 0.1, 2.5);
            }
        }
        for i in 0..s.steps(70, 40, 0) {
            let p = Vec2::from_angle(0.1 * TAU + 1.8 * odd(i))
                * Vec2::new(105., 93.)
                * (0.97 + 0.03 * odd(i + 80));
            folk(s, &[(p.x, p.y)], y - 0.2);
        }
        for i in 0..16 {
            let k = 6 + i;
            let p = at(k).lerp(at(k + 1), 0.5);
            if !(10..12).contains(&k) && !(phase == "fell" && (14..16).contains(&k)) {
                folk(s, &[(p.x, p.y)], y + 5.4);
            }
        }
    } else {
        for i in 0..s.steps(40, 40, 22) {
            let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(80., 68.) * (0.7 + 0.3 * odd(i));
            if hill(p) > 52. {
                s.block([212, 186, 152], [p.x, p.y, 9., 7.], y - 0.7, y + 3.2);
                s.ridged(TIN, [p.x, p.y, 9.8, 7.8], y + 3.1, 1.2);
            }
        }
    }
    if phase == "fell" {
        for (x, z) in [(-62., 77.), (-55., 80.)] {
            let p = Vec2::new(x, z);
            s.boulder(c, p * 0.96, y - 0.6, 2.4);
            s.boulder(tone(c, -12), p * 0.9, y - 0.6, 1.7);
        }
    }
}

/// On top of the hill: where he sat and said who was in trouble.
fn castle(s: &mut Site, y: f32, phase: &str) {
    let c: Colour = [206, 146, 102];
    let z = -14.;
    if phase == "fell" {
        s.rooms_left(c, [0., z, 15., 13.], [2, 2], 0.9, [y - 0.8, 3.2]);
        s.rod(
            OAK,
            Vec3::new(0., y - 0.3, z),
            Vec3::new(0., y + 12.4, z),
            0.13,
        );
        for (k, c) in [[52, 72, 142], [242, 242, 238], [206, 52, 52]]
            .into_iter()
            .enumerate()
        {
            s.block(c, [0.8 + k as f32, z, 1., 0.12], y + 10.3, y + 12.2);
        }
        return;
    }
    s.block(c, [0., z, 15., 13.], y - 1., y + 4.6);
    s.block(tone(c, 10), [0., z, 11., 9.], y + 4.5, y + 8.6);
    for (dx, dz) in [(-7., -6.), (7., -6.), (-7., 6.), (7., 6.)] {
        s.taper(
            tone(c, 6),
            [dx, z + dz, 2.8, 2.8],
            y - 1.,
            y + 6.2,
            [1.8, 1.8],
        );
    }
    s.taper(tone(c, 14), [0., z, 3., 3.], y + 8.5, y + 12.4, [1.6, 1.6]);
    for (w, v, d) in [(2., 0., 6.54), (1.4, 4.9, 4.54)] {
        s.light(DARK, Vec3::new(0., y + v, z + d), Vec2::Y, [w, 2.6], true);
    }
    folk(s, &[(-3., z + 8.4), (3., z + 8.4)], y - 0.3);
}

/// The Kamablon, in Kangaba. It's the smallest thing here and it's the one everybody whispers at.
pub(super) fn kamablon(s: &mut Site) {
    let phase = s.phase.unwrap_or("new");
    let high = |p: Vec2| LOW + 0.8 + 0.12 * slow(p, 0.12);
    ground(s, [50., 46.], [46, 42], high, |p, _, _| {
        mix([196, 112, 76], [212, 150, 104], 0.5 + 0.8 * slow(p, 0.1))
    });
    let y = LOW + 0.8;
    let tree = Vec2::new(-15., -17.);
    baobab(s, Vec3::new(tree.x, y - 0.4, tree.y), 13., 1.9, true);
    if phase == "charter" {
        // Everybody's got to sit down, because there's forty-four rules and the first ones are about being nice.
        for (r, n) in [(9., 20), (12., 27), (15., 34), (18., 40)] {
            for i in 0..n {
                let a = 0.2 + TAU * 0.94 * i as f32 / n as f32 + 0.25 * TAU;
                let p = Vec2::from_angle(a) * r;
                if p.y > -11. {
                    folk(s, &[(p.x, p.y)], y - 0.5);
                }
            }
        }
        for (x, r) in [(-3.4, 1.5), (3.4, 1.7)] {
            s.boulder([122, 92, 82], Vec2::new(x, -5.), y - 0.4, r);
        }
        s.block([142, 92, 62], [0., -3.4, 2.2, 1.8], y - 0.3, y + 0.7);
        s.figure([242, 236, 222], Vec2::new(0., -3.4), y + 0.7, 2.);
        for i in 0..4 {
            s.figure(
                [[196, 62, 52], [72, 92, 142], [226, 176, 72], [92, 132, 86]][i],
                Vec2::new(-1.9 + 1.3 * i as f32, 1.6),
                y,
                1.8,
            );
        }
        return;
    }
    let wall: Colour = [226, 206, 176];
    s.post(
        wall,
        Vec2::ZERO,
        &[(2.3, y - 0.6), (2.15, y + 2.5)],
        s.steps(22, 16, 10),
    );
    s.ring(tone(MUD, -14), Vec2::ZERO, [2.2, 3.1], y - 0.5, y + 0.58);
    s.patch(
        DARK,
        Vec3::new(0., y + 0.56, 2.26),
        Vec2::Y,
        [-0.5, 0.5],
        [0., 1.4],
    );
    for k in 0..s.steps(16, 0, 0) {
        // The pictures go on with your hands, and you've got to do them again every time.
        let a = TAU * (k as f32 + 0.5) / 16.;
        let c: Colour = [[156, 56, 42], [52, 44, 42], [232, 232, 226]][k % 3];
        let p = Vec2::from_angle(a) * 2.22;
        let q = Vec2::from_angle(a + 0.2) * 2.22;
        if p.y < 2. {
            s.rod(
                c,
                Vec3::new(p.x, y + 1., p.y),
                Vec3::new(q.x, y + 1.7, q.y),
                0.07,
            );
            s.rod(
                c,
                Vec3::new(q.x, y + 1., q.y),
                Vec3::new(p.x, y + 1.7, p.y),
                0.07,
            );
        }
    }
    if phase == "roof" {
        // They've got to get it all the way over without it touching. Nobody's breathing.
        for k in 0..14 {
            let d = Vec2::from_angle(TAU * k as f32 / 14.);
            s.rod(
                OAK,
                Vec3::new(3.1 * d.x, y + 2.2, 3.1 * d.y),
                Vec3::new(0., y + 5.2, 0.),
                0.07,
            );
        }
        for (r, v) in [(2.3, 3.), (1.3, 4.)] {
            s.ring(OAK, Vec2::ZERO, [r - 0.1, r], y + v, y + v + 0.1);
        }
        let p = Vec2::new(9., 5.);
        s.post(
            THATCH,
            p,
            &[(3.6, y + 1.9), (2., y + 3.6), (0.2, y + 5.2)],
            s.steps(20, 14, 10),
        );
        for k in 0..14 {
            let q = p + Vec2::from_angle(TAU * k as f32 / 14.) * 3.;
            folk(s, &[(q.x, q.y)], y);
        }
        for i in 0..44 {
            let a = 0.3 + 2.5 * (i % 22) as f32 / 22.;
            let p = Vec2::from_angle(a) * (18. + 2.4 * (i / 22) as f32);
            folk(s, &[(p.x, p.y)], y);
        }
    } else {
        s.post(
            THATCH,
            Vec2::ZERO,
            &[(3.6, y + 1.9), (2., y + 3.6), (0.2, y + 5.2)],
            s.steps(20, 14, 10),
        );
        folk(s, &[(4., 6.), (6., 5.), (-5., 7.)], y);
    }
    for i in 0..s.steps(16, 16, 10) {
        let a = 2.9 + 3.6 * i as f32 / 16.;
        let p = Vec2::from_angle(a) * Vec2::new(39., 35.) * (0.9 + 0.1 * (i % 2) as f32);
        if p.distance(tree) > 9. {
            hut(s, p, high(p) - 0.1, 2.4);
        }
    }
}

/// Azougui. The big cliff's at `+x`. Before the soldiers came it was called the City of Dogs, and that's because of the dogs.
pub(super) fn azougui(s: &mut Site) {
    let phase = s.phase.unwrap_or("fort");
    let edge = |p: Vec2| p.x - 76. - 6. * (0.05 * p.y).sin();
    let high = |p: Vec2| LOW + 1. + 30. * ease(0., 15., edge(p)) + 0.3 * slow(p, 0.06);
    ground(s, [112., 98.], [112, 98], high, |p, _, _| {
        let sand = mix([236, 176, 112], [222, 152, 92], 0.5 + 0.8 * slow(p, 0.05));
        mix(sand, [116, 86, 74], ease(-4., 5., edge(p)))
    });
    let y = LOW + 1.;
    let c: Colour = [150, 112, 90];
    match phase {
        "dogs" => dogs(s, &high),
        "fort" => {
            let (a, b) = (34., 27.);
            for (x, z, l, w) in [
                (0., -b, 2. * a, 2.),
                (-a, 0., 2., 2. * b),
                (a, 0., 2., 2. * b),
                (-19., b, 30., 2.),
                (19., b, 30., 2.),
            ] {
                s.block(c, [x, z, l, w], y - 1., y + 5.2);
            }
            for (x, z) in [
                (-a, -b),
                (a, -b),
                (-a, b),
                (a, b),
                (-5., b),
                (5., b),
                (0., -b),
            ] {
                s.taper(tone(c, -8), [x, z, 5., 5.], y - 1., y + 6.8, [4.2, 4.2]);
            }
            for (i, (x, z, l, w)) in [
                (-20., -17., 20., 9.),
                (8., -17., 24., 9.),
                (-24., 4., 9., 18.),
                (24., 2., 10., 20.),
                (0., 0., 14., 9.),
            ]
            .into_iter()
            .enumerate()
            {
                s.block(
                    tone(c, 12 - 5 * i as i32),
                    [x, z, l, w],
                    y - 0.8,
                    y + 3.4 + 0.3 * i as f32,
                );
                s.light(
                    DARK,
                    Vec3::new(x, y, z + 0.5 * w + 0.04),
                    Vec2::Y,
                    [1.2, 2.1],
                    false,
                );
            }
            for i in 0..8 {
                let p = Vec2::new(-40. + 6. * i as f32, 40. + 2. * odd(i));
                camel(s, p, 0.1, high(p));
            }
            folk(
                s,
                &[
                    (0., 31.),
                    (2., 33.),
                    (-2., 32.),
                    (-10., 12.),
                    (10., 14.),
                    (4., 18.),
                ],
                y,
            );
        }
        _ => {
            s.rooms_left(c, [0., 0., 68., 54.], [1, 1], 1.8, [y - 0.5, 1.5]);
            s.rooms_left(
                tone(c, 8),
                [-16., -12., 26., 20.],
                [3, 2],
                0.9,
                [y - 0.5, 1.2],
            );
            s.rooms_left(
                tone(c, -6),
                [15., -10., 22., 24.],
                [2, 3],
                0.9,
                [y - 0.5, 1.1],
            );
            for i in 0..s.steps(40, 26, 8) {
                let p = Vec2::new(-38. + 76. * odd(i), -30. + 60. * odd(i + 50));
                s.boulder(tone(c, -6), p, high(p) - 0.1, 0.35 + 0.4 * odd(i + 9));
            }
            folk(s, &[(-4., 12.), (-2., 14.), (6., 10.)], y);
            // That's him. He's in the box. The dogs wouldn't come near him, and then he died anyway.
            s.block(tone(c, 18), [-56., 40., 3., 3.], y - 0.5, y + 1.7);
            for i in 0..14 {
                let p = Vec2::new(-64. + 15. * odd(i), 31. + 17. * odd(i + 7));
                s.block(c, [p.x, p.y, 0.3, 0.8], high(p) - 0.3, high(p) + 0.8);
            }
            for i in 0..6 {
                let p = Vec2::new(30. + 8. * i as f32, 58. + 5. * odd(i));
                hut(s, p, high(p) - 0.1, 2.4);
            }
        }
    }
    for i in 0..s.steps(96, 64, 30) {
        // Twenty thousand. A man counted them, and then he had to have a lie down.
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(104., 91.) * (0.52 + 0.46 * odd(i));
        let clear = p.x.abs() < 42. && p.y.abs() < 48.;
        let tomb = phase == "now" && p.distance(Vec2::new(-56., 40.)) < 12.;
        if edge(p) < -6. && !clear && !tomb {
            palm(s, p, high(p), 7. + 4. * odd(i + 3));
        }
    }
}

/// The dogs. They did the hunting, and the guarding, and nobody did any sitting down.
fn dogs(s: &mut Site, high: &dyn Fn(Vec2) -> f32) {
    for i in 0..9 {
        let p = Vec2::new(-28. + 14. * (i % 5) as f32, -22. + 17. * (i / 5) as f32);
        hut(s, p, high(p) - 0.1, 2.6);
    }
    for i in 0..30 {
        let p = Vec2::new(-34. + 68. * odd(i), 14. + 26. * odd(i + 40));
        let coat: Colour = [[196, 142, 92], [92, 72, 60], [226, 206, 172]][i % 3];
        let dog = Beast {
            coat,
            size: [0.95, 0.66, 0.28],
            horns: 0.,
        };
        beast(s, dog, p, 0.5 * odd(i + 5), high(p));
    }
    for i in 0..7 {
        let p = Vec2::new(-36. + 9. * i as f32, 8. + 3. * odd(i));
        folk(s, &[(p.x, p.y)], high(p));
    }
    for i in 0..5 {
        // That's an antelope, and that one's the one who's noticed.
        let p = Vec2::new(44. + 5. * i as f32, 20. + 12. * odd(i));
        let b = Beast {
            coat: [232, 220, 196],
            size: [1.5, 1.1, 0.42],
            horns: 0.8,
        };
        beast(s, b, p, 0.2, high(p));
    }
}
