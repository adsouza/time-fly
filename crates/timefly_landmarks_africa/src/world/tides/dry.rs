//! Two places in Tunisia, a wet one and a very white one.
use super::*;

/// A water buffalo. It's in up to its middle, and it isn't coming out.
fn buffalo(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    let coat = [82, 76, 74];
    beast(
        s,
        Beast {
            coat,
            size: [2.4, 1.4, 0.9],
            horns: 0.,
        },
        p,
        turn,
        lo,
    );
    if s.near() {
        s.placed(p, turn, |s| {
            for z in [-1., 1.] {
                let a = Vec3::new(1.4, lo + 1.7, 0.2 * z);
                let b = Vec3::new(1.2, lo + 1.72, 0.8 * z);
                s.rod(SOOT, a, b, 0.07);
                s.rod(SOOT, b, Vec3::new(0.9, lo + 2.06, 0.9 * z), 0.05);
            }
        });
    }
}

/// Ichkeul: a mountain and a lake who take it in turns. The lake's at `-z`.
pub(super) fn ichkeul(s: &mut Site) {
    let phase = s.phase.unwrap_or("museum");
    let half = [230., 190.];
    let edge = |p: Vec2| p.y + 40. + 11. * (0.03 * p.x).sin();
    let high = |p: Vec2| {
        let d = edge(p);
        let slope = 52. * ease(44., 190., d) * (0.86 + 0.14 * (0.03 * p.x + 1.).sin());
        let rib = 3.4 * (0.11 * p.x + 0.4 * (0.05 * p.y).sin()).sin() * ease(70., 130., d);
        0.9 * ease(0., 20., d) + slope + rib
    };
    ground(s, half, [128, 106], high, |p, y, steep| {
        let d = edge(p);
        if d < 0. {
            tone([112, 146, 158], (0.3 * d.max(-70.)) as i32 + 12)
        } else if d < 30. {
            mix(
                [128, 146, 82],
                [162, 168, 98],
                0.5 + 0.6 * (0.08 * p.x).sin(),
            )
        } else {
            let rock = mix([132, 142, 84], [182, 174, 154], 1.6 * steep - 0.5);
            tone(rock, (0.1 * y) as i32)
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let clear = |p: Vec2| phase == "museum" && (p - Vec2::new(0., 34.)).length() < 26.;
    for i in 0..s.steps(420, 270, 110) {
        let p = Vec2::new(-190. + 380. * odd(i + 2), -10. + 160. * odd(i + 502));
        let inside = (p / Vec2::from(half)).length() < 0.77;
        if edge(p) > 46. && inside && !clear(p) {
            // Olives and pistachios that nobody's planted.
            let c = tone([104, 120, 82], (30. * odd(i)) as i32 - 15);
            if i % 3 == 0 {
                tree(s, c, p, high(p), 5. + 3. * odd(i + 902));
            } else {
                s.boulder(c, p, high(p) + 0.9, 1.4 + 1.1 * odd(i + 902));
            }
        }
    }
    for i in 0..s.steps(300, 150, 0) {
        // Reeds and bulrushes. The geese dig them up for the potato underneath.
        let p = Vec2::new(-170. + 340. * odd(i + 12), -72. + 52. * odd(i + 612));
        let d = edge(p);
        if d > -14. && d < 5. && (0.07 * p.x).sin() > -0.3 {
            let c = tone([122, 142, 76], (26. * odd(i)) as i32 - 13);
            s.post(c, p, &[(0.5, 0.2), (0.7, LOW + 1.4), (0.1, LOW + 2.1)], 5);
        }
    }
    for i in 0..s.steps(420, 200, 0) {
        // Ducks. They've come from Russia. They didn't bring anything.
        let p = Vec2::new(-150. + 300. * odd(i + 41), -128. + 70. * odd(i + 641));
        if edge(p) < -12. && (p / Vec2::from(half)).length() < 0.76 {
            let c = [[122, 92, 72], [62, 82, 72], [152, 148, 142], [72, 66, 64]][i % 4];
            s.placed(p, TAU * odd(i + 941), |s| {
                s.taper(c, [0., 0., 0.6, 0.34], LOW - 0.1, LOW + 0.26, [0.4, 0.2]);
                s.block(tone(c, -18), [0.3, 0., 0.18, 0.16], LOW + 0.2, LOW + 0.5);
            });
        }
    }
    for i in 0..44 {
        let p = Vec2::new(-90. + 150. * odd(i + 71), -36. + 30. * odd(i + 171));
        if edge(p) > 3. {
            bird(s, [152, 140, 124], p, TAU * odd(i + 271), hi(p), 0.24);
        }
    }
    if phase != "quiet" {
        for i in 0..9 {
            let p = Vec2::new(22. + 60. * odd(i + 81), -46. + 24. * odd(i + 181));
            let y = if edge(p) < 0. { LOW - 0.9 } else { hi(p) };
            buffalo(s, p, TAU * odd(i + 281), y);
        }
    }
    match phase {
        "hunt" => {
            // The Sultan's come to shoot something, with a tent, and a cook, and a bird on his hand.
            for (i, (x, z, r)) in [(-30., 6., 5.6), (-46., 0., 3.8), (-16., 2., 3.8)]
                .into_iter()
                .enumerate()
            {
                let c = [[222, 206, 172], [186, 72, 62], [222, 206, 172]][i];
                let p = Vec2::new(x, z);
                let y = hi(p);
                s.post(
                    c,
                    p,
                    &[(r, y - 0.4), (r, y + 1.7), (0.3, y + 1.9 + 0.5 * r)],
                    10,
                );
                s.post(
                    [206, 172, 92],
                    p,
                    &[(0.12, y + 1.8 + 0.5 * r), (0.12, y + 3. + 0.5 * r)],
                    5,
                );
            }
            for i in 0..5 {
                let p = Vec2::new(-34. + 7. * i as f32, -10. + 3. * odd(i));
                let coat = [[122, 82, 58], [222, 216, 204], [72, 58, 50]][i % 3];
                beast(
                    s,
                    Beast {
                        coat,
                        size: [1.9, 1.5, 0.5],
                        horns: 0.,
                    },
                    p,
                    0.4 * odd(i),
                    hi(p),
                );
                s.block(
                    [186, 72, 62],
                    [p.x, p.y, 0.7, 0.56],
                    hi(p) + 1.4,
                    hi(p) + 1.6,
                );
            }
            folk(
                s,
                &[(-28., -4.), (-25., -4.6), (-20., -6.), (-38., -5.)],
                hi(Vec2::new(-27., -4.)),
            );
        }
        "museum" => {
            let p = Vec2::new(0., 34.);
            let y = hi(p) + 0.6;
            let wall = [212, 192, 158];
            s.block([186, 176, 158], [p.x, p.y, 30., 24.], y - 7., y);
            s.block(wall, [-5., 38., 15., 10.], y, y + 4.2);
            s.block(wall, [8., 36., 9., 9.], y, y + 3.4);
            s.post(
                LIME,
                Vec2::new(-5., 38.),
                &[(3., y + 4.1), (2.6, y + 5.4), (1.4, y + 6.4), (0., y + 6.8)],
                12,
            );
            for (x, z) in [
                (-10., 33.),
                (-6.6, 33.),
                (-3.2, 33.),
                (0.2, 33.),
                (6., 31.5),
                (10., 31.5),
            ] {
                pane(s, PANE, Vec3::new(x, y + 0.9, z), Vec2::NEG_Y, [1.3, 1.9]);
            }
            s.block([186, 176, 158], [0., 21.6, 30., 0.5], y - 5., y + 1.);
            folk(s, &[(-6., 26.), (-3., 25.), (4., 27.), (9., 25.)], y);
            // There's a skeleton in there of somebody who was always here before the goose.
            for (x, z) in [(-30., 0.), (-26., -2.)] {
                folk(s, &[(x, z)], hi(Vec2::new(x, z)));
            }
            s.placed(Vec2::new(-44., -8.), 0.4, |s| {
                let y = hi(Vec2::new(-44., -8.));
                for x in [-1.4, 1.4] {
                    for z in [-1.4, 1.4] {
                        s.block(OAK, [x, z, 0.24, 0.24], y - 1., y + 6.);
                    }
                }
                s.block(OAK, [0., 0., 3.4, 3.4], y + 3.4, y + 3.6);
                s.ridged(THATCH, [0., 0., 4.4, 4.4], y + 5.9, 1.4);
                folk(s, &[(0.4, -0.8)], y + 3.6);
            });
        }
        _ => {}
    }
}

/// A little round roof on a square room, whitewashed so many times it hasn't any corners.
fn dome(s: &mut Site, p: Vec2, r: f32, y: f32) {
    let ring: Vec<(f32, f32)> = (0..6)
        .map(|i| {
            let a = PI / 2. * i as f32 / 5.;
            (r * a.cos(), y + 0.86 * r * a.sin())
        })
        .collect();
    s.post(LIME, p, &ring, if s.full() { 14 } else { 8 });
}

/// The Fadhloun mosque, on Djerba: it's a mosque, and a school, and a bakery, and it's keeping a look-out.
/// `+z` is the way it's facing.
pub(super) fn fadhloun(s: &mut Site) {
    let phase = s.phase.unwrap_or("listed");
    let half = [120., 100.];
    let g = LOW + 0.3;
    let court = |p: Vec2| (p.x.abs() - 17.).max(p.y.abs() - 14.);
    let high = |p: Vec2| 0.5 * (0.05 * p.x + 1.).sin() * ease(20., 50., p.length()) + 0.5;
    ground(s, half, [90, 76], high, |p, _, _| {
        let k = (0.11 * p.x + 0.6 * (0.09 * p.y).sin()).sin();
        mix([206, 178, 134], [178, 162, 112], 0.4 * k + 0.2)
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    for i in 0..s.steps(76, 60, 30) {
        // Olive trees that were here for the Romans, and look it.
        let p = Vec2::new(
            -96. + 192. * (i % 11) as f32 / 10.,
            -80. + 26. * (i / 11) as f32,
        );
        let p = p + 5. * Vec2::new(odd(i) - 0.5, odd(i + 60) - 0.5);
        let ok = (p / Vec2::from(half)).length() < 0.77
            && court(p) > if phase == "quiet" { -99. } else { 12. };
        if ok {
            let y = hi(p);
            s.post([132, 118, 98], p, &[(0.9, y - 0.4), (0.5, y + 1.4)], 6);
            for q in [
                Vec2::new(-0.9, 0.3),
                Vec2::new(0.9, -0.4),
                Vec2::new(0.1, 1.),
            ] {
                s.boulder(
                    tone([128, 140, 104], (16. * odd(i + 9)) as i32 - 8),
                    p + q,
                    y + 2.6,
                    1.6,
                );
            }
        }
    }
    if phase == "quiet" {
        return;
    }
    let lime = tone(LIME, if phase == "listed" { 10 } else { 2 });
    // The yard. The rain runs down it into a hole, and they drink it.
    s.block(lime, [0., 0., 34., 28.], g - 0.8, g + 0.1);
    for (x, z, l, w) in [
        (0., -13.8, 34., 0.7),
        (0., 13.8, 34., 0.7),
        (-16.8, 0., 0.7, 28.),
        (16.8, 5., 0.7, 18.),
    ] {
        s.block(lime, [x, z, l, w], g - 0.8, g + 1.9);
    }
    // The praying part, with buttresses, in case anybody came by sea.
    s.block(lime, [0., 3., 15., 10.], g, g + 4.);
    for i in 0..5 {
        let x = -6.4 + 3.2 * i as f32;
        for (z, out) in [(8.6, 1.), (-2.6, -1.)] {
            if out > 0. || i != 2 {
                s.taper(lime, [x, z, 1.1, 1.6], g, g + 3.4, [0.9, 0.3]);
            }
        }
    }
    for x in [-8.1, 8.1] {
        for z in [0., 3., 6.] {
            s.taper(lime, [x, z, 1.6, 1.1], g, g + 3.4, [0.3, 0.9]);
        }
    }
    for i in 0..4 {
        for k in 0..2 {
            dome(
                s,
                Vec2::new(-5.5 + 3.7 * i as f32, 0.9 + 4.4 * k as f32),
                1.6,
                g + 3.9,
            );
        }
    }
    s.block(lime, [0., 8.6, 2.4, 1.8], g, g + 3.);
    // The tower's short and fat, and it's got a very small hat. It isn't for shouting from, it's for waving from.
    s.taper(lime, [-6.4, -4.4, 4.2, 4.], g, g + 8.4, [3.4, 3.2]);
    s.block(lime, [-6.4, -4.4, 3.8, 3.6], g + 8.3, g + 8.7);
    for (x, z) in [(-0.9, -0.9), (0.9, -0.9), (0.9, 0.9), (-0.9, 0.9)] {
        s.block(lime, [-6.4 + x, -4.4 + z, 0.5, 0.5], g + 8.6, g + 10.2);
    }
    s.taper(lime, [-6.4, -4.4, 2.5, 2.5], g + 10.1, g + 11.6, [0.2, 0.2]);
    let blue = [82, 142, 168];
    pane(
        s,
        blue,
        Vec3::new(0., g + 0.1, -2.),
        Vec2::NEG_Y,
        [1.5, 2.3],
    );
    for x in [-3.4, 3.4] {
        pane(s, SOOT, Vec3::new(x, g + 1.7, -2.), Vec2::NEG_Y, [0.5, 0.8]);
    }
    // The school, and a place to sleep, and a cupboard for the oil.
    s.block(lime, [12., -8., 8.6, 9.], g, g + 3.);
    for z in [-10.2, -5.8] {
        dome(s, Vec2::new(12., z), 1.9, g + 2.9);
    }
    pane(
        s,
        blue,
        Vec3::new(7.7, g + 0.1, -8.),
        Vec2::NEG_X,
        [1.2, 2.],
    );
    // The well, and the hole for the rain.
    s.post(
        lime,
        Vec2::new(3., -8.4),
        &[(0.9, g), (0.9, g + 0.8), (0.6, g + 0.86)],
        10,
    );
    s.block(lime, [-12.4, -10., 5., 4.], g, g + 2.2);
    // Underneath here somebody's making bread. It's cooler. You can only see where the smoke comes out.
    for (x, z) in [(26., 6.), (30., 10.), (26., 14.)] {
        let y = hi(Vec2::new(x, z));
        dome(s, Vec2::new(x, z), 2.6, y - 0.5);
        s.post(lime, Vec2::new(x, z), &[(0.4, y + 1.4), (0.3, y + 2.4)], 6);
    }
    for i in 0..5 {
        let x = 34. + 0.8 * i as f32;
        s.block(lime, [x, 6., 0.8, 2.], g - 1., g - 0.3 + 0.12 * i as f32);
    }
    folk(s, &[(4., -6.6), (2., -7.4), (-2., -10.)], g + 0.1);
    if phase == "listed" {
        folk(
            s,
            &[(24., -4.), (26., -5.), (22., -8.), (-26., -4.)],
            hi(Vec2::new(24., -5.)),
        );
        let y = hi(Vec2::new(21., -12.));
        s.block([172, 142, 106], [21., -12., 0.16, 2.], y + 0.8, y + 1.9);
        s.block(OAK, [21., -12., 0.14, 0.14], y - 0.4, y + 0.9);
    } else {
        let p = Vec2::new(26., -6.);
        beast(
            s,
            Beast {
                coat: [142, 132, 122],
                size: [1.3, 0.95, 0.4],
                horns: 0.,
            },
            p,
            2.8,
            hi(p),
        );
        s.post(
            [186, 116, 82],
            Vec2::new(6., -8.),
            &[(0.2, g), (0.4, g + 0.6), (0.2, g + 1.)],
            7,
        );
    }
}
