//! Rocks. One's a rock that's a tree, one's a rock with a picture on, and one's just the top of something.
use super::*;

/// The Chirundu fossil forest. It's trees, and they fell over, and they lay there so long they went to stone. I know how they feel.
pub(super) fn chirundu(s: &mut Site) {
    let half = [84., 74.];
    let high = |p: Vec2| {
        LOW + 0.9 + 2.2 * ease(60., 8., p.distance(Vec2::new(-10., -16.))) + 0.5 * slow(p, 0.07)
    };
    ground(s, half, [84, 74], high, |p, _, _| {
        mix([186, 122, 86], [156, 106, 78], 0.5 + 0.8 * slow(p, 0.06))
    });
    for (i, (x, z, a, l, r)) in [
        (-12., 2., 0.3, 11., 0.72),
        (6., -4., 1.1, 8., 0.6),
        (12., 12., 2.6, 9., 0.66),
        (-20., 16., 1.9, 6., 0.5),
        (-4., -20., 0.1, 9., 0.6),
        (24., -14., 2.2, 6., 0.46),
    ]
    .into_iter()
    .enumerate()
    {
        // It snaps into rounds. Every one's like that. It's a stone swiss roll.
        let v = Vec2::from_angle(a);
        let n = (l / 1.5) as usize;
        for j in 0..n {
            let t = (j as f32 + 0.5) * l / n as f32 - 0.5 * l;
            let p = Vec2::new(x, z) + t * v;
            let d = 0.5 * l / n as f32 - 0.1;
            let y = high(p) + 0.5 * r;
            let (b, e) = (p - d * v, p + d * v);
            let c = tone([142, 112, 96], ((i + j) % 3) as i32 * 13 - 13);
            s.rod(
                c,
                Vec3::new(b.x, y, b.y),
                Vec3::new(e.x, y, e.y),
                r * (1. - 0.03 * j as f32),
            );
        }
    }
    for i in 0..s.steps(70, 40, 12) {
        let p = Vec2::from_angle(2.4 * i as f32) * (4. + 42. * odd(i));
        s.boulder(
            tone([152, 122, 102], (i % 4) as i32 * 9 - 14),
            p,
            high(p) - 0.12,
            0.3 + 0.4 * odd(i + 8),
        );
    }
    let p = Vec2::new(6., 30.);
    s.block(
        [226, 216, 196],
        [p.x, p.y, 2.6, 0.16],
        high(p) + 0.9,
        high(p) + 2.1,
    );
    s.block(
        OAK,
        [p.x, p.y - 0.1, 0.24, 0.16],
        high(p) - 0.3,
        high(p) + 2.,
    );
    folk(
        s,
        &[(2., 22.), (-8., 8.), (-6.6, 8.8)],
        high(Vec2::new(-2., 14.)),
    );
    wood(s, half, 70, 8., high, |p| {
        p.length() < 38. || p.y > 20. && p.x.abs() < 14.
    });
}

/// Mwela. It's a wood full of rocks and the rocks are full of drawings. There's a thousand. They must have had a lot of wet days.
pub(super) fn mwela(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [104., 92.];
    let high = |p: Vec2| {
        LOW + 1. + 0.7 * slow(p, 0.05) * ease(14., 30., p.length()) + 3. * ease(20., 70., -p.y)
    };
    ground(s, half, [84, 74], high, |p, _, _| {
        mix([166, 158, 92], [132, 146, 78], 0.5 + 0.8 * slow(p, 0.05))
    });
    let c: Colour = [172, 156, 142];
    let y = LOW + 1.;
    // It's leaning over, so the rain misses. That's the wall they used.
    s.taper(c, [0., -10., 20., 9.], y - 1., y + 5.4, [22., 12.6]);
    s.taper(
        tone(c, -12),
        [1.6, -10.6, 23.5, 13.5],
        y + 5.3,
        y + 6.6,
        [21., 11.],
    );
    s.boulder(tone(c, 5), Vec2::new(-3.6, -11.), y + 6.2, 6.4);
    s.boulder(tone(c, -5), Vec2::new(6.4, -11.6), y + 6., 5.6);
    for (x, z, w, d, h) in [
        (-17., -13., 9., 10., 10.4),
        (16.6, -15., 8., 9., 7.4),
        (-26., -2., 7., 6., 5.),
        (25., -5., 8., 6., 4.6),
    ] {
        s.taper(
            tone(c, (x as i32 % 3) * 7),
            [x, z, w, d],
            y - 1.4,
            y + 0.7 * h,
            [0.78 * w, 0.7 * d],
        );
        s.boulder(tone(c, 9), Vec2::new(x + 0.4, z), y + 0.62 * h, 0.56 * w);
    }
    for i in 0..7 {
        let x = -7.8 + 2.6 * i as f32;
        drawn(s, x, y, i);
    }
    for i in 0..26 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(70., 62.) * (0.45 + 0.55 * odd(i));
        if p.y < 6. || p.x.abs() > 22. {
            s.boulder(
                tone(c, (i % 4) as i32 * 7 - 12),
                p,
                high(p) - 0.6,
                1.4 + 2.2 * odd(i + 20),
            );
        }
    }
    if now {
        folk(s, &[(-3., 3.), (-1.6, 3.6), (1., 3.), (5., 6.)], y);
        let p = Vec2::new(11., 9.);
        s.block([226, 216, 196], [p.x, p.y, 2., 0.16], y + 1., y + 2.1);
        s.block(OAK, [p.x, p.y - 0.1, 0.2, 0.16], y - 0.3, y + 2.);
    } else {
        fire(s, Vec2::new(5., 5.), y);
        folk(
            s,
            &[(-4., -2.6), (3., 4.4), (7., 4.8), (5.6, 7.4), (2., 7.)],
            y,
        );
    }
    wood(s, half, 130, 13., high, |p| {
        p.length() < 32. || p.y > 0. && p.x.abs() < 18.
    });
}

/// Something red on the wall. That one's an animal, and that one's a ladder, and that one's a sun or a biscuit.
fn drawn(s: &mut Site, x: f32, y: f32, i: usize) {
    let c: Colour = [[142, 52, 38], [166, 72, 46], [112, 42, 36]][i % 3];
    // The wall leans, so each bit of paint leans with it.
    let at = |h: f32| -5.5 + 1.8 * (h + 1.) / 6.4 + 0.08;
    let mut dab = |x: f32, w: f32, a: f32, b: f32| {
        s.block(c, [x, at(0.5 * (a + b)), w, 0.24], y + a, y + b);
    };
    match i % 3 {
        0 => {
            dab(x, 1.3, 2.1, 2.6);
            for d in [-0.5, -0.2, 0.3, 0.55] {
                dab(x + d, 0.12, 1.6, 2.1);
            }
            dab(x + 0.8, 0.34, 2.5, 2.9);
            dab(x + 0.7, 0.1, 2.9, 3.3);
        }
        1 => {
            for d in [-0.4, 0.4] {
                dab(x + d, 0.12, 1.5, 3.4);
            }
            for k in 0..5 {
                let h = 1.7 + 0.38 * k as f32;
                dab(x, 0.7, h, h + 0.12);
            }
        }
        _ => {
            dab(x, 0.9, 2.2, 2.34);
            dab(x, 0.9, 3., 3.16);
            dab(x - 0.45, 0.14, 2.2, 3.16);
            dab(x + 0.45, 0.14, 2.2, 3.16);
            dab(x, 0.3, 2.54, 2.8);
        }
    }
}

/// Mutinondo. It's the top of a really big stone. The rest of the stone's underneath, doing the ground.
pub(super) fn mutinondo(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [290., 330.];
    let whale = |p: Vec2| {
        let one =
            |x: f32, z: f32, a: f32, b: f32| ((p - Vec2::new(x, z)) / Vec2::new(a, b)).length();
        let bump = |d: f32| (1. - d * d).max(0.).powf(0.8);
        let a = 74. * bump(one(-36., -40., 118., 190.));
        let b = 46. * bump(one(128., 40., 66., 128.));
        let c = 30. * bump(one(-150., 120., 52., 84.));
        a.max(b).max(c)
    };
    let high = |p: Vec2| LOW + 1.4 + 1.1 * slow(p, 0.03) * ease(8., 0., whale(p)) + whale(p);
    ground(s, half, [124, 140], high, |p, _, _| {
        let w = whale(p);
        let bare = mix(
            [176, 166, 158],
            [136, 126, 122],
            0.5 + 0.9 * slow(Vec2::new(p.x, 0.3 * p.y), 0.06),
        );
        mix(
            mix([112, 136, 68], [146, 150, 84], 0.5 + 0.8 * slow(p, 0.03)),
            bare,
            ease(3., 12., w),
        )
    });
    let top = Vec2::new(-36., -40.);
    let y = high(top);
    s.boulder([166, 156, 148], top, y - 0.4, 3.);
    for i in 0..14 {
        let p = top + Vec2::from_angle(2.4 * i as f32) * (12. + 60. * odd(i));
        s.boulder(
            tone([156, 146, 138], (i % 3) as i32 * 8),
            p,
            high(p) - 0.5,
            0.8 + 1.4 * odd(i + 4),
        );
    }
    // Things that only need a crack.
    for i in 0..s.steps(40, 30, 10) {
        let p = top + Vec2::from_angle(2.4 * i as f32 + 1.) * Vec2::new(80., 130.) * odd(i).sqrt();
        if p.distance(top) > 9. {
            s.post(
                [96, 126, 72],
                p,
                &[
                    (0.5, high(p) - 0.6),
                    (1.3, high(p) + 0.8),
                    (0., high(p) + 1.5),
                ],
                6,
            );
        }
    }
    for i in 0..5 {
        let p = Vec2::new(52. + 5. * i as f32, 150. + 9. * odd(i));
        let b = Beast {
            coat: [62, 50, 46],
            size: [2., 1.4, 0.6],
            horns: 1.1,
        };
        beast(s, b, p, 0.4 + odd(i), high(p));
    }
    if now {
        for (x, z) in [(-22., -36.), (-20., -33.), (-24., 30.)] {
            folk(s, &[(x, z)], high(Vec2::new(x, z)));
        }
        for i in 0..5 {
            let p = Vec2::new(18. + 14. * i as f32, 212. + 6. * odd(i));
            let y = high(p);
            s.post([176, 166, 156], p, &[(3.2, y - 0.8), (3., y + 2.3)], 10);
            s.post(THATCH, p, &[(4.2, y + 1.9), (0., y + 5.6)], 10);
        }
    }
    wood(s, half, 420, 12., high, |p| {
        whale(p) > 3. || p.distance(Vec2::new(54., 196.)) < 62.
    });
}
