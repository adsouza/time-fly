use super::*;

/// Apartment groups with a recessed patio, red walls and dark openings.
/// The fallen roofs leave the patio partitions exposed.
fn apartments(s: &mut Site, n: i32, step: f32) {
    let floor = crate::models::GROUND_TOP_M;
    let ruin = s.phase == Some("ruin");
    let h = if ruin { 1.6 } else { 4.8 };
    s.with_finish(Finish::Plaster, |s| {
        for i in 0..n {
            for j in 0..n {
                let x = (i as f32 - (n - 1) as f32 / 2.) * step;
                let z = (j as f32 - (n - 1) as f32 / 2.) * step;
                let l = step - 0.5;
                s.block(SAND, [x, z, l, l], 0., floor);
                court(
                    s,
                    if ruin { STONE } else { RED },
                    [x, z, l, l],
                    1.,
                    floor,
                    h,
                );
                court(s, LIME, [x, z, l * 0.56, l * 0.56], 0.7, floor, h);
                if !ruin {
                    court(s, SAND, [x, z, l, l], l * 0.24, h, h + 0.3);
                    for sign in [-1., 1.] {
                        s.block(
                            SHADE,
                            [x, z + sign * (l * 0.28 - 0.7), 2.4, 0.45],
                            floor,
                            3.3,
                        );
                    }
                }
            }
        }
    });
}

/// Tetitla apartment compound (Teotihuacan).
pub(super) fn tetitla(s: &mut Site) {
    apartments(s, 4, 15.);
}

/// Atetelco (Teotihuacan).
pub(super) fn atetelco(s: &mut Site) {
    apartments(s, 3, 26.);
    let h = if s.phase == Some("ruin") { 2. } else { 7. };
    for i in 0..3 {
        let a = i as f32;
        let l = 11. - a * 2.;
        s.with_finish(Finish::Plaster, |s| {
            s.block(RED, [0., 0., l, l], h * a / 3., h * (a + 1.) / 3.);
        });
    }
}
