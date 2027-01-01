//! A mosque that got a cement hat, and one that's only the bottoms of its legs.
use super::*;

fn sandy(p: Vec2) -> Colour {
    mix([222, 182, 134], [204, 160, 114], 0.5 + 0.8 * slow(p, 0.07))
}

/// Komoguel, in Mopti. The three towers are at `+z`, and that's east. The doors are at the two sides.
pub(super) fn komoguel(s: &mut Site) {
    let hat = s.phase == Some("cement");
    let high = |p: Vec2| LOW + 0.8 + 0.1 * slow(p, 0.08);
    ground(s, [76., 68.], [50, 44], high, |p, _, _| sandy(p));
    let y = LOW + 0.8;
    let c: Colour = [206, 160, 116];
    s.block(tone(c, -14), [0., 0., 22., 21.], y - 0.8, y + 8.6);
    let (a, b) = (11.4, 11.);
    for (p, q, n) in [
        ((-a, b), (a, b), 9),
        ((-a, -b), (a, -b), 9),
        ((-a, -b), (-a, b), 8),
        ((a, -b), (a, b), 8),
    ] {
        ribbed(s, c, [p.into(), q.into()], [y, 9.], n);
    }
    // The middle one's the tallest because that's the one that knows which way to look.
    for (x, h) in [(-7., 11.6), (0., 14.7), (7., 11.6)] {
        spike(s, tone(c, 6), Vec2::new(x, b + 0.6), y, [3.4, 1.9, h], 6);
        for k in 0..2 {
            let p = Vec2::new(x, b + 0.6);
            s.boulder(WHITE, p, y + 1.15 * h - 0.3 + 0.1 * k as f32, 0.3);
        }
    }
    for d in [-1., 1.] {
        let x = a * d;
        s.taper(tone(c, 8), [x, 0., 2.6, 5.4], y - 0.8, y + 11., [1.6, 4.4]);
        s.light(
            DARK,
            Vec3::new(x + 1.34 * d, y, 0.),
            Vec2::new(d, 0.),
            [1.6, 3.2],
            true,
        );
        for k in [-1.6, 0., 1.6] {
            s.taper(tone(c, 8), [x, k, 0.9, 0.9], y + 10.9, y + 12.6, [0.2, 0.2]);
        }
    }
    if hat {
        // It's cement. It's only the top bit, like icing, and it's too heavy, like icing.
        let grey: Colour = [186, 182, 176];
        for (x, z, l, w) in [
            (0., b, 23.6, 1.5),
            (0., -b, 23.6, 1.5),
            (-a, 0., 1.5, 22.8),
            (a, 0., 1.5, 22.8),
        ] {
            s.block(grey, [x, z, l, w], y + 6.6, y + 9.1);
        }
    }
    let wall = tone(c, -4);
    for (p, q) in [
        ((-22., 26.), (-3., 26.)),
        ((3., 26.), (22., 26.)),
        ((22., 26.), (22., -22.)),
        ((22., -22.), (-22., -22.)),
        ((-22., -22.), (-22., 26.)),
    ] {
        s.walling(wall, [p.into(), q.into()], 0.7, [y - 0.8, y + 2.6]);
    }
    if s.phase == Some("mended") {
        for k in 0..3 {
            let x = -9. + 4.5 * k as f32;
            for d in [-0.35, 0.35] {
                s.rod(
                    OAK,
                    Vec3::new(x + d, y - 0.2, b + 4.),
                    Vec3::new(x + d, y + 8.4, b + 1.),
                    0.07,
                );
            }
            folk(s, &[(x + 1.4, b + 5.)], y);
            s.boulder(tone(c, -20), Vec2::new(x + 2.4, b + 6.5), y - 0.3, 0.9);
        }
    }
    for i in 0..11 {
        let p = Vec2::new(-30. + 6. * i as f32, 32. + 6. * odd(i));
        folk(s, &[(p.x, p.y)], high(p));
    }
    for i in 0..26 {
        let (k, row) = (i % 9, i / 9);
        let p = Vec2::new(-52. + 13. * k as f32, [-34., -47., 47.][row]);
        if (p / Vec2::new(76., 68.)).length() < 0.86 {
            mudhouse(
                s,
                tone(MUD, (i % 4) as i32 * 7 - 10),
                [p.x, p.y, 10.4, 8.],
                y,
                3. + 2.6 * odd(i),
            );
        }
    }
    for (x, z) in [(-34., 20.), (36., 12.), (33., -18.)] {
        s.tree(Vec2::new(x, z), y - 0.2, 8.);
    }
}

/// Gao. Mansa Musa had been to Mecca and given away so much gold that it wasn't worth anything, and on the way home he did this.
pub(super) fn gao(s: &mut Site) {
    let phase = s.phase.unwrap_or("mosque");
    let high = |p: Vec2| LOW + 0.9 + 0.35 * slow(p, 0.06);
    ground(s, [104., 92.], [72, 64], high, |p, _, _| {
        mix([232, 196, 142], [214, 170, 118], 0.5 + 0.8 * slow(p, 0.05))
    });
    let y = LOW + 0.9;
    match phase {
        "pillars" => hall(s, y),
        "mosque" => musa(s, y),
        _ => dig(s, y),
    }
    if phase != "now" {
        for i in 0..s.steps(40, 40, 22) {
            let a = TAU * i as f32 / 40.;
            let p = Vec2::from_angle(a) * Vec2::new(84., 73.) * (0.84 + 0.14 * (i % 2) as f32);
            if i % 3 == 0 {
                hut(s, p, high(p) - 0.1, 2.9);
            } else {
                mudhouse(
                    s,
                    tone(MUD, (i % 4) as i32 * 7 - 10),
                    [p.x, p.y, 7., 6.],
                    high(p),
                    2.8,
                );
            }
        }
        for i in 0..7 {
            let p = Vec2::new(-44. + 5. * i as f32, 38. + 3. * odd(i));
            camel(s, p, 0.2 * odd(i), high(p));
        }
        for i in 0..18 {
            let p = Vec2::new(-24. + 56. * odd(i), 31. + 15. * odd(i + 30));
            folk(s, &[(p.x, p.y)], high(p));
        }
    }
    for (x, z) in [(-58., -8.), (54., 12.), (46., -40.)] {
        palm(s, Vec2::new(x, z), high(Vec2::new(x, z)), 11.);
    }
}

/// Before the mosque: a house for somebody who owned eleven thousand beads.
fn hall(s: &mut Site, y: f32) {
    let c: Colour = [176, 142, 112];
    s.block(c, [0., -8., 42., 19.], y - 0.8, y + 5.6);
    s.block(tone(c, -14), [0., -8., 42.6, 19.6], y + 5.5, y + 6.1);
    s.block(tone(c, 10), [0., 5.6, 42., 8.4], y + 4.6, y + 5.3);
    for k in 0..10 {
        let x = -19.8 + 4.4 * k as f32;
        s.block(tone(c, 14), [x, 9., 1.5, 1.5], y - 0.6, y + 4.7);
        if k < 9 {
            s.light(
                DARK,
                Vec3::new(x + 2.2, y, 1.54),
                Vec2::Y,
                [1.4, 2.8],
                false,
            );
        }
    }
    s.block([142, 166, 166], [0., 21., 6., 4.], y - 0.5, y + 0.6);
}

/// The mosque, which nobody's got a picture of, so this is a polite guess.
fn musa(s: &mut Site, y: f32) {
    let c: Colour = [212, 168, 122];
    let (a, b) = (22., 15.);
    s.block(
        tone(c, -14),
        [0., -4., 2. * a - 1., 2. * b - 1.],
        y - 0.8,
        y + 6.4,
    );
    for (p, q, n) in [
        ((-a, b - 4.), (a, b - 4.), 15),
        ((-a, -b - 4.), (a, -b - 4.), 15),
        ((-a, -b - 4.), (-a, b - 4.), 10),
        ((a, -b - 4.), (a, b - 4.), 10),
    ] {
        ribbed(s, c, [p.into(), q.into()], [y, 6.8], n);
    }
    spike(s, tone(c, 8), Vec2::new(0., b - 3.6), y, [6., 3., 13.6], 7);
    for x in [-14., -7., 7., 14.] {
        s.light(DARK, Vec3::new(x, y, b - 3.5), Vec2::Y, [1.4, 2.8], true);
    }
    s.block([172, 92, 72], [0., b + 1.2, 14., 5.], y - 0.5, y + 0.58);
}

/// They're digging it up, very slowly, with brushes.
fn dig(s: &mut Site, y: f32) {
    let c: Colour = [172, 138, 110];
    s.rooms_left(c, [0., -8., 42., 19.], [5, 2], 1.1, [y - 0.5, 1.3]);
    for k in 0..30 {
        let p = Vec2::new(-19.8 + 4.4 * (k % 10) as f32, 5. + 4.4 * (k / 10) as f32);
        s.block(
            tone(c, (k % 3) as i32 * 8),
            [p.x, p.y, 1.5, 1.5],
            y - 0.5,
            y + 0.7 + 0.9 * odd(k),
        );
    }
    s.rooms_left(
        [186, 92, 70],
        [32., -2., 11., 42.],
        [1, 6],
        0.9,
        [y - 0.5, 0.9],
    );
    for (x, z) in [(-36., 8.), (-36., 15.)] {
        tent(s, [232, 226, 206], Vec2::new(x, z), y);
    }
    for i in 0..12 {
        let p = Vec2::new(-20. + 40. * odd(i), -14. + 32. * odd(i + 11));
        folk(s, &[(p.x + 1.6, p.y + 1.4)], y);
    }
    for i in 0..3 {
        s.post(
            [206, 162, 112],
            Vec2::new(-26. + 7. * i as f32, 26.),
            &[(3., y - 0.3), (0.1, y + 1.9)],
            10,
        );
    }
    // All the way round, because it's in the middle of a town and everybody's got a ball.
    for i in 0..s.steps(30, 30, 16) {
        let p = Vec2::from_angle(TAU * i as f32 / 30.) * Vec2::new(88., 77.);
        mudhouse(
            s,
            tone(MUD, (i % 4) as i32 * 7 - 10),
            [p.x, p.y, 10., 8.],
            y,
            3.,
        );
    }
}
