//! Two places in South Africa with very old rocks, and people who'd come about the money.
use super::*;

const TIN: Colour = [176, 92, 74];
const VELD: Colour = [166, 154, 98];

/// Venterskroon, in the ring of hills that a rock from space made. `+z` is the street.
pub(super) fn village(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let high = |p: Vec2| {
        let crest = -66. + 9. * (0.035 * p.x).sin();
        30. * (1. - (p.y - crest).abs() / 34.).max(0.).powf(0.9)
            * (0.86 + 0.14 * (0.06 * p.x).sin())
    };
    ground(s, [150., 112.], [92, 76], high, |_, y, _| {
        if y > 22. {
            [158, 142, 122]
        } else if y > 2. {
            [132, 140, 86]
        } else {
            VELD
        }
    });
    s.block([192, 158, 118], [0., 30., 190., 6.], 0.3, LOW + 0.12);
    for i in 0..s.steps(50, 28, 10) {
        let p = Vec2::new(-110. + 220. * odd(i), -58. + 124. * odd(i + 60));
        if p.y.abs() < 40. && p.x.abs() < 62. || (p / Vec2::new(126., 94.)).length() > 0.9 {
            continue;
        }
        s.tree(p, high(p) + 0.3, 4. + 4. * odd(i + 120));
    }
    if phase == "quiet" {
        return;
    }
    hotel(s);
    if phase == "gold" {
        for i in 0..9 {
            let p = Vec2::new(
                -56. + 11. * (i % 5) as f32 + 60. * (i / 5) as f32,
                44. + 7. * odd(i),
            );
            s.ridged([232, 224, 204], [p.x, p.y, 4., 5.], LOW - 0.1, 2.8);
        }
        // An ox wagon, and what goes in front of it.
        s.block([142, 102, 72], [34., 30., 5., 2.], 1.6, 2.4);
        s.half_round([232, 224, 204], [34., 30., 4.6, 2.], [2.3, 4.], 1.2, true);
        for (x, z) in [(32.4, 29.), (32.4, 31.), (35.6, 29.), (35.6, 31.)] {
            s.beam(
                OAK,
                Vec3::new(x, 1.5, z - 0.08),
                Vec3::new(x, 1.5, z + 0.08),
                0.75,
            );
        }
        if s.near() {
            for i in 0..8 {
                let [x, z] = [39. + 2.6 * (i / 2) as f32, 29.1 + 1.8 * (i % 2) as f32];
                s.block([142, 92, 66], [x, z, 1.9, 0.7], LOW + 0.7, LOW + 1.5);
                for (a, b) in [(-0.7, -0.2), (0.7, -0.2), (0.7, 0.2), (-0.7, 0.2)] {
                    s.block([142, 92, 66], [x + a, z + b, 0.18, 0.18], LOW, LOW + 0.8);
                }
                s.rod(
                    LIME,
                    Vec3::new(x + 1., LOW + 1.6, z - 0.6),
                    Vec3::new(x + 1., LOW + 1.6, z + 0.6),
                    0.05,
                );
            }
        }
        folk(
            s,
            &[(-12., 26.), (-9., 27.), (4., 26.), (22., 28.), (-40., 38.)],
            LOW + 0.12,
        );
    } else {
        for x in [-52., 44.] {
            s.post(
                [112, 92, 72],
                Vec2::new(x, 20.),
                &[(0.7, 0.3), (0.5, 5.)],
                7,
            );
            s.boulder([104, 136, 84], Vec2::new(x, 20.), 6., 5.);
        }
        folk(s, &[(-6., 24.), (3., 25.), (-2., 12.)], LOW + 0.12);
        s.block([62, 96, 82], [-20., 24., 2.6, 0.16], 1.6, 2.9);
        for x in [-21., -19.] {
            s.block(OAK, [x, 24., 0.16, 0.16], 0.3, 2.);
        }
    }
}

/// The hotel, three sides of a square with a veranda round it, and the jail, for afterwards.
fn hotel(s: &mut Site) {
    for (x, z, l, w) in [(0., 0., 34., 8.), (-13., 10., 8., 13.), (13., 10., 8., 13.)] {
        s.block(LIME, [x, z, l, w], 0.3, 4.6);
        s.hipped(TIN, [x, z, l + 1., w + 1.], [4.5, 7.4]);
    }
    s.block(tone(TIN, 16), [0., 5.6, 18., 3.4], 3.5, 3.75);
    for i in 0..5 {
        s.block(
            [232, 228, 218],
            [-7.6 + 3.8 * i as f32, 7., 0.24, 0.24],
            0.3,
            3.6,
        );
    }
    s.block([146, 116, 92], [0., 5.6, 18., 3.2], 0.3, LOW + 0.3);
    for (x, w) in [(-6., 1.2), (-2.6, 1.2), (0.8, 1.2), (4.4, 1.2)] {
        let door = x == 0.8;
        let h = if door { 2.5 } else { 1.6 };
        pane(
            s,
            if door { [92, 112, 88] } else { PANE },
            Vec3::new(x, if door { 0.95 } else { 1.6 }, 4.03),
            Vec2::Y,
            [w, h],
        );
    }
    for x in [-13., 13.] {
        for d in [-1.8, 1.8] {
            pane(s, PANE, Vec3::new(x + d, 1.6, 16.53), Vec2::Y, [1.1, 1.6]);
        }
        s.gable(TIN, [x, 14.4, 9., 5.2], 4.5, 2.7);
    }
    s.block([166, 146, 122], [42., 2., 8., 6.], 0.3, 3.8);
    s.block([142, 142, 142], [42., 2., 8.8, 6.8], 3.7, 4.1);
    for x in [40., 44.] {
        pane(s, PANE, Vec3::new(x, 2.2, 5.03), Vec2::Y, [0.7, 0.7]);
    }
    pane(
        s,
        [72, 62, 56],
        Vec3::new(42., 0.7, 5.03),
        Vec2::Y,
        [1., 2.1],
    );
}

/// The cableway over the Makhonjwa mountains, which are 3,600 million years old, and had never been asked to
/// hold a rope before. `+x` is Barberton.
pub(super) fn cableway(s: &mut Site) {
    let phase = s.phase.unwrap_or("stopped");
    let high = |p: Vec2| {
        let k = |x: f32, h: f32, w: f32| h * (1. - ((p.x - x) / w).powi(2)).max(0.).powf(1.4);
        let hills = k(-120., 44., 74.)
            .max(k(10., 30., 66.))
            .max(k(132., 50., 72.));
        let fold = 1. + 0.16 * (0.075 * p.y + 0.02 * p.x).sin();
        hills * fold * (1. - 0.3 * (p.y / 120.).powi(2)).max(0.)
    };
    ground(s, [230., 130.], [112, 76], high, |p, y, steep| {
        if steep > 0.62 && (0.21 * p.x + 0.33 * p.y).sin() > 0.1 {
            [134, 128, 116]
        } else if y > 20. {
            [156, 162, 96]
        } else {
            [124, 146, 82]
        }
    });
    // Old lava, sticking out. It's three and a half thousand million years old and it's still got its edges.
    for (i, (x, z)) in [
        (-92., 26.),
        (-60., -18.),
        (34., 30.),
        (88., 22.),
        (108., -34.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        let y = high(p) + LOW;
        s.placed(p, 0.5 * i as f32, |s| {
            s.block([104, 112, 104], [0., 0., 7., 2.6], y - 2.4, y + 1.7);
            s.block([116, 124, 112], [1.2, 2., 5., 1.4], y - 2.4, y + 0.9);
        });
    }
    if phase == "quiet" {
        return;
    }
    let tops = [(-120., 25.), (10., 29.), (132., 27.)].map(|(x, h)| {
        let y = high(Vec2::new(x, 0.));
        pylon(s, x, y, h);
        y + h
    });
    let ends = [
        Vec3::new(-196., 12., 0.),
        Vec3::new(-120., tops[0], 0.),
        Vec3::new(10., tops[1], 0.),
        Vec3::new(132., tops[2], 0.),
        Vec3::new(200., 14., 0.),
    ];
    for (k, w) in ends.windows(2).enumerate() {
        for side in [-2.6, 2.6] {
            let at = |t: f32| {
                w[0].lerp(w[1], t) - Vec3::Y * (0.05 * w[0].distance(w[1]) * 4. * t * (1. - t))
                    + side * Vec3::Z
            };
            let n = s.steps(12, 8, 4);
            for i in 0..n {
                let [a, b] = [i, i + 1].map(|j| at(j as f32 / n as f32));
                s.rod([72, 74, 76], a, b, 0.07);
            }
            if s.near() {
                for i in 0..2 {
                    let t = 0.28 + 0.42 * i as f32 + 0.08 * side.signum();
                    bucket(
                        s,
                        at(t),
                        side < 0.,
                        phase == "stopped" && (i + k).is_multiple_of(2),
                    );
                }
            }
        }
    }
    if phase == "going" {
        let y = high(Vec2::new(10., 14.)) + LOW;
        folk(s, &[(8., 14.), (12., 15.)], y);
    }
}

/// A steel mast on four legs, with a crossbar for the ropes to lie on.
fn pylon(s: &mut Site, x: f32, y: f32, h: f32) {
    let c = [146, 142, 136];
    for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        s.beam(
            c,
            Vec3::new(x + 3. * a, y - 2.4, 3. * b),
            Vec3::new(x + 0.8 * a, y + h - 0.4, 0.8 * b),
            0.18,
        );
    }
    let n = s.steps(6, 4, 2);
    for i in 0..n {
        let [t, u] = [i, i + 1].map(|k| k as f32 / n as f32);
        let r = |t: f32| 3. - 2.2 * t;
        for d in [-1., 1.] {
            for (p, q) in [(-d, d), (d, -d)] {
                s.rod(
                    c,
                    Vec3::new(x + p * r(t), y + h * t, d * r(t)),
                    Vec3::new(x + q * r(u), y + h * u, d * r(u)),
                    0.06,
                );
            }
        }
    }
    s.block(c, [x, 0., 1., 7.], y + h - 0.7, y + h - 0.1);
}

/// A bucket: asbestos goes one way and coal goes the other. The heavy side pulled the other side up.
fn bucket(s: &mut Site, at: Vec3, full: bool, gone: bool) {
    if gone {
        return;
    }
    let p = Vec2::new(at.x, at.z);
    s.rod([92, 92, 92], at, at - 2.2 * Vec3::Y, 0.07);
    s.taper(
        [122, 112, 104],
        [p.x, p.y, 1.3, 1.],
        at.y - 3.3,
        at.y - 2.1,
        [1.7, 1.3],
    );
    if full {
        s.block([212, 214, 204], [p.x, p.y, 1.4, 1.], at.y - 2.2, at.y - 1.8);
    }
}
