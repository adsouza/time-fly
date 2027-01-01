//! A lighthouse with shops in, some wrestlers on a wall, and a town where the streets have got ceilings.
use super::*;

/// The fort at Dahab, with the light in the middle. The sea's at `+x`.
pub(super) fn dahab(s: &mut Site) {
    let lit = s.phase == Some("light");
    let high = |p: Vec2| LOW + 0.2 + 1.1 * ease(56., 36., p.length()) + 0.2 * slow(p, 0.09);
    ground(s, [78., 78.], [56, 56], high, |p, _, _| sandy(p));
    let y = LOW + 1.4;
    let c: Colour = if lit {
        [214, 186, 150]
    } else {
        [186, 154, 124]
    };
    let (l, w) = (24., 20.);
    let h = if lit { 5.4 } else { 1.2 };
    for d in [-1., 1.] {
        s.block(c, [0., w * d, 2. * l, 1.5], y - 1., y + h);
        s.block(
            c,
            [-l * d, 0., 1.5, 2. * w],
            y - 1.,
            y + if d < 0. && lit { h - 0.1 } else { h },
        );
        for x in [-l, l] {
            s.block(tone(c, 6), [x, w * d, 5., 5.], y - 1., y + 1.25 * h);
        }
        // Shops all the way round. This one's got spice in, and so's the next one.
        for i in 0..8 {
            let at = [-19.2 + 5.5 * i as f32, d * (w - 3.6), 5., 5.4];
            if lit {
                s.block(tone(c, -10), at, y - 0.2, y + 3.4);
                let z = at[1] - 2.72 * d;
                s.patch(
                    DARK,
                    Vec3::new(at[0], y, z),
                    Vec2::new(0., -d),
                    [-0.7, 0.7],
                    [0., 2.2],
                );
            } else {
                s.rooms_left(tone(c, -10), at, [1, 1], 0.6, [y - 0.1, 0.9 + 0.4 * odd(i)]);
            }
        }
    }
    s.patch(
        DARK,
        Vec3::new(l + 0.78, y - 0.2, 0.),
        Vec2::X,
        [-1.5, 1.5],
        [0., if lit { 3.6 } else { 1. }],
    );
    if lit {
        for (i, (r, a, b)) in [(4.6, 0., 7.), (3.6, 7., 12.), (2.6, 12., 15.)]
            .into_iter()
            .enumerate()
        {
            let at = [0., 0., 2. * r, 2. * r];
            s.taper(
                tone(c, 6 + 5 * i as i32),
                at,
                y + a - 0.3,
                y + b,
                [1.88 * r; 2],
            );
        }
        for i in 0..5 {
            let p = 0.5 * Vec2::from_angle(1.26 * i as f32);
            s.rod(
                OAK,
                Vec3::new(p.x, y + 15., p.y),
                Vec3::new(-p.x, y + 15.9, -p.y),
                0.1,
            );
        }
        s.post(
            [246, 168, 62],
            Vec2::ZERO,
            &[(0.7, y + 15.4), (0.9, y + 16.2), (0., y + 18.)],
            8,
        );
        for i in 0..4 {
            camel(
                s,
                Vec2::new(-40. + 4.6 * i as f32, 26.),
                0.,
                high(Vec2::new(-34., 26.)),
            );
        }
        folk(
            s,
            &[
                (10., 2.),
                (11., 3.4),
                (-8., 6.),
                (-10., 5.),
                (34., 1.),
                (35., -1.),
            ],
            y,
        );
    } else {
        s.rooms_left(tone(c, 6), [0., 0., 9., 9.], [2, 2], 1., [y - 0.1, 1.6]);
        for (x, z) in [
            (38., 20.),
            (-36., 24.),
            (-30., -36.),
            (36., -26.),
            (4., 40.),
        ] {
            let p = Vec2::new(x, z);
            palm(s, p, high(p), 8.);
        }
        folk(s, &[(8., 2.), (9., 3.)], y);
    }
}

/// Beni Hasan: a row of front doors halfway up a cliff. They look out along `+z`, over the river.
pub(super) fn beni_hasan(s: &mut Site) {
    let new = s.phase == Some("painted");
    let (shelf, top) = (22., 36.);
    let high = |p: Vec2| {
        let slope = shelf * ease(66., 7., p.y);
        let up = (top - shelf) * ease(-6., -9.5, p.y) + 5. * ease(-9., -60., p.y);
        LOW + 0.2 + slope + up + 0.5 * slow(p, 0.1) * ease(3., 16., (p.y - 2.).abs())
    };
    ground(s, [124., 92.], [124, 92], high, |p, _, steep| {
        if p.y > 64. {
            return mix([112, 142, 72], [142, 156, 82], 0.5 + 0.5 * slow(p, 0.12));
        }
        mix(sandy(p), [176, 144, 104], 1.5 * steep)
    });
    let y = LOW + shelf + 0.2;
    let c: Colour = [222, 196, 152];
    // The cliff, which has got doors in it.
    let n = 15;
    for i in 0..n {
        let x = -70. + 10. * i as f32;
        let posh = [3, 4, 9, 10].contains(&i);
        let h = y + top - shelf + 1.2 * odd(i);
        s.block(
            tone(c, (12. * odd(i)) as i32 - 6),
            [x, -4.6, 10., 8.],
            y + 5.4,
            h,
        );
        for d in [-1., 1.] {
            s.block(tone(c, -4), [x + 4.1 * d, -4.6, 1.8, 8.], y - 1., y + 5.4);
        }
        s.block(tone(c, -12), [x, -5.2, 6.4, 0.6], y - 1., y + 5.4);
        s.block(DARK, [x, -4.86, 1.7, 0.2], y - 0.1, y + 3.4);
        if posh {
            for d in [-1., 1.] {
                let at = Vec2::new(x + 1.5 * d, -1.4);
                s.post(tone(c, 10), at, &[(0.56, y - 0.3), (0.48, y + 4.7)], 16);
                s.block(tone(c, 10), [at.x, at.y, 1.3, 1.3], y + 4.7, y + 5.4);
            }
        }
        if new {
            s.block([186, 92, 66], [x, -4.8, 3., 0.24], y + 3.5, y + 3.9);
            for d in [-1., 1.] {
                s.block(
                    [92, 132, 142],
                    [x + 2.5 * d, -4.84, 1., 0.16],
                    y + 0.9,
                    y + 3.6,
                );
            }
        }
    }
    // The way up. They dragged the coffins, so it's straight.
    for i in 0..s.steps(40, 20, 8) {
        let m = s.steps(40, 20, 8) as f32;
        let z = 8. + 54. * (i as f32 + 0.5) / m;
        let v = high(Vec2::new(0., z));
        s.block(tone(c, -10), [0., z, 5., 54. / m], v - 1.5, v + 0.25);
    }
    let down = high(Vec2::new(2., 30.));
    if new {
        folk(
            s,
            &[(-25., 2.), (-23., 2.6), (30., 2.), (20., 3.), (21.4, 3.)],
            y,
        );
        folk(s, &[(0., 30.), (1.2, 30.)], down + 0.3);
    } else {
        for (x, z) in [(-38., 3.), (-32., 3.4)] {
            tent(s, [226, 218, 196], Vec2::new(x, z), high(Vec2::new(x, z)));
        }
        // He's seventeen. He's got a pencil, and a great deal of wall.
        folk(s, &[(28., 1.6), (-34., 6.)], y - 0.3);
        s.block(OAK, [28.8, 0.6, 1., 0.1], y + 0.5, y + 1.6);
    }
}

/// Al-Qasr in Dakhla: a mud town with the streets roofed over, and one tall thin tower.
pub(super) fn qasr(s: &mut Site) {
    let phase = s.phase.unwrap_or("quiet");
    let q = |p: Vec2| (p / Vec2::new(68., 58.)).length() + 0.05 * slow(p, 0.06);
    let high = |p: Vec2| LOW + 0.2 + 3.4 * ease(1.1, 0.5, q(p)) + 0.25 * slow(p, 0.11);
    ground(s, [112., 98.], [80, 70], high, |p, _, _| {
        let green = ease(1.12, 1.3, q(p)) * ease(-46., -20., p.y);
        mix(
            sandy(p),
            [122, 146, 78],
            green * (0.7 + 0.4 * slow(p, 0.08)),
        )
    });
    let tower = Vec2::new(-9., 6.);
    let tall = phase != "new";
    for i in 0..13 {
        for k in 0..11 {
            let j = 13 * k + i;
            let p = Vec2::new(-60. + 10. * i as f32, -50. + 10. * k as f32)
                + Vec2::new(2.4 * odd(j) - 1.2, 2.4 * odd(j + 200) - 1.2);
            if q(p) > 0.97 || p.distance(tower) < 9. {
                continue;
            }
            let y = high(p);
            let c = tone(MUD, (28. * odd(j + 90)) as i32 - 12);
            let gone = phase == "quiet" && odd(j + 300) < 0.2;
            let at = [p.x, p.y, 7.6 + 1.2 * odd(j + 7), 7.6 + 1.2 * odd(j + 17)];
            if gone {
                s.rooms_left(c, at, [2, 1], 0.6, [y - 0.1, 2. + 1.6 * odd(j)]);
                continue;
            }
            let h = if tall {
                6. + 4.4 * odd(j + 60)
            } else {
                3.6 + 2.6 * odd(j + 60)
            };
            house(s, c, at, y, h, j);
            if tall && j % 3 != 0 && q(p + Vec2::new(6., 0.)) < 0.9 {
                // You go under somebody's bedroom to get to the shops.
                s.block(tone(c, -6), [p.x + 5., p.y, 3.4, 5.6], y + 3.1, y + h - 1.);
            }
        }
    }
    minaret(s, tower, high(tower));
    for i in 0..s.steps(60, 36, 14) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::new(84., 74.) * (0.55 + 0.45 * odd(i + 77));
        if q(p) > 1.16 && p.y > -32. {
            palm(s, p, high(p), 7. + 5. * odd(i + 177));
        }
    }
    let y = high(Vec2::new(0., 66.));
    folk(s, &[(2., 66.), (4., 67.), (-12., 64.), (20., 64.)], y);
}

/// A tall mud house with a dark door, and a beam over it with writing on.
fn house(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y: f32, h: f32, i: usize) {
    s.taper(c, [x, z, l, w], y - 1.2, y + h, [0.95 * l, 0.95 * w]);
    s.block(
        tone(c, -20),
        [x, z, 0.8 * l, 0.8 * w],
        y + h - 0.1,
        y + h + 0.06,
    );
    if !s.near() {
        return;
    }
    let front = z + 0.5 * w;
    s.block(DARK, [x + 0.8, front - 0.05, 1.3, 0.3], y - 0.1, y + 2.2);
    s.block(OAK, [x + 0.8, front, 2.1, 0.36], y + 2.2, y + 2.5);
    for k in 1..(h / 2.8) as usize {
        let u = x - 1.6 + 1.1 * (i % 3) as f32;
        let up = y + 2.9 * k as f32 + 0.8;
        s.block(DARK, [u, front - 0.1, 0.6, 0.3], up, up + 0.8);
    }
}

/// Three storeys and a pointed hat, twenty-one metres. It's the oldest thing here, and it's got a wooden balcony.
fn minaret(s: &mut Site, p: Vec2, y: f32) {
    let c: Colour = [206, 174, 132];
    s.taper(c, [p.x, p.y, 5.2, 5.2], y - 1., y + 8., [4.6, 4.6]);
    s.post(c, p, &[(2.1, y + 8.), (1.8, y + 13.5)], 8);
    s.post(c, p, &[(1.5, y + 13.5), (1.2, y + 18.)], 12);
    s.post(c, p, &[(1.4, y + 18.), (1.2, y + 19.4), (0., y + 21.)], 12);
    for (r, h) in [(3., 8.), (2.4, 13.5), (1.9, 18.)] {
        s.post(OAK, p, &[(r, y + h - 0.15), (r, y + h + 0.15)], 8);
    }
    s.block(tone(c, 8), [p.x, p.y - 7., 12., 8.], y - 1., y + 4.6);
    s.post(
        [226, 206, 172],
        p - Vec2::Y * 7.,
        &[(2.6, y + 4.6), (2., y + 6.4), (0., y + 7.2)],
        12,
    );
}
