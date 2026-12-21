use super::*;

/// Great Mosque of Kairouan (Kairouan).
pub(super) fn uqba_mosque(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        if s.phase == Some("foundation") {
            court(s, SAND, [0., 0., 65., 44.], 2., 0., 3.);
            s.block(SAND, [-22., 0., 20., 42.], 0., 6.);
            return;
        }
        s.block(LIME, [0., 0., 126., 76.], 0., crate::models::GROUND_TOP_M);
        court(s, SAND, [0., 0., 126., 76.], 2., 0., 8.);
        s.block(SAND, [-43., 0., 39., 73.], 0., 11.);
        for z in [-34., 34.] {
            s.block(PALE, [16., z, 88., 9.], 7., 8.5);
            for i in 0..13 {
                s.block(
                    LIME,
                    [-21. + 6.5 * i as f32, z.signum() * 30., 1.3, 1.3],
                    0.,
                    7.,
                );
            }
        }
        for x in [-55., -29.] {
            dome(s, LIME, [x, 0.], 11., 6.);
        }
        for (lo, hi, l) in [(0., 19., 10.7), (19., 24.5, 7.5), (24.5, 29., 5.)] {
            s.taper(SAND, [57., 0., l, l], lo, hi, [l - 0.8, l - 0.8]);
            s.block(LIME, [57., 0., l, l], hi - 0.55, hi);
        }
        dome(s, LIME, [57., 0.], 29., 2.5);
    });
    if s.near() && s.phase == Some("aghlabid") {
        for i in -8..=8 {
            s.block(WOOD, [-23.45, i as f32 * 4., 0.3, 2.], 0.4, 6.);
        }
    }
}

/// Aghlabid Basins (Kairouan).
pub(super) fn aghlabid_basins(s: &mut Site) {
    for (x, r, n) in [(-19., 64., 48), (64., 18.7, 17)] {
        let centre = Vec2::new(x, 0.);
        s.with_finish(Finish::Stone, |s| {
            s.ring(SAND, centre, [r - 1.6, r], 0., 4.8);
            for i in 0..n {
                let p = centre + radial(i, n) * r;
                s.block(SAND, [p.x, p.y, 2.2, 2.2], 0., 4.6);
            }
        });
        s.turn(WATER, [x, 0.], &[(r - 1., 0.), (r - 1., 3.6)]);
    }
    s.turn(PALE, [-19., 0.], &[(1.5, 3.5), (1.4, 4.8)]);
}
