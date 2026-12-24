//! Kaya Kinondo, a wood by the sea that has never been cut because people once lived inside it and
//! their elders look after it still. The path goes through gates of posts to a clearing.
//!
//! `+x` is east, `+z` south. The graves and their posts are left out, as the elders ask of visitors.
use super::*;

/// The path from the edge of the wood to the clearing, and out again.
const PATH: [[f32; 2]; 7] = [
    [62., -26.],
    [44., -20.],
    [30., -8.],
    [15., -3.],
    [-15., 4.],
    [-32., 14.],
    [-60., 18.],
];

pub(super) fn wood(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    for i in 0..s.steps(210, 170, 90) {
        let t = ((i as f32 + 6.) / 216.).sqrt();
        let p = Vec2::from_angle(2.4 * i as f32) * 62. * t;
        let near = PATH.windows(2).any(|w| {
            let (a, b): (Vec2, Vec2) = (w[0].into(), w[1].into());
            let u = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
            p.distance(a.lerp(b, u)) < 3.4
        });
        if near || p.length() < 19. {
            continue;
        }
        giant(s, p, 0., 11. + 11. * spread(i * 7 + 3));
    }
    for k in [1, 2, 5] {
        let (a, b): (Vec2, Vec2) = (PATH[k].into(), PATH[k - 1].into());
        gate(s, a, a - b, stage != "left");
    }
    // The fig and the baobab on either side of the elders' house.
    giant(s, Vec2::new(-11., -12.), 0., 24.);
    baobab(s, point(Vec2::new(12., 11.), 0.), 17., 2.4, true);
    match stage {
        "built" => {
            dome(s, Vec2::ZERO, 5.2);
            for i in 0..9 {
                let p = radial(i, 9) * 14.6;
                if p.distance(Vec2::new(-11., -12.)) > 5. && p.distance(Vec2::new(12., 11.)) > 5.5 {
                    dome(s, p, 2.7);
                }
            }
        }
        "left" => {}
        // A bench of logs for people who come to listen.
        _ => {
            for i in 0..5 {
                let p = radial(i + 1, 9) * 6.5;
                let way = p.normalize().perp() * 1.5;
                s.rod(POLE, point(p - way, 0.45), point(p + way, 0.45), 0.24);
            }
        }
    }
}

/// Posts with a bar over them, and stones at their feet.
fn gate(s: &mut Site, p: Vec2, way: Vec2, whole: bool) {
    let side = way.normalize().perp() * 1.5;
    for e in [-1., 1.] {
        let q = p + side * e;
        for k in 0..3 {
            let r = q + side * 0.28 * e * k as f32;
            s.rod(POLE, point(r, 0.), point(r, 2.6 - 0.2 * k as f32), 0.13);
        }
        s.boulder(CORAL, q + side * 0.9 * e, 0., 0.7);
    }
    if whole {
        s.rod(
            POLE,
            point(p - side * 1.2, 2.45),
            point(p + side * 1.2, 2.45),
            0.12,
        );
    }
}

/// A house like a haystack: grass from the ground to the top.
fn dome(s: &mut Site, p: Vec2, r: f32) {
    let n = s.steps(16, 10, 7);
    let line = [
        (r, 0.),
        (0.97 * r, 0.42 * r),
        (0.76 * r, 0.86 * r),
        (0.4 * r, 1.14 * r),
        (0., 1.26 * r),
    ];
    s.post(STRAW, p, &line, n);
    let out = (-p).normalize_or(Vec2::X);
    s.panel(DUSK, p + out * r * 0.985, out, [1.1, 1.3], 0.);
}
