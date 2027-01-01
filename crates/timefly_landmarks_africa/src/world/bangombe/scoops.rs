//! Two places where there's a hole and it matters what's in it.
use super::*;

/// Bangombe. It's a reactor. Nobody built it. The ground had all the bits, and some water got in, and it went on for thousands and thousands of years. `+z` is downhill.
pub(super) fn reactor(s: &mut Site) {
    let found = s.phase == Some("found");
    let half = [104., 92.];
    let cut = |p: Vec2| ((p - Vec2::new(4., 2.)) / Vec2::new(26., 15.)).length();
    let high = |p: Vec2| {
        let hill = LOW + 2. + 9. * ease(40., -60., p.y) + 0.6 * slow(p, 0.05);
        let floor = LOW + 1.4;
        hill + (floor - hill).min(0.) * ease(1.12, 0.86, cut(p))
    };
    ground(s, half, [110, 98], high, |p, _, steep| {
        let sandy = if steep > 0.5 {
            [172, 96, 66]
        } else {
            [196, 146, 104]
        };
        mix(sandy, lush(p), ease(1.02, 1.16, cut(p)))
    });
    // The black bit's it. It's only as big as a bus. It's off. It's been off for nearly two thousand million years.
    let y = LOW + 1.4;
    let p = Vec2::new(4., -9.);
    s.taper(
        [46, 42, 44],
        [p.x, p.y, 15., 4.],
        y - 0.5,
        y + 1.5,
        [9., 2.6],
    );
    s.taper(
        [146, 72, 52],
        [p.x, p.y - 0.8, 19., 4.],
        y - 0.6,
        y + 2.2,
        [12., 2.],
    );
    if found {
        for (k, p) in [Vec2::new(-34., -20.), Vec2::new(30., -28.)]
            .into_iter()
            .enumerate()
        {
            drill(s, p, high(p), k);
        }
        for i in 0..5 {
            let p = Vec2::new(-24. + 4. * i as f32, 34.);
            let y = high(p);
            s.block([172, 134, 86], [p.x, p.y, 1.2, 7.], y - 0.3, y + 0.62);
            for k in 0..2 {
                let x = p.x - 0.25 + 0.5 * k as f32;
                s.rod(
                    [[122, 112, 108], [62, 58, 60]][(i + k) % 2],
                    Vec3::new(x, y + 0.66, p.y - 3.2),
                    Vec3::new(x, y + 0.66, p.y + 3.2),
                    0.14,
                );
            }
        }
        folk(
            s,
            &[(-16., 29.), (-14.6, 29.6), (-9., 30.)],
            high(Vec2::new(-14., 29.)),
        );
        folk(s, &[(0., 3.), (2., 4.), (7., 2.)], y);
    } else {
        for [a, b] in sides([4., 2., 72., 48.]) {
            let n = ((b - a).length() / 4.) as usize;
            for k in 0..n {
                let p = a.lerp(b, k as f32 / n as f32);
                let q = a.lerp(b, (k + 1) as f32 / n as f32);
                let (u, v) = (high(p), high(q));
                s.block([142, 142, 138], [p.x, p.y, 0.14, 0.14], u - 0.4, u + 1.8);
                if s.near() {
                    for h in [0.8, 1.6] {
                        s.rod(
                            [162, 162, 158],
                            Vec3::new(p.x, u + h, p.y),
                            Vec3::new(q.x, v + h, q.y),
                            0.04,
                        );
                    }
                }
            }
        }
        folk(
            s,
            &[(8., 30.), (9.6, 30.4), (11., 30.)],
            high(Vec2::new(9., 30.)),
        );
    }
    wood(s, half, 90, 13., high, |p| {
        p.x.abs() < 46. && p.y > -36. && p.y < 46. || p.y > 30. && p.x.abs() < 56.
    });
}

/// A thing for making a very long thin hole and pulling the hole out to look at.
fn drill(s: &mut Site, p: Vec2, y: f32, i: usize) {
    let c: Colour = [[206, 162, 62], [186, 92, 62]][i % 2];
    s.block(c, [p.x + 2.6, p.y, 4., 2.2], y + 0.5, y + 2.1);
    for (x, z) in [(1., -1.), (4.2, -1.), (1., 1.), (4.2, 1.)] {
        s.block([62, 60, 60], [p.x + x, p.y + z, 0.9, 0.5], y - 0.2, y + 0.7);
    }
    let top = Vec3::new(p.x, y + 9., p.y);
    for (x, z) in [(-1.8, -1.6), (-1.8, 1.6), (1.8, 0.)] {
        s.rod(c, Vec3::new(p.x + x, y - 0.1, p.y + z), top, 0.13);
    }
    s.rod([172, 172, 170], Vec3::new(p.x, y - 0.3, p.y), top, 0.1);
    folk(s, &[(p.x - 3., p.y), (p.x + 1., p.y + 2.6)], y);
}

/// The Bateke plateau. It's all sand under there, with a lid of grass on, and here the lid's come off. `+x` is the way out.
pub(super) fn bateke(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [170., 150.];
    // How far you are into the scoop. One's the edge.
    let edge = |p: Vec2| {
        let q = if p.x > 0. {
            Vec2::new(0.42 * p.x, p.y * (1. + 0.0016 * p.x))
        } else {
            p
        };
        let a = q.to_angle();
        q.length() / (62. + 5. * (7. * a).sin() + 3. * (17. * a + 1.).sin())
    };
    let high = |p: Vec2| {
        let wall = ease(0.8, 1.04, edge(p));
        LOW + 1.2 + 5. * ease(0.1, 0.8, edge(p)) + 30. * wall + 0.8 * slow(p, 0.03) * wall
    };
    ground(s, half, [128, 114], high, |p, y, steep| {
        let t = (y - LOW) / 34.;
        let bands = mix(
            [242, 214, 186],
            [206, 116, 82],
            0.55 - 0.5 * t + 0.6 * slow(p, 0.05),
        );
        let top = mix(dry(p), [146, 156, 84], 0.3);
        let grass = mix(litter(p), top, ease(0.6, 0.94, t));
        mix(grass, bands, ease(0.45, 0.9, steep))
    });
    for i in 0..11 {
        // Bits that got left behind when the rest fell in. They look like they're queueing.
        let v = Vec2::from_angle(1.2 + 0.38 * i as f32);
        let p = v * (44. + 4. * odd(i));
        let y = high(p);
        let h = 9. + 9. * odd(i + 4);
        s.post([236, 196, 162], p, &[(4., y - 2.), (2.6, y + 0.5 * h)], 8);
        s.post(
            [206, 122, 88],
            p,
            &[(2.6, y + 0.5 * h), (1.7, y + 0.8 * h), (0.4, y + h)],
            8,
        );
    }
    for i in 0..s.steps(120, 80, 40) {
        let p = Vec2::new(-26. + 150. * odd(i + 50), 88. * (odd(i + 350) - 0.5));
        if edge(p) < 0.66 && p.length() > 8. && (p / Vec2::from(half)).length() < 0.8 {
            bush(s, p, high(p), 9. + 5. * odd(i), i);
        }
    }
    for i in 0..14 {
        let p = Vec2::new(-130. + 70. * odd(i), -60. + 120. * odd(i + 20));
        if edge(p) > 1.2 && (p / Vec2::from(half)).length() < 0.8 {
            bush(s, p, high(p), 3.5 + 2. * odd(i + 3), i);
        }
    }
    let p = Vec2::new(-80., 4.);
    if now {
        folk(s, &[(-79., 2.), (-78., 4.), (-80., 6.)], high(p));
    } else {
        for i in 0..6 {
            let p = Vec2::new(-104. + 14. * odd(i), -20. + 9. * i as f32);
            let b = Beast {
                coat: [146, 82, 52],
                size: [1.8, 1.2, 0.7],
                horns: 0.4,
            };
            beast(s, b, p, odd(i), high(p));
        }
    }
}
