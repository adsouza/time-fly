//! Big brick things. Some of them are for keeping people out and one of them's for learning.
use super::*;

/// Ukhaidir. It's a very big wall with a very big house inside, and there's nothing outside at all. So I don't know who
/// they were expecting.
pub(super) fn ukhaidir(s: &mut Site) {
    let now = s.phase == Some("now");
    let y = LOW + 3.;
    plain(s, [160., 156.], 3., |p| mix(dust(p), [226, 206, 172], 0.3));
    let c: Colour = [206, 180, 142];
    let (a, b, h) = (84., 88., 17.);
    for (k, along) in [(-1., true), (1., true), (-1., false), (1., false)] {
        let (l, off) = if along { (a, b) } else { (b, a) };
        let n = 13;
        let pitch = 2. * l / n as f32;
        for i in 0..n {
            let u = -l + pitch * (i as f32 + 0.5);
            let worn = if now {
                4.4 * odd(i * 3 + (off as usize) + if k > 0. { 17 } else { 0 })
            } else {
                0.
            };
            let rect = if along {
                [u, k * off, pitch + 0.02, 4.]
            } else {
                [k * off, u, 4., pitch + 0.02]
            };
            s.block(tone(c, (i as i32 * 5) % 11 - 5), rect, y - 1., y + h - worn);
            let out = if along {
                Vec2::new(0., k)
            } else {
                Vec2::new(k, 0.)
            };
            let at = if along {
                Vec3::new(u, y + 2., k * (off + 2.02))
            } else {
                Vec3::new(k * (off + 2.02), y + 2., u)
            };
            if s.near() && i != n / 2 {
                for d in [-0.25, 0.25] {
                    let side = Vec3::new(out.y.abs(), 0., out.x.abs()) * d * pitch;
                    arch(s, tone(c, -46), at + side, out, [0.3 * pitch, 11.2]);
                }
            }
            if i > 0 {
                let v = u - 0.5 * pitch;
                let p = if along {
                    Vec2::new(v, k * (off + 1.4))
                } else {
                    Vec2::new(k * (off + 1.4), v)
                };
                let top = y + h - worn;
                s.post(tone(c, 6), p, &[(2., y - 1.), (1.9, top)], 8);
            }
        }
    }
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        s.post(
            c,
            Vec2::new(a * x, b * z),
            &[(4.6, y - 1.), (4.3, y + h)],
            14,
        );
    }
    // The gate, in front.
    s.block(tone(c, 9), [0., b + 2.4, 15., 7.], y - 1., y + h + 0.6);
    arch(s, SHADE, Vec3::new(0., y, b + 5.94), Vec2::Y, [5., 9.]);
    // The palace. It goes right up to the front wall, so you can get home and not go out.
    let low = if now { 0.72 } else { 1. };
    s.block(c, [0., 64., 66., 42.], y - 1., y + 15. * low);
    for (x, z, l, w, h) in [
        (-27., 10., 12., 66., 9.),
        (27., 10., 12., 66., 9.),
        (0., -20., 66., 10., 9.),
    ] {
        s.block(tone(c, -5), [x, z, l, w], y - 1., y + h * low);
    }
    s.block(tone(c, 5), [0., 2., 26., 30.], y - 1., y + 11. * low);
    arch(s, SHADE, Vec3::new(0., y, 17.04), Vec2::Y, [10., 9. * low]);
    for i in 0..9 {
        let x = -28. + 7. * i as f32;
        if s.near() && (i != 4) {
            arch(
                s,
                SHADE,
                Vec3::new(x.clamp(-19., 19.), y, 42.96),
                -Vec2::Y,
                [3.6, 7.],
            );
        }
        let roof = y + 15. * low;
        if !now || i % 3 == 0 {
            s.ridged(tone(c, 9), [x, 64., 6.4, 41.], roof - 0.1, 1.6);
        }
    }
    for z in [-4., 8., 20., 32.] {
        for x in [-27., 27.] {
            s.ridged(tone(c, 9), [x, z, 11., 9.], y + 9. * low - 0.1, 1.7);
        }
    }
    if now {
        crowd(s, 5, [0., 104., 16., 8.], y);
        for i in 0..s.steps(40, 24, 0) {
            let p = Vec2::new(-60. + 120. * odd(i), -76. + 40. * odd(i + 40));
            s.boulder(tone(c, -8), p, y - 0.3, 0.5 + 0.5 * odd(i));
        }
    } else {
        crowd(s, 22, [0., 112., 60., 20.], y);
        crowd(s, 12, [0., 30., 30., 20.], y);
        for i in 0..12 {
            let p = Vec2::new(-46. + 8.4 * i as f32, 124. + 6. * odd(i));
            beast(s, HORSE, p, 6. * odd(i), y);
        }
    }
    let p = Vec2::new(-118., 60.);
    bush(s, p, y, 21., 1);
}

/// A horse.
const HORSE: Beast = Beast {
    coat: [126, 86, 62],
    size: [1.9, 1.3, 0.6],
    horns: 0.,
};

/// The gate at Wasit. It's got two fat towers and a door, and it used to have a school. They kept the door. It's the best
/// bit of a school.
pub(super) fn wasit(s: &mut Site) {
    let now = s.phase == Some("now");
    let y = LOW + 2.4;
    plain(s, [84., 76.], 2.4, |p| {
        let c = mix(dust(p), [172, 142, 106], 0.5 + 0.9 * slow(p, 0.05));
        if p.x.abs() < 5. && p.y > 0. {
            [222, 202, 166]
        } else {
            c
        }
    });
    let c = BRICK;
    let h = 11.;
    for x in [-1., 1.] {
        s.block(c, [5.2 * x, 0., 4.4, 5.], y - 1., y + h);
        for (i, lo) in [0., 0.25, 0.5, 0.75].into_iter().enumerate() {
            let tint = tone(c, if i % 2 == 0 { -14 } else { 6 });
            let top = y + 1.1 * h * (lo + 0.25) + 0.03;
            s.post(
                tint,
                Vec2::new(8.6 * x, 1.4),
                &[(2.3, y - 1. + (h + 2.) * lo), (2.3, top)],
                16,
            );
        }
        if s.near() {
            for f in 0..3 {
                let at = Vec3::new(5.2 * x, y + 0.9 + 3.3 * f as f32, 2.54);
                arch(s, tone(c, -52), at, Vec2::Y, [1.9, 2.7]);
            }
        }
    }
    // Over the door. It's pointy.
    for (half, lo) in [(2.2, 7.4), (1.3, 8.3), (0.5, 9.1)] {
        for x in [-1., 1.] {
            s.block(
                tone(c, 4),
                [x * 0.5 * (half + 3.02), 0., 3.02 - half, 4.6],
                y + lo,
                y + lo + 0.92,
            );
        }
    }
    s.block(c, [0., 0., 6.1, 4.8], y + 9.9, y + h + 0.5);
    if now {
        for i in 0..s.steps(50, 30, 0) {
            let p = Vec2::from_angle(2.4 * i as f32) * (14. + 30. * odd(i));
            if p.x.abs() > 5. {
                s.boulder(tone(c, -10), p, y - 0.35, 0.3 + 0.5 * odd(i + 4));
            }
        }
        s.rooms_broken(tone(c, -8), [0., -20., 34., 26.], 0.9, 1.1);
        crowd(s, 3, [0., 14., 6., 5.], y);
    } else {
        let back = -24.;
        for (x, z, l, w) in [
            (-19., back, 9., 44.),
            (19., back, 9., 44.),
            (0., -43., 46., 8.),
            (-14., -2.4, 14., 5.),
            (14., -2.4, 14., 5.),
        ] {
            s.block(tone(c, -6), [x, z, l, w], y - 1., y + 7.4);
            s.block(tone(c, 10), [x, z, l + 0.5, w + 0.5], y + 7.2, y + 7.9);
        }
        for i in 0..5 {
            let z = -36. + 7. * i as f32;
            for x in [-1., 1.] {
                arch(
                    s,
                    SHADE,
                    Vec3::new(14.46 * x, y, z),
                    Vec2::new(-x, 0.),
                    [3.6, 5.4],
                );
            }
        }
        crowd(s, 18, [0., 16., 20., 12.], y);
        crowd(s, 9, [0., -22., 18., 20.], y);
    }
    for i in 0..s.steps(26, 18, 8) {
        let p =
            Vec2::from_angle(2.4 * i as f32 + 0.5) * Vec2::new(62., 54.) * (0.74 + 0.26 * odd(i));
        if p.y < 30. && !now {
            palm(s, p, y, 8. + 2. * odd(i));
        } else if p.y < 30. && i % 3 == 0 {
            thorn(s, p, y, 2.6 + odd(i));
        }
    }
    let p = Vec2::new(-44., -34.);
    bush(s, p, y, 14.6, 1);
}

/// The Qishla. It was for soldiers, and then it was for a king, and now it's for reading in. That's the right way round.
pub(super) fn qishla(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [120., 100.];
    let high = move |p: Vec2| {
        let side = ease(116., 88., p.x.abs()) * ease(-96., -70., p.y);
        LOW + 4. * side * ease(56., 50., p.y)
    };
    ground(s, half, [100, 84], high, |p, y, _| {
        if y < LOW + 0.2 && p.y > 50. {
            return mix([122, 142, 112], [96, 122, 102], 0.5 + 0.8 * slow(p, 0.03));
        }
        if p.y > 50. {
            return [186, 166, 132];
        }
        let lawn =
            p.x.abs() < 52. && p.y > -12. && p.y < 42. && p.x.abs() > 4. && (p.y - 14.).abs() > 3.;
        if lawn && now {
            [112, 152, 82]
        } else {
            [214, 196, 164]
        }
    });
    let y = LOW + 4.;
    let c: Colour = [216, 184, 132];
    for (x, z, l, w) in [
        (0., -24., 132., 12.),
        (-60., 12., 12., 60.),
        (60., 12., 12., 60.),
    ] {
        s.block(c, [x, z, l, w], y - 1., y + 9.);
        s.block(tone(c, 12), [x, z, l + 0.7, w + 0.7], y + 8.6, y + 9.6);
        s.block(tone(c, -14), [x, z, l + 0.4, w + 0.4], y + 4.3, y + 4.7);
    }
    let n = s.steps(20, 20, 10);
    for i in 0..n {
        let x = -51. + 102. * i as f32 / (n - 1) as f32;
        for lo in [0.2, 4.9] {
            arch(
                s,
                [96, 76, 62],
                Vec3::new(x, y + lo, -17.96),
                Vec2::Y,
                [3.4, 3.7],
            );
        }
    }
    for i in 0..s.steps(10, 10, 5) {
        let z = -12. + 52. * i as f32 / s.steps(9, 9, 4) as f32;
        for x in [-1., 1.] {
            for lo in [0.2, 4.9] {
                arch(
                    s,
                    [96, 76, 62],
                    Vec3::new(53.96 * x, y + lo, z),
                    Vec2::new(-x, 0.),
                    [3.4, 3.7],
                );
            }
        }
    }
    // The clock. They were late getting up, so they built it. They've still got to look at it, though.
    let p = Vec2::new(0., 14.);
    for (i, (l, lo, hi)) in [
        (6.4, -1., 3.),
        (4.6, 3., 9.),
        (4., 9., 14.6),
        (3.6, 14.6, 19.),
    ]
    .into_iter()
    .enumerate()
    {
        s.block(
            tone(c, if i % 2 == 0 { -8 } else { 6 }),
            [p.x, p.y, l, l],
            y + lo,
            y + hi,
        );
        s.block(
            tone(c, 14),
            [p.x, p.y, l + 0.6, l + 0.6],
            y + hi - 0.3,
            y + hi + 0.1,
        );
    }
    for (at, out) in [
        (Vec2::new(0., 1.82), Vec2::Y),
        (Vec2::new(0., -1.82), -Vec2::Y),
        (Vec2::new(1.82, 0.), Vec2::X),
        (Vec2::new(-1.82, 0.), -Vec2::X),
    ] {
        let round: Vec<_> = (0..12)
            .map(|i| 1.2 * Vec2::from_angle(TAU * i as f32 / 12.) + Vec2::Y * 1.2)
            .collect();
        s.relief(
            [244, 240, 228],
            Vec3::new(p.x + at.x, y + 15.6, p.y + at.y),
            out,
            &round,
            0.08,
        );
        if s.near() {
            let hand = Vec3::new(p.x + 1.06 * at.x, y + 16.8, p.y + 1.06 * at.y);
            let side = Vec3::new(out.y, 0., -out.x);
            s.rod(SHADE, hand, hand + Vec3::Y * 0.9, 0.08);
            s.rod(SHADE, hand, hand + side * 0.6, 0.08);
        }
    }
    s.post(
        METAL,
        p,
        &[
            (1.5, y + 19.),
            (1.5, y + 19.3),
            (0.3, y + 21.),
            (0., y + 23.),
        ],
        8,
    );
    if now {
        crowd(s, 34, [0., 12., 96., 46.], y);
        for i in 0..5 {
            let x = -30. + 15. * i as f32;
            s.block(OAK, [x, 46., 5., 1.4], y + 0.7, y + 0.9);
            s.block([186, 72, 62], [x - 1., 46., 1.2, 0.8], y + 0.9, y + 1.1);
            s.block([72, 112, 156], [x + 1., 46., 1.2, 0.8], y + 0.9, y + 1.15);
        }
    } else {
        for k in 0..4 {
            let all: Vec<_> = (0..10)
                .map(|i| (-34. + 3. * i as f32, 28. + 3. * k as f32))
                .collect();
            folk(s, &all, y);
        }
    }
    for i in 0..s.steps(18, 14, 8) {
        let x = -48. + 96. * odd(i + 30);
        let p = Vec2::new(x, if i % 2 == 0 { -10. } else { 44. });
        if x.abs() > 6. {
            palm(s, p, y, 8. + 2.4 * odd(i));
        }
    }
    // A round boat. It goes round. They've got used to it.
    for (x, z) in [(-40., 78.), (34., 70.)] {
        let p = Vec2::new(x, z);
        s.post(
            [92, 72, 56],
            p,
            &[(1.2, LOW - 0.2), (1.7, LOW + 0.3), (1.6, LOW + 0.9)],
            12,
        );
        folk(s, &[(x, z)], LOW + 0.6);
    }
}
