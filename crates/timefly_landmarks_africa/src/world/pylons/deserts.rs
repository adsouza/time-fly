//! Two very dry places. One's got swimmers in it, and in the other one it rained.
use super::*;

/// The Cave of Swimmers: a hollow at the foot of a cliff. It looks out along `+z`.
pub(super) fn swimmers(s: &mut Site) {
    let phase = s.phase.unwrap_or("found");
    let wet = phase == "swim";
    let high = |p: Vec2| {
        let bulge = 5. * slow(Vec2::new(p.x, 0.), 0.07);
        let side = ease(9., 15., p.x.abs());
        let wall = 34.
            * ease(
                -9. + 12. * side + bulge * side,
                -19. + 9. * side + bulge * side,
                p.y,
            );
        let pond = 1.2
            * ease(
                1.,
                0.7,
                ((p - Vec2::new(6., 44.)) / Vec2::new(44., 16.)).length(),
            );
        LOW + 1.5 + wall + 1.2 * slow(p, 0.1) * ease(0., 14., p.y.abs()) - pond
    };
    ground(s, [104., 84.], [104, 84], high, |p, _, steep| {
        let low = if wet {
            if ((p - Vec2::new(6., 44.)) / Vec2::new(36., 12.5)).length() < 1. {
                WATER
            } else {
                mix([132, 156, 82], [172, 166, 102], 0.5 + 0.5 * slow(p, 0.1))
            }
        } else {
            mix([226, 192, 136], [206, 162, 112], 0.5 + 0.6 * slow(p, 0.07))
        };
        let band = if (0.9 * high(p)).sin() > 0.2 { 10 } else { -8 };
        mix(low, tone([176, 132, 96], band), 2.2 * steep - 0.4)
    });
    let y = LOW + 1.5;
    let c: Colour = [186, 142, 104];
    let light: Colour = [222, 188, 146];
    for d in [-1., 1.] {
        s.taper(c, [10.6 * d, -4., 7., 14.], y - 2., y + 9., [9., 12.]);
        s.boulder(tone(c, 8), Vec2::new(8.4 * d, 3.6), y - 0.6, 1.7);
    }
    s.taper(
        tone(c, -8),
        [0., -4.6, 20., 12.],
        y + 5.2,
        y + 31.,
        [27., 9.],
    );
    s.block(light, [0., -9., 17., 1.6], y - 1., y + 5.3);
    // They're swimming. There isn't any water. There was, when they were painted, and nobody's told them.
    let at = Vec3::new(0., y, -8.1);
    let red: Colour = [142, 66, 46];
    for i in 0..s.steps(13, 9, 5) {
        let (u, v) = (-6.6 + 1.05 * i as f32, 1.6 + 1.9 * odd(i + 5));
        s.patch(red, at, Vec2::Y, [u - 0.42, u + 0.3], [v, v + 0.16]);
        s.patch(red, at, Vec2::Y, [u + 0.34, u + 0.52], [v + 0.02, v + 0.2]);
        s.patch(red, at, Vec2::Y, [u + 0.1, u + 0.2], [v - 0.3, v]);
        s.patch(red, at, Vec2::Y, [u - 0.5, u - 0.4], [v - 0.24, v + 0.04]);
    }
    for i in 0..5 {
        let u = -5.6 + 2.7 * i as f32;
        s.patch([236, 222, 196], at, Vec2::Y, [u, u + 0.34], [3.9, 4.3]);
    }
    match phase {
        "swim" => {
            for (i, (x, z)) in [(-30., 26.), (-36., 31.), (40., 24.)]
                .into_iter()
                .enumerate()
            {
                giraffe(
                    s,
                    Vec2::new(x, z),
                    0.4 + 2. * i as f32,
                    high(Vec2::new(x, z)),
                );
            }
            folk(s, &[(2., -5.4), (3.4, -4.), (-8., 20.)], y);
        }
        "dry" => {}
        _ => {
            for (x, z) in [(16., 24.), (22., 26.)] {
                let p = Vec2::new(x, z);
                tent(s, [226, 218, 196], p, high(p));
            }
            folk(s, &[(0., -5.), (1.6, -4.6), (14., 20.)], y);
        }
    }
}

pub(in crate::world) fn giraffe(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    let b = Beast {
        coat: [216, 166, 96],
        size: [2., 2.9, 0.8],
        horns: 0.,
    };
    beast(s, b, p, turn, lo);
    let v = Vec2::new(turn.cos(), turn.sin());
    let [a, b] = [p + 0.9 * v, p + 1.9 * v];
    s.rod(
        [206, 152, 86],
        Vec3::new(a.x, lo + 2.6, a.y),
        Vec3::new(b.x, lo + 5., b.y),
        0.2,
    );
    s.block(
        [216, 166, 96],
        [b.x + 0.2 * v.x, b.y + 0.2 * v.y, 0.7, 0.4],
        lo + 4.9,
        lo + 5.3,
    );
}

/// Regenfeld, in the Great Sand Sea. It rained here, once, for two days, on some people with a tent.
pub(super) fn rain(s: &mut Site) {
    let phase = s.phase.unwrap_or("gone");
    let high = |p: Vec2| {
        // The dunes go in long rows, and one side's steep. That's the wind's side for sliding down.
        let t = (p.x + 7. * (0.03 * p.y).sin() + 62.) / 62.;
        let t = t - t.floor();
        let up = if t < 0.72 {
            ease(0.1, 0.72, t)
        } else {
            ease(1., 0.72, t)
        };
        LOW + 0.2 + 15. * up * (0.8 + 0.2 * (0.045 * p.y).cos()) + 0.15 * slow(p, 0.25)
    };
    let wet = phase == "rain";
    let puddle = |p: Vec2| {
        [[-52., 8.], [-50., -22.], [12., 20.], [13., -14.]]
            .into_iter()
            .map(|at| ((p - Vec2::from(at)) / Vec2::new(4.6, 8.)).length())
            .fold(9., f32::min)
    };
    ground(s, [132., 112.], [132, 84], high, |p, _, steep| {
        let sand = mix(
            [236, 206, 146],
            [216, 176, 116],
            0.5 + 0.6 * slow(p, 0.09) + 0.4 * steep,
        );
        if !wet {
            sand
        } else if puddle(p) < 1. {
            [122, 152, 166]
        } else {
            mix(sand, [172, 136, 92], 0.55)
        }
    });
    let camp = Vec2::new(6., 4.);
    let y = high(camp);
    if wet {
        for (x, z) in [(4., -2.), (9., 1.), (4., 8.), (10., 12.)] {
            let p = Vec2::new(x, z);
            tent(s, [226, 222, 206], p, high(p));
        }
        for i in 0..7 {
            let p = Vec2::new(-54. + 2. * (i % 2) as f32, -14. + 5.4 * i as f32);
            camel(s, p, 1.3 + 0.5 * odd(i), high(p));
        }
        // Somebody's measuring it. It came to sixteen millimetres. He's delighted.
        folk(s, &[(6.4, 4.6), (7.6, 4.2), (1., 5.)], y);
        s.post(
            [186, 196, 206],
            Vec2::new(6.9, 5.4),
            &[(0.12, y), (0.16, y + 0.7)],
            8,
        );
        return;
    }
    // A heap of stones on the top of the ridge, and a bottle at the bottom with a letter in it.
    let top = Vec2::new(44. - 62., -6.);
    let h = high(top);
    for i in 0..4 {
        let r = 1.3 - 0.3 * i as f32;
        let v = h - 0.2 + 0.5 * i as f32;
        s.post(
            tone([172, 142, 112], 6 * i),
            top,
            &[(r, v), (0.86 * r, v + 0.52)],
            7,
        );
    }
    for i in 0..5 {
        s.boulder(
            [172, 142, 112],
            camp + Vec2::new(0.6 * i as f32, 0.3 * odd(i)),
            y - 0.16,
            0.34,
        );
    }
    if phase == "bottle" {
        s.post(
            [82, 132, 92],
            camp + Vec2::new(1., 1.),
            &[(0.1, y), (0.1, y + 0.24), (0.03, y + 0.4)],
            8,
        );
        for i in 0..4 {
            let p = Vec2::new(-52., -12. + 5. * i as f32);
            camel(s, p, 1.5, high(p));
        }
        folk(s, &[(6.4, 6.), (8., 6.4), (9., 5.)], y);
        tent(
            s,
            [226, 222, 206],
            Vec2::new(12., 14.),
            high(Vec2::new(12., 14.)),
        );
    }
}
