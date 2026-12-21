use super::*;

/// Temple Hill (Ollantaytambo).
pub(super) fn ollanta_temple_hill(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        for i in 0..17 {
            let a = i as f32;
            let x = -49. + a * 5.5;
            let h = 2. + 2. * a;
            s.block(STONE, [x, 0., 5.5, 128. - 3. * a], 0., h);
            s.block(GRASS, [x + 0.6, 0., 4.1, 126. - 3. * a], h, h + 0.12);
            if i == 16 {
                break;
            }
            for j in 0..4 {
                s.block(
                    PALE,
                    [x - 2.25 + j as f32 * 1.35, 0., 1.4, 4.],
                    h,
                    h + 0.25 + j as f32 * 0.45,
                );
            }
        }
        s.block(STONE, [48., 0., 13., 65.], 0., 34.);
        if s.phase == Some("monoliths") {
            for i in 0..6 {
                s.block(
                    [173, 115, 98],
                    [47., (i as f32 - 2.5) * 2.1, 2., 2.],
                    34.,
                    38.,
                );
            }
        }
    });
}

/// Ollantaytambo kanchas (Ollantaytambo).
pub(super) fn ollanta_kancha(s: &mut Site) {
    let roof = if s.phase == Some("inca") { SAND } else { TILE };
    for x in [-23., 23.] {
        for z in [-20., 20.] {
            court(s, STONE, [x, z, 42., 36.], 1., 0., 2.);
            for dz in [-13., 13.] {
                s.block(STONE, [x, z + dz, 37., 9.], 0., 3.8);
                s.taper(roof, [x, z + dz, 39., 10.], 3.8, 7., [36., 0.5]);
            }
            for dx in [-16., 16.] {
                s.block(STONE, [x + dx, z, 8., 15.], 0., 3.8);
                s.taper(roof, [x + dx, z, 9., 16.], 3.8, 7., [0.5, 14.]);
            }
        }
    }
    s.block(WATER, [0., 0., 1., 79.], 0., crate::models::GROUND_TOP_M);
}
