//! A desert with its feet in the sea, and an island that belongs to somebody else.
use super::*;

const SEA: Colour = [92, 146, 148];

/// A dolphin, going along `+x`, with its back out.
fn dolphin(s: &mut Site, p: Vec2, turn: f32) {
    if !s.near() {
        return;
    }
    let c = [92, 106, 122];
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., 2.2, 0.5], LOW - 0.2, LOW + 0.4, [1., 0.2]);
        s.taper(c, [-0.1, 0., 0.5, 0.1], LOW + 0.3, LOW + 0.8, [0.12, 0.06]);
    });
}

/// A lanche: a wide old boat, with a sail like a wing if it's going anywhere.
fn lanche(s: &mut Site, p: Vec2, turn: f32, lo: f32, up: bool, i: usize) {
    let c = [
        [72, 112, 152],
        [196, 84, 62],
        [226, 216, 192],
        [92, 132, 92],
    ][i % 4];
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., 7., 1.7], lo - 0.3, lo + 1., [8.6, 2.6]);
        s.block([176, 152, 116], [0., 0., 6.6, 1.9], lo + 0.98, lo + 1.06);
        s.beam(
            OAK,
            Vec3::new(1., lo + 0.6, 0.),
            Vec3::new(1.3, lo + 6.6, 0.),
            0.12,
        );
        // One long stick that goes nearly from the front of the boat to the sky.
        let [low, high] = [
            Vec3::new(4.4, lo + 1.6, 0.2),
            Vec3::new(-3.6, lo + 10.2, 0.2),
        ];
        s.rod(OAK, low, high, 0.09);
        if up {
            let back = Vec3::new(-4.2, lo + 1.9, 1.);
            let belly = (low + high + back) / 3. + 0.7 * Vec3::Z;
            for (a, b) in [(low, high), (high, back), (back, low)] {
                let part = s.m.part(FEATHER);
                face(part, &[a, b, belly], Vec3::Z);
                face(part, &[a, belly, b], Vec3::NEG_Z);
            }
        } else {
            s.rod(
                [226, 218, 198],
                low + 0.4 * (high - low),
                high - 0.1 * (high - low),
                0.22,
            );
        }
        if up {
            folk(s, &[(-2.6, 0.3), (-1., -0.3), (2.6, 0.)], lo + 1.);
        }
    });
}

/// Iouik, on the Banc d'Arguin, where the Sahara stops and doesn't mind. The sea's at `+z`.
pub(super) fn iouik(s: &mut Site) {
    let phase = s.phase.unwrap_or("sails");
    let half = [190., 160.];
    let edge = |p: Vec2| 22. + 7. * (0.04 * p.x).sin() + 3. * (0.11 * p.x).sin() - p.y;
    // Sandbanks out in the water. They're only there half the day.
    let bank = |p: Vec2| {
        let k = (0.045 * p.x + 0.4 * (0.05 * p.y).sin()).sin() + (0.07 * p.y + 0.02 * p.x).sin();
        ease(0.9, 1.5, k) * ease(-46., -66., edge(p))
    };
    let high = |p: Vec2| {
        let d = edge(p);
        let dune = 1.6 * (0.05 * p.x + 0.03 * p.y).sin() * ease(50., 90., d);
        1.6 * ease(0., 9., d) + (1.8 + dune) * ease(30., 90., d) + 0.4 * bank(p)
    };
    ground(s, half, [118, 98], high, |p, y, _| {
        let d = edge(p);
        if d < 0. {
            let deep = tone(SEA, (0.3 * d.max(-70.)) as i32 + 14);
            mix(deep, [186, 178, 142], 1.4 * bank(p))
        } else {
            let k = (6. * (0.6 * (y + 0.04 * p.x)).sin()) as i32;
            tone(
                if d < 7. {
                    [214, 196, 156]
                } else {
                    [232, 198, 148]
                },
                k,
            )
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.2;
    // More birds than you can say. They've come from the very top of the world and they're having lunch.
    for i in 0..s.steps(620, 300, 0) {
        let p = Vec2::new(-150. + 300. * odd(i + 1), 60. + 70. * odd(i + 701));
        if bank(p) < 0.5 || (p / Vec2::from(half)).length() > 0.77 {
            continue;
        }
        let c = [[176, 160, 138], FEATHER, [142, 132, 120], SOOT][i % 4];
        s.placed(p, TAU * odd(i + 1301), |s| {
            s.taper(
                c,
                [0., 0., 0.44, 0.24],
                hi(p) + 0.2,
                hi(p) + 0.5,
                [0.3, 0.14],
            );
        });
    }
    for i in 0..s.steps(46, 30, 0) {
        let p = Vec2::new(64. + 44. * odd(i + 31), 38. + 22. * odd(i + 131));
        if edge(p) < -2. {
            bird(s, [236, 168, 164], p, TAU * odd(i + 231), LOW, 0.8);
        }
    }
    let camp = |s: &mut Site, c: Colour, all: &[(f32, f32)]| {
        for (i, (x, z)) in all.iter().enumerate() {
            let p = Vec2::new(*x, *z);
            let c = tone(c, 9 * (i % 3) as i32 - 9);
            s.ridged(c, [x + 0., *z, 6.4, 5.], hi(p) - 0.3, 2.3);
        }
    };
    match phase {
        "nets" => {
            camp(
                s,
                [92, 78, 66],
                &[
                    (-40., -14.),
                    (-26., -20.),
                    (-10., -15.),
                    (6., -22.),
                    (22., -16.),
                ],
            );
            // They hit the water with a stick, and the dolphins come, and they all have supper. Nobody taught them.
            let net: Vec<Vec2> = (0..15)
                .map(|i| {
                    let a = PI * i as f32 / 14.;
                    Vec2::new(-6. + 17. * a.cos(), 31. + 13. * a.sin())
                })
                .collect();
            for (i, p) in net.iter().enumerate() {
                if i % 2 == 0 {
                    folk(s, &[(p.x, p.y)], LOW - 0.9);
                }
                if let Some(q) = net.get(i + 1) {
                    let lift = LOW + 0.24;
                    s.rod([206, 188, 142], point(*p, lift), point(*q, lift), 0.09);
                }
            }
            folk(s, &[(-6., 27.)], LOW - 0.6);
            for i in 0..6 {
                let p = Vec2::new(-22. + 7. * i as f32, 50. + 4. * odd(i));
                dolphin(s, p, -PI / 2. + 0.5 * odd(i + 9));
            }
            for i in 0..s.steps(26, 12, 0) {
                let p = Vec2::new(-15. + 18. * odd(i + 3), 31. + 9. * odd(i + 63));
                s.block(
                    [176, 192, 196],
                    [p.x, p.y, 0.44, 0.14],
                    LOW - 0.1,
                    LOW + 0.2,
                );
            }
        }
        "boat" => {
            camp(
                s,
                [92, 78, 66],
                &[
                    (-40., -14.),
                    (-26., -20.),
                    (-10., -15.),
                    (6., -22.),
                    (22., -16.),
                ],
            );
            lanche(s, Vec2::new(-6., 40.), 0.4, LOW - 0.2, true, 2);
            // It's for fetching water. You go across the sea for it.
            for i in 0..5 {
                let p = Vec2::new(-14. + 1.4 * i as f32, 8. + 0.6 * (i % 2) as f32);
                s.post(
                    [176, 142, 102],
                    p,
                    &[(0.4, hi(p) - 0.2), (0.4, hi(p) + 1.)],
                    8,
                );
            }
            folk(
                s,
                &[(-12., 10.5), (-9., 11.), (4., 6.)],
                hi(Vec2::new(-10., 10.)),
            );
        }
        "sails" => {
            let shacks = [
                [196, 176, 142],
                [142, 158, 162],
                [212, 200, 176],
                [158, 122, 92],
            ];
            for i in 0..22 {
                let p = Vec2::new(-62. + 13. * (i % 8) as f32, -10. - 15. * (i / 8) as f32);
                let p = p + Vec2::new(5. * odd(i), 4. * odd(i + 50));
                let y = hi(p);
                let size = [4.6 + 2. * odd(i + 80), 4.2];
                s.block(
                    shacks[i % 4],
                    [p.x, p.y, size[0], size[1]],
                    y - 1.2,
                    y + 2.4,
                );
                let roof = [p.x, p.y, size[0] + 0.5, size[1] + 0.5];
                s.block([152, 150, 144], roof, y + 2.4, y + 2.6);
                let at = Vec3::new(p.x, y, p.y + 2.1);
                pane(s, SOOT, at, Vec2::Y, [0.9, 1.8]);
            }
            camp(s, [226, 218, 202], &[(48., -14.), (58., -20.)]);
            for i in 0..6 {
                let p = Vec2::new(-56. + 11. * i as f32, 12. - 1.5 * (i % 2) as f32);
                lanche(s, p, 1.3 + 0.2 * odd(i), hi(p), false, i);
            }
            for (i, (x, z)) in [(-30., 46.), (4., 58.), (34., 48.), (62., 74.), (-74., 72.)]
                .iter()
                .enumerate()
            {
                lanche(
                    s,
                    Vec2::new(*x, *z),
                    0.3 + 0.3 * odd(i),
                    LOW - 0.2,
                    true,
                    i + 1,
                );
            }
            // Fish, hung up, like socks.
            for i in 0..5 {
                let p = Vec2::new(16. + 4. * i as f32, 0.);
                let y = hi(p);
                s.block(OAK, [p.x, p.y, 0.14, 0.14], y - 0.4, y + 1.7);
                if i < 4 {
                    s.block(OAK, [p.x + 2., p.y, 4., 0.08], y + 1.5, y + 1.6);
                    for k in 0..6 {
                        let x = p.x + 0.4 + 0.62 * k as f32;
                        s.block([206, 172, 122], [x, p.y, 0.2, 0.08], y + 0.9, y + 1.5);
                    }
                }
            }
            folk(
                s,
                &[(20., 3.), (24., 2.6), (-20., 4.), (-48., 5.)],
                hi(Vec2::new(10., 3.)),
            );
        }
        _ => {
            for i in 0..5 {
                dolphin(
                    s,
                    Vec2::new(-30. + 11. * i as f32, 46. + 5. * odd(i)),
                    0.4 * odd(i),
                );
            }
        }
    }
}

/// A big green turtle, going along `+x`, which on land she does like somebody moving house.
fn turtle(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        let shell = tone([96, 104, 72], (14. * (3. * p.x).sin()) as i32);
        s.taper(shell, [0., 0., 1.2, 1.], lo - 0.1, lo + 0.46, [0.6, 0.44]);
        s.block([142, 142, 108], [0.76, 0., 0.36, 0.26], lo + 0.1, lo + 0.36);
        for z in [-0.66, 0.66] {
            s.block([124, 128, 92], [0.34, z, 0.34, 0.66], lo - 0.1, lo + 0.14);
        }
        if s.full() {
            // Where she's been.
            s.block([206, 190, 152], [-3.4, 0., 5., 1.1], lo - 0.3, lo + 0.03);
        }
    });
}

/// Poilão: at night there are more turtles than sand. The sea's at `-z`.
pub(super) fn poilao(s: &mut Site) {
    let phase = s.phase.unwrap_or("count");
    let half = [170., 140.];
    let edge = |p: Vec2| p.y + 34. + 8. * (0.03 * p.x).sin() + 0.0012 * p.x * p.x;
    let high = |p: Vec2| {
        let d = edge(p);
        2. * ease(0., 24., d) + 2.6 * ease(34., 90., d)
    };
    ground(s, half, [104, 86], high, |p, _, _| {
        let d = edge(p);
        if d < 0. {
            tone([82, 142, 146], (0.4 * d.max(-60.)) as i32 + 14)
        } else if d < 32. {
            tone(SAND, (5. * (0.4 * d).sin()) as i32)
        } else {
            [88, 96, 58]
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    for i in 0..s.steps(560, 380, 170) {
        let p = Vec2::new(-150. + 300. * odd(i + 2), -20. + 140. * odd(i + 502));
        let d = edge(p);
        if d < 36. || (p / Vec2::from(half)).length() > 0.77 {
            continue;
        }
        if d < 46. || i % 5 > 0 {
            tree(
                s,
                tone(LEAF, (26. * odd(i)) as i32 - 13),
                p,
                high(p),
                9. + 8. * odd(i + 902),
            );
        } else {
            // The big ones. They've got walls, to lean on.
            let y = high(p);
            let h = 22. + 6. * odd(i + 902);
            s.post(
                [176, 164, 146],
                p,
                &[(1.5, y - 0.6), (0.7, y + 3.), (0.5, y + 0.8 * h)],
                7,
            );
            s.boulder(tone(LEAF, 6), p, y + 0.84 * h, 0.3 * h);
        }
    }
    // They come up, and dig, and put a hundred eggs in, and cry a bit, and go home.
    for i in 0..s.steps(110, 70, 0) {
        let x = -104. + 208. * odd(i + 7);
        let d = 2. + 28. * odd(i + 107);
        let p = Vec2::new(x, d - 34. - 8. * (0.03 * x).sin() - 0.0012 * x * x);
        let up = if i % 3 == 0 { -PI / 2. } else { PI / 2. };
        turtle(s, p, up + 0.8 * odd(i + 207) - 0.4, hi(p));
    }
    for i in 0..s.steps(14, 8, 0) {
        let p = Vec2::new(-70. + 140. * odd(i + 17), -52. - 22. * odd(i + 117));
        turtle(s, p, PI / 2., LOW - 0.3);
    }
    if phase == "count" {
        for (i, x) in [-12., -5., 2.].into_iter().enumerate() {
            let p = Vec2::new(x, 3. + (i % 2) as f32);
            let c = [[222, 122, 62], [92, 132, 152], [142, 156, 92]][i];
            s.ridged(c, [p.x, p.y, 3.6, 2.8], hi(p) - 0.2, 1.9);
        }
        let p = Vec2::new(10., 2.);
        for (a, b) in [(-3., -1.6), (3., -1.6), (-3., 1.6), (3., 1.6)] {
            s.block(
                OAK,
                [p.x + a, p.y + b, 0.16, 0.16],
                hi(p) - 0.4,
                hi(p) + 2.4,
            );
        }
        s.ridged(THATCH, [p.x, p.y, 7.4, 4.6], hi(p) + 2.3, 1.2);
        // They've got a red torch, so as not to be rude.
        let q = Vec2::new(-20., -12.);
        folk(s, &[(q.x, q.y), (q.x + 1.4, q.y + 0.4), (26., -14.)], hi(q));
        let b = Vec2::new(34., -48.);
        s.placed(b, 1.2, |s| {
            s.taper(
                [226, 216, 192],
                [0., 0., 7., 1.4],
                LOW - 0.4,
                LOW + 0.7,
                [9., 2.],
            );
            s.block(SOOT, [-4.4, 0., 0.5, 0.5], LOW + 0.2, LOW + 1.3);
        });
    }
}
