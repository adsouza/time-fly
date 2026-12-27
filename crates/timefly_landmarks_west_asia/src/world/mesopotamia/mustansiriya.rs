//! The Mustansiriya Madrasah on the Tigris in Baghdad (1233 CE).
use super::*;

/// Baghdad's yellow baked brick.
const YELLOW_BRICK: Colour = [194, 160, 110];

/// The Mustansiriya, opened 6 April 1233: a two-storey college about 106 × 50 m round a long
/// court, its portal on the north-east front and its river front on the Tigris, an iwan rising
/// in the middle of each short side. Model x runs along the river, −z towards the street.
pub(super) fn mustansiriya(s: &mut Site) {
    let decayed = s.phase == Some("decayed");
    s.block(PALE, [0., 0., 106., 50.], 0., 0.6);
    let top = if decayed { 6. } else { 11. };
    for side in [-1., 1.] {
        // Long ranges, the river side whole, the street side upper storey lost in decay.
        let h = if side > 0. { 11. } else { top };
        s.block(YELLOW_BRICK, [0., side * 19., 106., 12.], 0., h);
        // Short ranges and their iwans.
        s.block(YELLOW_BRICK, [side * 42., 0., 22., 26.], 0., top);
        s.block(
            YELLOW_BRICK,
            [side * 33., 0., 4., 14.],
            0.,
            if decayed { 10. } else { 14. },
        );
        s.block(DARK, [side * 30.95, 0., 0.1, 8.], 0.6, 9.);
    }
    // The street portal and the prayer hall's portal opposite it across the court.
    s.block(
        YELLOW_BRICK,
        [0., -25.5, 16., 2.],
        0.,
        if decayed { 9. } else { 15. },
    );
    s.block(DARK, [0., -26.55, 5., 0.1], 0.6, 6.);
    s.block(YELLOW_BRICK, [0., 13.5, 16., 1.], 0., 13.);
    if s.near() {
        // Two storeys of arches on the court's long faces.
        for side in [-1., 1.] {
            for i in -5..=5 {
                let x = i as f32 * 5.2;
                s.block(DARK, [x, side * 12.95, 3., 0.1], 1., 4.6);
                if side > 0. || !decayed {
                    s.block(DARK, [x, side * 12.95, 3., 0.1], 6.2, 9.8);
                }
            }
        }
    }
}
