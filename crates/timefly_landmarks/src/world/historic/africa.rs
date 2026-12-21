use super::*;

/// Djenné market quarter (Djenné).
pub(super) fn djenne_market(s: &mut Site) {
    let late = s.phase == Some("porches");
    let earth = [178, 119, 76];
    s.with_finish(Finish::Plaster, |s| {
        for i in -2..=2 {
            let x = i as f32 * 17.;
            s.block(SAND, [x, 0., 17., 44.], 0., 0.9);
            court(s, earth, [x, -3., 16.6, 27.], 5., 0.9, 5.);
            if !late {
                continue;
            }
            s.block(earth, [x, 8., 16.6, 6.], 5., 8.);
            s.block(SHADE, [x, 11., 2., 0.6], 1., 4.);
            s.block(earth, [x, 12., 6., 4.], 4., 5.);
            for dx in [-7., -2.5, 2.5, 7.] {
                s.taper(earth, [x + dx, 11.6, 2., 4.5], 0.9, 10., [0.5, 0.6]);
                if s.near() {
                    for y in [3., 5., 7.] {
                        s.block(WOOD, [x + dx, 13., 0.28, 3.], y, y + 0.3);
                    }
                }
            }
        }
    });
}

/// Old Fort of Zanzibar (Stone Town).
pub(super) fn zanzibar_old_fort(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        let ochre = [161, 122, 82];
        court(s, ochre, [0., 0., 78., 51.], 3., 0., 8.);
        for x in [-38., 38.] {
            for z in [-24., 24.] {
                s.turn(ochre, [x, z], &[(6., 0.), (5.5, 10.), (6., 11.)]);
            }
        }
        if s.near() {
            for z in [-24., 24.] {
                for i in -10..=10 {
                    s.block(ochre, [i as f32 * 3.3, z, 1.7, 2.], 8., 9.);
                }
            }
        }
        if s.phase == Some("stage") {
            for i in 0..5 {
                let a = i as f32;
                s.block(
                    PALE,
                    [29. - 2. * a, 0., 2., 29. - a * 2.],
                    0.,
                    4. - 0.65 * a,
                );
            }
        }
    });
}

/// House of Wonders (Stone Town).
pub(super) fn beit_al_ajaib(s: &mut Site) {
    let damaged = s.phase == Some("collapse");
    s.with_finish(Finish::Whitewash, |s| {
        s.block(WHITE, [0., -5., 40., 25.], 0., 17.);
        if !damaged {
            s.block(WHITE, [0., 9., 40., 5.], 0., 17.);
            for i in -4..=4 {
                for y in [0.5, 6., 11.5] {
                    s.block([65, 103, 97], [i as f32 * 4.3, 11.5, 1.7, 0.3], y, y + 3.9);
                }
            }

            for i in 0..3 {
                gallery(s, LIME, [0., 14., 46., 5.], i as f32 * 5.5, 5.5, 12);
            }
        }
    });
    let (z, width) = if damaged { (-5., 26.) } else { (-0.5, 35.) };
    s.block([135, 130, 120], [0., z, 46., width], 16.5, 18.);
    if s.phase == Some("clock") {
        s.with_finish(Finish::Whitewash, |s| {
            s.block(WHITE, [0., 13., 7., 8.], 0., 27.);
        });
        s.block(SHADE, [0., 17., 4., 0.3], 21., 25.);
        s.block([246, 237, 198], [0., 17.2, 3., 0.2], 21.5, 24.5);
        hip(s, DARK, [0., 13., 9., 10.], 27., 30.);
    }
}

/// Jugol courtyard houses (Harar Jugol).
pub(super) fn harar_jugol(s: &mut Site) {
    s.with_finish(Finish::Whitewash, |s| {
        for x in [-21., 0., 21.] {
            for z in [-12., 12.] {
                court(s, LIME, [x, z, 20., 20.], 1., 0., 3.);
                s.block(WHITE, [x, z - 5., 18., 9.], 0., 6.);
                s.block([66, 138, 138], [x, z + 10., 2., 0.3], 0., 2.6);
            }
        }
    });
    if s.phase == Some("merchant") {
        s.block([193, 168, 114], [0., -16., 18., 10.], 6., 10.);
        s.with_finish(Finish::Timber, |s| {
            gallery(s, WOOD, [0., -9., 19., 4.], 6., 4., 7)
        });
        hip(s, [128, 114, 88], [0., -14., 21., 17.], 10., 13.);
    }
}

/// Nossa Senhora do Baluarte (Ilha de Moçambique).
pub(super) fn baluarte_chapel(s: &mut Site) {
    s.with_finish(Finish::Whitewash, |s| {
        s.block(WHITE, [2., 0., 13., 9.], 0., 5.);
        s.taper(WHITE, [2., 0., 14., 10.], 5., 8., [14., 2.]);
        for z in [-4., 0., 4.] {
            s.block(LIME, [-8., z, 0.8, 0.8], 0., 4.);
        }
        s.block(LIME, [-6., 0., 6., 10.], 4., 4.5);
        s.block(WHITE, [7., 0., 3., 3.], 6., 9.);
    });
}

/// Fort São Sebastião (Ilha de Moçambique).
pub(super) fn sao_sebastiao(s: &mut Site) {
    let fort = s.phase == Some("garrison");
    let h = if fort { 10. } else { 3. };
    s.with_finish(Finish::Stone, |s| {
        court(s, STONE, [0., 0., 158., 98.], 9., 0., h);
        for x in [-76., 76.] {
            for z in [-46., 46.] {
                let p = Vec2::new(x, z);
                s.polygon(
                    SAND,
                    &[
                        p + Vec2::X * 24.,
                        p + Vec2::Y * 23.,
                        p - Vec2::X * 24.,
                        p - Vec2::Y * 23.,
                    ],
                    0.,
                    h + 1.,
                );
            }
        }
    });
    if fort {
        for z in [-32., 32.] {
            s.block(LIME, [0., z, 116., 14.], 0., 9.);
            hip(s, TILE, [0., z, 118., 16.], 9., 13.);
        }
    }
}

/// Saint-Louis Cathedral (Saint-Louis).
pub(super) fn saint_louis_cathedral(s: &mut Site) {
    s.block([216, 168, 118], [0., 0., 37., 18.], 0., 10.);
    for z in [-9., 9.] {
        for i in -2..=3 {
            let x = i as f32 * 4.8;
            s.block(LIME, [x, z, 2.4, 0.45], 1., 8.);
            s.block(SHADE, [x, z * 1.025, 1.7, 0.24], 1.6, 7.6);
        }
    }
    hip(s, RED, [0., 0., 39., 20.], 10., 14.);
    for z in [-8., 8.] {
        s.block(LIME, [-17., z, 7., 6.], 0., 15.);
        s.block(SHADE, [-20.5, z, 0.25, 2.], 11., 14.);
        s.taper(TILE, [-17., z, 8., 7.], 15., 18., [1., 1.]);
    }
    for i in -2..=2 {
        s.block(WHITE, [-20., 3. * i as f32, 1., 1.], 0., 9.);
    }
    s.block(LIME, [-19., 0., 5., 14.], 9., 10.);
}

/// Pont Faidherbe (Saint-Louis).
pub(super) fn pont_faidherbe(s: &mut Site) {
    if s.phase == Some("pontoon") {
        s.block(WOOD, [0., 0., 507., 4.], 1.5, 2.);
        for i in 0..40 {
            s.block(DARK, [(i as f32 - 19.5) * 8.75, 0., 3., 7.], 0., 1.5);
        }
        return;
    }
    s.block(DARK, [0., 0., 507.35, 10.5], 4., 5.);
    let mut x = -253.675;
    for span in [36.55, 42.95, 78.26, 78.26, 78.26, 78.26, 78.26, 36.55] {
        s.block(STONE, [x, 0., 4., 12.], -2., 4.);
        let n = s.steps(16, 10, 6);
        for z in [-5., 5.] {
            let p = |i: usize| {
                let t = i as f32 / n as f32;
                Vec3::new(x + t * span, 5. + span * 0.125 * (t * PI).sin(), z)
            };
            for i in 0..n {
                s.beam(METAL, p(i), p(i + 1), 0.3);
                if i > 0 {
                    s.beam(METAL, p(i), Vec3::new(p(i).x, 5., z), 0.16);
                }
            }
        }
        x += span;
    }
    s.block(STONE, [x, 0., 4., 12.], -2., 4.);
}

/// Lamu Fort (Lamu Old Town).
pub(super) fn lamu_fort(s: &mut Site) {
    let h = if s.phase == Some("base") { 5. } else { 12. };
    s.with_finish(Finish::Stone, |s| {
        court(s, SAND, [0., 0., 44., 38.], 8., 0., h - 1.);
        for x in [-21., 21.] {
            for z in [-18., 18.] {
                s.turn(SAND, [x, z], &[(5., 0.), (4., h)]);
            }
        }
        s.block(SHADE, [0., 19., 4., 0.5], 0., 4.);
    });
}

/// Lamu waterfront houses (Lamu Old Town).
pub(super) fn lamu_waterfront(s: &mut Site) {
    for i in -2..=2 {
        let x = i as f32 * 15.;
        s.with_finish(Finish::Whitewash, |s| {
            court(s, LIME, [x, -2., 14.6, 29.], 4., 0., 7.)
        });
        s.with_finish(Finish::Timber, |s| {
            s.block(WOOD, [x, 12.6, 2., 0.5], 0., 3.);
        });
        if s.phase == Some("verandas") {
            s.block(WHITE, [x, 8., 14.6, 9.], 7., 10.);
            s.with_finish(Finish::Timber, |s| {
                for y in [0., 3.5, 7.] {
                    gallery(s, WOOD, [x, 14.5, 14., 4.], y, 3.5, 5);
                }
            });
            s.block(SAND, [x, 10., 15., 14.], 10.5, 11.);
        }
    }
}
