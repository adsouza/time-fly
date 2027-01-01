//! Clearings, which nobody cleared. The animals keep them open by standing in them.
use super::*;

const SEDGE: Colour = [132, 158, 82];
const SAND: Colour = [206, 188, 146];

/// A bai at Odzala, where the gorillas eat the lawn. `+x` is east.
pub(super) fn odzala(s: &mut Site) {
    let phase = s.phase.unwrap_or("few");
    let open = |p: Vec2| {
        let a = p.to_angle();
        p.length() / (56. + 9. * (2. * a).sin() + 5. * (3. * a + 1.).cos())
    };
    let brook = |p: Vec2| (p.y - 7. * (0.06 * p.x).sin()).abs();
    ground(
        s,
        [130., 116.],
        [80, 72],
        |_| 0.,
        |p, _, _| match open(p) {
            d if d > 1. => FLOOR,
            _ if brook(p) < 3.4 => [112, 122, 98],
            _ => SEDGE,
        },
    );
    forest(s, [130., 116.], 150, |_| LOW, |p| open(p) < 1.08);
    let y = LOW - 0.1;
    let families = if phase == "few" { 1 } else { 5 };
    for f in 0..families {
        let c = Vec2::from_angle(1.3 * f as f32 + 0.5) * 30.;
        ape(s, c, TAU * odd(f), y, 1., [168, 168, 170]);
        let n = if phase == "few" { 4 } else { 7 };
        for i in 0..n {
            let p = c + Vec2::from_angle(0.9 * i as f32) * (3. + 4. * odd(i + 10 * f));
            let k = if i % 3 == 2 { 0.36 } else { 0.72 };
            ape(s, p, TAU * odd(i + 31 * f), y, k, [52, 48, 48]);
        }
    }
    let buffalo = Beast {
        coat: [142, 78, 52],
        size: [1.9, 1.15, 0.8],
        horns: 0.3,
    };
    for i in 0..7 {
        let p = Vec2::new(-34. + 4. * i as f32, -14. - 6. * odd(i + 5));
        beast(s, buffalo, p, TAU * odd(i + 40), y);
    }
}

/// Dzanga Bai. The stream runs along `x` and the platform's at the west end.
pub(super) fn dzanga(s: &mut Site) {
    let phase = s.phase.unwrap_or("platform");
    let open = |p: Vec2| {
        let e = p / Vec2::new(150., 62.);
        e.length() * (1. + 0.08 * (5. * e.to_angle()).sin())
    };
    let brook = |p: Vec2| (p.y - 13. * (0.026 * p.x).sin()).abs();
    ground(
        s,
        [210., 128.],
        [116, 74],
        |p| 0.7 * ease(3., 10., brook(p)) * ease(1.1, 0.9, open(p)),
        |p, _, _| match open(p) {
            d if d > 1. => FLOOR,
            _ if brook(p) < 5. => [148, 140, 108],
            _ if (0.09 * p.x).sin() * (0.12 * p.y).cos() > 0.45 => SEDGE,
            _ => SAND,
        },
    );
    forest(s, [210., 128.], 200, |_| LOW, |p| open(p) < 1.07);
    for i in 0..s.steps(64, 40, 0) {
        let a = Vec2::from_angle(TAU * odd(i + 2)) * Vec2::new(122., 46.);
        let p = a * odd(i + 82).sqrt();
        let k = if i % 3 == 0 {
            0.42
        } else {
            0.62 + 0.2 * odd(i + 162)
        };
        // The forest ones are smaller, and rounder about the ears.
        elephant(s, p, TAU * odd(i + 242), LOW + 0.4, k);
    }
    if phase == "platform" {
        for x in [-134., -128.] {
            for z in [-7., 0., 7.] {
                s.block(OAK, [x, z, 0.4, 0.4], 0.3, LOW + 7.);
            }
        }
        s.block(OAK, [-131., 0., 8., 16.], LOW + 6.8, LOW + 7.1);
        s.block(OAK, [-127.1, 0., 0.14, 16.], LOW + 8., LOW + 8.16);
        for z in [-7.8, 7.8] {
            for x in [-134.8, -127.2] {
                s.block(OAK, [x, z, 0.24, 0.24], LOW + 7., LOW + 10.);
            }
        }
        s.hipped(THATCH, [-131., 0., 10., 18.], [LOW + 9.8, LOW + 12.8]);
        for z in [-0.5, 0.5] {
            s.rod(
                OAK,
                Vec3::new(-139., 0.5, z),
                Vec3::new(-135., LOW + 7., z),
                0.09,
            );
        }
        folk(s, &[(-128.4, -3.), (-128.6, 0.), (-129.6, 2.)], LOW + 7.1);
    }
}

/// Lopé, where the forest stops for no reason and there's a hill with grass on. `+x` is east.
pub(super) fn lope(s: &mut Site) {
    let phase = s.phase.unwrap_or("study");
    let high = |p: Vec2| {
        let d = ((p - Vec2::new(-20., -44.)) / Vec2::new(86., 52.)).length();
        34. * (1. - ease(0., 1.05, d)) + 1.6 * (0.06 * p.x).sin() * (0.07 * p.y).cos() + 1.6
    };
    // The trees go along the wet bit.
    let gallery = |p: Vec2| (p.y - 46. - 12. * (0.035 * p.x).sin()).abs() < 19.;
    ground(s, [170., 130.], [92, 70], high, |p, y, _| {
        if gallery(p) {
            FLOOR
        } else if y > 22. {
            [168, 158, 98]
        } else {
            [146, 158, 86]
        }
    });
    for i in 0..s.steps(110, 70, 30) {
        let x = -130. + 260. * odd(i + 6);
        let z = 46. + 12. * (0.035 * x).sin() + 36. * odd(i + 206) - 18.;
        let p = Vec2::new(x, z);
        if (p / Vec2::new(170., 130.)).length() < 0.84 && !(p.x.abs() < 14. && p.y < 44.) {
            giant(s, p, high(p) + 0.3, 10. + 10. * odd(i + 406), i);
        }
    }
    // Rocks with rings on them.
    for i in 0..9 {
        let p = Vec2::new(26. + 7. * (i % 3) as f32, 2. + 5. * (i / 3) as f32);
        let y = high(p) + 0.4;
        s.boulder([112, 104, 98], p, y, 1.7);
        if s.near() && phase != "quiet" {
            for (r, c) in [(0.62, LIME), (0.46, [112, 104, 98]), (0.28, LIME)] {
                s.post(
                    c,
                    p,
                    &[
                        (r, y + 1.),
                        (r, y + 1.78 - 0.1 * r),
                        (0., y + 1.8 - 0.1 * r),
                    ],
                    10,
                );
            }
        }
    }
    // The biggest crowd of monkeys anywhere, all in make-up.
    for i in 0..s.steps(90, 50, 0) {
        let p = Vec2::new(-44. + 60. * odd(i + 1), 12. + 14. * odd(i + 91));
        let y = high(p) + LOW - 0.1;
        let coat = [112, 104, 76];
        beast(
            s,
            Beast {
                coat,
                size: [0.8, 0.62, 0.34],
                horns: 0.,
            },
            p,
            0.4 * odd(i + 181) - 0.2,
            y,
        );
        if s.near() && i % 4 == 0 {
            let turn = Vec2::from_angle(0.4 * odd(i + 181) - 0.2);
            let nose = p + turn * 0.66;
            s.block(
                [206, 62, 56],
                [nose.x, nose.y, 0.1, 0.1],
                y + 0.54,
                y + 0.72,
            );
            let tail = p - turn * 0.42;
            s.block(
                [122, 132, 206],
                [tail.x, tail.y, 0.1, 0.2],
                y + 0.36,
                y + 0.6,
            );
        }
    }
    match phase {
        "carve" => {
            let p = Vec2::new(30., 18.);
            folk(s, &[(30., 18.), (37., 15.)], high(p) + LOW - 0.1);
            for (x, z) in [(52., 12.), (60., 18.), (64., 8.)] {
                let p = Vec2::new(x, z);
                hut(s, p, high(p) + LOW - 0.1, 2.4);
            }
        }
        "study" => {
            let y = high(Vec2::new(-4., 24.)) + LOW - 0.1;
            folk(s, &[(8., 24.), (10., 23.)], y);
            for (x, z) in [(56., 12.), (70., 10.)] {
                let y = high(Vec2::new(x, z)) + 0.4;
                s.block([172, 132, 92], [x, z, 10., 6.], y - 0.6, y + 3.);
                s.ridged([146, 152, 148], [x, z, 12., 8.], y + 2.9, 2.);
            }
        }
        _ => {}
    }
}
