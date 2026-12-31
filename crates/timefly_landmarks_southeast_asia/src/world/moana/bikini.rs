//! The beach on Bikini. `+z` is the lagoon. There were houses, then there weren't, and the palms are in rows.
use super::*;

pub(super) fn beach(s: &mut Site) {
    let phase = s.phase.unwrap_or("caretakers");
    let land = |k: f32| -> Vec<Vec2> {
        shore([84., 50.], k)
            .iter()
            .map(|p| *p - Vec2::Y * 2.)
            .collect()
    };
    s.polygon([112, 176, 170], &land(1.12), -34., -0.9);
    s.polygon(SAND, &land(1.), -34., LOW);
    let green: Vec<Vec2> = land(0.93)
        .iter()
        .map(|p| Vec2::new(p.x, p.y.min(5.)))
        .collect();
    s.polygon(TURF, &green, 0., LOW + 0.2);
    let rows = phase == "back" || phase == "caretakers" || phase == "gone";
    let n = if phase == "bare" {
        14
    } else {
        s.steps(44, 30, 16)
    };
    for i in 0..n {
        let p = if rows {
            Vec2::new(-60. + 12. * (i % 11) as f32, -34. + 9. * (i / 11) as f32)
        } else {
            Vec2::new(-62. + 124. * odd(i), -36. + 38. * odd(i + 13))
        };
        let house = phase == "village" && p.y > -16. && p.y < 6.;
        if !house && (p / Vec2::new(76., 46.)).length() < 0.9 {
            palm(s, p, 0.5, 11. + 4. * odd(i + 2));
        }
    }
    match phase {
        "village" => {
            for (i, x) in [-50., -34., -18., 4., 20., 36., 52.]
                .into_iter()
                .enumerate()
            {
                hut(s, [x, -8. + 3. * (i % 2) as f32, 8., 5.6], LOW, 2.2);
            }
            // The church, which is also a house but longer.
            s.block(LIME, [-6., -22., 9., 15.], LOW, 4.);
            s.placed(Vec2::new(-6., -22.), 0.5 * PI, |s| {
                s.ridged(THATCH, [0., 0., 16.4, 10.6], 3.9, 3.6)
            });
            for (x, r) in [(-40., 0.1), (-24., -0.2), (12., 0.15), (44., 0.)] {
                s.placed(Vec2::new(x, 24.), 0.5 * PI + r, |s| {
                    canoe(s, 9., LOW, true);
                    s.beam(OAK, Vec3::new(0., 1.2, 0.), Vec3::new(0.6, 7.6, 0.), 0.16);
                });
            }
            folk(
                s,
                &[
                    (-41., 19.),
                    (-38., 20.),
                    (-20., 6.),
                    (-19., 7.),
                    (0., 4.),
                    (14., 19.),
                    (22., 5.),
                    (38., 6.),
                    (47., 20.),
                    (-30., 12.),
                ],
                LOW,
            );
        }
        "bare" => {
            // Posts, and a hole where the church was. They've been moved off, for science.
            for i in 0..12 {
                let x = -52. + 9.4 * i as f32;
                s.beam(
                    OAK,
                    Vec3::new(x, 0.5, -7.),
                    Vec3::new(x + 0.3, 1.6 + 1.2 * odd(i), -7.),
                    0.24,
                );
            }
            s.block(CORAL, [-6., -22., 10., 16.], LOW, LOW + 0.45);
        }
        "back" => {
            for i in 0..8 {
                block_house(s, -54. + 15.4 * i as f32, false);
            }
            folk(
                s,
                &[
                    (-40., 4.),
                    (-38., 5.),
                    (-8., 8.),
                    (8., 3.),
                    (24., 6.),
                    (10., 20.),
                ],
                LOW,
            );
        }
        "gone" => {
            for i in 0..8 {
                block_house(s, -54. + 15.4 * i as f32, true);
            }
            for i in 0..16 {
                s.boulder(
                    LEAF,
                    Vec2::new(-60. + 120. * odd(i), -10. + 16. * odd(i + 4)),
                    LOW - 0.1,
                    0.8 + 0.8 * odd(i + 1),
                );
            }
        }
        _ => {
            for x in [-30., -12.] {
                block_house(s, x, false);
            }
            s.block(LIME, [22., -6., 22., 8.], LOW, 3.6);
            s.ridged([92, 128, 122], [22., -6., 24., 10.], 3.5, 2.);
            for i in 0..5 {
                pane(
                    s,
                    DARK,
                    Vec3::new(13.6 + 4.2 * i as f32, 1.4, -1.98),
                    Vec2::Y,
                    [1.6, 1.3],
                );
            }
            s.placed(Vec2::new(6., 27.), 0.3, |s| canoe(s, 6., LOW, false));
            folk(s, &[(4., 26.), (18., 2.), (20., 3.)], LOW);
        }
    }
}

/// A house made of concrete blocks, for people who'd been told it was fine.
fn block_house(s: &mut Site, x: f32, shut: bool) {
    let c = if shut {
        [196, 190, 172]
    } else {
        [232, 226, 208]
    };
    s.block(c, [x, -3., 8.6, 6.4], LOW, 3.4);
    s.ridged(
        if shut {
            [148, 116, 98]
        } else {
            [150, 172, 178]
        },
        [x, -3., 9.8, 7.8],
        3.3,
        1.5,
    );
    pane(
        s,
        if shut { DARK } else { OAK },
        Vec3::new(x - 0.6, LOW, 0.2),
        Vec2::Y,
        [1., 2.],
    );
    for q in [-2.8, 2.2] {
        pane(s, DARK, Vec3::new(x + q, 1.5, 0.2), Vec2::Y, [1.5, 1.1]);
    }
}
