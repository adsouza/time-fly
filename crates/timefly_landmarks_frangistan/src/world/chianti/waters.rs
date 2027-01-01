//! Three places where the water does the work: one for a cardinal, one for boats, one for flour.
use super::*;

const SPRAY: Colour = [206, 222, 226];

/// A jet: up from `at`, `tall` high.
fn jet(s: &mut Site, at: Vec3, tall: f32) {
    let p = Vec2::new(at.x, at.z);
    s.post(
        SPRAY,
        p,
        &[
            (0.1, at.y),
            (0.12 + 0.04 * tall, at.y + 0.7 * tall),
            (0., at.y + tall),
        ],
        6,
    );
}

/// Villa d'Este. A cardinal wanted to be pope, and he wasn't, so he had this instead.
pub(super) fn este(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    // It all goes downhill from the house, at the back, and so does the water, and nobody has to push it.
    let steps = [(-62., 26.), (-44., 20.), (-26., 14.), (-6., 7.), (18., 0.7)];
    for (k, (z, h)) in steps.into_iter().enumerate() {
        let far = steps.get(k + 1).map_or(66., |n| n.0);
        s.block(
            if k == 0 { [196, 182, 152] } else { TURF },
            [0., 0.5 * (z + far), 108., far - z],
            -8.,
            h,
        );
        if k > 0 {
            s.walling(
                TUFA,
                [Vec2::new(-54., z), Vec2::new(54., z)],
                0.8,
                [-8., steps[k - 1].1 + 0.8],
            );
        }
    }
    let house_at = [0., -72., 84., 20.];
    let c: Colour = [226, 208, 172];
    s.block(c, house_at, -8., 45.);
    glaze(
        s,
        Some(WHITE),
        house_at,
        &[28., 34.6, 40.4],
        [1.5, 2.7, 5.6],
    );
    s.hipped(TILE, [0., -72., 85.6, 21.6], [45., 48.6]);
    s.block(WHITE, [0., -60.8, 13., 5.], 26., 40.);
    for (h, tall) in [(26.6, 5.2), (33.6, 5.)] {
        for x in [-4., 0., 4.] {
            s.light(DARK, Vec3::new(x, h, -58.28), Vec2::Y, [2.8, tall], true);
        }
    }
    // Stairs in the middle, that split, and meet, and split, like people deciding.
    for k in 1..steps.len() {
        let (z, lo, hi) = (steps[k].0, steps[k].1, steps[k - 1].1);
        for e in [-1., 1.] {
            let n = s.steps(10, 6, 3);
            for i in 0..n {
                let t = (i as f32 + 1.) / n as f32;
                s.block(
                    WHITE,
                    [
                        e * (3. + 10. * (1. - t)),
                        z + 2.2,
                        10. / n as f32 + 0.3,
                        3.2,
                    ],
                    -8.,
                    lo + (hi - lo) * t,
                );
            }
        }
        s.block(WHITE, [0., z + 2.2, 6., 3.2], -8., hi);
    }
    let on = phase != "empty";
    let blue = if on { POND } else { [96, 104, 72] };
    // A hundred fountains. It's nearly three hundred. They're spitting, very politely, in three rows.
    let (z, lo) = (steps[2].0, steps[2].1);
    este_hundred(s, [z, lo], on);
    // The oval one: a round wall of water with a walk behind it, where you don't get wet, much.
    let p = Vec2::new(-47., -15.);
    let y = steps[2].1;
    s.post(WHITE, p, &[(7.2, 0.), (7.2, y + 0.9)], s.steps(24, 16, 9));
    s.post(blue, p, &[(6.6, 0.), (6.6, y + 0.96)], s.steps(24, 16, 9));
    for i in 0..9 {
        let a = PI + PI * (i as f32 + 0.5) / 9.;
        let v = Vec2::from_angle(a);
        s.placed(p + 9.4 * v, -v.y.atan2(v.x), |s| {
            s.block(TUFA, [0., 0., 1.6, 3.4], 0., y + 5.2);
            s.light(
                DARK,
                Vec3::new(-0.83, y + 0.1, 0.),
                Vec2::NEG_X,
                [2., 3.6],
                true,
            );
        });
    }
    if on {
        s.polygon(
            SPRAY,
            &[(-3., -7.), (3., -7.), (3.4, -5.6), (-3.4, -5.6)].map(|(x, z)| p + Vec2::new(x, z)),
            y + 0.9,
            y + 5.,
        );
    }
    // The organ. It plays by itself. The pope had a look inside for a man. There's only a wheel, and the river.
    let y = steps[3].1;
    let q = Vec2::new(-44., 2.);
    s.block(TUFA, [q.x, q.y, 17., 8.], 0., y + 13.);
    s.gabled(WHITE, [q.x, q.y, 9., 8.4], [y + 13., y + 16.4]);
    for x in [-7., -3., 3., 7.] {
        s.block(WHITE, [q.x + x, q.y + 4.2, 1.1, 0.9], y, y + 12.);
    }
    s.block(WHITE, [q.x, q.y + 4.2, 17.6, 1.2], y + 12., y + 13.);
    s.light(
        DARK,
        Vec3::new(q.x, y + 2., q.y + 4.03),
        Vec2::Y,
        [4.6, 8.],
        true,
    );
    s.post(
        WHITE,
        q + Vec2::Y * 4.6,
        &[(1.9, y + 1.), (1.9, y + 6.), (0., y + 8.2)],
        8,
    );
    for t in along(2.6, 6) {
        s.rod(
            [206, 186, 122],
            Vec3::new(q.x + t, y + 2.4, q.y + 6.5),
            Vec3::new(q.x + t, y + 4.8 - t.abs(), q.y + 6.5),
            0.12,
        );
    }
    // Three square ponds in a line, flat, for calming down after. The carp have been here longer than anybody.
    let y = steps[4].1;
    for x in [-32., 0., 32.] {
        s.block(WHITE, [x, 28., 27., 14.], 0., y + 0.5);
        s.block(blue, [x, 28., 25.6, 12.6], 0., y + 0.56);
    }
    if on {
        este_jets(s, y, steps[3].1);
    }
    for e in [-1., 1.] {
        for f in [0., 1.] {
            let p = [26. * e, 44. + 13. * f, 42., 10.];
            s.block([84, 122, 66], p, 0.4, y + 0.9);
            s.block([186, 166, 128], [p[0], p[1], 39., 7.4], 0.4, y + 0.94);
            for (k, t) in along(36., 6).enumerate() {
                s.block(
                    [[172, 92, 102], [212, 192, 112], [122, 102, 152]][k % 3],
                    [p[0] + t, p[1], 4.4, 5.6],
                    0.4,
                    y + if on { 1.1 } else { 1.0 },
                );
            }
        }
    }
    for i in 0..(if phase == "new" { 0 } else { 16 }) {
        let a = TAU * i as f32 / 16.;
        s.cypress(
            Vec2::new(0., 51.) + 6. * Vec2::from_angle(a) * if i % 2 == 0 { 1. } else { 0.86 },
            y - 0.1,
            15. + 8. * odd(i),
        );
    }
    for i in 0..26 {
        let e = if i % 2 == 0 { 1. } else { -1. };
        let k = 1 + i % 3;
        let p = Vec2::new(e * (16. + 34. * odd(i)), steps[k].0 + 9. + 6. * odd(i + 9));
        if k < 3 || p.x.abs() < 34. {
            s.placed(p, 0., |s| {
                s.post(
                    [96, 78, 60],
                    Vec2::ZERO,
                    &[(0.3, steps[k].1 - 0.4), (0.24, steps[k].1 + 3.4)],
                    5,
                );
                s.boulder(
                    [82, 118, 64],
                    Vec2::ZERO,
                    steps[k].1 + 5.4,
                    2.2 + 1.2 * odd(i + 3),
                );
            });
        }
    }
    folk(
        s,
        &[
            (8., 17. + 3.),
            (9., 21.),
            (-14., 22.),
            (-16., 38.),
            (16., 37.),
            (2., 38.),
        ],
        y,
    );
    folk(s, &[(-20., -20.), (-18., -19.), (24., -20.)], steps[2].1);
}

fn este_hundred(s: &mut Site, [z, lo]: [f32; 2], on: bool) {
    for (dz, h) in [(1., 4.2), (2.2, 2.4), (3.4, 0.9)] {
        for (x, l) in [(-27., 26.), (31., 34.)] {
            s.block(tone(TUFA, -30), [x, z + dz, l, 1.3], -8., lo + h);
            s.block([92, 122, 72], [x, z + dz, l, 0.5], lo, lo + h + 0.12);
            if on {
                for t in along(l - 1., s.steps(20, 12, 5)) {
                    s.rod(
                        SPRAY,
                        Vec3::new(x + t, lo + h - 0.1, z + dz + 0.6),
                        Vec3::new(x + t, lo + (h - 1.5).max(0.1), z + dz + 1.2),
                        0.06,
                    );
                }
            }
        }
    }
}

fn este_jets(s: &mut Site, y: f32, above: f32) {
    for (x, h) in [
        (-33., 9.),
        (-37., 12.),
        (-41., 14.),
        (-45., 14.),
        (-49., 12.),
        (-53., 9.),
    ] {
        jet(s, Vec3::new(x, y + 0.5, 12.6), h);
    }
    for x in [-32., 0., 32.] {
        for (dx, dz) in [(-11., -5.), (11., -5.), (-11., 5.), (11., 5.)] {
            jet(s, Vec3::new(x + dx, y + 0.5, 28. + dz), 2.6);
        }
    }
    s.polygon(
        SPRAY,
        &[(-50., 6.6), (-36., 6.6), (-35., 9.6), (-51., 9.6)].map(Vec2::from),
        y,
        above + 0.4,
    );
}

/// Vernazza: it's the only one of the five with a harbour, so it's where everybody came to be rude to pirates.
pub(super) fn vernazza(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let rock: Colour = [132, 122, 108];
    let sea: Colour = [62, 104, 122];
    // The land's at the back (-z). The harbour's a bite out of the front, and the rock with the castle sticks out beside it.
    let high = |p: Vec2| {
        let p = Vec2::new(-p.x, p.y);
        let slope = 2.2 + (-(p.y + 16.) * 0.75).max(0.);
        let hill = 26.
            * (1. - ((p - Vec2::new(-30., 16.)) / Vec2::new(17., 34.)).length())
                .max(0.)
                .powf(0.5);
        let side = ((p.x.abs() - 24.) * 0.7).max(0.) * ((8. - p.y) / 30.).clamp(0., 1.);
        let shore = if p.y < -12. {
            slope + side
        } else if p.x > 16. {
            slope.min(3.) + side - 0.9 * (p.y - 2.).max(0.)
        } else if p.x < -16. {
            2.2 - 0.8 * (p.y - 10.).max(0.)
        } else {
            2.2 - 0.5 * (p.y + 12.)
        };
        shore.max(hill).max(-6.)
    };
    s.land(
        Vec2::new(66., 60.),
        [s.steps(66, 44, 24), s.steps(60, 40, 22)],
        high,
        |p, _| {
            let h = high(p);
            Some(if h < 1.6 {
                rock
            } else if p.y < -20. && p.x.abs() > 22. {
                // Walls and vines, walls and vines, right up. There's more wall in these hills than in China, they'll tell you.
                mix([150, 142, 106], [96, 128, 66], 0.5 + 0.7 * (0.8 * h).sin())
            } else if h > 6. {
                [156, 142, 112]
            } else {
                [172, 160, 138]
            })
        },
    );
    s.block(sea, [0., 38., 132., 44.], -6., 0.16);
    s.block(sea, [0., 8., 34., 26.], -6., 0.17);
    s.block([176, 164, 144], [0., -16., 32., 12.], -6., 2.5);
    s.walling(
        rock,
        [Vec2::new(-26., 14.), Vec2::new(-2., 30.)],
        5.,
        [-6., 2.6],
    );
    // The church stands with its feet in the water. It's got the tower on its back end, eight-sided, with a hat.
    let c: Colour = [178, 164, 138];
    s.placed(Vec2::new(-26., -2.), 0.5 * PI, |s| {
        s.block(c, [0., 0., 30., 13.], -4., 10.);
        s.ridged([132, 128, 122], [0., 0., 30.6, 13.8], 10., 3.6);
    });
    let bell = Vec2::new(-26., -17.);
    s.post(
        tone(c, 10),
        bell,
        &[
            (3.2, 0.),
            (3.2, 26.),
            (3.5, 26.),
            (3.5, 27.),
            (2.8, 27.),
            (2.8, 31.),
        ],
        8,
    );
    s.post(TILE, bell, &[(2.9, 31.), (2.2, 33.4), (0., 35.4)], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        s.light(DARK, point(bell + 2.98 * v, 21.), v, [1.1, 3.], true);
    }
    for z in [-10., -4., 2., 8.] {
        s.light(DARK, Vec3::new(-19.46, 5., z), Vec2::X, [1.1, 2.6], true);
    }
    // The castle's mostly one round tower, so that somebody could stand on it and say uh-oh.
    let keep = Vec2::new(30., 14.);
    s.post(
        tone(rock, 26),
        keep,
        &[(4.6, 16.), (4., 38.), (4.5, 38.), (4.5, 40.)],
        s.steps(18, 12, 8),
    );
    s.ring(tone(rock, 26), keep, [3.8, 4.5], 40., 41.2);
    for [a, b] in [
        [(38., 24.), (24., 26.)],
        [(24., 26.), (22., 4.)],
        [(38., 24.), (37., 4.)],
    ] {
        s.walling(tone(rock, 20), [a.into(), b.into()], 1., [4., 24.]);
    }
    s.block(tone(rock, 22), [26., 38., 6., 6.], -5., 9.);
    // Pink, yellow, orange, so your husband could tell which one was his from a boat.
    let paint: [Colour; 6] = [
        [222, 142, 112],
        [232, 196, 112],
        [214, 162, 92],
        [226, 176, 152],
        [204, 112, 84],
        [238, 214, 160],
    ];
    let more = if phase == "new" { 12 } else { 26 };
    for i in 0..more {
        let (x, z) = if i < 12 {
            (
                -20. + if i % 2 == 0 { 0. } else { 34. } - 2. * (i % 2) as f32,
                -24. - 6.4 * (i / 2) as f32 + 3.,
            )
        } else {
            (
                -30. + 9.4 * ((i - 12) % 7) as f32,
                -24. - 11. * ((i - 12) / 7) as f32,
            )
        };
        if i >= 12 && x.abs() < 8. {
            continue;
        }
        let lo = high(Vec2::new(x, z + 4.)).max(2.);
        let hi = lo + 9. + 5. * odd(i);
        let k = if phase == "new" { TUFA } else { paint[i % 6] };
        let plan = [x, z, 8.2, 6.6];
        s.block(k, plan, -2., hi);
        for (r, v) in [
            (0, Vec2::Y),
            (1, if x < 0. { Vec2::X } else { Vec2::NEG_X }),
        ] {
            for h in 0..3 {
                for t in [-2., 2.] {
                    let q = Vec2::new(x, z) + v * Vec2::new(4.12, 3.32) + t * v.perp();
                    s.square_pane(
                        if (i + h) % 2 == 0 {
                            [72, 112, 82]
                        } else {
                            DARK
                        },
                        point(q, lo + 2.6 + 3.2 * h as f32 - 0.1 * r as f32),
                        v,
                        [0.9, 1.6],
                    );
                }
            }
        }
        s.ridged([142, 136, 128], [x, z, 8.7, 7.2], hi, 1.4);
    }
    let y = 2.52;
    match phase {
        "mud" => {
            vernazza_mud(s);
        }
        _ => {
            folk(
                s,
                &[
                    (6., -14.),
                    (4., -13.),
                    (-4., -15.),
                    (-6., -14.),
                    (-10., -12.),
                    (10., -17.),
                ],
                y,
            );
            for (i, (x, z)) in [
                (9., 2.),
                (3., 4.),
                (-4., 3.),
                (-9., 7.),
                (6., 10.),
                (-3., 12.),
            ]
            .into_iter()
            .enumerate()
            {
                s.placed(Vec2::new(x, z), 0.4 + 0.3 * i as f32, |s| {
                    s.polygon(
                        [[62, 102, 152], [226, 222, 212], [186, 72, 62]][i % 3],
                        &[
                            (-2.6, -0.7),
                            (1.4, -0.8),
                            (2.8, 0.),
                            (1.4, 0.8),
                            (-2.6, 0.7),
                        ]
                        .map(Vec2::from),
                        0.,
                        0.75,
                    );
                    s.polygon(
                        OAK,
                        &[
                            (-2.3, -0.5),
                            (1.2, -0.6),
                            (2.2, 0.),
                            (1.2, 0.6),
                            (-2.3, 0.5),
                        ]
                        .map(Vec2::from),
                        0.2,
                        0.79,
                    );
                });
            }
            if phase != "new" {
                for (i, x) in [-10., -6., 8., 12.].into_iter().enumerate() {
                    s.rod(
                        WHITE,
                        Vec3::new(x, y, -19.),
                        Vec3::new(x, y + 2.4, -19.),
                        0.05,
                    );
                    s.post(
                        [[232, 196, 82], [206, 82, 72]][i % 2],
                        Vec2::new(x, -19.),
                        &[(1.6, y + 2.2), (0., y + 2.9)],
                        8,
                    );
                }
            }
        }
    }
}

fn vernazza_mud(s: &mut Site) {
    // It rained for one afternoon. The hill came down the street and it stopped at upstairs.
    s.polygon(
        [124, 98, 72],
        &[
            (-14., -52.),
            (10., -52.),
            (11., -20.),
            (15., -9.),
            (-15., -9.),
            (-14., -20.),
        ]
        .map(Vec2::from),
        -2.,
        5.6,
    );
    for i in 0..14 {
        let p = Vec2::new(-11. + 22. * odd(i), -40. + 32. * odd(i + 20));
        if i % 3 == 0 {
            s.beam(
                OAK,
                point(p, 5.4),
                point(p + 3. * Vec2::from_angle(i as f32), 6.6),
                0.18,
            );
        } else {
            s.boulder([112, 92, 72], p, 5.6, 0.5 + 0.6 * odd(i));
        }
    }
    folk(
        s,
        &[(4., -12.), (-2., -13.), (-6., -11.), (0., -18.), (7., -16.)],
        5.62,
    );
}

/// The little mill on the rock at Refrontolo. They cut the rock to fit the house, or it's the other way about.
pub(super) fn croda(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let rock: Colour = [142, 134, 118];
    let y = 0.7;
    s.block([112, 136, 78], [0., 8., 60., 44.], 0., y - 0.04);
    // A cliff at the back, a stream that comes over it sideways, and a pool it's dug for itself.
    for (i, [x, z, l, w, h]) in [
        [-16., -18., 30., 12., 12.],
        [16., -19., 30., 10., 11.],
        [-9., -10., 16., 9., 5.4],
        [20., -11., 20., 8., 4.6],
        [-24., -9., 12., 9., 7.],
    ]
    .into_iter()
    .enumerate()
    {
        let n = 9;
        let ring: Vec<Vec2> = (0..n)
            .map(|k| {
                Vec2::new(x, z)
                    + Vec2::from_angle(TAU * k as f32 / n as f32 + 0.3)
                        * Vec2::new(0.5 * l, 0.5 * w)
                        * (0.9 + 0.2 * odd(k + 9 * i))
            })
            .collect();
        s.polygon(tone(rock, 6 * i as i32 - 12), &ring, 0., h);
        s.polygon(
            [104, 132, 74],
            &ring
                .iter()
                .map(|p| (*p - Vec2::new(x, z)) * 0.9 + Vec2::new(x, z))
                .collect::<Vec<_>>(),
            h - 0.2,
            h + 0.25,
        );
    }
    let water: Colour = [122, 152, 146];
    s.polygon(
        rock,
        &[(3., 0.), (15., -4.), (19., 3.), (14., 9.), (4., 8.)].map(Vec2::from),
        0.,
        y + 0.1,
    );
    s.polygon(
        water,
        &[(4.4, 0.6), (14.4, -3.), (17.4, 3.), (13.4, 7.6), (5., 7.)].map(Vec2::from),
        0.,
        y + 0.18,
    );
    s.girder(
        water,
        3.4,
        Vec3::new(12., y + 0.1, 7.),
        Vec3::new(18., y + 0.1, 29.),
        [0.4, 0.4],
    );
    for (x, w, lo, hi, z) in [(9.4, 3.4, 4.8, 11.2, -13.6), (10.4, 4.6, y, 5., -6.4)] {
        s.block(SPRAY, [x, z, w, 0.7], lo, hi);
        s.block(
            tone(SPRAY, -16),
            [x + 0.5 * w, z - 0.2, 1., 0.7],
            lo,
            hi - 0.6,
        );
    }
    s.block(water, [9.8, -10., 4., 7.4], 4.6, 5.1);
    // The house. It started as one room. It's got a kitchen on top now, and it still smells of bread.
    let c: Colour = [206, 190, 160];
    let main = [-6., -1., 12., 8.];
    let old = phase == "new";
    house(
        s,
        c,
        main,
        if old { 4.6 } else { 9.4 },
        2.2,
        if old { &[1.6] } else { &[1.6, 4.6, 7.] },
    );
    if !old {
        house(s, tone(c, -10), [-15., 0.4, 7., 7.], 6.4, 1.8, &[1.6, 4.]);
        s.block(OAK, [-6., 3.6, 11., 1.3], 5.9, 6.1);
        for t in along(11., 9) {
            s.rod(
                OAK,
                Vec3::new(-6. + t, 6., 4.2),
                Vec3::new(-6. + t, 7., 4.2),
                0.05,
            );
        }
        s.block(tone(c, -16), [-9., -2.4, 1.1, 1.1], 9., 13.2);
    }
    let broken = phase == "shut";
    if !broken {
        // The wheel. The water does one side and the other side comes round by itself.
        let (x, r) = (1.3, 2.9);
        let hub = Vec3::new(x, r + 0.7, 0.6);
        let n = s.steps(20, 14, 9);
        let rim = |k: usize, r: f32| {
            let a = TAU * k as f32 / n as f32;
            hub + Vec3::new(0., r * a.sin(), r * a.cos())
        };
        for k in 0..n {
            for dx in [-0.45, 0.45] {
                s.beam(
                    [104, 78, 56],
                    rim(k, r) + dx * Vec3::X,
                    rim(k + 1, r) + dx * Vec3::X,
                    0.12,
                );
                if k % 3 == 0 {
                    s.beam(
                        [104, 78, 56],
                        hub + dx * Vec3::X,
                        rim(k, r) + dx * Vec3::X,
                        0.09,
                    );
                }
            }
            s.beam(
                [124, 94, 66],
                rim(k, r - 0.4) - 0.45 * Vec3::X,
                rim(k, r - 0.4) + 0.45 * Vec3::X,
                0.13,
            );
        }
        s.beam(DARK, hub - 1.5 * Vec3::X, hub + 0.8 * Vec3::X, 0.18);
        s.block([112, 86, 62], [1.3, -5.6, 0.9, 7.8], 6.4, 6.7);
        s.block(water, [1.3, -5.6, 0.6, 7.8], 6.6, 6.76);
        for z in [-7.6, -3.] {
            s.rod(OAK, Vec3::new(1.3, 0.4, z), Vec3::new(1.3, 6.4, z), 0.12);
        }
        s.block(SPRAY, [1.3, -1.8, 0.6, 0.3], 5.2, 6.6);
    } else {
        s.beam(
            [104, 78, 56],
            Vec3::new(1., 0.6, -1.),
            Vec3::new(2.2, 3.4, 1.6),
            0.14,
        );
        s.beam(
            [104, 78, 56],
            Vec3::new(2.6, 0.6, 2.),
            Vec3::new(1., 2.2, -0.6),
            0.14,
        );
    }
    let crowd: &[(f32, f32)] = if broken {
        &[(-2., 14.)]
    } else {
        &[(-4., 7.), (-3., 8.4), (6., 11.), (-12., 9.), (-13., 10.)]
    };
    folk(s, crowd, y);
    for i in 0..18 {
        let p = Vec2::new(-28. + 56. * odd(i), 12. + 17. * odd(i + 31));
        if (p.x - 15.).abs() > 6. && p.x.abs() > 9. {
            tree(s, p, 6. + 4. * odd(i + 2), i);
        }
    }
}
