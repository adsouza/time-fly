//! Places with people in. There's a train, and a church, and an island with a good tree.
use super::*;

/// A steam engine, pointing along x. It's only a little one. `c` is what colour it's gone.
fn engine(s: &mut Site, c: Colour, p: Vec2, lo: f32) {
    let [x, z] = p.to_array();
    s.block(DARK, [x, z, 5., 1.5], lo + 0.5, lo + 0.9);
    let y = lo + 1.6;
    s.beam(c, Vec3::new(x - 0.6, y, z), Vec3::new(x + 2.5, y, z), 1.2);
    s.post(
        c,
        Vec2::new(x + 2., z),
        &[(0.2, y + 0.4), (0.2, y + 1.3), (0.34, y + 1.5)],
        7,
    );
    s.block(c, [x - 1.6, z, 1.8, 1.7], lo + 0.9, lo + 2.9);
    s.block(tone(c, -18), [x - 1.6, z, 2.2, 2.], lo + 2.9, lo + 3.05);
    for k in 0..3 {
        for d in [-1., 1.] {
            let w = Vec2::new(x - 1.4 + 1.5 * k as f32, z + 0.72 * d);
            s.block(DARK, [w.x, w.y, 0.9, 0.16], lo + 0.1, lo + 1.);
        }
    }
}

/// A flat truck with nothing on, or some sacks.
fn truck(s: &mut Site, c: Colour, p: Vec2, lo: f32, sacks: bool) {
    s.block(c, [p.x, p.y, 4.4, 1.7], lo + 0.7, lo + 0.95);
    for x in [-1.5, 1.5] {
        s.block(DARK, [p.x + x, p.y, 0.7, 1.5], lo + 0.1, lo + 0.7);
    }
    if sacks && s.near() {
        for i in 0..6 {
            let q = [
                p.x - 1.4 + 1.4 * (i % 3) as f32,
                p.y - 0.4 + 0.8 * (i / 3) as f32,
                1.2,
                0.7,
            ];
            s.block([206, 186, 146], q, lo + 0.95, lo + 1.5);
        }
    }
}

/// Zinga. The boats couldn't get up the rapids, so everybody got off, and went on a train for six kilometres, and got
/// on another boat.
pub(super) fn zinga(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [100., 84.];
    let bank = |p: Vec2| p.y - 30. + 2. * slow(p, 0.07);
    let high = move |p: Vec2| {
        let side = ease(96., 70., p.x.abs()) * ease(-80., -54., p.y);
        LOW + side * 3.6 * ease(3., -4., bank(p))
    };
    ground(s, half, [110, 92], high, |p, _, _| {
        if bank(p) > 2. {
            return mix([142, 126, 96], [116, 112, 92], 0.5 + 0.8 * slow(p, 0.03));
        }
        let grass = mix([96, 136, 66], [136, 146, 82], 0.5 + 0.8 * slow(p, 0.05));
        mix(grass, [186, 142, 106], ease(-22., -10., bank(p)))
    });
    let y = LOW + 3.6;
    let brick: Colour = if now {
        [172, 136, 112]
    } else {
        [206, 156, 122]
    };
    let roof: Colour = if now { [146, 92, 66] } else { TIN };
    s.block([156, 146, 132], [0., -2., 124., 3.], y - 0.5, y + 0.12);
    if !now {
        for d in [-0.5, 0.5] {
            s.block([86, 82, 84], [0., -2. + d, 124., 0.1], y + 0.1, y + 0.26);
        }
    }
    // The shed. It's a roof on legs.
    for i in 0..7 {
        for z in [-20., -10.] {
            s.block(
                [126, 82, 66],
                [-24. + 5. * i as f32, z, 0.3, 0.3],
                y - 0.4,
                y + 5.,
            );
        }
    }
    s.ridged(roof, [-9., -15., 34., 12.6], y + 4.9, 2.4);
    for (x, l) in [(24., 22.), (50., 20.)] {
        s.block(brick, [x, -15., l, 10.], y - 0.6, y + 4.6);
        s.ridged(roof, [x, -15., l + 1.2, 11.4], y + 4.5, 2.9);
        for k in [-0.3, 0., 0.3] {
            s.block(DARK, [x + k * l, -9.98, 2.2, 0.1], y, y + 2.8);
        }
    }
    let rust: Colour = if now { [142, 82, 56] } else { [56, 72, 62] };
    if now {
        engine(s, rust, Vec2::new(-16., -17.), y);
        engine(s, tone(rust, -10), Vec2::new(-8., -17.), y);
        for i in 0..4 {
            truck(
                s,
                tone(rust, 8),
                Vec2::new(-20. + 5.4 * i as f32, -12.4),
                y,
                false,
            );
        }
        // The Gouverneur Lamblin. It was a steamboat, and it's stopped.
        s.placed(Vec2::new(-34., 36.), 0.2, |s| {
            s.taper(
                [132, 76, 56],
                [0., 0., 20., 4.4],
                LOW - 0.6,
                LOW + 1.3,
                [21., 5.],
            );
            s.block([112, 68, 52], [-2., 0., 5., 2.6], LOW + 1.2, LOW + 2.8);
        });
        folk(s, &[(6., 8.), (8., 9.), (12., 20.), (-20., 14.)], y);
        canoe(s, Vec2::new(18., 42.), 0.2, LOW);
        canoe(s, Vec2::new(30., 46.), 0.1, LOW);
    } else {
        engine(s, rust, Vec2::new(16., -2.), y + 0.15);
        for i in 0..5 {
            truck(
                s,
                [142, 106, 76],
                Vec2::new(10. - 5.2 * i as f32, -2.),
                y + 0.15,
                i % 2 == 0,
            );
        }
        s.placed(Vec2::new(-20., 42.), 0., |s| steamer(s));
        let crew: Vec<_> = (0..14)
            .map(|i| (-34. + 3. * i as f32, 6. + 12. * odd(i)))
            .collect();
        folk(s, &crew, y);
    }
    s.block([176, 170, 162], [-20., 29., 34., 8.], LOW - 0.6, y + 0.1);
    for i in 0..8 {
        let p = Vec2::new(-64. + 18. * i as f32, -34. - 6. * odd(i));
        palm(s, p, high(p), 9. + 2. * odd(i));
    }
    wood(s, half, 60, 11., high, |p| p.y > -34. || bank(p) > -12.);
    let p = Vec2::new(-40., -44.);
    bush(s, p, high(p), 18., 1);
}

/// A river steamer with a paddle on the back and everybody's washing on the front.
fn steamer(s: &mut Site) {
    s.taper(WHITE, [0., 0., 26., 5.4], LOW - 0.4, LOW + 1., [27., 6.]);
    s.block([226, 214, 186], [-1., 0., 19., 4.4], LOW + 1., LOW + 3.2);
    s.block([186, 82, 66], [-1., 0., 22., 5.6], LOW + 3.2, LOW + 3.4);
    s.block([226, 214, 186], [4., 0., 5., 3.6], LOW + 3.4, LOW + 5.4);
    s.post(
        [56, 54, 58],
        Vec2::new(-2., 0.),
        &[(0.4, LOW + 3.3), (0.4, LOW + 8.)],
        8,
    );
    for k in 0..6 {
        s.block(
            DARK,
            [-8.6 + 3. * k as f32, 2.24, 1.1, 0.06],
            LOW + 1.7,
            LOW + 2.6,
        );
    }
    s.beam(
        [186, 82, 66],
        Vec3::new(-14.6, LOW + 1.3, -2.2),
        Vec3::new(-14.6, LOW + 1.3, 2.2),
        2.2,
    );
}

/// Notre-Dame, Bangui. It's all red bricks, every bit, like it was made by somebody who'd got a lot of bricks.
pub(super) fn cathedral(s: &mut Site) {
    let now = s.phase == Some("now");
    let y = LOW + 0.1;
    s.block([196, 142, 106], [0., 0., 40., 70.], -0.6, y);
    let brick: Colour = [172, 86, 62];
    let pale: Colour = [206, 128, 96];
    let roof: Colour = if now { [142, 78, 62] } else { [186, 102, 76] };
    // The long bit, with two low bits on the sides.
    s.block(brick, [0., -3., 11., 44.], -0.6, y + 11.);
    s.placed(Vec2::new(0., -3.), 0.5 * PI, |s| {
        s.ridged(roof, [0., 0., 44.6, 12.], y + 10.9, 5.);
    });
    for d in [-1., 1.] {
        s.block(brick, [8. * d, -3., 5.2, 40.], -0.6, y + 5.6);
        s.block(roof, [8. * d, -3., 5.8, 40.6], y + 5.6, y + 5.9);
        for i in 0..8 {
            let z = -19. + 5. * i as f32;
            let at = Vec3::new(5.5 * d, y + 6.9, z + 1.2);
            s.light(DARK, at, Vec2::new(d, 0.), [1.1, 2.4], false);
            let at = Vec3::new(10.6 * d, y + 1.7, z + 1.2);
            s.light(DARK, at, Vec2::new(d, 0.), [1.1, 2.4], false);
            s.block(pale, [10.8 * d, z - 1.3, 0.7, 0.8], -0.6, y + 5.);
        }
        // A tower, and another tower in case.
        s.block(brick, [7.4 * d, 20.5, 6., 6.], -0.6, y + 19.);
        s.block(pale, [7.4 * d, 20.5, 6.5, 6.5], y + 12.2, y + 12.7);
        s.block(pale, [7.4 * d, 20.5, 6.5, 6.5], y + 18.7, y + 19.3);
        s.taper(
            roof,
            [7.4 * d, 20.5, 5.6, 5.6],
            y + 19.3,
            y + 23.,
            [0.3, 0.3],
        );
        for k in [-1.2, 1.2] {
            let at = Vec3::new(7.4 * d + k, y + 14., 23.5);
            s.light(DARK, at, Vec2::Y, [1.2, 3.4], false);
        }
        let at = Vec3::new(7.4 * d, y + 6., 23.5);
        s.light(DARK, at, Vec2::Y, [1.3, 3.4], false);
        s.light(
            DARK,
            Vec3::new(7.4 * d, y, 23.5),
            Vec2::Y,
            [1.8, 3.2],
            false,
        );
    }
    s.block(brick, [0., 20.4, 9., 4.8], -0.6, y + 13.4);
    s.placed(Vec2::new(0., 20.4), 0.5 * PI, |s| {
        s.ridged(brick, [0., 0., 4.8, 9.], y + 13.3, 3.6);
    });
    s.block(pale, [0., 22.9, 9., 0.3], y + 5.6, y + 6.);
    s.light(DARK, Vec3::new(0., y, 22.8), Vec2::Y, [2.8, 4.6], false);
    // And a round window, with petals.
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let (b, c) = (a.cos(), a.sin());
        let at = Vec3::new(0., y + 9.6, 22.9);
        s.beam(pale, at, at + Vec3::new(2. * b, 2. * c, 0.), 0.24);
    }
    s.block(DARK, [0., 22.82, 2.8, 0.1], y + 8.2, y + 11.);
    s.block(WHITE, [0., 20.4, 0.24, 0.24], y + 16.6, y + 19.);
    s.block(WHITE, [0., 20.4, 1.3, 0.24], y + 17.8, y + 18.1);
    s.post(
        brick,
        Vec2::new(0., -25.),
        &[(5.4, -0.6), (5.4, y + 9.), (0., y + 12.)],
        10,
    );
    let crowd: Vec<_> = (0..if now { 16 } else { 9 })
        .map(|i| (-8. + 16. * odd(i), 26. + 7. * odd(i + 40)))
        .collect();
    folk(s, &crowd, y);
    for x in [-17., 17.] {
        for z in [-26., 4.] {
            palm(s, Vec2::new(x, z), y, 9.);
        }
    }
}

/// Providence Island. Some people who'd been slaves a long way off got here on a boat, and the first thing there was was
/// this tree. It's still here. It's had a bridge put over it.
pub(super) fn providence(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [104., 50.];
    let edge = |p: Vec2| (p / Vec2::new(88., 36.)).length() - 1. + 0.05 * slow(p, 0.09);
    let high = move |p: Vec2| {
        LOW + 2.4 * ease(0.02, -0.16, edge(p)) + 0.2 * slow(p, 0.06) * ease(0., -0.3, edge(p))
    };
    ground(s, half, [104, 50], high, |p, _, _| {
        if edge(p) > -0.03 {
            return mix([92, 112, 106], [76, 98, 98], 0.5 + 0.8 * slow(p, 0.04));
        }
        let grass = mix([112, 142, 72], [152, 150, 86], 0.5 + 0.8 * slow(p, 0.06));
        mix([192, 156, 112], grass, ease(-0.1, -0.3, edge(p)))
    });
    // The cotton tree, with its feet out.
    let p = Vec2::new(-8., -4.);
    let y = high(p);
    let bark: Colour = [152, 140, 124];
    s.post(bark, p, &[(1.8, y - 0.4), (1.2, y + 3.), (1., y + 13.)], 9);
    for i in 0..5 {
        let v = Vec2::from_angle(TAU * i as f32 / 5.);
        let a = Vec3::new(p.x + 3.4 * v.x, y - 0.2, p.y + 3.4 * v.y);
        s.beam(
            bark,
            a,
            Vec3::new(p.x + 0.7 * v.x, y + 3.4, p.y + 0.7 * v.y),
            0.6,
        );
        let out = p + 5. * v;
        let b = Vec3::new(out.x, y + 16., out.y);
        s.beam(bark, Vec3::new(p.x, y + 11., p.y), b, 0.7);
        s.boulder(tone([82, 122, 62], 6 * i - 12), out, y + 14.4, 4.8);
    }
    s.boulder([86, 128, 66], p, y + 17., 5.4);
    let at = |x: f32, z: f32| (Vec2::new(x, z), high(Vec2::new(x, z)));
    if now {
        for i in 0..6 {
            let (p, y) = at(14. + 9. * (i % 3) as f32, -14. + 22. * (i / 3) as f32);
            s.post([186, 116, 86], p, &[(2.7, y - 0.4), (2.7, y + 2.4)], 10);
            s.post(THATCH, p, &[(3.5, y + 2.1), (0., y + 5.)], 10);
        }
        // The steps, for sitting on and being told things.
        for k in 0..4 {
            let (p, y) = at(54., 0.);
            let r = 6. + 1.4 * k as f32;
            let lo = y + 0.4 * k as f32;
            for i in 0..9 {
                let a = -0.5 * PI + PI * i as f32 / 8.;
                let q = p + Vec2::from_angle(a) * r;
                s.placed(q, a, |s| {
                    s.block([196, 190, 180], [0., 0., 1.4, 0.42 * r], y - 0.5, lo + 0.6);
                });
            }
        }
        // And a tree that's made of guns. They don't work now. That's what it's for.
        let (p, y) = at(54., 0.);
        let c: Colour = [92, 90, 96];
        s.post(c, p, &[(0.3, y - 0.2), (0.2, y + 3.2)], 6);
        for i in 0..7 {
            let v = Vec2::from_angle(0.9 * i as f32) * 1.3;
            let lo = Vec3::new(p.x, y + 1.6 + 0.2 * i as f32, p.y);
            s.beam(c, lo, lo + Vec3::new(v.x, 1.1, v.y), 0.14);
        }
        folk(s, &[(4., 6.), (5., 7.), (40., 4.), (-20., 8.)], LOW + 2.4);
    } else {
        for i in 0..6 {
            let (p, y) = at(10. + 8. * (i % 3) as f32, -12. + 10. * (i / 3) as f32);
            s.ridged([232, 222, 196], [p.x, p.y, 4.6, 3.4], y - 0.1, 2.5);
        }
        for i in 0..3 {
            let (p, y) = at(-44. + 8. * i as f32, -6. + 5. * odd(i));
            hut(s, p, y, 2.5);
        }
        let crew: Vec<_> = (0..18)
            .map(|i| (-2. + 30. * odd(i), 6. + 12. * odd(i + 30)))
            .collect();
        folk(s, &crew, LOW + 2.4);
        for i in 0..9 {
            let (p, y) = at(6. + 1.6 * i as f32, 21. + odd(i));
            s.block([152, 112, 78], [p.x, p.y, 1.2, 0.9], y - 0.2, y + 0.7);
        }
        canoe(s, Vec2::new(4., 41.), 0.1, LOW);
        canoe(s, Vec2::new(18., 42.), 0.2, LOW);
    }
    for i in 0..7 {
        let (p, y) = at(-66. + 20. * i as f32, if i % 2 == 0 { -16. } else { 14. });
        palm(s, p, y, 8. + 2. * odd(i));
    }
}
