//! Gordion's great mound, heaped about 740 BC over a wooden tomb: the largest in the Phrygian
//! capital, and long called the tomb of Midas.
use super::*;

pub(super) fn mound(s: &mut Site) {
    if s.phase == Some("fresh") {
        s.mound(
            EARTH,
            &[
                (125., 0.),
                (112., 9.),
                (60., 44.),
                (22., 68.),
                (8., 73.5),
                (0., 74.),
            ],
            9.,
        );
        return;
    }
    s.mound(
        [168, 156, 108],
        &[
            (150., 0.),
            (132., 5.),
            (100., 19.),
            (62., 38.),
            (30., 50.),
            (12., 52.8),
            (0., 53.2),
        ],
        9.,
    );
    if s.phase == Some("tunnel") {
        // The way in to the tomb, cut through the mound in 1957.
        s.placed(Vec2::from_angle(2.3) * 136., 2.3, |s| {
            s.with_finish(Finish::Stone, |s| {
                for z in [-1., 1.] {
                    s.block(RUBBLE, [0., z * 2.6, 20., 0.8], 0., 3.4);
                }
                s.block(RUBBLE, [-4., 0., 10., 6.], 2.7, 3.5);
            });
            s.block(DARK, [0., 0., 0.4, 2.4], 0., 2.5);
        });
    }
}
