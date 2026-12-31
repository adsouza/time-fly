//! Norbugang, at Yuksom: four seats of stone in a row under a tree, where three monks who'd each walked in
//! from a different side made a king out of the first man they met with the right name. `+z` is the front.
use super::*;

const MOSS: Colour = [128, 140, 104];

pub(super) fn park(s: &mut Site) {
    let phase = s.phase.unwrap_or("flags");
    s.polygon([102, 132, 76], &ring([40., 36.], 3), 0., LOW);
    s.block([170, 162, 148], [0., 2., 22., 16.], 0.2, LOW + 0.12);
    s.strip(
        [170, 162, 148],
        [Vec2::new(0., 32.), Vec2::new(0., 9.)],
        [0.2, LOW + 0.1],
        3.,
    );
    let white = if phase == "asleep" { MOSS } else { LIME };
    // The highest one's for the lama. The king didn't mind. He'd only been one since lunch.
    s.block(white, [0., -5., 13., 4.4], 0.4, 1.5);
    for (x, w, h) in [
        (-4.4, 2.6, 2.4),
        (-1.6, 3., 3.7),
        (1.5, 3., 2.8),
        (4.4, 2.6, 2.2),
    ] {
        s.block(white, [x, -5.4, w, 3.], 1.4, h);
        s.taper(white, [x, -6.8, w, 0.8], h - 0.1, h + 1.6, [0.7 * w, 0.5]);
    }
    tree(
        s,
        Vec2::new(1., -14.),
        if phase == "crowned" { 9. } else { 44. },
    );
    chorten(s, Vec2::new(-17., 6.), LOW, 9.);
    for i in 0..s.steps(16, 11, 6) {
        let a = PI + PI * (i as f32 + 0.5) / 16.;
        let p = Vec2::new(33. * a.cos(), 29. * a.sin());
        s.tree(p, 0.3, 9. + 6. * odd(i + 20));
    }
    match phase {
        "crowned" => {
            folk(
                s,
                &[(-2.6, 0.), (0.2, 1.), (3., 0.4), (6., 3.), (-6., 3.)],
                LOW + 0.12,
            );
            for (i, (x, y)) in [(-4.4, 2.4), (-1.6, 3.7), (1.5, 2.8), (4.4, 2.2)]
                .into_iter()
                .enumerate()
            {
                s.seated(
                    if i == 2 { [226, 176, 62] } else { MAROON },
                    Vec2::new(x, -5.),
                    Vec2::Y,
                    y,
                    1.2,
                );
            }
            // A white scarf for each of them.
            for (x, z) in [(-9., 4.), (9., 4.)] {
                s.rod(OAK, Vec3::new(x, 0.6, z), Vec3::new(x, 7.6, z), 0.1);
                s.block([198, 62, 52], [x + 0.5, z, 0.9, 0.06], 3.4, 7.4);
            }
        }
        "asleep" => {
            for i in 0..s.steps(16, 8, 0) {
                s.boulder(
                    tone(MOSS, 10 * (i as i32 % 3) - 14),
                    Vec2::new(-9. + 18. * odd(i), -8. + 15. * odd(i + 30)),
                    LOW,
                    0.3 + 0.5 * odd(i + 60),
                );
            }
        }
        _ => {
            for (a, b) in [
                (Vec3::new(1., 12., -13.), Vec3::new(-17., 8., 6.)),
                (Vec3::new(1., 12., -13.), Vec3::new(18., 4.4, 6.)),
                (Vec3::new(-17., 8., 6.), Vec3::new(-4., 4., 20.)),
            ] {
                flags(s, a, b);
            }
            for x in [18., -4.] {
                let z = if x > 0. { 6. } else { 20. };
                s.rod(OAK, Vec3::new(x, 0.6, z), Vec3::new(x, 4.5, z), 0.1);
            }
            // A house for the prayer wheel, which has a bell on it so that it can't be turned in secret.
            s.block(LIME, [18., -6., 4.6, 4.6], 0.4, 1.4);
            for (x, z) in [(16.2, -7.8), (19.8, -7.8), (19.8, -4.2), (16.2, -4.2)] {
                s.block(MAROON, [x, z, 0.3, 0.3], 1.3, 4.4);
            }
            s.hipped(GOLD, [18., -6., 5.8, 5.8], [4.4, 6.4]);
            s.post(
                [196, 74, 52],
                Vec2::new(18., -6.),
                &[(1.1, 1.5), (1.1, 3.9), (0., 4.1)],
                s.steps(12, 8, 6),
            );
            folk(s, &[(0., 12.), (1.6, 15.), (16., -3.)], LOW + 0.1);
        }
    }
}

/// The cryptomeria. It was there. It hasn't told anybody anything.
fn tree(s: &mut Site, p: Vec2, h: f32) {
    let c = [66, 96, 68];
    let r = 0.034 * h;
    s.post(
        [122, 86, 66],
        p,
        &[(1.5 * r, 0.3), (r, 0.08 * h), (0.3 * r, 0.9 * h)],
        s.steps(10, 7, 5),
    );
    let n = 9;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let y = h * (0.22 + 0.7 * t);
        let w = h * (0.17 * (1. - t) + 0.035);
        let q = p + 0.05 * w * Vec2::from_angle(2.4 * i as f32);
        s.post(
            tone(c, 9 * (i % 3) - 9),
            q,
            &[
                (0.5 * w, y - 0.02 * h),
                (w, y + 0.01 * h),
                (0.4 * w, y + 0.08 * h),
                (0., if i == n - 1 { h } else { y + 0.12 * h }),
            ],
            s.steps(11, 8, 5),
        );
    }
}
