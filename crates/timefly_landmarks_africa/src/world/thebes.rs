//! Historic Thebes (Waset) monuments beyond Karnak and Deir el-Bahari (ranks 1068–1073):
//! Luxor Temple, the Avenue of Sphinxes, Medinet Habu, the Ramesseum, the Malkata palace of
//! Amenhotep III, and the walled workmen's village of Deir el-Medina.
use super::*;

const SANDSTONE: Colour = [206, 178, 132];
const SANDSTONE_DARK: Colour = [168, 140, 100];
const GRANITE: Colour = [150, 96, 86];
const MUD_BRICK: Colour = [150, 122, 88];
const WHITEWASH: Colour = [228, 220, 200];
const PAINT_BLUE: Colour = [64, 104, 148];
const SAND: Colour = [204, 182, 140];
const PAVING: Colour = [196, 182, 154];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "thebes-luxor-temple" => luxor_temple(s),
        "thebes-avenue-of-sphinxes" => avenue_of_sphinxes(s),
        "thebes-medinet-habu" => medinet_habu(s),
        "thebes-ramesseum" => ramesseum(s),
        "thebes-malkata" => malkata(s),
        "thebes-deir-el-medina" => deir_el_medina(s),
        _ => return None,
    }
    Some(())
}

fn court_walls(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y0: f32, h: f32, t: f32) {
    let hl = l * 0.5 - t * 0.5;
    let hw = w * 0.5 - t * 0.5;
    s.block(c, [x, z - hw, l, t], y0, y0 + h);
    s.block(c, [x, z + hw, l, t], y0, y0 + h);
    s.block(c, [x - hl, z, t, w], y0, y0 + h);
    s.block(c, [x + hl, z, t, w], y0, y0 + h);
}

/// A battered pylon across the axis at `x`, its two towers either side of the doorway.
fn pylon(s: &mut Site, x: f32, depth: f32, width: f32, h: f32) {
    let tower = (width - 8.) * 0.5;
    s.with_finish(Finish::Stone, |s| {
        for side in [-1., 1.] {
            let z = side * (4. + tower * 0.5);
            s.taper(
                SANDSTONE,
                [x, z, depth, tower],
                0.,
                h,
                [depth * 0.8, tower * 0.88],
            );
        }
        s.block(SANDSTONE_DARK, [x, 0., depth * 0.7, 8.], 0., h * 0.72);
    });
}

/// A court ringed by a colonnade on its long sides.
fn peristyle(s: &mut Site, [x, z, l, w]: [f32; 4], h: f32, bays: usize) {
    s.with_finish(Finish::Stone, |s| {
        court_walls(s, SANDSTONE_DARK, [x, z, l, w], 0., h * 0.8, 1.6);
        if s.near() {
            s.colonnade(SANDSTONE, [x, z - w * 0.36, l * 0.86], 0., h, bays, 1.6);
            s.colonnade(SANDSTONE, [x, z + w * 0.36, l * 0.86], 0., h, bays, 1.6);
        }
    });
}

fn obelisk(s: &mut Site, x: f32, z: f32, h: f32) {
    s.with_finish(Finish::Stone, |s| {
        s.block(GRANITE, [x, z, 3.2, 3.2], 0., 1.);
        s.taper(GRANITE, [x, z, 2.4, 2.4], 1., h - 1.2, [1.6, 1.6]);
        s.taper(GRANITE, [x, z, 1.6, 1.6], h - 1.2, h, [0.1, 0.1]);
    });
}

fn luxor_temple(s: &mut Site) {
    // Length runs from the sanctuary (-x) to the Ramesside pylon facing Karnak (+x).
    s.block(PAVING, [0., 0., 266., 86.], 0., 0.6);
    let ruined = matches!(s.phase, Some("ruin" | "paris"));
    s.with_finish(Finish::Stone, |s| {
        // Sanctuary, barque shrine and the birth room of Amenhotep III.
        s.block(
            SANDSTONE,
            [-104., 0., 50., 40.],
            0.,
            if ruined { 9. } else { 12. },
        );
        // Hypostyle hall and the great sun court.
        s.block(
            SANDSTONE_DARK,
            [-68., 0., 22., 46.],
            0.,
            if ruined { 11. } else { 14. },
        );
    });
    peristyle(s, [-36., 0., 44., 54.], 12., 8);
    // The processional colonnade of fourteen papyrus columns.
    s.with_finish(Finish::Stone, |s| {
        let n = s.steps(7, 4, 2);
        for i in 0..n {
            let x = 0. + 40. * i as f32 / (n - 1).max(1) as f32;
            for z in [-5., 5.] {
                s.block(SANDSTONE, [x, z, 3., 3.], 0., 19.);
            }
        }
        if !ruined {
            s.block(SANDSTONE_DARK, [20., 0., 44., 14.], 19., 20.5);
        }
    });
    if matches!(s.phase, Some("amenhotep3")) {
        return;
    }
    // Ramesses II's court, pylon, seated colossi and the obelisk pair.
    peristyle(s, [72., 0., 50., 58.], 11., 8);
    pylon(s, 104., 10., 64., 24.);
    s.with_finish(Finish::Stone, |s| {
        for z in [-14., 14.] {
            s.block(GRANITE, [112., z, 5., 4.], 0., 6.);
            s.block(GRANITE, [112.5, z, 3.6, 3.2], 6., 15.);
        }
    });
    obelisk(s, 120., -8., 25.);
    if !matches!(s.phase, Some("paris")) {
        obelisk(s, 120., 8., 23.);
    }
}

fn avenue_of_sphinxes(s: &mut Site) {
    let half = 984.;
    let ruined = matches!(s.phase, Some("ruin"));
    if !ruined {
        s.with_finish(Finish::Stone, |s| {
            s.block(PAVING, [0., 0., half * 2., 7.], 0., 0.6)
        });
    }
    let spacing = match (s.lod, ruined) {
        (Lod::Full, false) => 8.,
        (Lod::Mid, false) => 24.,
        (_, false) => 96.,
        (Lod::Full, true) => 40.,
        (Lod::Mid, true) => 80.,
        (Lod::Far, true) => 240.,
    };
    let n = (half * 2. / spacing) as usize;
    s.with_finish(Finish::Stone, |s| {
        for i in 0..n {
            let x = -half + spacing * (i as f32 + 0.5);
            for z in [-8., 8.] {
                // Ram- and human-headed sphinxes on plinths, facing across the road.
                s.block(SANDSTONE_DARK, [x, z, 3.6, 1.8], 0., 1.1);
                if ruined {
                    s.block(SANDSTONE, [x, z, 2.8, 1.2], 1.1, 1.9);
                } else {
                    s.block(SANDSTONE, [x, z, 3.0, 1.3], 1.1, 2.2);
                    s.block(SANDSTONE, [x + 1.1, z, 1.0, 1.1], 2.2, 3.1);
                }
            }
        }
    });
}

fn medinet_habu(s: &mut Site) {
    // Front (+x) is the eastern High Gate facing the river.
    s.block(SAND, [0., 0., 316., 206.], 0., 0.6);
    let ruined = matches!(s.phase, Some("ruin"));
    // The mud-brick fortress wall round the temple, palace and storerooms.
    court_walls(
        s,
        MUD_BRICK,
        [0., 0., 304., 196.],
        0.,
        if ruined { 5. } else { 18. },
        10.,
    );
    s.with_finish(Finish::Stone, |s| {
        // The Migdol, the Syrian-style High Gate.
        s.block(
            SANDSTONE,
            [146., -11., 14., 12.],
            0.,
            if ruined { 18. } else { 22. },
        );
        s.block(
            SANDSTONE,
            [146., 11., 14., 12.],
            0.,
            if ruined { 18. } else { 22. },
        );
        s.block(SANDSTONE_DARK, [148., 0., 10., 10.], 9., 16.);
    });
    pylon(s, 62., 9., 68., 24.);
    peristyle(s, [36., 0., 38., 52.], 11., 6);
    pylon(s, 12., 7., 54., 18.);
    peristyle(s, [-10., 0., 34., 48.], 10., 6);
    s.with_finish(Finish::Stone, |s| {
        let h = if ruined { 7. } else { 13. };
        s.block(SANDSTONE, [-50., 0., 44., 46.], 0., h);
    });
    // The palace against the south side of the first court.
    s.block(
        MUD_BRICK,
        [38., -46., 34., 18.],
        0.,
        if ruined { 3. } else { 8. },
    );
    if !ruined && s.near() {
        // Painted cornice of the first pylon's gate.
        s.block(PAINT_BLUE, [62., 0., 6.4, 8.2], 17.4, 18.2);
    }
}

fn ramesseum(s: &mut Site) {
    // Front (+x) is the first pylon at the south-east.
    s.block(SAND, [0., 0., 296., 226.], 0., 0.6);
    let ruined = matches!(s.phase, Some("ruin"));
    court_walls(
        s,
        MUD_BRICK,
        [0., 0., 288., 220.],
        0.,
        if ruined { 3. } else { 9. },
        5.,
    );
    // The vaulted mud-brick storerooms that ring the temple on three sides.
    let rows = s.steps(16, 8, 4);
    for i in 0..rows {
        let x = -128. + 176. * i as f32 / rows as f32;
        for z in [-92., 92.] {
            s.block(
                MUD_BRICK,
                [x + 5., z, 9., 28.],
                0.,
                if ruined { 2. } else { 6.5 },
            );
        }
    }
    if ruined {
        s.with_finish(Finish::Stone, |s| {
            s.taper(SANDSTONE, [92., -18., 8., 28.], 0., 14., [6., 25.]);
            s.block(SANDSTONE_DARK, [60., 0., 40., 46.], 0., 11.);
            s.block(SANDSTONE, [8., 0., 36., 40.], 0., 12.);
            // The fallen colossus of Ramesses II lies broken in the first court.
            s.block(GRANITE, [74., 26., 17., 5.], 0., 4.);
        });
        return;
    }
    pylon(s, 92., 9., 66., 22.);
    peristyle(s, [72., 0., 30., 50.], 12., 5);
    s.with_finish(Finish::Stone, |s| {
        // The seated colossus, the largest statue at Thebes.
        s.block(GRANITE, [78., 18., 8., 6.], 0., 5.);
        s.block(GRANITE, [77., 18., 5., 4.5], 5., 19.);
    });
    pylon(s, 48., 7., 54., 18.);
    peristyle(s, [30., 0., 28., 46.], 11., 5);
    s.with_finish(Finish::Stone, |s| {
        s.block(SANDSTONE_DARK, [-2., 0., 36., 42.], 0., 16.);
        s.block(SANDSTONE, [-36., 0., 30., 30.], 0., 12.);
    });
}

fn malkata(s: &mut Site) {
    s.block(SAND, [0., 0., 296., 216.], 0., 0.6);
    match s.phase {
        Some("ruin") => {
            court_walls(s, MUD_BRICK, [0., 0., 280., 200.], 0.6, 1.2, 3.);
            for (x, z, l, w) in [(-60., -20., 90., 70.), (50., 30., 70., 60.)] {
                court_walls(s, MUD_BRICK, [x, z, l, w], 0.6, 1.8, 2.);
            }
        }
        _ => {
            // Whitewashed, painted mud-brick halls of the jubilee palace and its villas.
            s.with_finish(Finish::Whitewash, |s| {
                court_walls(s, WHITEWASH, [0., 0., 280., 200.], 0.6, 5., 3.);
                s.block(WHITEWASH, [-60., -20., 90., 70.], 0.6, 8.);
                s.block(WHITEWASH, [50., 30., 70., 60.], 0.6, 7.);
                s.block(WHITEWASH, [70., -60., 50., 40.], 0.6, 6.);
                s.block(WHITEWASH, [-90., 70., 50., 36.], 0.6, 5.5);
            });
            if s.near() {
                s.block(PAINT_BLUE, [-60., -20., 30., 20.], 8., 8.6);
                s.colonnade(SANDSTONE, [-60., 20., 80.], 0.6, 7., 10, 1.0);
            }
        }
    }
}

fn deir_el_medina(s: &mut Site) {
    s.block(SAND, [0., 0., 136., 66.], 0., 0.6);
    let ruined = matches!(s.phase, Some("ruin"));
    let wall = if ruined { 1.6 } else { 3.6 };
    court_walls(s, MUD_BRICK, [0., 0., 132., 54.], 0.6, wall, 1.4);
    // Terraced houses either side of the single north-south street.
    let n = s.steps(20, 10, 4);
    let step = 124. / n as f32;
    for i in 0..n {
        let x = -62. + step * (i as f32 + 0.5);
        for z in [-14., 14.] {
            if ruined {
                court_walls(s, SANDSTONE_DARK, [x, z, step - 0.6, 20.], 0.6, 1.4, 0.6);
            } else {
                s.block(MUD_BRICK, [x, z, step - 0.6, 20.], 0.6, 4.2);
                if s.near() {
                    s.block(WHITEWASH, [x, z, step * 0.5, 4.], 4.2, 5.6);
                }
            }
        }
    }
}
