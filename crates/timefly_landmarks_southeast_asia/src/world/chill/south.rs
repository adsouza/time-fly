//! Down at the bottom, where the wind lives.
use super::*;

/// An albatross sitting on a nest that's like a flowerpot.
fn sitting(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if s.full() {
        s.post([132, 122, 82], p, &[(0.7, lo - 0.2), (0.5, lo + 0.4)], 8);
    }
    bird(s, [246, 246, 242], p, turn, lo + 0.3, 1.4);
}

/// Campbell Island, and its tree. It's got one. The water's at `-z`.
pub(super) fn campbell(s: &mut Site) {
    let phase = s.phase.unwrap_or("alone");
    let half = [150., 130.];
    let edge = |p: Vec2| p.y + 44. + 7. * (0.05 * p.x).sin();
    let high = |p: Vec2| {
        let d = edge(p);
        let hump = 1.4 * (0.08 * p.x).sin() * (0.07 * p.y).cos() * ease(20., 40., d);
        1.6 * ease(0., 8., d) + 20. * ease(20., 170., d) + hump
    };
    ground(s, half, [100, 88], high, |p, y, _| {
        let d = edge(p);
        if d < 0. {
            tone([72, 94, 102], (0.2 * d.max(-50.)) as i32 + 6)
        } else if d < 5. {
            ROCK
        } else {
            let k = (0.12 * p.x + 0.5 * (0.1 * p.y).sin()).sin();
            tone(
                mix([146, 142, 86], [106, 112, 66], 0.5 + 0.5 * k),
                (0.4 * y) as i32,
            )
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    for i in 0..s.steps(420, 250, 60) {
        // Scrub, up to your middle, that's all leaning the same way.
        let p = Vec2::new(-120. + 240. * odd(i + 3), -40. + 140. * odd(i + 503));
        if edge(p) > 7. && p.length() > 11. && (p / Vec2::from(half)).length() < 0.77 {
            if i % 4 == 0 {
                s.boulder([92, 102, 62], p, high(p) + 0.9, 1. + 0.6 * odd(i + 803));
            } else {
                let c = tone(TUSSOCK, (22. * odd(i)) as i32 - 11);
                s.post(
                    c,
                    p,
                    &[(0.4, hi(p) - 0.2), (0.7, hi(p) + 0.6), (0.1, hi(p) + 0.9)],
                    5,
                );
            }
        }
    }
    for i in 0..s.steps(80, 40, 0) {
        // Flowers as big as cabbages. There isn't anybody to be small for.
        let p = Vec2::new(-70. + 140. * odd(i + 43), -30. + 80. * odd(i + 543));
        if edge(p) > 9. && p.length() > 6. {
            let c = [[232, 206, 92], [176, 112, 162]][i % 2];
            s.post(
                [98, 128, 62],
                p,
                &[(0.6, hi(p) - 0.1), (0.3, hi(p) + 0.3)],
                8,
            );
            s.boulder(c, p, hi(p) + 0.56, 0.28);
        }
    }
    for i in 0..8 {
        let p = Vec2::new(-60. + 17. * i as f32, 44. + 14. * odd(i + 4));
        sitting(s, p, TAU * odd(i + 14), hi(p));
    }
    let g = hi(Vec2::ZERO);
    if phase != "quiet" {
        let (h, c) = if phase == "small" {
            (1.6, [92, 122, 86])
        } else {
            (9.6, [78, 108, 78])
        };
        s.post(
            [112, 92, 74],
            Vec2::ZERO,
            &[(0.05 * h, g - 0.3), (0.03 * h, g + 0.6 * h)],
            7,
        );
        // It's a Christmas tree that's had its middle taken out every Christmas, so it's gone round.
        for i in 0..12 {
            let a = 2.4 * i as f32;
            let up = [0.28, 0.44, 0.6, 0.74][i % 4];
            let r = [0.34, 0.3, 0.22, 0.1][i % 4] * h;
            let p = r * Vec2::from_angle(a) + Vec2::new(0.04 * h, 0.);
            s.boulder(tone(c, (4 * (i % 5)) as i32 - 8), p, g + up * h, 0.2 * h);
        }
        s.boulder(c, Vec2::new(0.05 * h, 0.), g + 0.82 * h, 0.18 * h);
    }
    match phase {
        "small" => {
            for i in 0..14 {
                let p = Vec2::new(-46. + 40. * odd(i + 5), -4. + 30. * odd(i + 55));
                let y = hi(p);
                s.placed(p, TAU * odd(i + 85), |s| {
                    s.block([226, 220, 204], [0., 0., 0.9, 0.5], y + 0.3, y + 0.9);
                    s.block(SOOT, [0.54, 0., 0.24, 0.24], y + 0.6, y + 0.96);
                    s.block(SOOT, [0., 0., 0.6, 0.3], y - 0.1, y + 0.3);
                });
            }
            let p = Vec2::new(34., -12.);
            hut(
                s,
                [[152, 128, 98], TIN],
                [p.x, p.y, 8., 5.],
                hi(p) + 0.3,
                2.3,
            );
            folk(s, &[(2., -2.), (30., -7.)], g - 0.1);
        }
        "visits" => {
            let p = Vec2::new(34., -12.);
            s.broken([132, 112, 92], [p.x, p.y, 8., 0.4], hi(p) - 0.6, 1.4);
            // They've come over from the weather station with a saw. It's only for one.
            folk(
                s,
                &[(4., -3.), (6., -4.), (5., -1.6)],
                hi(Vec2::new(5., -3.)),
            );
            launch(s, OAK, Vec2::new(10., -48.), 0.4, LOW, &[(0., 0.)]);
        }
        "alone" => {
            // Somebody measuring it. It's got a very good memory of the weather.
            folk(s, &[(1.6, -1.4), (3., -1.)], g - 0.1);
            for i in 0..3 {
                let p = Vec2::new(-16. + 13. * i as f32, -37.);
                slug(s, p, 1. + odd(i), hi(p), 2.2);
            }
        }
        _ => {}
    }
}

/// Port-Jeanne-d'Arc, on Kerguelen: a town with the lid off. The water's at `-z`.
pub(super) fn jeanne(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    let half = [170., 140.];
    let edge = |p: Vec2| p.y + 42. + 5. * (0.05 * p.x).sin();
    let high = |p: Vec2| {
        let d = edge(p);
        1.4 * ease(0., 7., d) + 1.6 * ease(20., 60., d) + 16. * ease(74., 170., d)
    };
    ground(s, half, [108, 90], high, |p, y, _| {
        let d = edge(p);
        if d < 0. {
            tone([66, 88, 98], (0.2 * d.max(-50.)) as i32 + 6)
        } else if d < 6. {
            ROCK
        } else {
            let k = (0.1 * p.x + 0.6 * (0.08 * p.y).sin()).sin() * (0.09 * p.y).cos();
            mix(
                mix([112, 116, 66], [142, 118, 88], 0.5 + 0.7 * k),
                [132, 122, 112],
                0.09 * y - 0.4,
            )
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let birds = |s: &mut Site| {
        for i in 0..40 {
            let p = Vec2::new(-100. + 200. * odd(i + 21), -36. + 12. * odd(i + 121));
            if edge(p) > 1. {
                bird(
                    s,
                    [[246, 246, 242], [72, 70, 74]][i % 2],
                    p,
                    TAU * odd(i + 221),
                    hi(p),
                    0.7,
                );
            }
        }
        for i in 0..9 {
            let p = Vec2::new(-90. + 60. * odd(i + 51), -34. + 14. * odd(i + 151));
            slug(s, p, TAU * odd(i + 251), hi(p), 2.4 + 2. * odd(i + 351));
        }
        for i in 0..s.steps(40, 20, 0) {
            // It's a cabbage. It only lives here, and it used to be good for sailors.
            let p = Vec2::new(-90. + 180. * odd(i + 71), 20. + 40. * odd(i + 171));
            s.post(
                [132, 152, 92],
                p,
                &[(0.7, hi(p) - 0.1), (0.4, hi(p) + 0.5)],
                8,
            );
        }
    };
    birds(s);
    if phase == "quiet" {
        return;
    }
    let age = match phase {
        "left" => 0,
        "fallen" => 2,
        _ => 1,
    };
    let wall = [[176, 92, 66], [152, 128, 104], [146, 122, 100]][age];
    // The house they lived in, and the pigs' house, which was nearly as nice, and the mending shop.
    let houses: [(f32, f32, f32, f32, f32); 6] = [
        (-34., 14., 22., 9., 5.4),
        (-6., 18., 12., 7., 3.),
        (14., 14., 14., 8., 3.6),
        (34., 20., 10., 6., 2.8),
        (52., 12., 9., 6., 2.8),
        (-58., 22., 8., 6., 2.6),
    ];
    for (i, (x, z, l, w, h)) in houses.into_iter().enumerate() {
        let y = hi(Vec2::new(x, z)) + 0.3;
        if age == 0 || age == 1 && i < 4 {
            let roof = if age == 0 { TIN } else { [152, 86, 62] };
            hut(s, [wall, roof], [x, z, l, w], y, h);
            if h > 5. {
                for k in 0..7 {
                    let at = Vec3::new(x - 9.4 + 3.1 * k as f32, y + 3.4, z + 0.5 * w);
                    pane(s, PANE, at, Vec2::Y, [0.9, 1.1]);
                }
            }
        } else {
            // It's been leaning on the wind, and the wind moved.
            s.broken(wall, [x, z - 0.5 * w, l, 0.3], y - 0.6, 0.7 * h);
            s.broken(wall, [x - 0.5 * l, z, 0.3, w], y - 0.6, 0.6 * h);
            for k in 0..5 {
                let q = Vec2::new(
                    x - 0.4 * l + 0.2 * l * k as f32,
                    z + 0.6 * w * (odd(i + k) - 0.4),
                );
                s.beam(
                    wall,
                    point(q, y - 0.2),
                    point(q + Vec2::new(2.2, 1.2), y + 1.2 * odd(k + 9)),
                    0.1,
                );
            }
        }
    }
    let pot = if age == 0 { [92, 84, 82] } else { RUST };
    let g = hi(Vec2::new(0., -10.));
    whale_pots(s, age, pot, g);
    for x in [14., 24., 34.] {
        let p = Vec2::new(x, -8.);
        let h = if age == 2 { 2.6 } else { 4.4 };
        s.post(
            pot,
            p,
            &[(3.7, g - 0.4), (3.7, g + h), (0., g + h + 0.7)],
            18,
        );
    }
    if age == 0 {
        s.post(pot, Vec2::new(0., 2.), &[(0.6, g), (0.5, g + 15.)], 9);
    }
    // The slope for pulling whales up. There isn't one on it. I looked first.
    for i in 0..7 {
        let z = -20. - 4. * i as f32;
        s.block(
            [132, 116, 96],
            [2., z, 13., 3.8],
            -1.,
            (g - 0.05 - 0.42 * i as f32).max(0.57),
        );
    }
    if age > 0 {
        // Somebody's put down a propeller, and it's sunk in up to the middle.
        let c = Vec3::new(48., g + 0.5, -14.);
        s.beam(RUST, c - 0.5 * Vec3::Z, c + 0.5 * Vec3::Z, 0.5);
        for a in [0.5f32, 2., 2.9] {
            let v = Vec3::new(a.cos(), a.sin(), 0.);
            let part = s.m.part(RUST);
            let w = 0.5 * Vec3::new(-v.y, v.x, 0.4);
            let ring = [c + 0.3 * v, c + 1.6 * v + w, c + 2.3 * v, c + 1.6 * v - w];
            face(part, &ring, Vec3::Z);
            let mut back = ring;
            back.reverse();
            face(part, &back, Vec3::NEG_Z);
        }
        for i in 0..s.steps(60, 24, 0) {
            let p = Vec2::new(-40. + 90. * odd(i + 61), -20. + 26. * odd(i + 161));
            s.block(
                tone(RUST, (20. * odd(i)) as i32 - 10),
                [p.x, p.y, 1.2, 0.5],
                hi(p) - 0.2,
                hi(p) + 0.2,
            );
        }
    }
    if phase == "mended" {
        folk(
            s,
            &[(-28., 22.), (-26., 23.), (10., 20.)],
            hi(Vec2::new(-27., 22.)),
        );
        s.block(
            [172, 142, 106],
            [-20., 22., 4., 1.2],
            hi(Vec2::new(-20., 22.)),
            hi(Vec2::new(-20., 22.)) + 0.9,
        );
    }
}

fn whale_pots(s: &mut Site, age: usize, pot: [u8; 3], g: f32) {
    for i in 0..10 {
        let p = Vec2::new(-24. + 5.2 * (i % 5) as f32, -14. + 6. * (i / 5) as f32);
        if age == 0 || i % 3 > 0 {
            s.post(
                pot,
                p,
                &[
                    (1.3, g - 0.4),
                    (1.3, g + 3.6),
                    (0.7, g + 4.3),
                    (0.7, g + 4.6),
                ],
                12,
            );
        } else {
            s.beam(
                pot,
                point(p, g + 1.1),
                point(p + Vec2::new(3.2, 1.4), g + 1.1),
                1.2,
            );
        }
    }
}

/// Gough Island: six people and a barometer, on top of a cliff. The sea's at `-z`.
pub(super) fn gough(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [190., 160.];
    let rim = |p: Vec2| p.y + 46. + 9. * (0.05 * p.x).sin() + 4. * (0.13 * p.x).sin();
    let high = |p: Vec2| {
        let d = rim(p);
        let wet = 1.6 * (0.06 * p.x).sin() * (0.07 * p.y).cos() * ease(12., 40., d);
        27. * ease(-9., 5., d) + 9. * ease(20., 150., d) + wet
    };
    ground(s, half, [124, 104], high, |p, y, steep| {
        if y < 0.1 {
            let foam = ease(-22., -11., rim(p));
            mix([58, 88, 108], [206, 220, 222], 0.8 * foam)
        } else if steep > 1. || y < 23. {
            tone([98, 88, 82], (9. * (0.8 * y).sin()) as i32)
        } else {
            let k = (0.09 * p.x + 0.7 * (0.06 * p.y).sin()).sin();
            mix([92, 122, 62], [132, 136, 82], 0.5 + 0.5 * k)
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    for i in 0..s.steps(480, 300, 90) {
        let p = Vec2::new(-150. + 300. * odd(i + 3), -50. + 170. * odd(i + 503));
        let busy = phase != "quiet" && p.x.abs() < 44. && p.y < 22.;
        if rim(p) > 8. && !busy && (p / Vec2::from(half)).length() < 0.77 {
            let c = tone([98, 128, 66], (26. * odd(i)) as i32 - 13);
            if i % 6 == 0 {
                // Tree ferns that only come up to your knee. It's the wind.
                s.post(
                    [112, 92, 72],
                    p,
                    &[(0.24, hi(p) - 0.3), (0.2, hi(p) + 0.9)],
                    5,
                );
                s.post(c, p, &[(1.1, hi(p) + 0.8), (0.2, hi(p) + 1.3)], 9);
            } else {
                s.boulder(c, p, high(p) + 0.8, 0.7 + 0.6 * odd(i + 803));
            }
        }
    }
    for i in 0..16 {
        let p = Vec2::new(-90. + 180. * odd(i + 34), 40. + 50. * odd(i + 134));
        sitting(s, p, TAU * odd(i + 234), hi(p));
    }
    for i in 0..7 {
        let at = Vec3::new(
            -80. + 160. * odd(i + 44),
            44. + 14. * odd(i + 144),
            -80. + 90. * odd(i + 244),
        );
        glider(s, [246, 246, 242], at, TAU * odd(i + 344), 3.2);
    }
    if phase == "quiet" {
        return;
    }
    let g = hi(Vec2::new(0., 0.)) + 0.9;
    let new = phase == "now";
    let c = if new {
        [206, 204, 196]
    } else {
        [172, 152, 116]
    };
    let roof = if new { [172, 62, 54] } else { TIN };
    for (x, z, l, w) in [(-20., 2., 24., 9.), (8., 4., 18., 8.), (28., -2., 9., 7.)] {
        for k in [-0.4, 0., 0.4] {
            for q in [-0.36, 0.36] {
                s.block(SOOT, [x + k * l, z + q * w, 0.3, 0.3], g - 3.4, g);
            }
        }
        s.block(c, [x, z, l, w], g - 0.1, g + 2.9);
        s.ridged(roof, [x, z, l + 0.8, w + 0.8], g + 2.85, 1.5);
        for k in 0..(l / 3.) as usize {
            let at = Vec3::new(x - 0.5 * l + 1.6 + 3. * k as f32, g + 1., z - 0.5 * w);
            pane(s, PANE, at, Vec2::NEG_Y, [1.3, 1.]);
        }
    }
    // You walk about on planks, because it isn't ground, it's soup.
    for (x, z, l, w) in [
        (-4., -5., 62., 1.4),
        (-4., -14., 1.4, 18.),
        (34., 6., 1.4, 22.),
    ] {
        let y = hi(Vec2::new(x, z)) + 0.4;
        s.block([172, 152, 122], [x, z, l, w], y - 1.6, y);
    }
    let p = Vec2::new(-4., -30.);
    let y = hi(p);
    // A crane, on the edge, for lifting dinner up from the sea.
    s.block([186, 182, 174], [p.x, p.y, 5., 5.], y - 3., y + 0.4);
    s.block([226, 172, 62], [p.x, p.y, 2.2, 2.2], y + 0.4, y + 3.);
    s.beam(
        [226, 172, 62],
        point(p, y + 2.4),
        Vec3::new(p.x + 1., y + 9., p.y - 13.),
        0.22,
    );
    s.rod(
        SOOT,
        Vec3::new(p.x + 1., y + 9., p.y - 13.),
        Vec3::new(p.x + 1., y - 6., p.y - 13.),
        0.05,
    );
    s.block(
        [142, 112, 82],
        [p.x + 1., p.y - 13., 1.4, 1.4],
        y - 7.4,
        y - 6.,
    );
    folk(
        s,
        &[(-6., -8.), (-2., -27.), (10., -4.6)],
        hi(Vec2::new(-4., -10.)) + 0.4,
    );
    let m = Vec2::new(40., 14.);
    s.post(
        LIME,
        m,
        &[(2.6, hi(m) - 1.), (2.6, hi(m) + 4.), (0., hi(m) + 5.6)],
        12,
    );
    s.beam(
        SOOT,
        Vec3::new(-40., hi(Vec2::new(-40., 8.)), 8.),
        Vec3::new(-40., g + 14., 8.),
        0.14,
    );
    if new {
        let q = Vec2::new(-52., -8.);
        let y = hi(q);
        s.block([172, 170, 164], [q.x, q.y, 16., 16.], y - 3., y + 0.7);
        for (x, z, l, w) in [(-1.8, 0., 0.7, 5.), (1.8, 0., 0.7, 5.), (0., 0., 3., 0.7)] {
            s.block([240, 240, 236], [q.x + x, q.y + z, l, w], y + 0.7, y + 0.78);
        }
    }
}
