use super::*;

pub(super) fn porto(s: &mut Site) {
    s.block(IRON, [0., 0., 395., 8.], 58., 60.);
    let lower = s.phase != Some("upper");
    if lower {
        s.block(IRON, [0., 0., 174., 8.], 9., 10.5);
    }
    for side in SIDES {
        let arch = |t: f32| {
            let p = Vec3::new(86. * t, 54. - 49. * t * t, side * (4. + 3. * t * t));
            [p, p + Vec3::Y * (3. + 5. * t * t)]
        };
        s.lattice(IRON, 0.55, s.steps(48, 24, 12), |t| arch(2. * t - 1.));
        s.lattice(IRON, 0.42, s.steps(72, 36, 18), |t| {
            let p = Vec3::new(395. * (t - 0.5), 58., 4. * side);
            [p, p - Vec3::Y * 3.]
        });
        s.taper(STONE, [side * 86., 0., 12., 21.], -4., 10., [8., 16.]);
        for x in [86., 134., 182.] {
            for z in SIDES {
                s.lattice(IRON, 0.52, 8, |t| {
                    let p = Vec3::new(side * x, 8. + 50. * t, z * (7. - 3. * t));
                    [p - Vec3::X * 2., p + Vec3::X * 2.]
                });
            }
            s.block(STONE, [x * side, 0., 9., 17.], -2., 9.);
        }
        for i in -3..=3 {
            let [p, q] = arch(i as f32 / 4.);
            if lower {
                s.beam(IRON, p, Vec3::new(p.x, 10., 4. * side), 0.36);
            }
            s.beam(IRON, q, Vec3::new(q.x, 58., 4. * side), 0.46);
        }
    }
}

pub(super) fn falls(s: &mut Site) {
    let green = [75, 107, 101];
    s.block(IRON, [0., 0., 198., 10.], 126., 128.);
    for side in SIDES {
        s.lattice(green, 0.55, s.steps(28, 20, 12), |u| {
            let t = 2. * u - 1.;
            [
                Vec3::new(t * 78., 118. - 34. * t * t, side * (5. + 5. * t * t)),
                Vec3::new(t * 78., 126., side * 5.),
            ]
        });
        for z in [-5., 5.] {
            s.lattice(green, 0.36, 6, |t| {
                let p = Vec3::new(side * (78. + 21. * t), 126., z);
                [p, p - Vec3::Y * 4.]
            });
        }
        // Bring the footings down to the gorge even if the local terrain
        // does not resolve the near-vertical rock on either side.
        s.taper(
            [107, 91, 78],
            [side * 89., 0., 34., 32.],
            -4.,
            78.,
            [28., 26.],
        );
        s.taper(STONE, [side * 79., 0., 10., 25.], 73., 86., [7., 22.]);
        s.block(STONE, [side * 97., 0., 5., 12.], 77., 126.);
        s.block(METAL, [0., side * 0.6 - 2., 198., 0.17], 128., 128.2);
    }
}

pub(super) fn gateshead(s: &mut Site) {
    // The two bows share a hinge axis. Show the pedestrian position.
    let bow = |t: f32| 4. * t * (1. - t);
    let walk = |t: f32| Vec3::new(126. * t - 63., 5. + 4. * bow(t), 31. * bow(t));
    let rib = |t: f32| Vec3::new(126. * t - 63., 5. + 45. * bow(t), -14. * bow(t));
    let n = s.steps(40, 24, 12);
    s.roadway(WHITE, [8., 1.3], n, walk);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|j| rib(j as f32 / n as f32));
        s.beam(WHITE, a, b, 1.4);
    }
    for i in 1..18 {
        let t = i as f32 / 18.;
        s.rod(METAL, walk(t), rib(t), 0.14);
    }
    for x in [-63., 63.] {
        s.turn(PALE, [x, 0.], &[(7., -3.), (6., 6.)]);
    }
}

pub(super) fn brasilia(s: &mut Site, ends: Option<[f32; 2]>) {
    s.block(METAL, [0., 0., 720., 24.], 18., 21.);
    for (side, end) in SIDES.into_iter().zip(ends.unwrap_or([5.; 2])) {
        let ramp = |t: f32| Vec3::new(side * (360. + 240. * t), 21. + (end - 21.) * t, 0.);
        s.roadway(METAL, [24., 3.], 12, |t| {
            ramp(if side < 0. { 1. - t } else { t })
        });
        for i in 1..=3 {
            let p = ramp(i as f32 / 4.);
            s.block(STONE, [p.x, 0., 5., 15.], -4., p.y - 2.);
        }
    }
    for (x, side) in [(-240., 1.), (0., -1.), (240., 1.)] {
        let rib = |t: f32| Vec3::new(x + 120. * t, 61. - 57. * t * t, side * t * 23.);
        let n = s.steps(36, 24, 12);
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|j| rib(2. * j as f32 / n as f32 - 1.));
            s.beam(WHITE, a, b, 2.8);
        }
        for i in -7..=7 {
            let t = i as f32 / 10.;
            for z in SIDES {
                s.rod(WHITE, rib(t), Vec3::new(x + t * 141., 21., z * 11.7), 0.2);
            }
        }
    }
    for (x, z) in [(-360., -23.), (-120., 23.), (120., -23.), (360., 23.)] {
        s.taper(PALE, [x, z, 18., 18.], -5., 7., [11., 10.]);
        s.beam(PALE, Vec3::new(x, 4., z), Vec3::new(x, 18., 0.), 3.);
    }
}

pub(super) fn vizcaya(s: &mut Site) {
    let rust = [132, 56, 43];
    for side in SIDES {
        let x = side * 80.;
        for z in [-5., 5.] {
            s.lattice(rust, 0.5, 12, |t| {
                let p = Vec3::new(x, 61. * t, z);
                [p - Vec3::X * (5. - 4. * t), p + Vec3::X * (5. - 4. * t)]
            });
            s.beam(
                rust,
                Vec3::new(x, 61., z),
                Vec3::new(side * 129., 1., z),
                0.24,
            );
        }
        for h in [13., 30., 45., 60.] {
            s.block(rust, [x, 0., 2., 11.], h, h + 1.);
        }
        s.block(STONE, [x, 0., 14., 15.], -3., 2.);
    }
    if s.phase == Some("gap") {
        return;
    }
    s.block(rust, [0., 0., 160., 10.], 45., 46.);
    for z in [-5., 5.] {
        s.lattice(rust, 0.3, 32, |t| {
            [
                Vec3::new(160. * t - 80., 46., z),
                Vec3::new(160. * t - 80., 50., z),
            ]
        });
        let cable = |x: f32| Vec3::new(x, 51. + 10. * (x / 80.).powi(2), z);
        for i in -10..10 {
            let x = i as f32 * 8.;
            s.rod(IRON, cable(x), cable(x + 8.), 0.2);
            s.rod(IRON, cable(x), Vec3::new(x, 50., z), 0.11);
        }
        for x in [-7., 7.] {
            for u in [-10., 0., 10.] {
                s.rod(IRON, Vec3::new(x, 3., z), Vec3::new(u, 45., z), 0.11);
            }
        }
        s.block(GLASS, [0., z, 16., 2.], 3., 6.);
    }
    s.block(rust, [0., 0., 18., 13.], 2., 3.);
}
pub(super) fn sao_paulo(s: &mut Site) {
    for side in SIDES {
        let leg = |y: f32| Vec3::new(0., y, side * (y - 64.) * 0.53);
        s.loft(PALE, leg(-3.), leg(138.), Vec2::new(9., 6.));
        let road = |t: f32| Vec3::new(370. * t, 22. + 6. * side, side * 122. * t + 115. * t * t);
        s.roadway(METAL, [16., 2.5], s.steps(72, 48, 24), |t| {
            road(2. * t - 1.)
        });
        for end in SIDES {
            for i in 1..=18 {
                let t = i as f32 / 18.;
                s.rod(
                    GOLD,
                    leg(77. + 60. * t),
                    road(end * (0.04 + t * 0.45)),
                    0.24,
                );
            }
            for t in [0.5, 0.68, 0.86, 1.] {
                let p = road(end * t);
                s.block(PALE, [p.x, p.z, 5., 9.], -3., p.y - 2.);
            }
        }
    }
    s.block(STONE, [0., 0., 16., 79.], -2., 4.);
}
