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
