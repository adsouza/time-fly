//! The high-up ones, and one that's low down with high-up all round it.
use super::*;

/// The bridge at Shaharah. There's two mountains and they'd never met. Somebody had to go first, and carry a stone.
pub(super) fn shaharah(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [130., 120.];
    let gap = |z: f32| 10. + 30. * ease(6., 90., z.abs()) + 3. * (0.17 * z).sin();
    let mid = |z: f32| 5. * (0.05 * z).sin();
    let high = |p: Vec2| {
        let side = ease(126., 92., p.x.abs()) * ease(-116., -86., p.y) * ease(116., 86., p.y);
        let out = (p.x - mid(p.y)).abs() - gap(p.y);
        let hump = 15. * ease(0., 60., out) + 4. * slow(p, 0.08) * ease(4., 20., out);
        LOW + side
            * (4.
                + 12. * ease(-14., 0., out)
                + 76. * ease(-1., 7., out + 2. * (0.3 * p.y).sin()) * ease(112., 66., p.y.abs())
                + hump)
    };
    ground(s, half, [150, 136], high, |p, y, steep| {
        let green = mix([116, 146, 76], [166, 156, 102], 0.5 + 0.9 * slow(p, 0.07));
        let rock = mix(
            [112, 98, 88],
            [176, 156, 136],
            ease(LOW + 10., LOW + 94., y),
        );
        mix(green, rock, ease(0.6, 1.5, steep))
    });
    // One arch, and then the road on it. The road's nearly flat, which is a relief.
    let y = LOW + 93.;
    let c = tone(STONE, 14);
    let n = s.steps(18, 14, 10);
    for i in 0..n {
        let at = |i: usize| {
            let t = 2. * i as f32 / n as f32 - 1.;
            (
                Vec2::new(14.5 * t, 0.),
                y - 1.4 - 12.5 * (1. - (1. - t * t).max(0.).sqrt()),
            )
        };
        let ((a, u), (b, v)) = (at(i), at(i + 1));
        s.girder(c, 4.4, point(a, y + 0.1), point(b, y + 0.1), [u, v]);
    }
    for k in [-1., 1.] {
        s.block(tone(c, 9), [0., 2. * k, 36., 0.5], y, y + 0.9);
        s.block(tone(c, -8), [18.5 * k, 0., 9., 5.4], y - 22., y + 0.1);
    }
    for i in 0..26 {
        let k = if i % 2 == 0 { -1. } else { 1. };
        let p = Vec2::new(k * (46. + 32. * odd(i)), -44. + 88. * odd(i + 40));
        if p.y.abs() < 9. || !on(p, half) {
            continue;
        }
        let c = tone(STONE, (i as i32 * 7) % 21 - 12);
        if now && i % 6 == 1 {
            rooms(s, c, [p.x, p.y, 9., 8.], high(p), 2.6);
        } else {
            tall(
                s,
                c,
                p,
                0.3 * odd(i),
                [8.8, 8.],
                [high(p), 2. + (2.6 * odd(i + 3)).floor()],
            );
        }
    }
    crowd(s, if now { 7 } else { 5 }, [0., 0., 26., 2.4], y + 0.1);
    for i in 0..s.steps(70, 44, 12) {
        let p = Vec2::new(-92. + 184. * odd(i), -84. + 168. * odd(i + 60));
        if on(p, half) && (p.y.abs() > 52. || (p.x.abs() > 34. && p.y.abs() > 12.)) {
            bush(s, p, high(p), 2. + 1.8 * odd(i), i);
        }
    }
    let p = Vec2::new(62., 36.);
    bush(s, p, high(p), 19., 1);
}

/// The House of the Rock. There was a rock that looked like it wanted a hat, so they gave it a house. I don't know where the
/// rock stops. I don't think it does either.
pub(super) fn dar(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [84., 80.];
    flat(s, half, 3., |p| {
        mix(
            [126, 142, 82],
            dust(p),
            ease(36., 24., p.length()) + ease(8., 4., p.x.abs()) * ease(0., 9., p.y),
        )
    });
    let y = LOW + 3.;
    let sand: Colour = [222, 176, 126];
    let n = s.steps(22, 16, 10);
    let ring = |k: f32, seed: f32| -> Vec<Vec2> {
        (0..n)
            .map(|i| {
                let a = TAU * i as f32 / n as f32;
                k * (1. + 0.09 * (3. * a + seed).sin() + 0.06 * (7. * a + seed).sin())
                    * Vec2::from_angle(a)
                    * Vec2::new(1.15, 1.)
            })
            .collect()
    };
    for (i, (k, h)) in [(13., 6.), (11.6, 7.), (11., 6.), (10.4, 5.)]
        .into_iter()
        .enumerate()
    {
        let lo = [0., 6., 13., 19.][i];
        s.polygon(
            tone(sand, [0, 9, -6, 6][i]),
            &ring(k, 0.8 * i as f32),
            y - 1. + lo,
            y + lo + h,
        );
    }
    let brick: Colour = [176, 112, 76];
    // Bits of house, at all the heights the rock said yes to.
    for (i, [x, z, l, w, lo, hi]) in [
        [0., 0., 17., 15., 23.8, 40.],
        [-4., 1., 10., 12., 39.9, 46.],
        [7., 3., 8., 10., 20., 34.],
        [-10., 2., 7., 11., 15., 32.],
        [2., 9., 12., 7., 11., 29.],
        [9., 9., 8., 7., 4., 17.],
        [-9., 11., 9., 7., 0., 12.],
    ]
    .into_iter()
    .enumerate()
    {
        let c = tone(brick, (i as i32 * 5) % 13 - 6);
        s.block(c, [x, z, l, w], y + lo - 2., y + hi);
        s.block(LIME, [x, z, l + 0.3, w + 0.3], y + hi - 0.4, y + hi + 0.2);
        for side in 0..4 {
            let (a, d) = if side % 2 == 0 { (l, w) } else { (w, l) };
            s.placed(Vec2::new(x, z), 0.5 * PI * side as f32, |s| {
                for f in 0..((hi - lo) / 4.) as usize {
                    let b = y + lo + 0.9 + 4. * f as f32;
                    let m = (a / 3.4) as usize;
                    s.block(LIME, [0., 0.5 * d, a, 0.16], b - 0.7, b - 0.4);
                    for j in 0..m {
                        let u = a * ((j as f32 + 0.5) / m as f32 - 0.5);
                        s.light(
                            LIME,
                            Vec3::new(u, b - 0.2, 0.5 * d + 0.1),
                            Vec2::Y,
                            [1.9, 3.],
                            true,
                        );
                        s.light(
                            SHADE,
                            Vec3::new(u, b + 0.1, 0.5 * d + 0.16),
                            Vec2::Y,
                            [1.1, 2.3],
                            true,
                        );
                    }
                }
            });
        }
    }
    let c = tone(STONE, 12);
    s.block(c, [2., 20., 34., 1.4], y - 1., y + 3.6);
    s.block(tone(c, 5), [0., 20.5, 7., 3.], y - 1., y + 6.);
    s.light(OAK, Vec3::new(0., y, 22.04), Vec2::Y, [3., 4.2], true);
    for i in 0..12 {
        let p = Vec2::from_angle(0.9 + 0.5 * i as f32) * (44. + 9. * odd(i));
        if p.x.abs() > 10. {
            tall(
                s,
                tone(MUD, (i as i32 * 7) % 17 - 8),
                p,
                0.4 * odd(i),
                [8.4, 8.],
                [y, 1. + (2.4 * odd(i)).floor()],
            );
        }
    }
    // The tree by the door. It's seven hundred, and it's seen everybody come back for their hat.
    bush(s, Vec2::new(-17., 29.), y, 13., 1);
    for i in 0..s.steps(64, 40, 10) {
        let p = Vec2::from_angle(2.4 * i as f32) * (31. + 32. * odd(i));
        if p.x.abs() > 9. {
            bush(s, p, y, 2.6 + 1.9 * odd(i), i);
        }
    }
    crowd(s, if now { 22 } else { 9 }, [2., 34., 12., 20.], y);
}

/// Wadi Hadramawt. It's all brown and then there's a crack in the brown, and down the crack there's a pool, and that's where
/// everybody is.
pub(super) fn wadi(s: &mut Site) {
    let old = s.phase == Some("old");
    let half = [220., 190.];
    let bed = |x: f32| 26. * (0.016 * x).sin() + 9. * (0.05 * x).sin();
    let high = |p: Vec2| {
        let side = ease(216., 176., p.x.abs()) * ease(186., 150., p.y.abs());
        let out = (p.y - bed(p.x)).abs() + 6. * (0.09 * p.x).sin() + 3. * (0.23 * p.x + 1.).sin();
        LOW + side
            * (4.
                + 26. * ease(30., 86., out)
                + (34. * ease(74., 84., out) + 30. * ease(108., 117., out)) * ease(30., -20., p.y)
                - 1.6 * ease(16., 5., out))
    };
    ground(s, half, [166, 144], high, |p, y, steep| {
        let out = (p.y - bed(p.x)).abs();
        let gravel = mix([226, 216, 196], [152, 142, 96], ease(13., 26., out));
        let brown = mix(
            [196, 162, 124],
            [152, 122, 96],
            ease(LOW + 20., LOW + 96., y),
        );
        let floor = mix(gravel, brown, ease(24., 50., out));
        mix(floor, [136, 104, 84], ease(0.9, 2., steep))
    });
    for (i, (x, r)) in [(-62., 13.), (-34., 19.), (2., 15.), (46., 10.)]
        .into_iter()
        .enumerate()
    {
        let z = bed(x);
        let ring: Vec<Vec2> = (0..14)
            .map(|k| {
                let a = TAU * k as f32 / 14.;
                Vec2::new(x, z)
                    + r * Vec2::from_angle(a)
                        * Vec2::new(1.5, 0.6)
                        * (1. + 0.1 * (3. * a + i as f32).sin())
            })
            .collect();
        s.polygon([72, 142, 132], &ring, LOW + 1., LOW + 3.05);
    }
    for i in 0..s.steps(90, 56, 14) {
        let x = -120. + 220. * odd(i);
        let k = if i % 2 == 0 { -1. } else { 1. };
        let p = Vec2::new(x, bed(x) + k * (17. + 12. * odd(i + 30)));
        if i % 3 == 0 {
            bush(s, p, high(p), 2.8 + 2. * odd(i), i);
        } else {
            palm(s, p, high(p), 6. + 4. * odd(i));
        }
    }
    let ibex = Beast {
        coat: [176, 142, 106],
        size: [1.1, 0.85, 0.4],
        horns: 0.95,
    };
    for i in 0..16 {
        let x = -70. + 120. * odd(i);
        let p = Vec2::new(
            x,
            bed(x) + if i % 3 == 0 { -1. } else { 1. } * (34. + 22. * odd(i + 20)),
        );
        beast(s, ibex, p, 6. * odd(i), high(p));
    }
    // A caracal. It's got ears like somebody drew it in a hurry.
    let p = Vec2::new(20., bed(20.) + 24.);
    beast(
        s,
        Beast {
            coat: [206, 146, 96],
            size: [0.8, 0.5, 0.26],
            horns: 0.16,
        },
        p,
        2.,
        high(p),
    );
    for i in 0..14 {
        let p = Vec2::new(-20. + 26. * odd(i), bed(0.) - 36. - 7. * odd(i + 9));
        s.boulder([142, 116, 94], p, high(p), 0.5 + 0.9 * odd(i));
    }
    crowd(
        s,
        if old { 5 } else { 3 },
        [70., bed(70.) + 15., 12., 4.],
        high(Vec2::new(70., bed(70.) + 15.)) + 0.2,
    );
    if old {
        for i in 0..6 {
            let p = Vec2::new(84. + 7. * i as f32, bed(84. + 7. * i as f32) + 19.);
            camel(s, p, 0.2, high(p));
        }
    }
}

/// Baraqish. It's got fifty-six towers and one door. They really didn't want anybody to come in, and they really did want
/// them to see the towers.
pub(super) fn baraqish(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [215., 165.];
    let wall = Vec2::new(138., 94.);
    let high = |p: Vec2| {
        let side = ease(211., 184., p.x.abs()) * ease(161., 134., p.y.abs());
        LOW + side * (3. + 7. * ease(1., 0.95, (p / wall).length()))
    };
    ground(s, half, [116, 90], high, |p, _, _| {
        let field = mix(
            [142, 152, 86],
            [206, 182, 142],
            ease(-0.1, 0.4, slow(p, 0.03)),
        );
        mix(field, dust(p), ease(1.25, 1.1, (p / wall).length()))
    });
    let c: Colour = [206, 184, 150];
    let y = LOW + 3.;
    for i in 0..56 {
        let at = |i: usize| Vec2::from_angle(TAU * (i as f32 + 0.54) / 56.) * wall;
        let (a, b) = (at(i), at(i + 1));
        let worn = if now {
            6. * odd(i) * odd(i + 9) + if i % 9 == 4 { 6. } else { 0. }
        } else {
            0.
        };
        // One door, in the west.
        let door = i == 27;
        if door {
            s.girder(
                tone(c, 6),
                5.,
                point(a, y + 13.),
                point(b, y + 13.),
                [y + 6., y + 6.],
            );
        } else {
            s.girder(
                tone(c, (i as i32 * 7) % 15 - 9),
                5.,
                point(a, y + 13. - worn),
                point(b, y + 13. - worn),
                [y - 1., y - 1.],
            );
        }
        let out = (a / (wall * wall)).normalize();
        let h = if now {
            15.5 - 7. * odd(i + 20) * odd(i + 3)
        } else {
            15.5
        };
        s.placed(a + 2.4 * out, out.y.atan2(out.x) - 0.5 * PI, |s| {
            s.block(
                tone(c, (i as i32 * 5) % 13 - 2),
                [0., 0., 6.4, 6.4],
                y - 1.,
                y + h,
            );
            if !now || i % 3 == 0 {
                s.merlons(
                    tone(c, 4),
                    [Vec2::new(-3., 2.9), Vec2::new(3., 2.9)],
                    y + h,
                    1.4,
                    [0.8, 1., 0.5],
                );
            }
        });
    }
    let y = LOW + 10.;
    for i in 0..48 {
        let p = Vec2::from_angle(2.4 * i as f32) * ((i as f32 + 2.) / 50.).sqrt() * 0.82 * wall;
        if p.length() < 23. || (p.y.abs() < 6. && p.x < 0.) {
            continue;
        }
        let c = tone(MUD, (i as i32 * 7) % 21 - 9);
        if now {
            rooms(s, c, [p.x, p.y, 11., 9.], y, 1. + 3. * odd(i) * odd(i + 2));
        } else {
            tall(
                s,
                c,
                p,
                0.2 * odd(i),
                [11., 10.],
                [y, 2. + (2. * odd(i)).floor()],
            );
        }
    }
    for i in 0..4 {
        for k in 0..4 {
            s.block(
                tone(c, 14),
                [-9. + 6. * i as f32, -9. + 6. * k as f32, 0.9, 0.9],
                y - 1.,
                y + 5.6,
            );
        }
    }
    for k in 0..4 {
        s.block(
            tone(c, 10),
            [0., -9. + 6. * k as f32, 20., 1.1],
            y + 5.5,
            y + 6.3,
        );
    }
    if now {
        bits(s, c, 70, [0., 0., 190., 120.], y);
    }
    crowd(s, if now { 4 } else { 34 }, [-60., 0., 70., 7.], y);
    for i in 0..if now { 0 } else { 14 } {
        camel(
            s,
            Vec2::new(-194. + 6. * i as f32 - 20. * (i / 9) as f32, 9. * odd(i)),
            0.,
            LOW + 3.,
        );
    }
    for i in 0..if now { 12 } else { 0 } {
        beast(
            s,
            GOAT,
            Vec2::new(-60. + 90. * odd(i), 116. + 9. * odd(i + 20)),
            6. * odd(i),
            LOW + 3.,
        );
    }
    for i in 0..s.steps(40, 26, 8) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(176., 128.) * (0.97 - 0.1 * odd(i));
        if on(p, half) {
            bush(s, p, LOW + 3., 2.6 + 2. * odd(i), i);
        }
    }
    bush(s, Vec2::new(70., 20.), y, 17., 1);
}
