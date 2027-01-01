//! Two places where people went to be quiet, and one where they went to look for green stones.
use super::*;

/// The monastery of Raithu: a wall, and rooms all the way round the inside of it. The door's at `+x`.
pub(super) fn raithu(s: &mut Site) {
    let full = s.phase == Some("monks");
    let high = |p: Vec2| LOW + 0.2 + 0.35 * slow(p, 0.06);
    ground(s, [112., 88.], [72, 58], high, |p, _, _| {
        let k = (p / Vec2::new(70., 50.)).length();
        mix(
            [146, 146, 92],
            sandy(p),
            1.6 - 1.5 * (k - 1.) * f32::from(u8::from(full)),
        )
    });
    let y = LOW + 0.3;
    let c: Colour = if full {
        [222, 196, 152]
    } else {
        [196, 166, 122]
    };
    let (l, w) = (46., 26.5);
    let h = if full { 7. } else { 1.5 };
    for d in [-1., 1.] {
        s.block(c, [0., w * d, 2. * l, 1.5], y - 0.4, y + h);
        s.block(c, [-l, 0.5 * w * d, 1.5, w], y - 0.4, y + h - 0.2);
        s.block(
            c,
            [l, (0.5 * w + 1.2) * d, 1.5, w - 2.4],
            y - 0.4,
            y + h - 0.2,
        );
        for x in [-l, 0., l] {
            s.block(tone(c, 6), [x, w * d, 6., 5.], y - 0.5, y + 1.3 * h + 0.4);
        }
    }
    if full {
        s.block(c, [l, 0., 1.5, 4.8], y + 3.6, y + h - 0.2);
    }
    // A hundred rooms, all the same. You can only tell yours by the sock.
    for i in 0..13 {
        for d in [-1., 1.] {
            let at = [-41. + 6.4 * i as f32, d * (w - 4.4), 5.8, 6.];
            if full {
                s.block(tone(MUD, 16), at, y - 0.3, y + 3.3);
                let z = at[1] - 3.02 * d;
                s.patch(
                    DARK,
                    Vec3::new(at[0], y, z),
                    Vec2::new(0., -d),
                    [-0.5, 0.5],
                    [0., 1.9],
                );
            } else {
                s.rooms_left(tone(MUD, 16), at, [1, 1], 0.7, [y - 0.2, 1. + 0.5 * odd(i)]);
            }
        }
    }
    church(s, Vec2::new(-10., 0.), y, full, [25., 12.]);
    let garden = |p: Vec2| p.x.abs() > 56. || p.y.abs() > 35.;
    for i in 0..s.steps(if full { 70 } else { 30 }, 40, 16) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::new(84., 66.) * (0.6 + 0.37 * odd(i + 90));
        if garden(p) && !(p.x > 40. && p.y.abs() < 6.) {
            palm(s, p, high(p), 7. + 4. * odd(i + 170));
        }
    }
    if full {
        let all = (0..9)
            .map(|i| (12. + 2. * i as f32, 1. - 0.7 * (i % 2) as f32))
            .collect::<Vec<_>>();
        folk(s, &all, y);
    } else {
        folk(s, &[(20., 3.), (22., 4.), (52., 0.)], y);
    }
}

/// A church with a round end at `-x`, or the bottom of one.
fn church(s: &mut Site, p: Vec2, y: f32, whole: bool, [l, w]: [f32; 2]) {
    let c: Colour = [226, 206, 168];
    if !whole {
        s.rooms_left(c, [p.x, p.y, l, w], [1, 1], 0.9, [y - 0.2, 2.]);
        s.post(
            c,
            p - Vec2::X * 0.5 * l,
            &[(2.6, y - 0.2), (2.6, y + 1.5)],
            12,
        );
        for i in 0..5 {
            for d in [-1., 1.] {
                let at = p + Vec2::new(-0.34 * l + 0.17 * l * i as f32, 0.22 * w * d);
                s.post(
                    [216, 210, 196],
                    at,
                    &[(0.36, y), (0.34, y + 0.8 + 2.4 * odd(i + 3))],
                    8,
                );
            }
        }
        return;
    }
    s.block(c, [p.x, p.y, l, w], y - 0.3, y + 4.6);
    s.block(c, [p.x, p.y, l, 0.5 * w], y + 4.6, y + 7.4);
    s.gabled(
        [176, 104, 76],
        [p.x, p.y, l + 0.6, 0.5 * w + 0.8],
        [y + 7.4, y + 9.6],
    );
    s.post(
        c,
        p - Vec2::X * 0.5 * l,
        &[(0.24 * w, y - 0.2), (0.24 * w, y + 6.)],
        12,
    );
    s.post(
        [176, 104, 76],
        p - Vec2::X * 0.5 * l,
        &[(0.26 * w, y + 6.), (0., y + 7.6)],
        12,
    );
    let front = p.x + 0.5 * l + 0.02;
    s.patch(DARK, Vec3::new(front, y, p.y), Vec2::X, [-1., 1.], [0., 3.]);
    for i in 0..s.steps(6, 4, 0) {
        for d in [-1., 1.] {
            let x = p.x - 0.4 * l + 0.16 * l * i as f32;
            let at = Vec3::new(x, y + 5.3, p.y + d * (0.25 * w + 0.02));
            s.patch(DARK, at, Vec2::new(0., d), [-0.4, 0.4], [0., 1.2]);
        }
    }
}

/// Wadi Feiran: palms along the bottom, red hills either side, and a small old town on a lump.
pub(super) fn feiran(s: &mut Site) {
    let phase = s.phase.unwrap_or("nuns");
    let bed = |x: f32| 12. * (0.03 * x).sin();
    let lump = |p: Vec2| ((p - Vec2::new(-22., -26.)) / Vec2::new(46., 24.)).length();
    let high = |p: Vec2| {
        let off = (p.y - bed(p.x)).abs();
        let side = 38. * ease(52., 104., off) * (0.8 + 0.3 * slow(p, 0.045));
        let town = 6. * ease(1.15, 0.75, lump(p));
        LOW + 0.2 + side.max(town) + 0.3 * slow(p, 0.09)
    };
    ground(s, [150., 122.], [110, 90], high, |p, _, steep| {
        let off = (p.y - bed(p.x)).abs();
        mix(
            mix([152, 142, 98], sandy(p), (off - 12.) / 14.),
            mix(red(p), [112, 80, 70], steep),
            (off - 44.) / 12.,
        )
    });
    for i in 0..s.steps(110, 70, 28) {
        let x = -112. + 224. * odd(i);
        let p = Vec2::new(x, bed(x) + 5. + 19. * odd(i + 130));
        if (p / Vec2::new(150., 122.)).length() < 0.76 && !(p.x > 24. && p.x < 72. && p.y > 12.) {
            palm(s, p, high(p), 7. + 5. * odd(i + 260));
        }
    }
    let y = LOW + 6.;
    let town = phase == "bishop";
    for i in 0..s.steps(54, 40, 20) {
        let p = Vec2::new(-62. + 80. * odd(i + 11), -46. + 40. * odd(i + 411));
        let free = (p.x + 20.).abs() > 17. || (p.y + 26.).abs() > 9.;
        if lump(p) < 0.78 && free {
            let at = [p.x, p.y, 5. + 2. * odd(i), 4.5 + 1.5 * odd(i + 60)];
            if town {
                let c = tone(MUD, (30. * odd(i + 5)) as i32 - 8);
                s.block(c, at, y - 1.5, y + 2.8 + 2. * odd(i + 77));
            } else {
                s.rooms_left(MUD, at, [1, 1], 0.6, [y - 0.1, 1.1]);
            }
        }
    }
    church(s, Vec2::new(-20., -26.), y + 0.1, town, [26., 13.]);
    // There's a church at the top of the hill too, where somebody held his arms up for a whole battle.
    if phase == "nuns" {
        nuns(s, high(Vec2::new(48., 26.)));
    }
    folk(
        s,
        &[(4., 2.), (6., 1.), (-10., 4.)],
        high(Vec2::new(0., 2.)),
    );
}

/// A white church, a wall, and a great many lemon trees.
fn nuns(s: &mut Site, y: f32) {
    let white: Colour = [236, 230, 216];
    for d in [-1., 1.] {
        s.block(white, [48., 28. + 14. * d, 44., 0.7], y - 0.8, y + 2.2);
        s.block(white, [48. + 22. * d, 28., 0.7, 28.], y - 0.8, y + 2.2);
    }
    s.block(white, [58., 28., 13., 8.], y - 0.5, y + 5.);
    s.post(
        [172, 92, 72],
        Vec2::new(58., 28.),
        &[(3., y + 5.), (3., y + 6.6), (2., y + 8.2), (0., y + 9.)],
        12,
    );
    s.patch(
        DARK,
        Vec3::new(58., y, 23.98),
        -Vec2::Y,
        [-0.8, 0.8],
        [0., 2.5],
    );
    for i in 0..s.steps(20, 12, 6) {
        let p = Vec2::new(30. + 4.4 * (i % 5) as f32, 18. + 5.6 * (i / 5) as f32);
        s.post(
            [72, 112, 62],
            p,
            &[
                (0.3, y - 0.3),
                (1.7, y + 1.5),
                (1.4, y + 2.7),
                (0., y + 3.4),
            ],
            7,
        );
    }
    folk(s, &[(53., 20.), (54.6, 20.4), (40., 16.)], y);
}

/// Sikait, where the emeralds were. There's a temple cut into the rock, and it looks out along `+z`.
pub(super) fn sikait(s: &mut Site) {
    let busy = s.phase == Some("green");
    let high = |p: Vec2| {
        let back = 30. * ease(-4., -46., p.y) * (0.85 + 0.2 * slow(p, 0.05));
        let over = 26. * ease(40., 74., p.y) * (0.85 + 0.25 * slow(p, 0.06));
        LOW + 0.2 + back.max(over) + 0.5 * slow(p, 0.13) * ease(4., 14., (p.y - 18.).abs())
    };
    ground(s, [124., 100.], [96, 78], high, |p, _, steep| {
        let bed = ease(19., 13., (p.y - 18. - 4. * (0.05 * p.x).sin()).abs());
        let rock = mix(
            [142, 112, 88],
            [96, 78, 70],
            0.4 + 0.5 * slow(p, 0.1) + 0.5 * steep,
        );
        mix(rock, [206, 182, 142], bed)
    });
    let y = LOW + 0.4;
    temple(s, y);
    let terrace = [
        (-58., -12.),
        (-46., -14.),
        (-34., -13.),
        (30., -12.),
        (42., -15.),
        (54., -12.),
    ];
    let more = [
        (-52., -24.),
        (-38., -26.),
        (36., -25.),
        (48., -27.),
        (-44., 46.),
        (-28., 48.),
        (-8., 47.),
        (14., 48.),
        (32., 47.),
    ];
    for (i, (x, z)) in terrace.into_iter().chain(more).enumerate() {
        let v = high(Vec2::new(x, z));
        let c = tone([152, 124, 98], (24. * odd(i)) as i32 - 10);
        s.block(tone(c, -14), [x, z, 10., 8.], v - 6., v + 1.);
        if busy {
            s.block(c, [x, z, 8., 6.], v + 0.8, v + 4.2);
            let d = if z > 0. { -1. } else { 1. };
            let at = Vec3::new(x, v + 1., z + 3.02 * d);
            s.patch(DARK, at, Vec2::new(0., d), [-0.5, 0.5], [0., 1.9]);
        } else {
            s.rooms_left(
                c,
                [x, z, 8., 6.],
                [2, 1],
                0.6,
                [v + 0.9, 1.3 + 0.7 * odd(i + 9)],
            );
        }
    }
    if busy {
        // Everyone's bent over, looking for green. It's very bad for your neck.
        folk(
            s,
            &[
                (-12., 16.),
                (-10., 18.),
                (12., 20.),
                (14., 17.),
                (2., 8.),
                (3., 9.5),
            ],
            y,
        );
        for (x, z) in [(-11., 17.), (13., 18.5)] {
            s.post(
                [86, 152, 104],
                Vec2::new(x, z),
                &[(0.8, y), (0.5, y + 0.4), (0., y + 0.62)],
                7,
            );
        }
        for i in 0..3 {
            camel(s, Vec2::new(24. + 4.5 * i as f32, 20.), 3.1, y);
        }
    } else {
        camel(s, Vec2::new(9., 17.), 2.8, y);
        folk(s, &[(0., 9.), (6., 15.)], y);
        tent(s, [226, 218, 196], Vec2::new(-16., 20.), y);
    }
}

/// Two columns and three ways in. All they did was take away the bits that weren't temple.
fn temple(s: &mut Site, y: f32) {
    let c: Colour = [172, 138, 106];
    let (w, h, z) = (9., 7.4, -2.);
    for d in [-1., 1.] {
        s.block(c, [0.84 * w * d, z - 4., 0.32 * w, 9.], y - 0.5, y + h);
        s.block(
            tone(c, -8),
            [1.2 * w * d, z - 6., 0.42 * w, 10.],
            y - 0.5,
            y + h + 2.,
        );
        s.post(
            tone(c, 12),
            Vec2::new(2.2 * d, z - 0.6),
            &[(0.62, y - 0.2), (0.55, y + 4.6)],
            10,
        );
        s.block(tone(c, 12), [2.2 * d, z - 0.6, 1.5, 1.5], y + 4.6, y + 5.1);
    }
    s.block(c, [0., z - 4., 1.4 * w, 9.], y + 5.1, y + h);
    s.block(tone(c, -6), [0., z - 7., 2.8 * w, 9.], y + h, y + h + 2.6);
    s.block(DARK, [0., z - 5., 1.4 * w, 0.5], y - 0.2, y + 5.1);
    s.block(tone(c, 10), [0., z - 4.6, 2.4, 0.5], y - 0.2, y + 3.6);
    s.block(DARK, [0., z - 4.3, 1.4, 0.2], y - 0.1, y + 2.9);
    s.block(tone(c, 16), [0., z + 0.56, 13., 0.2], y + 5.3, y + 6.);
    // A sun with two snakes. They're not cross, they're just on duty.
    let at = Vec3::new(0., y + 6.6, z + 0.5);
    s.beam([206, 152, 92], at, at + Vec3::Z * 0.2, 0.5);
    for d in [-1., 1.] {
        s.block(
            [206, 152, 92],
            [0.9 * d, z + 0.6, 0.3, 0.2],
            y + 6.2,
            y + 7.2,
        );
    }
}
