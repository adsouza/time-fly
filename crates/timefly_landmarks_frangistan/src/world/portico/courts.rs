//! Two castles in puddles, a house with four fronts and no back, and a palace for looking at deer from.
use super::*;

/// A square tower of a castle: `half` across, bulging at `hi`, with a smaller one on its head if `lid`.
fn keep(s: &mut Site, c: Colour, p: Vec2, half: f32, hi: f32, lid: bool) {
    s.block(c, [p.x, p.y, 2. * half, 2. * half], -4., hi);
    s.block(
        tone(c, 10),
        [p.x, p.y, 2. * half + 2.2, 2. * half + 2.2],
        hi,
        hi + 3.4,
    );
    for v in SIDES {
        let w = half * v.perp();
        teeth(
            s,
            tone(c, -14),
            [p + (half + 0.6) * v - w, p + (half + 0.6) * v + w],
            hi - 0.9,
        );
        for y in [hi - 6., hi - 13.] {
            for t in along(1.7 * half, 2) {
                s.light(
                    DARK,
                    point(p + (half + 0.02) * v + t * v.perp(), y),
                    v,
                    [1.2, 2.4],
                    true,
                );
            }
        }
    }
    if lid {
        s.block(c, [p.x, p.y, 1.3 * half, 1.3 * half], hi + 3.4, hi + 8.6);
        for v in SIDES {
            s.light(
                DARK,
                point(p + 0.67 * half * v, hi + 4.6),
                v,
                [1.6, 2.8],
                true,
            );
        }
        s.ridged(TILE, [p.x, p.y, 1.5 * half, 1.5 * half], hi + 8.6, 2.6);
    } else {
        for v in SIDES {
            let q = p + (half + 0.8) * v;
            s.merlons(
                c,
                [q - half * v.perp(), q + half * v.perp()],
                hi + 3.4,
                2.2,
                [1.3, 1.5, 0.6],
            );
        }
    }
}

/// The Este's castle at Ferrara. There'd been a riot about tax, and they'd found out who they were living next to.
pub(super) fn estense(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let old = phase == "new";
    let (l, w) = (52., 46.);
    // It's got a real moat, with real fish, in the middle of a town, next to the buses.
    for (plan, lo) in [
        ([0., 48., 120., 22.], 0.),
        ([0., -48., 120., 22.], 0.),
        ([-51., 0., 18., 76.], 0.),
        ([51., 0., 18., 76.], 0.),
    ] {
        s.block(FLAGS, plan, lo, 1.24);
    }
    s.block(POND, [0., 0., 84., 74.], -3., 0.58);
    for [a, b] in [
        [(-42., 37.), (42., 37.)],
        [(-42., -37.), (42., -37.)],
        [(-42., -37.), (-42., 37.)],
        [(42., -37.), (42., 37.)],
    ] {
        s.walling(tone(BRICK, -10), [a.into(), b.into()], 0.9, [-3., 2.]);
    }
    let hi = 17.;
    for (plan, long) in [
        ([0., 0.5 * w - 5., l, 10.], true),
        ([0., 5. - 0.5 * w, l, 10.], true),
        ([0.5 * l - 5., 0., 10., w], false),
        ([5. - 0.5 * l, 0., 10., w], false),
    ] {
        let [x, z, a, b] = plan;
        s.block(BRICK, plan, -3., hi);
        glaze(s, Some(WHITE), plan, &[3., 9.6], [1.3, 2.4, 5.]);
        s.placed(Vec2::new(x, z), if long { 0. } else { 0.5 * PI }, |s| {
            s.ridged(TILE, [0., 0., a.max(b) - 12., 9.], hi, 2.4)
        });
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            keep(
                s,
                BRICK,
                Vec2::new(0.5 * l * x, 0.5 * w * z),
                6.4,
                if x > 0. && z < 0. { 27. } else { 24. },
                !old,
            );
        }
    }
    if !old {
        // White balconies, all round the top, after the fire. It had stopped needing to look cross.
        for e in [-1., 1.] {
            s.block(
                WHITE,
                [0., e * (0.5 * w + 0.9), 38., 2.],
                hi - 0.5,
                hi + 0.1,
            );
            for t in along(38., 13) {
                s.block(WHITE, [t, e * (0.5 * w + 1.7), 0.4, 0.3], hi, hi + 1.1);
            }
            s.block(
                WHITE,
                [0., e * (0.5 * w + 1.7), 38., 0.4],
                hi + 1.,
                hi + 1.2,
            );
        }
    }
    // The way in: a small fort in the water that you have to go through first, and then a bridge that goes up.
    for e in [-1., 1.] {
        s.block(BRICK, [0., 32.5 * e, 11., 7.], -3., 8.);
        s.light(
            DARK,
            Vec3::new(0., 1.3, 36.02 * e),
            Vec2::Y * e,
            [3.4, 4.6],
            true,
        );
        s.ridged(TILE, [0., 32.5 * e, 11.6, 7.8], 8., 1.8);
        s.block(OAK, [0., 26. * e, 4., 7.], 1.25, 1.5);
        s.block(OAK, [0., 38. * e, 4., 5.], 1.2, 1.5);
        for x in [-1.8, 1.8] {
            s.rod(
                DARK,
                Vec3::new(x, 1.5, 28. * e),
                Vec3::new(x, 6., 23.2 * e),
                0.05,
            );
        }
    }
    if phase == "boats" {
        for (i, (x, z)) in [(-30., 32.), (-20., 33.), (22., 31.), (33., 12.), (34., -4.)]
            .into_iter()
            .enumerate()
        {
            s.placed(Vec2::new(x, z), if i > 2 { 0.5 * PI } else { 0. }, |s| {
                s.polygon(
                    tone(OAK, 10),
                    &[
                        (-3.4, 0.),
                        (-2.4, 0.7),
                        (2.4, 0.7),
                        (3.4, 0.),
                        (2.4, -0.7),
                        (-2.4, -0.7),
                    ]
                    .map(Vec2::from),
                    0.4,
                    1.1,
                );
                folk(s, &[(-1.4, 0.), (0.6, 0.)], 0.7);
            });
        }
    }
    folk(
        s,
        &[
            (-8., 46.),
            (-6., 47.),
            (12., 45.),
            (14., 46.),
            (30., 48.),
            (-34., 44.),
            (-50., 10.),
        ],
        1.25,
    );
}

/// Mantua's castle by the lake. There's a room in it where the people in the ceiling look at you.
pub(super) fn mantua(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = tone(BRICK, 6);
    s.block([186, 172, 148], [0., 0., 116., 92.], -0.4, 0.62);
    // Like the other one, only squarer, and not so sure of itself.
    s.block(POND, [14., 0., 64., 62.], 0.2, 0.9);
    let at = Vec2::new(14., 0.);
    let (half, hi) = (18.6, 21.);
    s.block(c, [at.x, at.y, 2. * half, 2. * half], 0., hi);
    glaze(
        s,
        Some(WHITE),
        [at.x, at.y, 2. * half, 2. * half],
        &[5., 11.4],
        [1.4, 2.4, 6.],
    );
    s.block(
        TILE,
        [at.x, at.y, 2. * half - 5., 2. * half - 5.],
        hi,
        hi + 1.,
    );
    for v in SIDES {
        let q = at + (half + 0.2) * v;
        s.merlons(
            c,
            [q - half * v.perp(), q + half * v.perp()],
            hi,
            2.4,
            [1.4, 1.7, 0.6],
        );
    }
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            keep(
                s,
                c,
                at + half * Vec2::new(x, z),
                5.2,
                27.,
                x < 0. && z > 0.,
            );
        }
    }
    s.block(c, [14., 24.5, 5., 12.], -0.4, 4.);
    s.block(c, [14., 30., 8., 6.], 0., 10.);
    s.light(DARK, Vec3::new(14., 0.7, 33.02), Vec2::Y, [3., 4.8], true);
    if phase != "new" {
        // The rest of the palace is this, five hundred rooms of it, going round corners. Somebody's still in there.
        for (i, plan) in [
            [-34., 26., 40., 14.],
            [-48., -2., 12., 42.],
            [-30., -30., 38., 13.],
            [-20., -4., 9., 40.],
        ]
        .into_iter()
        .enumerate()
        {
            house(
                s,
                tone([216, 196, 160], -6 * i as i32),
                plan,
                13. + 2. * (i % 2) as f32,
                3.,
                &[1.6, 7.],
            );
        }
        s.block(TURF, [-34., -2., 17., 38.], 0.4, 0.66);
        for (x, z) in [(-39., -12.), (-29., -12.), (-39., 8.), (-29., 8.)] {
            tree(s, Vec2::new(x, z), 6., x as usize % 3);
        }
        // The chapel had got a tower with a round thing on top, so you could tell it from the soldiers'.
        let p = Vec2::new(-14., -36.);
        s.block(c, [p.x, p.y, 7., 7.], 0., 28.);
        s.post(WHITE, p, &[(3.2, 28.), (3.2, 34.)], 10);
        s.post(LEAD, p, &[(3.6, 34.), (2.4, 36.4), (0., 38.)], 10);
    }
    if phase == "hippo" {
        // It was stuffed. The man on its back was as well.
        let y = 0.64;
        s.boulder([112, 98, 94], Vec2::new(-34., 6.), y + 0.9, 1.1);
        s.boulder([112, 98, 94], Vec2::new(-35.4, 6.), y + 0.9, 1.);
        s.boulder([122, 104, 100], Vec2::new(-37., 6.), y + 1.2, 0.7);
        for (x, z) in [(-33.6, 5.5), (-33.6, 6.5), (-35.8, 5.5), (-35.8, 6.5)] {
            s.block([102, 90, 86], [x, z, 0.36, 0.36], 0.4, y + 0.7);
        }
        if s.near() {
            s.figure([142, 112, 82], Vec2::new(-34.6, 6.), y + 1.4, 1.3);
        }
    }
    folk(
        s,
        &[
            (-6., 40.),
            (-4., 41.),
            (20., 38.),
            (30., 40.),
            (44., 30.),
            (-34., -8.),
            (-31., -5.),
        ],
        0.67,
    );
}

/// La Rotonda, by Vicenza: a house with four front doors, so it doesn't matter which way you turn up.
pub(super) fn rotonda(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [232, 222, 198];
    let half = 11.6;
    let floor = 3.6;
    s.block([186, 176, 152], [0., 0., 76., 76.], 0., 0.63);
    for e in [-1., 1.] {
        for f in [-1., 1.] {
            s.block(TURF, [22. * e, 22. * f, 26., 26.], 0.4, 0.7);
        }
    }
    s.block(c, [0., 0., 2. * half, 2. * half], 0., 14.6);
    for y in [floor - 0.2, 10.6, 14.2] {
        s.block(
            tone(c, 10),
            [0., 0., 2. * half + 0.7, 2. * half + 0.7],
            y,
            y + 0.45,
        );
    }
    s.hipped(TILE, [0., 0., 2. * half + 1., 2. * half + 1.], [14.6, 18.2]);
    let building = phase == "building";
    for (i, v) in SIDES.into_iter().enumerate() {
        for t in [-8.4, 8.4] {
            for (y, h) in [(1., 1.3), (5., 3.2), (11.6, 1.5)] {
                s.light(
                    PANE,
                    point((half + 0.03) * v + t * v.perp(), y),
                    v,
                    [1.4, h],
                    false,
                );
            }
        }
        if building && i > 1 {
            continue;
        }
        s.placed(half * v, -v.y.atan2(v.x), |s| {
            // The same again: six posts, a pointed hat, three people standing on it, and a lot of stairs.
            s.block(c, [2.2, 0., 4.6, 13.], 0., floor);
            for t in along(12., 6) {
                s.post(
                    tone(c, 12),
                    Vec2::new(4., t),
                    &[(0.5, floor), (0.4, floor + 0.4), (0.36, 10.2), (0.52, 10.7)],
                    s.steps(12, 9, 6),
                );
            }
            s.block(tone(c, 8), [2.2, 0., 4.8, 13.2], 10.7, 11.8);
            s.placed(Vec2::new(2.4, 0.), 0.5 * PI, |s| {
                s.gabled(c, [0., 0., 13.4, 5.2], [11.8, 14.9])
            });
            let n = s.steps(14, 9, 4);
            for k in 0..n {
                let t = (k as f32 + 1.) / n as f32;
                s.block(
                    tone(c, -8),
                    [
                        4.5 + 4.4 * (1. - 0.5 * t) - 2.2 + 2.2 * (1. - t),
                        0.,
                        4.4 + 4.4 * (1. - t),
                        7.6,
                    ],
                    0.,
                    0.64 + (floor - 0.64) * t,
                );
            }
            for z in [-4.3, 4.3] {
                s.block(c, [8., z, 8., 1.], 0., floor);
                s.post(
                    tone(c, 6),
                    Vec2::new(11.4, z),
                    &[(0.34, floor), (0.3, floor + 1.5), (0., floor + 2.1)],
                    7,
                );
            }
            s.light(DARK, Vec3::new(0.05, floor, 0.), Vec2::X, [1.8, 4.2], false);
            for (z, y) in [(0., 14.8), (-6., 12.), (6., 12.)] {
                s.post(
                    tone(c, 6),
                    Vec2::new(4.6, z),
                    &[(0.34, y), (0.28, y + 1.5), (0., y + 2.)],
                    7,
                );
            }
        });
    }
    let n = s.steps(30, 20, 12);
    if building {
        s.post(c, Vec2::ZERO, &[(6., 14.), (6., 17.)], n);
        for i in 0..8 {
            let v = 7.4 * Vec2::from_angle(TAU * i as f32 / 8.);
            s.rod(OAK, point(v, 15.), point(v, 22.), 0.1);
        }
        s.ring(OAK, Vec2::ZERO, [6.6, 8.], 20.4, 20.6);
        folk(s, &[(-22., 6.), (-20., 7.), (-18., 14.), (6., 22.)], 0.72);
    } else {
        // The architect drew a tall round one. Then he died, and another one said, what about not.
        s.post(
            TILE,
            Vec2::ZERO,
            &[
                (7.6, 16.6),
                (7.4, 18.4),
                (6.6, 18.4),
                (6.4, 19.6),
                (5.4, 19.6),
                (5., 20.7),
                (3.6, 20.7),
                (3., 21.5),
                (1.3, 21.5),
            ],
            n,
        );
        s.post(
            WHITE,
            Vec2::ZERO,
            &[(1.2, 21.4), (1.2, 22.8), (1.5, 22.8), (0., 24.)],
            10,
        );
        folk(
            s,
            &[
                (16., 1.),
                (18., -1.),
                (-26., 0.),
                (-28., 1.),
                (0., 30.),
                (1.6, 31.),
            ],
            0.72,
        );
    }
    for i in 0..10 {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 10.) * (35. + 2. * odd(i));
        s.cypress(v, 0.6, 9. + 4. * odd(i + 6));
    }
}

/// Stupinigi: where the king of Savoy went to get away from his palace. It's got a hundred and thirty-seven rooms.
pub(super) fn stupinigi(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [228, 204, 164];
    let pale: Colour = [238, 230, 212];
    s.block([204, 190, 158], [0., 26., 190., 128.], 0., 0.62);
    // An oval in the middle, and four arms coming out of it cornerwise, like something that's just seen you.
    let n = s.steps(36, 24, 14);
    let oval = |a: f32, b: f32| -> Vec<Vec2> {
        (0..n)
            .map(|i| Vec2::from_angle(TAU * i as f32 / n as f32) * Vec2::new(a, b))
            .collect()
    };
    s.polygon(c, &oval(17., 13.4), 0., 17.);
    s.polygon(pale, &oval(17.7, 14.1), 16.2, 17.2);
    s.polygon(COPPER, &oval(16., 12.4), 17., 20.);
    s.polygon(COPPER, &oval(12.4, 9.6), 20., 23.);
    s.polygon(COPPER, &oval(7.6, 6.), 23., 26.);
    s.polygon(pale, &oval(2.6, 2.6), 26., 27.4);
    for i in 0..12 {
        let a = TAU * (i as f32 + 0.5) / 12.;
        let v = Vec2::from_angle(a);
        let out = (v / Vec2::new(17., 13.4)).normalize();
        let p = v * Vec2::new(17., 13.4) + 0.1 * out;
        s.light(PANE, point(p, 0.7), out, [2.2, 5.2], true);
        s.light(PANE, point(p, 8.8), out, [2.2, 5.4], true);
    }
    // The stag. He's bronze, and he's up there because it's the one place nobody'd shoot.
    let (y, gold): (f32, Colour) = (27.4, [104, 122, 98]);
    s.block(gold, [0., 0., 2.4, 0.9], y + 1.5, y + 2.6);
    for (x, z) in [(-0.9, -0.3), (0.9, -0.3), (-0.9, 0.3), (0.9, 0.3)] {
        s.beam(
            gold,
            Vec3::new(x, y + 1.6, z),
            Vec3::new(x, y - 0.1, z),
            0.13,
        );
    }
    s.beam(
        gold,
        Vec3::new(1., y + 2.4, 0.),
        Vec3::new(1.7, y + 3.7, 0.),
        0.3,
    );
    s.boulder(gold, Vec2::new(1.9, 0.), y + 3.7, 0.36);
    for z in [-1., 1.] {
        s.beam(
            gold,
            Vec3::new(1.7, y + 4., 0.1 * z),
            Vec3::new(1.3, y + 5.6, 0.9 * z),
            0.09,
        );
        s.beam(
            gold,
            Vec3::new(1.5, y + 4.8, 0.5 * z),
            Vec3::new(2.1, y + 5.5, 0.8 * z),
            0.07,
        );
    }
    let whole = phase != "new";
    for a in [0.62, PI - 0.62, PI + 0.62, TAU - 0.62] {
        let v = Vec2::from_angle(a);
        s.placed(29. * v, -v.y.atan2(v.x), |s| {
            s.block(c, [0., 0., 34., 12.], 0., 10.4);
            glaze(
                s,
                Some(pale),
                [0., 0., 34., 12.],
                &[0.9, 6.6],
                [1.6, 2.8, 4.2],
            );
            s.block(pale, [0., 0., 34.6, 12.6], 9.8, 10.5);
            s.ridged(SLATEY, [0., 0., 34.6, 12.6], 10.4, 4.);
        });
    }
    if whole {
        // Then it goes on, all round the yard, for the horses, and the dogs, and the people who did the horses and the dogs.
        for e in [-1., 1.] {
            for plan in [
                [56. * e, 38., 10., 44.],
                [70. * e, 62., 38., 10.],
                [40. * e, 76., 10., 30.],
                [28. * e, 88., 34., 9.],
            ] {
                s.block(c, plan, 0., 8.);
                glaze(s, Some(pale), plan, &[0.9, 5.], [1.5, 2.2, 4.4]);
                let [x, z, l, w] = plan;
                s.placed(Vec2::new(x, z), if l > w { 0. } else { 0.5 * PI }, |s| {
                    s.ridged(TILE, [0., 0., l.max(w) + 0.5, l.min(w) + 0.8], 8., 3.)
                });
            }
        }
    }
    let y = 0.64;
    match phase {
        "elephant" => {
            // He was a present from Egypt. He danced, and he liked wine.
            let grey: Colour = [128, 122, 120];
            s.ring(pale, Vec2::new(0., 44.), [8., 9.], 0., 1.5);
            s.post(POND, Vec2::new(0., 44.), &[(8., 0.), (8., 1.)], n);
            let at = Vec2::new(17., 42.);
            s.boulder(grey, at, y + 2., 1.5);
            s.boulder(grey, at - Vec2::X * 1.3, y + 2., 1.4);
            s.boulder(grey, at + Vec2::X * 1.9, y + 2.9, 0.95);
            for (x, z) in [(-1.7, -0.7), (0.7, -0.7), (-1.7, 0.7), (0.7, 0.7)] {
                s.beam(
                    grey,
                    point(at + Vec2::new(x, z), y + 1.9),
                    point(at + Vec2::new(x, z), y - 0.1),
                    0.38,
                );
            }
            for w in [[(2.7, 2.9), (3.3, 1.9)], [(3.3, 1.9), (3.2, 0.9)]] {
                s.beam(
                    grey,
                    point(at + Vec2::X * w[0].0, y + w[0].1),
                    point(at + Vec2::X * w[1].0, y + w[1].1),
                    0.2,
                );
            }
            for z in [-1., 1.] {
                s.block(
                    tone(grey, 12),
                    [at.x + 1.6, at.y + z, 0.9, 0.12],
                    y + 2.3,
                    y + 3.6,
                );
                s.rod(
                    WHITE,
                    point(at + Vec2::new(2.6, 0.4 * z), y + 2.5),
                    point(at + Vec2::new(3.5, 0.5 * z), y + 2.2),
                    0.07,
                );
            }
            folk(
                s,
                &[
                    (21.6, 42.6),
                    (20.8, 40.4),
                    (12., 50.),
                    (10., 51.),
                    (8., 34.),
                    (-12., 40.),
                ],
                y,
            );
        }
        _ => folk(
            s,
            &[
                (4., 24.),
                (6., 25.),
                (-8., 34.),
                (-10., 35.),
                (14., 46.),
                (0., 60.),
            ],
            y,
        ),
    }
    for i in 0..18 {
        let e = if i % 2 == 0 { 1. } else { -1. };
        tree(
            s,
            Vec2::new(e * (10. + 4.6 * i as f32), -34. + 2. * odd(i)),
            9. + 4. * odd(i + 4),
            i,
        );
    }
}

const SLATEY: Colour = [112, 116, 122];
