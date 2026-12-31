//! Mammoth Cave's own front door, in the woods. It breathes out all summer. `+x` is the way in.
use super::*;

const LIMESTONE: Colour = [186, 180, 164];
const WOOD: Colour = [150, 116, 82];
const RIVERBANK: Colour = [104, 134, 76];

pub(super) fn entrance(s: &mut Site) {
    let phase = s.phase.unwrap_or("tours");
    s.polygon(RIVERBANK, &shore([60., 52.], 5), 0., LOW);
    Hill {
        half: [40., 42.],
        high: 11.,
        gap: [13., 16.],
        grass: RIVERBANK,
        rock: LIMESTONE,
    }
    .build(s);
    mouth(s);
    for i in 0..s.steps(46, 26, 10) {
        let v = Vec2::from_angle(TAU * odd(i + 100));
        let k = 24. + 26. * odd(i + 200);
        let p = k * v;
        if p.x > 6. && p.y.abs() < 11. {
            continue;
        }
        let foot = 11. * (1. - ((k - 14.) / 27.).clamp(0., 1.)) * (1. - 0.62 * v.x.max(0.).powi(3));
        s.tree(p, foot * 0.8, 9. + 7. * odd(i + 300));
    }
    // Down the front, on steps made of whatever there was.
    let n = 12;
    for i in 0..n {
        let t = i as f32 / n as f32;
        s.block(
            tone(LIMESTONE, -10),
            [30. - 26. * t, 0., 26. / n as f32 + 0.3, 3.4],
            0.1,
            LOW + 0.2 + 3.8 * (PI * (0.1 + 0.8 * t)).sin(),
        );
    }
    match phase {
        "torches" => {
            // They'd reeds to see by, and no shoes, and they went for miles.
            folk(s, &[(33., 1.), (35., -1.), (37., 0.4)], LOW);
            for (x, z) in [(33.4, 1.4), (35.4, -0.6)] {
                s.rod(OAK, Vec3::new(x, 1.6, z), Vec3::new(x + 0.2, 2.6, z), 0.04);
                s.post(
                    [250, 170, 70],
                    Vec2::new(x + 0.2, z),
                    &[(0.16, 2.5), (0., 3.1)],
                    5,
                );
            }
        }
        "saltpetre" => works(s),
        "bishop" => {
            // The guide's in front, with the lamp. Everybody else is in the wrong shoes.
            folk(
                s,
                &[
                    (31., 0.),
                    (34., 0.8),
                    (35.6, -0.7),
                    (37., 0.6),
                    (38.4, -0.4),
                ],
                LOW,
            );
            s.boulder([250, 214, 120], Vec2::new(30.4, 0.5), 1.7, 0.2);
            inn(s);
        }
        _ => {
            for q in [-2., 2.] {
                for w in [(30., 1.6), (17., 5.), (6., 2.6)].windows(2) {
                    let [a, b] = [w[0], w[1]].map(|(x, y)| Vec3::new(x, y + 1.2, q));
                    s.rod([150, 152, 154], a, b, 0.05);
                }
            }
            folk(
                s,
                &[
                    (33., 1.),
                    (34.4, -0.6),
                    (36., 0.8),
                    (37.6, 0.),
                    (39., 1.),
                    (41., -0.8),
                ],
                LOW,
            );
            s.placed(Vec2::new(38., 6.), 0., |s| {
                s.block(WOOD, [0., 0., 0.2, 3.4], 1.4, 2.8);
                for z in [-1.4, 1.4] {
                    s.block(OAK, [0., z, 0.24, 0.24], 0.3, 2.8);
                }
            });
        }
    }
}

/// The black part, with a stone lip over it and a thin waterfall that comes off the lip.
fn mouth(s: &mut Site) {
    for i in 0..9 {
        let a = PI * (i as f32 + 0.5) / 9.;
        let p = Vec2::new(-5. - 5. * a.sin(), 11. * a.cos());
        s.boulder(
            tone(LIMESTONE, 9 * (i % 3) - 12),
            p,
            8.6 + 1.5 * a.sin(),
            2.7,
        );
    }
    let part = s.m.part([206, 222, 226]);
    let q = [
        Vec3::new(-3.4, 9., -0.7),
        Vec3::new(-3.4, 9., 0.7),
        Vec3::new(-2.6, 0.8, 0.9),
        Vec3::new(-2.6, 0.8, -0.9),
    ];
    face(part, &q, Vec3::X);
}

/// Wooden pipes and a square tub, for getting gunpowder out of dirt. The people who did the digging were
/// owned by the people who sold it.
fn works(s: &mut Site) {
    for x in [36., 43.] {
        s.block(WOOD, [x, 9., 5., 5.], 0.2, 2.6);
        s.block([112, 86, 62], [x, 9., 4.4, 4.4], 2.5, 2.7);
        for k in 0..4 {
            s.block(OAK, [x - 2.1 + 1.4 * k as f32, 9., 0.24, 5.3], 0.2, 2.9);
        }
    }
    for (a, b) in [
        (Vec3::new(4., 3.4, 3.), Vec3::new(18., 6.4, 3.4)),
        (Vec3::new(18., 6.4, 3.4), Vec3::new(38., 3.2, 7.)),
    ] {
        s.rod(WOOD, a, b, 0.22);
    }
    s.rod(OAK, Vec3::new(18., 3., 3.4), Vec3::new(18., 6.5, 3.4), 0.14);
    folk(s, &[(33.4, 6.), (40., 6.2), (46., 8.), (30., 2.)], LOW);
}

/// The first hotel, which was some cabins that had been pushed together.
fn inn(s: &mut Site) {
    s.placed(Vec2::new(40., -21.), 0.2, |s| {
        s.block(WOOD, [0., 0., 18., 6.], 0.3, 3.6);
        s.gable([112, 96, 82], [0., 0., 19., 7.6], 3.5, 2.4);
        for x in [-9.4, 9.4] {
            s.block([150, 138, 122], [x, 0., 1.2, 1.6], 0.3, 7.);
        }
        for x in [-6., -2., 2., 6.] {
            sash(s, LIME, Vec3::new(x, 1.4, 3.), Vec2::Y, [0.9, 1.3]);
        }
        pane(s, OAK, Vec3::new(0., 0.8, 3.02), Vec2::Y, [1., 2.1]);
    });
}
