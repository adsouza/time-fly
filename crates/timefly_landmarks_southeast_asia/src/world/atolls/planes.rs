//! Places where aeroplanes stopped, and what became of them.
use super::*;

/// One that's gone down, seen through the top of the water.
fn drowned(s: &mut Site, p: Vec2, turn: f32, lake: Colour) {
    let c = tone(lake, 30);
    s.placed(p, turn, |s| {
        s.block(c, [2.4, 0., 4., 31.6], 0., LOW + 0.06);
        s.block(tone(c, 7), [0., 0., 19., 2.4], 0., LOW + 0.14);
        s.block(c, [-9.4, 0., 2., 9.2], 0., LOW + 0.1);
        for z in [-3., 3.] {
            s.block(tone(c, -24), [5., z, 2., 1.3], 0., LOW + 0.1);
        }
    });
}

/// A leaf house on legs, its door at `+z`.
fn leaf_house(s: &mut Site, [x, z, l, w]: [f32; 4], g: f32) {
    for a in [-0.4, 0., 0.4] {
        for b in [-0.4, 0.4] {
            s.block(OAK, [x + a * l, z + b * w, 0.26, 0.26], g - 0.6, g + 1.3);
        }
    }
    s.block([176, 148, 104], [x, z, l, w], g + 1.2, g + 3.6);
    s.ridged([148, 122, 82], [x, z, l + 1.6, w + 1.8], g + 3.4, 0.6 * w);
    pane(
        s,
        SOOT,
        Vec3::new(x, g + 1.3, z + 0.5 * w),
        Vec2::Y,
        [1., 1.9],
    );
    s.beam(
        OAK,
        Vec3::new(x, g - 0.2, z + 0.5 * w + 2.),
        Vec3::new(x, g + 1.2, z + 0.5 * w),
        0.3,
    );
}

/// Lake Tegano, on Rennell: a lake on top of an island, with aeroplanes in. The lake's at `+z`.
pub(super) fn tegano(s: &mut Site) {
    let phase = s.phase.unwrap_or("boat");
    let lake = [72, 128, 134];
    let half = [180., 150.];
    let edge = |p: Vec2| -8. - p.y + 9. * (0.035 * p.x).sin() + 4. * (0.09 * p.x).sin();
    let islet = |p: Vec2| {
        [(-62., 46., 13.), (54., 62., 17.), (92., 26., 10.)]
            .into_iter()
            .map(|(x, z, r)| 1. - (p - Vec2::new(x, z)).length() / r)
            .fold(0., f32::max)
    };
    let high = |p: Vec2| {
        let d = edge(p);
        1.2 * ease(0., 8., d) + 20. * ease(46., 100., d) + 4. * ease(0., 0.6, islet(p))
    };
    ground(s, half, [112, 94], high, |p, y, steep| {
        if y < 0.06 {
            tone(lake, (8. * (0.05 * p.x + 0.08 * p.y).sin()) as i32)
        } else if steep > 1.2 {
            [152, 148, 134]
        } else if y < 1.5 && edge(p) > 0. {
            tone([132, 158, 88], (10. * (0.1 * p.x).sin()) as i32)
        } else {
            [78, 108, 58]
        }
    });
    for i in 0..s.steps(330, 220, 100) {
        let p = Vec2::new(-150. + 300. * odd(i + 2), -128. + 256. * odd(i + 402));
        if (p / Vec2::from(half)).length() > 0.77 {
            continue;
        }
        let d = edge(p);
        let open = phase != "quiet" && p.x.abs() < 60.;
        if d > 44. || islet(p) > 0.2 || (d > 3. && !open) {
            tree(
                s,
                tone(LEAF, (24. * odd(i)) as i32 - 12),
                p,
                high(p),
                8. + 7. * odd(i + 802),
            );
        } else if d > 26. && i % 2 == 0 {
            palm(s, p, high(p), 10. + 4. * odd(i + 802));
        }
    }
    let g = 1.2 + LOW;
    if phase != "quiet" {
        for i in 0..5 {
            leaf_house(s, [-44. + 21. * i as f32, -36. - 3. * odd(i), 9., 6.], g);
        }
        s.placed(Vec2::new(-20., 2.), 0.4, |s| canoe(s, 8., LOW, true));
        s.placed(Vec2::new(-6., -10.), 0.2, |s| canoe(s, 7., g - 0.2, true));
        folk(s, &[(-21., 2.2), (-19., 1.4)], LOW + 0.3);
        folk(s, &[(-10., -24.), (-6., -26.), (14., -23.), (30., -26.)], g);
    }
    match phase {
        "sunk" | "boat" => {
            for (x, z, a) in [(-30., 34., 0.4), (12., 38., 0.1), (0., 82., 2.9)] {
                drowned(s, Vec2::new(x, z), a, lake);
            }
            if phase == "boat" {
                // They've stopped over one. You have to put your hand round your eyes.
                launch(
                    s,
                    LIME,
                    Vec2::new(-22., 48.),
                    0.7,
                    LOW,
                    &[(-1., 0.), (0.4, 0.3), (1.6, 0.)],
                );
            }
            // A snake that only lives here. It lives here on purpose.
            for k in 0..7 {
                let x = 24. + 0.3 * k as f32;
                let z = 14. + 0.2 * (1.4 * k as f32).sin();
                let c = if k % 2 == 0 { SOOT } else { [212, 192, 122] };
                s.block(c, [x, z, 0.32, 0.14], LOW - 0.2, LOW + 0.16);
            }
        }
        _ => {}
    }
}

/// An aeroplane with four engines, standing on its wheels. `lo` is the ground.
fn liner(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    let c = [206, 212, 218];
    s.placed(p, turn, |s| {
        let ring = |r: f32, x: f32, up: f32| -> Vec<Vec3> {
            (0..10)
                .map(|k| {
                    let a = TAU * k as f32 / 10.;
                    Vec3::new(x, lo + 3.6 + up + r * a.sin(), r * a.cos())
                })
                .collect()
        };
        // It's thin at both ends and it hasn't any corners.
        let rings = [
            ring(0.3, 14.6, -0.4),
            ring(1.2, 13., -0.2),
            ring(1.6, 9.6, 0.),
            ring(1.6, -5., 0.),
            ring(0.9, -11.6, 0.5),
            ring(0.2, -15.4, 0.9),
        ];
        for pair in rings.windows(2) {
            for k in 0..10 {
                let q = [
                    pair[0][k],
                    pair[0][(k + 1) % 10],
                    pair[1][(k + 1) % 10],
                    pair[1][k],
                ];
                let mid = (q[0] + q[2]) / 2.;
                let out = mid - Vec3::new(mid.x, lo + 3.9, 0.);
                let c = if out.y > 0.4 { [240, 240, 236] } else { c };
                face(s.m.part(c), &q, out);
            }
        }
        s.taper(
            tone(c, -10),
            [2., 0., 4.6, 35.],
            lo + 2.6,
            lo + 3.2,
            [3.6, 34.],
        );
        s.block(tone(c, -10), [-13.4, 0., 2.2, 13.], lo + 4.3, lo + 4.6);
        s.taper(
            [62, 92, 152],
            [-13.4, 0., 3.6, 0.4],
            lo + 4.4,
            lo + 8.6,
            [1.8, 0.3],
        );
        for z in [-8.6, -4.6, 4.6, 8.6] {
            let at = Vec3::new(2.6, lo + 3., z);
            s.rod(tone(c, -20), at, at + 3.4 * Vec3::X, 0.65);
            let hub = at + 3.6 * Vec3::X;
            for a in [0.3f32, 2.4, 4.5] {
                s.rod(SOOT, hub, hub + 1.9 * Vec3::new(0., a.cos(), a.sin()), 0.09);
            }
        }
        for (x, z) in [(1., -4.6), (1., 4.6), (11.4, 0.)] {
            s.block(SOOT, [x, z, 0.2, 0.2], lo + 0.5, lo + 2.6);
            s.block(SOOT, [x, z, 1., 0.5], lo - 0.1, lo + 0.9);
        }
        for i in 0..9 {
            for z in [-1.6, 1.6] {
                let at = Vec3::new(8. - 1.5 * i as f32, lo + 3.5, z);
                pane(s, PANE, at, z.signum() * Vec2::Y, [0.5, 0.5]);
            }
        }
        // Some steps on wheels. Somebody has to push them.
        for i in 0..6 {
            let h = lo + 0.5 + 0.4 * i as f32;
            s.block(
                [172, 172, 168],
                [-3.4, 4.6 - 0.5 * i as f32, 1.4, 0.5],
                h - 0.5,
                h,
            );
        }
    });
}

/// The *President Taylor*, which came round the corner and stopped.
fn wreck(s: &mut Site, p: Vec2) {
    s.placed(p, 1.2, |s| {
        let c = [132, 82, 62];
        s.taper(c, [-4., 0., 86., 14.], -1., 8., [92., 17.]);
        s.taper(c, [46., 0., 12., 7.], 0., 9.4, [20., 3.]);
        s.block([152, 118, 96], [-6., 0., 34., 13.], 7.8, 13.);
        s.block([152, 118, 96], [0., 0., 14., 11.], 13., 16.);
        s.post(c, Vec2::new(-9., 0.), &[(2.4, 12.8), (2.4, 21.)], 9);
        for x in [-34., 28.] {
            s.beam(c, Vec3::new(x, 7.6, 0.), Vec3::new(x + 1.6, 24., 0.), 0.3);
        }
    });
}

/// What the sea's left of her.
fn wreck_bit(s: &mut Site, p: Vec2) {
    s.placed(p, 1.2, |s| {
        s.taper([122, 74, 56], [0., 0., 12., 6.], -1., 2.4, [9., 4.]);
        s.block([122, 74, 56], [-17., 2., 7., 2.], -1., 1.3);
    });
}

fn kanton_jetty(s: &mut Site, n: usize) {
    for i in 0..n {
        let x = 8. + 8. * i as f32;
        s.block([172, 152, 122], [x, 0., 8., 3.4], 2.3, 2.6);
        for z in [-1.5, 1.5] {
            s.block(OAK, [x, z, 0.4, 0.4], 0., 2.9);
        }
    }
}

/// Kanton: an island like a bracelet, where the aeroplanes came down for a drink. The lagoon's at `+x`.
pub(super) fn kanton(s: &mut Site) {
    let phase = s.phase.unwrap_or("left");
    let half = [230., 170.];
    let west = |p: Vec2| p.x + 158. + 8. * (0.03 * p.y).sin();
    let east = |p: Vec2| 14. + 7. * (0.04 * p.y + 1.).sin() - p.x;
    let high = |p: Vec2| 2.6 * ease(0., 12., west(p)) * ease(0., 9., east(p));
    ground(s, half, [118, 88], high, |p, y, _| {
        if y < 0.06 {
            if west(p) < 0. {
                if west(p) > -26. {
                    [138, 192, 182]
                } else {
                    [52, 112, 142]
                }
            } else {
                tone([96, 188, 188], (0.3 * east(p).max(-90.)) as i32 + 12)
            }
        } else if west(p) < 20. || east(p) < 10. {
            [240, 232, 210]
        } else {
            tone(
                [172, 168, 118],
                (14. * (0.1 * p.x).sin() * (0.09 * p.y).cos()) as i32,
            )
        }
    });
    let ok = |p: Vec2| (p / Vec2::from(half)).length() < 0.76 && west(p) > 16. && east(p) > 10.;
    let g = 2.6 + LOW;
    for i in 0..s.steps(130, 80, 0) {
        let p = Vec2::new(-150. + 160. * odd(i + 1), -128. + 256. * odd(i + 301));
        let clear = phase != "quiet" && p.x > -116. && p.y.abs() < 62.;
        if ok(p) && !clear {
            s.boulder([124, 144, 92], p, 3.4, 0.8 + 0.8 * odd(i + 601));
        }
    }
    let palms = if phase == "strip" { 5 } else { 12 };
    for i in 0..palms {
        let p = Vec2::new(-4. - 26. * odd(i + 41), -100. + 200. * odd(i + 71));
        if ok(p) {
            palm(s, p, g - 0.4, 8. + 4. * odd(i + 91));
        }
    }
    for i in 0..s.steps(60, 30, 0) {
        let p = Vec2::new(-140. + 130. * odd(i + 12), -110. + 220. * odd(i + 212));
        if ok(p) && (phase != "strip" || i % 3 == 0) {
            bird(
                s,
                if i % 3 == 0 { SOOT } else { FEATHER },
                p,
                TAU * odd(i + 412),
                g - 0.2,
                0.8,
            );
        }
    }

    match phase {
        "strip" => {
            kanton_strip(s, g);
        }
        "left" => {
            kanton_left(s, g);
        }
        _ => {}
    }
}

fn kanton_strip(s: &mut Site, g: f32) {
    kanton_jetty(s, 4);
    // The runway's made of coral, squashed flat.
    s.block([226, 218, 198], [-104., 0., 34., 200.], g - 1., g + 0.02);
    liner(s, Vec2::new(-104., -8.), PI / 2., g + 0.02);
    wreck(s, Vec2::new(-172., 34.));
    // There's a hotel. It came on a ship, and it's got a bath in every room, and no water.
    s.block(LIME, [-52., 0., 13., 15.], g - 0.4, g + 4.4);
    s.ridged([186, 72, 58], [-52., 0., 16., 17.], g + 4.4, 3.);
    for z in [-29., 29.] {
        s.placed(Vec2::new(-52., z), PI / 2., |s| {
            cottage(s, [LIME, [186, 72, 58]], [0., 0., 42., 9.], g, 3.4);
        });
    }
    for y in [-54., 54.] {
        cottage(s, [LIME, [186, 72, 58]], [-22., y, 14., 8.], g, 3.);
    }
    s.block(LIME, [-24., 0., 0.3, 0.3], g - 0.4, g + 13.);
    s.block([62, 92, 162], [-22.4, 0., 2.8, 0.1], g + 11., g + 12.7);
    for z in [-90., 92.] {
        mast(s, Vec2::new(-46., z), g);
    }
    folk(s, &[(-40., 2.), (-36., -1.), (-20., 1.), (-18., -2.)], g);
    folk(s, &[(-90., -4.), (-92., -2.), (-94., -7.), (14., 0.4)], g);
    launch(s, LIME, Vec2::new(40., 12.), 1.4, LOW, &[(0., 0.)]);
}

fn kanton_left(s: &mut Site, g: f32) {
    wreck_bit(s, Vec2::new(-168., 34.));
    kanton_jetty(s, 3);
    for x in [44., 60., 68.] {
        s.block(OAK, [x, 1.5, 0.4, 0.4], 0., 2.4);
    }
    // The hotel's stopped. It's got a tree in now, that's nice for it.
    for (x, z, l, w) in [
        (-52., 0., 13., 15.),
        (-52., -29., 9., 42.),
        (-52., 29., 9., 42.),
    ] {
        s.block([186, 180, 166], [x, z, l, w], g - 0.6, g + 0.3);
        for (a, b) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.3)] {
            let at = [x + a * (l - 0.6), z + b * (w - 0.6), 0.6, 0.6];
            s.block(
                [176, 168, 152],
                at,
                g,
                g + 1.4 + 1.6 * odd((z + 60. + 9. * a) as usize),
            );
        }
    }
    tree(s, [112, 136, 78], Vec2::new(-52., 2.), g, 6.);
    // About forty people live here, and it's a week to the shop.
    for (i, (x, z)) in [(-20., 34.), (-22., 50.), (-18., -34.), (-24., -52.)]
        .into_iter()
        .enumerate()
    {
        leaf_house(s, [x, z, 8., 5.4], g - 0.6 - 0.02 * i as f32);
    }
    s.block([54, 68, 104], [-30., 42., 4., 2.4], g + 1., g + 1.2);
    s.block(OAK, [-30., 42., 0.3, 0.3], g - 0.4, g + 1.);
    folk(s, &[(-14., 40.), (-12., 42.), (-10., -30.), (6., 0.4)], g);
    s.placed(Vec2::new(34., 16.), 0.5, |s| canoe(s, 7., LOW, true));
    s.placed(Vec2::new(4., 26.), 0.2, |s| canoe(s, 6.4, g - 1., true));
}

/// A wireless mast with ropes on.
fn mast(s: &mut Site, p: Vec2, g: f32) {
    s.beam(SOOT, point(p, g - 0.4), point(p, g + 24.), 0.16);
    for a in [0.5, 2.6, 4.7] {
        let foot = p + 9. * Vec2::from_angle(a);
        s.rod(SOOT, point(foot, g - 0.2), point(p, g + 18.), 0.03);
    }
}
