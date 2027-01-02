//! Squares. You walk round them in the evening, one way if you're a girl and the other way if you're a boy, and if
//! you're a fly you go over the top.
use super::*;
use std::f32::consts::FRAC_PI_2;

/// A flat square with a hedge and trees, `half` across, and a bandstand if it's `grand`.
fn praca(s: &mut Site, at: Vec2, half: [f32; 2], y: f32, grand: bool) {
    let [l, w] = half;
    s.block(
        [206, 196, 178],
        [at.x, at.y, 2. * l, 2. * w],
        y - 0.8,
        y + 0.68,
    );
    for (x, z) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
        let r = [at.x + x * l, at.y + z * w, 0.62 * l, 0.62 * w];
        s.block([112, 142, 72], r, y + 0.6, y + 1.3);
        s.boulder([222, 82, 96], at + Vec2::new(x * l, z * w), y + 1.1, 1.1);
        bush(
            s,
            at + Vec2::new(1.5 * x * l, 1.5 * z * w),
            y + 0.7,
            6.5,
            (4. * x + z + 9.) as usize,
        );
    }
    if grand {
        s.post([216, 206, 190], at, &[(3.2, y + 0.6), (3.2, y + 1.7)], 8);
        for i in 0..8 {
            let p = at + 2.8 * Vec2::from_angle(0.785 * i as f32 + 0.39);
            s.post([92, 132, 122], p, &[(0.1, y + 1.7), (0.1, y + 4.6)], 5);
        }
        s.post(
            [176, 86, 72],
            at,
            &[(3.7, y + 4.5), (1.2, y + 5.8), (0., y + 7.2)],
            8,
        );
    } else {
        s.post(
            [222, 214, 196],
            at,
            &[
                (1.3, y + 0.6),
                (1.1, y + 1.9),
                (0.7, y + 2.1),
                (0.5, y + 4.),
            ],
            8,
        );
        s.boulder([126, 112, 96], at, y + 3.8, 0.9);
    }
}

/// A church with two towers, or with one if it's a small place. The front's at `+z`.
fn church(s: &mut Site, p: Vec2, turn: f32, y: f32, c: Colour, towers: &[f32]) {
    s.placed(p, turn, |s| {
        s.block(c, [0., -9., 11., 20.], y - 1., y + 8.);
        s.placed(Vec2::new(0., -9.), 0.5 * PI, |s| {
            s.ridged(TILE, [0., 0., 20.6, 12.], y + 7.9, 3.2);
        });
        s.block(c, [0., 1., 12., 1.2], y - 1., y + 9.);
        s.taper(c, [0., 1., 12., 1.2], y + 9., y + 12.4, [0.6, 1.2]);
        s.light(
            [92, 62, 46],
            Vec3::new(0., y + 0.1, 1.62),
            Vec2::Y,
            [2.2, 4.],
            true,
        );
        s.light(DARK, Vec3::new(0., y + 5.8, 1.62), Vec2::Y, [1.4, 2.], true);
        for &x in towers {
            s.block(c, [x, 0.4, 3.8, 3.8], y - 1., y + 11.);
            s.block(WHITE, [x, 0.4, 4.2, 4.2], y + 10.9, y + 11.3);
            s.light(DARK, Vec3::new(x, y + 7.8, 2.32), Vec2::Y, [1.1, 2.1], true);
            s.taper(c, [x, 0.4, 3.9, 3.9], y + 11.2, y + 14.8, [0.3, 0.3]);
        }
    });
}

/// Houses, each one [where it is, which way it looks, how high]. The rest of the town's round the outside already.
fn homes(s: &mut Site, all: &[(f32, f32, f32, usize)], high: impl Fn(Vec2) -> f32) {
    for (i, &(x, z, turn, floors)) in all.iter().enumerate() {
        let p = Vec2::new(x, z);
        casa(
            s,
            PAINT[(5 * i + floors) % 6],
            p,
            turn,
            high(p),
            [15., 9.],
            floors,
        );
    }
}

/// Nova Sintra. It's the town in the clouds, and it's got a hedge made entirely of flowers.
pub(super) fn sintra(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [80., 80.];
    let high = |p: Vec2| LOW + 1. + 3. * ease(-10., -76., p.y) + 0.3 * slow(p, 0.05);
    ground(s, half, [64, 64], high, |p, _, _| {
        if (p.y.abs() - 26.).abs() < 5. || (p.x.abs() - 29.).abs() < 4. {
            return [176, 162, 142];
        }
        mix([112, 142, 76], [142, 146, 86], 0.5 + 0.8 * slow(p, 0.06))
    });
    praca(s, Vec2::ZERO, [24., 17.], high(Vec2::ZERO), true);
    homes(
        s,
        &[
            (-38., -9., FRAC_PI_2, 1),
            (-38., 9., FRAC_PI_2, 1),
            (38., -9., -FRAC_PI_2, 2),
            (38., 9., -FRAC_PI_2, 1),
        ],
        high,
    );
    let p = Vec2::new(0., 36.);
    church(s, p, PI, high(p), [236, 232, 220], &[-7.]);
    for i in 0..s.steps(40, 26, 12) {
        let k = i as f32;
        let (p, q) = if i < 20 {
            (Vec2::new(-34. + 3.4 * k, 20.), 0)
        } else {
            (Vec2::new(-34. + 3.4 * (k - 20.), -20.), 1)
        };
        let y = high(p);
        s.boulder([92, 132, 66], p, y - 0.3, 1.4);
        if s.full() {
            s.boulder(
                [[226, 62, 82], [236, 142, 172]][(i + q) % 2],
                p + Vec2::new(0.6, 0.5),
                y + 0.5,
                0.42,
            );
        }
    }
    wood(s, half, 60, 9., high, |p| {
        p.x.abs() < 48. && p.y > -34. && p.y < 62.
    });
    let y = high(Vec2::ZERO) + 0.68;
    folk(
        s,
        &[(5., 1.), (6.5, 2.), (-8., 0.), (-1., 11.), (1., 11.5)],
        y,
    );
    if !now {
        // The band. There's a sad song and it's called a morna, and everybody asks for it.
        folk(s, &[(-1.2, 0.), (0.4, 1.), (1.4, -0.6)], y + 1.);
    } else {
        for x in [-17., 17.] {
            s.post(
                [72, 82, 86],
                Vec2::new(x, 15.),
                &[(0.1, y), (0.08, y + 4.)],
                5,
            );
            s.boulder([246, 236, 196], Vec2::new(x, 15.), y + 3.9, 0.36);
        }
    }
}

/// The Plató, in Praia. It's a flat bit that sticks up, so they put the important things on it.
pub(super) fn praia(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [86., 76.];
    let high = |p: Vec2| LOW + 1. + 0.2 * slow(p, 0.04);
    ground(s, half, [66, 58], high, |p, _, _| {
        if p.x.abs() < 60. && p.y.abs() < 54. {
            return tone([166, 156, 142], (7. * slow(p, 0.09)) as i32);
        }
        mix([156, 132, 98], [142, 142, 86], 0.5 + 0.8 * slow(p, 0.05))
    });
    let y = high(Vec2::ZERO);
    praca(s, Vec2::ZERO, [25., 20.], y, !now);
    church(s, Vec2::new(0., -32.), 0., y, [238, 226, 196], &[-7.6, 7.6]);
    // The town hall. It's got a clock so nobody can say they didn't know.
    s.placed(Vec2::new(47., 0.), 0.5 * PI, |s| {
        let c: Colour = [226, 182, 112];
        s.block(c, [0., 0., 34., 11.], y - 1., y + 8.4);
        s.taper(TILE, [0., 0., 35., 12.], y + 8.4, y + 11., [26., 0.4]);
        s.block(c, [0., 3.4, 6., 6.], y - 1., y + 14.);
        s.block(WHITE, [0., 3.4, 6.4, 6.4], y + 13.8, y + 14.3);
        s.taper(TILE, [0., 3.4, 6.2, 6.2], y + 14.2, y + 17., [0.4, 0.4]);
        s.light(DARK, Vec3::new(0., y, 6.42), Vec2::Y, [2.2, 4.], true);
        s.block([246, 242, 232], [0., 6.44, 2., 0.1], y + 10.6, y + 12.6);
        for f in 0..2 {
            for i in 0..8 {
                let x = -14.6 + 3.3 * i as f32 + if i > 3 { 6.1 } else { 0. };
                let z = y + 1.1 + 4. * f as f32;
                s.light(DARK, Vec3::new(x, z, 5.52), Vec2::Y, [1.1, 2.3], true);
            }
        }
    });
    for i in 0..s.steps(14, 14, 7) {
        let p = Vec2::new(-27. + 9. * (i % 7) as f32, if i < 7 { -23. } else { 23. });
        palm(s, p, y, if i == 0 { 11. } else { 9. + 1.5 * odd(i) });
    }
    folk(
        s,
        &[
            (7., 3.),
            (8.5, 4.),
            (-9., 2.),
            (-3., -12.),
            (12., 12.),
            (14., 11.),
        ],
        y + 0.68,
    );
}

/// São Filipe. The big houses are called sobrados. The family had the upstairs, where there's a breeze, and the
/// people who did all the work had the downstairs.
pub(super) fn filipe(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [96., 106.];
    // The town stops, and then there's a cliff, and then there's a black beach.
    let edge = |p: Vec2| p.y - 58. - 5. * (0.05 * p.x).sin();
    let high = |p: Vec2| {
        LOW + 0.2 + 19. * ease(8., -3., edge(p)) + 4. * ease(0., -90., p.y) + 0.2 * slow(p, 0.05)
    };
    ground(s, half, [84, 92], high, |p, y, steep| {
        if y < LOW + 1. {
            let d = edge(p);
            let foam = ease(0.4, 0.9, (0.4 * d).sin());
            let sea = mix([62, 122, 142], [226, 236, 234], foam * ease(36., 20., d));
            return mix([66, 60, 60], sea, ease(16., 22., d));
        }
        if steep > 0.9 {
            return tone([112, 82, 66], (9. * (0.9 * y).sin()) as i32);
        }
        if p.x.abs() < 50. && p.y > -46. {
            return [172, 156, 136];
        }
        mix([156, 132, 92], [132, 142, 82], 0.5 + 0.8 * slow(p, 0.05))
    });
    let y = high(Vec2::new(0., 6.));
    praca(s, Vec2::new(0., 6.), [21., 15.], y, now);
    homes(
        s,
        &[
            (-35., -9., FRAC_PI_2, 2),
            (-35., 9., FRAC_PI_2, 2),
            (35., -9., -FRAC_PI_2, 2),
            (35., 9., -FRAC_PI_2, 1),
            (-22., -24., 0., 2),
            (22., -24., 0., 2),
        ],
        high,
    );
    let p = Vec2::new(0., -22.);
    church(s, p, 0., high(p), [196, 212, 222], &[-7.6, 7.6]);
    // Two old guns looking at the sea. There's nobody coming. They look anyway.
    for x in [-9., 9.] {
        let z = 46.;
        let y = high(Vec2::new(x, z));
        s.block(OAK, [x, z, 1.1, 1.8], y - 0.2, y + 0.7);
        s.rod(
            [62, 62, 66],
            Vec3::new(x, y + 0.9, z - 1.3),
            Vec3::new(x, y + 1.1, z + 1.7),
            0.24,
        );
    }
    s.block(
        [206, 196, 178],
        [0., 49.5, 76., 0.8],
        high(Vec2::new(0., 49.)) - 1.,
        high(Vec2::new(0., 49.)) + 1.,
    );
    for i in 0..s.steps(12, 12, 6) {
        let p = Vec2::new(-55. + 10. * i as f32, -52. - 5. * odd(i));
        palm(s, p, high(p), if i == 5 { 14. } else { 8. + 3. * odd(i) });
    }
    folk(s, &[(5., 9.), (6.5, 10.), (-8., 4.)], y + 0.68);
    folk(s, &[(-4., 44.), (-2.6, 44.6)], high(Vec2::new(-3., 44.)));
    if now {
        folk(s, &[(20., 72.), (22., 73.)], high(Vec2::new(20., 72.)));
    }
}

/// Tarrafal. It was a prison for people who disagreed. It's a museum now, and the door's open, and they keep it open.
pub(super) fn tarrafal(s: &mut Site) {
    let half = [150., 130.];
    let high = |p: Vec2| LOW + 0.9 + 0.3 * slow(p, 0.05);
    ground(s, half, [92, 80], high, |p, _, _| {
        mix([186, 146, 106], [162, 142, 92], 0.5 + 0.8 * slow(p, 0.04))
    });
    let y = LOW + 0.8;
    let wall: Colour = [226, 214, 190];
    let (l, w) = (82., 62.);
    for (x, z, a, b) in [
        (0., -w, 2. * l, 1.),
        (-l, 0., 1., 2. * w),
        (l, 0., 1., 2. * w),
        (-46., w, 2. * l - 92., 1.),
        (46., w, 2. * l - 92., 1.),
    ] {
        s.block(wall, [x, z, a, b], y - 0.6, y + 3.6);
    }
    s.block([236, 228, 208], [0., w, 21., 7.], y - 0.6, y + 5.);
    s.taper(TILE, [0., w, 22., 8.], y + 5., y + 7.6, [15., 0.4]);
    s.light(DARK, Vec3::new(0., y, w + 3.52), Vec2::Y, [4., 3.9], true);
    s.light(
        DARK,
        Vec3::new(0., y, w - 3.52),
        Vec2::NEG_Y,
        [4., 3.9],
        true,
    );
    for (x, z) in [(-l, -w), (l, -w), (-l, w), (l, w)] {
        s.block(wall, [x, z, 5., 5.], y - 0.6, y + 6.4);
        s.taper(TILE, [x, z, 5.8, 5.8], y + 6.4, y + 8.2, [0.4, 0.4]);
    }
    for i in 0..6 {
        let (x, z) = (-46. + 46. * (i % 3) as f32, if i < 3 { -32. } else { 8. });
        s.block([216, 202, 176], [x, z, 30., 9.], y - 0.6, y + 3.8);
        s.ridged(TILE, [x, z, 31., 10.], y + 3.7, 2.1);
        for k in 0..7 {
            s.block(
                DARK,
                [x - 12. + 4. * k as f32, z + 4.52, 1.2, 0.12],
                y + 1.5,
                y + 2.7,
            );
        }
        s.block([112, 132, 142], [x + 2., z + 4.56, 1.3, 0.12], y, y + 2.5);
    }
    for i in 0..s.steps(14, 14, 7) {
        let p = Vec2::new(-65. + 10. * i as f32, 30. + 3. * odd(i));
        bush(
            s,
            p,
            high(p),
            if i == 3 { 10. } else { 6. + 2. * odd(i) },
            i,
        );
    }
    folk(
        s,
        &[(2., 46.), (3.6, 47.), (-20., 20.), (30., 21.)],
        y + 0.2,
    );
}
