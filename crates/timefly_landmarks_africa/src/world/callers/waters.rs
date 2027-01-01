//! Three places that started at the edge of something: a spring, a lake that left, and a lake that didn't.
use super::*;

/// Gandhi's house at Phoenix, and the shed where they printed the newspaper. The front's at `+z`.
pub(super) fn phoenix(s: &mut Site) {
    let phase = s.phase.unwrap_or("again");
    let high = |p: Vec2| LOW + 0.4 + 6. * ease(50., -60., p.y) + 0.5 * slow(p, 0.06);
    ground(s, [108., 92.], [66, 56], high, |p, _, _| {
        let grass = mix([112, 132, 72], [152, 152, 86], 0.5 + 0.8 * slow(p, 0.07));
        let worn = if phase == "burnt" { 0.7 } else { 0.25 };
        mix(grass, [172, 116, 82], worn * (0.5 + 0.8 * slow(p, 0.11)))
    });
    let (home, press) = (Vec2::new(-12., -8.), Vec2::new(22., -4.));
    let (a, b) = (high(home), high(press));
    if phase == "burnt" {
        shell(s, [86, 76, 70], [home.x, home.y, 12., 8.], a - 0.4, 2.);
        shell(
            s,
            [176, 166, 152],
            [press.x, press.y, 20., 11.],
            b - 0.4,
            2.6,
        );
        for i in 0..7 {
            // There are sheets of iron lying about, and somebody's carrying one home.
            let p = home + Vec2::new(-10. + 20. * odd(i), 7. + 6. * odd(i + 10));
            s.block(
                [142, 116, 96],
                [p.x, p.y, 2., 1.1],
                high(p) - 0.1,
                high(p) + 0.16,
            );
        }
    } else {
        let iron = phase == "iron";
        let wall: Colour = if iron { IRON } else { [162, 186, 166] };
        let roof: Colour = if iron { [162, 166, 166] } else { [176, 92, 72] };
        house(s, [wall, roof], [home.x, home.y, 12., 8.], a, 3.);
        for x in [-6., -2., 2., 6.] {
            s.rod(
                OAK,
                Vec3::new(home.x + x, a - 0.3, home.y + 6.4),
                Vec3::new(home.x + x, a + 2.5, home.y + 6.4),
                0.1,
            );
        }
        s.beam(
            roof,
            Vec3::new(home.x - 6.6, a + 2.6, home.y + 5.4),
            Vec3::new(home.x + 6.6, a + 2.6, home.y + 5.4),
            0.3,
        );
        house(
            s,
            [if iron { IRON } else { [232, 226, 212] }, roof],
            [press.x, press.y, 20., 11.],
            b,
            3.6,
        );
        for i in 0..4 {
            let x = press.x - 8. + 4. * i as f32 + if i > 1 { 4. } else { 0. };
            s.patch(
                DARK,
                Vec3::new(x, b + 1.2, press.y + 5.52),
                Vec2::Y,
                [-0.7, 0.7],
                [0., 1.3],
            );
        }
    }
    match phase {
        "iron" => {
            for (i, x) in [-40., -34., -45., -38.].into_iter().enumerate() {
                let p = Vec2::new(x, 6. + 6. * i as f32);
                tent(s, [226, 218, 196], p, high(p));
            }
            folk(
                s,
                &[(14., 6.), (17., 7.), (24., 6.), (-12., 4.), (-36., 2.)],
                high(Vec2::new(0., 5.)),
            );
            for i in 0..3 {
                // Bundles of newspaper. Everybody folds. Even visitors fold.
                let p = Vec2::new(19. + 1.4 * i as f32, 4.);
                s.block(
                    [236, 232, 220],
                    [p.x, p.y, 0.9, 0.7],
                    high(p) - 0.1,
                    high(p) + 0.6,
                );
            }
        }
        "again" => folk(
            s,
            &[(-12., 2.), (-10.6, 3.), (22., 8.)],
            high(Vec2::new(0., 3.)),
        ),
        _ => folk(s, &[(0., 12.), (1.4, 13.)], high(Vec2::new(0., 12.))),
    }
    if phase != "iron" {
        for i in 0..s.steps(60, 60, 30) {
            let p =
                Vec2::from_angle(TAU * odd(i)) * Vec2::new(94., 78.) * (0.68 + 0.26 * odd(i + 80));
            let c = [
                [182, 166, 142],
                [152, 162, 166],
                [176, 112, 82],
                [132, 146, 122],
            ][i % 4];
            let v = high(p);
            s.block(c, [p.x, p.y, 4.4, 3.6], v - 0.6, v + 2.3);
            s.block(IRON, [p.x, p.y, 4.9, 4.1], v + 2.2, v + 2.4);
        }
    }
    bush(s, Vec2::new(0., -58.), high(Vec2::new(0., -58.)), 9., 4);
    wood(s, [102., 86.], 60, 7., high, |p| {
        let near = |q: Vec2, r: f32| (p - q).length() < r;
        near(home, 15.)
            || near(press, 18.)
            || near(Vec2::new(-39., 14.), 16.)
            || phase != "iron" && p.length() > 58.
    });
}

/// A Kuri cow. Her horns are full of nothing, and it's thought they help.
fn kuri(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    let b = Beast {
        coat: [238, 232, 220],
        size: [2.2, 1.45, 0.72],
        horns: 0.,
    };
    beast(s, b, p, turn, lo);
    if s.near() {
        s.placed(p, turn, |s| {
            for d in [-1., 1.] {
                let a = Vec3::new(1.3, lo + 1.7, 0.16 * d);
                let b = a + Vec3::new(0., 0.5, 0.42 * d);
                s.rod([226, 214, 186], a, b, 0.15);
                s.rod([206, 190, 158], b, b + Vec3::new(0., 0.5, -0.12 * d), 0.11);
            }
        });
    }
}

/// An island in Lake Chad, and then just a place.
pub(super) fn chad(s: &mut Site) {
    let wide = s.phase == Some("wide");
    let isle = |p: Vec2| {
        let q = (p - Vec2::new(6., -14.)) / Vec2::new(46., 30.);
        q.length() + 0.14 * slow(p, 0.13)
    };
    let pool =
        |p: Vec2| ((p - Vec2::new(-20., 46.)) / Vec2::new(34., 15.)).length() + 0.1 * slow(p, 0.2);
    let high = |p: Vec2| {
        if wide {
            LOW + 0.1 + 1.5 * ease(1.06, 0.72, isle(p))
        } else {
            LOW + 0.5 - 0.4 * ease(1.1, 0.9, pool(p))
                + 1.5 * ease(1.06, 0.72, isle(p))
                + 0.2 * slow(p, 0.1)
        }
    };
    ground(s, [124., 108.], [104, 90], high, |p, _, _| {
        let sand = mix([216, 196, 146], [186, 176, 112], 0.5 + 0.8 * slow(p, 0.12));
        let water = mix([112, 146, 142], [136, 162, 142], 0.5 + 0.7 * slow(p, 0.06));
        if wide {
            return if isle(p) < 0.98 { sand } else { water };
        }
        if pool(p) < 1. {
            return water;
        }
        let bed = mix([172, 162, 132], [142, 146, 86], 0.5 + 0.9 * slow(p, 0.08));
        mix(sand, bed, ease(0.9, 1.1, isle(p)))
    });
    let y = LOW + 1.6;
    for (x, z) in [(-4., -20.), (4., -25.), (13., -19.), (21., -24.)] {
        if wide || x > 3. {
            hut(s, Vec2::new(x, z), y, 2.3);
        }
    }
    for i in 0..s.steps(260, 130, 50) {
        // Papyrus: a stick with its hair done.
        let p = Vec2::new(6., -14.)
            + Vec2::from_angle(TAU * odd(i)) * Vec2::new(46., 30.) * (0.94 + 0.16 * odd(i + 300));
        if !wide && i % 3 != 0 || p.y > 4. && (p.x - 6.).abs() < 20. {
            continue;
        }
        let v = high(p);
        let h = 2.4 + 1.4 * odd(i + 600);
        let c: Colour = if wide { [122, 146, 76] } else { [176, 156, 96] };
        s.post(
            c,
            p,
            &[
                (0.06, v - 0.3),
                (0.05, v + 0.8 * h),
                (0.5, v + 0.96 * h),
                (0., v + h),
            ],
            5,
        );
    }
    if wide {
        for i in 0..11 {
            let p = Vec2::new(-52. + 4.2 * i as f32, 34. + 7. * odd(i));
            kuri(s, p, 0.1 - 0.2 * odd(i + 30), LOW - 0.75);
        }
        canoe(s, Vec2::new(-58., 28.), 0.1, LOW + 0.2);
        canoe(s, Vec2::new(40., 42.), 2.4, LOW + 0.2);
        canoe(s, Vec2::new(64., 10.), 1.2, LOW + 0.2);
        folk(s, &[(6., -8.), (8., -9.), (14., -12.)], y);
    } else {
        for i in 0..9 {
            let p = Vec2::new(-46. + 7. * i as f32, 24. + 8. * odd(i));
            kuri(s, p, 6. * odd(i + 30), high(p));
        }
        for (x, z, t) in [(40., 42., 2.4), (52., 30., 0.7)] {
            // Somebody's boat. It's just where they left it. It's everything else that's gone.
            let p = Vec2::new(x, z);
            let v = high(p);
            s.placed(p, t, |s| {
                let side = [
                    (-3.4, 0.),
                    (-2.6, 0.5),
                    (2.6, 0.5),
                    (3.4, 0.),
                    (2.6, -0.5),
                    (-2.6, -0.5),
                ];
                s.polygon([126, 112, 96], &side.map(Vec2::from), v - 0.1, v + 0.5);
            });
        }
        folk(s, &[(42., 38.), (-20., 20.)], high(Vec2::new(40., 38.)));
        for i in 0..14 {
            let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(96., 80.) * (0.62 + 0.3 * odd(i));
            thorn(s, p, high(p), 4. + 2. * odd(i + 5));
        }
    }
}

/// The beach at Gombe. The lake's at `+z`, and everything else is uphill.
pub(super) fn gombe(s: &mut Site) {
    let phase = s.phase.unwrap_or("huts");
    let shore = |p: Vec2| p.y - 34. - 4. * (0.04 * p.x).sin();
    let high = |p: Vec2| {
        let valley = ease(7., 30., (p.x + 6. + 0.2 * p.y).abs());
        let up = ease(18., -86., p.y);
        LOW + 0.1
            + 1.5 * ease(2., -5., shore(p))
            + (8. + 22. * valley) * up
            + 0.5 * slow(p, 0.08) * ease(0., -8., shore(p))
    };
    ground(s, [128., 112.], [100, 88], high, |p, _, steep| {
        let d = shore(p);
        if d > 0. {
            return mix([72, 132, 142], [42, 86, 116], d / 30.);
        }
        if d > -9. {
            return [216, 192, 146];
        }
        let green = mix([82, 116, 62], [146, 146, 82], 0.5 + 0.9 * slow(p, 0.05));
        mix(green, [156, 116, 82], steep - 0.5)
    });
    let y = high(Vec2::new(12., 16.));
    let hill = Vec2::new(-22., 10.);
    let v = high(hill);
    // A termite hill. You can't get in and they won't come out, so what you want's a stick.
    s.post(
        [176, 112, 76],
        hill,
        &[
            (1.9, v - 0.4),
            (1.5, v + 0.9),
            (0.6, v + 1.8),
            (0., v + 2.2),
        ],
        9,
    );
    for (i, a) in [0.4, 1.8, 3.3].into_iter().enumerate() {
        let p = hill + Vec2::from_angle(a) * 2.6;
        ape(
            s,
            p,
            a + PI,
            high(p),
            0.72 - 0.16 * (i / 2) as f32,
            [62, 56, 54],
        );
        if s.near() {
            let from = Vec3::new(p.x, high(p) + 0.5, p.y);
            let to = Vec3::new(hill.x, v + 1.1, hill.y);
            s.rod(
                [156, 166, 92],
                from.lerp(to, 0.25),
                from.lerp(to, 0.75),
                0.03,
            );
        }
    }
    match phase {
        "tent" => {
            s.ridged([214, 202, 166], [12., 16., 5.6, 4.], y - 0.1, 2.6);
            tent(
                s,
                [214, 202, 166],
                Vec2::new(20., 12.),
                high(Vec2::new(20., 12.)),
            );
            s.block(OAK, [7., 19., 1.6, 0.9], y - 0.2, y + 0.8);
            folk(s, &[(6., 20.4), (11., 20.), (-12., 14.)], y);
            canoe(s, Vec2::new(26., 36.5), 0.2, LOW + 0.3);
        }
        "huts" => {
            for (x, z) in [(10., 15.), (20., 12.), (30., 15.)] {
                let p = Vec2::new(x, z);
                house(s, [[186, 162, 126], IRON], [x, z, 7., 5.], high(p), 2.5);
            }
            for i in 0..5 {
                // That's where the bananas go. It's got a lid, because of the baboons. The baboons have worked out the lid.
                let p = Vec2::new(-12. + 2.2 * i as f32, 2.);
                s.block(
                    [156, 152, 142],
                    [p.x, p.y, 1.1, 0.9],
                    high(p) - 0.3,
                    high(p) + 0.7,
                );
                s.boulder([232, 202, 72], p, high(p) + 0.66, 0.2);
            }
            for i in 0..5 {
                let p = Vec2::new(-14. + 3.4 * i as f32, 6. + 3. * odd(i));
                ape(s, p, 4. + odd(i), high(p), 0.7, [62, 56, 54]);
            }
            folk(s, &[(8., 20.), (16., 18.), (2., 8.)], y);
            canoe(s, Vec2::new(26., 36.5), 0.2, LOW + 0.3);
        }
        _ => {
            for i in 0..4 {
                let p = Vec2::new(6. + 4. * i as f32, 8. + 5. * odd(i));
                ape(s, p, 5. * odd(i + 3), high(p), 0.7, [62, 56, 54]);
            }
        }
    }
    wood(s, [124., 108.], 230, 13., high, |p| {
        shore(p) > -10. || p.y > -6. && p.x > -32. && p.x < 42.
    });
}
