//! Places with a bit missing out of the middle.
use super::*;

/// Pedra de Lume. It's a volcano, and the sea got in underneath, and now it's full of salt. So you can float in a
/// volcano. I didn't make that up.
pub(super) fn lume(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [640., 540.];
    let wide = |p: Vec2| {
        let q = Vec2::from_angle(-0.25).rotate(p);
        (q / Vec2::new(1.27, 1.)).length() - 340. + 8. * slow(p, 0.012)
    };
    let high = bowl(wide, half, [60., 200.], 36.);
    let pans = match phase {
        "old" => 130.,
        "rope" => 300.,
        _ => 260.,
    };
    let size = 46.;
    let turn = Vec2::from_angle(0.5);
    let cell = move |p: Vec2| (turn.rotate(p) / size).floor();
    let salty = move |p: Vec2| {
        let c = (cell(p) + 0.5) * size;
        (c / Vec2::new(1.15, 0.95)).length() < pans
    };
    ground(s, half, [128, 108], high, |p, _, steep| {
        let d = wide(p);
        if d < 0. {
            if !salty(p) {
                return mix([112, 142, 112], [196, 176, 146], ease(0., -70., d));
            }
            let c = cell(p);
            let k = odd((c.x * 7. + c.y * 13. + 200.) as usize);
            return if k < 0.3 {
                [206, 162, 156]
            } else if k < 0.6 {
                [172, 196, 196]
            } else {
                [236, 232, 226]
            };
        }
        if steep > 0.75 {
            return [142, 104, 78];
        }
        mix([172, 126, 92], [192, 146, 106], 0.5 + 0.8 * slow(p, 0.012))
    });
    // The little banks between, for walking along with a rake.
    for i in 0..13 {
        for (k, way) in [flip(turn), flip(turn).perp()].into_iter().enumerate() {
            let at = (i as f32 - 6.) * size;
            let side = way.perp() * at;
            let long = (0.9 * pans * pans - at * at).max(0.).sqrt();
            if long > size {
                let (a, b) = (side - way * long, side + way * long);
                s.beam(
                    tone([156, 132, 106], 6 * k as i32),
                    Vec3::new(a.x, LOW + 0.1, a.y),
                    Vec3::new(b.x, LOW + 0.1, b.y),
                    0.75,
                );
            }
        }
    }
    for i in 0..s.steps(34, 20, 8) {
        let p = Vec2::from_angle(2.4 * i as f32) * 0.8 * pans * odd(i + 3).sqrt();
        s.post([246, 244, 240], p, &[(2.6, LOW - 0.1), (0., LOW + 2.6)], 8);
    }
    let people: Vec<_> = (0..14)
        .map(|i| Vec2::from_angle(2.4 * i as f32 + 0.6) * 0.7 * pans * odd(i + 40).sqrt())
        .map(|p| (p.x, p.y))
        .collect();
    folk(s, &people, LOW + 0.1);
    if phase != "old" {
        ropeway(s, phase == "rope", high);
    }
    // The way in. They got fed up with climbing over so they dug a hole through the side.
    let p = Vec2::from_angle(0.55) * 462.;
    s.placed(p, 0.55 - 0.5 * PI, |s| {
        let y = high(p);
        s.block([156, 126, 102], [0., 0., 9., 6.], y - 3., y + 5.);
        s.block(DARK, [0., 3.02, 4.4, 0.1], y - 0.6, y + 3.4);
    });
    if phase == "now" {
        for i in 0..4 {
            let p = Vec2::new(150. + 13. * i as f32, 205. - 6. * i as f32);
            s.block([206, 186, 152], [p.x, p.y, 9., 6.], LOW - 0.3, LOW + 3.);
            s.ridged(THATCH, [p.x, p.y, 10.4, 7.4], LOW + 2.9, 2.);
        }
    }
}

/// Turned the other way.
fn flip(v: Vec2) -> Vec2 {
    Vec2::new(v.x, -v.y)
}

/// The wire that took the salt to the boats, over the edge in buckets. Now it's only the legs.
fn ropeway(s: &mut Site, going: bool, high: impl Fn(Vec2) -> f32) {
    let way = Vec2::from_angle(0.42);
    let wood: Colour = [122, 96, 74];
    for i in 0..8 {
        let p = way * (150. + 54. * i as f32);
        let y = high(p);
        let h = 13. + (i % 2) as f32;
        for side in [-1.6, 1.6] {
            let q = p + way.perp() * side;
            s.rod(
                wood,
                Vec3::new(q.x, y - 0.5, q.y),
                Vec3::new(p.x, y + h, p.y),
                0.22,
            );
        }
        let (a, b) = (p - way.perp() * 2.6, p + way.perp() * 2.6);
        s.rod(
            wood,
            Vec3::new(a.x, y + h, a.y),
            Vec3::new(b.x, y + h, b.y),
            0.2,
        );
        if going && i < 7 {
            let q = way * (150. + 54. * (i + 1) as f32);
            let z = high(q) + 13. + ((i + 1) % 2) as f32;
            for side in [-2.3, 2.3] {
                let (a, b) = (p + way.perp() * side, q + way.perp() * side);
                s.rod(
                    DARK,
                    Vec3::new(a.x, y + h, a.y),
                    Vec3::new(b.x, z, b.y),
                    0.07,
                );
                let m = 0.5 * (a + b);
                let w = 0.5 * (y + h + z);
                s.block([236, 232, 222], [m.x, m.y, 1.5, 1.1], w - 1.9, w - 0.9);
            }
        }
    }
}

/// Ngwenya. They came here for the red. Forty thousand years ago! Nobody'd got anything yet and they already wanted to
/// be red.
pub(super) fn ngwenya(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [310., 280.];
    let pit = move |p: Vec2| ((p - Vec2::new(74., 46.)) / Vec2::new(1.15, 1.)).length() - 46.;
    let dug = phase != "ochre";
    let high = move |p: Vec2| {
        let hill = 62. * ease(250., 30., (p - Vec2::new(-20., -40.)).length())
            + 5. * slow(p, 0.025) * ease(280., 200., p.length());
        // The cliff with the cave in looks at you.
        let cliff = 17. * ease(8., 0., p.y + 52.) * ease(74., 40., (p.x + 86.).abs());
        let y = hill + cliff;
        if !dug {
            return LOW + y.max(0.);
        }
        // Steps, going down. Each one's as high as a house.
        let d = pit(p).max(0.);
        let stair = 11. * ((d / 17.).floor() + ease(0.72, 1., (d / 17.).fract()));
        LOW + y.min(stair + 1.).max(0.)
    };
    ground(s, half, [124, 112], high, |p, y, steep| {
        if dug && pit(p) < 0. {
            return if phase == "now" {
                [72, 132, 122]
            } else {
                [152, 78, 58]
            };
        }
        if dug && pit(p) < 74. && y > LOW + 0.4 {
            return mix([156, 76, 56], [186, 112, 82], 0.5 + 0.8 * slow(p, 0.05));
        }
        if steep > 1.1 {
            return [156, 92, 70];
        }
        mix([132, 142, 78], [166, 152, 92], 0.5 + 0.8 * slow(p, 0.02))
    });
    let cave = Vec2::new(-86., -42.);
    let y = high(cave);
    for (x, r) in [(-10.5, 6.5), (10.5, 7.), (-4., 5.), (4.6, 5.4)] {
        let up = if r < 6. { 4.2 } else { -1. };
        s.boulder([142, 82, 64], cave + Vec2::new(x, -5.), y + up, r);
    }
    s.block(
        [112, 66, 52],
        [cave.x, cave.y - 6., 18., 5.5],
        y - 2.,
        y + 7.5,
    );
    s.block(
        [46, 26, 24],
        [cave.x, cave.y - 3., 12., 0.5],
        y - 0.4,
        y + 5.,
    );
    s.block(
        [166, 52, 42],
        [cave.x, cave.y - 2.8, 7., 0.4],
        y + 0.2,
        y + 2.,
    );
    for i in 0..5 {
        let p = cave + Vec2::new(-5. + 2.4 * i as f32, 1.5 + 1.5 * odd(i));
        s.boulder([176, 52, 42], p, high(p) - 0.2, 0.8);
    }
    let near: Vec<_> = [(-5., 4.), (-2., 3.), (1.6, 4.6), (5., 3.)]
        .iter()
        .map(|&(x, z)| (cave.x + x, cave.y + z))
        .collect();
    folk(s, &near, y - 0.2);
    wood(s, half, 110, 8., high, |p| {
        pit(p) < 90. || p.distance(cave) < 34. || slow(p, 0.02) > 0.3
    });
    if phase == "iron" {
        for i in 0..4 {
            // A digger's bucket holds more than a house. I checked. There wasn't a house in it, but you could.
            let p = Vec2::new(40. + 24. * i as f32, 40. + 11. * odd(i));
            s.block([226, 172, 62], [p.x, p.y, 7., 4.4], LOW + 1.4, LOW + 4.4);
            s.block([62, 58, 56], [p.x, p.y, 7.6, 5.], LOW, LOW + 1.5);
            let a = Vec3::new(p.x + 2., LOW + 4., p.y);
            let b = Vec3::new(p.x + 7.6, LOW + 8., p.y);
            s.beam([226, 172, 62], a, b, 0.5);
            s.beam(
                [226, 172, 62],
                b,
                Vec3::new(p.x + 10.6, LOW + 2.6, p.y),
                0.4,
            );
        }
        let p = Vec2::new(60., 190.);
        let y = high(p);
        s.block([172, 166, 156], [p.x, p.y, 26., 13.], y - 2., y + 9.);
        s.ridged(TIN, [p.x, p.y, 27., 14.], y + 8.9, 3.);
        for i in 0..6 {
            s.block(
                [126, 76, 62],
                [p.x - 46. + 11. * i as f32, p.y + 16., 10., 3.2],
                y - 1.5,
                y + 3.4,
            );
        }
    }
    if phase == "now" {
        folk(
            s,
            &[(64., 120.), (66., 121.), (-60., 30.)],
            high(Vec2::new(65., 120.)),
        );
    }
}

/// Cova. It's a volcano with a farm in the bottom, and when the cloud comes it's a bowl of soup with a farm in the
/// bottom.
pub(super) fn cova(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [620., 580.];
    let wide = |p: Vec2| (p / Vec2::new(1., 0.95)).length() - 300. + 12. * slow(p, 0.014);
    let high = bowl(wide, half, [120., 290.], 72.);
    ground(s, half, [128, 118], high, |p, _, steep| {
        let d = wide(p);
        if d < -6. {
            // Everybody's got a bit, and nobody's got the same bit.
            let c = (Vec2::from_angle(0.3).rotate(p) / Vec2::new(46., 31.)).floor();
            let k = odd((c.x * 5. + c.y * 11. + 300.) as usize);
            let crops: [Colour; 4] = [
                [152, 146, 82],
                [172, 132, 92],
                [122, 142, 72],
                [186, 162, 106],
            ];
            return crops[(3.99 * k) as usize];
        }
        if steep > 1. {
            return [126, 104, 80];
        }
        mix(
            [92, 122, 66],
            [142, 142, 82],
            0.5 + 0.8 * slow(p, 0.02) - 0.2 * ease(80., 0., d),
        )
    });
    wood(s, half, if now { 420 } else { 190 }, 17., high, |p| {
        wide(p) < 6. || slow(p, 0.02) > 0.5
    });
    for i in 0..5 {
        let p = Vec2::from_angle(1.1 * i as f32) * 170. * (0.5 + 0.5 * odd(i));
        s.block([186, 166, 142], [p.x, p.y, 7.5, 5.], LOW + 0.3, LOW + 3.4);
        s.ridged(THATCH, [p.x, p.y, 8.6, 6.2], LOW + 3.3, 2.2);
        folk(s, &[(p.x + 6., p.y + 5.)], LOW + 0.8);
    }
    for i in 0..7 {
        let p = Vec2::new(-70. + 11. * i as f32, 60. + 30. * odd(i));
        cow(s, p, 2. * odd(i), high(p), i);
    }
    // A dragon tree. It bleeds red if you cut it, so nobody does, mostly.
    for i in 0..4 {
        let p = Vec2::new(190. - 23. * i as f32, 322. + 14. * odd(i));
        let y = high(p);
        s.post([156, 142, 126], p, &[(0.9, y - 0.5), (0.5, y + 4.)], 7);
        for k in 0..s.steps(7, 5, 3) {
            let v = Vec2::from_angle(0.9 * k as f32);
            let q = p + 2.8 * v;
            s.rod(
                [156, 142, 126],
                Vec3::new(p.x, y + 3.8, p.y),
                Vec3::new(q.x, y + 6.4, q.y),
                0.3,
            );
            s.post(
                [106, 132, 92],
                q,
                &[(0.3, y + 6.), (1.6, y + 7.2), (0., y + 7.9)],
                7,
            );
        }
    }
    folk(
        s,
        &[(150., 330.), (152., 331.)],
        high(Vec2::new(151., 330.)),
    );
}

/// Chã das Caldeiras. People live inside the volcano. It tells them to go away, and they do, and then they come back
/// and plant more grapes.
pub(super) fn caldeiras(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [150., 134.];
    let tongue = move |p: Vec2| {
        if phase == "before" {
            return -1.;
        }
        let edge = 14. * slow(p, 0.06) + 5. * slow(p, 0.15);
        1. - ((p - Vec2::new(34., -40.)).length() + edge) / 78.
    };
    let high = move |p: Vec2| {
        LOW + 0.8
            + 14. * ease(-20., -112., p.y)
            + 0.5 * slow(p, 0.06)
            + (4.6 + 1.6 * slow(p, 0.19)) * ease(0., 0.13, tongue(p))
    };
    ground(s, half, [116, 104], high, |p, _, _| {
        if tongue(p) > 0.03 {
            return mix([42, 38, 40], [72, 62, 60], 0.5 + 0.9 * slow(p, 0.12));
        }
        mix(ASH, [112, 98, 88], 0.5 + 0.8 * slow(p, 0.05))
    });
    // Each vine's got its own little hole, so it can keep its feet cool.
    for i in 0..12 {
        for k in 0..17 {
            let p = Vec2::new(
                -98. + 11.6 * k as f32,
                24. + 7. * i as f32 - if i > 6 { 130. } else { 0. },
            );
            if tongue(p) > -0.1 || (p / Vec2::from(half)).length() > 0.76 || p.y.abs() < 16. {
                continue;
            }
            let j = i * 17 + k;
            s.boulder(
                tone([112, 142, 66], (j % 3) as i32 * 9 - 9),
                p,
                high(p) - 0.5,
                1. + 0.5 * odd(j),
            );
        }
    }
    let homes = [
        (-70., 2.),
        (-46., -6.),
        (-24., 4.),
        (2., -8.),
        (26., 3.),
        (52., -4.),
        (76., 4.),
        (38., -36.),
        (10., -42.),
        (62., -40.),
    ];
    for (i, (x, z)) in homes.into_iter().enumerate() {
        let p = Vec2::new(x, z);
        let buried = tongue(p) > -0.05;
        let y = if buried { LOW + 0.9 } else { high(p) };
        if i % 3 == 0 {
            // The round ones are how they used to do it: lava, with a hat.
            s.post(tone(ASH, 22), p, &[(3., y - 0.5), (3., y + 2.5)], 11);
            if !buried {
                s.post(THATCH, p, &[(3.7, y + 2.3), (0., y + 5.3)], 11);
            }
        } else {
            let c = [[206, 196, 176], [196, 152, 122], [172, 166, 156]][i % 3];
            s.block(c, [x, z, 8., 6.], y - 0.6, y + 3.1);
            if buried {
                // Only the top bit's showing. There's a shelf in there with somebody's cups on.
                s.block(tone(c, -20), [x, z, 8.4, 6.4], y + 5.2, y + 6.);
                s.block(c, [x, z, 7.9, 5.9], y + 3., y + 5.3);
            } else {
                s.block(tone(c, 12), [x, z, 8.5, 6.5], y + 3., y + 3.4);
                s.block([92, 112, 142], [x, z + 3.02, 1.1, 0.12], y, y + 2.1);
            }
        }
    }
    if phase != "buried" {
        folk(
            s,
            &[
                (-50., 16.),
                (-48., 17.),
                (-10., 15.),
                (-66., 30.),
                (-30., 44.),
            ],
            high(Vec2::new(-40., 20.)),
        );
        for i in 0..4 {
            let p = Vec2::new(-16. + 3. * i as f32, 12.);
            s.post(
                [112, 66, 52],
                p,
                &[(0.6, LOW + 0.7), (0.75, LOW + 1.3), (0.6, LOW + 1.9)],
                9,
            );
        }
    } else {
        folk(
            s,
            &[(-80., 40.), (-78., 41.), (-76., 39.)],
            high(Vec2::new(-78., 40.)),
        );
    }
    let p = Vec2::new(-20., -106.);
    bush(s, p, high(p), 9., 1);
}
