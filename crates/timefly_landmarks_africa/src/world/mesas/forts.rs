//! Walls: to keep the sand out, and the sea, and the mice.
use super::*;

/// Tisavar. It's the last bit of Rome, and after it there's only sand. The gate's at `+z`.
pub(super) fn tisavar(s: &mut Site) {
    let phase = s.phase.unwrap_or("found");
    let buried = phase == "sand";
    let inside = |p: Vec2| ease(1.25, 0.95, (p.x / 14.).abs().max((p.y / 18.5).abs()));
    let high = |p: Vec2| {
        let dune =
            3.4 * (0.06 * p.x + 1.3 * (0.05 * p.y).sin()).sin() + 1.6 * (0.11 * p.y + 0.6).sin();
        let flat = ease(26., 52., p.length());
        let fill = if buried {
            2.9 * inside(p) + 1.4 * ease(40., 18., p.length())
        } else {
            0.
        };
        LOW + 3.6 + dune * flat + fill + 0.3 * slow(p, 0.1)
    };
    ground(s, [112., 100.], [112, 100], high, |p, _, _| {
        mix([236, 166, 106], [222, 146, 86], 0.5 + 0.8 * slow(p, 0.06))
    });
    let y = LOW + 3.6;
    let c: Colour = [216, 176, 128];
    let h = if phase == "fort" { 5.4 } else { 3.6 };
    for [x, z, l, w] in [
        [0., -18., 25., 1.5],
        [-13.2, 0., 1.5, 34.5],
        [13.2, 0., 1.5, 34.5],
        [-7., 18., 11., 1.5],
        [7., 18., 11., 1.5],
    ] {
        s.block(c, [x, z, l, w], y - 1.5, y + h);
        if phase == "fort" && s.near() {
            let long = l.max(w);
            let n = (long / 2.2) as usize;
            for k in 0..n {
                let t = long * ((k as f32 + 0.5) / n as f32 - 0.5);
                let (a, b) = if l > w { (x + t, z) } else { (x, z + t) };
                s.block(tone(c, 8), [a, b, 1.1, 1.1], y + h - 0.1, y + h + 0.9);
            }
        }
    }
    // The corners are round, like a playing card's.
    for (x, z) in [(-12.6, -17.4), (12.6, -17.4), (-12.6, 17.4), (12.6, 17.4)] {
        s.post(c, Vec2::new(x, z), &[(1.35, y - 1.5), (1.35, y + h)], 8);
    }
    let sill = y + if buried { 3. } else { 3.2 };
    s.block(
        c,
        [0., 18., 4.8, 1.9],
        sill,
        y + if phase == "fort" { 6.6 } else { 4.4 },
    );
    if !buried {
        barracks(s, c, y, phase == "fort");
        s.block(
            tone(c, 6),
            [0., -1., 7.4, 12.6],
            y - 0.5,
            y + if phase == "fort" { 4.2 } else { 2. },
        );
        let v = if phase == "fort" { 2.4 } else { 1.9 };
        s.patch(DARK, Vec3::new(0., y, 5.33), Vec2::Y, [-0.8, 0.8], [0., v]);
    }
    match phase {
        "fort" => {
            s.block(tone(TILE, 10), [0., -1., 8.4, 13.6], y + 4.1, y + 4.5);
            folk(
                s,
                &[(-2., 21.), (2., 21.), (6., 8.), (-6., 8.), (4., 26.)],
                y,
            );
            folk(s, &[(-10., -18.), (10., 18.)], y + h);
            s.rod(
                OAK,
                Vec3::new(3.6, y - 0.2, 21.6),
                Vec3::new(3.6, y + 3.6, 21.6),
                0.07,
            );
            s.block([186, 62, 52], [3.6, 21.7, 0.9, 0.1], y + 2.5, y + 3.5);
        }
        "sand" => {
            for i in 0..3 {
                let p = Vec2::new(-3. + 3. * i as f32, 1. + 2. * odd(i));
                let goat = Beast {
                    coat: [112, 86, 66],
                    size: [1.2, 0.9, 0.42],
                    horns: 0.3,
                };
                beast(s, goat, p, 1.2 * i as f32, high(p));
            }
        }
        _ => {
            for i in 0..7 {
                let p = Vec2::new(-9. + 3.4 * i as f32, 25. + 3. * odd(i));
                folk(s, &[(p.x, p.y)], high(p));
            }
            s.post(
                [226, 156, 96],
                Vec2::new(-26., 20.),
                &[(6.4, y - 0.6), (2.4, y + 2.6), (0., y + 3.4)],
                12,
            );
            for (x, z) in [(26., 24.), (33., 28.)] {
                let p = Vec2::new(x, z);
                tent(s, WHITE, p, high(p));
            }
        }
    }
}

/// Twenty rooms, all with their backs to the wall, so nobody had to look at the sand.
fn barracks(s: &mut Site, c: Colour, y: f32, roofed: bool) {
    let v = y + if roofed { 2.8 } else { 1.6 };
    for k in 0..8 {
        let z = -17.2 + 4.3 * (k as f32 + 0.5);
        for d in [-1., 1.] {
            s.block(tone(c, -8), [10.6 * d, z, 3.8, 0.5], y - 0.5, v);
        }
    }
    for k in 0..5 {
        s.block(
            tone(c, -8),
            [-6.8 + 3.4 * k as f32, -15.4, 0.5, 3.8],
            y - 0.5,
            v,
        );
    }
    for d in [-1., 1.] {
        // These two make a passage of the way in.
        s.block(tone(c, -8), [2.2 * d, 13.9, 0.6, 7.], y - 0.5, v);
        if roofed {
            s.block(tone(TILE, 4), [10.3 * d, 0., 4.4, 34.], y + 2.7, y + 3.1);
            s.block(tone(TILE, 4), [5.2 * d, 15.2, 6., 4.], y + 2.7, y + 3.1);
        }
    }
    if roofed {
        s.block(tone(TILE, 4), [0., -15.4, 16.4, 4.], y + 2.7, y + 3.1);
    }
}

/// The wall at Sfax, and the door in it that goes to the sea. Outside's at `+z`.
pub(super) fn sfax(s: &mut Site) {
    let old = s.phase == Some("new");
    let high = |p: Vec2| {
        LOW + 0.6 + if old { -0.5 * ease(70., 76., p.y) } else { 0. } + 0.06 * slow(p, 0.1)
    };
    ground(s, [112., 96.], [60, 52], high, |p, _, _| {
        if old && p.y > 74. {
            [92, 156, 166]
        } else if p.y > 4. {
            mix([226, 206, 166], [206, 186, 146], 0.5 + 0.8 * slow(p, 0.08))
        } else {
            [202, 190, 168]
        }
    });
    let y = LOW + 0.6;
    let c: Colour = if old {
        [226, 200, 152]
    } else {
        [206, 178, 130]
    };
    let teeth = |s: &mut Site, x0: f32, x1: f32, z: f32, v: f32| {
        let n = ((x1 - x0) / 1.9) as usize;
        for k in 0..s.steps(n, n, 0) {
            let x = x0 + (x1 - x0) * (k as f32 + 0.5) / n as f32;
            s.block(tone(c, 6), [x, z, 1.1, 0.7], v - 0.1, v + 0.8);
            if s.near() {
                // They've got round heads here, the teeth.
                s.block(tone(c, 6), [x, z, 0.6, 0.7], v + 0.7, v + 1.15);
            }
        }
    };
    for (a, b) in [(-88., -5.), (5., 88.)] {
        s.block(c, [0.5 * (a + b), 0., b - a, 2.6], y - 0.8, y + 9.);
        teeth(s, a, b, 0.9, y + 9.);
    }
    for (i, x) in [-72., -46., -20., 20., 46., 72.].into_iter().enumerate() {
        let v = y + 11. + 1.4 * (i % 2) as f32;
        if i % 3 == 1 {
            s.post(
                tone(c, -5),
                Vec2::new(x, 1.6),
                &[(4.4, y - 0.8), (4., v)],
                8,
            );
        } else {
            s.taper(tone(c, -5), [x, 1.6, 7.4, 7.4], y - 0.8, v, [6.8, 6.8]);
            teeth(s, x - 3.4, x + 3.4, 4.6, v);
        }
    }
    // Bab Diwan. It's a door with a bend in, so that you'd have to slow down and be looked at.
    for d in [-1., 1.] {
        s.block(tone(c, -5), [8. * d, 1.4, 6.4, 7.6], y - 0.8, y + 12.);
        teeth(s, 8. * d - 3.1, 8. * d + 3.1, 4.8, y + 12.);
    }
    s.block(c, [0., 1., 10., 4.4], y + 5.6, y + 10.6);
    for k in 0..3 {
        let w = 1.5 - 0.5 * k as f32;
        for d in [-1., 1.] {
            s.block(
                c,
                [d * (4.9 - 0.5 * w), 1., w, 4.4],
                y + 3.6 + 0.7 * (2 - k) as f32,
                y + 5.7,
            );
        }
    }
    teeth(s, -4.8, 4.8, 2.8, y + 10.6);
    for i in 0..56 {
        let (a, b) = ((i % 14) as f32 - 6.5, (i / 14) as f32);
        let p = Vec2::new(12. * a + 2. * odd(i), -14. - 15. * b - 2. * odd(i + 90));
        if p.x.abs() < 5. || (p / Vec2::new(112., 96.)).length() > 0.84 {
            continue;
        }
        let v = tone(WHITE, -((36. * odd(i + 180)) as i32));
        house(
            s,
            v,
            [p.x, p.y, 10., 11.],
            y,
            [0.6, 4.4 + 3.6 * odd(i + 270)],
        );
    }
    if old {
        for (i, (x, z)) in [(-10., 16.), (-4., 18.), (4., 15.), (10., 19.)]
            .into_iter()
            .enumerate()
        {
            s.block([tone(c, 4), OAK][i % 2], [x, z, 3., 1.8], y - 0.1, y + 1.3);
            folk(s, &[(x + 2.4, z)], y);
        }
        for (i, x) in [-44., 2., 40.].into_iter().enumerate() {
            s.placed(Vec2::new(x, 82.), 0.2 * i as f32, |s| {
                let side = [(-5., 1.3), (3., 1.6), (6.4, 0.), (3., -1.6), (-5., -1.3)];
                s.polygon([112, 82, 62], &side.map(Vec2::from), LOW - 0.1, LOW + 1.5);
                s.rod(
                    OAK,
                    Vec3::new(0., LOW + 1.4, 0.),
                    Vec3::new(0., LOW + 8., 0.),
                    0.14,
                );
                s.block(WHITE, [0.4, 0., 0.14, 5.], LOW + 3., LOW + 7.4);
            });
        }
    } else {
        for i in 0..6 {
            let x = -60. + 24. * i as f32;
            palm(s, Vec2::new(x, 22.), y, 9. + 2. * odd(i));
        }
        for i in 0..7 {
            let x = -42. + 14. * i as f32;
            s.block(
                [[206, 82, 66], [236, 196, 92], [82, 136, 172]][i % 3],
                [x, 11., 4.4, 3.4],
                y + 2.3,
                y + 2.6,
            );
            for (a, b) in [(-2., -1.5), (-2., 1.5), (2., -1.5), (2., 1.5)] {
                s.rod(
                    OAK,
                    Vec3::new(x + a, y - 0.2, 11. + b),
                    Vec3::new(x + a, y + 2.4, 11. + b),
                    0.06,
                );
            }
            s.block([176, 142, 102], [x, 11., 3., 1.4], y - 0.1, y + 0.9);
            folk(s, &[(x + 0.6, 14.)], y);
        }
    }
    folk(s, &[(0., 8.), (1., 11.), (-2., 26.), (3., 30.)], y);
}

/// One side of a yard of ghorfas: `n` across and `up` high, from the yard's side, which is `+z`.
fn stack(s: &mut Site, n: usize, rows: impl Fn(usize) -> usize, lo: f32) {
    let c: Colour = [216, 176, 126];
    for i in 0..n {
        let x = 3.1 * (i as f32 - 0.5 * (n as f32 - 1.));
        for k in 0..rows(i) {
            let v = lo + 2.3 * k as f32;
            let c = tone(c, (18. * odd(i + 31 * k)) as i32 - 9);
            s.block(
                c,
                [x, 0., 3.06, 6. - 0.16 * k as f32],
                v - if k == 0 { 0.8 } else { 0.05 },
                v + 1.7,
            );
            // Round on the top, like a loaf.
            s.block(c, [x, 0., 2.3, 5.9 - 0.16 * k as f32], v + 1.65, v + 2.1);
            s.block(c, [x, 0., 1.3, 5.8 - 0.16 * k as f32], v + 2.05, v + 2.34);
            if s.near() {
                door(s, [x, 3. - 0.08 * k as f32], v + 0.3, [0.7, 1.1]);
                if k > 0 && (i + k) % 2 == 0 {
                    s.rod(
                        OAK,
                        Vec3::new(x + 0.8, v + 0.2, 2.6),
                        Vec3::new(x + 0.8, v + 0.2, 3.9),
                        0.07,
                    );
                }
            }
        }
    }
}

/// Ksar Ouled Soltane, which is a lot of cupboards.
pub(super) fn soltane(s: &mut Site) {
    let phase = s.phase.unwrap_or("film");
    let two = phase != "one";
    let high = |p: Vec2| {
        LOW + 0.6
            + 7. * ease(1., 0.62, (p / Vec2::new(80., 62.)).length())
            + 0.4 * slow(p, 0.07) * ease(40., 60., p.length())
    };
    ground(s, [112., 96.], [84, 72], high, |p, _, steep| {
        let c = mix([216, 182, 132], [196, 162, 112], 0.5 + 0.8 * slow(p, 0.07));
        mix(c, [176, 142, 106], steep)
    });
    let y = high(Vec2::ZERO);
    let yard = |s: &mut Site, at: Vec2, i0: usize| {
        for (k, (n, x, z)) in [(8, 0., -12.), (7, 13., 0.), (5, 0., 12.), (7, -13., 0.)]
            .into_iter()
            .enumerate()
        {
            let turn = [0., -0.5 * PI, PI, 0.5 * PI][k];
            let p = at + Vec2::new(x, z);
            // The turn goes round with the yard, so that every door looks at the middle.
            s.placed(p, turn, |s| {
                stack(
                    s,
                    n,
                    |i| {
                        if k == 2 {
                            2
                        } else {
                            3 + usize::from(odd(i + 9 * k + i0) > 0.45)
                        }
                    },
                    y,
                )
            });
        }
        for d in [-1., 1.] {
            s.block(
                [206, 166, 118],
                [at.x + 13. * d, at.y - 12., 6.4, 6.4],
                y - 0.8,
                y + 6.,
            );
        }
    };
    yard(s, Vec2::new(-19., 0.), 0);
    if two {
        yard(s, Vec2::new(19., 0.), 50);
    }
    let mid = -19.;
    for (i, (x, z)) in [(-4., 2.), (2., -3.), (5., 4.)].into_iter().enumerate() {
        let donkey = Beast {
            coat: [146, 132, 120],
            size: [1.5, 1., 0.46],
            horns: 0.,
        };
        if phase != "film" {
            beast(s, donkey, Vec2::new(mid + x, z), 1.7 * i as f32, y);
            s.block(
                [206, 182, 132],
                [mid + x + 1.6, z + 1., 1., 0.8],
                y - 0.05,
                y + 0.7,
            );
        }
        folk(s, &[(mid + x + 1., z + 2.)], y);
    }
    if phase == "film" {
        // There's a boy who's going to be very bad later. He's having his sandwich.
        let p = Vec2::new(mid - 2., 5.);
        for a in [0.2, 2.3, 4.4] {
            let v = Vec2::from_angle(a) * 0.8;
            s.rod(
                [62, 62, 68],
                Vec3::new(p.x + v.x, y - 0.1, p.y + v.y),
                Vec3::new(p.x, y + 1.5, p.y),
                0.05,
            );
        }
        s.block([52, 54, 62], [p.x, p.y, 1., 0.5], y + 1.45, y + 2.);
        s.block(WHITE, [mid + 7., 1., 0.14, 2.6], y + 0.8, y + 3.);
        folk(
            s,
            &[
                (mid - 2., 6.2),
                (mid - 3.4, 6.),
                (mid + 1., -4.),
                (mid + 2., -4.6),
            ],
            y,
        );
    }
    for i in 0..18 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(100., 84.) * (0.7 + 0.18 * odd(i));
        bush(s, p, high(p), 3.6, i);
    }
}
