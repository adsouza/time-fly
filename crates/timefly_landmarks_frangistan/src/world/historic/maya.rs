use super::*;

/// Pyramid of the Magician (Uxmal).
pub(super) fn uxmal_magician(s: &mut Site) {
    let early = s.phase == Some("early");
    let ruin = s.phase == Some("ruin");
    let n = if early { 4 } else { 9 };
    let stone = if matches!(s.phase, Some("early" | "puuc")) {
        [190, 99, 70]
    } else {
        PALE
    };
    s.with_finish(Finish::Stone, |s| {
        for i in 0..n {
            let a = i as f32;
            let r = if early { 22. } else { 34. } - a * 2.6;
            let sides = s.steps(40, 24, 12);
            let ring: Vec<_> = (0..sides)
                .map(|j| radial(j, sides) * Vec2::new(r, 0.72 * r))
                .collect();
            s.polygon(stone, &ring, a * 3., a * 3. + 3.);
            for j in 0..3 {
                let b = j as f32;
                for sign in [-1., 1.] {
                    s.block(
                        PALE,
                        [0., sign * (0.72 * r + 3. - b * 0.64), 9., 6.5],
                        3. * a,
                        3. * a + b + 1.,
                    );
                }
            }
        }
        let h = if early {
            16.
        } else if ruin {
            32.
        } else {
            35.
        };
        s.block(stone, [0., 0., 19., 9.], n as f32 * 3., h);
        s.block(SHADE, [0., -4.5, 3., 0.5], n as f32 * 3., h - 1.);
    });
}

/// Governor’s Palace (Uxmal).
pub(super) fn uxmal_governor(s: &mut Site) {
    let abandoned = s.phase == Some("stone");
    s.with_finish(Finish::Stone, |s| {
        s.taper(STONE, [0., 0., 146., 74.], 0., 11., [126., 52.]);
        for (x, l) in [(-40., 18.), (0., 55.), (40., 18.)] {
            s.block(PALE, [x, 0., l, 12.], 11., 16.);
            s.block(
                SAND,
                [x, 0., l + 1., 13.],
                16.,
                if abandoned { 19. } else { 20. },
            );
            let bays = if x == 0. { 9 } else { 3 };
            for i in 0..bays {
                let u = x + (i as f32 + 0.5) * l / bays as f32 - l * 0.5;
                s.block(SHADE, [u, 6., 2.5, 0.4], 11., 15.);
                if s.near() {
                    s.block(STONE, [u, 6.6, 3.2, 0.6], 16.5, 18.5);
                }
            }
        }
    });
}

/// Palace of Palenque (Palenque).
pub(super) fn palenque_palace(s: &mut Site) {
    let ruin = s.phase == Some("ruin");
    let c = if matches!(s.phase, Some("pakal" | "tower")) {
        RED
    } else {
        PALE
    };
    s.with_finish(Finish::Stone, |s| {
        s.taper(STONE, [0., 0., 93., 77.], 0., 8., [85., 69.]);
        for x in [-20., 20.] {
            for z in [-16., 16.] {
                court(s, c, [x, z, 39., 31.], 5., 8., if ruin { 11. } else { 13. });
                if !ruin {
                    for dz in [-13., 13.] {
                        s.taper(LIME, [x, z + dz, 39., 6.], 13., 15., [37., 3.]);
                    }
                }
            }
        }
        if s.phase == Some("pakal") {
            return;
        }
        for i in 0..4 {
            let y = 8. + 3.5 * i as f32;
            s.block(PALE, [-8., -8., 10., 10.], y, y + 0.5);
            for x in [-11., -5.] {
                for z in [-11., -5.] {
                    s.block(c, [x, z, 2., 2.], y + 0.5, y + 3.5);
                }
            }
        }
        if !ruin {
            s.taper(PALE, [-8., -8., 11., 11.], 22., 26., [5., 5.]);
        }
    });
}

/// Temple of the Cross (Palenque).
pub(super) fn palenque_cross(s: &mut Site) {
    let intact = s.phase == Some("sanctuary");
    for i in 0..6 {
        let a = i as f32;
        s.block(
            STONE,
            [0., 0., 52. - 5. * a, 44. - 5. * a],
            a * 2.,
            a * 2. + 2.,
        );
    }
    s.block(if intact { RED } else { PALE }, [0., 0., 21., 9.], 12., 17.);
    s.taper(PALE, [0., 0., 22., 10.], 17., 18., [17., 5.]);
    for i in 0..24 {
        let a = i as f32;
        s.block(PALE, [0., 24. - a * 0.7, 6., 1.6], 0., (a + 1.) * 0.5);
    }
    for x in [-6., 0., 6.] {
        s.block(SHADE, [x, 4.5, 2.5, 0.35], 12., 16.);
    }
    if intact {
        for i in -4..=4 {
            s.block(LIME, [i as f32 * 1.8, 0., 1., 1.5], 18., 21.);
        }
        s.block(LIME, [0., 0., 17., 1.5], 21., 22.);
    }
}

/// Central Acropolis (Tikal).
pub(super) fn tikal_central_acropolis(s: &mut Site) {
    let early = s.phase == Some("palace");
    let overgrown = s.phase == Some("ruin");
    let active = s.phase == Some("courts");
    let stone = if overgrown { [109, 126, 72] } else { PALE };
    s.with_finish(Finish::Stone, |s| {
        for i in -1..=1 {
            for z in [-21., 21.] {
                if early && (i != 0 || z > 0.) {
                    continue;
                }
                let x = i as f32 * 63.;
                let h = if early {
                    5.
                } else if i == 0 {
                    9.
                } else {
                    6.
                };
                s.taper(stone, [x, z, 63., 42.], 0., h, [57., 38.]);
                court(
                    s,
                    stone,
                    [x, z, 54., 35.],
                    7.,
                    h,
                    h + if overgrown { 3. } else { 6. },
                );
                if active {
                    s.block(RED, [x, z - 14., 45., 7.], h + 6., h + 10.);
                    for j in -3..=3 {
                        s.block(
                            SHADE,
                            [x + j as f32 * 6., z - 10.5, 2., 0.4],
                            h + 6.,
                            h + 9.,
                        );
                    }
                }
            }
        }
    });
}

/// Group G (Tikal).
pub(super) fn tikal_group_g(s: &mut Site) {
    let intact = s.phase == Some("palace");
    let h = if intact { 7. } else { 5. };
    court(s, PALE, [0., 0., 113., 60.], 9., 0., h);
    if intact {
        for x in [-11., 11.] {
            s.block(LIME, [x, -25., 20., 9.], 7., 12.);
        }
        for i in -6..=6 {
            for z in [-21., 21.] {
                s.block(SHADE, [i as f32 * 7., z, 2.4, 0.5], 0., 4.);
            }
        }
    }
}
