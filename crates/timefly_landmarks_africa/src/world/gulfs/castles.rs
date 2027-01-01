//! Three castles. One's on a hill, one's on an island, and one's on the beach.
use super::*;

/// El-Gindi, Saladin's fort on a flat-topped hill. The gate's at the `+z` end and so's the way up.
pub(super) fn gindi(s: &mut Site) {
    let new = s.phase == Some("new");
    let edge = |p: Vec2| (p / Vec2::new(66., 48.)).length() + 0.06 * slow(p, 0.08);
    let high = |p: Vec2| {
        let hill = 30. * ease(1.75, 1.06, edge(p)) + 13. * ease(1.1, 1.0, edge(p));
        LOW + hill + 0.5 * slow(p, 0.1) * ease(1.1, 1.5, edge(p))
    };
    ground(s, [140., 116.], [112, 92], high, |p, _, steep| {
        let band = if (high(p) * 0.3).sin() > 0.4 { 14 } else { 0 };
        if edge(p) < 1. {
            sandy(p)
        } else {
            tone(mix(SAND, [182, 148, 106], 1.4 * steep), band)
        }
    });
    let y = LOW + 43.;
    let c: Colour = if new {
        [226, 206, 164]
    } else {
        [202, 176, 132]
    };
    let all = round(Vec2::ZERO, [60., 43.], 14);
    for (i, &a) in all.iter().enumerate() {
        let b = all[(i + 1) % all.len()];
        if new || i % 4 != 2 {
            wall(
                s,
                c,
                [a, b],
                2.,
                [y - 2., y + if new { 5. } else { 1.4 + 2. * odd(i) }],
            );
        }
        let t = if new { 7. } else { 2.5 + 3.5 * odd(i + 30) };
        s.post(c, a, &[(3.6, y - 3.), (3.4, y + t)], 8);
        if new {
            s.post(tone(c, 8), a, &[(3.8, y + t), (3.8, y + t + 0.9)], 8);
        }
    }
    gate(s, c, Vec2::new(0., 42.), y, new);
    mosque(s, c, Vec2::new(-22., -6.), y, new);
    // Under the floor there's enough water for everybody. That's what the castle's really for.
    for (x, z) in [(14., -14.), (26., -8.), (6., -26.)] {
        s.block(tone(c, -18), [x, z, 7., 4.4], y - 0.3, y + 0.6);
        s.block(DARK, [x, z, 5., 2.6], y, y + 0.66);
    }
    let rooms = [
        (34., 12.),
        (42., 4.),
        (-38., 16.),
        (-44., 6.),
        (24., 24.),
        (-14., -30.),
    ];
    for (i, (x, z)) in rooms.into_iter().enumerate() {
        let at = [x, z, 9., 7.];
        if new {
            s.block(tone(c, -6), at, y - 0.3, y + 3.8);
            s.patch(
                DARK,
                Vec3::new(x, y, z + 3.52),
                Vec2::Y,
                [-0.6, 0.6],
                [0., 2.],
            );
        } else {
            s.rooms_left(tone(c, -6), at, [2, 1], 0.7, [y - 0.2, 1.3 + odd(i)]);
        }
    }
    if new {
        for i in 0..4 {
            camel(s, Vec2::new(-6. + 4. * i as f32, 24.), 0.2, y);
        }
        folk(
            s,
            &[(0., 30.), (2., 28.), (-3., 12.), (12., -10.), (15., -10.)],
            y,
        );
    } else {
        folk(s, &[(1., 30.), (14., -10.)], y);
    }
}

/// A big door with writing over it that says who did it, and then who he was working for.
fn gate(s: &mut Site, c: Colour, p: Vec2, y: f32, new: bool) {
    let h = if new { 8. } else { 6.2 };
    for d in [-1., 1.] {
        s.block(c, [p.x + 4. * d, p.y, 4.4, 7.], y - 3., y + h);
    }
    s.block(c, [p.x, p.y, 3.8, 7.], y + 4., y + h);
    s.block(DARK, [p.x, p.y - 1., 3.6, 0.3], y - 0.2, y + 4.);
    s.block(tone(c, 20), [p.x, p.y + 3.55, 3.2, 0.2], y + 4.5, y + 5.7);
}

fn mosque(s: &mut Site, c: Colour, p: Vec2, y: f32, new: bool) {
    let at = [p.x, p.y, 16., 11.];
    if !new {
        s.rooms_left(c, at, [1, 1], 0.9, [y - 0.2, 2.6]);
        s.block(c, [p.x, p.y - 5.4, 4., 1.6], y - 0.2, y + 4.4);
        s.block(DARK, [p.x, p.y - 4.55, 1.3, 0.2], y, y + 2.6);
        return;
    }
    s.block(tone(c, 10), at, y - 0.3, y + 5.);
    for i in 0..3 {
        let x = p.x - 5. + 5. * i as f32;
        s.patch(
            DARK,
            Vec3::new(x, y, p.y + 5.52),
            Vec2::Y,
            [-0.9, 0.9],
            [0., 3.2],
        );
    }
    s.post(
        [236, 228, 208],
        p,
        &[(2.6, y + 5.), (2.5, y + 6.2), (1.6, y + 7.6), (0., y + 8.2)],
        12,
    );
}

/// Pharaoh's Island: a castle with sea all round it. `+x` is out to sea and the land's over at `-x`.
pub(super) fn island(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    let edge = |p: Vec2| {
        let q = Vec2::new(p.x + 0.12 * p.y, p.y);
        (q / Vec2::new(78., 165.)).length() + 0.05 * slow(p, 0.05)
    };
    let hump = |p: Vec2, at: [f32; 2], r: [f32; 2]| {
        ease(1., 0.3, ((p - Vec2::from(at)) / Vec2::from(r)).length())
    };
    let pool = |p: Vec2| hump(p, [-36., 56.], [26., 40.]);
    let high = |p: Vec2| {
        let hills = 19. * hump(p, [6., -58.], [62., 76.]) + 13. * hump(p, [14., 84.], [44., 60.]);
        let shore = -24. + 26.5 * ease(1.28, 0.93, edge(p));
        shore + hills * ease(1., 0.8, edge(p)) - 8. * pool(p)
    };
    s.land(Vec2::new(112., 222.), [80, 156], high, |p, steep| {
        let y = high(p);
        (edge(p) < 1.4).then(|| {
            if y < -2. || pool(p) > 0.5 && y < 0. {
                [62, 112, 112]
            } else if y < 1.2 {
                [206, 186, 148]
            } else {
                mix(red(p), [112, 84, 74], steep)
            }
        })
    });
    if phase == "copper" {
        for (i, (x, z)) in [(-20., 8.), (-10., 14.), (-26., 20.)]
            .into_iter()
            .enumerate()
        {
            let y = high(Vec2::new(x, z));
            s.block(STONE, [x, z, 6., 5.], y - 1.5, y + 2.6 + 0.3 * i as f32);
        }
        dhow(s, Vec2::new(-98., 40.), 1.2, 0.);
        folk(s, &[(-30., 12.), (-28., 11.)], high(Vec2::new(-29., 12.)));
        return;
    }
    keep(s, phase, high(Vec2::new(6., -58.)));
    // There's a little harbour inside, for one boat at a time.
    let low = round(Vec2::new(-8., 62.), [52., 74.], 16);
    for (i, &a) in low.iter().enumerate() {
        let b = low[(i + 1) % low.len()];
        let y = high(a).max(1.);
        let h = if phase == "left" { 0.9 + odd(i) } else { 3.6 };
        if i != 9 {
            wall(s, STONE, [a, b], 1.6, [-2.5, y + h]);
        }
        s.block(STONE, [a.x, a.y, 5., 5.], -3., y + h + 1.);
    }
    if phase != "left" {
        dhow(s, Vec2::new(-99., 64.), 1.5, 0.);
    }
    let y = high(Vec2::new(-22., 4.));
    folk(s, &[(-22., 4.), (-24., 6.), (-20., 7.)], y);
}

/// The castle on the top of the island. They've mended it, and then they've mended it a bit more.
fn keep(s: &mut Site, phase: &str, top: f32) {
    let c: Colour = match phase {
        "left" => [182, 146, 116],
        "mended" => [222, 194, 156],
        _ => [202, 168, 134],
    };
    let down = phase == "left";
    let all: [[f32; 2]; 8] = [
        [-12., -92.],
        [12., -94.],
        [26., -74.],
        [27., -44.],
        [16., -24.],
        [-6., -22.],
        [-20., -40.],
        [-21., -72.],
    ];
    let y = top - 1.;
    for (i, a) in all.into_iter().enumerate() {
        let [a, b] = [a, all[(i + 1) % 8]].map(Vec2::from);
        let h = if down { 2. + 2. * odd(i + 4) } else { 7. };
        wall(s, c, [a, b], 2., [y - 15., y + h]);
        let t = if down { 3. + 4. * odd(i + 14) } else { 10. };
        s.block(c, [a.x, a.y, 7., 7.], y - 16., y + t);
        if !down {
            s.teeth(tone(c, 6), [a.x, a.y, 7., 7.], y + t, 1.);
        }
    }
    s.polygon(tone(c, -16), &all.map(Vec2::from), y - 15., y + 0.4);
    for (i, (x, z)) in [(-8., -76.), (10., -70.), (-10., -48.), (12., -40.)]
        .into_iter()
        .enumerate()
    {
        let at = [x, z, 11., 9.];
        if down {
            s.rooms_left(c, at, [2, 1], 0.7, [y + 0.3, 1.4 + odd(i)]);
        } else {
            s.block(tone(c, 6), at, y, y + 4.2 + i as f32 * 0.5);
            s.patch(
                DARK,
                Vec3::new(x, y + 0.4, z + 4.52),
                Vec2::Y,
                [-0.6, 0.6],
                [0., 2.1],
            );
        }
    }
    if !down {
        // A tower with holes in, for pigeons. They take the post.
        s.post(
            tone(c, 12),
            Vec2::new(1., -58.),
            &[(2.8, y), (2.5, y + 12.)],
            12,
        );
        for i in 0..s.steps(10, 6, 0) {
            let a = Vec2::from_angle(0.63 * i as f32);
            let at = Vec3::new(
                1. + 2.6 * a.x,
                y + 8. + 1.2 * (i % 3) as f32,
                -58. + 2.6 * a.y,
            );
            s.patch(DARK, at, a, [-0.2, 0.2], [0., 0.4]);
        }
    }
}

/// Nuweiba's fort: four walls, a gate, and a well. The sea's at `+x`.
pub(super) fn nuweiba(s: &mut Site) {
    let police = s.phase == Some("police");
    let high = |p: Vec2| LOW + 0.2 + 0.35 * slow(p, 0.07) + 0.5 * ease(30., 46., p.length());
    ground(s, [84., 72.], [60, 52], high, |p, _, _| {
        mix(SAND, [196, 152, 112], 0.5 + 0.6 * slow(p, 0.06))
    });
    let y = LOW + 0.3;
    let c: Colour = if police {
        [206, 172, 128]
    } else {
        [192, 158, 118]
    };
    let (w, h) = (14., 5.);
    for d in [-1., 1.] {
        s.block(c, [0., w * d, 2. * w + 1.4, 1.4], y - 0.4, y + h);
        s.block(
            c,
            [-w * d.max(0.), 0., if d > 0. { 1.4 } else { 0.01 }, 2. * w],
            y - 0.4,
            y + h,
        );
        s.block(c, [w, 8.2 * d, 1.4, 11.6], y - 0.4, y + h);
    }
    s.block(c, [w, 0., 1.4, 4.8], y + 3.4, y + h + 1.2);
    for (x, z) in [(-w, -w), (-w, w), (w, -w), (w, w)] {
        s.block(c, [x, z, 5., 5.], y - 0.5, y + h + 1.6);
        s.teeth(tone(c, 8), [x, z, 5., 5.], y + h + 1.6, 0.8);
    }
    for d in [-1., 1.] {
        s.teeth(tone(c, 8), [0., w * d, 2. * w - 5., 1.4], y + h, 0.8);
    }
    // Slits. You can see out and nobody can see in, except that they can see there's a slit.
    for i in 0..s.steps(7, 5, 0) {
        let u = -9. + 3. * i as f32;
        for d in [-1., 1.] {
            let at = Vec3::new(u, y + 2., d * (w + 0.72));
            s.patch(DARK, at, Vec2::new(0., d), [-0.12, 0.12], [0., 1.2]);
        }
    }
    s.block(tone(c, -10), [-9.6, 0., 6., 22.], y - 0.2, y + 3.4);
    for z in [-7., 0., 7.] {
        s.patch(
            DARK,
            Vec3::new(-6.58, y, z),
            Vec2::X,
            [-0.6, 0.6],
            [0., 2.1],
        );
    }
    s.post(
        STONE,
        Vec2::new(3., -3.),
        &[(1.8, y - 0.2), (1.8, y + 1.)],
        12,
    );
    s.post(
        DARK,
        Vec2::new(3., -3.),
        &[(1.3, y + 0.9), (1.3, y + 1.04)],
        12,
    );
    for i in 0..s.steps(26, 18, 9) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::new(60., 52.) * (0.55 + 0.4 * odd(i + 40));
        if p.length() > 27. && p.y.abs() > 6. {
            palm(s, p, high(p), 7. + 4. * odd(i + 80));
        }
    }
    if police {
        for i in 0..5 {
            let p = Vec2::new(24. + 4.4 * i as f32, 3. - 1.4 * (i % 2) as f32);
            camel(s, p, 0.1, high(p));
            folk(s, &[(p.x, p.y + 2.)], high(p));
        }
        folk(s, &[(3., 0.), (5., -2.), (17., -3.), (17., 3.)], y);
        s.rod(
            OAK,
            Vec3::new(w, y + 6.5, w),
            Vec3::new(w, y + 13., w),
            0.09,
        );
        s.block([196, 52, 52], [w + 1.1, w, 2.2, 0.08], y + 11.4, y + 12.8);
    } else {
        folk(s, &[(22., 2.), (24., 3.), (4., 2.)], y);
    }
}
