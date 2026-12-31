//! Three forts on three rocks: the Morro of Santiago, the Morro of San Juan and San Lorenzo at the mouth of
//! the Chagres. The same family of engineers, the Antonellis, planned all of them.
use super::*;

fn line(points: &[(f32, f32)]) -> Vec<Vec2> {
    points.iter().map(|&p| p.into()).collect()
}

/// Walls round an outline, with a battlement along the edges named by `guns` and a gun at every other gap.
fn ward(s: &mut Site, c: Colour, ring: &[Vec2], [lo, hi]: [f32; 2], guns: &[usize]) {
    s.polygon(c, ring, lo, hi);
    let n = ring.len();
    let mid = ring.iter().copied().sum::<Vec2>() / n as f32;
    for &i in guns {
        let [a, b] = [ring[i], ring[(i + 1) % n]];
        // Set in a little, so that the battlement stands on the wall.
        let side = (b - a).normalize().perp();
        let side = if side.dot(mid - a) > 0. { side } else { -side };
        parapet(s, c, &[a + 0.7 * side, b + 0.7 * side], hi);
        let long = a.distance(b);
        if s.near() && long > 12. {
            for k in 0..(long / 11.) as usize {
                gun(
                    s,
                    a.lerp(b, (k as f32 + 0.5) / (long / 11.).floor()) + 2.4 * side,
                    hi,
                    -side,
                );
            }
        }
    }
}

/// San Pedro de la Roca at Santiago de Cuba. It goes down the cliff like stairs, with guns on every step.
/// `-x` is out to sea and `-z` is over the way into the bay.
pub(super) fn santiago(s: &mut Site) {
    const TOP: f32 = 46.;
    let phase = s.phase.unwrap_or("now");
    let land = Vec2::new(0.76, 0.65);
    let ring = |sea: f32, inland: f32| -> Vec<Vec2> {
        (0..40)
            .map(|i| {
                let v = Vec2::from_angle(TAU * (i as f32 + 0.37) / 40.);
                v * (sea + (inland - sea) * (0.5 + 0.5 * v.dot(land)).powi(2))
            })
            .collect()
    };
    let rings = [
        (ring(88., 230.), 0.),
        (ring(76., 170.), 16.),
        (ring(64., 128.), 34.),
        (ring(56., 96.), TOP),
    ];
    s.crag(&[ROCK, tone(ROCK, 12), TURF, TURF], &rings, 8., 0.02);
    // The steps down the cliff.
    let down = turn(-land);
    let steps: &[[f32; 5]] = match phase {
        "new" => &[[60., 0., 26., 46., 35.]],
        _ => &[
            [60., 0., 26., 50., 35.],
            [75., 5., 24., 44., 23.],
            [89., 10., 22., 36., 11.],
        ],
    };
    s.placed(Vec2::ZERO, down, |s| {
        for &[x, z, l, w, y] in steps {
            let r = line(&[
                (x - 0.5 * l, z - 0.5 * w),
                (x + 0.5 * l, z - 0.5 * w),
                (x + 0.5 * l, z + 0.5 * w),
                (x - 0.5 * l, z + 0.5 * w),
            ]);
            ward(
                s,
                CORAL_STONE,
                &r,
                [0., y],
                if phase == "blown" { &[] } else { &[0, 1, 2] },
            );
            garita(s, CORAL_STONE, r[1], y);
            garita(s, CORAL_STONE, r[2], y);
            s.stairs([x - 0.5 * l + 3., z + 0.5 * w - 5., 6., 2.4], y, y + 6.);
        }
    });
    let keep = line(&[
        (42., -14.),
        (34., -19.),
        (19., -25.),
        (18., -22.),
        (-2., -32.),
        (1., -36.),
        (-8., -44.),
        (-32., -43.),
        (-30., -29.),
        (-35., -21.),
        (-31., -17.),
        (-23., -11.),
        (-22., 7.),
        (-15., 20.),
        (-15., 35.),
        (-6., 34.),
        (3., 45.),
        (13., 23.),
        (6., 18.),
        (14., 8.),
        (22., -3.),
        (28., 1.),
    ]);
    if phase == "blown" {
        s.polygon(OLD_WALL, &keep, TOP - 2., TOP + 2.4);
        for (i, corner) in keep.iter().enumerate() {
            let p = corner.lerp(Vec2::ZERO, 0.12);
            s.broken(
                OLD_WALL,
                [p.x, p.y, 7., 3.],
                TOP + 2.,
                2. + 1.7 * (i % 3) as f32,
            );
        }
        for i in 0..4 {
            s.boulder(
                [84, 76, 70],
                Vec2::new(-14. + 9. * i as f32, -14. + 6. * (i % 2) as f32),
                TOP + 2.4,
                1.9,
            );
        }
        return;
    }
    ward(
        s,
        CORAL_STONE,
        &keep,
        [TOP - 2., TOP + 9.],
        &[0, 1, 3, 5, 6, 7, 9, 11, 13, 15, 16, 17, 19, 20],
    );
    for i in [0, 6, 7, 9, 16] {
        garita(s, CORAL_STONE, keep[i], TOP + 9.);
    }
    // Barracks and the chapel round the yard at the top.
    s.block(CORAL_STONE, [-6., -12., 22., 12.], TOP + 8.9, TOP + 14.);
    s.block(CORAL_STONE, [-12., 8., 9., 18.], TOP + 8.9, TOP + 13.);
    for i in 0..4 {
        s.light(
            OAK,
            Vec3::new(-14. + 5.4 * i as f32, TOP + 9., -5.96),
            Vec2::Y,
            [1.8, 3.2],
            false,
        );
        s.light(
            OAK,
            Vec3::new(-7.46, TOP + 9., 1.6 + 4.2 * i as f32),
            Vec2::X,
            [1.6, 2.8],
            false,
        );
    }
    // The ditch on the land side and the bridge that they could pull up.
    s.placed(Vec2::new(17., 8.), turn(land), |s| {
        s.block(tone(ROCK, -40), [7., 0., 8., 46.], TOP - 0.2, TOP + 0.14);
        s.block(OAK, [6., 0., 13., 3.2], TOP + 1.6, TOP + 2.);
        s.light(
            DARK,
            Vec3::new(-0.3, TOP + 2., 0.),
            Vec2::X,
            [3., 4.4],
            false,
        );
        for side in [-1., 1.] {
            s.rod(
                DARK,
                Vec3::new(-0.2, TOP + 7.6, 1.6 * side),
                Vec3::new(10., TOP + 2.1, 1.6 * side),
                0.07,
            );
        }
        s.block(PAVING, [28., 0., 32., 5.], TOP - 0.4, TOP + 0.66);
        if phase == "now" {
            folk(
                s,
                &[(20., 1.), (24., -1.), (25., 0.), (34., 1.)],
                TOP + 0.66,
            );
        }
    });
    flag(s, Vec2::new(34., -12.), TOP + 9., phase == "now");
}

/// San Felipe del Morro at San Juan: six floors of guns from the waves up to the lighthouse. `-z` is the
/// point, and `+z` is the grass where everybody flies kites.
pub(super) fn san_juan(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let outer = line(&[
        (-90., 33.),
        (-75., 47.),
        (-75., 74.),
        (-29., 65.),
        (-26., 41.),
        (0., 45.),
        (5., 46.),
        (29., 50.),
        (24., 76.),
        (62., 101.),
        (68., 67.),
        (87., 57.),
        (98., 46.),
        (88., 45.),
        (79., 32.),
        (65., 4.),
        (73., -12.),
        (55., -29.),
        (55., -84.),
        (53., -87.),
        (54., -97.),
        (48., -100.),
        (37., -100.),
        (26., -97.),
        (23., -93.),
        (24., -86.),
        (18., -84.),
        (17., -65.),
        (5., -55.),
        (-5., -41.),
        (-16., -38.),
        (-26., -35.),
        (-39., -25.),
        (-49., -28.),
        (-53., -9.),
        (-60., 9.),
        (-80., 22.),
    ]);
    // The rock, which is the same shape only bigger and less tidy.
    let rock: Vec<Vec2> = outer
        .iter()
        .enumerate()
        .map(|(i, p)| *p * (1.07 + 0.05 * (i % 3) as f32))
        .collect();
    s.polygon(ROCK, &rock, -3., 3.);
    let wide: Vec<Vec2> = outer
        .iter()
        .enumerate()
        .map(|(i, p)| *p * (1.03 + 0.04 * (i % 2) as f32))
        .collect();
    s.polygon(tone(ROCK, 14), &wide, 2.9, 7.);
    glacis(s, [[-84., 86.], [92., 100.]], 26., 240.);
    if phase == "tower" {
        // The first one was one round tower and a row of guns by the water.
        let low = line(&[
            (-60., 9.),
            (65., 4.),
            (55., -29.),
            (55., -84.),
            (48., -98.),
            (26., -97.),
            (17., -65.),
            (-5., -41.),
            (-49., -28.),
        ]);
        s.polygon(
            TURF,
            &line(&[
                (-88., 32.),
                (-74., 80.),
                (62., 100.),
                (86., 57.),
                (66., 4.),
                (-60., 9.),
            ]),
            0.,
            26.,
        );
        ward(s, CORAL_STONE, &low, [0., 11.], &[2, 3, 4, 5, 6, 7]);
        s.post(
            CORAL_STONE,
            Vec2::new(4., 2.),
            &[(13., 9.), (12., 25.), (12.8, 25.2), (12.8, 26.8)],
            16,
        );
        flag(s, Vec2::new(4., 2.), 26.8, false);
        folk(s, &[(-20., 40.), (-19., 42.), (10., 50.)], 26.);
        return;
    }
    ward(
        s,
        CORAL_STONE,
        &outer,
        [0., 14.],
        &[15, 16, 17, 18, 20, 21, 22, 26, 27, 28, 30, 31, 33, 34, 35],
    );
    let middle = line(&[
        (-86., 34.),
        (-75., 47.),
        (-75., 74.),
        (-29., 65.),
        (-26., 41.),
        (29., 50.),
        (24., 76.),
        (62., 101.),
        (68., 67.),
        (84., 54.),
        (76., 32.),
        (60., 2.),
        (48., -22.),
        (14., -30.),
        (-12., -26.),
        (-44., -14.),
        (-54., 14.),
    ]);
    ward(
        s,
        CORAL_STONE,
        &middle,
        [13., 27.],
        &[10, 11, 12, 13, 14, 15],
    );
    let upper = line(&[
        (-70., 44.),
        (-74., 73.),
        (-30., 64.),
        (-26., 41.),
        (29., 49.),
        (25., 75.),
        (61., 99.),
        (67., 66.),
        (76., 50.),
        (62., 18.),
        (20., 2.),
        (-30., 6.),
        (-54., 26.),
    ]);
    ward(
        s,
        CORAL_STONE,
        &upper,
        [26., 38.],
        &[1, 3, 5, 6, 8, 9, 10, 11],
    );
    for (p, y) in [
        (outer[21], 14.),
        (outer[33], 14.),
        (outer[35], 14.),
        (middle[12], 27.),
        (upper[1], 38.),
        (upper[6], 38.),
        (outer[17], 14.),
    ] {
        garita(s, CORAL_STONE, p, y);
    }
    // The big yard with its rooms round it, and the ramp down.
    for [x, z, l, w] in [
        [-8., 12., 56., 8.],
        [-46., 30., 10., 22.],
        [48., 34., 10., 30.],
    ] {
        s.block(LIME, [x, z, l, w], 37.9, 42.6);
        cornice(s, CORAL_STONE, [x, z, l, w], 42.6);
    }
    for i in 0..8 {
        s.light(
            DARK,
            Vec3::new(-31. + 6.6 * i as f32, 38., 16.05),
            Vec2::Y,
            [3., 3.6],
            false,
        );
    }
    // The ditch, the bridge and the door on the town's side.
    s.light(
        CORAL_STONE,
        Vec3::new(1.5, 26., 46.2),
        Vec2::Y,
        [6., 8.],
        false,
    );
    s.light(OAK, Vec3::new(1.5, 26., 46.4), Vec2::Y, [3.6, 5.6], false);
    s.block(PAVING, [1.5, 68., 5., 46.], 25.4, 26.6);
    match phase {
        "light" => lighthouse(s, false),
        "now" => {
            lighthouse(s, true);
            // Kites.
            for i in 0..6 {
                let p = Vec2::new(-52. + 20. * i as f32, 116. + 9. * (i % 3) as f32);
                let y = 24. - 0.16 * (p.y - 90.);
                s.figure(
                    [[196, 72, 62], [70, 96, 140], [232, 206, 128]][i % 3],
                    p,
                    y,
                    1.4,
                );
                let k = point(p + Vec2::new(5., 4.), y + 13. + 2. * (i % 3) as f32);
                s.rod(LIME, point(p, y + 1.2), k, 0.03);
                let c: Colour = [[232, 80, 64], [246, 206, 72], [84, 158, 214]][i % 3];
                for out in [Vec3::Z, Vec3::NEG_Z] {
                    face(
                        s.m.part(c),
                        &[
                            k - 1.3 * Vec3::Y,
                            k + 0.9 * Vec3::X,
                            k + Vec3::Y,
                            k - 0.9 * Vec3::X,
                        ],
                        out,
                    );
                }
            }
        }
        _ => {}
    }
    flag(s, Vec2::new(-20., 30.), 38., phase == "now");
    folk(
        s,
        &[(1., 74.), (2., 80.), (0., 30.), (12., 26.), (-20., 26.)],
        if phase == "now" { 26.6 } else { 38. },
    );
}

/// The light on top: iron at first, and then, after the Americans shot it, brick with grey tiles.
fn lighthouse(s: &mut Site, brick: bool) {
    let p = Vec2::new(-8., 12.);
    if brick {
        s.block([150, 150, 152], [p.x, p.y, 7.4, 7.4], 42.5, 50.);
        s.merlons(
            [150, 150, 152],
            [p + Vec2::new(-3.6, 3.4), p + Vec2::new(3.6, 3.4)],
            50.,
            2.,
            [1.2, 0.8, 0.6],
        );
        s.merlons(
            [150, 150, 152],
            [p + Vec2::new(-3.6, -3.4), p + Vec2::new(3.6, -3.4)],
            50.,
            2.,
            [1.2, 0.8, 0.6],
        );
        for v in SIDES {
            s.light(PANE, point(p + 3.74 * v, 45.), v, [1.4, 3.], true);
        }
    } else {
        s.post([84, 92, 96], p, &[(2.6, 42.5), (1.7, 50.)], 8);
    }
    s.post(PANE, p, &[(1.5, 50.), (1.5, 52.6)], 8);
    s.dome_on([84, 92, 96], [p.x, p.y], 52.5, 1.7, 1.5);
    s.post(DARK, p, &[(0.1, 53.8), (0., 55.)], 4);
}

/// A slope of grass, from a line at the top down to the flat.
fn glacis(s: &mut Site, [a, b]: [[f32; 2]; 2], high: f32, far: f32) {
    let [p, q] = [Vec3::new(a[0], high, a[1]), Vec3::new(b[0], high, b[1])];
    let [u, v] = [
        Vec3::new(b[0] + 50., 0., far),
        Vec3::new(a[0] - 50., 0., far),
    ];
    let [l, r] = [
        Vec3::new(a[0] - 40., 0., 60.),
        Vec3::new(b[0] + 40., 0., 66.),
    ];
    let inner = [Vec3::new(a[0], high, 40.), Vec3::new(b[0], high, 40.)];
    let part = s.m.part(TURF);
    face(part, &[p, q, u, v], Vec3::Y);
    face(part, &[p, v, l], Vec3::new(-1., 1., 0.));
    face(part, &[q, r, u], Vec3::new(1., 1., 0.));
    face(
        part,
        &[p, l, Vec3::new(a[0], 0., 40.), inner[0]],
        Vec3::NEG_X,
    );
    face(part, &[q, inner[1], Vec3::new(b[0], 0., 40.), r], Vec3::X);
    face(part, &[inner[0], inner[1], q, p], Vec3::Y);
    s.heap(Vec2::new(150., far), 10., |c| {
        if c.y < 46. || c.x < a[0] - 20. || c.x > b[0] + 20. {
            return 0.;
        }
        high * ((far - c.y) / (far - 96.)).clamp(0., 1.)
    });
}

/// A flag on a pole: the cross of Burgundy for Spain, or a plain one of today's.
fn flag(s: &mut Site, p: Vec2, y: f32, now: bool) {
    s.beam(LIME, point(p, y), point(p, y + 11.), 0.13);
    let at = |x: f32, h: f32| Vec3::new(p.x + x, y + h, p.y);
    for (out, d) in [(Vec3::Z, 0.03), (Vec3::NEG_Z, -0.03)] {
        let d = Vec3::Z * d;
        face(
            s.m.part(if now { [70, 110, 176] } else { LIME }),
            &[at(0., 7.4), at(5., 7.4), at(5., 10.8), at(0., 10.8)],
            out,
        );
        let red = s.m.part([196, 54, 48]);
        if now {
            face(
                red,
                &[
                    at(1.6, 7.4) + d,
                    at(5., 7.4) + d,
                    at(5., 8.4) + d,
                    at(1.6, 8.4) + d,
                ],
                out,
            );
            face(
                red,
                &[
                    at(1.6, 9.8) + d,
                    at(5., 9.8) + d,
                    at(5., 10.8) + d,
                    at(1.6, 10.8) + d,
                ],
                out,
            );
        } else {
            face(
                red,
                &[
                    at(0., 7.4) + d,
                    at(0.6, 7.4) + d,
                    at(5., 10.8) + d,
                    at(4.4, 10.8) + d,
                ],
                out,
            );
            face(
                red,
                &[
                    at(4.4, 7.4) + d,
                    at(5., 7.4) + d,
                    at(0.6, 10.8) + d,
                    at(0., 10.8) + d,
                ],
                out,
            );
        }
    }
}

/// San Lorenzo, over the mouth of the Chagres. `-x` looks at the sea and `+x` at the forest.
pub(super) fn san_lorenzo(s: &mut Site) {
    let phase = s.phase.unwrap_or("ruin");
    let ring = line(&[
        (-58., -10.),
        (-50., -26.),
        (-12., -30.),
        (20., -27.),
        (34., -36.),
        (46., -22.),
        (42., 0.),
        (48., 22.),
        (34., 34.),
        (20., 26.),
        (-20., 30.),
        (-52., 20.),
    ]);
    if matches!(phase, "wood" | "burnt") {
        let burnt = phase == "burnt";
        // Two rows of posts with earth between. It worked, until a burning arrow landed on a roof.
        for i in 0..12 {
            let [a, b] = [ring[i], ring[(i + 1) % 12]];
            let n = (a.distance(b) / 1.6) as usize;
            if burnt && i % 4 == 1 {
                continue;
            }
            for k in 0..n {
                let p = a.lerp(b, k as f32 / n as f32);
                let h = if burnt {
                    1. + 1.7 * ((k * 7 + i) % 3) as f32
                } else {
                    5.2
                };
                s.block(
                    if burnt { [62, 54, 50] } else { OAK },
                    [p.x, p.y, 1.3, 1.3],
                    0.,
                    h,
                );
            }
            if !burnt {
                s.strip(
                    [150, 124, 92],
                    [a.lerp(Vec2::ZERO, 0.05), b.lerp(Vec2::ZERO, 0.05)],
                    [0., 3.6],
                    3.,
                );
            }
        }
        for (x, z) in [(-20., -8.), (0., -8.), (20., -8.), (-10., 12.), (12., 12.)] {
            if burnt {
                for a in [-4., 4.] {
                    s.block([62, 54, 50], [x + a, z, 0.4, 0.4], 0., 2.6);
                }
                s.block([78, 72, 66], [x, z, 11., 6.], 0., 0.64);
            } else {
                hut(s, [x, z, 12., 7.], 0., 2.8);
            }
        }
        if !burnt {
            for i in 0..4 {
                gun(
                    s,
                    Vec2::new(-50. + 0.4 * i as f32, -12. + 8. * i as f32),
                    0.6,
                    Vec2::NEG_X,
                );
            }
            flag(s, Vec2::new(-34., 4.), 0., false);
            folk(s, &[(-6., 2.), (4., 3.), (-40., -4.), (26., 2.)], 0.);
        }
        return;
    }
    let ruin = phase == "ruin";
    let c = if ruin { [138, 132, 116] } else { CORAL_STONE };
    // Stone this time: a wall all round, rooms with thick roofs under the gun floor, and a ditch.
    ward(
        s,
        c,
        &line(&[
            (-58., -10.),
            (-50., -26.),
            (-30., -28.),
            (-30., 27.),
            (-52., 20.),
        ]),
        [0., 7.],
        &[4, 0, 1, 3],
    );
    for i in 1..11 {
        let [a, b] = [ring[i], ring[i + 1]];
        s.strip(c, [a, b], [0., 6.2], 2.6);
        if !(ruin && i % 3 == 0) {
            parapet(s, c, &[a, b], 6.2);
        }
    }
    s.block(c, [14., -20., 44., 9.], 0., 5.6);
    for i in 0..7 {
        s.light(
            DARK,
            Vec3::new(-5. + 6.2 * i as f32, 0.2, -15.46),
            Vec2::Y,
            [3.8, 4.2],
            false,
        );
    }
    s.block(c, [24., 10., 14., 14.], 0., if ruin { 6. } else { 10. });
    garita(s, c, Vec2::new(-58., -10.), 7.);
    garita(s, c, Vec2::new(47., 22.), 6.4);
    s.block(tone(ROCK, -30), [57., 0., 9., 62.], 0., 0.64);
    s.block(
        if ruin { PAVING } else { OAK },
        [56., -4., 15., 3.4],
        2.,
        2.4,
    );
    s.arch_bay(c, [44.6, -4., 3., 3.4], 3.4, 1.4, 7.4);
    s.block(c, [44.6, -4., 3., 3.6], 7., 8.);
    s.light(DARK, Vec3::new(45.4, 2.4, -4.), Vec2::X, [3.2, 4.2], false);
    if ruin {
        for i in 0..9 {
            let v = Vec2::from_angle(2.4 * i as f32) * (8. + 2.6 * i as f32);
            s.boulder([96, 134, 74], v + Vec2::new(-4., 6.), 0., 1.2);
        }
        for i in 0..5 {
            s.beam(
                DARK,
                Vec3::new(-16. + 5. * i as f32, 0.8, 18.),
                Vec3::new(-14. + 5. * i as f32, 0.9, 20.6),
                0.24,
            );
        }
        folk(s, &[(-10., 4.), (-9., 5.), (4., -8.), (-40., 4.)], 0.);
    } else {
        s.hipped(TILES, [24., 10., 15.6, 15.6], [9.8, 13.6]);
        flag(s, Vec2::new(-34., 4.), 7., false);
        folk(
            s,
            &[(-10., 4.), (-9., 6.), (4., -8.), (10., 0.), (62., -4.)],
            0.64,
        );
    }
}
