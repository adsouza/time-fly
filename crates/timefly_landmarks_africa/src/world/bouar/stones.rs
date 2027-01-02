//! Stones, mostly. Stones standing up, stones with antelopes on, and stones that used to be somebody's house.
use super::*;

/// Bouar. A heap of stones with more stones standing up in it. They go down to the stream end first, like a queue.
pub(super) fn bouar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [90., 76.];
    let heap = |p: Vec2| (p / Vec2::new(14., 9.)).length();
    let high = move |p: Vec2| {
        let side = ease(86., 58., p.length());
        LOW + side
            * (2.4 + 0.02 * p.x.min(0.).abs() + 1.3 * ease(1.1, 0.6, heap(p)) + 0.4 * slow(p, 0.07))
    };
    ground(s, half, [90, 76], high, |p, _, _| {
        let d = heap(p) + 0.06 * slow(p, 0.5);
        if d < 1.04 {
            return if now && slow(p, 0.3) > 0.1 {
                [136, 142, 82]
            } else {
                [166, 116, 86]
            };
        }
        let grass = mix([126, 148, 72], [176, 160, 92], 0.5 + 0.8 * slow(p, 0.05));
        mix([152, 126, 82], grass, ease(1., 1.5, d))
    });
    let c: Colour = [152, 144, 136];
    for i in 0..17 {
        let p = Vec2::new(-9. + 4.4 * (i % 5) as f32, -5.4 + 3.6 * (i / 5) as f32);
        let p = p + Vec2::new(1.6 * odd(i), 1.2 * odd(i + 20));
        let y = high(p);
        let tall = if i == 7 { 3.4 } else { 1. + 2. * odd(i + 40) };
        let c = tone(c, (22. * odd(i + 3)) as i32 - 11);
        if now && i % 6 == 4 {
            let a = 6. * odd(i);
            s.placed(p, a, |s| {
                s.taper(c, [0., 0., tall, 0.7], y - 0.2, y + 0.62, [0.8 * tall, 0.4]);
            });
            continue;
        }
        if !now && i == 12 {
            continue;
        }
        let rows = [
            (0.5, y - 0.4),
            (0.48, y + 0.5 * tall),
            (0.34, y + 0.85 * tall),
            (0.1, y + tall),
        ];
        s.post(c, p, &rows, 6);
    }
    for i in 0..s.steps(60, 34, 0) {
        let a = Vec2::from_angle(2.4 * i as f32) * (0.5 + 0.5 * odd(i)) * Vec2::new(13.6, 8.6);
        s.boulder(
            tone([166, 126, 102], (20. * odd(i)) as i32 - 10),
            a,
            high(a) - 0.2,
            0.3 + 0.2 * odd(i + 5),
        );
    }
    if now {
        folk(s, &[(4., 12.), (5.2, 12.4)], high(Vec2::new(5., 12.)));
        for i in 0..3 {
            let p = Vec2::new(-30. + 5. * i as f32, 24. + 4. * odd(i));
            cow(s, p, 5. * odd(i), high(p), i);
        }
    } else {
        // One on its way in, with a rope. Everybody's pulling except the one who's telling them to.
        let p = Vec2::new(-5., 12.);
        let y = high(p);
        let top = Vec3::new(-5., y + 1.9, 13.2);
        s.beam(c, Vec3::new(-5., y, 10.8), top, 0.9);
        s.rod([186, 156, 106], top, Vec3::new(-5., y + 0.9, 24.), 0.08);
        let crew: Vec<_> = (0..8)
            .map(|i| (-5. + 0.7 * ((i % 2) as f32 - 0.5), 17. + 0.95 * i as f32))
            .collect();
        folk(s, &crew, high(Vec2::new(-5., 20.)));
        folk(s, &[(-9., 14.)], high(Vec2::new(-9., 14.)));
        for (x, z) in [(38., -18.), (45., -10.), (36., -7.)] {
            let p = Vec2::new(x, z);
            hut(s, p, high(p), 2.4);
        }
    }
    wood(s, half, 60, 7., high, |p| {
        p.length() < 27. || slow(p, 0.05) > 0.4
    });
    let p = Vec2::new(-28., -26.);
    bush(s, p, high(p), 12., 1);
}

/// Lengo. It's a long flat rock, and it's got antelopes on, and knives with too many ends. You throw them. It doesn't
/// say at who.
pub(super) fn lengo(s: &mut Site) {
    let half = [150., 84.];
    let slab =
        |p: Vec2| (p.x / 108.).abs().powi(3) + (p.y / 19. + 0.3 * slow(p, 0.05)).abs().powi(3);
    let high = move |p: Vec2| {
        let side = ease(146., 120., p.x.abs()) * ease(80., 56., p.y.abs());
        LOW + side
            * (1.8 + 0.5 * ease(1.1, 0.9, slab(p)) + 0.3 * slow(p, 0.05) * ease(0.9, 1.4, slab(p)))
    };
    ground(s, half, [150, 84], high, |p, _, _| {
        let bare = ease(1.15, 0.9, slab(p));
        let grass = mix([112, 142, 66], [162, 152, 82], 0.5 + 0.8 * slow(p, 0.05));
        let rock = mix([126, 84, 72], [152, 104, 86], 0.5 + 0.8 * slow(p, 0.09));
        mix(grass, rock, bare)
    });
    let c: Colour = [212, 172, 142];
    let y = LOW + 2.3;
    if s.full() {
        for i in 0..8 {
            let p = Vec2::new(-62. + 17. * i as f32, -6. + 9. * odd(i));
            let k = if i == 3 { 1.5 } else { 1. + 0.3 * odd(i + 8) };
            s.placed(p, 0.3 * odd(i) - 0.15, |s| antelope(s, c, y, 1.6 * k));
        }
        for i in 0..26 {
            let p = Vec2::new(-80. + 160. * odd(i + 50), -11. + 22. * odd(i + 90));
            s.placed(p, 6. * odd(i), |s| {
                s.block(c, [0., 0., 1.9, 0.16], y, y + 0.06);
                s.block(c, [0.8, 0.42, 0.18, 0.9], y, y + 0.06);
                s.block(c, [0.3, -0.36, 0.18, 0.7], y, y + 0.06);
            });
        }
        for i in 0..14 {
            let p = Vec2::new(-76. + 152. * odd(i + 130), -11. + 22. * odd(i + 150));
            s.ring(c, p, [0.5, 0.66], y, y + 0.06);
            s.block(c, [p.x, p.y, 0.24, 0.24], y, y + 0.06);
        }
    }
    folk(s, &[(4., 7.), (5.2, 7.6), (-22., 4.)], y);
    wood(s, half, 130, 9., high, |p| {
        slab(p) < 1.6 || slow(p, 0.04) > 0.5
    });
    let p = Vec2::new(-26., -38.);
    bush(s, p, high(p), 14., 1);
}

/// An antelope, flat, the way you'd draw one if you only had a stone to do it with.
fn antelope(s: &mut Site, c: Colour, y: f32, k: f32) {
    let hi = y + 0.06;
    s.block(c, [0., 0., 1.1 * k, 0.44 * k], y, hi);
    for x in [-0.46, -0.3, 0.3, 0.46] {
        s.block(c, [x * k, 0.44 * k, 0.07 * k, 0.5 * k], y, hi);
    }
    s.block(c, [0.6 * k, -0.24 * k, 0.16 * k, 0.5 * k], y, hi);
    s.block(c, [0.74 * k, -0.44 * k, 0.36 * k, 0.16 * k], y, hi);
    s.block(c, [0.5 * k, -0.72 * k, 0.07 * k, 0.5 * k], y, hi);
}

/// Pendere-Sengue. They made iron here. You need a stream, and a fire, and somebody who doesn't mind blowing.
pub(super) fn iron(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [92., 76.];
    let brook = |p: Vec2| ((p.y - 18.) + 6. * (0.05 * p.x).sin()).abs();
    let high = move |p: Vec2| {
        let side = ease(88., 62., p.length());
        LOW + side * (2.6 - 2.2 * ease(7., 2., brook(p)) + 0.5 * slow(p, 0.06))
    };
    ground(s, half, [92, 76], high, |p, _, _| {
        if brook(p) < 2.2 {
            return [112, 142, 136];
        }
        let grass = mix([96, 136, 62], [136, 150, 76], 0.5 + 0.8 * slow(p, 0.05));
        mix(
            [172, 112, 82],
            grass,
            ease(15., 26., (p - Vec2::new(0., -4.)).length()),
        )
    });
    let heaps = [
        (-14., 2., 1.1),
        (-4., 6., 0.8),
        (16., 4., 1.3),
        (23., -3., 0.8),
    ];
    for (x, z, h) in heaps {
        let p = Vec2::new(x, z);
        let y = high(p);
        let c = if now { [92, 88, 76] } else { [66, 62, 66] };
        s.post(c, p, &[(2.4, y - 0.3), (1.4, y + 0.7 * h), (0., y + h)], 8);
    }
    if now {
        // Somebody's digging it all up again, very neatly, with string.
        for i in 0..3 {
            let p = Vec2::new(-8. + 8. * i as f32, -7.);
            let y = high(p);
            s.block([126, 82, 62], [p.x, p.y, 4., 4.], y - 0.3, y + 0.1);
            for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
                s.block(WHITE, [p.x + 2.1 * a, p.y + 2.1 * b, 0.1, 0.1], y, y + 0.6);
            }
            folk(s, &[(p.x + 0.6, p.y - 3.)], y);
        }
        for i in 0..5 {
            let p = Vec2::new(-34. + 15. * i as f32, -38. + 5. * odd(i));
            let y = high(p);
            s.block([186, 126, 96], [p.x, p.y, 7., 5.], y - 0.5, y + 2.6);
            s.ridged(TIN, [p.x, p.y, 7.8, 5.8], y + 2.5, 1.2);
        }
    } else {
        for (i, x) in [-7., 3., 11.].into_iter().enumerate() {
            let p = Vec2::new(x, -5. + 2. * odd(i));
            let y = high(p);
            let rows = [
                (0.9, y - 0.3),
                (0.8, y + 0.9),
                (0.45, y + 1.9),
                (0.3, y + 2.),
            ];
            s.post([166, 102, 76], p, &rows, 9);
            s.post(
                [246, 146, 62],
                p,
                &[(0.28, y + 1.9), (0.2, y + 2.1), (0., y + 2.7)],
                5,
            );
            folk(s, &[(x + 1.9, p.y + 0.6), (x - 1.8, p.y + 0.8)], y);
        }
        for (x, z) in [(-26., -22.), (-16., -28.), (18., -26.), (30., -20.)] {
            let p = Vec2::new(x, z);
            hut(s, p, high(p), 2.5);
        }
    }
    forest(s, half, if now { 30 } else { 90 }, high, |p| {
        brook(p) < 6. || p.length() < 40. || now && p.y < -20.
    });
    let p = Vec2::new(-46., 14.);
    giant(s, p, high(p), 31., 1);
}

/// The Tata at Ndele. It was the Sultan's, and he sold people. It's walls now, and the trees have got in.
pub(super) fn tata(s: &mut Site) {
    let half = [120., 100.];
    let high = |p: Vec2| {
        let side = ease(116., 78., p.length());
        LOW + side * (6. + 0.5 * slow(p, 0.05))
    };
    ground(s, half, [100, 84], high, |p, _, _| {
        mix([182, 126, 88], [132, 142, 76], 0.5 + 0.9 * slow(p, 0.045))
    });
    let c: Colour = [162, 122, 96];
    let y = LOW + 6.;
    let wall = |s: &mut Site, a: [f32; 2], b: [f32; 2], h: f32| {
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let n = ((b - a).length() / 7.).ceil() as usize;
        let on_x = (b - a).x.abs() > (b - a).y.abs();
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let p = a.lerp(b, t);
            let bit = odd((7.3 * p.x + 311. + 3.7 * p.y) as usize % 997);
            if bit < 0.16 {
                continue;
            }
            let l = (b - a).length() / n as f32 + 0.02;
            let size = if on_x {
                [p.x, p.y, l, 0.8]
            } else {
                [p.x, p.y, 0.8, l]
            };
            s.block(
                tone(c, (14. * bit) as i32 - 7),
                size,
                y - 1.4,
                y + h * (0.35 + 0.65 * bit),
            );
        }
    };
    wall(s, [-46., -34.], [46., -34.], 4.6);
    wall(s, [-46., 34.], [-3., 34.], 4.6);
    wall(s, [3., 34.], [46., 34.], 4.6);
    wall(s, [-46., -34.], [-46., 34.], 4.6);
    wall(s, [46., -34.], [46., 34.], 4.6);
    for (x, z, l, w) in [
        (-18., -14., 20., 12.),
        (12., -18., 12., 10.),
        (30., -4., 12., 14.),
        (-32., 12., 12., 12.),
        (12., 12., 14., 9.),
    ] {
        let (a, b) = (0.5 * l, 0.5 * w);
        wall(s, [x - a, z - b], [x + a, z - b], 3.6);
        wall(s, [x - a, z + b], [x + a, z + b], 3.6);
        wall(s, [x - a, z - b], [x - a, z + b], 3.6);
        wall(s, [x + a, z - b], [x + a, z + b], 3.6);
    }
    for (x, z, r) in [(6.4, 38., 2.4), (9.6, 39., 1.8), (13., 38., 2.1)] {
        s.boulder([146, 138, 130], Vec2::new(x, z), y - 0.9, r);
    }
    for i in 0..s.steps(40, 24, 0) {
        let p = Vec2::new(-42. + 84. * odd(i + 7), -30. + 60. * odd(i + 77));
        s.boulder(tone(c, -8), p, high(p) - 0.3, 0.4 + 0.4 * odd(i));
    }
    folk(s, &[(0., 42.), (1.4, 42.6)], high(Vec2::new(0., 42.)));
    wood(s, half, 90, 9., high, |p| {
        p.x.abs() < 50. && p.y.abs() < 40. && odd((p.x + 200.) as usize) < 0.8
            || slow(p, 0.05) > 0.5
    });
    let p = Vec2::new(-4., 2.);
    bush(s, p, high(p), 15., 1);
}
