//! Two places made by a lot of patience and by none at all.
use super::*;

const CLAY: Colour = [198, 158, 116];
const DARK_SAND: Colour = [142, 116, 94];
const ASH: Colour = [150, 112, 84];
const CINDER: Colour = [98, 84, 76];

/// How high the clay stands at `p`. The ridges run along `x`.
fn kalut(p: Vec2) -> f32 {
    let mut high = 0_f32;
    for i in 0..7 {
        let z = -204. + 68. * i as f32 + 9. * (0.013 * p.x + i as f32).sin();
        let d = (p.y - z).abs();
        let k = i as f32 * 1.7;
        let lump = 0.52 + 0.3 * (0.021 * p.x + k).sin() + 0.18 * (0.047 * p.x + 2.3 * k).sin();
        let w = 15. + 12. * lump;
        let top = 58. * lump.max(0.);
        high = high.max(top * (2.1 * (1. - d / w)).clamp(0., 1.));
    }
    // There's one wide bit, where people stop. The wind took its time over that.
    let street = ease(13., 24., (p.y - 38.).abs()).max(ease(50., 84., p.x.abs()));
    high.min(54.) * street
}

/// The kaluts: the wind's been going the same way for a very long time, and it's made streets.
pub(super) fn kaluts(s: &mut Site) {
    let phase = s.phase.unwrap_or("hot");
    let half = [330., 262.];
    s.land(
        Vec2::from(half),
        [96, 88],
        |p| {
            let k = rim(p, half);
            LOW * (2. * k - 1.) + k * kalut(p)
        },
        |p, _| {
            let y = kalut(p);
            ((p / Vec2::from(half)).length() < 1.).then(|| {
                if y < 2. {
                    DARK_SAND
                } else {
                    // Layers. It was a lake, and this was the bottom of it.
                    tone(CLAY, [-14, 6, -4, 12][(y / 7.) as usize % 4])
                }
            })
        },
    );
    // One of them's got to be the tallest.
    s.taper(CLAY, [0., -2., 44., 24.], 0., 40., [30., 13.]);
    s.taper(tone(CLAY, 8), [0., -2., 30., 13.], 39.8, 57., [24., 6.]);
    match phase {
        "caravan" => {
            for i in 0..9 {
                let load = [[176, 74, 58], [92, 108, 138], [206, 172, 106]][i % 3];
                let p = Vec2::new(-34. + 5.4 * i as f32, 35. + 1.4 * (i as f32).sin());
                camel(s, p, 0.1, LOW, Some(load));
            }
            folk(s, &[(15., 37.), (-20., 37.4), (-39., 36.)], LOW);
        }
        "hot" => {
            for i in 0..5 {
                let p = Vec2::new(-24. + 9. * i as f32, 33. + 3. * odd(i));
                tent(s, [226, 206, 168], p, LOW, 2.4);
            }
            // The fire's for light. Nobody's cold.
            s.block([92, 66, 52], [-4., 42., 1.6, 0.4], LOW - 0.1, LOW + 0.3);
            s.post(
                [236, 142, 52],
                Vec2::new(-4., 42.),
                &[(0.5, LOW + 0.2), (0.3, LOW + 0.8), (0., LOW + 1.4)],
                6,
            );
            folk(
                s,
                &[(-7., 42.), (-5., 44.6), (-1.4, 43.), (-2.4, 39.8)],
                LOW,
            );
        }
        _ => {}
    }
}

/// How high the crater's ring stands at `p`. It's much higher on one side, since there was a wind that day.
fn wall(p: Vec2) -> f32 {
    let r = p.length();
    let way = p.y / r.max(1.);
    let v = p.to_angle();
    let top = 66. + 44. * way + 5. * (5. * v).sin();
    let top = top.min(108.);
    if r < 440. {
        6. + (top - 6.) * ease(330., 440., r).powf(1.4)
    } else {
        // Gullies, all down the outside.
        let gully = 0.09 * (26. * v).sin() * ease(440., 500., r);
        top * (1. - ease(440., 660., r)) * (1. - gully)
    }
}

/// Cerro Colorado: hot rock met wet ground, once, and this is how it went.
pub(super) fn crater(s: &mut Site) {
    let phase = s.phase.unwrap_or("walk");
    let half = [680., 680.];
    s.land(
        Vec2::from(half),
        [96, 96],
        |p| {
            let k = rim(p, half);
            LOW * (2. * k - 1.) + k * wall(p)
        },
        |p, steep| {
            let r = p.length();
            (r < 680.).then(|| {
                if r < 300. {
                    tone(CINDER, 34)
                } else if p.y > 60. && r > 420. || steep > 0.8 {
                    tone(ASH, if steep > 0.5 { -8 } else { 8 })
                } else {
                    CINDER
                }
            })
        },
    );
    // A pale patch in the middle, where the rain ends up when there is any.
    s.polygon([206, 186, 154], &ring([62., 34.], 5), 2., 8.2);
    for i in 0..s.steps(46, 20, 0) {
        let p = Vec2::from_angle(TAU * odd(i)) * (60. + 260. * odd(i + 60).sqrt());
        cactus(
            s,
            p,
            6.5 + 3. * ease(300., 340., p.length()),
            4. + 5. * odd(i + 120),
        );
    }
    match phase {
        "moon" => {
            // Four people who are practising for being on the Moon. They've got hammers.
            folk(s, &[(70., 22.), (76., 27.), (81., 18.), (88., 25.)], 6.9);
            s.block([206, 208, 204], [74., 14., 2.2, 1.2], 6.4, 7.6);
            s.rod(
                [206, 208, 204],
                Vec3::new(79., 6.6, 13.),
                Vec3::new(79., 9.4, 13.),
                0.06,
            );
            s.block([206, 92, 62], [79.6, 13., 1.2, 0.06], 8.5, 9.4);
        }
        "walk" => {
            let y = |p: Vec2| wall(p) + LOW;
            let way = [(-20., 446.), (-12., 445.), (3., 444.), (12., 446.)];
            for (x, z) in way {
                let p = Vec2::new(x, z);
                folk(s, &[(x, z)], y(p) - 1.2);
            }
            s.block(OAK, [24., 442., 0.3, 0.3], 100., 110.4);
            s.block([72, 112, 82], [24., 442., 2.6, 0.14], 109.4, 110.8);
        }
        _ => {}
    }
}

/// A saguaro, saying hello or stop.
fn cactus(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let c = [96, 128, 84];
    s.post(
        c,
        p,
        &[(0.34, lo - 0.6), (0.36, lo + 0.9 * h), (0., lo + h)],
        7,
    );
    for (d, y) in [(-1., 0.4), (1., 0.52)] {
        let q = p + Vec2::X * 1.1 * d;
        s.beam(c, point(p, lo + y * h), point(q, lo + y * h), 0.2);
        s.post(
            c,
            q,
            &[
                (0.24, lo + y * h - 0.2),
                (0.22, lo + (y + 0.3) * h),
                (0., lo + (y + 0.34) * h),
            ],
            6,
        );
    }
}
