//! Towns on top of things. It's so you can see who's coming, and so they can be tired when they get there.
use super::*;

/// The gate at Amedi. The town's on a table, and there's one door up the side, and it's very steep. I flew.
pub(super) fn amedi(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 100.];
    let edge = |p: Vec2| p.y - 6. - 7. * (0.06 * p.x).sin() - 4. * slow(p, 0.07);
    let high = move |p: Vec2| {
        let side = ease(106., 72., p.x.abs()) * ease(-96., -66., p.y);
        let cliff = 15.
            * ease(
                8.,
                0.,
                edge(p) + 10. * ease(14., 10., (p.x - 2.).abs()) * ease(-4., 6., p.y),
            );
        let slope = 13. * ease(86., 8., p.y);
        LOW + side * (cliff + slope + 0.4 * slow(p, 0.08)).max(0.)
    };
    ground(s, half, [110, 100], high, |p, _, steep| {
        if steep > 1. {
            return mix([196, 182, 156], [166, 150, 126], 0.5 + 0.7 * slow(p, 0.09));
        }
        if edge(p) < -1. {
            return [206, 194, 168];
        }
        mix([142, 152, 92], [176, 160, 122], 0.5 + 0.9 * slow(p, 0.06))
    });
    let c: Colour = [212, 196, 164];
    let p = Vec2::new(2., 7.);
    let y = high(Vec2::new(2., 13.));
    for x in [-5.6, 5.6] {
        s.block(c, [p.x + x, p.y, 6.4, 8.], y - 3., y + 15.);
    }
    s.block(tone(c, 6), [p.x, p.y, 17.7, 8.3], y + 8.6, y + 16.);
    s.block(SHADE, [p.x, p.y + 1., 4.9, 1.], y - 1., y + 8.7);
    s.relief(
        tone(c, 14),
        Vec3::new(p.x, y + 8.6, p.y + 4.18),
        Vec2::Y,
        &[(-3.4, 0.), (-2.4, 1.6), (0., 2.8), (2.4, 1.6), (3.4, 0.)].map(Vec2::from),
        0.2,
    );
    for k in [-1., 1.] {
        // Two people with snakes. They've been stood there since before the gate had a town.
        let x = p.x + 5.6 * k;
        s.patch(
            tone(c, 16),
            Vec3::new(x, y + 2., p.y + 4.04),
            Vec2::Y,
            [-1.2, 1.2],
            [0., 3.8],
        );
        if s.near() {
            s.beam(
                tone(c, -30),
                Vec3::new(x, y + 2.4, p.y + 4.14),
                Vec3::new(x, y + 4.8, p.y + 4.14),
                0.6,
            );
            s.beam(
                tone(c, -30),
                Vec3::new(x + 0.8 * k, y + 2.3, p.y + 4.14),
                Vec3::new(x + 0.6 * k, y + 5.4, p.y + 4.14),
                0.2,
            );
        }
    }
    for i in 0..s.steps(40, 22, 10) {
        let n = s.steps(40, 22, 10) as f32;
        let t = i as f32 / n;
        let q = Vec2::new(2. + 20. * (4.6 * t).sin() * t, 8. + 62. * t);
        let y = high(q);
        s.block(
            tone(c, (i as i32 % 3) * 5 - 5),
            [q.x, q.y, 4.6, 72. / n],
            y - 1.5,
            y + 0.34,
        );
    }
    for i in 0..13 {
        let x = -66. + 11. * i as f32;
        let z = -2. + 7. * (0.06 * x).sin() - 7.;
        if (x - 2.).abs() > 11. {
            let y = high(Vec2::new(x, z));
            let h = if now { 1. + 1.6 * odd(i) } else { 4.6 };
            s.block(
                tone(c, (i as i32 * 5) % 13 - 6),
                [x, z, 11.02, 2.],
                y - 4.,
                y + h,
            );
        }
    }
    for i in 0..16 {
        let p = Vec2::new(
            -58. + 16. * (i % 8) as f32 + 4. * odd(i),
            -28. - 18. * (i / 8) as f32,
        );
        let y = high(p);
        let plaster: Colour = [[222, 206, 176], [206, 216, 222], [232, 222, 202]][i % 3];
        let c = if now { plaster } else { tone(c, -8) };
        let h = if now { 6. } else { 3.4 } + odd(i);
        s.block(c, [p.x, p.y, 10., 9.], y - 2., y + h);
        s.block(tone(c, 9), [p.x, p.y, 10.4, 9.4], y + h - 0.3, y + h + 0.3);
        if s.near() {
            for k in [-3., 0., 3.] {
                s.patch(
                    SHADE,
                    Vec3::new(p.x + k, y + 1.2, p.y + 4.53),
                    Vec2::Y,
                    [-0.5, 0.5],
                    [0., 1.4],
                );
            }
        }
    }
    let p = Vec2::new(40., -58.);
    tower(s, tone(c, 9), p, [high(p) - 1., 30.], 2.2, 0.);
    let at = Vec2::new(2., 24.);
    folk(
        s,
        &[(6., 16.), (at.x, at.y), (3., 30.), (12., 44.)],
        high(Vec2::new(4., 24.)) + 0.3,
    );
    if !now {
        for i in 0..4 {
            let t = 0.3 + 0.16 * i as f32;
            let q = Vec2::new(2. + 20. * (4.6 * t).sin() * t, 8. + 62. * t);
            beast(s, MULE, q, 0.5 * PI, high(q) + 0.34);
        }
    }
    for i in 0..s.steps(40, 28, 10) {
        let p = Vec2::new(-80. + 160. * odd(i + 20), 26. + 50. * odd(i + 120));
        if (p.x - 8.).abs() > 18. {
            bush(s, p, high(p), 3.4 + 2. * odd(i), i);
        }
    }
}

/// A mule. It's done this before.
const MULE: Beast = Beast {
    coat: [122, 102, 86],
    size: [1.5, 1.1, 0.5],
    horns: 0.,
};

/// Kirkuk Citadel. It's a hill made of all the towns it's ever been, one on top of the other. Then they took the last one
/// off.
pub(super) fn kirkuk(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [300., 320.];
    let out = |p: Vec2| (p / Vec2::new(200., 228.)).length() + 0.03 * slow(p, 0.02);
    let high = move |p: Vec2| {
        let side = ease(296., 252., p.x.abs()) * ease(316., 276., p.y.abs());
        LOW + side
            * (2.4 + 20. * ease(1.1, 0.94, out(p)) + 0.8 * slow(p, 0.03) * ease(1., 0.8, out(p)))
    };
    let lanes = |p: Vec2| (0.045 * p.x + 0.9 * slow(p, 0.012)).sin().abs() < 0.09;
    ground(s, half, [140, 148], high, |p, _, steep| {
        if steep > 0.3 {
            return mix([176, 142, 106], [152, 120, 90], 0.5 + 0.7 * slow(p, 0.04));
        }
        if out(p) < 1. {
            let bare = mix([186, 146, 108], [166, 156, 106], 0.5 + 0.8 * slow(p, 0.03));
            return if lanes(p) { [216, 196, 164] } else { bare };
        }
        mix([196, 180, 152], [176, 160, 132], 0.5 + 0.7 * slow(p, 0.03))
    });
    let c: Colour = [206, 176, 132];
    let sacred = [
        Vec2::new(-20., 60.),
        Vec2::new(70., -50.),
        Vec2::new(-90., -40.),
    ];
    let n = s.steps(460, 260, 90);
    for i in 0..n {
        let r = (i as f32 / n as f32).sqrt();
        let p = Vec2::from_angle(2.399_96 * i as f32) * r * Vec2::new(184., 210.);
        if sacred.iter().any(|q| q.distance(p) < 26.) || (now && !(r > 0.95 && i % 5 == 0)) {
            continue;
        }
        let y = high(p);
        let l = if s.full() { 12. } else { 15. };
        let h = 3.6 + 3.4 * odd(i);
        let tint = tone(c, (28. * odd(i + 3)) as i32 - 14);
        s.block(tint, [p.x, p.y, l + 3. * odd(i + 5), l], y - 2.4, y + h);
        if s.full() {
            s.block(
                tone(tint, -24),
                [p.x, p.y, 4., 4.],
                y + h - 0.1,
                y + h + 0.08,
            );
        }
    }
    // The Green Dome. It's got eight sides, and it's lost its dome, and it isn't green.
    let p = sacred[0];
    let y = high(p);
    s.post(c, p, &[(6.6, y - 1.), (6.6, y + 9.)], 8);
    s.post([82, 146, 152], p, &[(6.8, y + 7.4), (6.8, y + 8.5)], 8);
    if !now {
        s.dome_on([92, 152, 146], p.to_array(), y + 8.9, 5.6, 5.6);
    }
    for i in 0..8 {
        let a = TAU * i as f32 / 8. + PI / 8.;
        let d = Vec2::from_angle(a);
        let q = p + d * 6.14;
        arch(s, tone(c, -44), Vec3::new(q.x, y + 0.4, q.y), d, [3., 6.]);
    }
    // Daniel's. That's the one with the lions.
    let p = sacred[1];
    let y = high(p);
    s.block(tone(c, 9), [p.x, p.y, 22., 14.], y - 1., y + 6.);
    for x in [-6., 6.] {
        s.dome_on([196, 206, 196], [p.x + x, p.y], y + 5.9, 4., 4.4);
    }
    for k in [-6., 0., 6.] {
        arch(
            s,
            SHADE,
            Vec3::new(p.x + k, y, p.y + 7.04),
            Vec2::Y,
            [3., 4.4],
        );
    }
    tower(s, c, p + Vec2::new(16., 0.), [y - 1., 22.], 1.9, 0.);
    let p = sacred[2];
    let y = high(p);
    s.block(tone(c, -5), [p.x, p.y, 30., 20.], y - 1., y + 7.);
    s.dome_on(tone(c, 12), p.to_array(), y + 6.9, 6., 6.);
    if now {
        s.rooms_broken(tone(c, -10), [p.x + 34., p.y, 20., 20.], 0.8, 1.);
    }
    // The stone gate, and the stairs.
    let y = LOW + 2.4;
    s.block(c, [-206., 20., 12., 22.], y - 1., y + 15.);
    arch(s, SHADE, Vec3::new(-212.06, y, 20.), -Vec2::X, [6., 9.]);
    let top = high(Vec2::new(-20., 90.));
    crowd(s, if now { 12 } else { 24 }, [-20., 84., 20., 12.], top);
    crowd(s, 16, [-232., 20., 20., 40.], y);
    for i in 0..s.steps(40, 28, 10) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(246., 272.);
        palm(s, p, high(p), 7. + 3. * odd(i));
    }
    let p = Vec2::new(20., 96.);
    bush(s, p, high(p), 14., 1);
}
