//! Houses: some have got an upstairs, some have got a pot on top, some are underground and some are in the water.
use super::*;

/// A big square mud house with another one on top of a bit of it. The dads sleep upstairs.
fn two_up(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y: f32, side: f32) {
    mudhouse(s, c, [x, z, l, w], y, 3.2);
    mudhouse(
        s,
        tone(c, 8),
        [x + 0.22 * l * side, z - 0.14 * w, 0.52 * l, 0.66 * w],
        y + 3.9,
        2.4,
    );
}

/// Koumi. All the houses lean on each other, and the alleys go round and round so the baddies get lost.
pub(super) fn koumi(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [98., 88.];
    // There's a step in the ground, and then there's a ditch each side.
    let ditch = |p: Vec2| ease(5., 2., (p.x.abs() - 68.).abs()) * ease(64., 50., p.y.abs());
    let high = |p: Vec2| {
        LOW + 1. + 4. * ease(-14., -26., p.y) - if now { 0.5 } else { 1. } * ditch(p).min(0.9)
    };
    ground(s, half, [98, 88], high, |p, _, steep| {
        let c = mix(red(p, 0.3), [162, 122, 98], ease(0.3, 0.8, steep));
        mix(c, [152, 92, 66], 0.7 * ditch(p))
    });
    let c: Colour = [186, 122, 84];
    for i in 0..20 {
        let (a, b) = (i % 5, i / 5);
        let z = -40. + 17.5 * b as f32 + 2. * (odd(i) - 0.5);
        let x = -40. + 19.6 * a as f32 + 5. * (odd(i + 40) - 0.5);
        // That's the square in the middle, where the masks come.
        if (a == 2 && b == 2) || (z + 20.).abs() < 9. && b == 1 {
            continue;
        }
        let y = high(Vec2::new(x, z)).min(high(Vec2::new(x, z + 6.)));
        let c = tone(c, (i % 4) as i32 * 7 - 10);
        two_up(s, c, [x, z, 11., 7.6], y, if i % 2 == 0 { 1. } else { -1. });
        mudhouse(s, tone(c, -6), [x + 7.6, z + 1., 5., 5.4], y, 2.8);
        if now && i % 4 == 1 {
            s.block(TIN, [x + 7.6, z + 1., 5.4, 5.8], y + 3.2, y + 3.42);
        }
        let g = Vec2::new(x - 6.9, z + 1.6);
        // A round one for the grain, with a hat.
        s.post(c, g, &[(1.1, y - 0.4), (1.25, y + 1.6), (1.1, y + 2.5)], 9);
        s.post(THATCH, g, &[(1.7, y + 2.3), (0., y + 3.8)], 9);
    }
    let y = high(Vec2::new(0., -2.));
    for (i, (x, z)) in [(-5., -7.), (6., 3.), (-20., 32.), (24., 30.)]
        .into_iter()
        .enumerate()
    {
        let p = Vec2::new(x, z);
        let y = high(p);
        s.post(
            [126, 82, 62],
            p,
            &[(1.1, y - 0.3), (0.9, y + 0.8), (0., y + 1.7)],
            8,
        );
        if s.near() {
            s.boulder(
                [232, 222, 202],
                p + Vec2::new(0.2, 0.),
                y + 1.35,
                0.3 + 0.02 * i as f32,
            );
        }
    }
    for i in 0..18 {
        let p = Vec2::from_angle(TAU * i as f32 / 18.) * Vec2::new(8.6, 6.) + Vec2::new(0., -2.);
        folk(s, &[(p.x, p.y)], y);
    }
    for i in 0..5 {
        masked(
            s,
            Vec2::new(-3.2 + 1.6 * i as f32, -2. + 1.2 * (i % 2) as f32),
            y,
            i,
        );
    }
    for i in 0..s.steps(30, 30, 16) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::new(82., 73.) * (0.94 + 0.08 * odd(i + 9));
        let p = p.clamp_length_max(84.);
        if (p.x.abs() - 68.).abs() > 7. {
            bush(s, p, high(p), 6. + 4. * odd(i + 3), i);
        }
    }
}

/// Somebody who's all leaves, with a face on a board. You're not supposed to say who it is.
fn masked(s: &mut Site, p: Vec2, y: f32, i: usize) {
    if !s.near() {
        return;
    }
    s.post(
        [[122, 92, 58], [92, 112, 58]][i % 2],
        p,
        &[(0.75, y - 0.1), (0.62, y + 1.), (0.3, y + 1.6)],
        8,
    );
    s.block([176, 62, 46], [p.x, p.y + 0.3, 0.5, 0.12], y + 1.3, y + 2.2);
    s.block(WHITE, [p.x, p.y + 0.3, 0.34, 0.16], y + 1.6, y + 1.9);
    s.block([52, 44, 40], [p.x, p.y + 0.3, 0.22, 0.12], y + 2.1, y + 3.1);
}

/// Taneka-Beri. Every house is round, and every house has got a pot on its head.
pub(super) fn taneka(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [98., 88.];
    let high = |p: Vec2| {
        LOW + 1. + 13. * ease(-8., -66., p.y + 6. * (0.05 * p.x).sin()) + 0.5 * slow(p, 0.06)
    };
    ground(s, half, [82, 74], high, |p, _, steep| {
        mix(red(p, 0.8), [142, 116, 98], ease(0.35, 0.8, steep))
    });
    for i in 0..26 {
        let (a, b) = (i % 7, i / 7);
        let p = Vec2::new(
            -44. + 14.6 * a as f32 + 7. * (b % 2) as f32,
            -40. + 18. * b as f32,
        );
        let p = p + Vec2::new(5. * odd(i) - 2.5, 5. * odd(i + 50) - 2.5);
        if p.length() < 11. {
            continue;
        }
        round(s, p, high(p), now && i % 5 == 3, i);
        let q = p + Vec2::new(5.4, 3.6);
        round(s, q, high(q), false, i + 30);
        if s.near() {
            let w = high(p.lerp(q, 0.5));
            s.walling(
                [176, 116, 82],
                [p + Vec2::new(1., 3.), q - Vec2::new(3., 0.)],
                0.4,
                [w - 0.6, w + 1.4],
            );
        }
    }
    for i in 0..s.steps(36, 28, 12) {
        let p = Vec2::new(-78. + 156. * odd(i), -58. + 130. * odd(i + 80));
        if inside(p, half, 0.84) && (p.y < -50. || p.x.abs() > 64.) {
            let r = 1.4 + 2.8 * odd(i + 7);
            s.boulder(
                tone([142, 122, 108], (i % 4) as i32 * 8 - 12),
                p,
                high(p) - 0.45 * r,
                r,
            );
        }
    }
    for i in 0..s.steps(30, 30, 16) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(82., 74.) * (0.88 + 0.14 * odd(i));
        let p = p.clamp_length_max(83.);
        bush(s, p, high(p), 7. + 4. * odd(i + 3), i);
    }
    let y = high(Vec2::ZERO);
    let big = Vec2::new(-4., -3.);
    super::super::coast::baobab(s, Vec3::new(big.x, high(big) - 0.3, big.y), 13., 1.8, true);
    // The chief's got a very long pipe and not very many clothes. He's the chief.
    s.block([126, 112, 102], [1., 4., 2.4, 0.9], y - 0.3, y + 0.6);
    folk(
        s,
        &[
            (1., 5.4),
            (3., 6.4),
            (-1.6, 6.),
            (5., 4.4),
            (-4., 7.),
            (7., 7.),
        ],
        y,
    );
    for i in 0..18 {
        let p = Vec2::new(-40. + 80. * odd(i), -30. + 60. * odd(i + 70));
        folk(s, &[(p.x, p.y)], high(p));
    }
}

/// A round house with a pointy straw hat and an upside-down pot on the point, so the rain can't get in.
fn round(s: &mut Site, p: Vec2, y: f32, tin: bool, i: usize) {
    let c = tone([186, 126, 90], (i % 4) as i32 * 7 - 10);
    let hat = if tin {
        TIN
    } else {
        tone(THATCH, (i % 3) as i32 * 8 - 8)
    };
    s.post(c, p, &[(2.5, y - 0.8), (2.4, y + 2.3)], 12);
    s.post(hat, p, &[(3.2, y + 2.), (1.5, y + 3.7), (0., y + 5.1)], 12);
    s.post(
        [136, 72, 52],
        p,
        &[(0.3, y + 4.6), (0.5, y + 4.95), (0.2, y + 5.4)],
        7,
    );
    s.patch(
        DARK,
        Vec3::new(p.x, y, p.y + 2.5),
        Vec2::Y,
        [-0.4, 0.4],
        [0., 1.5],
    );
}

/// Agongointo. There's a hole, and down the hole there's a house. Somebody drove over it for years.
pub(super) fn agongointo(s: &mut Site) {
    let found = s.phase == Some("found");
    let half = [88., 78.];
    let pit = |p: Vec2| ((p - Vec2::new(0., 4.)) / Vec2::new(27., 20.)).abs();
    let hole = |p: Vec2| {
        // One side of it's been cut away, so you can see in. It isn't really. You'd have to climb down.
        let q = pit(p);
        ease(1.03, 0.97, q.x.max(q.y))
    };
    let high = |p: Vec2| {
        LOW + 12.4 * ease(1., 0.66, (p / Vec2::from(half)).length()) + 0.5 - 10.6 * hole(p)
    };
    ground(s, half, [110, 98], high, |p, y, steep| {
        let soil = mix([192, 96, 62], [162, 76, 50], ease(4., 11., y - LOW));
        let top = red(p, 0.9);
        mix(top, soil, ease(0.4, 0.9, steep).max(hole(p)))
    });
    let y = high(Vec2::new(0., 4.));
    let soil: Colour = [176, 86, 56];
    let top = LOW + 12.8;
    for (i, x) in [-19., -6.4, 6.4, 19.].into_iter().enumerate() {
        // Each one's got a round front room, and two little ones at the back, and a hole up to outside.
        let z = -6.;
        s.block(tone(soil, 8), [x, z - 3., 12.5, 15.], y + 4.4, top - 0.1);
        for d in [-1., 1.] {
            s.block(
                tone(soil, -6),
                [x + 5.5 * d, z - 3., 1.6, 15.],
                y - 0.5,
                y + 4.5,
            );
            s.block(
                tone(soil, 4),
                [x + 1.2 * d, z - 6., 0.6, 7.],
                y - 0.5,
                y + 4.5,
            );
        }
        s.block([72, 44, 36], [x, z - 9.6, 12.5, 1.], y - 0.5, y + 4.5);
        s.ring(
            tone(soil, -14),
            Vec2::new(x, z + 8.),
            [1.1, 1.9],
            y - 0.3,
            y + 0.62,
        );
        if !found {
            folk(s, &[(x - 2., z + 2.4), (x + 2.2, z + 3.6)], y);
            s.boulder([232, 152, 62], Vec2::new(x, z + 1.), y - 0.1, 0.4);
        }
        // You go down by the holes in the side, like a chimney with somewhere to put your feet.
        let well = Vec2::new(x, z - 5.);
        s.ring(tone(soil, 16), well, [0.9, 1.7], top - 0.3, top + 0.62);
        s.post(
            [32, 24, 24],
            well,
            &[(0.95, top - 0.2), (0.95, top + 0.3)],
            9,
        );
        if i % 2 == 0 {
            s.post(
                [156, 88, 62],
                Vec2::new(x + 3.4, z + 2.),
                &[(0.3, y), (0.6, y + 0.5), (0.4, y + 0.9)],
                7,
            );
        }
    }
    if found {
        for (x, z) in [(-31., -14.), (31., -12.)] {
            let p = Vec2::new(x, z);
            tent(s, [226, 218, 196], p, high(p));
        }
        for x in [-22., 22.] {
            for d in [-0.35, 0.35] {
                s.rod(
                    [216, 176, 62],
                    Vec3::new(x + d, y - 0.2, 20.),
                    Vec3::new(x + d, top + 1., 24.6),
                    0.07,
                );
            }
        }
        digger(s, Vec2::new(-16., 30.), high(Vec2::new(-16., 30.)));
        folk(
            s,
            &[(-10., 27.), (-8., 27.4), (3., 27.), (6., 28.), (12., 27.)],
            high(Vec2::new(0., 27.)),
        );
        folk(s, &[(-6., 4.), (4., 7.), (14., 5.)], y);
    } else {
        for i in 0..7 {
            let p = Vec2::new(-34. + 11. * i as f32, -27. + 4. * odd(i));
            hut(s, p, high(p) - 0.1, 2.5);
        }
    }
    for i in 0..s.steps(26, 26, 14) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(70., 62.) * (0.86 + 0.14 * odd(i));
        if p.y < 20. || p.x.abs() > 38. {
            bush(s, p, high(p), 6. + 3. * odd(i + 3), i);
        }
    }
    let tall = Vec2::new(-40., -18.);
    palm(s, tall, high(tall), 12.);
}

/// A yellow digger. It was just making a road.
fn digger(s: &mut Site, p: Vec2, y: f32) {
    let c: Colour = [226, 172, 42];
    s.placed(p, -0.5, |s| {
        for z in [-1.2, 1.2] {
            s.block([62, 58, 56], [0., z, 4., 0.7], y - 0.3, y + 1.);
        }
        s.block(c, [-0.3, 0., 3.4, 2.4], y + 0.9, y + 2.2);
        s.block(DARK, [0.6, 0.6, 1.4, 1.], y + 2.1, y + 3.4);
        s.beam(
            c,
            Vec3::new(1.2, y + 1.8, -0.5),
            Vec3::new(4.2, y + 4.4, -0.5),
            0.26,
        );
        s.beam(
            c,
            Vec3::new(4.2, y + 4.4, -0.5),
            Vec3::new(6., y + 1.8, -0.5),
            0.22,
        );
        s.block([92, 86, 80], [6., -0.5, 1., 1.2], y + 0.9, y + 1.9);
    });
}

/// The Aguégués. The river comes in the house every year, so they put the house up on legs.
pub(super) fn aguegues(s: &mut Site) {
    let flood = s.phase != Some("dry");
    let half = [102., 92.];
    let bank = |p: Vec2| -p.y - 22. + 6. * (0.05 * p.x).sin();
    let high = |p: Vec2| {
        if flood {
            LOW + 1.1 * ease(36., 44., bank(p))
        } else {
            LOW + 1.1 * ease(-50., -44., bank(p))
        }
    };
    ground(s, half, [90, 82], high, |p, y, _| {
        if y < LOW + 0.14 {
            return mix([112, 126, 98], [92, 112, 96], 0.5 + 0.7 * slow(p, 0.05));
        }
        mix([122, 152, 72], [172, 146, 98], 0.5 + 0.9 * slow(p, 0.07))
    });
    for i in 0..19 {
        let (a, b) = (i % 7, i / 7);
        let x = -48. + 15.4 * a as f32 + 6. * (b % 2) as f32;
        let z = -26. + 17. * b as f32 + 4. * (odd(i) - 0.5);
        stilts(s, Vec2::new(x, z), high(Vec2::new(x, z)), i);
    }
    if flood {
        for i in 0..13 {
            let p = Vec2::new(-52. + 104. * odd(i), 24. + 34. * odd(i + 40));
            canoe(s, p, 0.6 * odd(i + 3) + PI * (i % 2) as f32, LOW + 0.05);
        }
        for i in 0..s.steps(40, 24, 0) {
            // It's a plant that floats. It doesn't live anywhere.
            let p = Vec2::new(-84. + 168. * odd(i), 18. + 56. * odd(i + 20));
            if inside(p, half, 0.86) {
                s.boulder([112, 156, 76], p, LOW - 0.5, 0.9);
            }
        }
    } else {
        for i in 0..18 {
            let (a, b) = (i % 6, i / 6);
            let p = Vec2::new(-46. + 17. * a as f32, 16. - 4. * b as f32);
            if b == 0 {
                let y = high(p);
                s.block([132, 86, 58], [p.x, p.y, 12., 1.6], y - 0.5, y + 0.58);
                if s.near() {
                    for k in 0..6 {
                        s.boulder(
                            [92, 146, 66],
                            p + Vec2::new(-5. + 2. * k as f32, 0.),
                            y + 0.4,
                            0.5,
                        );
                    }
                }
            }
        }
        for i in 0..5 {
            // A hole for fish. The river goes home and the fish forget to.
            let p = Vec2::new(-44. + 21. * i as f32, -47. + 3. * odd(i));
            let y = high(p);
            s.ring([156, 116, 82], p, [3., 4.], y - 0.5, y + 0.56);
            s.post([86, 112, 102], p, &[(3.1, y - 0.3), (3.1, y + 0.4)], 12);
            folk(s, &[(p.x + 5., p.y)], y);
        }
        for i in 0..5 {
            let p = Vec2::new(-40. + 20. * i as f32, 46. + 9. * odd(i));
            canoe(s, p, 0.5 * odd(i), LOW + 0.05);
        }
    }
    for i in 0..s.steps(16, 16, 8) {
        let p = Vec2::new(-76. + 152. * odd(i), -56. - 18. * odd(i + 30));
        if inside(p, half, 0.84) {
            palm(s, p, high(p), 9. + 3. * odd(i));
        }
    }
    palm(s, Vec2::new(20., -66.), high(Vec2::new(20., -66.)), 13.);
}

/// A house on legs, with a ladder, and a porch for fishing from without getting up.
fn stilts(s: &mut Site, p: Vec2, lo: f32, i: usize) {
    let (x, z) = (p.x, p.y);
    let y = LOW + 2.9;
    for (a, b) in [
        (-3.2, -2.2),
        (0., -2.2),
        (3.2, -2.2),
        (-3.2, 2.2),
        (0., 2.2),
        (3.2, 2.2),
        (-3.2, 4.),
        (3.2, 4.),
    ] {
        s.block(OAK, [x + a, z + b, 0.24, 0.24], lo - 0.8, y);
    }
    s.block([146, 112, 78], [x, z + 0.9, 7.4, 6.8], y - 0.1, y + 0.14);
    let c: Colour = [
        [186, 152, 106],
        [162, 126, 86],
        [92, 142, 156],
        [172, 138, 94],
    ][i % 4];
    s.block(c, [x, z - 0.2, 6.6, 4.4], y + 0.1, y + 2.5);
    let hat = if i % 4 == 2 {
        TIN
    } else {
        tone(THATCH, (i % 3) as i32 * 8 - 10)
    };
    s.ridged(hat, [x, z - 0.2, 7.8, 5.6], y + 2.3, 2.2);
    s.patch(
        DARK,
        Vec3::new(x - 1., y + 0.14, z + 2.04),
        Vec2::Y,
        [-0.5, 0.5],
        [0., 1.8],
    );
    for d in [-0.35, 0.35] {
        s.rod(
            OAK,
            Vec3::new(x + 2. + d, lo - 0.3, z + 5.4),
            Vec3::new(x + 2. + d, y + 0.3, z + 4.2),
            0.06,
        );
    }
    if i.is_multiple_of(2) {
        folk(s, &[(x - 2., z + 3.2)], y + 0.14);
    }
}
