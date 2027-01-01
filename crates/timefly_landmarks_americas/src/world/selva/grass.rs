//! Grass: some of it's under water, and some of it's lit up.
use super::*;

/// The Pantanal, which is a field for half the year and a lake for the other half, and can't decide.
pub(super) fn pantanal(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let half = [220., 190.];
    let creek = [
        (-220., 70., 17.),
        (-90., 26., 20.),
        (10., 44., 26.),
        (90., 6., 18.),
        (220., -40., 19.),
    ];
    let dip = |p: Vec2| {
        let k = (0.045 * p.x + 0.9 * (0.03 * p.y).sin()).sin() * (0.05 * p.y).cos();
        along(p, &creek).min(26. * (0.35 - k))
    };
    let high = |p: Vec2| 1.1 * ease(0., 9., dip(p)) + 0.8 * ease(16., 34., dip(p));
    ground(s, half, [134, 116], high, |p, _, _| {
        let d = dip(p);
        if d < 0. {
            mix([122, 146, 142], [72, 102, 116], -0.08 * d)
        } else {
            mix(
                [112, 152, 72],
                [176, 172, 96],
                0.05 * d - 0.2 + 0.2 * (0.2 * p.x).sin(),
            )
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let home = Vec2::new(-20., -34.);
    let inside = |p: Vec2| (p / Vec2::from(half)).length() < 0.76;
    jungle(s, half, 330, 12., true, hi, |p| {
        dip(p) > 24. && p.length() > 22. && p.distance(home) > 34.
    });
    for i in 0..s.steps(260, 150, 40) {
        // Lilies like trays. You could stand a cup of tea on one, or a small bird.
        let p = Vec2::new(-170. + 340. * odd(i + 5), -140. + 280. * odd(i + 405));
        if dip(p) < -2. && inside(p) && along(p, &[(-60., 38., 0.), (60., 24., 0.)]) > 6. {
            let r = 0.5 + 0.6 * odd(i + 805);
            s.post([104, 152, 76], p, &[(r, LOW), (r, LOW + 0.1)], 9);
            if i % 5 == 0 {
                s.boulder([240, 196, 212], p, LOW + 0.26, 0.24);
            }
        }
    }
    // The big nest. It's had the same people in it for years, and they never finish.
    let g = hi(Vec2::ZERO);
    let bark = [152, 136, 116];
    s.post(
        bark,
        Vec2::ZERO,
        &[(0.7, g - 0.4), (0.5, g + 9.), (0.3, g + 14.)],
        8,
    );
    for i in 0..5 {
        let a = 1.26 * i as f32 + 0.3;
        let y = g + 8.4 + 0.8 * (i % 3) as f32;
        let v = Vec2::from_angle(a) * 4.6;
        s.beam(bark, Vec3::new(0., y, 0.), point(v, y + 3.), 0.2);
        s.boulder([226, 142, 176], v, y + 3.8, 1.3);
    }
    s.post(
        [126, 104, 80],
        Vec2::ZERO,
        &[(0.6, g + 13.), (1.7, g + 14.), (1.5, g + 14.7)],
        12,
    );
    for (x, z, up) in [(-0.6, 0.2, 1.5), (0.8, -0.3, 1.2), (0.2, 0.7, 0.7)] {
        let y = g + 14.5;
        for q in [-0.12, 0.12] {
            s.rod(
                SOOT,
                Vec3::new(x, y, z + q),
                Vec3::new(x, y + 0.6 * up, z + q),
                0.04,
            );
        }
        s.boulder([244, 242, 236], Vec2::new(x, z), y + 0.8 * up, 0.36 * up);
        s.rod(
            [196, 62, 52],
            Vec3::new(x + 0.1, y + up, z),
            Vec3::new(x + 0.2, y + 1.24 * up, z),
            0.12,
        );
        s.rod(
            SOOT,
            Vec3::new(x + 0.2, y + 1.2 * up, z),
            Vec3::new(x + 0.26, y + 1.7 * up, z),
            0.13,
        );
        s.rod(
            SOOT,
            Vec3::new(x + 0.26, y + 1.62 * up, z),
            Vec3::new(x + 0.8, y + 1.7 * up, z),
            0.06,
        );
    }
    for i in 0..9 {
        // Capybaras. Everybody gets on with them.
        let p = Vec2::new(
            14. + 3. * (i % 5) as f32 + odd(i),
            8. + 3.4 * (i / 5) as f32,
        );
        if dip(p) > 0. {
            beast(
                s,
                [152, 106, 70],
                p,
                TAU * odd(i + 15),
                hi(p),
                [1., 0.5, 0.5],
                0.24,
            );
        }
    }
    for i in 0..s.steps(40, 26, 0) {
        // And caimans, all along the edge with their mouths open. It's how they do cooling down.
        let p = Vec2::new(-150. + 7.6 * i as f32, 0.);
        let z = (0..60).map(|k| -30. + 2. * k as f32).find(|&z| {
            let d = along(Vec2::new(p.x, z), &creek);
            (1. ..3.2).contains(&d)
        });
        let Some(z) = z else { continue };
        s.placed(Vec2::new(p.x, z), 1.2 + 0.6 * odd(i), |s| {
            let y = hi(Vec2::new(p.x, z)) - 0.4;
            s.taper([92, 98, 72], [0., 0., 1.5, 0.44], y, y + 0.36, [1.1, 0.24]);
            s.taper([92, 98, 72], [-1.2, 0., 1.4, 0.26], y, y + 0.24, [1., 0.08]);
            s.block([92, 98, 72], [1.04, 0., 0.7, 0.26], y + 0.06, y + 0.18);
            s.rod(
                [92, 98, 72],
                Vec3::new(0.74, y + 0.24, 0.),
                Vec3::new(1.34, y + 0.5, 0.),
                0.07,
            );
        });
    }
    for i in 0..12 {
        let at = Vec3::new(
            -50. + 90. * odd(i + 25),
            12. + 9. * odd(i + 125),
            -50. + 80. * odd(i + 225),
        );
        glider(s, [52, 82, 182], at, TAU * odd(i + 325), 1.2);
    }
    if phase == "park" {
        beast(
            s,
            [222, 166, 82],
            Vec2::new(-14., 4.),
            0.5,
            hi(Vec2::new(-14., 4.)),
            [1.5, 0.5, 0.56],
            0.5,
        );
        canoe(
            s,
            [122, 142, 112],
            Vec2::new(16., 46.),
            0.2,
            &[(-1.2, 0.), (0.4, 0.), (1.6, 0.)],
        );
    }
    if phase != "quiet" {
        let y = hi(home) + 0.9;
        for k in 0..5 {
            for z in [-3.6, 3.6] {
                s.block(
                    OAK,
                    [home.x - 8. + 4. * k as f32, home.y + z, 0.4, 0.4],
                    y - 2.,
                    y,
                );
            }
        }
        let wall = if phase == "cows" {
            [226, 216, 196]
        } else {
            [152, 176, 132]
        };
        cottage(s, [wall, [172, 92, 66]], [home.x, home.y, 18., 8.], y, 3.);
    }
    if phase == "cows" {
        for i in 0..34 {
            let p = home + Vec2::new(24. + 40. * odd(i + 35), -34. + 50. * odd(i + 135));
            if dip(p) > 4. {
                let c = [[232, 226, 212], [206, 186, 156]][i % 2];
                beast(
                    s,
                    c,
                    p,
                    0.4 + 0.7 * odd(i + 235),
                    hi(p),
                    [1.8, 0.7, 0.8],
                    0.7,
                );
            }
        }
        for (x, z) in [(20., -26.), (70., -20.)] {
            let p = Vec2::new(x, z);
            beast(s, [122, 82, 56], p, 0.3, hi(p), [1.7, 0.5, 0.7], 0.8);
            folk(s, &[(x, z)], hi(p) + 1.2);
        }
    }
}

/// Emas: hills as high as you, all made by somebody as big as a grain of rice.
pub(super) fn emas(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let half = [230., 200.];
    let high = |p: Vec2| 0.6 + 1.2 * (0.021 * p.x).sin() * (0.018 * p.y).cos();
    let rows = |p: Vec2| phase == "park" && p.y < -96. - 8. * (0.02 * p.x).sin();
    ground(s, half, [128, 112], high, |p, _, _| {
        if rows(p) {
            // It's beans, all the way to the sky. They stopped just here.
            return if (0.9 * p.y).sin() > 0.1 {
                [82, 142, 62]
            } else {
                [152, 82, 56]
            };
        }
        let k = (0.05 * p.x + 0.8 * (0.04 * p.y).sin()).sin() * (0.06 * p.y).cos();
        mix([176, 172, 92], [146, 156, 76], 0.5 + 0.6 * k)
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let inside = |p: Vec2| (p / Vec2::from(half)).length() < 0.75;
    for i in 0..s.steps(330, 260, 150) {
        let p = Vec2::new(-172. + 344. * odd(i + 5), -150. + 300. * odd(i + 505));
        if rows(p) || !inside(p) || p.length() < 6. {
            continue;
        }
        mound(
            s,
            p,
            hi(p),
            if i == 0 { 3. } else { 1.1 + 1.3 * odd(i + 905) },
            i,
        );
    }
    mound(s, Vec2::ZERO, hi(Vec2::ZERO), 4.6, 7);
    for i in 0..s.steps(700, 380, 0) {
        let p = Vec2::new(-90. + 180. * odd(i + 15), -80. + 160. * odd(i + 715));
        if !rows(p) {
            let c = tone([186, 180, 106], (24. * odd(i + 1115)) as i32 - 12);
            s.post(c, p, &[(0.34, hi(p) - 0.1), (0.06, hi(p) + 0.8)], 5);
        }
    }
    for i in 0..s.steps(40, 30, 16) {
        // Trees that have been in a fire and are cross. They've got bark like a cork, and they're going to be fine.
        let p = Vec2::new(-150. + 300. * odd(i + 25), -120. + 250. * odd(i + 825));
        if rows(p) || !inside(p) || p.length() < 14. {
            continue;
        }
        let y = hi(p);
        let bend = p + Vec2::from_angle(TAU * odd(i + 35)) * 1.1;
        s.beam([96, 82, 70], point(p, y - 0.4), point(bend, y + 1.7), 0.2);
        s.beam([96, 82, 70], point(bend, y + 1.7), point(p, y + 3.), 0.16);
        s.boulder([116, 142, 72], p, y + 3.7, 1.4);
    }
    // An anteater. The front end's a straw, and the back end's a broom.
    for (x, z, t) in [(9., 7., 2.6), (-46., 30., 0.4)] {
        let p = Vec2::new(x, z);
        let y = hi(p);
        let c = [92, 84, 80];
        beast(s, c, p, t, y, [1.3, 0.5, 0.5], 0.44);
        if s.near() {
            s.placed(p, t, |s| {
                s.rod(
                    c,
                    Vec3::new(0.9, y + 0.7, 0.),
                    Vec3::new(1.6, y + 0.36, 0.),
                    0.09,
                );
                s.taper(c, [-1.2, 0., 1.3, 0.2], y + 0.12, y + 0.94, [0.9, 0.06]);
            });
        }
    }
    for i in 0..6 {
        // Big birds that run everywhere, as if they'd left something on.
        let p = Vec2::new(26. + 5. * i as f32, -14. + 7. * odd(i + 45));
        bird(s, [142, 132, 122], p, 0.3, hi(p) + 0.8, 1.2);
        if s.near() {
            for q in [-0.14, 0.14] {
                s.rod(
                    [152, 142, 126],
                    Vec3::new(p.x, hi(p), p.y + q),
                    Vec3::new(p.x, hi(p) + 1., p.y + q),
                    0.05,
                );
            }
        }
    }
    if phase == "park" {
        folk(
            s,
            &[(5., -6.), (6.4, -5.), (4., -4.8)],
            hi(Vec2::new(5., -5.)),
        );
        s.block(
            [92, 112, 82],
            [12., -9., 0.16, 0.16],
            0.4,
            hi(Vec2::new(12., -9.)) + 1.6,
        );
        s.block(
            [222, 206, 162],
            [12., -8.9, 1.5, 0.1],
            hi(Vec2::new(12., -9.)) + 1.,
            hi(Vec2::new(12., -9.)) + 1.8,
        );
    }
}

/// A termites' house, with somebody in each window with a green torch.
fn mound(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize) {
    let c = tone([172, 112, 76], (20. * odd(i + 55)) as i32 - 10);
    let r = 0.42 * h;
    s.post(
        c,
        p,
        &[
            (r, lo - 0.3),
            (0.9 * r, lo + 0.4 * h),
            (0.6 * r, lo + 0.76 * h),
            (0.16 * r, lo + h),
        ],
        8,
    );
    if !s.near() || p.length() > 90. {
        return;
    }
    let n = if h > 3. { 60 } else { 7 };
    for k in 0..n {
        let t = 0.12 + 0.72 * odd(k + 13 * i);
        let wide = r * if t < 0.4 {
            1. - 0.25 * t
        } else {
            0.9 - 0.83 * (t - 0.4)
        };
        let at = p + (wide + 0.02) * Vec2::from_angle(TAU * odd(k + 17 * i + 9));
        s.block(
            [172, 255, 92],
            [at.x, at.y, 0.1, 0.1],
            lo + t * h,
            lo + t * h + 0.1,
        );
    }
}
