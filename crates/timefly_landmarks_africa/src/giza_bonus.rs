//! Bonus discoverable spaces in the `Modern` Great Pyramid of Khufu: the five Relieving Chambers
//! (Davison's through Campbell's) above the King's Chamber and the North Face Corridor behind the
//! Original Entrance chevrons.

use super::{
    GRANITE, GRANITE_DARK, LIMESTONE, LIMESTONE_ALT, LIMESTONE_FLOOR, LIMESTONE_ROOF,
    LIMESTONE_WALL, WOOD, Z_MAIN, carve_visual, paint_coursed,
};
use crate::models::Model;
use crate::parts::{block, face};
use crate::prelude::*;

const OCHRE: [u8; 3] = [156, 66, 48];
const NFC_COURSES: &[f32] = &[21.3, 22.0];

/// Gabled limestone roof, rough granite relieving-beam ridges, red-ochre quarry marks, and
/// Vyse's access ladders for the five Relieving Chambers and Davison's Tunnel.
pub(super) fn relieving_details(m: &mut Model) {
    relieving_beam_ridges(m);
    campbell_gable_roof(m);
    quarry_marks(m);
    explorer_ladders(m);
}

fn relieving_beam_ridges(m: &mut Model) {
    // 9 rough-hewn Aswan granite beams spanning each of the four lower chambers (keeping Vyse's
    // vertical shaft at x >= -14.3, z >= 6.3 clear).
    for (y_lo, y_hi) in [(49.9_f32, 52.1), (53.3, 55.5), (56.7, 58.9), (60.1, 62.3)] {
        for i in 0..9 {
            let x = -17.73 + (i as f32 + 0.5) * (5.23 / 9.0);
            let z_end = if x > -14.4 { 6.2 } else { 8.3 };
            block(
                m.part(GRANITE_DARK),
                Vec3::new(x - 0.045, y_hi - 0.08, -2.17),
                Vec3::new(x + 0.045, y_hi, z_end),
            );
            block(
                m.part(GRANITE),
                Vec3::new(x - 0.045, y_lo, -2.17),
                Vec3::new(x + 0.045, y_lo + 0.04, z_end),
            );
        }
    }
}

fn campbell_gable_roof(m: &mut Model) {
    let (x0, x1, z0, z1) = (-17.73_f32, -12.5, -2.17, 8.3);
    let x_mid = 0.5 * (x0 + x1);
    let (y_eave, y_ridge) = (65.5_f32, 67.6);
    let b = m.part(LIMESTONE_ROOF);
    face(
        b,
        &[
            Vec3::new(x0, y_eave, z0),
            Vec3::new(x_mid, y_ridge, z0),
            Vec3::new(x_mid, y_ridge, z1),
            Vec3::new(x0, y_eave, z1),
        ],
        Vec3::new(1.0, -1.0, 0.0),
    );
    face(
        b,
        &[
            Vec3::new(x_mid, y_ridge, z0),
            Vec3::new(x1, y_eave, z0),
            Vec3::new(x1, y_eave, z1),
            Vec3::new(x_mid, y_ridge, z1),
        ],
        Vec3::new(-1.0, -1.0, 0.0),
    );
    let w = m.part(LIMESTONE);
    face(
        w,
        &[
            Vec3::new(x0, y_eave, z0),
            Vec3::new(x1, y_eave, z0),
            Vec3::new(x_mid, y_ridge, z0),
        ],
        Vec3::Z,
    );
    face(
        w,
        &[
            Vec3::new(x0, y_eave, z1),
            Vec3::new(x1, y_eave, z1),
            Vec3::new(x_mid, y_ridge, z1),
        ],
        Vec3::NEG_Z,
    );
    // Ridge beam seam under the giant limestone rafters.
    block(
        m.part(LIMESTONE_WALL),
        Vec3::new(x_mid - 0.09, y_ridge - 0.16, z0),
        Vec3::new(x_mid + 0.09, y_ridge, z1),
    );
}

fn quarry_marks(m: &mut Model) {
    let ochre = m.part(OCHRE);
    // Red-ochre mason level datum stripes in Lady Arbuthnot's and Campbell's chambers.
    block(
        ochre,
        Vec3::new(-12.52, 61.1, -1.2),
        Vec3::new(-12.50, 61.14, 5.2),
    );
    block(
        ochre,
        Vec3::new(-12.52, 64.3, -1.2),
        Vec3::new(-12.50, 64.34, 5.2),
    );
    // Stylized red-ochre "Khufu" cartouche quarry marks on north (-12.5) and south (-17.73) walls.
    for (x0, x1) in [(-12.525_f32, -12.50), (-17.73, -17.705)] {
        // Oval cartouche border + end tie bar.
        block(ochre, Vec3::new(x0, 64.96, 1.9), Vec3::new(x1, 65.02, 3.3));
        block(ochre, Vec3::new(x0, 64.46, 1.9), Vec3::new(x1, 64.52, 3.3));
        block(
            ochre,
            Vec3::new(x0, 64.46, 1.84),
            Vec3::new(x1, 65.02, 1.92),
        );
        block(
            ochre,
            Vec3::new(x0, 64.46, 3.28),
            Vec3::new(x1, 65.02, 3.36),
        );
        block(
            ochre,
            Vec3::new(x0, 64.42, 3.38),
            Vec3::new(x1, 65.06, 3.44),
        );
        // Inner glyph strokes (sun disc, viper/reed bars).
        block(
            ochre,
            Vec3::new(x0, 64.64, 2.08),
            Vec3::new(x1, 64.84, 2.28),
        );
        block(
            ochre,
            Vec3::new(x0, 64.62, 2.48),
            Vec3::new(x1, 64.86, 2.55),
        );
        block(
            ochre,
            Vec3::new(x0, 64.68, 2.68),
            Vec3::new(x1, 64.80, 2.94),
        );
        block(
            ochre,
            Vec3::new(x0, 64.62, 3.04),
            Vec3::new(x1, 64.86, 3.12),
        );
    }
}

fn explorer_ladders(m: &mut Model) {
    let wood = m.part(WOOD);
    // Vyse's shaft ladder hugging the solid east wall (z = 8.18..8.29), clear of Davison's Tunnel.
    for x in [-13.75_f32, -13.05] {
        block(
            wood,
            Vec3::new(x - 0.03, 50.0, 8.18),
            Vec3::new(x + 0.03, 64.8, 8.28),
        );
    }
    let mut y = 50.4_f32;
    while y < 64.6 {
        block(
            wood,
            Vec3::new(-13.75, y - 0.025, 8.17),
            Vec3::new(-13.05, y + 0.025, 8.25),
        );
        y += 0.55;
    }
    // Access ladder in gg_top hugging the east wall (z = 8.38..8.49) up to Davison's Tunnel.
    for x in [-3.65_f32, -2.95] {
        block(
            wood,
            Vec3::new(x - 0.03, 43.0, 8.38),
            Vec3::new(x + 0.03, 50.2, 8.48),
        );
    }
    let mut gy = 43.4_f32;
    while gy < 50.0 {
        block(
            wood,
            Vec3::new(-3.65, gy - 0.025, 8.37),
            Vec3::new(-2.95, gy + 0.025, 8.45),
        );
        gy += 0.55;
    }
}

/// Watertight North Face Corridor `Cutting` (exact `y = 20.0` join with `orig_vestibule`),
/// gabled chevron limestone roof, and vestibule access ladder.
pub(super) fn north_face_corridor_visual(m: &mut Model) {
    carve_visual(
        m,
        Vec3::new(84.9, 20.0, 5.6),
        Vec3::new(94.6, 23.9, 9.0),
        &[
            [Vec3::new(92.1, 20.0, 6.4), Vec3::new(93.9, 20.7, 8.2)],
            [Vec3::new(85.5, 20.6, 6.2), Vec3::new(94.0, 23.4, 8.4)],
        ],
        NFC_COURSES,
        &|at, out| {
            paint_coursed(
                at,
                out,
                NFC_COURSES,
                LIMESTONE,
                LIMESTONE_ALT,
                LIMESTONE_ROOF,
                LIMESTONE_FLOOR,
            )
        },
    );

    // Gabled chevron ceiling directly behind the north-face gable slabs.
    let (x0, x1, z0, z1) = (85.5_f32, 94.0, 6.2, 8.4);
    let (y_eave, y_ridge) = (22.4_f32, 23.4);
    let roof = m.part(LIMESTONE_ROOF);
    face(
        roof,
        &[
            Vec3::new(x0, y_eave, z0),
            Vec3::new(x0, y_ridge, Z_MAIN),
            Vec3::new(x1, y_ridge, Z_MAIN),
            Vec3::new(x1, y_eave, z0),
        ],
        Vec3::new(0.0, -1.0, 1.0),
    );
    face(
        roof,
        &[
            Vec3::new(x0, y_ridge, Z_MAIN),
            Vec3::new(x0, y_eave, z1),
            Vec3::new(x1, y_eave, z1),
            Vec3::new(x1, y_ridge, Z_MAIN),
        ],
        Vec3::new(0.0, -1.0, -1.0),
    );
    let wall = m.part(LIMESTONE);
    face(
        wall,
        &[
            Vec3::new(x0, y_eave, z0),
            Vec3::new(x0, y_eave, z1),
            Vec3::new(x0, y_ridge, Z_MAIN),
        ],
        Vec3::X,
    );
    face(
        wall,
        &[
            Vec3::new(x1, y_eave, z0),
            Vec3::new(x1, y_eave, z1),
            Vec3::new(x1, y_ridge, Z_MAIN),
        ],
        Vec3::NEG_X,
    );
    // Ridge beam seam under the interior chevron blocks.
    block(
        m.part(LIMESTONE_WALL),
        Vec3::new(x0, y_ridge - 0.14, Z_MAIN - 0.08),
        Vec3::new(x1, y_ridge, Z_MAIN + 0.08),
    );

    // Short access ladder climbing from orig_vestibule through nfc_hatch.
    let wood = m.part(WOOD);
    for x in [92.7_f32, 93.3] {
        block(
            wood,
            Vec3::new(x - 0.03, 17.0, 8.08),
            Vec3::new(x + 0.03, 20.8, 8.18),
        );
    }
    let mut y = 17.4_f32;
    while y < 20.7 {
        block(
            wood,
            Vec3::new(92.7, y - 0.025, 8.07),
            Vec3::new(93.3, y + 0.025, 8.15),
        );
        y += 0.52;
    }
}
