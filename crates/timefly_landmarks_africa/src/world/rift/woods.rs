//! Two bits of forest. One's in a cloud, and one's got a very old tree in it, or it had.
use super::*;

/// Ngangao: what's left of a wood on top of a hill. The ridge goes along `z`.
pub(super) fn ngangao(s: &mut Site) {
    let phase = s.phase.unwrap_or("small");
    let high = |p: Vec2| {
        let q = (p / Vec2::new(104., 150.)).length();
        LOW + 38. * ease(0.98, 0.05, q + 0.05 * slow(p, 0.03))
            + 1.2 * slow(p, 0.06) * ease(1., 0.7, q)
    };
    let edge = match phase {
        "quiet" => 1.2,
        "farms" => 0.62,
        _ => 0.44,
    };
    let wood = |p: Vec2| (p / Vec2::new(112., 150.)).length() + 0.06 * slow(p, 0.07) < edge;
    ground(s, [124., 164.], [84, 110], high, |p, _, _| {
        if wood(p) {
            return mix(FLOOR, LEAF, 0.55 + 0.4 * slow(p, 0.16));
        }
        if phase == "quiet" {
            return mix([126, 142, 78], FLOOR, 0.5 + slow(p, 0.05));
        }
        // Small fields, one above the next, and each one's somebody's.
        let (a, b) = (
            (p.x / 13.).floor() as i32,
            ((p.y + 4. * (0.06 * p.x).sin()) / 17.).floor() as i32,
        );
        let k = odd((a * 31 + b * 17 + 900) as usize);
        [
            [142, 158, 82],
            [166, 142, 96],
            [112, 138, 70],
            [156, 122, 88],
        ][(4. * k) as usize % 4]
    });
    forest(
        s,
        [134., 180.],
        if phase == "quiet" { 330 } else { 380 },
        high,
        |p| !wood(p),
    );
    if phase != "quiet" {
        for i in 0..s.steps(18, 13, 8) {
            let a = Vec2::from_angle(TAU * odd(i + 50))
                * Vec2::new(88., 122.)
                * (0.8 + 0.14 * odd(i + 70));
            if wood(a) || (a / Vec2::new(124., 164.)).length() > 0.76 {
                continue;
            }
            let y = high(a);
            if phase == "farms" {
                hut(s, a, y - 0.3, 2.1);
            } else {
                s.block([186, 146, 112], [a.x, a.y, 6., 4.4], y - 1.5, y + 2.5);
                s.ridged([158, 162, 164], [a.x, a.y, 7., 5.4], y + 2.4, 1.3);
            }
        }
    }
    if phase == "small" {
        for (i, x) in [-30., -12., 4., 22.].into_iter().enumerate() {
            let p = Vec2::new(x, 84. + 3. * i as f32);
            folk(s, &[(p.x, p.y), (p.x + 1.4, p.y + 0.6)], high(p));
        }
    }
    // The cloud. It comes up every morning to do the watering.
    for i in 0..s.steps(6, 4, 0) {
        let p = Vec2::from_angle(0.9 * i as f32 - 0.5) * Vec2::new(66., 104.);
        let y = 30. + 5. * odd(i + 8);
        for k in 0..s.steps(5, 4, 3) {
            let t = k as f32 - 2.;
            let q = p + Vec2::new(5. * odd(i + k), 10. * t);
            s.boulder([232, 236, 238], q, y + 1.5 * odd(k + i), 8.5 - 2. * t.abs());
        }
    }
}

/// Mama Mutere, in Kakamega Forest. She's the one in the middle.
pub(super) fn mutere(s: &mut Site) {
    let phase = s.phase.unwrap_or("fallen");
    let glade = match phase {
        "young" => 9.,
        "fallen" => 21.,
        _ => 15.,
    };
    let lying = |p: Vec2| phase == "fallen" && p.x > -4. && p.x < 46. && p.y.abs() < 8.;
    let path = |p: Vec2| phase != "young" && p.y > 0. && (p.x - 6. * (0.09 * p.y).sin()).abs() < 2.;
    let high = |p: Vec2| LOW + 0.5 + 0.45 * slow(p, 0.07);
    ground(s, [84., 74.], [56, 50], high, |p, _, _| {
        if path(p) {
            return [166, 122, 84];
        }
        mix(
            FLOOR,
            [112, 128, 66],
            ease(glade + 6., glade - 4., p.length()),
        )
    });
    forest(s, [90., 78.], 150, high, |p| {
        p.length() < glade || lying(p) || path(p)
    });
    let y = high(Vec2::ZERO);
    let bark: Colour = [142, 126, 104];
    match phase {
        "young" => giant(s, Vec2::ZERO, y, 13., 5),
        "fallen" => {
            // It took three hundred years to get up there and about four seconds to come down.
            s.post(
                bark,
                Vec2::ZERO,
                &[
                    (4.6, y - 0.5),
                    (2.6, y + 1.6),
                    (2.2, y + 3.4),
                    (1.2, y + 3.2),
                ],
                11,
            );
            s.beam(
                bark,
                Vec3::new(3., y + 1.5, 0.),
                Vec3::new(24., y + 1.2, 2.),
                1.5,
            );
            for (i, (dx, dz)) in [(12., -5.), (15., 1.), (11., 6.)].into_iter().enumerate() {
                s.beam(
                    bark,
                    Vec3::new(23., y + 1.2, 2.),
                    Vec3::new(23. + dx, y + 2.2, 2. + dz),
                    0.6,
                );
                s.boulder(
                    [142, 122, 72],
                    Vec2::new(24. + dx, 2. + dz),
                    y + 1.2,
                    2.6 + 0.3 * i as f32,
                );
            }
            for i in 0..s.steps(20, 12, 5) {
                // And everybody who'd been waiting for some light.
                let p = Vec2::from_angle(2.4 * i as f32) * (6. + 11. * odd(i));
                if !(p.x > 0. && p.y.abs() < 4.) {
                    s.post(
                        [126, 158, 74],
                        p,
                        &[
                            (0.1, high(p) - 0.2),
                            (0.9, high(p) + 1.4),
                            (0., high(p) + 2.6),
                        ],
                        6,
                    );
                }
            }
            folk(s, &[(4., 7.), (5.4, 7.6), (-2., 8.)], y - 0.1);
        }
        _ => {
            let big = if phase == "holding" { 1. } else { 0.8 };
            s.post(
                bark,
                Vec2::ZERO,
                &[
                    (4.8 * big, y - 0.5),
                    (2.5 * big, y + 3.),
                    (2. * big, y + 12.),
                    (1.6 * big, y + 25. * big),
                ],
                11,
            );
            for k in 0..s.steps(7, 6, 5) {
                let v = Vec2::from_angle(TAU * k as f32 / 7. + 0.3);
                s.beam(
                    bark,
                    Vec3::new(4.4 * v.x, y + 0.2, 4.4 * v.y),
                    Vec3::new(1.6 * v.x, y + 5., 1.6 * v.y),
                    0.5,
                );
                let t = y + 25. * big;
                let q = 8.5 * big * v;
                s.beam(
                    bark,
                    Vec3::new(0.5 * v.x, t - 2., 0.5 * v.y),
                    Vec3::new(q.x, t + 4., q.y),
                    0.5,
                );
                s.boulder(tone(LEAF, 6 * (k as i32 % 3)), q, t + 3.4, 5. * big);
            }
            s.boulder(tone(LEAF, 8), Vec2::ZERO, y + 25. * big + 6., 6.6 * big);
            if phase == "holding" {
                // It takes about eight of you to hug her, and one to hold the coats.
                let all = (0..8)
                    .map(|i| {
                        let v = 5.2 * Vec2::from_angle(TAU * i as f32 / 8. + 0.1);
                        (v.x, v.y)
                    })
                    .collect::<Vec<_>>();
                folk(s, &all, y);
                folk(s, &[(7., 9.)], y);
            } else {
                folk(s, &[(6., 3.), (5., 6.)], y);
            }
        }
    }
    if s.near() {
        // Blue monkeys. They're grey.
        for (i, (x, z)) in [(-10., 4.), (-11., 6.), (-9., 7.4)].into_iter().enumerate() {
            let p = Vec2::new(x, z);
            s.boulder([92, 98, 104], p, high(p) + 0.3, 0.3 + 0.04 * i as f32);
            s.boulder([62, 64, 68], p + Vec2::new(0.2, 0.), high(p) + 0.72, 0.17);
            s.rod(
                [72, 76, 80],
                Vec3::new(x - 0.3, high(p) + 0.2, z),
                Vec3::new(x - 1., high(p) + 0.9, z),
                0.05,
            );
        }
    }
}
