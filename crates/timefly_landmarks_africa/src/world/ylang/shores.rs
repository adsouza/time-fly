//! Where the islands stop. They stop quite suddenly, and then it's two miles deep.
use super::*;
use std::f32::consts::FRAC_PI_2;

/// Sand going down to the sea at `+z`. `at` is the edge of the water.
pub(in crate::world) fn beach(
    s: &mut Site,
    half: [f32; 2],
    at: f32,
    black: bool,
) -> impl Fn(Vec2) -> f32 + Copy + use<> {
    let shore = move |p: Vec2| p.y - at - 4. * (0.03 * p.x).sin();
    let high = move |p: Vec2| {
        LOW + 2.4 * ease(2., -18., shore(p))
            + 1.1 * ease(-18., -38., shore(p))
            + 0.3 * slow(p, 0.05) * ease(-24., -40., shore(p))
    };
    let dry: Colour = if black {
        [126, 116, 108]
    } else {
        [238, 222, 186]
    };
    let wet = tone(dry, -26);
    ground(s, half, [122, 108], high, move |p, _, _| {
        let d = shore(p);
        if d > -5. {
            let wave = (0.4 * d + 0.7 * (0.06 * p.x).sin()).sin();
            let sea = mix([86, 166, 166], [32, 92, 132], ease(8., 46., d));
            let sea = mix(
                sea,
                [232, 242, 238],
                ease(0.5, 0.95, wave) * ease(18., 4., d),
            );
            return mix(wet, sea, ease(-3., 4., d));
        }
        mix(dry, [122, 142, 82], ease(-24., -38., d))
    });
    high
}

/// A mother turtle, a big green one, with the road she's made behind her.
pub(in crate::world) fn turtle(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        let shell = tone([92, 108, 72], (14. * (3. * p.x).sin()) as i32);
        s.taper(shell, [0., 0., 1.3, 1.1], lo - 0.1, lo + 0.5, [0.6, 0.44]);
        s.block([146, 146, 110], [0.82, 0., 0.38, 0.28], lo + 0.1, lo + 0.38);
        for z in [-0.72, 0.72] {
            s.block([126, 130, 94], [0.36, z, 0.36, 0.7], lo - 0.1, lo + 0.16);
        }
        if s.full() {
            s.block([206, 190, 156], [-3.8, 0., 5.6, 1.2], lo - 0.3, lo + 0.05);
        }
    });
}

/// Itsamia. Every night some of them come up the beach, and the village stays up to see nobody bothers them.
pub(super) fn turtles(s: &mut Site) {
    let half = [150., 134.];
    let high = beach(s, half, 24., false);
    for i in 0..s.steps(46, 34, 0) {
        let p = Vec2::new(-104. + 208. * odd(i), 20. - 38. * odd(i + 60));
        turtle(s, p, -FRAC_PI_2 + 0.9 * (odd(i + 9) - 0.5), high(p));
    }
    // The ones who've just hatched. They're as big as a biscuit, and they've got to go all that way.
    for i in 0..s.steps(60, 0, 0) {
        let p = Vec2::new(30. + 10. * odd(i), -10. + 34. * odd(i + 31));
        let y = high(p);
        s.block([62, 66, 72], [p.x, p.y, 0.24, 0.3], y - 0.05, y + 0.16);
    }
    for i in 0..s.steps(34, 34, 14) {
        let p = Vec2::new(-104. + 6.3 * i as f32, -26. - 50. * odd(i));
        palm(
            s,
            p,
            high(p),
            if i == 0 { 15. } else { 9. + 5. * odd(i + 3) },
        );
    }
    for i in 0..6 {
        let p = Vec2::new(-46. + 17. * i as f32, -66. - 12. * odd(i));
        stone_house(s, p, 0.1 * odd(i), high(p), [7., 5., 2.7]);
    }
    // A big one made of cement, so the real ones know it's the right beach.
    let p = Vec2::new(-4., -30.);
    let y = high(p);
    s.block([206, 198, 182], [p.x, p.y, 5., 4.], y - 0.4, y + 0.9);
    s.taper(
        [106, 132, 86],
        [p.x, p.y, 3.4, 2.8],
        y + 0.9,
        y + 2.1,
        [1.6, 1.2],
    );
    s.boulder([156, 162, 118], p + Vec2::new(0., 1.8), y + 1., 0.5);
    folk(
        s,
        &[(-14., -12.), (-12.6, -12.4), (44., -14.), (45.4, -13.)],
        high(Vec2::new(-13., -12.)),
    );
}

/// The islets off Nioumachoua, and a whale who's come all the way from the cold bit to have a baby somewhere nice.
pub(super) fn islets(s: &mut Site) {
    let half = [620., 460.];
    let land = |p: Vec2| {
        let bend = 40. * (0.006 * p.x).sin();
        let q = (p - Vec2::new(40., bend)) / Vec2::new(300., 112.);
        1. - q.length() + 0.1 * slow(p, 0.03)
    };
    // The sand sticks out at one end like a tongue.
    let spit = |p: Vec2| {
        let q = (p - Vec2::new(-280., 8.)) / Vec2::new(86., 26.);
        1. - q.length()
    };
    let high = |p: Vec2| {
        LOW + 3. * ease(0., 0.12, land(p))
            + 46. * ease(0.1, 0.9, land(p))
            + 3. * slow(p, 0.05) * ease(0.1, 0.3, land(p))
            + 2. * ease(0., 0.5, spit(p))
    };
    ground(s, half, [132, 98], high, |p, y, steep| {
        let shallow = land(p).max(spit(p));
        if y < LOW + 0.3 {
            let coral = 0.5 + 0.9 * slow(p, 0.06);
            let near = mix([112, 196, 182], [122, 142, 112], ease(0.5, 1.1, coral));
            return mix([26, 76, 122], near, ease(-0.5, -0.1, shallow));
        }
        if land(p) < 0.08 {
            return [236, 222, 188];
        }
        if steep > 1.6 {
            return [132, 102, 82];
        }
        mix([122, 128, 72], [156, 132, 86], 0.5 + 0.8 * slow(p, 0.03))
    });
    wood(s, [300., 130.], 240, 12., high, |p| {
        land(p) < 0.14 || slow(p, 0.03) > 0.5
    });
    for i in 0..s.steps(12, 12, 6) {
        let p = Vec2::new(-266. + 8. * odd(i + 4) * i as f32 * 0.5, 2. + 12. * odd(i));
        palm(s, p, high(p), 8. + 3. * odd(i));
    }
    for (x, z, k) in [(-60., 250., 1.), (-36., 262., 0.4)] {
        whale(s, Vec2::new(x, z), 0.3, k);
    }
    for (x, z, a) in [(-330., -70., 0.6), (140., 220., 2.8)] {
        dhow(s, Vec2::new(x, z), a, LOW);
    }
    folk(s, &[(-290., 6.), (-288., 7.)], high(Vec2::new(-289., 6.)));
}

/// A humpback, or the top of one, and her tail. `k` is how much of a whale.
fn whale(s: &mut Site, p: Vec2, turn: f32, k: f32) {
    s.placed(p, turn, |s| {
        let skin: Colour = [62, 70, 82];
        for i in 0..7 {
            let t = i as f32 / 6.;
            let r = k * 2.6 * (PI * (0.14 + 0.76 * t)).sin();
            s.boulder(
                skin,
                Vec2::new(k * (6. - 11. * t), 0.),
                LOW - 0.4 * r,
                1.3 * r,
            );
        }
        s.taper(
            tone(skin, -8),
            [-1.6 * k, 0., 1.8 * k, 0.4 * k],
            LOW + 1. * k,
            LOW + 2.2 * k,
            [0.4 * k, 0.1 * k],
        );
        for z in [-1., 1.] {
            s.beam(
                skin,
                Vec3::new(-8.6 * k, LOW + 0.6 * k, 0.),
                Vec3::new(-10. * k, LOW + 1.6 * k, 2.2 * k * z),
                0.5 * k,
            );
        }
        if s.near() {
            let blow = [
                (0.2 * k, LOW + 1.8 * k),
                (0.9 * k, LOW + 5. * k),
                (0.3 * k, LOW + 5.6 * k),
            ];
            s.post([236, 242, 244], Vec2::new(4.6 * k, 0.), &blow, 7);
        }
    });
}

/// A galawa: a canoe with two arms, so it can't fall over. I've got six and I still do.
fn galawa(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        let side = [
            (-2.8, 0.),
            (-2.2, 0.36),
            (2.2, 0.36),
            (2.8, 0.),
            (2.2, -0.36),
            (-2.2, -0.36),
        ];
        s.polygon(OAK, &side.map(Vec2::from), lo - 0.1, lo + 0.45);
        for x in [-1., 1.] {
            s.rod(
                [196, 172, 126],
                Vec3::new(x, lo + 0.46, -1.9),
                Vec3::new(x, lo + 0.46, 1.9),
                0.06,
            );
        }
        for z in [-1.9, 1.9] {
            s.rod(
                [206, 186, 142],
                Vec3::new(-1.6, lo + 0.14, z),
                Vec3::new(1.6, lo + 0.14, z),
                0.13,
            );
        }
    });
}

/// The coelacanth: a big blue fish with its fins on sticks. Everybody thought they'd finished.
fn old_fish(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        let blue: Colour = [72, 92, 132];
        s.taper(blue, [0., 0., 1.1, 0.4], lo, lo + 0.5, [0.9, 0.2]);
        s.block(tone(blue, 8), [-0.72, 0., 0.5, 0.26], lo + 0.06, lo + 0.42);
        s.block(tone(blue, 12), [-1.08, 0., 0.34, 0.1], lo - 0.04, lo + 0.54);
        s.block(tone(blue, -8), [0.64, 0., 0.3, 0.3], lo + 0.1, lo + 0.42);
        for (x, z) in [(0.2, 0.3), (0.2, -0.3), (-0.3, 0.26), (-0.3, -0.26)] {
            s.block(tone(blue, 18), [x, z, 0.3, 0.3], lo + 0.02, lo + 0.1);
        }
        for i in 0..5 {
            let x = -0.5 + 0.24 * i as f32;
            s.block([226, 230, 236], [x, 0.16, 0.1, 0.16], lo + 0.2, lo + 0.34);
        }
    });
}

/// Where the old fish lives. It's under there, in the dark, in a cave, standing on its head.
pub(super) fn coelacanth(s: &mut Site) {
    let caught = s.phase == Some("caught");
    let half = [140., 124.];
    let high = beach(s, half, 20., true);
    for i in 0..s.steps(40, 26, 10) {
        let p = Vec2::new(-104. + 208. * odd(i), 26. - 20. * odd(i + 9));
        if p.x.abs() > 16. {
            s.boulder(
                tone(LAVA, (i % 3) as i32 * 8),
                p,
                high(p) - 0.9,
                1.1 + 1.6 * odd(i + 70),
            );
        }
    }
    for i in 0..s.steps(34, 34, 14) {
        let p = Vec2::new(-104. + 6.3 * i as f32, -30. - 50. * odd(i));
        palm(
            s,
            p,
            high(p),
            if i == 0 { 15. } else { 9. + 5. * odd(i + 3) },
        );
    }
    for i in 0..7 {
        let p = Vec2::new(-15. + 5.4 * i as f32, 3. + 2. * odd(i));
        galawa(s, p, FRAC_PI_2 + 0.2 * odd(i), high(p) + 0.1);
    }
    for (i, (x, z)) in [(-40., 62.), (8., 74.), (46., 56.)].into_iter().enumerate() {
        galawa(s, Vec2::new(x, z), 0.8 * i as f32, LOW + 0.1);
        folk(s, &[(x, z)], LOW + 0.4);
    }
    for i in 0..6 {
        let p = Vec2::new(-46. + 17. * i as f32, -50. - 12. * odd(i));
        if caught {
            hut(s, p, high(p), 2.6);
        } else {
            stone_house(s, p, 0.1 * odd(i), high(p), [7., 5., 2.7]);
        }
    }
    let p = Vec2::new(0., -8.);
    let y = high(p);
    if caught {
        // Everybody's come to look. It's one and a half metres, and it's very cross.
        s.block([176, 146, 96], [p.x, p.y, 3., 1.6], y - 0.2, y + 0.3);
        old_fish(s, p, 0.1, y + 0.3);
        let ring: Vec<_> = (0..9)
            .map(|i| Vec2::from_angle(0.7 * i as f32) * Vec2::new(2.8, 2.2) + p)
            .map(|q| (q.x, q.y))
            .collect();
        folk(s, &ring, y);
    } else {
        // A picture of it on a board, so you know who you've got to put back.
        s.block([226, 222, 206], [p.x, p.y, 3.6, 0.2], y + 0.9, y + 2.7);
        for x in [-1.5, 1.5] {
            s.block(OAK, [x, p.y - 0.14, 0.2, 0.16], y - 0.3, y + 2.6);
        }
        s.block([72, 92, 132], [0.1, p.y + 0.12, 2., 0.1], y + 1.5, y + 2.2);
        s.block(
            [72, 92, 132],
            [-1.2, p.y + 0.12, 0.6, 0.1],
            y + 1.36,
            y + 2.34,
        );
        folk(s, &[(1., -5.4), (-1., -5.), (20., -4.)], y);
    }
}

/// A mangrove: a tree up on its fingers.
fn fingers(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize) {
    let bark: Colour = [132, 106, 82];
    s.post(bark, p, &[(0.2, lo + 0.9), (0.14, lo + 0.7 * h)], 5);
    for k in 0..s.steps(6, 4, 0) {
        let v = Vec2::from_angle(1.05 * k as f32 + i as f32);
        let q = p + 1.5 * v;
        s.rod(
            bark,
            Vec3::new(p.x, lo + 1.5, p.y),
            Vec3::new(q.x, lo - 0.3, q.y),
            0.09,
        );
    }
    s.post(
        tone([82, 118, 62], (i % 5) as i32 * 7 - 14),
        p,
        &[
            (0.14 * h, lo + 0.4 * h),
            (0.36 * h, lo + 0.62 * h),
            (0.26 * h, lo + 0.86 * h),
            (0., lo + h),
        ],
        7,
    );
}

/// The mangrove at Simamboini. Different ones stand in different bits, in order, like a queue for the sea.
pub(super) fn mangrove(s: &mut Site) {
    let half = [140., 124.];
    let creek = |p: Vec2| (p.x - 18. * (0.05 * p.y).sin()).abs() - 5. - 0.07 * (p.y + 60.).max(0.);
    let high = |p: Vec2| {
        LOW + 0.4 * ease(0., 4., creek(p)) * ease(60., 46., p.y)
            + 2. * ease(-50., -72., p.y) * ease(0., 8., creek(p))
    };
    ground(s, half, [112, 98], high, |p, y, _| {
        if y < LOW + 0.14 {
            return mix([122, 142, 112], [62, 132, 142], ease(20., 70., p.y));
        }
        mix([126, 106, 86], [152, 146, 96], ease(-52., -70., p.y))
    });
    for i in 0..s.steps(330, 200, 70) {
        let p = Vec2::new(-112. + 224. * odd(i), -48. + 104. * odd(i + 400));
        if creek(p) > 2. && (p / Vec2::from(half)).length() < 0.78 {
            let tall = if i == 0 {
                11.
            } else {
                4. + 4.6 * ease(50., -40., p.y) * odd(i + 77) + 1.
            };
            fingers(s, p, high(p), tall, i);
        }
    }
    let p = Vec2::new(-26., -62.);
    fingers(s, p, high(p), 13., 3);
    for (i, (x, z)) in [(4., -6.), (-12., 22.)].into_iter().enumerate() {
        galawa(s, Vec2::new(x, z), 1.3 + 0.4 * i as f32, LOW + 0.1);
        folk(s, &[(x, z)], LOW + 0.4);
    }
    for i in 0..s.steps(30, 16, 0) {
        let p = Vec2::new(-30. + 70. * odd(i), -40. + 100. * odd(i + 8));
        bird(
            s,
            [WHITE, [92, 102, 116]][i % 2],
            p,
            TAU * odd(i),
            high(p),
            0.5,
        );
    }
    for i in 0..9 {
        let p = Vec2::new(-60. + 15. * i as f32, -78. - 8. * odd(i));
        palm(s, p, high(p), 6. + 3. * odd(i));
    }
    let p = Vec2::new(30., -72.);
    folk(s, &[(p.x, p.y), (p.x + 1.5, p.y + 1.)], high(p));
}
