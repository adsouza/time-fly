//! Two sorts of roof: one with a hole in so the rain can come in, and one that's had a hill put on it.
use super::*;

const MUD: Colour = [186, 132, 96];

/// A roof in a ring: up from the outside, and then down again to a hole in the middle.
fn funnel(s: &mut Site, c: Colour, p: Vec2, line: &[(f32, f32)]) {
    let n = s.steps(36, 24, 12);
    crate::parts::lathe_sides(s.m.part(c), p, line, n, 0.);
}

/// The house with the hole. The door's at `+z`.
fn ring_house(s: &mut Site, p: Vec2, y: f32, k: f32, [roof, wall]: [Colour; 2], torn: bool) {
    let at = |r: f32| r * k;
    s.ring(wall, p, [at(12.), at(12.6)], y - 0.6, y + 2.8);
    s.ring(tone(wall, 8), p, [at(6.6), at(7.1)], y - 0.6, y + 3.6);
    for i in 0..9 {
        // Everybody's got a slice, like a cake.
        let a = Vec2::from_angle(TAU * i as f32 / 9. + 0.2);
        s.walling(
            tone(wall, -6),
            [p + a * at(7.), p + a * at(12.2)],
            0.4,
            [y - 0.5, y + 2.8],
        );
    }
    for i in 0..12 {
        let q = p + Vec2::from_angle(TAU * i as f32 / 12.) * at(4.4);
        s.rod(
            OAK,
            Vec3::new(q.x, y - 0.3, q.y),
            Vec3::new(q.x, y + 3.1, q.y),
            0.14,
        );
    }
    funnel(
        s,
        roof,
        p,
        &[
            (at(14.6), y + 1.9),
            (at(14.5), y + 2.3),
            (at(11.4), y + 5.),
            (at(9.), y + 6.7),
            (at(8.4), y + 6.8),
            (at(5.6), y + 4.6),
            (at(3.3), y + 2.9),
        ],
    );
    // And the same again from underneath, for when you're in it.
    funnel(
        s,
        tone(roof, -30),
        p,
        &[(at(3.3), y + 2.7), (at(8.5), y + 6.5), (at(14.5), y + 1.9)],
    );
    if s.near() {
        for i in 0..22 {
            let a = Vec2::from_angle(TAU * i as f32 / 22.);
            let (q, r) = (p + a * at(14.5), p + a * at(9.1));
            s.rod(
                tone(roof, -18),
                Vec3::new(q.x, y + 2.35, q.y),
                Vec3::new(r.x, y + 6.72, r.y),
                0.08,
            );
        }
    }
    if torn {
        for (a, r, v, w) in [
            (1.1, 11.6, 4.9, 1.3),
            (1.9, 12.4, 4.2, 1.),
            (2.6, 11., 5.4, 1.1),
            (0.5, 12.6, 4., 0.9),
        ] {
            let q = p + Vec2::from_angle(a) * at(r);
            s.boulder([92, 72, 58], q, y + v - 1.2 * w, w);
        }
    }
    // Where the rain goes. There's a pipe under the floor that used to be a tree.
    s.ring(tone(wall, -14), p, [at(2.4), at(3.)], y - 0.5, y + 0.66);
    s.post(
        [112, 156, 166],
        p,
        &[(at(2.5), y - 0.3), (at(2.5), y + 0.3)],
        14,
    );
    let (q, out) = (p + Vec2::new(0., at(12.6) + 0.04), Vec2::Y);
    s.patch(DARK, Vec3::new(q.x, y, q.y), out, [-0.7, 0.7], [0., 1.9]);
}

/// Enampore, and a house shaped like a bun tin.
pub(super) fn impluvium(s: &mut Site) {
    let phase = s.phase.unwrap_or("new");
    let paddy = |p: Vec2| p.y - 44. - 3. * (0.06 * p.x).sin();
    let high = |p: Vec2| {
        let bank = if paddy(p) > 2. {
            let g = (0.3 * p.x).sin().abs().min((0.3 * p.y).sin().abs());
            0.5 * ease(0.26, 0.1, g)
        } else {
            0.
        };
        LOW + 1.6 * ease(4., -6., paddy(p)) + bank + 0.14 * slow(p, 0.08)
    };
    ground(s, [104., 92.], [104, 92], high, |p, y, _| {
        if paddy(p) > 2. {
            return if y > LOW + 0.3 {
                [146, 122, 86]
            } else {
                mix([112, 172, 82], [136, 186, 142], 0.5 + 0.8 * slow(p, 0.12))
            };
        }
        mix(
            [212, 172, 126],
            [126, 146, 78],
            ease(26., 52., p.length()) + 0.2 * slow(p, 0.08),
        )
    });
    let y = LOW + 1.6;
    let roof: Colour = match phase {
        "new" => THATCH,
        "thatch" => [212, 182, 122],
        _ => [142, 126, 106],
    };
    ring_house(s, Vec2::ZERO, y, 1., [roof, MUD], phase == "now");
    for (i, (x, z)) in [(-44., -10.), (40., -20.), (-30., -46.), (18., -52.)]
        .into_iter()
        .enumerate()
    {
        if phase == "now" && i % 2 == 0 {
            s.block([206, 176, 142], [x, z, 13., 9.], y - 0.8, y + 3.);
            s.ridged([172, 176, 178], [x, z, 14.4, 10.6], y + 2.9, 2.4);
            s.patch(
                DARK,
                Vec3::new(x, y, z + 4.55),
                Vec2::Y,
                [-0.6, 0.6],
                [0., 2.1],
            );
        } else {
            s.block(MUD, [x, z, 12., 8.], y - 0.8, y + 2.8);
            s.ridged(THATCH, [x, z, 14.4, 11.], y + 2.4, 4.4);
        }
    }
    folk(s, &[(-3., 17.), (3., 18.), (6., 22.), (-8., 22.)], y);
    folk(s, &[(0., 3.9), (3.6, -1.)], y);
    if phase == "thatch" {
        // It's every three years. You're just sat down and it's three years.
        for (a, r, v) in [
            (1.3, 12., 4.7),
            (1.8, 11., 5.5),
            (2.3, 12.4, 4.4),
            (0.8, 10.4, 6.),
        ] {
            let p = Vec2::from_angle(a) * r;
            folk(s, &[(p.x, p.y)], y + v - 0.1);
        }
        s.rod(
            OAK,
            Vec3::new(3., y - 0.2, 18.4),
            Vec3::new(2.4, y + 4.6, 11.6),
            0.1,
        );
        s.rod(
            OAK,
            Vec3::new(4., y - 0.2, 18.4),
            Vec3::new(3.4, y + 4.6, 11.6),
            0.1,
        );
        for i in 0..7 {
            let p = Vec2::new(-16. + 1.7 * i as f32, 21. + 2. * odd(i));
            s.boulder([222, 196, 132], p, y - 0.1, 0.8);
        }
    }
    for i in 0..14 {
        let p = Vec2::new(-76. + 11.6 * i as f32, 54. + 24. * odd(i));
        folk(s, &[(p.x, p.y)], LOW);
    }
    for (x, z, h) in [(-74., -44., 1.), (70., -54., 1.15), (74., 6., 0.9)] {
        // Big trees, with walls instead of feet.
        let p = Vec2::new(x, z);
        s.taper(
            [166, 156, 142],
            [x, z, 8. * h, 6. * h],
            y - 1.,
            y + 12. * h,
            [2.6, 2.4],
        );
        for k in 0..7 {
            let a = Vec2::from_angle(0.9 * k as f32) * 4. * h;
            bush(s, p + a, y + 8. * h + 1.3 * (k % 3) as f32, 7. * h, k);
        }
    }
    for i in 0..s.steps(18, 12, 5) {
        let p = Vec2::from_angle(2.4 * i as f32) * (40. + 46. * odd(i));
        if paddy(p) < -8. && (p.y < 20. && p.x.abs() > 52. || p.y < -62.) {
            palm(s, p, high(p), 9. + 3. * odd(i + 8));
        }
    }
}

/// Cekeen. There's a house in there, and he's in the house.
pub(super) fn cekeen(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let others = [
        (Vec2::new(-66., -34.), 5.2_f32, 21.0_f32),
        (Vec2::new(58., -46.), 6.4, 24.),
        (Vec2::new(74., 26.), 3.6, 17.),
        (Vec2::new(-70., 34.), 3., 15.),
        (Vec2::new(4., -72.), 4., 18.),
    ];
    let (tall, wide) = match phase {
        "hut" => (0., 30.),
        "hill" => (12., 30.),
        _ => (10.6, 34.),
    };
    let lump = |r: f32| ease(1., 0.06, r).powf(1.15);
    let high = |p: Vec2| {
        let big = tall * lump(p.length() / wide)
            - if phase == "hill" {
                0.
            } else {
                0.5 * slow(p, 0.2) * ease(1., 0.6, p.length() / wide)
            };
        let rest: f32 = others
            .iter()
            .map(|&(c, h, r)| h * lump((p - c).length() / r))
            .sum();
        // They've dug it from all the way round, so there's a dent.
        let dent = if phase == "hut" {
            0.9 * ease(7., 2., (p.length() - 38.).abs())
        } else {
            0.7 * ease(7., 2., (p.length() - wide - 7.).abs())
        };
        LOW + 1.4 + big.max(0.) + rest - dent + 0.15 * slow(p, 0.07)
    };
    ground(s, [104., 96.], [104, 96], high, |p, _, _| {
        let sand = mix([226, 190, 142], [206, 166, 116], 0.5 + 0.8 * slow(p, 0.06));
        let grass = mix([176, 166, 96], [156, 150, 92], 0.5 + 0.8 * slow(p, 0.1));
        let fresh = if phase == "now" {
            0.1
        } else {
            ease(46., 32., p.length())
        };
        mix(grass, sand, fresh.max(0.35 + 0.5 * slow(p, 0.05)))
    });
    let y = high(Vec2::ZERO);
    match phase {
        "hut" => {
            hut(s, Vec2::ZERO, y, 4.6);
            // Inside there's a bed, and his things, and his dinner.
            s.ring(MUD, Vec2::ZERO, [7.6, 8.2], y - 0.4, y + 0.9);
            for i in 0..s.steps(16, 12, 6) {
                let a = Vec2::from_angle(3.4 + 0.2 * i as f32);
                let p = a * (7.8 + 1.4 * odd(i));
                s.post(
                    [216, 176, 126],
                    p,
                    &[(2.6, y - 0.4), (1.2, y + 1.6), (0., y + 2.3)],
                    9,
                );
            }
            for i in 0..46 {
                let a = 2.4 * i as f32;
                let p = Vec2::from_angle(a) * (11. + 24. * odd(i));
                folk(s, &[(p.x, p.y)], high(p));
                if i % 3 == 0 && s.near() {
                    s.boulder([216, 176, 126], p, high(p) + 1.75, 0.36);
                }
            }
        }
        "hill" => {
            s.rod(
                OAK,
                Vec3::new(1., y - 0.5, 0.),
                Vec3::new(1., y + 1.8, 0.),
                0.12,
            );
            for i in 0..26 {
                let p = Vec2::from_angle(0.5 + 0.09 * i as f32) * (42. + 3. * odd(i));
                folk(s, &[(p.x, p.y)], high(p));
            }
            folk(s, &[(0., 0.)], y);
        }
        _ => {
            for i in 0..8 {
                let p = Vec2::new(-20. + 6. * i as f32, 20. + 12. * odd(i));
                let goat = Beast {
                    coat: [[236, 226, 212], [122, 92, 72], [62, 52, 48]][i % 3],
                    size: [1.2, 0.9, 0.42],
                    horns: 0.3,
                };
                beast(s, goat, p, 6. * odd(i), high(p));
            }
            folk(
                s,
                &[(3., 24.), (-14., 40.), (-12., 41.)],
                high(Vec2::new(3., 24.)),
            );
            thorn(s, Vec2::new(-6., -4.), high(Vec2::new(-6., -4.)), 4.5);
        }
    }
    for (x, z, h) in [(-40., 62., 13.), (40., 66., 14.), (-88., -72., 12.)] {
        let p = Vec2::new(x, z);
        baobab(s, Vec3::new(x, high(p) - 0.4, z), h, 2.1, phase != "hill");
    }
    for i in 0..18 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(92., 84.) * (0.66 + 0.3 * odd(i));
        if p.y < 40. {
            thorn(s, p, high(p), 4. + 2. * odd(i + 5));
        }
    }
}
