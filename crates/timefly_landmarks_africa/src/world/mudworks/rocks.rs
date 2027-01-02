//! Two places made of stones: one where your grandad lives in a cave, and one everybody's gone from.
use super::*;

const GRANITE: Colour = [176, 158, 142];

/// Tenzug. The hill's at `-z` and it's all one big pile, and the houses are made like a honeycomb.
pub(super) fn tenzug(s: &mut Site) {
    let empty = s.phase == Some("empty");
    let high = |p: Vec2| {
        let up = ease(-10., -84., p.y + 7. * (0.06 * p.x).sin());
        LOW + 1. + 40. * up.powf(1.2) + 1.6 * slow(p, 0.07) * (0.2 + up)
    };
    ground(s, [108., 98.], [108, 98], high, |p, _, steep| {
        let bare = ease(0.1, 0.5, 0.8 * steep + 0.4 * slow(p, 0.11));
        let earth = mix([196, 142, 102], [152, 156, 86], 0.5 + 0.8 * slow(p, 0.07));
        mix(earth, GRANITE, bare * ease(4., -14., p.y))
    });
    for i in 0..s.steps(130, 84, 34) {
        // Nobody stacked them. They've just always been about to fall off.
        let p = Vec2::new(-98. + 196. * odd(i), -16. - 74. * odd(i + 200));
        if (p / Vec2::new(108., 98.)).length() > 0.84 || (p.x - 16.).abs() < 9. && p.y > -46. {
            continue;
        }
        let r = 1.6 + 3.4 * odd(i + 77).powi(2);
        let y = high(p) - 0.45 * r;
        s.boulder(tone(GRANITE, (i % 5) as i32 * 7 - 14), p, y, r);
        if i % 4 == 0 && r > 2.4 {
            s.boulder(
                tone(GRANITE, 10),
                p + Vec2::new(0.4, 0.2),
                y + 1.55 * r,
                0.62 * r,
            );
        }
    }
    // The very top one.
    s.boulder(
        tone(GRANITE, 8),
        Vec2::new(-8., -90.),
        high(Vec2::new(-8., -90.)) - 1.,
        5.4,
    );
    shrine(s, high(Vec2::new(16., -34.)), empty);
    for (k, (x, z, n)) in [
        (-46., 22., 9),
        (0., 34., 13),
        (48., 18., 9),
        (-78., 48., 7),
        (78., 50., 7),
    ]
    .into_iter()
    .enumerate()
    {
        compound(s, Vec2::new(x, z), n, k, empty, &high);
    }
    if empty {
        for i in 0..12 {
            let p = Vec2::new(-14. + 2.6 * (i % 6) as f32, 62. + 3. * (i / 6) as f32);
            s.figure([176, 156, 106], p, high(p), 1.7);
            s.rod(
                [62, 50, 42],
                Vec3::new(p.x + 0.4, high(p) + 0.6, p.y),
                Vec3::new(p.x + 0.4, high(p) + 2.2, p.y),
                0.05,
            );
        }
    } else {
        for i in 0..16 {
            let p = Vec2::new(-60. + 120. * odd(i), 50. + 16. * odd(i + 9));
            folk(s, &[(p.x, p.y)], high(p));
        }
        for i in 0..7 {
            let p = Vec2::new(-40. + 13. * i as f32, 74. + 6. * odd(i));
            cow(s, p, 6. * odd(i + 8), high(p), i);
        }
    }
    for (x, z) in [(-22., 54.), (30., 58.), (-90., 16.)] {
        baobab(
            s,
            Vec3::new(x, high(Vec2::new(x, z)) - 0.4, z),
            13.,
            1.9,
            true,
        );
    }
}

/// Everybody's rooms in a ring with a wall between, so the whole house is the fence. Granny's got the one with the pattern.
fn compound(s: &mut Site, c: Vec2, n: usize, k: usize, empty: bool, high: &dyn Fn(Vec2) -> f32) {
    let r = 1.35 * n as f32;
    for i in 0..n {
        let a = TAU * i as f32 / n as f32 + 0.5 * k as f32;
        let p = c + Vec2::from_angle(a) * r;
        let q = c + Vec2::from_angle(a + TAU / n as f32) * r;
        let y = high(p);
        let mud = tone(MUD, ((i * 5 + k) % 4) as i32 * 7 - 12);
        let h = if empty { 0.9 + 1.5 * odd(i + k) } else { 2.5 };
        if empty {
            s.ring(tone(mud, -24), p, [2.1, 2.6], y - 0.6, y + h);
        } else {
            s.post(mud, p, &[(2.7, y - 0.6), (2.5, y + h)], 12);
            s.ring(tone(mud, 6), p, [2.1, 2.55], y + h - 0.1, y + h + 0.45);
            if i % 3 == 1 {
                // You store the millet in that one. It's got a hat.
                s.post(
                    mud,
                    p + Vec2::new(3.2, 1.6),
                    &[(1., y - 0.4), (1.3, y + 1.6)],
                    10,
                );
                s.post(
                    THATCH,
                    p + Vec2::new(3.2, 1.6),
                    &[(1.9, y + 1.5), (0., y + 2.9)],
                    10,
                );
            }
        }
        if i > 0 {
            s.walling(
                tone(mud, -6),
                [p, q],
                0.45,
                [y.min(high(q)) - 0.6, y + if empty { 0.9 } else { 1.7 }],
            );
        }
    }
}

/// The cave. He's been dead for hundreds of years and he's still the one you ask.
fn shrine(s: &mut Site, y: f32, empty: bool) {
    let (x, z) = (16., -36.);
    for (dx, dz, r, v) in [
        (-7., 0., 5., -1.6),
        (7.4, -1., 5.4, -1.8),
        (-4., -7., 6., 0.),
        (5., -8., 6., 0.),
    ] {
        s.boulder(tone(GRANITE, -6), Vec2::new(x + dx, z + dz), y + v, r);
    }
    s.block([52, 42, 38], [x, z - 3., 9., 3.], y - 1., y + 5.);
    s.boulder(tone(GRANITE, 6), Vec2::new(x, z - 3.), y + 4.6, 8.4);
    for i in 0..if empty { 3 } else { 9 } {
        let p = Vec2::new(x - 3.6 + 0.9 * i as f32, z + 1. + 0.8 * odd(i));
        s.post(
            [[156, 92, 66], [226, 212, 186]][i % 2],
            p,
            &[(0.24, y - 0.4), (0.42, y + 0.3), (0.2, y + 0.6)],
            7,
        );
    }
    if !empty {
        folk(
            s,
            &[
                (x - 2., z + 5.),
                (x, z + 6.),
                (x + 2., z + 5.),
                (x + 4., z + 7.),
            ],
            y - 0.8,
        );
    }
}

/// Es-Souk. It means the market. It's in a valley with black hills, and everything in it's been carried there by a camel.
pub(super) fn essouk(s: &mut Site) {
    let busy = s.phase == Some("busy");
    let wadi = |p: Vec2| (p.x + 62. + 9. * (0.04 * p.y).sin()).abs();
    let high = |p: Vec2| {
        let hill = 24. * ease(70., 104., p.x + 8. * (0.07 * p.y).sin());
        LOW + 2.2 + hill - 1.5 * ease(15., 6., wadi(p)) + 0.3 * slow(p, 0.07)
    };
    ground(s, [112., 100.], [112, 100], high, |p, _, steep| {
        if wadi(p) < 11. {
            return [242, 218, 176];
        }
        let sand = mix([226, 186, 136], [202, 156, 112], 0.5 + 0.8 * slow(p, 0.06));
        mix(sand, [96, 78, 70], ease(0.25, 0.7, steep))
    });
    let stone: Colour = [156, 126, 104];
    for i in 0..s.steps(42, 42, 24) {
        let (a, b) = (i % 6, i / 6);
        if (a, b) == (2, 3) || (a, b) == (3, 3) || b == 4 && a == 2 {
            continue;
        }
        let p = Vec2::new(
            -34. + 17. * a as f32 + 4. * odd(i),
            -78. + 24. * b as f32 + 5. * odd(i + 50),
        );
        let (l, w) = (11. + 3. * odd(i + 8), 12. + 4. * odd(i + 18));
        let y = high(p);
        let c = tone(stone, (i % 4) as i32 * 7 - 10);
        if busy {
            // A house is a yard with some rooms round the edge, so the camels can come in and sit down.
            s.block(c, [p.x, p.y - 0.34 * w, l, 0.32 * w], y - 0.8, y + 3.);
            s.block(
                c,
                [p.x - 0.36 * l, p.y + 0.14 * w, 0.28 * l, 0.72 * w],
                y - 0.8,
                y + 2.8,
            );
            s.block(
                tone(c, -8),
                [p.x + 0.47 * l, p.y + 0.1 * w, 0.5, 0.8 * w],
                y - 0.8,
                y + 1.9,
            );
            s.block(
                tone(c, -8),
                [p.x + 0.2 * l, p.y + 0.48 * w, 0.5 * l, 0.5],
                y - 0.8,
                y + 1.9,
            );
        } else if s.near() || i % 2 == 0 {
            s.rooms_left(c, [p.x, p.y, l, w], [2, 2], 0.7, [y - 0.4, 1.1]);
        }
    }
    let y = high(Vec2::new(8., 0.));
    if busy {
        s.block([226, 206, 172], [8., 20., 13., 10.], y - 0.8, y + 3.4);
        s.taper(
            [226, 206, 172],
            [8., 25., 3., 3.],
            y - 0.8,
            y + 7.,
            [1.8, 1.8],
        );
        for i in 0..14 {
            let p = Vec2::new(-4. + 24. * odd(i), -10. + 18. * odd(i + 30));
            folk(s, &[(p.x, p.y), (p.x + 1.4, p.y + 0.8)], high(p));
            let c: Colour = [
                [186, 62, 52],
                [72, 96, 142],
                [226, 182, 82],
                [232, 226, 212],
            ][i % 4];
            s.block(
                c,
                [p.x + 0.7, p.y - 1.2, 1.9, 1.3],
                high(p) - 0.1,
                high(p) + 0.66,
            );
        }
        for i in 0..14 {
            let t = i as f32;
            let p = Vec2::new(-60. + 3. * (0.5 * t).sin(), -70. + 11. * t);
            camel(s, p, 0.25 * TAU, high(p));
            // That's salt, those flat ones. And the little bag's gold, and it's just been round discs, with no writing on.
            s.block(
                [236, 232, 226],
                [p.x + 0.8, p.y, 0.3, 1.3],
                high(p) + 1.4,
                high(p) + 2.3,
            );
        }
    } else {
        for i in 0..s.steps(70, 44, 12) {
            let p = Vec2::new(-40. + 104. * odd(i), -84. + 168. * odd(i + 90));
            s.boulder(stone, p, high(p) - 0.1, 0.4 + 0.4 * odd(i + 7));
        }
        for i in 0..5 {
            let p = Vec2::new(-58. + 5. * odd(i), 10. + 9. * i as f32);
            camel(s, p, 1. + odd(i), high(p));
        }
        folk(s, &[(0., 4.), (2., 5.), (12., -2.)], y);
        for d in [-4., 4.] {
            tent(
                s,
                [226, 216, 192],
                Vec2::new(-28. + d, 82.),
                high(Vec2::new(-28. + d, 82.)),
            );
        }
    }
    writing(s, &high);
    for i in 0..16 {
        let z = -88. + 11.4 * i as f32;
        let p = Vec2::new(
            -62. - 9. * (0.04 * z).sin() + 13. * [1., -1.][i % 2],
            z + 4. * odd(i),
        );
        thorn(s, p, high(p), 4. + 2. * odd(i + 3));
    }
}

/// Big black rocks with writing on. Somebody's put that there isn't a better market than this one, or words to that effect.
fn writing(s: &mut Site, high: &dyn Fn(Vec2) -> f32) {
    for (i, z) in [-40., -8., 26., 54.].into_iter().enumerate() {
        let p = Vec2::new(68., z);
        let y = high(p);
        s.taper(
            [86, 70, 64],
            [p.x, z, 5., 9.],
            y - 1.,
            y + 4.6 + i as f32,
            [3.6, 7.],
        );
        if s.near() {
            for k in 0..9 {
                let u = z - 2.8 + 0.7 * k as f32;
                let v = y + 1.7 + 0.5 * (k % 2) as f32;
                let x = p.x - 2.5 + 0.7 * (v - y + 1.) / 5.6;
                s.rod(
                    [222, 196, 166],
                    Vec3::new(x - 0.03, v, u),
                    Vec3::new(x + 0.06, v + 0.8, u + 0.25),
                    0.05,
                );
            }
        }
    }
}
