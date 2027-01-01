//! Architectural, masonry, bedrock, and prop details for the Great Pyramid of Khufu interior.
//!
//! Kept in a sibling module to `giza_interior` so every builder stays compact and well below the
//! complexity cap. All geometry here is purely visual (zero extra colliders) and closed
//! (`block()` or all-side `face()` quads) so interior watertightness probes see no backfaces.

use super::{
    ALABASTER, BEDROCK_FLOOR, BEDROCK_ROOF, BEDROCK_WALL, GOLD, GRANITE, GRANITE_DARK,
    GRANITE_LIGHT, LIMESTONE_FLOOR, LIMESTONE_ROOF, LIMESTONE_WALL, MAMUN_FLOOR, MAMUN_STONE,
    SHAFT_DARK, SLOPE, WOOD, Y_GROTTO, Y_KING, Y_QUEEN_FLOOR, Y_SUB_FLOOR, Y_WELL_BOT, Z_MAIN,
};
use crate::models::Model;
use crate::parts::{block, face};
use crate::prelude::*;
use timefly_core::landmarks::params::monuments::KhufuInterior;

const IRON: [u8; 3] = [64, 68, 74];

/// Draws a closed sloped box over `x ∈ [x0, x1]`, `z ∈ [z0, z1]`, between `fy(x) + up0` and
/// `fy(x) + up1`, with all six faces oriented outward.
pub(super) fn sloped_box(
    b: &mut crate::geometry::Builder,
    [x0, x1]: [f32; 2],
    [z0, z1]: [f32; 2],
    fy: impl Fn(f32) -> f32,
    [up0, up1]: [f32; 2],
) {
    let at = |x: f32, up: f32, z: f32| Vec3::new(x, fy(x) + up, z);
    face(
        b,
        &[
            at(x0, up1, z0),
            at(x1, up1, z0),
            at(x1, up1, z1),
            at(x0, up1, z1),
        ],
        Vec3::Y,
    );
    face(
        b,
        &[
            at(x0, up0, z0),
            at(x1, up0, z0),
            at(x1, up0, z1),
            at(x0, up0, z1),
        ],
        Vec3::NEG_Y,
    );
    face(
        b,
        &[
            at(x0, up0, z0),
            at(x1, up0, z0),
            at(x1, up1, z0),
            at(x0, up1, z0),
        ],
        Vec3::NEG_Z,
    );
    face(
        b,
        &[
            at(x0, up0, z1),
            at(x1, up0, z1),
            at(x1, up1, z1),
            at(x0, up1, z1),
        ],
        Vec3::Z,
    );
    face(
        b,
        &[
            at(x0, up0, z0),
            at(x0, up0, z1),
            at(x0, up1, z1),
            at(x0, up1, z0),
        ],
        Vec3::NEG_X,
    );
    face(
        b,
        &[
            at(x1, up0, z0),
            at(x1, up0, z1),
            at(x1, up1, z1),
            at(x1, up1, z0),
        ],
        Vec3::X,
    );
}

/// Grand Gallery Great Step, 28 pairs of ramp sockets with inset wall stones, and stepped
/// overlapping ceiling slabs.
pub(super) fn grand_gallery_details(m: &mut Model) {
    let (x0, x_step) = (-2.0_f32, -0.4_f32);
    let (z0, z1) = (6.1_f32, 8.5_f32);
    let fy = |x: f32| Y_KING - SLOPE * (x - x0);
    let y_step_bot = fy(x_step);

    // Great Step wedge rising vertically at x = -0.4 from 42.2 to 43.0.
    let sb = m.part(LIMESTONE_WALL);
    face(
        sb,
        &[
            Vec3::new(x0, Y_KING, z0),
            Vec3::new(x_step, Y_KING, z0),
            Vec3::new(x_step, Y_KING, z1),
            Vec3::new(x0, Y_KING, z1),
        ],
        Vec3::Y,
    );
    face(
        sb,
        &[
            Vec3::new(x_step, y_step_bot, z0),
            Vec3::new(x_step, y_step_bot, z1),
            Vec3::new(x_step, Y_KING, z1),
            Vec3::new(x_step, Y_KING, z0),
        ],
        Vec3::X,
    );
    face(
        sb,
        &[
            Vec3::new(x0, Y_KING, z0),
            Vec3::new(x_step, y_step_bot, z0),
            Vec3::new(x_step, y_step_bot, z1),
            Vec3::new(x0, Y_KING, z1),
        ],
        Vec3::NEG_Y,
    );
    for (z, out) in [(z0, Vec3::NEG_Z), (z1, Vec3::Z)] {
        face(
            sb,
            &[
                Vec3::new(x0, Y_KING, z),
                Vec3::new(x_step, y_step_bot, z),
                Vec3::new(x_step, Y_KING, z),
            ],
            out,
        );
    }

    // 28 pairs of recessed ramp sockets and contrasting inset wall stones along the side ramps.
    for i in 0..28 {
        let x = 0.25 + i as f32 * 1.3;
        let sock = m.part(SHAFT_DARK);
        sloped_box(sock, [x - 0.13, x + 0.13], [6.14, 6.40], fy, [0.54, 0.58]);
        sloped_box(sock, [x - 0.13, x + 0.13], [8.20, 8.46], fy, [0.54, 0.58]);
        let inset = m.part(LIMESTONE_FLOOR);
        sloped_box(inset, [x - 0.15, x + 0.15], [6.10, 6.14], fy, [0.65, 1.10]);
        sloped_box(inset, [x - 0.15, x + 0.15], [8.46, 8.50], fy, [0.65, 1.10]);
    }

    // 19 overlapping stepped ceiling slabs spanning between the upper tier-7 corbels.
    for i in 0..19 {
        let x = -0.9 + i as f32 * 1.95;
        let col = if i % 2 == 0 {
            LIMESTONE_ROOF
        } else {
            LIMESTONE_WALL
        };
        let b = m.part(col);
        block(
            b,
            Vec3::new(x - 1.02, fy(x) + 8.32, 6.65),
            Vec3::new(x + 1.02, fy(x) + 8.58, 7.95),
        );
    }
}

/// Antechamber granite wainscots, portcullis grooves, Granite Leaf with horseshoe boss, and
/// era-specific suspended slabs/beams (`Ancient`) or broken floor rubble (`Forced`/`Modern`).
pub(super) fn antechamber_details(m: &mut Model, interior: KhufuInterior) {
    let g = m.part(GRANITE);
    for (za, zb) in [(6.1, 6.26), (8.34, 8.5)] {
        for x in [-9.4_f32, -8.35, -7.3] {
            block(
                g,
                Vec3::new(x - 0.16, Y_KING, za),
                Vec3::new(x + 0.16, Y_KING + 3.8, zb),
            );
        }
    }
    // Granite Leaf hanging above passage clearance (`y = 45.5..46.8`).
    let leaf = m.part(GRANITE_DARK);
    block(
        leaf,
        Vec3::new(-7.45, Y_KING + 2.5, 6.1),
        Vec3::new(-7.15, Y_KING + 3.8, 8.5),
    );
    // Horseshoe boss carved on the north (+x) face of the Granite Leaf.
    let boss = m.part(GRANITE_LIGHT);
    block(
        boss,
        Vec3::new(-7.15, 45.82, 7.12),
        Vec3::new(-7.04, 46.18, 7.48),
    );
    block(
        boss,
        Vec3::new(-7.15, 45.73, 7.12),
        Vec3::new(-7.04, 45.84, 7.22),
    );
    block(
        boss,
        Vec3::new(-7.15, 45.73, 7.38),
        Vec3::new(-7.04, 45.84, 7.48),
    );

    if interior == KhufuInterior::Ancient {
        // Suspended granite portcullis slabs in the south two grooves (the Leaf fills the north).
        let slab = m.part(GRANITE);
        for x in [-9.4_f32, -8.35] {
            block(
                slab,
                Vec3::new(x - 0.12, 45.55, 6.26),
                Vec3::new(x + 0.12, 46.75, 8.34),
            );
        }
        // Cedar hoisting beams above the portcullis slots.
        let beam = m.part(WOOD);
        for x in [-9.4_f32, -8.35, -7.65] {
            block(
                beam,
                Vec3::new(x - 0.09, 46.56, 6.14),
                Vec3::new(x + 0.09, 46.72, 8.46),
            );
        }
    } else {
        // Broken granite portcullis fragments pushed along the west and east edges.
        let chips = [
            ([-9.55, 6.14], [-9.18, 6.44], 0.24, GRANITE),
            ([-8.62, 6.13], [-8.28, 6.38], 0.16, GRANITE_DARK),
            ([-9.10, 8.18], [-8.72, 8.46], 0.22, GRANITE_DARK),
            ([-8.22, 8.20], [-7.84, 8.46], 0.18, GRANITE),
            ([-7.70, 6.14], [-7.42, 6.36], 0.14, GRANITE),
        ];
        for ([x0, z0], [x1, z1], h, col) in chips {
            block(
                m.part(col),
                Vec3::new(x0, Y_KING, z0),
                Vec3::new(x1, Y_KING + h, z1),
            );
        }
    }
}

/// King's Chamber granite ceiling beams, air shafts, and sarcophagus (with era fittings).
pub(super) fn kings_chamber_details(m: &mut Model, interior: KhufuInterior) {
    // 9 granite ceiling beam seams along the E–W ceiling.
    let beam = m.part(GRANITE_DARK);
    for i in 0..9 {
        let x = -17.73 + (i as f32 + 0.5) * (5.23 / 9.0);
        block(
            beam,
            Vec3::new(x - 0.04, 48.78, -2.17),
            Vec3::new(x + 0.04, 48.85, 8.3),
        );
    }
    // Air-shaft openings on north (+x) and south (-x) walls.
    let s = m.part(SHAFT_DARK);
    block(
        s,
        Vec3::new(-12.56, Y_KING + 0.9, 2.2),
        Vec3::new(-12.49, Y_KING + 1.15, 2.45),
    );
    block(
        s,
        Vec3::new(-17.74, Y_KING + 0.9, 2.2),
        Vec3::new(-17.67, Y_KING + 1.15, 2.45),
    );

    let (cx0, cx1, cz0, cz1) = (-16.25_f32, -13.97, -0.95, 0.03);
    let h = 1.05;
    kings_coffer(m, interior, (cx0, cx1, cz0, cz1), h);
    m.collide(
        Vec3::new(0.5 * (cx0 + cx1), Y_KING + 0.5 * h, 0.5 * (cz0 + cz1)),
        Vec3::new(cx1 - cx0, h, cz1 - cz0),
    );

    if interior == KhufuInterior::Ancient {
        kings_ancient_fittings(m, (cx0, cx1, cz0, cz1), h);
    }
}

fn kings_coffer(
    m: &mut Model,
    interior: KhufuInterior,
    (cx0, cx1, cz0, cz1): (f32, f32, f32, f32),
    h: f32,
) {
    let y0 = Y_KING;
    let c = m.part(GRANITE_DARK);
    block(c, Vec3::new(cx0, y0, cz0), Vec3::new(cx1, y0 + 0.16, cz1));
    block(
        c,
        Vec3::new(cx1 - 0.16, y0 + 0.16, cz0),
        Vec3::new(cx1, y0 + h, cz1),
    );
    block(
        c,
        Vec3::new(cx0 + 0.16, y0 + 0.16, cz0),
        Vec3::new(cx1 - 0.16, y0 + h, cz0 + 0.16),
    );
    if interior == KhufuInterior::Ancient {
        block(
            c,
            Vec3::new(cx0, y0 + 0.16, cz0),
            Vec3::new(cx0 + 0.16, y0 + h, cz1),
        );
        block(
            c,
            Vec3::new(cx0 + 0.16, y0 + 0.16, cz1 - 0.16),
            Vec3::new(cx1 - 0.16, y0 + h, cz1),
        );
    } else {
        // Chipped SE (-x, +z) rim corner seen after antiquity, plus floor granite fragments.
        let chip_h = h - 0.26;
        block(
            c,
            Vec3::new(cx0, y0 + 0.16, cz0),
            Vec3::new(cx0 + 0.16, y0 + h, cz1 - 0.36),
        );
        block(
            c,
            Vec3::new(cx0, y0 + 0.16, cz1 - 0.36),
            Vec3::new(cx0 + 0.16, y0 + chip_h, cz1),
        );
        block(
            c,
            Vec3::new(cx0 + 0.16, y0 + 0.16, cz1 - 0.16),
            Vec3::new(cx0 + 0.42, y0 + chip_h, cz1),
        );
        block(
            c,
            Vec3::new(cx0 + 0.42, y0 + 0.16, cz1 - 0.16),
            Vec3::new(cx1 - 0.16, y0 + h, cz1),
        );
        let shards = [
            ([-16.46, 0.14], [-16.30, 0.28], 0.10),
            ([-16.18, 0.22], [-16.02, 0.38], 0.08),
            ([-15.86, 0.18], [-15.72, 0.30], 0.06),
        ];
        for ([x0, z0], [x1, z1], sh) in shards {
            block(
                m.part(GRANITE_DARK),
                Vec3::new(x0, y0, z0),
                Vec3::new(x1, y0 + sh, z1),
            );
        }
    }
}

fn kings_ancient_fittings(m: &mut Model, (cx0, cx1, cz0, cz1): (f32, f32, f32, f32), h: f32) {
    let y0 = Y_KING;
    // Intact granite lid.
    block(
        m.part(GRANITE),
        Vec3::new(cx0 - 0.02, y0 + h, cz0 - 0.02),
        Vec3::new(cx1 + 0.02, y0 + h + 0.2, cz1 + 0.02),
    );
    // Alabaster canopic chest under a gilded wooden canopy frame.
    block(
        m.part(ALABASTER),
        Vec3::new(-15.5, y0, 1.3),
        Vec3::new(-14.7, y0 + 0.75, 2.1),
    );
    block(
        m.part(GOLD),
        Vec3::new(-15.42, y0 + 0.75, 1.38),
        Vec3::new(-14.78, y0 + 0.85, 2.02),
    );
    let wood = m.part(WOOD);
    for (px, pz) in [
        (-15.65, 1.15),
        (-14.55, 1.15),
        (-15.65, 2.25),
        (-14.55, 2.25),
    ] {
        block(
            wood,
            Vec3::new(px - 0.04, y0, pz - 0.04),
            Vec3::new(px + 0.04, y0 + 1.48, pz + 0.04),
        );
    }
    let gold = m.part(GOLD);
    block(
        gold,
        Vec3::new(-15.72, y0 + 1.46, 1.08),
        Vec3::new(-14.48, y0 + 1.56, 2.32),
    );
    // Cedar funerary chest.
    block(
        m.part(WOOD),
        Vec3::new(-17.1, y0, 4.2),
        Vec3::new(-16.1, y0 + 0.65, 5.4),
    );
    // Low alabaster offering table with three offering vessels.
    block(
        m.part(ALABASTER),
        Vec3::new(-13.6, y0, 1.2),
        Vec3::new(-12.9, y0 + 0.55, 2.2),
    );
    for (vz, h_v, col) in [(1.4, 0.24, GOLD), (1.7, 0.30, ALABASTER), (2.0, 0.22, GOLD)] {
        block(
            m.part(col),
            Vec3::new(-13.34, y0 + 0.55, vz - 0.09),
            Vec3::new(-13.16, y0 + 0.55 + h_v, vz + 0.09),
        );
    }
    // Carved cedar & gold funerary shrine box near the SW corner.
    block(
        m.part(WOOD),
        Vec3::new(-17.4, y0, -1.9),
        Vec3::new(-16.6, y0 + 1.12, -0.9),
    );
    block(
        m.part(GOLD),
        Vec3::new(-17.42, y0 + 1.12, -1.92),
        Vec3::new(-16.58, y0 + 1.22, -0.88),
    );
}

/// Rough masonry rubble along the floor edges of the Queen's Chamber breach tunnel.
pub(super) fn queen_breach_details(m: &mut Model) {
    let chunks = [
        ([-0.72, 9.5], [-0.46, 10.0], 0.18, MAMUN_STONE),
        ([0.48, 10.2], [0.72, 10.7], 0.22, MAMUN_FLOOR),
        ([-0.72, 11.1], [-0.50, 11.5], 0.14, MAMUN_FLOOR),
        ([0.46, 12.0], [0.72, 12.6], 0.20, MAMUN_STONE),
        ([-0.72, 13.0], [-0.45, 13.6], 0.24, MAMUN_STONE),
        ([0.50, 13.7], [0.72, 14.1], 0.16, MAMUN_FLOOR),
    ];
    for ([x0, z0], [x1, z1], h, col) in chunks {
        block(
            m.part(col),
            Vec3::new(x0, Y_QUEEN_FLOOR, z0),
            Vec3::new(x1, Y_QUEEN_FLOOR + h, z1),
        );
    }
}

/// Unfinished quarry benches, parallel trenches/fins, wall outcrops, ceiling ribs, and Perring's
/// stepped pit collar in the Subterranean Chamber.
pub(super) fn subterranean_details(m: &mut Model) {
    let wall = m.part(BEDROCK_WALL);
    // Stepped unfinished rock benches on the west half (z <= -2.0; flight aisle z > -1.5 clear).
    block(
        wall,
        Vec3::new(-4.08, Y_SUB_FLOOR, -5.68),
        Vec3::new(4.18, Y_SUB_FLOOR + 0.85, -3.5),
    );
    block(
        wall,
        Vec3::new(-2.4, Y_SUB_FLOOR, -3.5),
        Vec3::new(2.8, Y_SUB_FLOOR + 0.45, -2.0),
    );
    // Parallel unfinished quarry fins and trenches along the west bench apron.
    for i in 0..4 {
        let x = -1.9 + i as f32 * 1.25;
        block(
            m.part(BEDROCK_WALL),
            Vec3::new(x - 0.24, Y_SUB_FLOOR + 0.45, -3.45),
            Vec3::new(x + 0.24, Y_SUB_FLOOR + 0.72, -2.05),
        );
        block(
            m.part(BEDROCK_FLOOR),
            Vec3::new(x - 0.22, Y_SUB_FLOOR, -2.0),
            Vec3::new(x + 0.22, Y_SUB_FLOOR + 0.28, -1.58),
        );
    }
    // Faceted bedrock outcrops along the north, south, and east walls (entry mouth stays open).
    let outcrops = [
        ([3.85, -1.2], [4.18, 0.8], 1.6),
        ([3.85, 2.2], [4.18, 3.8], 1.1),
        ([-4.08, -1.4], [-3.75, 1.4], 1.5),
        ([-4.08, 5.4], [-3.75, 7.6], 1.9),
        ([-3.8, 7.9], [-1.2, 8.28], 1.4),
        ([0.2, 7.9], [2.1, 8.28], 1.2),
    ];
    for ([x0, z0], [x1, z1], h) in outcrops {
        block(
            m.part(BEDROCK_WALL),
            Vec3::new(x0, Y_SUB_FLOOR, z0),
            Vec3::new(x1, Y_SUB_FLOOR + h, z1),
        );
    }
    // Rough bedrock ceiling ribs near the top of the chamber (y = -21.7..-21.4).
    let roof = m.part(BEDROCK_ROOF);
    for x in [-3.1_f32, -0.8, 1.6, 3.3] {
        block(
            roof,
            Vec3::new(x - 0.35, Y_SUB_FLOOR + 3.72, -5.68),
            Vec3::new(x + 0.35, Y_SUB_FLOOR + 3.98, 2.2),
        );
    }
    // Low bedrock curb rim along the north (+x) and west (-z) edges of the pit.
    let curb = m.part(BEDROCK_FLOOR);
    block(
        curb,
        Vec3::new(0.8, Y_SUB_FLOOR, 0.8),
        Vec3::new(1.05, Y_SUB_FLOOR + 0.18, 3.3),
    );
    block(
        curb,
        Vec3::new(-1.7, Y_SUB_FLOOR, 0.55),
        Vec3::new(1.05, Y_SUB_FLOOR + 0.18, 0.8),
    );
    // Perring's stepped inner bedrock ledge inside the pit.
    let ledge = [
        ([0.56, 0.81], [0.79, 3.29]),
        ([-1.69, 0.81], [-1.46, 3.29]),
        ([-1.46, 0.81], [0.56, 1.04]),
        ([-1.46, 3.06], [0.56, 3.29]),
    ];
    for ([x0, z0], [x1, z1]) in ledge {
        block(
            m.part(BEDROCK_WALL),
            Vec3::new(x0, Y_SUB_FLOOR - 1.2, z0),
            Vec3::new(x1, Y_SUB_FLOOR - 0.85, z1),
        );
    }
}

/// Grotto dry-stone retaining collar and Well Shaft footholds (`Ancient`/`Forced`) or modern
/// iron ladder hugging the unbroken north wall (`x = 39.46..39.60`).
pub(super) fn grotto_and_well_details(m: &mut Model, interior: KhufuInterior) {
    // Grotto stacked dry-stone retaining collar around the Well Shaft mouth (`36.4..39.6 × 0.4..3.6`).
    // West edge stays low (y <= 2.85) so flight into the west Grotto at y = 4.0 remains clear.
    for tier in 0..4 {
        let ya = Y_GROTTO + tier as f32 * 0.65;
        let yb = ya + 0.64;
        let col = if tier % 2 == 0 {
            LIMESTONE_WALL
        } else {
            MAMUN_STONE
        };
        let b = m.part(col);
        block(b, Vec3::new(35.95, ya, 0.4), Vec3::new(36.38, yb, 3.6));
        block(b, Vec3::new(39.62, ya, 0.4), Vec3::new(40.05, yb, 3.6));
    }
    block(
        m.part(LIMESTONE_WALL),
        Vec3::new(35.95, Y_GROTTO, 0.02),
        Vec3::new(40.05, Y_GROTTO + 0.85, 0.38),
    );

    // Well Shaft north-wall climbs split below and above the Grotto opening (`y = 2.0..6.0`).
    let spans = [(Y_WELL_BOT + 0.65, Y_GROTTO - 0.2), (6.2, 21.0)];
    if interior == KhufuInterior::Modern {
        let iron = m.part(IRON);
        for (ya, yb) in spans {
            for z in [1.68_f32, 2.32] {
                block(
                    iron,
                    Vec3::new(39.48, ya, z - 0.025),
                    Vec3::new(39.58, yb, z + 0.025),
                );
            }
            let mut y = ya + 0.3;
            while y < yb - 0.2 {
                block(
                    iron,
                    Vec3::new(39.47, y - 0.025, 1.68),
                    Vec3::new(39.55, y + 0.025, 2.32),
                );
                y += 0.65;
            }
        }
    } else {
        for (ya, yb) in spans {
            let mut y = ya + 0.4;
            while y < yb - 0.2 {
                let col = if y < 6.0 {
                    BEDROCK_FLOOR
                } else {
                    LIMESTONE_FLOOR
                };
                let z = Z_MAIN - 5.3; // 2.0, centered on north wall.
                block(
                    m.part(col),
                    Vec3::new(39.45, y - 0.06, z - 0.26),
                    Vec3::new(39.59, y + 0.06, z + 0.26),
                );
                y += 0.9;
            }
        }
    }
}
