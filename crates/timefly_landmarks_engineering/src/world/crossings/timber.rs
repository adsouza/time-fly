use super::*;

pub(super) fn golden(s: &mut Site) {
    let walk = |t: f32| {
        let a = 2.4 * (t - 0.5);
        Vec3::new(62.5 * a.sin(), 18., 62.5 * (0.68 - a.cos()))
    };
    s.roadway(GOLD, [5., 1.], s.steps(64, 32, 16), walk);
    for i in 0..=8 {
        let p = walk(i as f32 / 8.);
        s.roundel(IRON, [p.x, p.z], &[(0.93, -4.), (0.75, 15.), (2.1, 17.1)]);
    }
    let granite = [149, 149, 132];
    for side in SIDES {
        let p = walk(0.5 + side * 0.19);
        // Each wrist flares into a palm. Fingers curl up behind
        // the balustrade, with the opposing thumb on the near side.
        s.loft(
            granite,
            p + Vec3::new(side * 5., -21., -3.),
            p - Vec3::Y * 4.,
            Vec2::new(10., 8.),
        );
        s.turn(
            granite,
            [p.x, p.z],
            &[(4., 10.), (7.8, 14.), (7., 16.), (4., 17.)],
        );
        for (i, h) in [9., 12., 11., 8.].into_iter().enumerate() {
            let d = i as f32 - 1.5;
            let base = p + Vec3::new(side * d * 3.1, -3., -3. + 1.35 * d);
            let knuckle = base + Vec3::new(side * d * 0.7, h * 0.61, -2.6);
            let tip = base + Vec3::new(side * d * 1.1, h, -1.35);
            s.beam(granite, base, knuckle, 1.7);
            s.beam(granite, knuckle, tip, 1.43);
            s.dome_on(granite, [tip.x, tip.z], tip.y - 0.15, 1.43, 1.7);
            if s.full() {
                s.rod(STONE, knuckle, knuckle + Vec3::Y * 0.25, 1.74);
            }
        }
        let thumb = p + Vec3::new(-side * 7., 3., 3.8);
        s.beam(granite, p + Vec3::new(-side * 2., -4., 4.), thumb, 2.);
        s.dome_on(granite, [thumb.x, thumb.z], thumb.y, 2., 2.);
    }
}

pub(super) fn kintai(s: &mut Site) {
    for i in -2_i32..=2 {
        let x = i as f32 * 38.;
        let rise = if i.abs() == 2 { 1.4 } else { 4.5 };
        let span = |t: f32| Vec3::new(x + 38. * (t - 0.5), 5. + rise * (4. * t * (1. - t)), 0.);
        let n = s.steps(24, 16, 8);
        s.roadway([188, 135, 77], [5., 0.4], n, span);
        for side in SIDES {
            let z = side * 2.;
            s.lattice(OAK, 0.19, n, |t| {
                let p = span(t) + Vec3::Z * z;
                [p - Vec3::Y * 0.4, p - Vec3::Y * (2.6 - 5. * t * (1. - t))]
            });
        }
        if i.abs() == 2 {
            for u in [0.2, 0.5, 0.8] {
                let p = span(u);
                for side in SIDES {
                    s.block(OAK, [p.x, side * 2., 0.7, 0.7], -2., p.y);
                }
            }
        }
    }
    for i in [-3., -1., 1., 3.] {
        s.taper(STONE, [19. * i, 0., 6., 12.], -2., 4.8, [3., 6.]);
    }
}

pub(super) fn chengyang(s: &mut Site) {
    s.block(OAK, [0., 0., 65., 4.], 5., 6.);
    s.taper(DARK, [0., 0., 65., 5.5], 9., 10.6, [65., 0.4]);
    for side in SIDES {
        s.colonnade(OAK, [0., side * 1.85, 64.], 6., 9., 32, 0.25);
        s.block(OAK, [0., side * 1.85, 65., 0.22], 6.7, 7.1);
    }
    for i in -2_i32..=2 {
        let x = i as f32 * 14.;
        s.taper(STONE, [x, 0., 4., 8.], -3., 3., [3.4, 6.]);
        for j in 0..4 {
            s.block(
                OAK,
                [x, 0., 4. + j as f32 * 1.8, 4.],
                3. + j as f32 * 0.5,
                3.5 + j as f32 * 0.5,
            );
        }
        for j in 0..if i == 0 { 4 } else { 3 } {
            let w = 8. - j as f32 * 1.15;
            s.pavilion([x, 0., w, w * 0.82], 9. + j as f32 * 1.8, 1.65, DARK);
        }
    }
}

pub(super) fn grass(s: &mut Site) {
    let straw = [185, 144, 76];
    let sag = |t: f32| Vec3::new(28. * t - 14., 17. - 10. * t * (1. - t), 0.);
    let n = s.steps(96, 32, 12);
    s.roadway(straw, [1.2, 0.18], n, sag);
    for side in SIDES {
        s.taper(STONE, [side * 15., 0., 3.5, 4.], -3., 17., [2.5, 2.8]);
        for z in SIDES {
            s.block(STONE, [side * 14.6, z, 0.9, 0.9], 17., 18.7);
        }
        for y in [-0.18, 1.] {
            for strand in 0..s.steps(3, 1, 1) {
                let rope = |j: usize| {
                    let t = j as f32 / n as f32;
                    let angle = TAU * (t * 14. + strand as f32 / 3.);
                    sag(t)
                        + Vec3::new(
                            0.,
                            y + 0.054 * angle.sin(),
                            side * (0.68 + y * 0.2) + 0.054 * angle.cos(),
                        )
                };
                for i in 0..n {
                    s.rod(
                        if strand == 0 { OAK } else { straw },
                        rope(i),
                        rope(i + 1),
                        0.071,
                    );
                }
            }
        }
        if s.near() {
            for i in 0..48 {
                let p = sag(i as f32 / 48.);
                s.rod(
                    straw,
                    p + Vec3::Z * (side * 0.6),
                    p + Vec3::new(0.25, 1., side * 0.85),
                    0.037,
                );
            }
        }
    }
}
