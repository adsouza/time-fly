//! Where somebody important lived. There's always steps.
use super::*;

/// The Makoko's town at Mbé. He's the king of the Téké, and he wears a collar made of brass with twelve points, and he
/// sits on a lion.
pub(super) fn makoko(s: &mut Site) {
    let old = s.phase == Some("treaty");
    let half = [120., 108.];
    let high = |p: Vec2| LOW + 0.9 + 0.5 * slow(p, 0.04);
    let yard = |p: Vec2| (p.x / 34.).abs().max((p.y / 30.).abs());
    ground(s, half, [84, 76], high, |p, _, _| {
        if yard(p) < 1. || (p.x.abs() < 4. && p.y > 0.) {
            return [222, 192, 146];
        }
        mix([176, 166, 96], [142, 152, 82], 0.5 + 0.8 * slow(p, 0.05))
    });
    let y = LOW + 0.9;
    // A fence all round, so you have to ask.
    for i in 0..s.steps(150, 76, 38) {
        let n = s.steps(150, 76, 38) as f32;
        let t = 4. * i as f32 / n;
        let (k, f) = (t as usize, t.fract() * 2. - 1.);
        let p = [
            Vec2::new(34. * f, -30.),
            Vec2::new(34., 30. * f),
            Vec2::new(-34. * f, 30.),
            Vec2::new(-34., -30. * f),
        ][k.min(3)];
        if p.y > 29. && p.x.abs() < 4. {
            continue;
        }
        s.post(
            [156, 126, 86],
            p,
            &[(0.2, y - 0.4), (0.16, y + 2.6 + 0.3 * odd(i))],
            5,
        );
    }
    let (wall, roof): (Colour, Colour) = if old {
        ([196, 166, 112], THATCH)
    } else {
        ([206, 122, 92], TIN)
    };
    s.block(wall, [0., -16., 24., 10.], y - 0.5, y + 3.6);
    s.ridged(
        roof,
        [0., -16., 27., 13.],
        y + 3.4,
        if old { 4.6 } else { 2.6 },
    );
    for x in [-9., -3., 3., 9.] {
        s.post(
            OAK,
            Vec2::new(x, -9.6),
            &[(0.18, y - 0.3), (0.18, y + 3.7)],
            6,
        );
    }
    s.block(DARK, [0., -10.96, 1.8, 0.12], y, y + 2.6);
    // His seat. It's a red cloth with a leopard on.
    s.block([176, 52, 46], [0., -3., 7., 5.], y - 0.2, y + 0.62);
    s.block([216, 166, 82], [0., -3.6, 2.8, 2.2], y + 0.6, y + 0.78);
    s.block([196, 142, 66], [0., -4.8, 1.8, 0.5], y + 0.7, y + 1.9);
    for x in [-4.6, 4.6] {
        s.post(
            [172, 52, 46],
            Vec2::new(x, -3.),
            &[(0.1, y), (0.08, y + 5.4)],
            5,
        );
    }
    s.taper(
        [186, 62, 52],
        [0., -3., 11., 7.],
        y + 5.2,
        y + 6.6,
        [6., 3.],
    );
    folk(s, &[(0., -3.4)], y + 0.78);
    let mut round = vec![
        (-12., 3.),
        (-10., 5.),
        (-13., 7.),
        (12., 3.),
        (10., 5.),
        (13., 7.),
        (-6., 12.),
        (6., 12.),
    ];
    if old {
        // And this is a man from France with a piece of paper. Everybody's being very polite.
        round.extend([(-1.2, 4.), (1.2, 4.4), (0., 5.6)]);
        s.block([142, 106, 76], [0., 2., 1.6, 1.], y + 0.1, y + 0.9);
        s.block(WHITE, [0., 2., 0.8, 0.6], y + 0.9, y + 0.96);
        let p = Vec2::new(4.6, 7.);
        s.post([206, 196, 172], p, &[(0.07, y), (0.06, y + 5.)], 5);
        for (i, c) in [[56, 82, 142], [240, 236, 226], [196, 62, 56]]
            .into_iter()
            .enumerate()
        {
            s.block(
                c,
                [p.x + 0.45 + 0.8 * i as f32, p.y, 0.8, 0.1],
                y + 3.6,
                y + 5.,
            );
        }
    }
    folk(s, &round, y);
    for x in [-20., 20.] {
        // Drums, and they're for talking on.
        for k in 0..3 {
            let p = Vec2::new(x + 1.5 * k as f32, -6.);
            s.post(
                [142, 92, 62],
                p,
                &[(0.4, y - 0.1), (0.5, y + 1.1), (0.36, y + 1.5)],
                8,
            );
        }
    }
    for i in 0..26 {
        let p = Vec2::from_angle(0.2417 * i as f32) * Vec2::new(70., 62.) * (0.86 + 0.24 * odd(i));
        if p.x.abs() < 9. && p.y > 0. {
            continue;
        }
        let y = high(p);
        s.block(tone(wall, -10), [p.x, p.y, 7., 4.8], y - 0.5, y + 2.4);
        s.ridged(
            if i % 4 == 0 && !old { THATCH } else { roof },
            [p.x, p.y, 8.2, 6.],
            y + 2.3,
            2.1,
        );
    }
    for i in 0..s.steps(22, 22, 11) {
        let p = Vec2::from_angle(0.286 * i as f32 + 0.1) * Vec2::new(90., 81.);
        bush(
            s,
            p,
            high(p),
            if i == 0 { 15. } else { 8. + 4. * odd(i) },
            i,
        );
    }
    for i in 0..5 {
        let p = Vec2::new(44. + 4. * i as f32, 36.);
        hut(s, p * 0.96 + Vec2::Y * 16., high(p), 1.3);
    }
}

/// Qohaito. It's the temple with four posts left, on top of everything. If you lean over, that's the sea. It's a mile
/// and a half down.
pub(super) fn qohaito(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 116.];
    let high = |p: Vec2| {
        LOW + 1. + 2. * ease(40., -80., p.y) + 0.6 * slow(p, 0.05) * ease(18., 34., p.length())
    };
    ground(s, half, [92, 82], high, |p, _, _| {
        if p.length() < 24. {
            return [196, 166, 126];
        }
        mix([186, 152, 102], [156, 146, 86], 0.5 + 0.8 * slow(p, 0.04))
    });
    let y = high(Vec2::ZERO);
    let stone: Colour = [196, 162, 126];
    // A platform with steps in it, and each one's set back a bit from the one underneath.
    for (i, k) in [0., 0.8, 1.6].into_iter().enumerate() {
        let i = i as f32;
        s.block(
            tone(stone, -8 + 6 * i as i32),
            [0., 0., 27. - 2. * k, 19. - 2. * k],
            y - 1.,
            y + 0.6 + 0.6 * i,
        );
    }
    let top = y + 1.8;
    let pillars: Vec<_> = (0..12)
        .map(|i| Vec2::new(-9. + 3.6 * (i % 6) as f32, if i < 6 { -4. } else { 4. }))
        .collect();
    for (i, p) in pillars.into_iter().enumerate() {
        let up = [1, 2, 7, 8].contains(&i);
        let h = if !now || up { 5.4 } else { 0.5 + 1.1 * odd(i) };
        s.block(tone(stone, 8), [p.x, p.y, 1.1, 1.1], top - 0.2, top + 0.5);
        s.taper(
            tone(stone, 12),
            [p.x, p.y, 0.72, 0.72],
            top + 0.4,
            top + h,
            [0.6, 0.6],
        );
        if h > 5. {
            for k in 0..3 {
                let w = 0.8 + 0.22 * k as f32;
                s.block(
                    tone(stone, 4),
                    [p.x, p.y, w, w],
                    top + h + 0.22 * k as f32,
                    top + h + 0.22 * (k + 1) as f32,
                );
            }
        }
    }
    if now {
        for i in 0..s.steps(30, 18, 6) {
            let p = Vec2::from_angle(2.4 * i as f32) * (13. + 11. * odd(i));
            let z = if p.x.abs() < 13. && p.y.abs() < 9. {
                top
            } else {
                high(p)
            };
            s.block(
                tone(stone, (i % 3) as i32 * 6 - 6),
                [p.x, p.y, 1.5, 0.9],
                z - 0.3,
                z + 0.62,
            );
        }
        // Somebody who keeps camels lives by here, and he knows all about it.
        folk(s, &[(4., 13.), (5.6, 13.6), (-16., 20.)], y);
    } else {
        s.block(tone(stone, 2), [0., -4., 20.6, 1.3], top + 6., top + 7.);
        s.block(tone(stone, 2), [0., 4., 20.6, 1.3], top + 6., top + 7.);
        s.block([142, 106, 76], [0., 0., 21.6, 10.6], top + 7., top + 7.6);
        for z in [-5.6, 5.6] {
            for x in [-8.6, 8.6] {
                s.block(tone(stone, -4), [x, z, 4., 1.], top - 0.3, top + 6.9);
            }
        }
        folk(
            s,
            &[(0., 12.), (2., 12.6), (-6., 14.), (-3., 0.), (10., 15.)],
            y,
        );
        folk(s, &[(0., 1.)], top);
        for i in 0..14 {
            let p = Vec2::from_angle(0.448 * i as f32 + 0.2)
                * Vec2::new(60., 52.)
                * (0.8 + 0.3 * odd(i));
            let z = high(p);
            s.block(tone(stone, -14), [p.x, p.y, 9., 7.], z - 0.6, z + 3.3);
            s.block(tone(stone, 2), [p.x, p.y, 9.5, 7.5], z + 3.2, z + 3.6);
            s.block(DARK, [p.x, p.y + 3.52, 1.1, 0.1], z, z + 2.1);
        }
    }
    for i in 0..3 {
        let p = Vec2::new(-46. + 5. * i as f32, 40. + 4. * odd(i));
        super::super::gulfs::camel(s, p, 0.4 + 0.3 * i as f32, high(p));
    }
    for i in 0..s.steps(40, 24, 10) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(88., 78.) * (0.55 + 0.45 * odd(i));
        // Candelabra trees. They've all got their hands up.
        let z = high(p);
        let h = if i == 0 { 11. } else { 5. + 2. * odd(i) };
        s.post(
            [122, 106, 82],
            p,
            &[(0.3, z - 0.3), (0.26, z + 0.45 * h)],
            5,
        );
        s.post(
            tone([106, 132, 82], (i % 3) as i32 * 6),
            p,
            &[
                (0.5, z + 0.4 * h),
                (0.27 * h, z + 0.72 * h),
                (0.22 * h, z + 0.96 * h),
                (0., z + h),
            ],
            7,
        );
    }
}
