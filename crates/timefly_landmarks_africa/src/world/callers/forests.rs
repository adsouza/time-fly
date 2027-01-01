//! Two forests with somebody in them who'd rather you hadn't come.
use super::*;

/// A wet green hill at Okwangwo, and the gorillas who live up it.
pub(super) fn gorillas(s: &mut Site) {
    let watched = s.phase == Some("camera");
    let high = |p: Vec2| {
        let ridge = (-((p.y + 30.) / 34.).powi(2)).exp();
        LOW + 0.4 + 26. * ridge * (0.72 + 0.28 * (0.05 * p.x).sin()) + 1.1 * slow(p, 0.09)
    };
    ground(s, [112., 98.], [84, 74], high, |p, _, steep| {
        let green = mix([72, 102, 56], [102, 122, 66], 0.5 + 0.8 * slow(p, 0.09));
        mix(green, [122, 92, 66], 0.7 * steep - 0.2)
    });
    let glade = Vec2::new(0., 16.);
    for i in 0..6 {
        // Beds. They make a new one every night, and nobody's ever asked them to tidy the old one.
        let p = glade + Vec2::new(-11. + 4.4 * i as f32, -3. + 7. * odd(i + 2));
        let v = high(p);
        s.post(
            [112, 132, 66],
            p,
            &[(1.5, v - 0.2), (1.6, v + 0.2), (1.1, v + 0.56)],
            9,
        );
        if !watched {
            let (k, back): (f32, Colour) = match i {
                2 => (1.25, [166, 162, 156]),
                5 => (0.5, [52, 48, 48]),
                _ => (0.9, [92, 72, 62]),
            };
            ape(s, p, 1. + 0.7 * i as f32, v + 0.4, k, back);
        }
    }
    if watched {
        for i in 0..6 {
            let (k, back): (f32, Colour) = match i {
                0 => (1.25, [166, 162, 156]),
                2 | 4 => (0.5, [52, 48, 48]),
                _ => (0.9, [92, 72, 62]),
            };
            let p = Vec2::new(12. - 3.6 * i as f32, 25. + 0.8 * odd(i));
            ape(s, p, 0., high(p), k, back);
        }
        // It's a box. It takes a picture of whoever goes by. Mostly it's a leaf.
        let p = Vec2::new(2., 32.);
        let v = high(p);
        bush(s, p, v, 15., 3);
        s.block([92, 102, 72], [p.x, p.y - 0.75, 0.4, 0.5], v + 1.1, v + 1.7);
        s.block(
            [222, 216, 202],
            [p.x, p.y - 1., 0.16, 0.06],
            v + 1.4,
            v + 1.56,
        );
        folk(s, &[(28., 38.), (30., 39.)], high(Vec2::new(29., 38.)));
    }
    wood(s, [108., 94.], 420, 19., high, |p| {
        ((p - glade) / Vec2::new(19., 15.)).length() < 1.
            || p.x.abs() < 17. && p.y > 10. && p.y < 74.
            || (p - Vec2::new(28., 38.)).length() < 5.
    });
}

/// Gashaka Gumti: the stream at Kwano, and the chimpanzees who've found some honey.
pub(super) fn gashaka(s: &mut Site) {
    let camp = s.phase == Some("camp");
    let stream = |p: Vec2| (p.y - 30. - 5. * (0.05 * p.x).sin()).abs();
    let high = |p: Vec2| {
        let hills = ease(-10., -80., p.y) * (0.66 + 0.34 * (0.045 * p.x + 1.).sin());
        LOW + 0.2 + 1.3 * ease(4., 7., stream(p)) + 32. * hills + 0.6 * slow(p, 0.08)
    };
    ground(s, [124., 108.], [96, 84], high, |p, _, steep| {
        if stream(p) < 4.8 {
            return mix([112, 142, 126], [92, 122, 106], 0.5 + 0.6 * slow(p, 0.2));
        }
        let c = mix([136, 142, 76], [182, 166, 96], 0.5 + 0.9 * slow(p, 0.05));
        mix(c, [142, 112, 82], steep - 0.5)
    });
    let y = high(Vec2::new(0., 10.));
    let log = Vec2::new(-16., 6.);
    let v = high(log);
    // There are bees in that log. She's brought four different sticks, and she uses them in order.
    s.post(
        [112, 86, 64],
        log,
        &[
            (1.5, v - 0.5),
            (1.2, v + 3.4),
            (1.3, v + 5.2),
            (0.8, v + 5.8),
        ],
        9,
    );
    s.boulder(DARK, log + Vec2::new(1.1, 0.), v + 1.3, 0.4);
    s.boulder([226, 172, 62], log + Vec2::new(1.3, 0.1), v + 0.9, 0.22);
    for (i, (x, z)) in [(3., 0.4), (4.2, -2.2), (2.4, 3.4), (6., 1.6)]
        .into_iter()
        .enumerate()
    {
        let p = log + Vec2::new(x, z);
        ape(
            s,
            p,
            (-z).atan2(-x),
            high(p),
            [0.78, 0.74, 0.44, 0.7][i],
            [62, 56, 54],
        );
    }
    s.rod(
        [166, 136, 92],
        Vec3::new(log.x + 2.4, v + 0.8, log.y + 0.3),
        Vec3::new(log.x + 1.2, v + 1.6, log.y),
        0.05,
    );
    if camp {
        for (x, z) in [(10., 2.), (22., -2.), (34., 3.)] {
            let p = Vec2::new(x, z);
            house(s, [MUD, THATCH], [x, z, 8., 6.], high(p), 2.6);
        }
        folk(s, &[(-4., 12.), (-2.8, 13.), (12., 9.), (24., 6.)], y);
        s.block(OAK, [16., 9., 2., 1.], y - 0.2, y + 0.8);
    } else {
        for i in 0..7 {
            let p = Vec2::new(14. + 4. * i as f32, 8. + 9. * odd(i));
            s.boulder([126, 116, 76], p, high(p) - 0.1, 0.45);
            s.boulder([106, 96, 64], p + Vec2::new(0.4, 0.), high(p) + 0.42, 0.24);
        }
    }
    wood(s, [120., 104.], 210, 14., high, |p| {
        stream(p) < 7.
            || p.y > -8. && p.y < 20. && p.x > -26. && p.x < 46.
            || slow(p, 0.05) > 0.35 && p.y < 0.
    });
}
