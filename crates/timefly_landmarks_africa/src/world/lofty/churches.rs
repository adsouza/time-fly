//! A very old box, and a round church you go to by boat.
use super::*;

/// Yeha: a temple made so neatly that it's still there. The front's at `+z`.
pub(super) fn yeha(s: &mut Site) {
    let phase = s.phase.unwrap_or("still");
    let high = |p: Vec2| LOW + 0.4 + 3.4 * ease(46., 22., p.length()) + 0.4 * slow(p, 0.07);
    ground(s, [104., 96.], [64, 60], high, |p, _, _| {
        mix([176, 142, 98], [142, 146, 82], 0.5 + 0.8 * slow(p, 0.06))
    });
    let y = LOW + 4.1;
    let c: Colour = [222, 186, 126];
    let (l, w, t) = (15., 18.6, 1.5);
    let rows = s.steps(20, 10, 5);
    for k in 0..rows {
        // Every row's a tiny bit further in than the one under it. You can't see it. They knew, though.
        let step = 13. / rows as f32;
        let (lo, hi) = (y + step * k as f32, y + step * (k + 1) as f32);
        let inset = 0.02 * (lo - y);
        let tint = tone(c, if k % 2 == 0 { 5 } else { -5 });
        for d in [-1., 1.] {
            s.block(
                tint,
                [d * (0.5 * (l - t) - inset), 0., t, w - 2. * inset],
                lo,
                hi,
            );
            let door = if d > 0. && lo < y + 5. { 3. } else { 0. };
            let part = 0.5 * (l - 2. * t - door);
            for e in [-1., 1.] {
                s.block(
                    tint,
                    [
                        e * 0.5 * (door + part),
                        d * (0.5 * (w - t) - inset),
                        part,
                        t,
                    ],
                    lo,
                    hi,
                );
            }
        }
    }
    for (k, more) in [(0, 2.4), (1, 1.6), (2, 0.8)] {
        let lo = y - 1.6 + 0.6 * k as f32;
        s.block(
            tone(c, -12),
            [0., 0., l + more, w + more],
            lo - 1.,
            lo + 0.6,
        );
    }
    let whole = phase == "moon";
    if whole {
        for i in 0..6 {
            s.block(
                tone(c, 10),
                [-6.25 + 2.5 * i as f32, 13.4, 1.1, 1.1],
                y - 1.4,
                y + 10.,
            );
        }
        s.block(tone(c, 10), [0., 12.2, 15.2, 4.4], y + 10., y + 11.);
        s.block(c, [0., 0., 14., 17.6], y + 12.4, y + 13.4);
    }
    match phase {
        "moon" => {
            folk(s, &[(0., 18.), (2., 19.), (-2., 20.)], y - 0.6);
            cow(s, Vec2::new(5., 19.), 2., y - 0.7, 1);
        }
        "church" => {
            s.ridged(THATCH, [0., 0., 13., 17.], y + 9., 3.4);
            folk(s, &[(0., 13.), (1.2, 14.)], y - 0.6);
        }
        _ => {
            // They built a new church next door, and put the old one's best stones in the front of it.
            s.block([196, 176, 146], [25., 3., 11., 17.], y - 2., y + 5.);
            s.ridged([142, 152, 156], [25., 3., 12., 18.], y + 5., 2.6);
            s.block([196, 176, 146], [25., 14., 4., 4.], y - 2.4, y + 8.);
            s.taper(
                [142, 152, 156],
                [25., 14., 4.4, 4.4],
                y + 8.,
                y + 10.6,
                [0.3, 0.3],
            );
            s.patch(
                DARK,
                Vec3::new(25., y - 1., 16.02),
                Vec2::Y,
                [-0.8, 0.8],
                [0., 2.6],
            );
            folk(s, &[(0., 13.), (12., 15.), (14., 15.4)], y - 0.6);
        }
    }
    for (i, a) in [0.4f32, 1.1, 2.2, 3., 3.9, 4.6, 5.6]
        .into_iter()
        .enumerate()
    {
        let p = Vec2::from_angle(a) * 38.;
        if phase != "still" && i % 2 == 0 {
            hut(s, p, high(p), 2.6);
        } else {
            bush(s, p, high(p), 7., i);
        }
    }
}

/// Ura Kidane Mehret, on the lake. The lake's along `+z`, and the boats are made of paper, nearly.
pub(super) fn tana(s: &mut Site) {
    let tin = s.phase == Some("tin");
    let shore = |p: Vec2| p.y - 46. - 5. * (0.06 * p.x).sin();
    let high = |p: Vec2| {
        LOW + 0.1 + 6. * ease(2., -34., shore(p)) + 0.4 * slow(p, 0.07) * ease(0., -6., shore(p))
    };
    ground(s, [124., 124.], [80, 80], high, |p, _, _| {
        if shore(p) > -1. {
            mix([126, 142, 122], [146, 152, 126], 0.5 + 0.6 * slow(p, 0.07))
        } else {
            mix([146, 112, 74], [102, 126, 66], 0.5 + 0.7 * slow(p, 0.07))
        }
    });
    let at = Vec2::new(0., -14.);
    let y = high(at) + 0.2;
    let wall: Colour = [206, 172, 126];
    s.post([156, 142, 124], at, &[(13.4, y - 1.), (13.4, y + 0.3)], 24);
    s.post(wall, at, &[(8.6, y), (8.6, y + 6.)], 24);
    for i in 0..24 {
        let a = Vec2::from_angle(TAU * i as f32 / 24.);
        s.post([122, 92, 66], at + 12. * a, &[(0.24, y), (0.2, y + 4.)], 6);
        if s.near() && i % 2 == 1 {
            // The whole of the inside's got pictures on. Everyone's got two eyes, except the bad ones.
            let paint: Colour = [[196, 72, 52], [72, 112, 152], [222, 176, 62]][(i / 2) % 3];
            let p = at + 8.5 * a;
            s.patch(
                paint,
                Vec3::new(p.x, y + 1., p.y),
                a,
                [-0.8, 0.8],
                [0., 2.8],
            );
        }
    }
    let roof: Colour = if tin { [142, 156, 160] } else { THATCH };
    s.post(
        roof,
        at,
        &[
            (14.2, y + 3.4),
            (13.8, y + 4.),
            (7., y + 8.2),
            (0.8, y + 12.4),
            (0., y + 12.6),
        ],
        24,
    );
    s.rod(
        [196, 162, 82],
        Vec3::new(at.x, y + 12., at.y),
        Vec3::new(at.x, y + 15., at.y),
        0.1,
    );
    for i in 0..7 {
        // Those are ostrich eggs. They're on the very top, and nobody's an ostrich.
        let a = Vec2::from_angle(TAU * i as f32 / 7.) * 0.8;
        s.rod(
            [196, 162, 82],
            Vec3::new(at.x, y + 13., at.y),
            Vec3::new(at.x + a.x, y + 14., at.y + a.y),
            0.05,
        );
        s.boulder([242, 238, 226], at + a, y + 14., 0.16);
    }
    for i in 0..3 {
        let p = Vec2::new(-20. + 9. * i as f32, 50. + 4. * odd(i + 2));
        canoe(s, p, 0.3 + 0.5 * odd(i), LOW + 0.3);
    }
    s.block(OAK, [6., 46., 2., 12.], LOW, LOW + 0.9);
    folk(s, &[(6., 44.)], LOW + 0.9);
    folk(s, &[(2., 2.), (-3., 3.), (4., 3.)], high(Vec2::new(0., 2.)));
    if tin {
        s.block([196, 186, 166], [24., -6., 8., 6.], y - 1., y + 3.);
        s.ridged(roof, [24., -6., 9., 7.], y + 3., 1.6);
        folk(
            s,
            &[(6., 40.5), (22., 0.), (23.4, 0.6)],
            high(Vec2::new(22., 0.)),
        );
    }
    wood(s, [118., 116.], 120, 9., high, |p| {
        shore(p) > -6.
            || p.distance(at) < 19.
            || p.x.abs() < 5. && p.y > 0.
            || (p - Vec2::new(24., -6.)).length() < 9.
    });
}
