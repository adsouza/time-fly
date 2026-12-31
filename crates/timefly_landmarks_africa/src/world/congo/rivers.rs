//! Water going down, water going round, and a mountain that's mostly iron.
use super::*;

const BROWN: Colour = [112, 86, 62];

/// How high the river bed is at Kongou, coming down a stair at a time towards `-x`, and which step it is.
fn stair(p: Vec2) -> f32 {
    let lip = |x: f32, k: f32| x + 9. * (0.05 * p.y + k).sin() + 5. * (0.13 * p.y + 2. * k).cos();
    9. * ease(lip(-34., 0.), lip(-34., 0.) + 3., p.x)
        + 11. * ease(lip(12., 1.7), lip(12., 1.7) + 3., p.x)
        + 7. * ease(lip(52., 3.1), lip(52., 3.1) + 3., p.x)
}

/// Kongou Falls on the Ivindo, where one river turns into about nine. `-x` is downstream.
pub(super) fn kongou(s: &mut Site) {
    let phase = s.phase.unwrap_or("camp");
    let isles: [(f32, f32, f32, f32); 7] = [
        (22., -34., 26., 9.),
        (30., 4., 30., 8.),
        (20., 38., 24., 9.),
        (-14., -14., 17., 7.),
        (-10., 22., 18., 7.),
        (84., -18., 26., 9.),
        (86., 26., 24., 9.),
    ];
    let isle = |p: Vec2| {
        isles
            .iter()
            .map(|&(x, z, l, w)| ((p - Vec2::new(x, z)) / Vec2::new(l, w)).length())
            .fold(f32::MAX, f32::min)
    };
    let bank = |p: Vec2| p.y.abs() - 62. - 5. * (0.06 * p.x).sin();
    let high = |p: Vec2| stair(p) + 2.4 * ease(1.1, 0.8, isle(p)).max(ease(-1., 6., bank(p)));
    ground(s, [170., 124.], [140, 104], high, |p, _, steep| {
        if isle(p) < 1. || bank(p) > 1. {
            FLOOR
        } else if steep > 0.5 {
            [234, 236, 230]
        } else if stair(p) < 1. && p.x > -66. {
            [196, 188, 168]
        } else {
            BROWN
        }
    });
    forest(
        s,
        [170., 124.],
        190,
        |p| high(p) + 0.4,
        |p| bank(p) < 5. && isle(p) > 0.86,
    );
    for (x, z, top, wide) in [
        (-30., -40., 9., 16.),
        (-24., 4., 9., 13.),
        (-32., 42., 9., 16.),
        (22., -16., 20., 12.),
        (12., 20., 20., 12.),
        (20., 56., 20., 9.),
    ] {
        s.waterfall(crate::world::falls::Fall {
            lip: Vec3::new(x, top + LOW, z),
            out: -Vec2::X,
            wide,
            drop: if top > 10. { 11. } else { 8.6 },
            throw: 4.,
        });
    }
    if phase == "camp" {
        for (x, z) in [(-44., -76.), (-36., -80.), (-28., -76.)] {
            let p = Vec2::new(x, z);
            let y = high(p) + 0.5;
            s.block([158, 124, 84], [x, z, 6., 5.], y - 0.6, y + 2.4);
            s.ridged(THATCH, [x, z, 8., 7.], y + 2.3, 1.8);
        }
        folk(
            s,
            &[(-46., -66.), (-44., -65.5)],
            high(Vec2::new(-45., -66.)) + 0.6,
        );
    }
}

/// Tiwai, an island in the Moa. `+z` is south.
pub(super) fn tiwai(s: &mut Site) {
    let phase = s.phase.unwrap_or("again");
    let shore = |p: Vec2| {
        let e = (p - Vec2::new(10., 34.)) / Vec2::new(112., 66.);
        e.length() + 0.06 * (4. * e.to_angle()).sin()
    };
    let far = |p: Vec2| -72. - 5. * (0.05 * p.x).sin() - p.y;
    let high = |p: Vec2| 2.55 * ease(1., 0.92, shore(p)).max(ease(0., 7., far(p))) - 0.05;
    ground(s, [170., 130.], [100, 76], high, |p, y, _| {
        if y < 0.4 {
            BROWN
        } else if y < 2. && shore(p) < 1.1 {
            [222, 204, 158]
        } else {
            FLOOR
        }
    });
    let camp = |p: Vec2| (p / Vec2::new(34., 17.)).length() < 1.;
    let open = phase != "quiet";
    forest(
        s,
        [170., 130.],
        170,
        |p| high(p) + 0.4,
        |p| high(p) < 2.2 || open && camp(p),
    );
    // A pygmy hippo: a hippo that's been told there isn't room.
    let p = Vec2::new(-46., -19.);
    let y = high(p).max(0.) + LOW - 0.1;
    beast(
        s,
        Beast {
            coat: [72, 66, 68],
            size: [1.5, 0.8, 0.7],
            horns: 0.,
        },
        p,
        2.6,
        y,
    );
    // Monkeys, all eleven sorts, one of each.
    for i in 0..11 {
        let c = [[42, 40, 42], [152, 82, 52], [124, 118, 112]][i % 3];
        let p = Vec2::new(-40. + 8. * i as f32, 24. + 5. * odd(i));
        ape(s, p, TAU * odd(i + 3), high(p) + 0.6, 0.4, c);
    }
    let g = high(Vec2::ZERO) + LOW - 0.1;
    match phase {
        "station" => {
            for (x, z) in [(-14., 3.), (4., -4.), (18., 5.)] {
                s.block([206, 186, 148], [x, z, 11., 6.], g - 0.6, g + 2.7);
                s.ridged([152, 156, 152], [x, z, 13., 8.], g + 2.6, 2.);
            }
            folk(s, &[(-4., 7.), (-2., 8.), (9., 3.)], g);
            boat(s, Vec2::new(-6., -48.));
        }
        "again" => {
            for i in 0..6 {
                let [x, z] = [-19. + 14. * (i % 3) as f32, -4. + 11. * (i / 3) as f32];
                s.block([158, 124, 84], [x, z, 7., 6.], g - 0.4, g + 0.4);
                for (u, v) in [(-3., -2.6), (3., -2.6), (3., 2.6), (-3., 2.6)] {
                    s.block(OAK, [x + u, z + v, 0.2, 0.2], g, g + 3.4);
                }
                tent(s, [92, 132, 92], Vec2::new(x, z), g + 0.4);
                s.ridged(THATCH, [x, z, 8.4, 7.4], g + 3.3, 2.);
            }
            folk(s, &[(-12., 1.6), (2., 2.), (24., 3.), (25.6, 4.)], g);
            boat(s, Vec2::new(-6., -48.));
            boat(s, Vec2::new(4., -44.));
        }
        _ => {}
    }
}

fn boat(s: &mut Site, p: Vec2) {
    s.placed(p, 0.3, |s| {
        s.taper(
            [172, 82, 62],
            [0., 0., 7., 1.2],
            LOW - 0.2,
            LOW + 0.6,
            [8.4, 1.6],
        );
        folk(s, &[(-2., 0.), (1.4, 0.)], LOW + 0.3);
    });
}

/// The top of Mount Nimba: a long thin ridge made of iron, with grass on. `+x` is north-east along it.
pub(super) fn nimba(s: &mut Site) {
    let phase = s.phase.unwrap_or("holes");
    let slice = |p: Vec2| ((p - Vec2::new(78., 24.)) / Vec2::new(42., 22.)).length() < 1.;
    let high = |p: Vec2| {
        let crest = 9. * (0.022 * p.x).sin() + 4. * (0.05 * p.x).cos();
        let top = 62. - 0.0009 * p.x * p.x + 5. * (0.034 * p.x + 1.).sin();
        let spur = 1. + 0.16 * (0.07 * p.x).sin();
        let bench = if phase == "holes" && slice(p) && p.y > crest {
            // Somebody's had a slice.
            let y = top - 0.72 * (p.y - crest);
            2. * (y / 7.).floor() - 2. * y / 7.
        } else {
            0.
        };
        (top - 0.72 * spur * (p.y - crest).abs() + bench).max(0.)
    };
    ground(s, [230., 118.], [140, 84], high, |p, y, steep| {
        if phase == "holes" && slice(p) && y > 8. {
            [172, 92, 66]
        } else if y < 26. {
            [84, 112, 66]
        } else if steep > 0.72 && (0.3 * p.x).sin() * (0.27 * p.y).cos() > 0.3 {
            [112, 92, 86]
        } else {
            [142, 156, 84]
        }
    });
    for i in 0..s.steps(150, 90, 36) {
        let x = -180. + 360. * odd(i + 5);
        let side = if i % 2 == 0 { 1. } else { -1. };
        let p = Vec2::new(x, side * (52. + 44. * odd(i + 205)));
        let y = high(p);
        let cut = phase == "holes" && slice(p);
        if (p / Vec2::new(230., 118.)).length() < 0.8 && y < 26. && !cut {
            giant(s, p, y - 0.2, 11. + 8. * odd(i + 405), i);
        }
    }
    // The toads have their babies ready-made. They're two centimetres long, so these are the idea of them.
    if s.near() {
        for i in 0..12 {
            let p = Vec2::new(-16. + 2.2 * i as f32, 1. + 4. * odd(i));
            let y = high(p) + LOW - 0.2;
            s.boulder([176, 112, 62], p, y + 0.1, 0.22);
        }
    }
    if phase == "holes" {
        for (x, z) in [(64., 10.), (92., 14.)] {
            let p = Vec2::new(x, z);
            let y = high(p) + LOW - 0.1;
            for (u, v) in [(-1.6, -1.2), (1.6, -1.2), (0., 1.8)] {
                s.beam(
                    [226, 172, 62],
                    Vec3::new(x + u, y - 0.6, z + v),
                    Vec3::new(x, y + 8., z),
                    0.12,
                );
            }
            s.rod(
                [112, 112, 112],
                Vec3::new(x, y - 0.4, z),
                Vec3::new(x, y + 7.8, z),
                0.1,
            );
            folk(s, &[(x + 2.6, z), (x - 2.4, z + 1.)], y);
        }
    } else {
        for (x, k) in [(20., 0.7), (22.4, 0.7), (24., 0.36)] {
            let p = Vec2::new(x, 6.);
            ape(s, p, 1.6, high(p) + 0.5, k, [52, 48, 48]);
        }
    }
}
