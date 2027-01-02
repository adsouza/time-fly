//! Islands, and one place by a river that isn't there any more.
use super::*;

/// Venn's Town. It was a school up in the clouds. The children had been taken off slave ships, and somebody thought,
/// right, you'd better have a bed and some sums.
pub(super) fn venn(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [150., 84.];
    let high = |p: Vec2| {
        let drop = 20. * ease(-84., -136., p.x) + 16. * ease(40., 76., p.y.abs());
        LOW + 15. - drop.min(15.) + 0.5 * slow(p, 0.05) * ease(26., 40., p.y.abs())
    };
    ground(s, half, [124, 70], high, |p, _, steep| {
        if steep > 0.5 {
            return mix([82, 112, 62], [122, 106, 76], 0.5 + 0.8 * slow(p, 0.05));
        }
        if p.y.abs() < 3.4 && p.x > -76. {
            return [186, 142, 106];
        }
        mix([112, 142, 72], [136, 152, 82], 0.5 + 0.8 * slow(p, 0.04))
    });
    let y = LOW + 15.;
    let wall: Colour = [212, 196, 172];
    // Boys that side and girls this side. They're each as long as a whale.
    let blocks = [
        [-14., -16., 30.5, 7.6],
        [-14., 16., 30.5, 7.6],
        [24., -15., 14., 7.],
        [26., 15., 11., 8.],
        [56., -14., 12., 9.],
    ];
    for (i, [x, z, l, w]) in blocks.into_iter().enumerate() {
        if now {
            for side in [-1., 1.] {
                let long = [x, z + side * 0.5 * w, l, 0.6];
                let short = [x + side * 0.5 * l, z, 0.6, w];
                s.broken([142, 136, 116], long, y - 0.6, 1.4 + odd(i));
                s.broken([142, 136, 116], short, y - 0.6, 1.3 + odd(i + 4));
            }
            s.block([126, 132, 92], [x, z, l - 0.6, w - 0.6], y - 0.4, y + 0.62);
            continue;
        }
        s.block(wall, [x, z, l, w], y - 0.8, y + 3.1);
        s.ridged(THATCH, [x, z, l + 1.4, w + 1.6], y + 3., 2.9);
        if s.near() {
            let face = z - z.signum() * (0.5 * w + 0.04);
            for k in 0..(l / 3.) as usize {
                let u = x - 0.5 * l + 1.5 + 3. * k as f32;
                let door = k == (l / 6.) as usize;
                let (lo, hi) = if door { (0., 2.2) } else { (1., 2.2) };
                s.block([92, 112, 96], [u, face, 1., 0.1], y + lo, y + hi);
            }
        }
    }
    if now {
        // You have to stand here. The Queen of England stood here and had a cup of tea, and then it rained.
        let x = -86.;
        let lo = high(Vec2::new(x, 0.));
        s.block([152, 122, 92], [x, 0., 11., 11.], lo - 3., y + 0.75);
        for (dx, dz) in [
            (-4.6, -4.6),
            (4.6, -4.6),
            (-4.6, 4.6),
            (4.6, 4.6),
            (-4.6, 0.),
            (4.6, 0.),
        ] {
            let p = Vec2::new(x + dx, dz);
            s.post(OAK, p, &[(0.2, y + 0.6), (0.18, y + 3.6)], 6);
        }
        s.taper(THATCH, [x, 0., 13., 13.], y + 3.4, y + 7., [3., 0.4]);
        folk(s, &[(x - 3.4, 1.), (x - 3.4, -1.), (-40., 1.)], y + 0.75);
    } else {
        let mut all: Vec<_> = (0..14)
            .map(|i| (-24. + 2.6 * i as f32, -4. + 8. * odd(i)))
            .collect();
        all.push((-30., 0.));
        folk(s, &all, y);
        for i in 0..s.steps(40, 24, 0) {
            // That's vanilla. It goes up a stick and it smells like a cake.
            let p = Vec2::new(66. + 4.5 * (i % 8) as f32, 8. + 6. * (i / 8) as f32);
            let y = high(p);
            s.post([106, 142, 72], p, &[(0.35, y - 0.3), (0.3, y + 1.7)], 5);
        }
    }
    wood(s, half, 260, if now { 15. } else { 12. }, high, |p| {
        (p.y.abs() < 25. && p.x > -74. && p.x < 84.)
            || (p.x < -80. && p.y.abs() < 32.)
            || (!now && p.x > 60. && p.y > 0. && p.y < 42.)
    });
    // And one that's always taller than the rest.
    let p = Vec2::new(40., -33.);
    bush(s, p, y - 0.3, 19., 2);
}

/// Silhouette Island. Mr Dauban owned all of it, and when they died they had a little temple, made of iron, by the sea.
/// The tortoises are older than it is.
pub(super) fn silhouette(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [96., 88.];
    let shore = |p: Vec2| 30. - p.x + 7. * (0.03 * p.y).sin() + 3. * slow(p, 0.04);
    let high = move |p: Vec2| {
        let d = shore(p);
        let land = 2.4 * ease(0., 22., d) + 20. * ease(54., 104., d) * ease(86., 50., p.y.abs());
        LOW + land + 0.3 * slow(p, 0.06) * ease(8., 30., d)
    };
    ground(s, half, [96, 88], high, |p, _, _| {
        let d = shore(p);
        if d < 0. {
            return mix([112, 196, 192], [62, 142, 172], ease(0., -46., d));
        }
        if d < 15. {
            return [244, 228, 192];
        }
        mix([112, 146, 76], [142, 156, 86], 0.5 + 0.8 * slow(p, 0.05))
    });
    let at = Vec2::new(-8., 0.);
    let y = high(at);
    let c: Colour = if now {
        [238, 236, 226]
    } else {
        [246, 242, 232]
    };
    s.placed(at, 0., |s| {
        for i in 0..3 {
            let i = i as f32;
            s.block(
                tone([196, 186, 172], 6 * i as i32),
                [0., 0., 9.4 - 0.9 * i, 7.4 - 0.9 * i],
                y - 1.2,
                y + 0.6 + 0.28 * i,
            );
        }
        let lo = y + 1.16;

        s.block(tone(c, -12), [-0.5, 0., 5., 4.], lo - 0.1, lo + 3.7);
        s.block([92, 112, 106], [2.03, 0., 0.12, 1.5], lo, lo + 2.7);
        for (x, z) in [
            (3.2, -2.3),
            (3.2, -0.85),
            (3.2, 0.85),
            (3.2, 2.3),
            (-3.2, -2.3),
            (-3.2, 2.3),
        ] {
            s.block(tone(c, -4), [x, z, 0.7, 0.7], lo - 0.1, lo + 0.25);
            let p = Vec2::new(x, z);
            s.post(
                c,
                p,
                &[(0.26, lo + 0.2), (0.21, lo + 3.4)],
                s.steps(12, 9, 6),
            );
            s.block(tone(c, 4), [x, z, 0.64, 0.64], lo + 3.36, lo + 3.7);
        }
        s.block(tone(c, 2), [0., 0., 7.4, 5.6], lo + 3.66, lo + 4.3);
        s.taper(
            tone(c, -8),
            [0., 0., 7.8, 6.],
            lo + 4.26,
            lo + 5.7,
            [7.7, 0.2],
        );
    });
    for i in 0..s.steps(40, 30, 14) {
        let p = Vec2::new(-72. + 92. * odd(i), -66. + 132. * odd(i + 50));
        if p.distance(at) < 11. || (p.y.abs() < 9. && p.x > at.x) || shore(p) < 13. {
            continue;
        }
        palm(s, p, high(p), 8. + 4. * odd(i));
    }
    // Giant tortoises. This one's a hundred and seventy, and he's having a sit down.
    for i in 0..if now { 7 } else { 3 } {
        let p = Vec2::new(-2. + 3. * i as f32, 9. + 7. * odd(i));
        tortoise(s, p, 6. * odd(i), high(p));
    }
    if now {
        folk(s, &[(4., 2.), (5., -1.)], high(Vec2::new(4., 0.)));
    } else {
        folk(
            s,
            &[(4., 2.), (6., 3.), (5., -2.), (12., 4.)],
            high(Vec2::new(6., 0.)),
        );
        for i in 0..s.steps(12, 12, 0) {
            let p = Vec2::new(6. + 3. * (i % 4) as f32, -18. - 3. * (i / 4) as f32);
            let y = high(p);
            s.post([142, 102, 72], p, &[(0.9, y - 0.2), (0., y + 0.9)], 7);
        }
    }
    wood(s, half, 70, 9., high, |p| {
        shore(p) < 48. || p.distance(at) < 14. || p.y.abs() > 62.
    });
    let p = Vec2::new(-46., 6.);
    bush(s, p, high(p), 29., 1);
}

/// A tortoise as big as a bath.
fn tortoise(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        let c: Colour = [92, 84, 72];
        for (x, z) in [(-0.45, -0.38), (0.45, -0.38), (-0.45, 0.38), (0.45, 0.38)] {
            s.block([112, 104, 90], [x, z, 0.26, 0.26], lo - 0.1, lo + 0.4);
        }
        let shell = [
            (0.72, lo + 0.26),
            (0.66, lo + 0.55),
            (0.36, lo + 0.86),
            (0., lo + 0.95),
        ];
        s.post(c, Vec2::ZERO, &shell, 10);
        let neck = Vec3::new(0.6, lo + 0.45, 0.);
        s.rod([112, 104, 90], neck, neck + Vec3::new(0.5, 0.3, 0.), 0.12);
    });
}

/// Farenya. There's a bit of a wall. People were sold from here, and it was against the law by then, so they came up
/// the river where nobody'd look. So now we look.
pub(super) fn farenya(s: &mut Site) {
    let half = [110., 96.];
    let bank = |p: Vec2| 50. - p.y + 6. * slow(p, 0.03);
    let high = move |p: Vec2| {
        LOW + 4.2 * ease(0., 26., bank(p)) + 0.5 * slow(p, 0.05) * ease(10., 30., bank(p))
    };
    ground(s, half, [92, 80], high, |p, _, _| {
        let d = bank(p);
        if d < 0. {
            return [116, 126, 102];
        }
        if d < 8. {
            return [132, 112, 88];
        }
        mix([112, 142, 72], [156, 132, 86], 0.5 + 0.8 * slow(p, 0.05))
    });
    let y = high(Vec2::new(0., -4.));
    let stone: Colour = [146, 128, 108];
    for (x, z, l, w, h) in [
        (0., -14., 26., 0.9, 2.6),
        (-13., -6., 0.9, 16., 1.9),
        (13., -8., 0.9, 12., 2.9),
        (-5., 2., 15., 0.9, 1.2),
        (3., -8., 0.8, 11., 1.5),
        (36., -12., 9., 0.8, 1.5),
        (32., -8., 0.8, 8., 1.1),
    ] {
        s.broken(stone, [x, z, l, w], y - 0.8, h + 0.8);
    }
    for i in 0..s.steps(24, 16, 6) {
        let p = Vec2::new(-16. + 34. * odd(i), -12. + 20. * odd(i + 40));
        let y = high(p);
        s.block(
            tone(stone, (i % 3) as i32 * 7 - 8),
            [p.x, p.y, 0.9, 0.7],
            y - 0.3,
            y + 0.62,
        );
    }
    // A cannon. It isn't pointing at anybody now.
    let p = Vec2::new(8., 12.);
    let y = high(p);
    s.block([112, 106, 96], [p.x, p.y, 1.5, 0.8], y - 0.2, y + 0.6);
    let a = Vec3::new(p.x - 1.3, y + 0.8, p.y);
    s.beam([66, 62, 60], a, a + Vec3::new(2.7, 0.1, 0.), 0.36);
    folk(
        s,
        &[(4., 8.), (5.2, 8.6), (2.8, 8.2)],
        high(Vec2::new(4., 8.)),
    );
    for (i, (x, z)) in [
        (-52., -26.),
        (-60., -8.),
        (-46., -46.),
        (54., -38.),
        (62., -20.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        let y = high(p);
        s.placed(p, 0.5 * odd(i), |s| {
            s.block([196, 156, 116], [0., 0., 8., 5.4], y - 0.8, y + 2.5);
            s.ridged(THATCH, [0., 0., 10.4, 7.8], y + 2.1, 3.);
            s.block(DARK, [0., 2.73, 1., 0.1], y, y + 2.);
        });
    }
    let boat = Vec3::new(-20., LOW + 0.3, 62.);
    s.beam([92, 68, 50], boat, boat + Vec3::new(8., 0., 1.), 0.9);
    wood(s, half, 90, 11., high, |p| {
        bank(p) < 9.
            || (p.x.abs() < 30. && p.y > -26.)
            || (p.y > -52. && p.x.abs() > 38. && p.y < 2.)
    });
    // One big tree, and it was here for all of it.
    let p = Vec2::new(-27., -24.);
    bush(s, p, high(p), 22., 3);
}
