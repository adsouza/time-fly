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
