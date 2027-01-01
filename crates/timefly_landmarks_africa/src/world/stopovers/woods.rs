//! Woods, and two holes with bones in them, and a bridge nobody made.
use super::*;

/// A red colobus monkey. She hasn't got any thumbs, and nobody likes to mention it.
fn colobus(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.full() {
        return;
    }
    s.placed(p, turn, |s| {
        s.boulder([182, 82, 56], Vec2::ZERO, lo + 0.1, 0.3);
        if s.near() {
            s.boulder([62, 56, 56], Vec2::new(0.14, 0.), lo + 0.46, 0.17);
            s.boulder([242, 238, 230], Vec2::new(0.08, 0.), lo + 0.58, 0.17);
            s.rod(
                [172, 92, 66],
                Vec3::new(-0.2, lo + 0.2, 0.),
                Vec3::new(-0.9, lo + 0.1, 0.1),
                0.05,
            );
        }
    });
}

/// The wood at Jozani, and the monkeys in it.
pub(super) fn jozani(s: &mut Site) {
    let fire = s.phase == Some("charcoal");
    let high = |p: Vec2| LOW + 0.5 + 0.5 * slow(p, 0.06);
    ground(s, [112., 98.], [62, 54], high, |p, _, _| {
        let c = mix([92, 116, 62], [136, 132, 82], 0.5 + 0.8 * slow(p, 0.07));
        mix(c, [176, 142, 106], ease(24., 10., p.length()) * 0.7)
    });
    let y = high(Vec2::ZERO);
    for i in 0..16 {
        let a = 2.4 * i as f32;
        let p = Vec2::from_angle(a) * (4. + 0.8 * i as f32);
        colobus(s, p, a + PI, high(p));
    }
    if fire {
        // That's how you make charcoal. You set fire to a heap and then you sit on it, nearly.
        s.post(
            [96, 76, 62],
            Vec2::new(0., -1.),
            &[(3., y - 0.3), (2.6, y + 1.), (1.3, y + 1.8), (0., y + 2.1)],
            10,
        );
        for i in 0..12 {
            let p = Vec2::new(0., -1.) + Vec2::from_angle(0.9 * i as f32) * (3.2 + 1.3 * odd(i));
            s.boulder(DARK, p, high(p) - 0.05, 0.18);
        }
        for x in [7., 8.4, 9.6] {
            let p = Vec2::new(x, -3.);
            s.post(
                [206, 186, 146],
                p,
                &[
                    (0.45, high(p) - 0.1),
                    (0.5, high(p) + 0.8),
                    (0.16, high(p) + 1.2),
                ],
                7,
            );
        }
        folk(s, &[(6.4, -1.4), (-5., -6.)], y);
        // The sign for the road. It says monkeys, and there's a picture, so the monkeys know.
        s.rod(
            OAK,
            Vec3::new(14., y - 0.3, 12.),
            Vec3::new(14., y + 2., 12.),
            0.08,
        );
        s.block([232, 202, 82], [14., 12.2, 1.4, 0.1], y + 1.3, y + 2.2);
    } else {
        let p = Vec2::new(20., 14.);
        let v = high(p);
        // A leopard. There used to be one. People still say they've seen it.
        s.placed(p, 2.6, |s| {
            s.block([206, 162, 92], [0., 0., 1.2, 0.36], v + 0.4, v + 0.8);
            s.boulder([206, 162, 92], Vec2::new(0.74, 0.), v + 0.62, 0.2);
            for (x, z) in [(-0.5, 0.13), (-0.5, -0.13), (0.5, 0.13), (0.5, -0.13)] {
                s.block([196, 152, 86], [x, z, 0.12, 0.12], v - 0.1, v + 0.45);
            }
            s.rod(
                [196, 152, 86],
                Vec3::new(-0.6, v + 0.7, 0.),
                Vec3::new(-1.4, v + 0.4, 0.1),
                0.05,
            );
        });
    }
    wood(s, [108., 94.], 300, 17., high, |p| {
        (p / Vec2::new(25., 20.)).length() < 1. || p.x.abs() < 9. && p.y > 0. && p.y < 70.
    });
}

/// Amani, up in the Usambaras: a flower, and then everything that came of it.
pub(super) fn amani(s: &mut Site) {
    let house = s.phase == Some("garden");
    let high = |p: Vec2| {
        LOW + 0.5
            + 15. * ease(26., -80., p.y) * (0.7 + 0.3 * (0.05 * p.x).sin())
            + 0.6 * slow(p, 0.07)
    };
    ground(s, [116., 100.], [84, 72], high, |p, _, _| {
        let c = mix([82, 116, 62], [116, 136, 72], 0.5 + 0.8 * slow(p, 0.07));
        if house && p.x > 22. && p.y > -10. && (1.5 * p.y).sin() > -0.2 {
            [66, 112, 56]
        } else {
            c
        }
    });
    let y = high(Vec2::new(0., 14.));
    let rock = Vec2::new(-14., 20.);
    for i in 0..5 {
        let p = rock + Vec2::new(1.9 * i as f32 - 3.6, 1.4 * odd(i));
        s.boulder(
            tone([126, 126, 116], (20. * odd(i)) as i32 - 10),
            p,
            high(p) - 0.5,
            1.2 + 0.7 * odd(i + 3),
        );
    }
    for i in 0..s.steps(26, 20, 0) {
        // They're violets. Your auntie's got one. It's come all the way from behind this rock.
        let p = rock + Vec2::new(-5. + 10. * odd(i + 10), 2.2 + 1.5 * odd(i + 40));
        s.boulder([92, 132, 82], p, high(p) - 0.05, 0.22);
        s.boulder([126, 92, 186], p, high(p) + 0.2, 0.13);
    }
    if house {
        let p = Vec2::new(0., -4.);
        let v = high(p);
        s.block(WHITE, [p.x, p.y, 24., 9.], v - 1.6, v + 6.6);
        s.ridged([166, 86, 66], [p.x, p.y, 27., 12.4], v + 6.5, 4.);
        s.block(
            [222, 216, 200],
            [p.x, p.y + 5.9, 24., 2.8],
            v + 3.2,
            v + 3.5,
        );
        for i in 0..7 {
            let x = -11.6 + 3.87 * i as f32;
            s.block(OAK, [x, p.y + 7.1, 0.3, 0.3], v - 0.8, v + 6.6);
            if i < 6 {
                for k in 0..2 {
                    let at = [x + 1.9, p.y + 4.5];
                    door(s, at, v + 3.5 * k as f32 + 0.1, [1.1, 2.2]);
                }
            }
        }
        folk(
            s,
            &[(-10., 16.), (-8.6, 15.), (4., 12.), (32., 8.), (40., 20.)],
            y,
        );
    } else {
        folk(s, &[(-12., 24.4), (-9., 25.)], y);
        tent(s, [222, 212, 182], Vec2::new(8., 20.), y);
    }
    wood(s, [112., 96.], 290, 18., high, |p| {
        (p - Vec2::new(-3., 14.)).length() < 24.
            || p.x.abs() < 17. && p.y > 0. && p.y < 74.
            || house && p.x > 16. && p.y > -14.
    });
}

/// A bone as long as a boat.
fn bone(s: &mut Site, p: Vec2, turn: f32, lo: f32, l: f32) {
    let c = [226, 212, 182];
    s.placed(p, turn, |s| {
        let (a, b) = (-0.5 * l, 0.5 * l);
        s.rod(
            c,
            Vec3::new(a, lo + 0.2, 0.),
            Vec3::new(b, lo + 0.2, 0.),
            0.09 * l,
        );
        s.boulder(c, Vec2::new(a, 0.), lo, 0.15 * l);
        s.boulder(c, Vec2::new(b, 0.), lo, 0.13 * l);
    });
}

/// Tendaguru: a hill with somebody very large in it.
pub(super) fn tendaguru(s: &mut Site) {
    let phase = s.phase.unwrap_or("left");
    let pits: &[(f32, f32, f32)] = match phase {
        "bones" => &[],
        _ => &[
            (-16., 12., 9.),
            (12., 18., 10.),
            (34., 2., 7.),
            (-42., 0., 7.),
        ],
    };
    let depth = if phase == "dig" { 3. } else { 1.5 };
    let high = |p: Vec2| {
        let hill =
            15. * (-((p - Vec2::new(0., -44.)) / Vec2::new(48., 28.)).length_squared() * 1.4).exp();
        let dug: f32 = pits
            .iter()
            .map(|&(x, z, r)| depth * ease(r, 0.72 * r, (p - Vec2::new(x, z)).length()))
            .sum();
        LOW + 3.8 + hill - dug + 0.4 * slow(p, 0.07)
    };
    ground(s, [122., 106.], [98, 86], high, |p, _, steep| {
        let c = mix([132, 136, 76], [176, 156, 96], 0.5 + 0.8 * slow(p, 0.06));
        let near = pits
            .iter()
            .map(|&(x, z, r)| ease(1.3 * r, r, (p - Vec2::new(x, z)).length()))
            .fold(0., f32::max);
        let fresh = if phase == "dig" { 1. } else { 0.25 };
        mix(c, [192, 142, 112], (near * fresh).max(steep - 0.5))
    });
    let y = LOW + 3.8;
    match phase {
        "bones" => {
            bone(s, Vec2::new(-4., 14.), 0.5, high(Vec2::new(-4., 14.)), 2.2);
            bone(s, Vec2::new(2., 18.), 2.2, high(Vec2::new(2., 18.)), 1.4);
            folk(s, &[(-2., 17.), (-5., 17.4), (4., 15.)], y);
            tent(
                s,
                [226, 214, 182],
                Vec2::new(18., 24.),
                high(Vec2::new(18., 24.)),
            );
        }
        "dig" => {
            for (k, &(x, z, r)) in pits.iter().enumerate() {
                for i in 0..4 {
                    let p =
                        Vec2::new(x, z) + Vec2::from_angle(1.9 * i as f32 + k as f32) * 0.42 * r;
                    bone(
                        s,
                        p,
                        odd(i + 9 * k) * 6.,
                        high(p),
                        1. + 1.4 * odd(i + 5 * k),
                    );
                    let q = Vec2::new(x, z) + Vec2::from_angle(1.5 * i as f32) * 0.62 * r;
                    folk(s, &[(q.x, q.y)], high(q));
                }
                s.ridged(
                    THATCH,
                    [x, z - 0.9 * r - 2., 6., 3.4],
                    high(Vec2::new(x, z - 0.9 * r - 2.)) + 1.6,
                    1.3,
                );
                for d in [-2.6, 2.6] {
                    let p = Vec2::new(x + d, z - 0.9 * r - 2.);
                    s.rod(
                        OAK,
                        Vec3::new(p.x, high(p) - 0.4, p.y),
                        Vec3::new(p.x, high(p) + 1.8, p.y),
                        0.1,
                    );
                }
            }
            for i in 0..s.steps(24, 14, 0) {
                // They carried it all to the sea, on their heads. It took four days. It took five thousand goes.
                let p = Vec2::new(-52. + 4.4 * i as f32, 42. + 5. * (0.3 * i as f32).sin());
                let v = high(p);
                folk(s, &[(p.x, p.y)], v);
                s.block([222, 212, 192], [p.x, p.y, 1., 0.4], v + 1.66, v + 1.96);
            }
        }
        _ => {
            folk(s, &[(4., 30.)], high(Vec2::new(4., 30.)));
            bone(s, Vec2::new(-15., 12.), 1., high(Vec2::new(-15., 12.)), 1.2);
        }
    }
    wood(s, [118., 102.], 150, 9., high, |p| {
        p.y > -14. && p.y < 52. && p.x.abs() < if phase == "left" { 20. } else { 54. }
    });
}

/// The cave at Taforalt. It looks out along `+z`.
pub(super) fn taforalt(s: &mut Site) {
    let camp = s.phase == Some("camp");
    let high = |p: Vec2| {
        let room = 7. * ease(19., 15., p.x.abs());
        let back = ease(-8. - room, -16. - room + 1.6 * (0.15 * p.x).sin(), p.y);
        LOW + 1.6 + 20. * back - 1.2 * ease(6., 50., p.y) + 0.5 * slow(p, 0.09)
    };
    ground(s, [112., 98.], [106, 92], high, |p, y, steep| {
        let c = mix([142, 142, 86], [186, 166, 116], 0.5 + 0.8 * slow(p, 0.07));
        let band = if (1.1 * y).sin() > 0. { 8 } else { -8 };
        mix(c, tone([206, 176, 142], band), 1.8 * steep - 0.3)
    });
    let y = LOW + 1.7;
    let c: Colour = [212, 182, 148];
    for x in [-17., 17.] {
        s.taper(tone(c, -8), [x, -11., 7., 11.], y - 1., y + 6.4, [5., 10.]);
    }
    s.block(DARK, [0., -15., 32., 2.], y - 1., y + 8.);
    s.taper(c, [0., -11.4, 40., 11.], y + 6., y + 16., [30., 9.]);
    for (i, x) in [-9., -3., 5., 10.].into_iter().enumerate() {
        s.boulder(
            tone(c, -12),
            Vec2::new(x, -7.6),
            y + 5.2,
            1.3 + 0.4 * odd(i),
        );
    }
    if camp {
        for i in 0..3 {
            let p = Vec2::new(-8. + 7. * i as f32, -3.);
            s.boulder(DARK, p, high(p) - 0.1, 0.5);
            s.boulder([232, 132, 56], p, high(p) + 0.2, 0.3);
        }
        for i in 0..s.steps(70, 40, 0) {
            // Snails. Nobody's cleared up. Nobody's going to clear up for fifteen thousand years.
            let p = Vec2::new(-13. + 26. * odd(i), -2. + 7. * odd(i + 90));
            s.boulder([232, 222, 200], p, high(p) - 0.05, 0.14);
        }
        folk(
            s,
            &[
                (-10., -2.),
                (-6., -2.),
                (-2., -4.),
                (1., -1.4),
                (6., -2.),
                (9., 3.),
                (-4., 4.),
            ],
            y,
        );
        for (x, z) in [(12., -5.), (13.4, -4.)] {
            s.boulder([166, 92, 66], Vec2::new(x, z), y - 0.1, 0.6);
        }
    } else {
        for i in 0..5 {
            for k in 0..3 {
                let at = [-9. + 4.4 * i as f32, -6.4 + 3.6 * k as f32, 3.4, 2.8];
                let v = high(Vec2::new(at[0], at[1]));
                s.block([176, 146, 116], at, v - 0.4, v + 0.24);
            }
        }
        for i in 0..6 {
            let x = -11.4 + 4.4 * i as f32;
            s.rod(
                WHITE,
                Vec3::new(x, y + 0.5, -8.),
                Vec3::new(x, y + 0.5, 3.),
                0.04,
            );
        }
        folk(s, &[(-6., -3.), (2., 0.), (7., -4.), (12., 6.)], y);
        tent(
            s,
            [226, 216, 190],
            Vec2::new(22., 12.),
            high(Vec2::new(22., 12.)),
        );
        for x in [14., 16.] {
            s.block(OAK, [x, 6., 1.4, 0.9], y - 0.4, y + 0.7);
        }
    }
    wood(s, [108., 94.], 110, 8., high, |p| {
        p.y > -20. && p.y < 42. && p.x.abs() < 30.
    });
}

/// God's Bridge at Akchour. The river goes along `z`, and the bridge goes the other way, by itself.
pub(super) fn akchour(s: &mut Site) {
    let walk = s.phase == Some("walk");
    let bend = |z: f32| 3.4 * (0.07 * z).sin();
    let off = |p: Vec2| (p.x - bend(p.y)).abs();
    let high = |p: Vec2| {
        let wall = ease(9., 19. + 2.4 * (0.2 * p.y).sin(), off(p));
        let hill = ease(19., 110., off(p));
        LOW + 0.2 + 1. * ease(4., 6.4, off(p)) + 34. * wall + 15. * hill + 0.6 * slow(p, 0.09)
    };
    ground(s, [118., 104.], [118, 104], high, |p, y, steep| {
        if off(p) < 4.8 {
            return mix([96, 156, 146], [122, 176, 162], 0.5 + 0.6 * slow(p, 0.2));
        }
        let c = mix([92, 122, 66], [156, 146, 92], 0.5 + 0.8 * slow(p, 0.07));
        let band = if (0.9 * y).sin() > 0. { 8 } else { -8 };
        mix(c, tone([192, 122, 86], band), 1.5 * steep - 0.3)
    });
    let top = LOW + 35.;
    let rock: Colour = [196, 126, 90];
    // An arch, in slices. There's nothing holding the middle up except the two ends, and nothing's holding them.
    let n = 12;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32 * 2. - 1.;
        let under = top - 7. - 11. * t.abs().powf(2.4);
        s.taper(
            tone(rock, (16. * odd(i)) as i32 - 8),
            [21. * t, 0., 42. / n as f32 + 0.3, 9. + 5. * t * t],
            under,
            top + 1.4 * t * t,
            [42. / n as f32 + 0.3, 7. + 4. * t * t],
        );
    }
    if walk {
        for i in 0..9 {
            let z = 44. - 5. * i as f32;
            let p = Vec2::new(bend(z) + 6.8, z);
            folk(s, &[(p.x, p.y)], high(p));
        }
        for i in 0..5 {
            // Macaques. They'd like to know what's in the bag.
            let p = Vec2::new(-8. + 3.6 * i as f32, -0.6 + 1.2 * odd(i));
            s.boulder([166, 136, 96], p, top - 0.1, 0.36);
            s.boulder([176, 146, 106], p + Vec2::new(0.2, 0.), top + 0.4, 0.2);
        }
    } else {
        for i in 0..3 {
            let p = Vec2::new(-6. + 5. * i as f32, 0.4);
            s.boulder([166, 136, 96], p, top - 0.1, 0.36);
            s.boulder([176, 146, 106], p + Vec2::new(0.2, 0.), top + 0.4, 0.2);
        }
    }
    wood(s, [114., 100.], 230, 9., high, |p| {
        off(p) < 23. || p.y.abs() < 9. && off(p) < 30.
    });
}
