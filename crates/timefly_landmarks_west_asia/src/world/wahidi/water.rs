//! Three places that are all about water, and two of them mostly haven't got any.
use super::*;

/// The tanks at Aden. It hardly ever rains, and when it does it's all at once, so they built the mountain some cups. When the
/// top one's full it tips into the next one. Somebody must have been so pleased, the first time.
pub(super) fn tanks(s: &mut Site) {
    let full = s.phase == Some("full");
    let half = [150., 170.];
    let bed = |z: f32| 9. * (0.035 * z).sin();
    let fall = |z: f32| 46. * ease(104., -120., z);
    let high = |p: Vec2| {
        let side = ease(146., 118., p.x.abs()) * ease(-166., -136., p.y) * ease(166., 130., p.y);
        let out = (p.x - bed(p.y)).abs();
        let rock = 9. * slow(p, 0.06) * ease(28., 50., out)
            + 3. * (0.21 * p.y + 0.1 * p.x).sin() * ease(24., 36., out);
        LOW + side * (4. + fall(p.y) + (46. * ease(18., 74., out) + rock) * ease(122., 40., p.y))
    };
    ground(s, half, [124, 140], high, |p, _, steep| {
        let rock = mix([142, 112, 92], [106, 84, 74], 0.5 + 0.9 * slow(p, 0.05));
        let floor = mix(
            [196, 176, 146],
            rock,
            ease(10., 26., (p.x - bed(p.y)).abs()),
        );
        mix(floor, [122, 94, 80], ease(0.6, 1.4, steep))
    });
    let c: Colour = [226, 208, 180];
    for (i, z) in [-112., -86., -60., -33., -5., 25., 56.]
        .into_iter()
        .enumerate()
    {
        let (x, r) = (bed(z), 9. + 0.9 * i as f32);
        let y = LOW + 4. + fall(z + r) + 7.;
        // Round one end and straight the other. They hadn't got a square mountain.
        let ring: Vec<Vec2> = (0..18)
            .map(|k| {
                Vec2::new(x, z) + r * Vec2::from_angle(TAU * k as f32 / 18.) * Vec2::new(1.15, 1.)
            })
            .collect();
        for k in 0..18 {
            let (a, b) = (ring[k], ring[(k + 1) % 18]);
            s.girder(
                tone(c, (i as i32 * 5) % 13 - 6),
                1.5,
                point(a, y),
                point(b, y),
                [y - 15., y - 15.],
            );
        }
        s.polygon(
            if full { [86, 146, 142] } else { tone(c, -26) },
            &ring,
            y - 15.,
            y - if full { 1.2 } else { 7. },
        );
        for k in 0..6 {
            let p = Vec2::new(x + 1.32 * r + 1.3, z - 0.6 * r + 2. * k as f32);
            s.block(
                tone(c, 9),
                [p.x, p.y, 3., 2.1],
                y - 9.,
                y + 0.3 - 0.9 * k as f32,
            );
        }
        if full && i < 6 {
            s.block([176, 212, 212], [x, z + r + 1., 3., 1.], y - 7., y - 0.9);
        }
    }
    // The bottom one's the biggest, because it gets everybody's.
    let (z, r, y) = (96., 17., LOW + 13.);
    s.post(c, Vec2::new(0., z), &[(r + 2., LOW), (r + 1.6, y)], 26);
    s.ring(tone(c, 12), Vec2::new(0., z), [r, r + 1.7], y - 0.1, y + 1.);
    s.post(
        if full { [86, 146, 142] } else { tone(c, -30) },
        Vec2::new(0., z),
        &[(r, y), (r, y + 0.58)],
        26,
    );
    for k in [-1., 1.] {
        let n = s.steps(16, 12, 6);
        for i in 0..n {
            let at = |i: usize| {
                let z = -100. + 190. * i as f32 / n as f32;
                let p = Vec2::new(bed(z) + 26. * k, z);
                point(p, high(p) + 1.1)
            };
            let (a, b) = (at(i), at(i + 1));
            s.girder(tone(c, -9), 2., a, b, [a.y - 5., b.y - 5.]);
        }
    }
    crowd(
        s,
        if full { 14 } else { 22 },
        [-26., 108., 16., 16.],
        high(Vec2::new(-26., 108.)) + 0.3,
    );
    for i in 0..s.steps(26, 18, 6) {
        let p = Vec2::new(
            if i % 2 == 0 { 34. } else { -36. } + 16. * odd(i),
            72. + 50. * odd(i + 20),
        );
        if on(p, half) {
            bush(s, p, high(p), 4. + 3. * odd(i), i);
        }
    }
    let p = Vec2::new(-60., -84.);
    bush(s, p, high(p), 21., 1);
}

/// A flamingo. It's got its head in the soup.
fn flamingo(s: &mut Site, p: Vec2, turn: f32, y: f32) {
    if !s.near() {
        return;
    }
    let pink: Colour = [242, 176, 172];
    s.placed(p, turn, |s| {
        s.beam(
            [226, 122, 122],
            Vec3::new(0., y - 0.3, 0.),
            Vec3::new(0., y + 0.8, 0.),
            0.05,
        );
        s.taper(pink, [0., 0., 0.66, 0.3], y + 0.75, y + 1.1, [0.5, 0.2]);
        if s.full() {
            s.beam(
                pink,
                Vec3::new(0.28, y + 0.95, 0.),
                Vec3::new(0.46, y + 1.45, 0.),
                0.07,
            );
            s.beam(
                pink,
                Vec3::new(0.46, y + 1.45, 0.),
                Vec3::new(0.64, y + 1.36, 0.),
                0.09,
            );
            s.block(SHADE, [0.68, 0., 0.1, 0.05], y + 1.24, y + 1.34);
        }
    });
}

/// The salt pans at Aden. You let the sea in and shut the door, and the sun drinks the wet bit and leaves the salt. The
/// windmills lift it over the wall. The flamingos came to help, they said.
pub(super) fn pans(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [210., 180.];
    let high = |p: Vec2| {
        let side = ease(206., 166., p.x.abs()) * ease(-176., -140., p.y);
        LOW + side * 1.4 * ease(66., 58., p.y + 5. * (0.05 * p.x).sin())
    };
    ground(s, half, [110, 96], high, |p, y, _| {
        if y < LOW + 0.3 && p.y > 50. {
            return mix([126, 172, 166], [62, 116, 132], ease(66., 130., p.y));
        }
        mix([206, 196, 172], [182, 168, 142], 0.5 + 0.9 * slow(p, 0.05))
    });
    let y = LOW + 1.4;
    let soup: [Colour; 6] = [
        [206, 226, 222],
        [226, 166, 142],
        [156, 186, 152],
        [222, 196, 142],
        [186, 212, 216],
        [212, 142, 132],
    ];
    for i in 0..5 {
        for k in 0..4 {
            let p = Vec2::new(-100. + 50. * i as f32, -106. + 41. * k as f32);
            s.block([196, 182, 152], [p.x, p.y, 48., 39.], y - 1., y + 1.1);
            s.block(soup[(i * 2 + k * 5) % 6], [p.x, p.y, 44., 35.], y, y + 1.16);
            if k == 1 && i % 2 == 0 {
                for j in 0..9 {
                    let q = p + Vec2::new(-15. + 15. * (j % 3) as f32, -11. + 11. * (j / 3) as f32);
                    s.post([250, 250, 250], q, &[(3.4, y + 1.1), (0., y + 3.9)], 8);
                }
            }
        }
    }
    for (i, x) in [-125., -25., 75.].into_iter().enumerate() {
        let p = Vec2::new(x, 36.);
        s.post(
            [226, 214, 190],
            p,
            &[(3.6, y), (2.6, y + 11.), (0., y + 14.)],
            10,
        );
        if now && i != 1 {
            continue;
        }
        let hub = Vec3::new(p.x, y + 10.6, p.y + 4.);
        s.beam(OAK, hub - Vec3::Z * 4., hub, 0.4);
        for k in 0..6 {
            let a = PI * (k as f32 + 0.3 * i as f32) / 3.;
            let d = Vec3::new(a.cos(), a.sin(), 0.);
            s.beam(OAK, hub, hub + 8. * d, 0.18);
            if !now {
                let w = Vec3::new(-a.sin(), a.cos(), 0.);
                s.beam(LIME, hub + 7.4 * d + w, hub + 3. * d + 0.6 * w, 1.1);
            }
        }
    }
    // A tall white heap, for the ship.
    s.post(
        [250, 250, 250],
        Vec2::new(122., 34.),
        &[(15., y - 0.5), (0., y + 21.)],
        14,
    );
    for i in 0..if now { 90 } else { 50 } {
        let p = Vec2::new(-96. + 150. * odd(i), 74. + 24. * odd(i + 60));
        flamingo(s, p, 6. * odd(i + 7), LOW + 0.1);
    }
    crowd(s, if now { 8 } else { 24 }, [60., 34., 50., 8.], y + 0.2);
    if !now {
        for i in 0..7 {
            camel(s, Vec2::new(-90. + 9. * i as f32, 40.), 0., y);
        }
    }
    for i in 0..s.steps(40, 26, 8) {
        let p = Vec2::new(-130. + 260. * odd(i), 52. + 7. * odd(i + 40));
        bush(s, p, y, 1.2 + 1. * odd(i), i);
    }
}

/// Shuran. It's a mountain, and somebody's taken the lid off, and it's full of green sea. The sea got in underneath. It
/// didn't ask.
pub(super) fn shuran(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [330., 330.];
    let lake = |p: Vec2| {
        let a = p.y.atan2(p.x);
        p.length() / (1. + 0.05 * (2. * a).sin() + 0.02 * (7. * a).sin())
    };
    let high = |p: Vec2| {
        let r = lake(p);
        let out = 1. - ease(150., 262., r);
        let rim = 58. + 11. * (p.y.atan2(p.x) + 2.).sin() + 7. * slow(p, 0.03);
        let gully = 5. * (13. * p.y.atan2(p.x)).sin() * ease(112., 130., r) * ease(210., 150., r);
        LOW + ease(326., 290., p.length())
            * (3. + (rim + gully) * ease(98., 138., r).min(out))
            * ease(90., 97., r)
    };
    ground(s, half, [170, 170], high, |p, y, steep| {
        let r = lake(p);
        if r < 93. {
            return mix([62, 142, 112], [26, 92, 82], ease(92., 50., r));
        }
        let sand = mix([216, 196, 162], [176, 152, 126], 0.5 + 0.9 * slow(p, 0.03));
        let ash = mix([156, 128, 108], [112, 90, 82], 0.5 + 0.9 * slow(p, 0.04));
        mix(
            mix(sand, ash, ease(LOW + 8., LOW + 26., y)),
            [132, 104, 90],
            ease(0.6, 1.3, steep),
        )
    });
    for i in 0..s.steps(170, 100, 26) {
        let a = TAU * i as f32 / s.steps(170, 100, 26) as f32;
        if (a - 1.4).abs() < 0.35 {
            continue;
        }
        let w = 1. + 0.05 * (2. * a).sin() + 0.02 * (7. * a).sin();
        let p = Vec2::from_angle(a) * w * (93. + 5. * odd(i));
        bush(s, p, high(p) - 0.2, 4. + 2.6 * odd(i), i);
    }
    let p = Vec2::from_angle(1.4) * 103.;
    crowd(
        s,
        if now { 16 } else { 5 },
        [p.x, p.y, 20., 5.],
        high(p) + 0.2,
    );
    if now {
        for i in 0..5 {
            let q = Vec2::from_angle(1.25 + 0.08 * i as f32) * 84.;
            s.post(
                [176, 122, 92],
                q,
                &[(0.18, LOW - 0.1), (0.2, LOW + 0.35), (0., LOW + 0.5)],
                6,
            );
        }
    } else {
        for i in 0..8 {
            let p = Vec2::from_angle(1.15 + 0.07 * i as f32) * 109.;
            camel(s, p, 3., high(p));
        }
    }
}
