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

/// Qorikancha and Santo Domingo (Cusco).
pub(super) fn qorikancha(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        court(s, DARK, [0., 0., 66., 62.], 5., 0., 6.);
        s.turn(DARK, [-30., 17.], &[(13., 0.), (12., 6.)]);
    });
    match s.phase {
        Some("sun") => {
            s.block(GOLD, [0., 28., 66., 6.], 5.5, 6.4);
            s.taper(SAND, [0., 23., 67., 21.], 6.4, 13., [60., 1.]);
        }
        Some("convent") => {
            court(s, LIME, [0., 0., 65., 61.], 8., 6., 11.);
            for z in [-25., 25.] {
                hip(s, TILE, [0., z, 68., 15.], 11., 16.);
            }
            s.block(STONE, [-27., -25., 12., 12.], 11., 21.);
            s.with_finish(Finish::RoofTile, |s| {
                dome(s, TILE, [-27., -25.], 21., 5.);
            });
        }
        _ => {}
    }
}

/// Cusco Cathedral (Cusco).
pub(super) fn cusco_cathedral(s: &mut Site) {
    if s.phase == Some("palace") {
        court(s, STONE, [0., 0., 75., 50.], 10., 0., 6.);
        s.taper(SAND, [0., 20., 76., 13.], 6., 10., [66., 1.]);
        return;
    }
    s.with_finish(Finish::Stone, |s| {
        let stone = [158, 115, 94];
        court(s, stone, [0., 0., 80., 46.], 3., 0., 12.);
        if s.phase == Some("works") {
            return;
        }
        for z in [-15., 0., 15.] {
            s.block(stone, [0., z, 80., 15.], 0., 18.);
            hip(s, TILE, [0., z, 81., 15.], 18., 22.);
            s.block(SHADE, [-40., z, 0.5, 6.], 0., 10.);
        }
        for z in [-22.5, 22.5] {
            for i in -3..=4 {
                let x = 8. * i as f32;
                s.taper(stone, [x, z, 2.5, 6.], 0., 17., [2., 3.]);
                s.block(SHADE, [x - 4., z, 2., 0.3], 9., 14.);
            }
        }
        for z in [-19., 19.] {
            s.block(stone, [-35., z, 12., 12.], 0., 27.);
            s.block(SHADE, [-41., z, 0.5, 4.], 20., 25.);
            dome(s, stone, [-35., z], 27., 6.);
        }
    });
}

/// Ñain An (Bandelier) (Chan Chan).
pub(super) fn chan_chan_bandelier(s: &mut Site) {
    let active = s.phase == Some("chimu");
    let clay = [189, 151, 105];
    let h = if active { 10. } else { 5. };
    s.with_finish(Finish::Plaster, |s| {
        // A single opening to the north, unlike the enclosed inner courts.
        for z in [-144., 144.] {
            s.taper(clay, [0., z, 360., 7.], 0., h, [360., 2.]);
            s.block(clay, [177., z * 0.52, 6., 136.], 0., h);
        }
        s.block(clay, [-177., 0., 6., 286.], 0., h);
        court(s, clay, [95., 0., 128., 238.], 3., 0., h * 0.6);
        for i in 0..5 {
            for j in 0..9 {
                let x = -141. + i as f32 * 32.;
                let z = -108. + j as f32 * 27.;
                court(s, SAND, [x, z, 26., 23.], 2., 0., h * 0.4);
                if active {
                    s.taper(WOOD, [x, z, 27., 24.], 4., 6., [26., 3.]);
                }
            }
        }
        s.block(SAND, [122., 0., 38., 78.], 0., h * 0.5);
    });
}
