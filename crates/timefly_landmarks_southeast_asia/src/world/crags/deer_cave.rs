//! Deer Cave, at Mulu. `+z` is the way in. It's a hundred and forty-six metres to the top of the door, and
//! the bats live on the ceiling and everything under the bats is exactly what you think it is.
use super::*;

const LIME: Colour = [184, 176, 160];
const HALF: f32 = 74.;
const HIGH: f32 = 128.;

pub(super) fn door(s: &mut Site) {
    let phase = s.phase.unwrap_or("benches");
    s.block([112, 98, 78], [0., -10., 2. * HALF + 20., 190.], 0., LOW);
    tunnel(s);
    mouths(s);
    for (i, (x, z, a, b, h)) in [
        (-122., -20., 46., 84., 176.),
        (124., -24., 48., 80., 160.),
        (-116., 52., 36., 34., 78.),
        (118., 50., 34., 36., 62.),
    ]
    .into_iter()
    .enumerate()
    {
        karst(s, Vec2::new(x, z), [a, b], h, 40 * i + 7);
    }
    // The heap. It isn't earth.
    for (x, z, r, h) in [(-20., -40., 30., 9.), (24., -58., 26., 7.)] {
        s.post(
            [84, 66, 52],
            Vec2::new(x, z),
            &[(r, 0.3), (0.6 * r, 0.6 * h), (0., h)],
            s.steps(14, 10, 7),
        );
    }
    for i in 0..s.steps(40, 22, 10) {
        let p = Vec2::new(-100. + 200. * odd(i), 66. + 34. * odd(i + 40));
        if p.x.abs() < 24. {
            continue;
        }
        s.tree(p, 0.3, 15. + 12. * odd(i + 80));
    }
    match phase {
        "deer" => {
            for (x, z, turn) in [(-6., 40., 0.4), (4., 34., 2.4), (12., 44., 1.)] {
                deer(s, Vec2::new(x, z), turn);
            }
        }
        "lamp" => {
            folk(s, &[(-3., 46.), (0., 44.), (5., 48.)], LOW);
            s.post(
                [246, 214, 122],
                Vec2::new(1., 45.),
                &[(0.2, 1.2), (0., 1.8)],
                5,
            );
            deer(s, Vec2::new(-34., 30.), 0.5);
        }
        _ => {
            s.strip(
                [156, 128, 96],
                [Vec2::new(0., 100.), Vec2::new(10., 40.)],
                [LOW - 0.1, LOW + 0.6],
                2.2,
            );
            s.strip(
                [156, 128, 96],
                [Vec2::new(10., 40.), Vec2::new(-8., -90.)],
                [LOW - 0.1, LOW + 0.62],
                2.2,
            );
            for i in 0..4 {
                s.block(
                    [156, 128, 96],
                    [-22., 82. + 3. * i as f32, 22., 1.2],
                    0.3,
                    1.2 + 0.5 * i as f32,
                );
            }
            folk(
                s,
                &[(-29., 82.), (-26., 82.), (-20., 82.), (-16., 82.)],
                1.2,
            );
            folk(s, &[(-30., 85.), (-23., 85.), (-14., 85.)], 1.7);
            folk(s, &[(6., 64.), (9.4, 46.), (4., 4.)], LOW + 0.6);
        }
    }
    bats(s, Vec3::new(20., 112., 30.), Vec3::new(90., 74., 60.));
}

/// The hill's own arch, in ribs, open at both ends.
fn tunnel(s: &mut Site) {
    let n = s.steps(8, 6, 4);
    let m = s.steps(14, 10, 8);
    let step = 150. / n as f32;
    for i in 0..n {
        let z = 40. - step * (i as f32 + 0.5);
        for k in 0..=m {
            let a = PI * k as f32 / m as f32;
            let fat = 16. + 4. * odd(i * 19 + k);
            let out = 1. + 0.07 * (odd(i * 23 + k + 60) - 0.5);
            let x = (HALF + 0.8 * fat) * a.cos().signum() * a.cos().abs().powf(0.72) * out;
            let y = (HIGH + 0.6 * fat) * a.sin().powf(0.78) * out;
            let at = Vec3::new(x, y.max(3.), z);
            let half = Vec3::Z * (0.5 * step + 0.8);
            s.beam(
                tone(LIME, 9 * ((i + k) as i32 % 3) - 14),
                at - half,
                at + half,
                fat,
            );
            if a.sin() > 0.5 {
                s.boulder(
                    tone(LEAF, 10 * ((i + 2 * k) as i32 % 3) - 8),
                    Vec2::new(at.x + 0.5 * fat * a.cos(), at.z + 6. * odd(k)),
                    at.y + 0.82 * fat,
                    7. + 4. * odd(i * 5 + k),
                );
            }
        }
    }
}

/// Both ends of it, where you can see how thick the hill is.
fn mouths(s: &mut Site) {
    let n = s.steps(18, 13, 8);
    for (end, z) in [(1., 41.5), (-1., -111.5)] {
        let on = |i: usize, r: f32| {
            let a = PI * i as f32 / n as f32;
            Vec2::new(
                (HALF + 14. + r) * a.cos().signum() * a.cos().abs().powf(0.72),
                (HIGH + 10. + r) * a.sin().max(0.).powf(0.78),
            )
        };
        let seed = if end > 0. { 900 } else { 960 };
        let inner = |i: usize| on(i, -14. - 5. * odd(i + seed));
        let outer = |i: usize| on(i, 13. + 5. * odd(i + seed + 30));
        for i in 0..n {
            s.crest(
                tone(LIME, 9 * (i as i32 % 3) - 14),
                Vec3::new(0., 0., z),
                Vec2::new(0., end),
                &[outer(i), outer(i + 1), inner(i + 1), inner(i)],
                5. + 7. * odd(i + seed + 60),
            );
        }
    }
}

/// A sambar. They used to come in to lick the walls, which are salty, and now you know why it's called that.
fn deer(s: &mut Site, p: Vec2, turn: f32) {
    let c = [126, 92, 66];
    s.placed(p, turn, |s| {
        for (x, z) in [(-0.6, -0.2), (0.6, -0.2), (0.6, 0.2), (-0.6, 0.2)] {
            s.block(c, [x, z, 0.13, 0.13], LOW - 0.1, LOW + 0.9);
        }
        s.beam(
            c,
            Vec3::new(-0.7, LOW + 1.15, 0.),
            Vec3::new(0.7, LOW + 1.15, 0.),
            0.32,
        );
        s.rod(
            c,
            Vec3::new(0.7, LOW + 1.3, 0.),
            Vec3::new(1.2, LOW + 1.9, 0.),
            0.16,
        );
        s.beam(
            c,
            Vec3::new(1.1, LOW + 1.95, 0.),
            Vec3::new(1.55, LOW + 1.85, 0.),
            0.14,
        );
        for z in [-0.3, 0.3] {
            s.rod(
                OAK,
                Vec3::new(1.15, LOW + 2.05, 0.3 * z),
                Vec3::new(0.95, LOW + 2.8, z),
                0.04,
            );
        }
    });
}
