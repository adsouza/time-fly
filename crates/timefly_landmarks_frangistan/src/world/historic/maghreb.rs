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
            s.block(LIME, [57., 0., l, l], hi - 0.55, hi + 0.06);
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

/// Ghadamès roof streets (Ghadamès).
pub(super) fn ghadames_roofs(s: &mut Site) {
    let linked = s.phase == Some("terraces");
    s.with_finish(Finish::Plaster, |s| {
        for i in -4..=4 {
            let x = i as f32 * 10.5;
            for j in -2..=2 {
                let z = j as f32 * 14.;
                let h = if linked { 9. } else { 5. };
                s.block(SAND, [x, z, 10.3, 10.], 0., h);
                // Small roof openings light the interior even above a covered lane.
                s.block(SHADE, [x, z, 1.4, 1.6], h, h + 0.12);
                let side = if i % 2 == 0 { 1. } else { -1. };
                s.block(LIME, [x + side * 3., z - 2.5, 3.6, 4.], h, h + 1.5);
                s.block(WOOD, [x + side * 3., z - 0.5, 1., 0.2], h, h + 1.2);
                court(s, LIME, [x, z, 10.3, 10.], 0.45, h, h + 1.);
                if linked && j < 2 && (i + j) % 3 != 0 {
                    // The alley remains open below the room.
                    s.block(LIME, [x, z + 7., 10.2, 4.1], 3.5, h);
                }
                if s.near() {
                    for dx in [-4.7, 4.7] {
                        s.taper(
                            WHITE,
                            [x + dx, z + 4.7, 0.75, 0.7],
                            h,
                            h + if linked { 2. } else { 1. },
                            [0.24, 0.24],
                        );
                    }
                }
            }
        }
    });
}

/// Al-Qarawiyyin Mosque (Fez).
pub(super) fn al_qarawiyyin(s: &mut Site) {
    let green = [36, 108, 76];
    if s.phase == Some("idrisid") {
        court(s, LIME, [0., 0., 34., 26.], 5., 0., 6.);
        hip(s, green, [0., 10., 35., 8.], 6., 8.);
        return;
    }
    s.with_finish(Finish::Whitewash, |s| {
        court(s, WHITE, [0., -22., 76., 34.], 5., 0., 7.);
        s.block(WHITE, [-34., -22., 8., 8.], 0., 22.75);
        dome(s, WHITE, [-34., -22.], 22.75, 4.);
    });
    let n = if s.phase == Some("almoravid") { 10 } else { 7 };
    for i in 0..n {
        let z = -5. + i as f32 * 5.;
        s.block(LIME, [0., z, 78., 5.], 0., 9.);
        hip(s, green, [0., z, 80., 5.], 9., 12.);
    }
    s.turn(
        WATER,
        [0., -22.],
        &[(3., 0.), (3., crate::models::GROUND_TOP_M)],
    );
}

/// Chouara tannery (Fez).
pub(super) fn chouara(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        court(s, SAND, [0., 0., 63., 46.], 6., 0., 9.)
    });
    let dye = [
        LIME,
        LIME,
        LIME,
        [133, 55, 31],
        [151, 90, 48],
        [180, 121, 43],
        [100, 62, 51],
    ];
    for i in -6..=6 {
        for j in -4..=4 {
            let x = i as f32 * 3.7 + (j % 2) as f32 * 0.75;
            let z = j as f32 * 3.45;
            let c = dye[((i + 6) * 9 + (j + 4)) as usize % dye.len()];
            s.turn([183, 148, 95], [x, z], &[(1.8, 0.), (1.8, 1.4)]);
            s.turn(c, [x, z], &[(1.5, 1.4), (1.5, 1.48)]);
        }
    }
}
