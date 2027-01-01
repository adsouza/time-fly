//! Lakes and rivers and one very high bridge.
use super::*;

const PINK: Colour = [226, 136, 152];
const SALT: Colour = [242, 238, 232];

/// Lake Retba. You're on the bottom bit and the lake's at `+z`. It's pink because there's something tiny living in it.
pub(super) fn retba(s: &mut Site) {
    let green = s.phase == Some("green");
    let water: Colour = if green { [112, 146, 112] } else { PINK };
    let level = if green { 0.5 } else { 0. };
    let wet = |p: Vec2| p.y + 6. - 7. * (0.045 * p.x + 0.6).sin();
    let high = |p: Vec2| {
        let dune = 3. * ease(-44., -84., p.y) * (1. + 0.5 * slow(p, 0.07));
        LOW + level + 1.3 * ease(1., -12., wet(p)) + dune.max(0.)
    };
    ground(s, [114., 100.], [96, 84], high, |p, _, _| {
        if wet(p) > 0. {
            return if green {
                water
            } else {
                mix(water, [206, 112, 132], ease(10., 70., wet(p)))
            };
        }
        let sand = mix([232, 206, 166], [212, 184, 142], 0.5 + 0.8 * slow(p, 0.06));
        if green {
            sand
        } else {
            mix(SALT, sand, ease(-1., -9., wet(p)))
        }
    });
    let shore = |x: f32| 7. * (0.045 * x + 0.6).sin() - 6.;
    for i in 0..13 {
        let x = -90. + 15. * i as f32;
        let p = Vec2::new(x, shore(x) - 15. - 6. * odd(i));
        // Everybody's got their own heap, and it's got a sign in so nobody takes it.
        let r = if green { 1.7 } else { 3.2 + 2. * odd(i + 4) };
        let y = high(p);
        let c = if green {
            [206, 198, 186]
        } else {
            tone(SALT, -((i % 3) as i32) * 7)
        };
        s.post(
            c,
            p,
            &[(r, y - 0.3), (0.55 * r, y + 0.5 * r), (0.06, y + 0.85 * r)],
            12,
        );
        if !green {
            s.rod(
                OAK,
                Vec3::new(p.x, y + 0.6 * r, p.y),
                Vec3::new(p.x, y + 0.85 * r + 1., p.y),
                0.05,
            );
        }
    }
    let top = LOW + level;
    if green {
        for i in 0..10 {
            let x = -76. + 17. * i as f32;
            canoe(
                s,
                Vec2::new(x, shore(x) - 5.),
                1.4 + 0.3 * odd(i),
                high(Vec2::new(x, shore(x) - 5.)),
            );
        }
        pipe(s, &high);
    } else {
        for i in 0..22 {
            let p = Vec2::new(-92. + 184. * odd(i), 16. + 56. * odd(i + 40));
            if (p / Vec2::new(114., 100.)).length() > 0.86 {
                continue;
            }
            canoe(s, p, 6. * odd(i + 7), top);
            s.boulder(SALT, p, top + 0.1, 0.62);
            // He's standing on the bottom. You can't sink in this one even if you try, you just bob.
            folk(s, &[(p.x + 1.6, p.y + 1.2)], top - 0.5);
            s.rod(
                OAK,
                Vec3::new(p.x + 1.9, top - 0.3, p.y + 1.2),
                Vec3::new(p.x + 2.2, top + 2.1, p.y + 1.5),
                0.05,
            );
        }
        for i in 0..18 {
            let x = -84. + 9.6 * i as f32;
            let p = Vec2::new(x, shore(x) - 5. - 7. * odd(i + 12));
            let y = high(p);
            folk(s, &[(p.x, p.y)], y);
            s.post(
                [[62, 122, 162], [206, 82, 62], [242, 196, 72]][i % 3],
                p,
                &[(0.2, y + 1.7), (0.34, y + 1.95)],
                8,
            );
        }
    }
    for (i, x) in [-74., -48., 30., 62.].into_iter().enumerate() {
        let p = Vec2::new(x, -52. - 7. * odd(i));
        hut(s, p, high(p) - 0.1, 2.6);
    }
    for i in 0..11 {
        let p = Vec2::new(-86. + 17. * i as f32, -66. - 8. * odd(i + 2));
        if (p / Vec2::new(114., 100.)).length() < 0.92 {
            palm(s, p, high(p), 7. + 4. * odd(i));
        }
    }
}

/// The rain went in the wrong lake, so now they've got to get it out again with a pump.
fn pipe(s: &mut Site, high: &dyn Fn(Vec2) -> f32) {
    let p = Vec2::new(18., -14.);
    let y = high(p);
    s.block([226, 168, 52], [p.x, p.y, 3.4, 1.8], y - 0.2, y + 1.9);
    for k in 0..8 {
        let (a, b) = (
            Vec2::new(18., 4. - 11. * k as f32),
            Vec2::new(18., -7. - 11. * k as f32),
        );
        s.rod(
            [62, 92, 122],
            Vec3::new(a.x + 2.2, high(a) + 0.3, a.y),
            Vec3::new(b.x + 2.2, high(b) + 0.3, b.y),
            0.3,
        );
    }
    for i in 0..12 {
        let q = Vec2::new(22. + 2. * odd(i), -12. - 5. * i as f32);
        folk(s, &[(q.x, q.y)], high(q));
    }
}

/// Mole. There's a big step down and a pond at the bottom, and that's the elephants' bath. West's at `+z`.
pub(super) fn mole(s: &mut Site) {
    let caravan = s.phase == Some("caravan");
    let pond = |p: Vec2| {
        ((p - Vec2::new(4., 44.)) / Vec2::new(40., 24.)).length() + 0.1 * (0.11 * p.x).sin()
    };
    let high = |p: Vec2| {
        let up = ease(4., -22., p.y + 5. * (0.06 * p.x).sin());
        let bank = ease(0.94, 1.3, pond(p));
        LOW + 1.6 * bank + 24. * up + 0.8 * slow(p, 0.06) * bank
    };
    ground(s, [114., 102.], [104, 94], high, |p, _, steep| {
        if pond(p) < 0.99 {
            return [122, 146, 132];
        }
        let grass = mix([196, 178, 102], [132, 148, 76], 0.5 + 0.9 * slow(p, 0.05));
        let grass = mix([176, 132, 96], grass, ease(1., 1.35, pond(p)));
        mix(grass, [178, 126, 92], ease(0.5, 1.1, steep))
    });
    for (i, (x, z, k)) in [
        (-8., 42., 1.),
        (4., 50., 1.12),
        (16., 40., 0.95),
        (34., 36., 0.6),
        (-40., 48., 1.05),
        (-46., 53., 0.5),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        let deep = if pond(p) < 0.9 { 1.2 } else { 0. };
        elephant(s, p, 1.1 * i as f32, high(p) - deep, k);
    }
    for (x, z, t) in [(-20., 67., 0.2), (30., 64., 2.8)] {
        let p = Vec2::new(x, z);
        croc(s, p, t, high(p));
    }
    for i in 0..16 {
        // Kob. They all drink at the same time so somebody's always looking.
        let p = Vec2::new(44. + 26. * odd(i), 42. + 32. * odd(i + 20));
        let b = Beast {
            coat: [196, 126, 76],
            size: [1.5, 1.05, 0.44],
            horns: if i % 3 == 0 { 0.5 } else { 0. },
        };
        beast(s, b, p, 2.6 + odd(i + 9), high(p));
    }
    for i in 0..7 {
        let p = Vec2::new(-14. + 9. * odd(i) * 3., 30. + 3. * odd(i + 5));
        bird(s, WHITE, p, 6. * odd(i), high(p).max(LOW), 0.5);
    }
    if caravan {
        for i in 0..13 {
            // Salt goes down and kola nuts go up. The donkeys don't get a say.
            let p = Vec2::new(-78. + 12. * i as f32, -44. - 3. * (0.9 * i as f32).sin());
            let y = high(p);
            let b = Beast {
                coat: [146, 132, 122],
                size: [1.5, 1.1, 0.46],
                horns: 0.,
            };
            beast(s, b, p, 0., y);
            s.block(
                if i % 2 == 0 { SALT } else { [156, 96, 62] },
                [p.x, p.y, 0.7, 1.2],
                y + 0.9,
                y + 1.5,
            );
            folk(s, &[(p.x + 3.4, p.y + 0.9)], y);
        }
    } else {
        lodge(s, &high);
    }
    for i in 0..s.steps(54, 54, 30) {
        let a = 2.4 * i as f32;
        let p = Vec2::from_angle(a) * Vec2::new(104., 92.) * (0.4 + 0.5 * odd(i));
        let path = (p.y + 44.).abs() < 12. || p.y < -30. && p.x.abs() < 46. && p.y > -62.;
        if pond(p) > 1.5 && !path && !(p.x > 40. && p.y > 36.) {
            bush(
                s,
                p,
                high(p),
                if i % 3 == 0 { 9. } else { 6. } + 2. * odd(i + 4),
                i,
            );
        }
    }
    let p = Vec2::new(62., -62.);
    baobab(s, Vec3::new(p.x, high(p) - 0.4, p.y), 17., 2.4, true);
}

/// Where you stay. You have your breakfast on the edge and watch somebody else have a bath.
fn lodge(s: &mut Site, high: &dyn Fn(Vec2) -> f32) {
    for k in 0..4 {
        let p = Vec2::new(-34. + 20. * k as f32, -44.);
        let y = high(p);
        s.block([226, 206, 172], [p.x, p.y, 15., 7.], y - 1.2, y + 2.9);
        s.ridged(THATCH, [p.x, p.y, 17., 9.6], y + 2.8, 3.);
        s.patch(
            DARK,
            Vec3::new(p.x, y, p.y + 3.54),
            Vec2::Y,
            [-3.6, -2.6],
            [0., 2.1],
        );
        s.patch(
            [86, 112, 122],
            Vec3::new(p.x + 2., y, p.y + 3.54),
            Vec2::Y,
            [-1.6, 1.6],
            [0.9, 2.1],
        );
    }
    let p = Vec2::new(0., -30.);
    let y = high(Vec2::new(0., -33.)) + 0.4;
    s.block(OAK, [p.x, p.y, 16., 7.], y, y + 0.3);
    for (x, z) in [(-7., 3.), (7., 3.), (0., 3.)] {
        s.rod(
            OAK,
            Vec3::new(x, y - 7., p.y + z),
            Vec3::new(x, y + 1.2, p.y + z),
            0.16,
        );
    }
    s.block(OAK, [p.x, p.y + 3.3, 16., 0.1], y + 1.15, y + 1.28);
    folk(
        s,
        &[(-5., -28.4), (-2., -28.), (1., -28.2), (5., -28.6)],
        y + 0.3,
    );
}

/// The seven trees that hold the bridges up. They didn't ask, but they're very good about it.
const POSTS: [(f32, f32); 7] = [
    (-58., 22.),
    (-36., -12.),
    (-4., -28.),
    (26., -12.),
    (50., 14.),
    (20., 34.),
    (-20., 38.),
];

/// Kakum. It's forty metres up and it wobbles.
pub(super) fn kakum(s: &mut Site) {
    let high = |p: Vec2| LOW + 1. + 1.6 * slow(p, 0.05) * 0.5 + 0.9;
    ground(s, [96., 84.], [44, 38], high, |p, _, _| {
        mix([72, 92, 52], [112, 96, 66], 0.5 + 0.8 * slow(p, 0.07))
    });
    for (i, (x, z)) in POSTS.into_iter().enumerate() {
        let p = Vec2::new(x, z);
        giant(s, p, high(p), 54., i);
    }
    for i in 0..s.steps(110, 80, 46) {
        let p = Vec2::from_angle(2.4 * i as f32)
            * Vec2::new(90., 78.)
            * (0.1 + 0.9 * (i as f32 / 110.)).sqrt()
            * 0.98;
        if POSTS.iter().any(|&(x, z)| p.distance(Vec2::new(x, z)) < 6.) {
            continue;
        }
        let h = 20. + 11. * odd(i + 3);
        let y = high(p);
        s.post([112, 92, 72], p, &[(0.5, y - 0.5), (0.3, y + 0.8 * h)], 5);
        let c = tone([62, 108, 56], (i % 5) as i32 * 8 - 16);
        s.boulder(c, p, y + 0.6 * h, 0.24 * h);
    }
    if s.phase == Some("walk") {
        let v = high(Vec2::ZERO) + 38.;
        for (i, &(x, z)) in POSTS.iter().enumerate() {
            s.ring(OAK, Vec2::new(x, z), [1., 3.2], v - 0.2, v + 0.1);
            let (x2, z2) = POSTS[(i + 1) % 7];
            bridge(s, Vec2::new(x, z), Vec2::new(x2, z2), v);
        }
    } else {
        // These are the black monkeys with a white beard. They've always had bridges.
        for (i, &(x, z)) in POSTS.iter().enumerate() {
            let y = high(Vec2::new(x, z)) + 37.;
            s.rod(
                [112, 92, 72],
                Vec3::new(x, y, z),
                Vec3::new(x + 6., y + 0.6, z + 2.),
                0.25,
            );
            s.boulder([62, 56, 56], Vec2::new(x + 4., z + 1.3), y + 0.3, 0.55);
            s.boulder(WHITE, Vec2::new(x + 4.4, z + 1.5), y + 1., 0.3);
            s.rod(
                [62, 56, 56],
                Vec3::new(x + 3.8, y + 0.3, z + 1.3),
                Vec3::new(x + 3.6, y - 1.6, z + 1.2),
                0.07 + 0.001 * i as f32,
            );
        }
    }
}

/// A tree that's taller than the other trees. It's got walls at the bottom to lean on.
fn giant(s: &mut Site, p: Vec2, lo: f32, h: f32, i: usize) {
    let bark: Colour = [172, 156, 136];
    s.post(
        bark,
        p,
        &[(1.7, lo - 0.6), (1.1, lo + 5.), (0.8, lo + 0.86 * h)],
        9,
    );
    for k in 0..4 {
        let d = Vec2::from_angle(0.5 * i as f32 + 1.57 * k as f32);
        let q = p + 3.6 * d;
        s.rod(
            bark,
            Vec3::new(q.x, lo - 0.3, q.y),
            Vec3::new(p.x, lo + 6.5, p.y),
            0.42,
        );
    }
    let leaf = tone([82, 128, 62], (i % 3) as i32 * 9 - 9);
    s.boulder(leaf, p, lo + 0.84 * h, 0.16 * h);
    for k in 0..5 {
        let d = Vec2::from_angle(1.26 * k as f32 + i as f32) * 6.6;
        s.rod(
            bark,
            Vec3::new(p.x, lo + 0.78 * h, p.y),
            Vec3::new(p.x + d.x, lo + 0.87 * h, p.y + d.y),
            0.3,
        );
        s.boulder(tone(leaf, (k % 3) * 7 - 7), p + d, lo + 0.82 * h, 4.4);
    }
}

/// Rope and a plank, and a net so you don't go out the side. It sags in the middle where everybody stops.
fn bridge(s: &mut Site, a: Vec2, b: Vec2, v: f32) {
    let n = s.steps(12, 6, 3);
    let at = |k: usize| {
        let t = k as f32 / n as f32;
        (a.lerp(b, t), v - 8. * t * (1. - t))
    };
    let side = (b - a).normalize().perp() * 0.45;
    for k in 0..n {
        let ((p, y), (q, z)) = (at(k), at(k + 1));
        s.rod(
            [216, 196, 156],
            Vec3::new(p.x, y, p.y),
            Vec3::new(q.x, z, q.y),
            0.2,
        );
        for d in [-1., 1.] {
            let (p, q) = (p + d * side, q + d * side);
            s.rod(
                [226, 216, 186],
                Vec3::new(p.x, y + 1.2, p.y),
                Vec3::new(q.x, z + 1.2, q.y),
                0.05,
            );
            if s.near() {
                s.rod(
                    [226, 216, 186],
                    Vec3::new(p.x, y + 0.1, p.y),
                    Vec3::new(q.x, z + 1.2, q.y),
                    0.025,
                );
                s.rod(
                    [226, 216, 186],
                    Vec3::new(p.x, y + 1.2, p.y),
                    Vec3::new(q.x, z + 0.1, q.y),
                    0.025,
                );
            }
        }
        if s.near() && k % 4 == 2 {
            folk(s, &[(p.x, p.y)], y + 0.1);
        }
    }
}

/// The Baoulé. It goes all the way up and then changes its mind. The river goes round you, and the rocks are in the middle.
pub(super) fn baoule(s: &mut Site) {
    let old = s.phase == Some("painters");
    let bend = |p: Vec2| (((p - Vec2::new(0., 24.)) / Vec2::new(76., 84.)).length() - 1.) * 78.;
    let wet = |p: Vec2| {
        if p.y > 24. {
            ((p.x.abs() - 76.) * 0.98).abs()
        } else {
            bend(p).abs()
        }
    };
    let high = |p: Vec2| {
        let bank = ease(7., 15., wet(p));
        LOW + 2.4 * bank + 0.7 * slow(p, 0.06) * bank
    };
    ground(s, [112., 104.], [104, 96], high, |p, _, _| {
        if wet(p) < 8.5 {
            return [112, 142, 126];
        }
        let dry = mix([206, 172, 106], [156, 156, 82], 0.5 + 0.9 * slow(p, 0.05));
        mix([92, 128, 66], dry, ease(12., 24., wet(p)))
    });
    shelter(s, high(Vec2::ZERO), old);
    for i in 0..s.steps(64, 64, 36) {
        // All the trees stand next to the river because that's where the drink is.
        let a = TAU * i as f32 / 64.;
        let r = if i % 2 == 0 { 0.76 } else { 1.2 };
        let p =
            Vec2::new(0., 24.) + Vec2::from_angle(a) * Vec2::new(76., 84.) * (r + 0.05 * odd(i));
        if p.y < 24. && (p / Vec2::new(112., 104.)).length() < 0.92 {
            bush(s, p, high(p), 8. + 4. * odd(i + 5), i);
        }
    }
    if old {
        for (i, (x, z)) in [(-44., 40.), (-32., 52.), (36., 50.), (48., 40.)]
            .into_iter()
            .enumerate()
        {
            let p = Vec2::new(x, z);
            elephant(s, p, 1.3 * i as f32, high(p), 0.9 + 0.1 * (i % 2) as f32);
        }
        for i in 0..14 {
            let p = Vec2::new(-20. + 44. * odd(i), 44. + 26. * odd(i + 8));
            let b = Beast {
                coat: [186, 122, 76],
                size: [1.9, 1.35, 0.5],
                horns: 0.6,
            };
            beast(s, b, p, 6. * odd(i + 2), high(p));
        }
    } else {
        for i in 0..18 {
            let p = Vec2::new(-46. + 92. * odd(i), 38. + 32. * odd(i + 8));
            cow(s, p, 6. * odd(i + 2), high(p), i);
        }
        folk(s, &[(-10., 36.), (14., 40.)], high(Vec2::new(0., 38.)));
        for i in 0..6 {
            let p = Vec2::new(-38. - 4. * odd(i), -8. + 5. * i as f32);
            // Somebody's under each of these. Nobody's written down who.
            s.boulder([156, 132, 112], p, high(p) - 0.4, 1.3 + 0.4 * odd(i));
        }
        for (x, z) in [(34., 6.), (41., 10.), (35., 14.)] {
            let p = Vec2::new(x, z);
            hut(s, p, high(p) - 0.1, 2.5);
        }
    }
    for (x, z) in [(-50., 14.), (52., 24.)] {
        let p = Vec2::new(x, z);
        baobab(s, Vec3::new(x, high(p) - 0.4, z), 14., 2., true);
    }
}

/// A rock with a roof. You can draw under it even when it's raining, so they did.
fn shelter(s: &mut Site, y: f32, old: bool) {
    let c: Colour = [186, 142, 112];
    s.taper(c, [0., -16., 46., 16.], y - 1.4, y + 5., [44., 14.]);
    s.taper(
        tone(c, 12),
        [0., -13., 52., 24.],
        y + 4.9,
        y + 9.,
        [46., 17.],
    );
    s.taper(
        tone(c, -8),
        [-6., -16., 30., 14.],
        y + 8.9,
        y + 14.,
        [20., 8.],
    );
    for i in 0..9 {
        let p = Vec2::new(-28. + 7. * i as f32, 1. + 5. * odd(i));
        if p.x.abs() > 12. {
            s.boulder(tone(c, -10), p, y - 0.5, 1.2 + 1.2 * odd(i + 4));
        }
    }
    let wall = |u: f32, v: f32| Vec3::new(u, y + v, -8. - 0.2 * v + 0.12);
    let n = if s.near() { 9 } else { 0 };
    for k in 0..n {
        let u = -17. + 4. * k as f32;
        let red = if k % 3 == 1 {
            [232, 222, 206]
        } else {
            [156, 56, 42]
        };
        // It's a cow. Or it's an antelope. It's definitely got four legs.
        s.rod(red, wall(u, 2.6), wall(u + 1.5, 2.6), 0.17);
        for d in [0.1, 0.4, 1.1, 1.4] {
            s.rod(red, wall(u + d, 2.5), wall(u + d, 1.6), 0.06);
        }
        s.rod(red, wall(u + 1.5, 2.7), wall(u + 1.9, 3.2), 0.1);
        s.rod(red, wall(u + 1.8, 3.2), wall(u + 1.5, 3.8), 0.05);
    }
    if old {
        folk(s, &[(-6., -5.4), (2., -5.2), (9., -5.4)], y);
        s.boulder([232, 132, 52], Vec2::new(0., 2.), y - 0.1, 0.5);
        folk(s, &[(-2., 3.4), (2., 3.2)], y);
    }
}
