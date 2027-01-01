//! Big things that were there first: red cliffs, a rock with twenty thousand bats in, and the top of Zimbabwe.
use super::*;

/// The Chilojo Cliffs. The Runde's at `+z`, and it's nearly all sand till it rains.
pub(super) fn chilojo(s: &mut Site) {
    let ivory = s.phase == Some("before");
    let edge = |x: f32| {
        // It's got pleats, like a curtain.
        -26. + 9. * (0.035 * x + 0.5).sin() + 6.5 * (0.11 * x + 0.8 * (0.05 * x).sin()).sin().abs()
            - 3.
            + 1.7 * (0.34 * x).sin()
    };
    let bed = |p: Vec2| 66. + 5. * (0.035 * p.x).sin() - p.y;
    let high = |p: Vec2| {
        let d = edge(p.x) - p.y;
        let face = 40. * ease(0., 13., d) + 17. * ease(16., 23., d) + 3. * ease(24., 60., d);
        let scree = 12. * ease(-34., 0., d).powf(1.6);
        let path = 0.8 * slow(p, 0.06);
        LOW + 1.6 + scree + face + path + 2.2 * ease(0., 8., bed(p)) * (1. - ease(-34., -20., d))
    };
    ground(s, [124., 104.], [170, 134], high, |p, y, steep| {
        if bed(p) < 0. {
            // The river, and the sand it's left lying about.
            let w = p.y - 80. - 7. * (0.05 * p.x).sin();
            return if w.abs() < 4.5 {
                [112, 142, 136]
            } else {
                [232, 212, 176]
            };
        }
        let d = edge(p.x) - p.y;
        if steep > 0.55 && d > -12. {
            // Red, then pink, then white, then red again. Somebody's had it in layers.
            let v = y + 0.9 * (0.05 * p.x).sin();
            let k = 0.5 + 0.34 * (0.42 * v).sin() + 0.2 * (1.05 * v).sin();
            return mix([192, 92, 58], [238, 186, 146], k);
        }
        if d > 20. {
            return mix([132, 138, 78], [112, 122, 66], 0.5 + 0.8 * slow(p, 0.08));
        }
        mix(
            mix([172, 156, 96], [142, 146, 80], 0.5 + 0.8 * slow(p, 0.07)),
            [206, 132, 92],
            ease(-34., -8., d),
        )
    });
    for i in 0..s.steps(60, 38, 14) {
        let p = Vec2::new(-116. + 232. * odd(i), 8. + 54. * odd(i + 70));
        if bed(p) > 5. && p.x.abs() > 14. {
            s.tree(p, high(p) - 0.3, 5. + 4. * odd(i + 20));
        }
    }
    s.tree(Vec2::new(-10., -80.), high(Vec2::new(-10., -80.)) - 0.3, 9.);
    for i in 0..s.steps(34, 20, 8) {
        let p = Vec2::new(-116. + 232. * odd(i + 9), -58. - 38. * odd(i + 30));
        if (p / Vec2::new(124., 104.)).length() < 0.9 && edge(p.x) - p.y > 26. {
            s.tree(p, high(p) - 0.3, 4. + 3. * odd(i + 20));
        }
    }
    for (x, z) in [(-62., 54.), (58., 48.), (88., 54.)] {
        baobab(
            s,
            Vec3::new(x, high(Vec2::new(x, z)) - 0.4, z),
            13.,
            2.2,
            true,
        );
    }
    let herd = if ivory { 5 } else { 13 };
    for i in 0..herd {
        // In a line, because Granny's in front and she knows where it is.
        let t = i as f32;
        let p = Vec2::new(-30. + 6.4 * t, 68. + 3. * (0.5 * t).sin());
        let k = [1.1, 0.95, 0.5, 1., 0.9, 0.45, 0.8][i % 7];
        elephant(s, p, 0.1, high(p), k);
    }
    if ivory {
        for (x, z) in [(-76., 78.), (-72., 74.), (-79., 72.)] {
            folk(s, &[(x, z)], high(Vec2::new(x, z)));
        }
    } else {
        for (x, z) in [(20., 94.), (23., 95.), (26., 94.)] {
            folk(s, &[(x, z)], high(Vec2::new(x, z)));
        }
        for i in 0..8 {
            let p = Vec2::new(-90. + 12. * i as f32, 80. + 8. * odd(i));
            bird(s, [236, 236, 230], p, odd(i) * 6., high(p), 0.9);
        }
    }
}

const BATS: Vec2 = Vec2::new(54., 48.);

/// A tall rock with a mouth, and it's open. It looks along `+z`.
fn mouth(p: Vec3) -> f32 {
    let b = bumps(p);
    let out = (p.xz() / (BATS - 1.)).length();
    let face = ease(7., -5., p.z + 3. * (0.09 * p.x).sin());
    let side = ease(46., 24., (p.x + 3.).abs());
    let cliff = 3. + 29. * face * side + 4. * ease(-8., -34., p.z);
    let rock = 0.5 * (p.y - cliff * (1. - out.powi(8)) - 0.7 * b);
    let soil = p.y - (2. + 3. * ease(20., 2., p.z)) * (1. - out.powi(12));
    let c = Vec3::new(p.x / 10., (p.y - 9.) / 7.5, (p.z - 4.) / 19.);
    let hall = (c.length() - 1.) * 6. + 0.6 * b;
    // Cracks. It's old.
    let crack = ((p.x - 17. - 0.1 * p.y).abs() - 0.7)
        .max(p.z + 14.)
        .max(6. - p.y);
    let soft = melt(carve(carve(rock, hall, 0.6), -(-crack), 0.3), soil, 0.5);
    -melt(-soft, (1. - out) * 16., 1.)
}

/// Mavhuradonha. It's bedtime, so they're all getting up.
pub(super) fn bats(s: &mut Site) {
    let now = s.phase == Some("now");
    let cell = [1.35, 2.2, 4.][s.steps(0, 1, 2)];
    s.rock_skin(
        mouth,
        [
            Vec3::new(-BATS.x, -2., -BATS.y),
            Vec3::new(BATS.x, 39., BATS.y),
        ],
        cell,
        [[112, 92, 80], [166, 138, 116], [196, 168, 142]],
        Some((1.2, [122, 136, 72])),
    );
    s.solid_rock(BATS, 37., 2.4, mouth);
    let at = |x: f32, z: f32| top_of(mouth, Vec2::new(x, z), 38.);
    for i in 0..s.steps(60, 38, 16) {
        let p = Vec2::from_angle(2.4 * i as f32) * BATS * (0.3 + 0.6 * odd(i + 3));
        if at(p.x, p.y) > 20. && i % 3 > 0 {
            continue;
        }
        if p.y > -6. && p.x.abs() < 22. || p.y > -12. && p.y < 4. {
            continue;
        }
        s.tree(p, at(p.x, p.y) - 0.5, 5. + 4. * odd(i + 40));
    }
    s.tree(Vec2::new(6., -22.), at(6., -22.) - 0.5, 10.);
    for i in 0..s.steps(220, 110, 0) {
        // Out of the mouth and up and round, like smoke, only every bit's got a mum.
        let t = i as f32 / 220.;
        let a = 5.5 * t + 0.3;
        let mid = Vec3::new(
            22. * t * a.sin() + 4. * t,
            10. + 27. * t,
            -6. + 34. * t.sqrt() - 30. * t * t,
        );
        let puff = Vec3::new(odd(i) - 0.5, odd(i + 300) - 0.5, odd(i + 600) - 0.5);
        let q = mid + puff * (4. + 9. * t);
        if q.y > 36.5 || mouth(q) < 1. {
            continue;
        }
        for d in [-1., 1.] {
            s.rod(
                [72, 54, 44],
                q,
                q + Vec3::new(0.62 * d, 0.3, 0.12 * d),
                0.09,
            );
        }
    }
    if now {
        // They've come on horses, because a horse doesn't make a noise like a lorry.
        for (i, x) in [-16., -10., 12., 18.].into_iter().enumerate() {
            let z = 31. + 2. * odd(i);
            let horse = Beast {
                coat: [
                    [122, 76, 50],
                    [92, 62, 46],
                    [186, 150, 112],
                    [226, 218, 206],
                ][i],
                size: [2.2, 1.5, 0.6],
                horns: 0.,
            };
            beast(s, horse, Vec2::new(x, z), 1.3 + 0.4 * i as f32, at(x, z));
        }
        folk(
            s,
            &[(-4., 26.), (-2., 27.), (0., 26.), (2., 27.)],
            at(0., 26.5),
        );
    } else {
        for (x, z, t, k) in [
            (-14., 29., 0.4, 1.),
            (-6., 33., 0.2, 0.55),
            (14., 30., 2.6, 0.95),
        ] {
            elephant(s, Vec2::new(x, z), t, at(x, z), k);
        }
    }
}

const QUARTZITE: Colour = [206, 202, 196];

/// The top of Binga, and the white rocks under it. The pool's at `+z`.
pub(super) fn binga(s: &mut Site) {
    let phase = s.phase.unwrap_or("paint");
    let pool = Vec2::new(-26., 62.);
    let high = |p: Vec2| {
        let r = ((p - Vec2::new(8., -34.)) / Vec2::new(1.15, 1.)).length();
        let crest = 52. * ease(92., 2., r).powf(1.35);
        let ledge = 5. * ((0.16 * (p.x + 0.7 * p.y)).sin() * ease(80., 50., r)).max(0.);
        let d = (p - pool).length();
        LOW + 3. + crest + ledge + 0.7 * slow(p, 0.07) - 2.6 * ease(15., 8., d)
    };
    ground(s, [112., 104.], [118, 110], high, |p, _, steep| {
        if (p - pool).length() < 10.6 {
            return [96, 136, 142];
        }
        let grass = mix([172, 166, 96], [142, 150, 84], 0.5 + 0.8 * slow(p, 0.07));
        mix(grass, QUARTZITE, 1.25 * steep - 0.25)
    });
    for i in 0..s.steps(150, 90, 30) {
        // They all lean the same way. It's very windy, or they've heard something.
        let t = odd(i);
        let p = Vec2::new(8., -34.)
            + Vec2::from_angle(2.4 * i as f32) * Vec2::new(1.15, 1.) * (6. + 62. * t);
        if (p.x + 4.).abs() < 17. && p.y > -2. || p.x.abs() > 96. || p.y < -96. {
            continue;
        }
        let y = high(p);
        let h = (3. + 6. * odd(i + 50)) * (1.1 - 0.5 * t);
        let c = tone(QUARTZITE, [0, -12, 8, -22][i % 4]);
        let w = 1.3 + 1.8 * odd(i + 90);
        if i % 3 == 0 {
            s.boulder(c, p, y - 0.5, w);
        } else {
            let top = Vec3::new(p.x + 0.35 * h, y + h, p.y - 0.15 * h);
            s.rod(c, Vec3::new(p.x, y - 1., p.y), top, 0.55 * w);
        }
    }
    // The very top. They've put some more on, so now it's higher.
    let peak = Vec2::new(8., -34.);
    let v = high(peak);
    s.post(
        QUARTZITE,
        peak,
        &[(1.6, v - 0.6), (0.9, v + 1.4), (0.1, v + 2.4)],
        7,
    );
    shelter(s, phase, high(Vec2::new(-4., 29.)));
    for i in 0..s.steps(22, 14, 5) {
        let p = Vec2::new(-98. + 196. * odd(i), 44. + 46. * odd(i + 20));
        if (p - pool).length() > 17. && p.x.abs() > 20. {
            bush(s, p, high(p), 3.4, i);
        }
    }
    let eland = Beast {
        coat: [196, 156, 112],
        size: [2.3, 1.7, 0.75],
        horns: 0.8,
    };
    let n = if phase == "top" { 2 } else { 6 };
    for i in 0..n {
        let p = Vec2::new(26. + 9. * i as f32, 52. + 9. * odd(i));
        beast(s, eland, p, 3. + 0.6 * odd(i + 4), high(p));
    }
    match phase {
        "top" => folk(s, &[(6., -32.), (10., -32.)], high(Vec2::new(8., -32.))),
        "frog" => {
            for (x, z) in [(-14., 54.), (-12., 58.), (-16., 51.)] {
                folk(s, &[(x, z)], high(Vec2::new(x, z)));
            }
            // It's the size of a thumbnail really. You'd never have seen it, so here's a big one.
            let q = Vec2::new(-20., 52.);
            let y = high(q);
            s.boulder([142, 102, 72], q, y - 0.3, 1.2);
            for d in [-1., 1.] {
                s.boulder([212, 162, 82], q + Vec2::new(0.5 * d, 0.8), y + 1.5, 0.36);
                s.rod(
                    [126, 90, 64],
                    Vec3::new(q.x + 0.9 * d, y + 0.5, q.y - 0.1),
                    Vec3::new(q.x + 1.9 * d, y + 0.1, q.y + 1.),
                    0.26,
                );
            }
        }
        _ => {}
    }
}

/// A rock with a roof, for drawing under when it's raining.
fn shelter(s: &mut Site, phase: &str, y: f32) {
    let (x, z) = (-4., 26.);
    s.block(QUARTZITE, [x, z, 15., 3.], y - 3., y + 5.4);
    s.taper(
        tone(QUARTZITE, -10),
        [x, z + 1.6, 18., 8.],
        y + 5.2,
        y + 7.6,
        [14., 6.],
    );
    for d in [-1., 1.] {
        s.boulder(
            tone(QUARTZITE, -16),
            Vec2::new(x + 9. * d, z + 0.6),
            y - 2.5,
            3.2,
        );
    }
    if !s.near() {
        return;
    }
    let red: Colour = [162, 72, 52];
    let w = |u: f32, v: f32| Vec3::new(x + u, y + v, z + 1.55);
    for (i, u) in [-5.2, -1.6, 2.2].into_iter().enumerate() {
        // That's an eland, and that's an eland, and that's an eland.
        let v = 2.2 + 0.7 * (i % 2) as f32;
        s.rod(red, w(u - 0.8, v), w(u + 0.8, v + 0.1), 0.24);
        s.rod(red, w(u + 0.8, v + 0.1), w(u + 1.3, v + 0.7), 0.12);
        s.rod(red, w(u + 1.3, v + 0.7), w(u + 0.9, v + 1.2), 0.05);
        for l in [-0.7, -0.4, 0.4, 0.7] {
            s.rod(red, w(u + l, v), w(u + l, v - 0.9), 0.06);
        }
    }
    for k in 0..4 {
        let u = 4.4 + 0.7 * k as f32;
        s.rod(red, w(u, 1.4), w(u + 0.1, 2.5), 0.08);
        s.rod(red, w(u, 2.1), w(u + 0.5, 2.4), 0.05);
    }
    if phase == "paint" {
        folk(s, &[(x - 2., z + 3.6), (x + 5., z + 3.8)], y - 0.4);
    }
}
