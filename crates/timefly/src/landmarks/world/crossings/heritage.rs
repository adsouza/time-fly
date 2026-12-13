use super::*;

pub(super) fn nongriat(s: &mut Site) {
    let bark = [93, 74, 44];
    let moss = [96, 117, 55];
    for side in SIDES {
        let x = side * 11.;
        // Root steps climb from the lower bank to the upper walkway.
        for j in 0..12 {
            let t = j as f32 / 12.;
            s.block(
                bark,
                [x + side * (1. + 5. * t), 0., 0.56, 1.65],
                4.,
                9. - 4. * t,
            );
        }
        s.turn(bark, [x, 0.], &[(3., -3.), (1.5, 6.), (0.7, 15.)]);
        for k in 0..5 {
            let a = radial(k, 5);
            let p = point(Vec2::new(x, 0.) + a * 3., 15. + a.x * 2.);
            s.beam(bark, Vec3::new(x, 9., 0.), p, 0.42);
            s.turn(
                if k % 2 == 0 { moss } else { GRASS },
                [p.x, p.z],
                &[
                    (1.5, p.y - 1.),
                    (3.4, p.y + 1.),
                    (2., p.y + 3.),
                    (0., p.y + 4.),
                ],
            );
            s.beam(
                bark,
                Vec3::new(x, 5., 0.),
                point(Vec2::new(x, 0.) + a * 5., 0.),
                0.4,
            );
        }
    }
    for level in [5., 9.] {
        let path = |t: f32| {
            Vec3::new(
                22. * t - 11.,
                level - 5. * t * (1. - t),
                0.5 * (TAU * t).sin(),
            )
        };
        let n = s.steps(64, 32, 16);
        s.roadway(bark, [1.5, 0.3], n, path);
        for side in SIDES {
            for j in 0..s.steps(6, 4, 2) {
                let root = |t: f32| {
                    let a = t * TAU * 4. + j as f32 * 1.3;
                    let y = 0.42 + 0.66 * a.sin();
                    path(t) + Vec3::new(0., y, side * (0.78 + 0.18 * a.cos() + 0.13 * y))
                };
                for i in 0..n {
                    let [a, b] = [i, i + 1].map(|k| root(k as f32 / n as f32));
                    s.rod(if j % 3 == 0 { moss } else { OAK }, a, b, 0.078);
                }
            }
        }
    }
}

pub(super) fn dragon(s: &mut Site) {
    let yellow = [248, 181, 23];
    s.block(IRON, [0., 0., 666., 37.5], 8., 11.);
    for x in [-300., -225., -100., 100., 225., 300.] {
        s.taper(PALE, [x, 0., 8., 23.], -4., 9., [12., 33.]);
    }
    for (x, r, h) in [(-162.5, 62.5, 23.), (0., 100., 36.), (162.5, 62.5, 23.)] {
        let n = s.steps(36, 24, 12);
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|k| {
                let t = 2. * k as f32 / n as f32 - 1.;
                Vec3::new(x + r * t, 11. + h * (1. - t * t), 0.)
            });
            s.beam(yellow, a, b, 2.6);
            s.rod(RED, a + Vec3::Y * 1.8, a + Vec3::new(-2., 4., 0.), 0.8);
            if s.near() {
                s.rod(METAL, a, a.with_y(10.), 0.22);
            }
        }
    }
    s.beam(
        yellow,
        Vec3::new(222., 11., 0.),
        Vec3::new(269., 23., 0.),
        3.4,
    );
    s.taper(yellow, [275., 0., 26., 9.], 19., 28., [18., 7.]);
    s.block(RED, [288., 0., 15., 6.], 20., 22.);
    s.block(yellow, [288., 0., 17., 7.], 22., 25.);
    for side in SIDES {
        s.roundel(
            RED,
            [281., 3.6 * side],
            &[(0.9, 24.), (1.4, 25.), (0.7, 26.)],
        );
        s.beam(
            GOLD,
            Vec3::new(270., 27., side * 3.),
            Vec3::new(259., 34., side * 5.),
            1.1,
        );
        s.rod(
            yellow,
            Vec3::new(293., 23., side * 3.),
            Vec3::new(302., 26., side * 7.),
            0.48,
        );
    }
    for i in 0..24 {
        let tail = |j: usize| {
            let t = j as f32 / 24.;
            Vec3::new(-225. - 82. * t, 11. + 8. * t + 5. * (TAU * t).sin(), 0.)
        };
        s.beam(yellow, tail(i), tail(i + 1), 2.65 - i as f32 * 0.099);
    }
}

pub(super) fn london(s: &mut Site) {
    let street = s.phase == Some("street");
    let wide = street || s.phase == Some("great-arch");
    let width = if street { 14. } else { 11. };
    for i in 0..=20 {
        let x = (i as f32 - 10.) * 14.;
        if wide && i == 10 {
            continue;
        }
        s.taper(STONE, [x, 0., 7., 22.], -4., 4., [5., width]);
        if i == 20 {
            break;
        }
        if i == 5 && !street {
            s.block(OAK, [x + 7., 0., 14., width], 8., 9.);
        } else if i == 9 && wide {
            s.arch_bay(STONE, [x + 14., 0., 28., width], 3., 5., 9.);
        } else {
            s.arch_bay(STONE, [x + 7., 0., 14., width], 3., 4.5, 9.);
        }
        if street {
            for z in [-6.8, 6.8] {
                s.block(PALE, [x + 7., z, 14., 0.5], 9., 10.);
                if i % 3 == 0 {
                    s.roundel(STONE, [x, z], &[(1.7, 8.), (1.7, 12.), (0.3, 13.)]);
                }
            }
        }
    }
    if street {
        return;
    }
    // The chapel projects beyond the houses on the downstream side.
    s.block(PALE, [14., 7., 17., 9.], 8., 21.);
    s.taper(DARK, [14., 7., 18., 10.], 21., 27., [16., 0.4]);
    s.taper(DARK, [8., 7., 4., 4.], 23., 33., [0.2, 0.2]);
    for x in [9., 14., 19.] {
        s.block(GLASS, [x, 11.5, 1.6, 0.4], 13., 19.);
    }
    for i in 0..40 {
        let x = i as f32 * 7. - 136.5;
        if (10..=11).contains(&i) {
            continue;
        }
        for z in [-4., 4.] {
            if z > 0. && (17..=23).contains(&i) {
                continue;
            }
            let y = 16. + (i * 7 % 5) as f32;
            s.block(
                if i % 3 == 0 { BRICK } else { PALE },
                [x, z, 6.7, 4.5],
                9.,
                y,
            );
            s.taper(
                if i % 4 == 0 { DARK } else { TILE },
                [x, z, 7., 5.],
                y,
                y + 3.5,
                [0.35, 5.],
            );
            if s.near() {
                s.block(OAK, [x, z, 6.8, 4.7], y - 3.7, y - 3.3);
                for dx in [-1.5, 1.5] {
                    s.block(DARK, [x + dx, z, 1.2, 4.65], y - 2.8, y - 1.);
                }
            }
        }
    }
}

pub(super) fn avignon(s: &mut Site) {
    let early = s.phase == Some("timber");
    let ruin = s.phase == Some("remnant");
    for i in if ruin { 18..=22 } else { 0..=22 } {
        let x = (i as f32 - 11.) * 41.;
        s.taper(STONE, [x, 0., 10., 13.], -3., 5., [7., 6.]);
        if i == 22 {
            break;
        }
        if early {
            s.block(OAK, [x + 20.5, 0., 41., 5.], 13., 14.);
            for p in [x, x + 13.7, x + 27.3] {
                for z in [-2., 2.] {
                    s.block(OAK, [p, z, 1., 1.], -2., 13.);
                }
            }
        } else {
            s.arch_bay(PALE, [x + 20.5, 0., 41., 5.], 4., 8.5, 14.);
        }
        if s.near() {
            for z in [-2.4, 2.4] {
                s.block(
                    if early { OAK } else { STONE },
                    [x + 20.5, z, 41., 0.3],
                    14.,
                    15.,
                );
            }
        }
    }
    // Two superposed chapels at the second pier out from Avignon.
    let x = 369.;
    s.taper(STONE, [x, 4., 11., 10.], -2., 12., [8., 8.]);
    s.block(PALE, [x, 5., 8., 7.], 12., 19.);
    s.taper(TILE, [x, 5., 9., 8.], 19., 21., [8., 0.4]);
    s.turn(PALE, [x - 4., 5.], &[(3.4, 8.), (3.4, 18.), (0.2, 20.)]);
    s.block(STONE, [x + 3., 5., 1., 3.], 19., 23.);
    s.block(DARK, [x + 3., 5., 1.2, 1.3], 21., 22.5);
}
