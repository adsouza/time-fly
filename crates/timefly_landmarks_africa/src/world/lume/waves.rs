//! Three edges, with the sea on.
use super::*;

/// Loango. People were walked here, and put on ships, and there were two million of them. There's a stone now. So I'm
/// just doing the stone, and the trees, and somebody reading it.
pub(super) fn loango(s: &mut Site) {
    let half = [130., 116.];
    let high = |p: Vec2| LOW + 0.9 + 0.5 * slow(p, 0.04);
    ground(s, half, [92, 82], high, |p, _, _| {
        let path = p.x.abs() < 4. + 0.8 * (0.1 * p.y).sin();
        if path || p.distance(Vec2::new(0., -10.)) < 15. {
            return [216, 176, 126];
        }
        mix([132, 152, 76], [166, 162, 92], 0.5 + 0.8 * slow(p, 0.05))
    });
    let p = Vec2::new(0., -12.);
    let y = high(p);
    let stone: Colour = [222, 214, 198];
    s.block(stone, [p.x, p.y, 11., 8.], y - 0.5, y + 0.62);
    s.block(tone(stone, -12), [p.x, p.y, 7., 5.], y + 0.6, y + 1.3);
    s.taper(stone, [p.x, p.y, 3.2, 1.5], y + 1.3, y + 7.4, [2.1, 0.9]);
    s.block([92, 86, 80], [p.x, p.y + 0.72, 1.7, 0.2], y + 2., y + 4.4);
    // The mango trees they planted along the road. They're still alive.
    for i in 0..s.steps(18, 18, 9) {
        let z = 82. - 10.4 * (i / 2) as f32;
        let q = Vec2::new(
            if i % 2 == 0 { -11. } else { 11. },
            if z > 0. { z } else { z - 30. },
        );
        bush(
            s,
            q,
            high(q),
            if i == 0 { 16. } else { 11. + 3. * odd(i) },
            i,
        );
    }
    wood(s, half, 60, 8., high, |p| {
        p.x.abs() < 22. || p.y.abs() < 24.
    });
    folk(s, &[(-1.5, 0.), (0.6, 0.4), (2., 34.)], y);
}

/// Conkouati. There's a forest, and a lake, and a beach, and the elephants don't know it's three things, so they just
/// walk about in all of it.
pub(super) fn conkouati(s: &mut Site) {
    let half = [150., 134.];
    let high = beach(s, half, 32., false);
    for i in 0..s.steps(150, 90, 34) {
        let p = Vec2::new(-112. + 224. * odd(i), -14. - 82. * odd(i + 400));
        if (p / Vec2::from(half)).length() < 0.8 {
            bush(
                s,
                p,
                high(p),
                if i == 0 {
                    23.
                } else {
                    9. + 11. * ease(-20., -70., p.y) * odd(i + 9) + 1.
                },
                i,
            );
        }
    }
    for i in 0..s.steps(10, 10, 5) {
        let p = Vec2::new(-90. + 20. * i as f32, -7. - 4. * odd(i));
        palm(s, p, high(p), 7. + 3. * odd(i));
    }
    for (i, (x, z, k)) in [
        (-40., 12., 1.),
        (-31., 14., 0.9),
        (-26., 9., 0.45),
        (48., 6., 1.),
    ]
    .into_iter()
    .enumerate()
    {
        elephant(s, Vec2::new(x, z), 0.3 * i as f32, high(Vec2::new(x, z)), k);
    }
    // The biggest turtle there is. She's as long as a bed, and she hasn't got a proper shell, it's more of a coat.
    for i in 0..s.steps(7, 5, 0) {
        let p = Vec2::new(-4. + 9. * i as f32, 21. - 12. * odd(i));
        turtle(s, p, -0.5 * PI + 0.6 * (odd(i) - 0.5), high(p));
    }
    for i in 0..s.steps(24, 12, 0) {
        let p = Vec2::new(-96. + 190. * odd(i), 27. + 5. * odd(i + 6));
        bird(
            s,
            [WHITE, [176, 172, 166]][i % 2],
            p,
            TAU * odd(i),
            high(p),
            0.2,
        );
    }
    folk(s, &[(84., 8.), (85.5, 8.6)], high(Vec2::new(84., 8.)));
    dhow(s, Vec2::new(70., 92.), 0.2, LOW);
}

/// Raso. There's a lark who lives on this island, and nowhere else. Not one other place. They didn't even try the
/// island next door, and then somebody carried some there, and it's going very well.
pub(super) fn raso(s: &mut Site) {
    let half = [170., 150.];
    let edge = |p: Vec2| p.y - 34. - 7. * (0.045 * p.x).sin() - 3. * (0.13 * p.x).sin();
    let high = |p: Vec2| {
        LOW + 12. * ease(4., -3., edge(p))
            + 1.4 * slow(p, 0.03) * ease(-4., -20., edge(p))
            + 5. * ease(-20., -110., p.y)
    };
    ground(s, half, [128, 114], high, |p, y, steep| {
        let d = edge(p);
        if y < LOW + 0.6 {
            let wave = (0.45 * d + (0.07 * p.x).sin()).sin();
            return mix(
                [36, 92, 126],
                [236, 242, 240],
                ease(0.3, 0.9, wave) * ease(18., 3., d),
            );
        }
        if steep > 0.8 {
            return tone([82, 70, 64], (10. * (1.1 * y).sin()) as i32);
        }
        mix([166, 122, 86], [142, 122, 92], 0.5 + 0.8 * slow(p, 0.04))
    });
    for i in 0..s.steps(150, 80, 20) {
        let p = Vec2::new(-130. + 260. * odd(i), 24. - 120. * odd(i + 200));
        if edge(p) < -5. && (p / Vec2::from(half)).length() < 0.78 {
            s.boulder(
                tone([112, 92, 78], (i % 3) as i32 * 8),
                p,
                high(p) - 0.5,
                0.6 + 0.9 * odd(i + 60),
            );
        }
    }
    for i in 0..s.steps(70, 40, 0) {
        // The larks. They're exactly the colour of the floor. They dig holes looking for bulbs and have rows about it.
        let p = Vec2::new(-60. + 120. * odd(i), 20. - 60. * odd(i + 100));
        if edge(p) > -5. {
            continue;
        }
        let y = high(p);
        s.placed(p, TAU * odd(i + 7), |s| {
            s.taper(
                [172, 142, 106],
                [0., 0., 0.6, 0.36],
                y,
                y + 0.44,
                [0.4, 0.2],
            );
            s.block([156, 126, 92], [0.34, 0., 0.24, 0.24], y + 0.34, y + 0.6);
            s.block([122, 98, 76], [0.5, 0., 0.14, 0.07], y + 0.4, y + 0.48);
        });
    }
    for i in 0..s.steps(36, 20, 0) {
        // Shearwaters and boobies, going round and round.
        let p = Vec2::new(-90. + 180. * odd(i), 20. + 80. * odd(i + 50));
        let y = LOW + 11. + 10. * odd(i + 80);
        s.placed(p, TAU * odd(i), |s| {
            s.block(WHITE, [0., 0., 0.9, 0.26], y, y + 0.24);
            for z in [-1., 1.] {
                s.beam(
                    [96, 82, 74],
                    Vec3::new(0., y + 0.1, 0.1 * z),
                    Vec3::new(-0.2, y + 0.36, 0.9 * z),
                    0.16,
                );
            }
        });
    }
    let p = Vec2::new(-30., 92.);
    dhow(s, p, 0.4, LOW);
    let p = Vec2::new(20., -96.);
    s.taper(
        [122, 98, 82],
        [p.x, p.y, 5., 5.],
        high(p) - 1.,
        high(p) + 4.6,
        [1., 1.],
    );
    let q = Vec2::new(52., 2.);
    folk(s, &[(q.x, q.y), (q.x + 1.5, q.y + 0.6)], high(q));
}
