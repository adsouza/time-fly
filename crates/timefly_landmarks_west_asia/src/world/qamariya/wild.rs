//! Three places where it's green, and it's not supposed to be.
use super::*;

/// A baboon, sitting like somebody's uncle.
fn baboon(s: &mut Site, p: Vec2, a: f32, y: f32, big: bool) {
    let c: Colour = if big { [186, 180, 168] } else { [142, 122, 98] };
    let k = if big { 1.2 } else { 0.9 };
    s.placed(p, a, |s| {
        s.taper(
            c,
            [0., 0., 0.62 * k, 0.56 * k],
            y - 0.1,
            y + 0.66 * k,
            [0.4 * k, 0.44 * k],
        );
        s.block(
            c,
            [0.1 * k, 0., 0.42 * k, 0.5 * k],
            y + 0.6 * k,
            y + 0.98 * k,
        );
        s.block(
            [206, 142, 126],
            [0.36 * k, 0., 0.24 * k, 0.2 * k],
            y + 0.64 * k,
            y + 0.82 * k,
        );
        s.block(
            [206, 116, 106],
            [-0.33 * k, 0., 0.06, 0.24 * k],
            y,
            y + 0.22 * k,
        );
    });
}

/// Bald hills. They go up through the trees to have a look.
const BALD: [(f32, f32, f32); 4] = [
    (-92., -78., 40.),
    (16., -104., 46.),
    (84., 88., 40.),
    (-40., 96., 36.),
];

/// Bura. It's a forest that got left behind. Everywhere else dried up, and it didn't notice. There's baboons, and they sit
/// in the road and discuss you.
pub(super) fn bura(s: &mut Site) {
    let old = s.phase == Some("old");
    let half = [200., 170.];
    let high = move |p: Vec2| {
        let side = ease(196., 160., p.x.abs()) * ease(166., 136., p.y.abs());
        let vale = (p.y - 20. * (0.018 * p.x).sin()).abs();
        let bald: f32 = BALD
            .iter()
            .map(|&(x, z, r)| r * ease(r, 0.35 * r, (p - Vec2::new(x, z)).length()))
            .sum();
        LOW + side
            * (5.
                + 62. * ease(12., 130., vale).powf(1.3)
                + 5. * slow(p, 0.04) * ease(24., 50., vale)
                + 0.9 * bald)
    };
    let bed = |x: f32| 20. * (0.018 * x).sin();
    ground(s, half, [108, 92], high, |p, _, _| {
        let vale = (p.y - bed(p.x)).abs();
        let wood = mix([76, 116, 58], [116, 142, 76], 0.5 + 0.9 * slow(p, 0.05));
        let bald = BALD
            .iter()
            .map(|&(x, z, r)| ease(0.9 * r, 0.6 * r, (p - Vec2::new(x, z)).length()))
            .fold(0., f32::max);
        mix(
            mix([206, 192, 162], wood, ease(8., 17., vale)),
            [182, 162, 142],
            bald,
        )
    });
    let n = s.steps(26, 20, 10);
    for i in 0..n {
        let (a, b) = (
            -176. + 352. * i as f32 / n as f32,
            -176. + 352. * (i + 1) as f32 / n as f32,
        );
        let (p, q) = (Vec2::new(a, bed(a)), Vec2::new(b, bed(b)));
        let (u, v) = (point(p, high(p) + 0.3), point(q, high(q) + 0.3));
        s.girder([92, 152, 152], 4.4, u, v, [u.y - 1., v.y - 1.]);
    }
    let n = s.steps(1000, 520, 100);
    for i in 0..n {
        let p = Vec2::new(
            -184. + 368. * (0.618 * i as f32).fract() + 5. * odd(i),
            -152. + 304. * i as f32 / n as f32 + 6. * odd(i + 7),
        );
        let bald = BALD
            .iter()
            .any(|&(x, z, r)| (p - Vec2::new(x, z)).length() < 0.9 * r);
        if (p.y - bed(p.x)).abs() < 9. || bald || (p / Vec2::from(half)).length() > 0.93 {
            continue;
        }
        let h = 9. + 6. * odd(i);
        bush(
            s,
            p,
            tuck(p, half, high(p)),
            h,
            if i % 3 == 0 { 1 } else { i },
        );
    }
    for i in 0..22 {
        let p = Vec2::new(
            -34. + 60. * odd(i),
            bed(-34. + 60. * odd(i)) + 6. + 4. * odd(i + 20),
        );
        baboon(s, p, 6. * odd(i + 9), high(p), i % 6 == 0);
    }
    if old {
        for i in 0..5 {
            let p = Vec2::new(70. + 8. * i as f32, bed(70. + 8. * i as f32) + 8.);
            beast(s, DONKEY, p, 0.3, high(p));
        }
    }
    crowd(
        s,
        if old { 4 } else { 7 },
        [60., bed(60.) + 9., 16., 2.],
        high(Vec2::new(60., bed(60.) + 9.)),
    );
    let p = Vec2::new(70., -96.);
    bush(s, p, high(p), 27., 1);
}

/// Hawf. In summer the sea gets up and comes and stands in the trees. It's not rain, it's just wet air being friendly. The
/// trees comb it, and drink what comes off.
pub(super) fn hawf(s: &mut Site) {
    let half = [200., 180.];
    let shore = |x: f32| 104. + 9. * (0.03 * x).sin();
    let high = move |p: Vec2| {
        let side = ease(196., 156., p.x.abs()) * ease(-176., -140., p.y);
        let back = shore(p.x) - p.y;
        let fold = 9. * slow(Vec2::new(p.x, 0.3 * p.y), 0.05) * ease(30., 90., back);
        LOW + side * (2. * ease(0., 6., back) + 76. * ease(20., 220., back) + fold)
    };
    ground(s, half, [110, 100], high, |p, y, _| {
        if y < LOW + 0.5 && p.y > shore(p.x) - 8. {
            return mix(
                [96, 172, 176],
                [42, 106, 142],
                ease(0., 50., p.y - shore(p.x)),
            );
        }
        let back = shore(p.x) - p.y;
        let green = mix([76, 136, 62], [122, 166, 82], 0.5 + 0.9 * slow(p, 0.05));
        mix([236, 222, 190], green, ease(12., 30., back))
    });
    for i in 0..s.steps(480, 280, 60) {
        let p = Vec2::new(-176. + 352. * odd(i + 2), -148. + 226. * odd(i + 177));
        let (y, h) = (high(p), 6.5 + 4.5 * odd(i));
        if !on(p, half) {
            continue;
        }
        bush(s, p, y, h, i);
    }
    // The sea, visiting.
    for i in 0..s.steps(30, 22, 12) {
        let p = Vec2::new(-130. + 260. * odd(i + 12), -120. + 110. * odd(i + 57));
        if !on(p, half) {
            continue;
        }
        let y = high(p) + 5. + 5. * odd(i + 80);
        for k in 0..4 {
            let q = p + Vec2::new(8. * k as f32 - 12., 4. * odd(i + 9 * k) - 2.);
            s.boulder(
                tone([236, 240, 242], -4 * k as i32),
                q,
                y,
                5. + 4. * odd(i + 31 * k),
            );
        }
    }
    for i in 0..14 {
        let p = Vec2::new(-90. + 150. * odd(i), 40. + 34. * odd(i + 30));
        camel(s, p, 6. * odd(i), high(p));
    }
    for i in 0..8 {
        let p = Vec2::new(40. + 60. * odd(i + 4), 20. + 40. * odd(i + 34));
        cow(s, p, 6. * odd(i), high(p), i);
    }
    for i in 0..5 {
        let p = Vec2::new(
            -70. + 30. * i as f32,
            shore(-70. + 30. * i as f32) + 9. + 9. * odd(i),
        );
        s.placed(p, 0.3 * odd(i), |s| {
            s.taper(
                [[72, 132, 176], [226, 222, 212], [206, 92, 66]][i % 3],
                [0., 0., 7., 1.5],
                LOW - 0.2,
                LOW + 1.,
                [9., 2.2],
            );
        });
    }
    crowd(s, 8, [0., 90., 90., 4.], LOW + 2.);
    let p = Vec2::new(-60., -120.);
    bush(s, p, high(p), 26., 1);
}

/// Jabal Iraf. There's a plant here that isn't anywhere else, and it's named after the mountain, because they're the only two
/// that know each other.
pub(super) fn iraf(s: &mut Site) {
    let old = s.phase == Some("old");
    let half = [200., 180.];
    let brink = |x: f32| {
        6. + 14. * (0.02 * x).sin()
            + 6. * (0.055 * x).sin()
            + 4. * (0.13 * x + 1.).sin()
            + 2.5 * (0.29 * x).sin()
    };
    let high = move |p: Vec2| {
        let side = ease(196., 160., p.x.abs()) * ease(-176., -142., p.y) * ease(176., 146., p.y);
        let out = p.y - brink(p.x);
        LOW + side
            * (4.
                + 60. * ease(140., 12., out)
                + 84. * ease(12., 0., out)
                + 10. * ease(-10., -120., out)
                + 4. * slow(p, 0.05) * ease(-14., -40., out))
    };
    ground(s, half, [150, 136], high, |p, y, steep| {
        let cliff = mix(
            [176, 142, 124],
            [222, 200, 178],
            ease(LOW + 60., LOW + 142., y),
        );
        let rock = mix([212, 192, 168], [186, 162, 136], 0.5 + 0.9 * slow(p, 0.06));
        let green = mix(
            rock,
            [126, 142, 86],
            0.8 * ease(0., 0.7, slow(p + Vec2::splat(50.), 0.035)),
        );
        mix(green, cliff, ease(0.9, 2., steep))
    });
    for i in 0..s.steps(150, 90, 22) {
        let p = Vec2::new(
            -170. + 340. * odd(i + 2),
            if i % 3 == 0 {
                50. + 90. * odd(i + 177)
            } else {
                -136. + 124. * odd(i + 177)
            },
        );
        if (p.y - brink(p.x)).abs() < 12. || !on(p, half) {
            continue;
        }
        // Junipers. They're pointy, in case of leopards.
        let (y, h) = (high(p), 5. + 4. * odd(i));
        s.post(
            tone([66, 96, 62], (i as i32 * 5) % 17 - 8),
            p,
            &[
                (0.3, y - 0.3),
                (1.5, y + 0.26 * h),
                (1.1, y + 0.62 * h),
                (0., y + h),
            ],
            6,
        );
    }
    for i in 0..s.steps(64, 40, 0) {
        let x = -140. + 280. * odd(i + 31);
        let p = Vec2::new(x, brink(x) - 6. - 16. * odd(i + 91));
        let y = high(p);
        for k in 0..6 {
            let d = 0.8 * Vec2::from_angle(1.05 * k as f32 + i as f32);
            s.beam([106, 146, 112], point(p, y), point(p + d, y + 0.5), 0.22);
        }
        s.beam([136, 122, 86], point(p, y), point(p, y + 1.3), 0.08);
        s.taper(
            [226, 112, 62],
            [p.x, p.y, 0.26, 0.26],
            y + 1.2,
            y + 1.8,
            [0.1, 0.1],
        );
    }
    for i in 0..14 {
        let x = -50. + 60. * odd(i);
        let p = Vec2::new(x, brink(x) - 9. - 9. * odd(i + 20));
        baboon(s, p, 1.5 + odd(i + 9), high(p), i % 5 == 0);
    }
    if old {
        // I saw her before she saw me. She was all spots and then she was a rock.
        let p = Vec2::new(62., brink(62.) - 8.);
        beast(
            s,
            Beast {
                coat: [216, 166, 92],
                size: [1.5, 0.75, 0.42],
                horns: 0.,
            },
            p,
            2.,
            high(p),
        );
    }
    for i in 0..10 {
        let p = Vec2::new(-90. + 90. * odd(i + 3), -70. - 30. * odd(i + 33));
        beast(s, GOAT, p, 6. * odd(i), high(p));
    }
    crowd(s, 3, [-60., -84., 10., 4.], high(Vec2::new(-60., -84.)));
    for i in 0..5 {
        let p = Vec2::new(-100. + 15. * i as f32, -104. - 7. * odd(i));
        let y = high(p);
        s.block(
            tone([196, 172, 144], 4 * i as i32 - 8),
            [p.x, p.y, 9., 8.],
            y - 4.,
            y + 3.8,
        );
        s.light(
            SHADE,
            Vec3::new(p.x, y, p.y + 4.04),
            Vec2::Y,
            [1.2, 2.1],
            false,
        );
    }
    let p = Vec2::new(110., -96.);
    bush(s, p, high(p), 15., 1);
}
