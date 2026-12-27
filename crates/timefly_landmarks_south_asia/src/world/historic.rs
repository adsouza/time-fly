//! Dated monuments and residential ensembles of historic towns in South Asia.
use super::*;
use timefly_landmarks_kit::world::historic::{GOLD, SAND, SHADE, WOOD, court, dome, hip};

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "nyatapola" => nyatapola(s),
        "fifty-five-windows" => fifty_five_windows(s),
        "jaisalmer-raj-mahal" => jaisalmer_raj_mahal(s),
        "jaisalmer-jain" => jaisalmer_jain(s),
        _ => return None,
    }
    Some(())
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
