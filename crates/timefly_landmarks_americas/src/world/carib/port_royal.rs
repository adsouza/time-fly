//! Port Royal, on a long spit of sand. At 11:43 one morning the sand turned into soup, and most of the town
//! went down in it. `-z` is the harbour and `+x` is the town.
use super::*;

pub(super) fn town(s: &mut Site) {
    let phase = s.phase.unwrap_or("giddy");
    s.block([214, 198, 160], [20., 6., 236., 100.], 0., 0.63);
    fort(s, phase);
    match phase {
        "pirates" => {
            houses(s, false);
            for i in 0..4 {
                s.placed(Vec2::new(66. + 24. * i as f32, -70.), 0.3 * i as f32, |s| {
                    dockyard::boat(s, 9., 0.6)
                });
            }
            folk(
                s,
                &[
                    (62., -8.),
                    (70., -7.),
                    (71., -9.),
                    (84., 14.),
                    (95., -8.),
                    (96., -7.),
                    (108., 12.),
                    (112., -30.),
                    (128., -8.),
                    (60., -50.),
                ],
                0.63,
            );
        }
        "sunk" => {
            s.block(SEA, [96., -40., 118., 76.], 0.5, 0.72);
            s.block(SEA, [-10., -52., 100., 30.], 0.5, 0.7);
            houses(s, true);
            for (x, z, a) in [(70., -30., 0.4), (110., -56., 2.), (30., -52., 1.)] {
                s.placed(Vec2::new(x, z), a, |s| dockyard::boat(s, 7., 0.7));
            }
            folk(s, &[(60., 14.), (74., 12.), (90., 20.), (20., 40.)], 0.63);
        }
        _ => {
            for i in 0..6 {
                s.block(
                    [222, 214, 196],
                    [
                        74. + 14. * (i % 3) as f32,
                        14. + 18. * (i / 3) as f32,
                        11.,
                        8.,
                    ],
                    0.,
                    3.6,
                );
                s.hipped(
                    SHINGLE,
                    [
                        74. + 14. * (i % 3) as f32,
                        14. + 18. * (i / 3) as f32,
                        12.6,
                        9.6,
                    ],
                    [3.5, 6.],
                );
            }
            for (x, z, h) in [
                (60., 40., 10.),
                (124., 30., 12.),
                (100., -10., 11.),
                (-60., 40., 11.),
            ] {
                palm(s, Vec2::new(x, z), 0.5, h);
            }
            folk(s, &[(-6., 12.), (-4., 13.), (60., 10.), (62., 11.)], 1.);
        }
    }
    if phase == "giddy" {
        giddy(s);
    }
}

/// Fort Charles, brick, with half-round gaps for the guns. It used to have the sea all round it.
fn fort(s: &mut Site, phase: &str) {
    let ring: Vec<Vec2> = [
        (-2., 31.),
        (47., 31.),
        (35., 19.),
        (37., 2.),
        (17., -5.),
        (12., 4.),
        (-27., -18.),
        (-21., -27.),
        (-37., -39.),
        (-40., 9.),
        (-45., 17.),
        (-7., 38.),
    ]
    .map(Vec2::from)
    .to_vec();
    let n = ring.len();
    let mid = Vec2::new(-4., 12.);
    for i in 0..n {
        let [a, b] = [ring[i], ring[(i + 1) % n]];
        s.strip(BRICK, [a, b], [0., 4.4], 2.6);
        let out = {
            let v = (b - a).normalize().perp();
            if v.dot(0.5 * (a + b) - mid) > 0. {
                v
            } else {
                -v
            }
        };
        let long = a.distance(b);
        let k = (long / if phase == "pirates" { 11. } else { 6.5 }) as usize;
        for j in 0..k {
            let p = a.lerp(b, (j as f32 + 0.5) / k as f32);
            s.strip(
                BRICK,
                [
                    a.lerp(b, j as f32 / k as f32),
                    a.lerp(b, (j as f32 + 0.62) / k as f32),
                ],
                [4.3, 5.7],
                2.2,
            );
            if s.near() && !(phase == "sunk" && j % 3 == 1) {
                gun(
                    s,
                    p + (0.32 * long / k as f32) * (b - a).normalize() - 1.4 * out,
                    4.4,
                    out,
                );
            }
        }
    }
    s.block([206, 192, 160], [-22., 8., 12., 24.], 0., 0.7);
    s.block(BRICK, [-16., 18., 22., 7.], 0., 4.6);
    s.ridged(SHINGLE, [-16., 18., 23., 8.6], 4.5, 2.6);
    s.block(
        BRICK,
        [22., 18., 12., 8.],
        0.,
        if phase == "sunk" { 2.2 } else { 4.4 },
    );
    if phase != "sunk" {
        s.hipped(SHINGLE, [22., 18., 13.6, 9.6], [4.3, 7.]);
    }
    for i in 0..4 {
        pane(
            s,
            LIME,
            Vec3::new(-23.4 + 4.9 * i as f32, 1.4, 14.46),
            Vec2::NEG_Y,
            [1.4, 1.9],
        );
    }
    // A platform that's like the back of a ship. Nelson walked up and down on it and worried about the French.
    if phase == "navy" {
        s.block(OAK, [4., 32., 34., 3.4], 4.3, 4.6);
        s.figure([40, 48, 92], Vec2::new(2., 32.), 4.6, 1.6);
    }
    s.beam(
        LIME,
        Vec3::new(-30., 0.6, -8.),
        Vec3::new(-30., 16., -8.),
        0.16,
    );
    s.block([196, 48, 48], [-27.6, -8., 4.6, 0.1], 12.8, 15.8);
    s.block(LIME, [-29., -8., 1.8, 0.14], 14.2, 15.8);
}

/// Tall brick houses, as if it was London and not made of sand. Lots of them are pubs.
fn houses(s: &mut Site, sunk: bool) {
    for i in 0..5 {
        for j in 0..5 {
            let [x, z] = [
                66. + 16. * i as f32 + 3. * ((i + j) % 2) as f32,
                -62. + 19. * j as f32,
            ];
            let [l, w] = [12., 11.];
            let tall = 7. + 2.5 * ((3 * i + 2 * j) % 3) as f32;
            let c: Colour = [BRICK, [186, 118, 88], [150, 92, 76]][(i + 2 * j) % 3];
            let wet = sunk && z < -4.;
            if !wet {
                if sunk && (i + j) % 3 == 0 {
                    s.broken(c, [x, z, l, w], 0., 2.6);
                    continue;
                }
                house(s, c, [x, z, l, w], tall);
            } else if (i + j) % 3 != 1 {
                // Only the roof's still up, or the top of a chimney.
                let y = 3.6 - 1.1 * ((i * 2 + j) % 4) as f32;
                s.ridged(SHINGLE, [x, z, l + 0.8, w + 0.8], y - 3.2, 4.4);
                s.block(c, [x + 4.6, z, 1.4, 1.4], 0., y + 2.8);
            }
        }
    }
}

fn house(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], tall: f32) {
    s.block(c, [x, z, l, w], 0., tall);
    s.ridged(SHINGLE, [x, z, l + 0.8, w + 0.8], tall - 0.1, 0.42 * w);
    s.block(c, [x + 4.6, z, 1.4, 1.4], tall, tall + 6.4);
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for k in 0..(tall / 3.1) as usize {
            for q in [-3.6, 0., 3.6] {
                let door = k == 0 && q == 0.;
                pane(
                    s,
                    if door { OAK } else { PANE },
                    Vec3::new(x + q, 0.8 + 3. * k as f32, z + side * (0.5 * w + 0.03)),
                    v,
                    [1.3, if door { 2.1 } else { 1.6 }],
                );
            }
        }
    }
}

/// The Giddy House. It was for cannonballs. The ground went soft again in 1907 and it sat down.
fn giddy(s: &mut Site) {
    let p = Vec2::new(-95., 70.);
    s.block([214, 198, 160], [p.x + 10., p.y - 8., 50., 40.], 0., 0.62);
    let turn = Quat::from_rotation_x(0.27);
    let at = |x: f32, y: f32, z: f32| point(p, 0.9) + turn * Vec3::new(x, y, z);
    let mut slab = |c: Colour, [x, z]: [f32; 2], [lo, hi]: [f32; 2]| {
        let part = s.m.part(c);
        for (i, v) in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z]
            .into_iter()
            .enumerate()
        {
            let e = if i < 2 { Vec3::Z } else { Vec3::X };
            let q = |k: f32, y: f32| {
                let o = v + k * e;
                at(o.x * x, y, o.z * z)
            };
            face(
                part,
                &[q(-1., lo), q(1., lo), q(1., hi), q(-1., hi)],
                turn * v,
            );
        }
        face(
            part,
            &[at(-x, hi, -z), at(x, hi, -z), at(x, hi, z), at(-x, hi, z)],
            turn * Vec3::Y,
        );
    };
    slab([196, 176, 146], [6.6, 4.6], [-2., 4.2]);
    slab([150, 140, 126], [7.1, 5.1], [4.1, 5.]);
    slab(DARK, [6.66, 1.], [0.3, 2.8]);
    folk(s, &[(-86., 66.), (-84., 67.), (-85., 74.)], 0.63);
}
