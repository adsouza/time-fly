//! Dated monuments and residential ensembles of historic towns in East Asia.
use super::*;
use timefly_landmarks_kit::world::historic::{GOLD, SHADE, court, hip};

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "pingyao-market-tower" => pingyao_market_tower(s),
        "rishengchang" => rishengchang(s),
        "cheomseongdae" => cheomseongdae(s),
        "hwangnyongsa" => hwangnyongsa(s),
        "daereungwon" => daereungwon(s),
        _ => return None,
    }
    Some(())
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
