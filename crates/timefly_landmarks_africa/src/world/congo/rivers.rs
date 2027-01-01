//! A wood next to some water going down, water going round, and a mountain that's mostly iron.
use super::*;

const BROWN: Colour = [112, 86, 62];

/// The wood beside Kongou Falls, where you can hear them and you can't see them. The falls are off to the east.
pub(super) fn kongou(s: &mut Site) {
    let phase = s.phase.unwrap_or("camp");
    let half = [70., 60.];
    let high = |p: Vec2| 1. + 0.7 * (0.06 * p.x + 1.).sin() * (0.07 * p.y).cos();
    // There's a way through to the river. The elephants did it, and then everybody else used it.
    let path = |p: Vec2| (p.y - 7. * (0.06 * p.x).sin()).abs() + 40. * ease(4., -4., p.x);
    let glade = |p: Vec2| (p / Vec2::new(24., 19.)).length();
    ground(s, half, [70, 60], high, |p, _, _| {
        if path(p) < 2. || glade(p) < 0.9 {
            BROWN
        } else {
            FLOOR
        }
    });
    forest(
        s,
        half,
        130,
        |p| high(p) + 0.4,
        |p| path(p) < 4. || glade(p) < 1.3,
    );
    let y = high(Vec2::ZERO) + 0.5;
    if phase == "quiet" {
        elephant(s, Vec2::new(18., 4.), 0.2, y, 0.8);
        elephant(s, Vec2::new(12., 3.), 0.2, y, 0.45);
        for i in 0..6 {
            // Red river hogs. They're orange, and they've got whiskers on their ears.
            let p = Vec2::new(-14. + 3.4 * i as f32, -8. + 3. * odd(i + 41));
            let hog = Beast {
                coat: [202, 102, 46],
                size: [1.2, 0.8, 0.5],
                horns: 0.,
            };
            beast(s, hog, p, 0.4 + odd(i + 51), y);
        }
        return;
    }
    for (x, z) in [(-13., -9.), (0., -12.), (13., -9.)] {
        let y = high(Vec2::new(x, z)) + 0.5;
        s.block([158, 124, 84], [x, z, 6., 5.], y - 0.9, y + 2.4);
        s.ridged(THATCH, [x, z, 8., 7.], y + 2.3, 1.8);
        s.block([62, 50, 42], [x, z + 2.5, 1.1, 0.2], y - 0.2, y + 1.9);
    }
    // That's breakfast. Everybody's shouting, and it's only about the jam.
    s.block(OAK, [0., 5., 7., 1.1], y + 0.66, y + 0.8);
    for x in [-3., 3.] {
        s.block(OAK, [x, 5., 0.2, 0.9], y - 0.4, y + 0.7);
    }
    for z in [3.9, 6.1] {
        s.block(OAK, [0., z, 7., 0.4], y - 0.4, y + 0.42);
    }
    folk(
        s,
        &[(-2., 3.4), (1.6, 3.4), (-0.4, 6.7), (2.6, 6.7), (10., 1.)],
        y,
    );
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
