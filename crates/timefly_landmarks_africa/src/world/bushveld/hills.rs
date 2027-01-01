//! Up a mountain, up another mountain, and up a tree.
use super::*;

const CEDAR: Colour = [62, 88, 72];

/// A Mulanje cedar: very straight, and rather pleased about it.
fn cedar(s: &mut Site, p: Vec2, lo: f32, h: f32, seed: usize) {
    s.post(
        [142, 116, 96],
        p,
        &[(0.03 * h, lo - 0.4), (0.012 * h, lo + 0.9 * h)],
        6,
    );
    let c = tone(CEDAR, (20. * odd(seed)) as i32 - 10);
    for (y, r) in [(0.4, 0.17), (0.58, 0.19), (0.76, 0.14)] {
        s.post(
            c,
            p,
            &[
                (0.3 * r * h, lo + y * h),
                (r * h, lo + (y + 0.05) * h),
                (0., lo + (y + 0.25) * h),
            ],
            7,
        );
    }
}

/// The basin under Chambe on Mount Mulanje, with the hut in. `-z` is north, where the big rock is.
pub(super) fn chambe(s: &mut Site) {
    let phase = s.phase.unwrap_or("race");
    let high = |p: Vec2| {
        let d = ((p - Vec2::new(-30., -92.)) / Vec2::new(112., 66.)).length();
        let rock = 58. * (1. - ease(0.05, 1.05, d));
        rock + 2.2 + 1.8 * (0.05 * p.x).sin() * (0.06 * p.y).cos()
    };
    ground(s, [180., 150.], [104, 88], high, |p, y, steep| {
        if y > 9. || steep > 0.55 {
            // Streaks, where the rain comes down it.
            if (0.34 * p.x).sin() > 0.6 {
                [112, 108, 106]
            } else {
                [156, 148, 142]
            }
        } else {
            tone(
                [152, 156, 96],
                (8. * (0.08 * p.x + 0.05 * p.y).sin()) as i32,
            )
        }
    });
    let (many, tall) = match phase {
        "quiet" => (96, 1.),
        "saws" => (50, 0.9),
        _ => (15, 0.7),
    };
    for i in 0..s.steps(many, 2 * many / 3, many / 3) {
        let p = Vec2::new(-140. + 280. * odd(i + 1), -30. + 130. * odd(i + 101));
        let open = (p / Vec2::new(34., 20.)).length() < 1.;
        if (p / Vec2::new(180., 150.)).length() < 0.74 && !open && high(p) < 9. {
            cedar(s, p, high(p) + 0.4, tall * (19. + 14. * odd(i + 201)), i);
        }
    }
    let g = |x: f32, z: f32| high(Vec2::new(x, z)) + LOW - 0.1;
    let kid = Beast {
        coat: [172, 142, 92],
        size: [0.8, 0.6, 0.34],
        horns: 0.12,
    };
    for i in 0..5 {
        let (x, z) = (-34. + 9. * i as f32, -52. + 5. * odd(i));
        beast(s, kid, Vec2::new(x, z), TAU * odd(i + 9), g(x, z));
    }
    if phase == "quiet" {
        return;
    }
    // The hut, all cedar, and it smells of pencils.
    let y = g(0., 0.);
    s.block([142, 98, 72], [0., 0., 11., 7.], y - 0.8, y + 3.);
    s.ridged([112, 116, 116], [0., 0.8, 13., 10.4], y + 2.9, 2.6);
    s.block([172, 156, 142], [-6.2, 0., 1.4, 1.8], y - 0.8, y + 6.8);
    for x in [-5.6, 0., 5.6] {
        s.block(OAK, [x, 5.4, 0.2, 0.2], y - 0.6, y + 3.1);
    }
    let plank = [206, 152, 112];
    if phase == "saws" {
        // One stands on top and one stands underneath. The one underneath gets the sawdust.
        for x in [18., 27.] {
            s.block(OAK, [x, 7., 0.3, 3.4], g(x, 7.) - 0.4, g(22., 7.) + 2.2);
        }
        let y = g(22., 7.) + 2.2;
        s.beam(
            [172, 122, 92],
            Vec3::new(15., y + 0.4, 7.),
            Vec3::new(30., y + 0.4, 7.),
            0.45,
        );
        s.block([192, 198, 202], [22., 7., 0.2, 0.06], y - 1.4, y + 1.6);
        folk(s, &[(22.6, 7.)], y + 0.84);
        folk(s, &[(22.5, 7.6), (17., 3.)], g(22., 7.6));
        for (x, z) in [(-14., 10.), (-20., 9.)] {
            for i in 0..5 {
                let turn = if i % 2 == 0 { [4.4, 1.6] } else { [1.6, 4.4] };
                let y = g(x, z) + 0.4 * i as f32;
                s.block(plank, [x, z, turn[0], turn[1]], y - 0.5, y + 0.36);
            }
        }
        // Down the hill with a plank each. It's a long way and it's a long plank.
        for i in 0..9 {
            let (x, z) = (-24. + 9. * i as f32, 28. + 1.6 * i as f32);
            let y = g(x, z);
            folk(s, &[(x, z)], y);
            if s.full() {
                s.block(plank, [x, z, 5., 0.34], y + 1.66, y + 1.78);
            }
        }
    } else {
        // New ones, in rows.
        for i in 0..s.steps(40, 20, 0) {
            let (x, z) = (16. + 2.4 * (i % 10) as f32, 2. + 3. * (i / 10) as f32);
            let y = g(x, z);
            s.post(CEDAR, Vec2::new(x, z), &[(0.42, y - 0.1), (0., y + 1.3)], 5);
        }
        for i in 0..12 {
            let x = -40. + 7. * i as f32 + 3. * odd(i);
            let z = 26. + 0.12 * x + odd(i + 4);
            folk(s, &[(x, z)], g(x, z));
        }
        s.block(
            [206, 62, 52],
            [44., 30., 0.3, 7.],
            g(44., 30.) + 3.,
            g(44., 30.) + 4.,
        );
        for z in [26.6, 33.4] {
            s.block(OAK, [44., z, 0.24, 0.24], g(44., z) - 0.4, g(44., 30.) + 4.);
        }
    }
}

/// Steep enough that the trees hold on to each other. Buhoma, Bwindi. `+x` is up the valley.
pub(super) fn buhoma(s: &mut Site) {
    let phase = s.phase.unwrap_or("visit");
    let brook = |p: Vec2| p.y - 34. - 8. * (0.04 * p.x).sin();
    let high = |p: Vec2| {
        let d = brook(p);
        let k = if d > 0. { 0.42 } else { 0.5 };
        k * (d.abs() - 4.).max(0.) * (1. + 0.12 * (0.06 * p.x + 0.02 * d).sin())
    };
    ground(s, [140., 124.], [84, 74], high, |p, _, _| {
        if brook(p).abs() < 3.4 {
            [142, 152, 142]
        } else {
            tone([82, 104, 58], (9. * (0.11 * p.x + 0.07 * p.y).sin()) as i32)
        }
    });
    let ledge = |p: Vec2| (p / Vec2::new(24., 13.)).length();
    forest(
        s,
        [140., 124.],
        190,
        |p| high(p) + 0.2,
        |p| ledge(p) < 1. || brook(p).abs() < 6.,
    );
    // Ferns, and things with thorns that say they're ferns.
    for i in 0..s.steps(130, 70, 24) {
        let a = Vec2::from_angle(TAU * odd(i + 5)) * (9. + 62. * odd(i + 205));
        if brook(a).abs() > 4. && ledge(a) > 0.5 {
            let c = tone([92, 128, 62], (30. * odd(i + 405)) as i32 - 15);
            s.boulder(c, a, high(a) + 0.7, 0.9 + 0.8 * odd(i + 305));
        }
    }
    let at = |p: Vec2| high(p) + LOW - 0.1;
    let black = [52, 48, 48];
    let him = Vec2::new(-2., -2.);
    ape(s, him, 1.3, at(him), 1., [168, 168, 170]);
    for i in 0..12 {
        let p = Vec2::new(-11. + 2. * i as f32, -6. + 6. * odd(i + 2));
        if p.distance(him) > 1.6 {
            let k = if i % 4 == 1 { 0.34 } else { 0.7 };
            ape(s, p, TAU * odd(i + 40), at(p), k, black);
        }
    }
    if phase == "visit" {
        for i in 0..7 {
            let p = Vec2::new(-7. + 2. * i as f32, 6.4 + 0.7 * odd(i));
            folk(s, &[(p.x, p.y)], at(p));
            if s.near() {
                // Everybody gets a stick.
                s.rod(
                    OAK,
                    Vec3::new(p.x + 0.5, at(p) - 0.2, p.y),
                    Vec3::new(p.x + 0.4, at(p) + 1.2, p.y),
                    0.03,
                );
            }
        }
    }
}

/// The canopy walkway at Uwinka, Nyungwe, from one hill to the next without the bit in between. The bridge
/// runs along `x`.
pub(super) fn walkway(s: &mut Site) {
    let phase = s.phase.unwrap_or("walk");
    // The deck's this high over the stream.
    const DECK: f32 = 58.;
    let high = |p: Vec2| {
        let k = ease(8., 96., p.x.abs());
        let roll = 1. + 0.05 * (0.05 * p.y + p.x.signum()).sin();
        let ends = 1. - ease(40., 108., p.y.abs());
        (DECK + 1.) * k * roll * (0.35 + 0.65 * ends)
    };
    ground(s, [176., 136.], [112, 86], high, |p, _, _| {
        if (p.x - 3. * (0.05 * p.y).sin()).abs() < 3. {
            [132, 142, 128]
        } else {
            FLOOR
        }
    });
    forest(s, [176., 136.], 330, high, |p| {
        p.y.abs() < 5. || p.x.abs() < 5.
    });
    let g = |x: f32, z: f32| high(Vec2::new(x, z)) + LOW - 0.1;
    if phase == "quiet" {
        for i in 0..5 {
            let (x, z) = (3. * odd(i) - 1., -22. + 9. * i as f32);
            elephant(s, Vec2::new(x, z), 1.5, g(x, z), 0.7 + 0.2 * odd(i + 4));
        }
        let buffalo = Beast {
            coat: [82, 62, 54],
            size: [2.1, 1.3, 0.9],
            horns: 0.3,
        };
        for i in 0..7 {
            let (x, z) = (4. * odd(i + 9) - 2., 30. + 5. * i as f32);
            beast(s, buffalo, Vec2::new(x, z), 1.4 + odd(i), g(x, z));
        }
    } else if phase == "few" {
        for z in [-8., 2.] {
            elephant(s, Vec2::new(0.5, z), 1.5, g(0.5, z), 0.8);
        }
    }
    // Colobus monkeys, who go about in crowds of hundreds in their dinner jackets.
    if s.near() {
        for i in 0..70 {
            let x = -70. + 140. * odd(i + 30);
            let z = 9. + 26. * odd(i + 130);
            let p = Vec2::new(x, z);
            let y = high(p) + 17. + 7. * odd(i + 230);
            s.boulder([42, 40, 42], p, y, 0.42);
            s.block(LIME, [x + 0.3, z, 0.24, 0.7], y - 0.3, y + 0.2);
            s.rod(
                LIME,
                Vec3::new(x - 0.3, y, z),
                Vec3::new(x - 0.4, y - 1.4, z),
                0.06,
            );
        }
    }
    if phase != "walk" {
        return;
    }
    let steel = [122, 132, 136];
    let ends = [-80., -36., 44., 80.];
    for x in [-36., 44.] {
        let lo = g(x, 0.);
        for (u, z) in [(-1.6, -1.6), (1.6, -1.6), (1.6, 1.6), (-1.6, 1.6)] {
            s.block(steel, [x + u, z, 0.3, 0.3], lo - 0.6, DECK + 7.);
        }
        let n = ((DECK - lo) / 4.) as usize;
        for i in 0..s.steps(n, n, 0) {
            let y = lo + 4. * i as f32;
            for z in [-1.6, 1.6] {
                let k = if i % 2 == 0 { 1.6 } else { -1.6 };
                s.beam(
                    steel,
                    Vec3::new(x - k, y, z),
                    Vec3::new(x + k, y + 4., z),
                    0.09,
                );
            }
        }
        s.block([162, 128, 92], [x, 0., 4., 4.], DECK - 0.3, DECK);
    }
    for w in ends.windows(2) {
        let long: f32 = w[1] - w[0];
        let sag = |t: f32| 0.0044 * long * long * t * (1. - t);
        let n = s.steps(16, 8, 4);
        for i in 0..n {
            let [t, u] = [i as f32 / n as f32, (i + 1) as f32 / n as f32];
            let at = |t: f32, z: f32, up: f32| {
                Vec3::new(w[0] + (w[1] - w[0]) * t, DECK + up - sag(t), z)
            };
            s.beam([162, 128, 92], at(t, 0., 0.), at(u, 0., 0.), 0.3);
            for z in [-0.5, 0.5] {
                s.beam(steel, at(t, z, 1.2), at(u, z, 1.2), 0.06);
                if s.near() {
                    s.rod(steel, at(t, 0.5 * z, 0.), at(t, z, 1.2), 0.03);
                }
            }
        }
        for z in [-0.9, 0.9] {
            for i in 0..n {
                let [t, u] = [i as f32 / n as f32, (i + 1) as f32 / n as f32];
                let at = |t: f32| {
                    let v = 2. * t - 1.;
                    Vec3::new(w[0] + (w[1] - w[0]) * t, DECK + 2. + 5. * v * v, z)
                };
                s.beam(steel, at(t), at(u), 0.07);
            }
        }
    }
    // It wobbles. The one in the middle's stopped to say so.
    folk(
        s,
        &[(-66., 0.), (-64., 0.), (4., 0.), (40., 0.)],
        DECK - 1.2,
    );
    folk(s, &[(-84., 1.), (-86., 0.)], g(-84., 0.));
}
