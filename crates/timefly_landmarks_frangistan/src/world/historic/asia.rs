use super::*;

/// Chùa Cầu (Hội An).
pub(super) fn chua_cau(s: &mut Site) {
    for x in [-8., -3., 3., 8.] {
        s.block(STONE, [x, 2., 1.5, 5.], 0., 1.6);
    }
    s.with_finish(Finish::Timber, |s| {
        s.block(WOOD, [0., 2., 19., 4.], 1.5, 2.);
        for z in [0.2, 3.8] {
            for i in -3..=3 {
                s.block(RED, [3. * i as f32, z, 0.35, 0.35], 2., 4.5);
            }
            s.block(WOOD, [0., z, 18., 0.25], 2., 2.9);
        }
    });
    hip(s, TILE, [0., 2., 21., 5.5], 4.4, 6.);
    if s.phase == Some("shrine") {
        s.block([211, 153, 74], [0., -3., 8., 6.], 0., 5.2);
        hip(s, TILE, [0., -3., 10., 8.], 5.2, 8.);
    }
}

/// Trần Phú merchant houses (Hội An).
pub(super) fn hoi_an_merchants(s: &mut Site) {
    for i in 0..9 {
        let x = (i - 4) as f32 * 6.8;
        let high = s.phase == Some("shop") && i % 3 != 0;
        let h = if high { 7. } else { 4. };
        let c = if i % 3 == 0 { LIME } else { [216, 158, 63] };
        for z in [-11., 0., 11.] {
            let eave = if z == 11. { h } else { 4. };
            s.with_finish(Finish::Plaster, |s| s.block(c, [x, z, 6.6, 8.], 0., eave));
            hip(s, [124, 85, 61], [x, z, 6.8, 9.], eave, eave + 2.);
        }
        s.block(WOOD, [x - 2.5, 0., 1.4, 28.], 0., 3.);
        if s.near() {
            s.block(SHADE, [x, 15., 4.8, 0.35], 0., 3.);
            if high {
                s.block(WOOD, [x, 15.5, 6.6, 1.4], 3.5, 3.8);
                for dx in [-2., 0., 2.] {
                    s.block(WOOD, [x + dx, 15., 1.4, 0.4], 4.2, 6.3);
                }
            }
        }
    }
}

/// Wat Xieng Thong (Luang Prabang).
pub(super) fn wat_xieng_thong(s: &mut Site) {
    s.block(LIME, [0., -8., 30., 15.], 0., 1.);
    s.block(RED, [0., -8., 23., 10.], 1., 9.);
    // Timber porch under the deep eaves, with a gilded central doorway.
    s.block(GOLD, [11.6, -8., 0.4, 3.6], 1., 6.);
    s.block(SHADE, [11.9, -8., 0.3, 2.5], 1., 5.4);
    for z in [-14., -10., -6., -2.] {
        s.block(GOLD, [13., z, 0.5, 0.5], 1., 4.);
    }

    for (l, w, y) in [(31., 21., 2.), (29., 17., 5.), (26., 13., 8.)] {
        hip(s, [133, 66, 37], [0., -8., l, w], y, y + 4.);
        for sign in [-1., 1.] {
            s.beam(
                GOLD,
                Vec3::new(sign * l * 0.37, y + 4., -8.),
                Vec3::new(sign * l * 0.44, y + 5.5, -8.),
                0.2,
            );
        }
    }
    for i in -4..=4 {
        let h = 15. - (i as f32).abs() * 0.4;
        s.turn(GOLD, [i as f32 * 1.2, -8.], &[(0.45, 12.), (0., h)]);
    }
    if s.phase == Some("carriage") {
        s.block(GOLD, [-8., 17., 28., 13.], 0., 10.);
        for i in -3..=3 {
            let x = -8. + i as f32 * 3.6;
            s.block(RED, [x, 23.5, 2.7, 0.3], 1., 8.);
            s.block(GOLD, [x, 23.8, 0.8, 0.4], 1., 8.);
        }
        hip(s, [133, 66, 37], [-8., 17., 31., 17.], 9., 14.);
        hip(s, [133, 66, 37], [-8., 17., 25., 13.], 13., 18.);
    }
}

/// Haw Kham (Luang Prabang).
pub(super) fn haw_kham(s: &mut Site) {
    s.with_finish(Finish::Whitewash, |s| {
        s.block(WHITE, [0., 0., 68., 15.], 0., 7.);
        for x in [-26., 26.] {
            s.block(WHITE, [x, 0., 15., 41.], 0., 7.);
        }
    });
    if s.near() {
        for x in [-26., 26.] {
            for i in -2..=2 {
                s.block(WOOD, [x + 2.5 * i as f32, 20.5, 1.4, 0.35], 2., 5.8);
            }
        }
        for i in -4..=4 {
            s.block(WOOD, [i as f32 * 3.8, 7.5, 1.9, 0.4], 0., 5.5);
        }
    }
    hip(s, RED, [0., 0., 72., 18.], 7., 11.);
    for x in [-26., 26.] {
        s.with_finish(Finish::RoofTile, |s| {
            s.taper(RED, [x, 0., 18., 44.], 7., 11., [0.6, 35.]);
        });
    }
    for i in 0..3 {
        let a = i as f32;
        let l = 16. - a * 3.;
        s.taper(
            GOLD,
            [0., 0., l, l],
            10. + 2.5 * a,
            13. + 2.5 * a,
            [l * 0.5, l * 0.5],
        );
    }
    s.turn(GOLD, [0., 0.], &[(2., 18.), (0., 24.)]);
}

/// Nyatapola Temple (Bhaktapur).
pub(super) fn nyatapola(s: &mut Site) {
    for i in 0..5 {
        let a = i as f32;
        let l = 31. - a * 4.;
        s.with_finish(Finish::Brick, |s| {
            s.block(BRICK, [0., 0., l, l], 2. * a, 2. * a + 2.)
        });
        let roof = 18. - a * 2.6;
        let lo = 10. + a * 4.;
        s.block(WOOD, [0., 0., roof - 5., roof - 5.], lo, lo + 3.);
        s.with_finish(Finish::RoofTile, |s| {
            s.taper(
                TILE,
                [0., 0., roof, roof],
                lo + 2.5,
                lo + 4.,
                [roof * 0.55, roof * 0.55],
            )
        });
        for x in [-3., 3.] {
            s.turn(
                STONE,
                [x, l * 0.5 - 1.],
                &[(0.85, 2. * a + 2.), (0.55, 2. * a + 4.)],
            );
        }
    }
    for i in 0..25 {
        let a = i as f32;
        s.block(PALE, [0., 17. - 0.42 * a, 4., 0.5], 0., 0.4 * (a + 1.));
    }
    s.turn(GOLD, [0., 0.], &[(1., 30.), (0., 33.)]);
}

/// Palace of Fifty-five Windows (Bhaktapur).
pub(super) fn fifty_five_windows(s: &mut Site) {
    s.with_finish(Finish::Brick, |s| {
        court(s, BRICK, [0., 0., 62., 34.], 9., 0., 11.)
    });
    for z in [-13., 13.] {
        hip(s, TILE, [0., z, 65., 12.], 11., 14.);
    }
    for x in [-26., 26.] {
        s.with_finish(Finish::RoofTile, |s| {
            s.taper(TILE, [x, 0., 12., 26.], 11., 14., [0.5, 21.]);
        });
    }
    s.with_finish(Finish::Timber, |s| {
        for i in -5..=5 {
            let x = i as f32 * 4.8;
            s.block(WOOD, [x, 17., 2.8, 0.5], 0., 4.);
            s.block(SHADE, [x, 17.25, 2.2, 0.3], 0., 3.6);
        }
        s.block(WOOD, [0., 17.1, 60., 0.8], 7.5, 10.7);
        if s.near() {
            for i in -27..=27 {
                s.block(SHADE, [i as f32 * 1.05, 17.6, 0.76, 0.3], 8., 10.);
            }
        }
    });
    if s.phase == Some("gate") {
        for x in [-29., -24.] {
            s.block(GOLD, [x, 18., 1.5, 3.], 0., 11.);
        }
        s.taper(GOLD, [-26.5, 18., 9., 4.], 10., 16., [1., 1.]);
    }
}

/// Raj Mahal of Jaisalmer (Jaisalmer).
pub(super) fn jaisalmer_raj_mahal(s: &mut Site) {
    let palace = s.phase == Some("palace");
    let stone = [219, 167, 82];
    s.with_finish(Finish::Stone, |s| {
        court(s, stone, [0., 0., 48., 34.], 9., 0., 12.);
        for x in [-22., 22.] {
            s.turn(stone, [x, 16.], &[(7., 0.), (6., 11.), (6.8, 12.)]);
        }
        if palace {
            s.block(stone, [0., -10., 43., 13.], 12., 21.);
            for i in -3..=3 {
                let x = i as f32 * 4.5;
                s.block(SAND, [x, 17., 3.8, 2.], 6., 10.);
                s.block(SHADE, [x, 18., 2.8, 0.35], 6.4, 9.6);
                s.block(stone, [x, 17.8, 4.2, 2.4], 9.6, 10.);
            }

            for i in -3..=3 {
                let x = i as f32 * 6.;
                s.taper(SAND, [x, -17., 2., 2.], 12., 15., [4., 4.]);
                s.block(GOLD, [x, -17., 4., 4.], 15., 19.);
                if s.near() {
                    s.block(SHADE, [x, -19., 2.5, 0.4], 16., 18.);
                }
                s.turn(SAND, [x, -14.], &[(1.5, 21.), (1.5, 23.5)]);
                dome(s, stone, [x, -14.], 23.5, 2.5);
            }
        }
    });
}

/// Jain temple cluster (Jaisalmer).
pub(super) fn jaisalmer_jain(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        for (x, z, h) in [
            (-12., -7., 17.),
            (6., -8., 14.),
            (-4., 9., 15.),
            (13., 8., 12.),
        ] {
            s.block(SAND, [x, z, 14., 14.], 0., 5.);
            for i in 0..5 {
                let r = 6. - i as f32;
                let y = 5. + i as f32 * (h - 6.) / 5.;
                s.turn(
                    [222, 175, 100],
                    [x, z],
                    &[(r, y), (r - 1.2, y + (h - 6.) / 5.)],
                );
            }
            if s.near() {
                for j in 0..12 {
                    let p = Vec2::new(x, z) + radial(j, 12) * 5.;
                    s.turn(
                        SAND,
                        p.to_array(),
                        &[(1.4, 5.), (0.7, h * 0.6), (0., h * 0.75)],
                    );
                }
                s.block(SHADE, [x, z + 7., 2., 0.3], 0., 4.);
            }
            dome(s, GOLD, [x, z], h - 1., 1.);
        }
    });
}

/// Shilou Market Tower (Pingyao).
pub(super) fn pingyao_market_tower(s: &mut Site) {
    for z in [-4., 4.] {
        s.block(STONE, [0., z, 10., 3.], 0., 5.);
    }
    for i in 0..3 {
        let y = 5. + 4.5 * i as f32;
        let l = 14. - 2. * i as f32;
        s.block(RED, [0., 0., l - 4., l - 4.], y, y + 2.7);
        hip(s, [88, 124, 82], [0., 0., l, l], y + 2.5, y + 4.5);
    }
}

/// Rishengchang draft bank (Pingyao).
pub(super) fn rishengchang(s: &mut Site) {
    let bank = s.phase == Some("bank");
    for i in 0..if bank { 3 } else { 1 } {
        let x = -21. + 21. * i as f32;
        s.with_finish(Finish::Brick, |s| {
            court(s, [134, 129, 119], [x, 0., 21., 22.], 4., 0., 4.)
        });
        for z in [-9., 9.] {
            hip(s, DARK, [x, z, 21., 5.], 4., 6.);
        }
        let y = if bank && i == 2 { 7. } else { 4. };
        s.block(RED, [x + 8., 0., 5., 15.], 0., y);
        s.with_finish(Finish::RoofTile, |s| {
            s.taper(DARK, [x + 8., 0., 6., 16.], y, y + 2., [0.4, 15.]);
        });
    }
}

/// Cheomseongdae (Gyeongju).
pub(super) fn cheomseongdae(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.block(PALE, [0., 0., 5.7, 5.7], 0., crate::models::GROUND_TOP_M);
        s.turn(
            STONE,
            [0., 0.],
            &[
                (2.55, crate::models::GROUND_TOP_M),
                (1.95, 3.5),
                (1.55, 6.3),
                (1.5, 8.4),
            ],
        );
        court(s, PALE, [0., 0., 3.8, 3.8], 0.6, 8.4, 9.17);
    });
    s.block(SHADE, [0., 1.78, 0.95, 0.22], 4., 5.);
}

/// Hwangnyongsa (Gyeongju).
pub(super) fn hwangnyongsa(s: &mut Site) {
    let ruins = s.phase == Some("footings");
    s.block(STONE, [41., 0., 41., 81.], 0., 1.8);
    if !ruins {
        s.with_finish(Finish::Timber, |s| {
            s.block(RED, [41., 0., 31., 68.], 1.8, 11.);
        });
        s.taper(DARK, [41., 0., 37., 74.], 11., 18., [3., 60.]);
    }
    if s.phase == Some("hall") {
        return;
    }
    s.block(PALE, [-18., 0., 34., 34.], 0., 1.2);
    if ruins {
        for i in -3..=3 {
            for j in -3..=3 {
                s.block(
                    STONE,
                    [-18. + i as f32 * 4., j as f32 * 4., 1.6, 1.6],
                    1.2,
                    1.8,
                );
            }
        }
        return;
    }
    for i in 0..9 {
        let a = i as f32;
        let y = 1.2 + a * 7.;
        let l = 34. - 2.6 * a;
        s.with_finish(Finish::Timber, |s| {
            s.block(RED, [-18., 0., l - 6., l - 6.], y, y + 5.)
        });
        s.taper(DARK, [-18., 0., l, l], y + 4.5, y + 7., [l * 0.6, l * 0.6]);
    }
    s.turn(GOLD, [-18., 0.], &[(2., 64.), (0., 80.)]);
}

/// Daereungwon royal tombs (Gyeongju).
pub(super) fn daereungwon(s: &mut Site) {
    let n = if s.phase == Some("royal") { 5 } else { 3 };
    for (x, z, r, h) in [
        (-64., -35., 28., 14.),
        (-51., 28., 30., 13.),
        (8., 40., 25., 11.),
        (20., -22., 37., 22.),
        (62., -17., 33., 20.),
    ]
    .into_iter()
    .take(n)
    {
        s.turn(
            GRASS,
            [x, z],
            &[(r, 0.), (0.85 * r, 0.48 * h), (0.55 * r, 0.87 * h), (0., h)],
        );
    }
}
