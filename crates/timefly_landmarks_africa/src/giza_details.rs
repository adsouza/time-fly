//! Architectural, masonry, bedrock, and prop details for the Great Pyramid of Khufu interior.
//!
//! Kept in a sibling module to `giza_interior` so every builder stays compact and well below the
//! complexity cap. All geometry here is purely visual (zero extra colliders) and closed
//! (`block()` or all-side `face()` quads) so interior watertightness probes see no backfaces.

use super::{
    ALABASTER, BEDROCK_FLOOR, BEDROCK_ROOF, BEDROCK_WALL, BRONZE, CASING_DOOR, CORE_STONE, GOLD,
    GRANITE, GRANITE_DARK, GRANITE_LIGHT, LIMESTONE, LIMESTONE_FLOOR, LIMESTONE_ROOF,
    LIMESTONE_WALL, MAMUN_FLOOR, MAMUN_STONE, SHAFT_DARK, SLOPE, WOOD, Y_GROTTO, Y_JUNC,
    Y_JUNC_LOW, Y_KING, Y_QUEEN, Y_QUEEN_FLOOR, Y_SUB_FLOOR, Y_WELL_BOT, Z_MAIN,
};
use crate::giza::Opening;
use crate::mine::Hall;
use crate::models::Model;
use crate::parts::{block, face};
use crate::prelude::*;
use timefly_core::landmarks::params::monuments::KhufuInterior;

const IRON: [u8; 3] = [64, 68, 74];
const SOOT: [u8; 3] = [44, 38, 34];
const FLAME_ANCIENT: [u8; 3] = [248, 198, 98];
const FLAME_TORCH: [u8; 3] = [242, 148, 62];
const LED_BODY: [u8; 3] = [48, 52, 58];
const LED_GLOW: [u8; 3] = [246, 236, 212];
const CONDUIT: [u8; 3] = [62, 66, 72];
const STEEL: [u8; 3] = [110, 118, 126];
const CONCRETE: [u8; 3] = [188, 184, 174];
const BREACH_EXT: [u8; 3] = [146, 128, 102];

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

/// Physical era-appropriate light fixture for one interior lamp, mounted tightly to the nearest
/// side wall (or standing on the floor in wide flat royal chambers) with zero extra colliders.
pub(super) fn lamp_fixture(m: &mut Model, interior: KhufuInterior, hall: &Hall, at: Vec3) {
    let dx = hall.hi.x - hall.lo.x;
    let dz = hall.hi.z - hall.lo.z;
    let dy = hall.hi.y - hall.lo.y;
    let y_floor = hall.floor(at.x);
    let vertical_shaft = dy > 20.0;

    if let Some(spot) = brazier_spot(interior, hall, at, y_floor, vertical_shaft) {
        floor_brazier(m, spot);
        return;
    }

    let mount_y = if vertical_shaft {
        at.y
    } else if hall.fall.abs() > 0.01 && dy > 5.0 {
        // Grand Gallery: clear the 0.55 m ramp, 1.10 m inset stones, and 0.95 m handrail.
        y_floor + 1.35
    } else {
        (y_floor + 1.35).min(at.y.max(y_floor + 0.9))
    };

    if dz > 2.5 * dx {
        wall_fixture_x(m, interior, hall.hi.x, mount_y, at.z, y_floor);
        return;
    }
    let z_wall = if vertical_shaft || at.z < 0.5 * (hall.lo.z + hall.hi.z) {
        hall.lo.z
    } else {
        hall.hi.z
    };
    let inward = if z_wall == hall.lo.z {
        1.0_f32
    } else {
        -1.0_f32
    };
    let near_niche = at.x.abs() < 1.0 && z_wall > 8.1 && (20.0..22.0).contains(&y_floor);
    let x_safe = if near_niche { 1.35 } else { at.x };
    wall_fixture_z(m, interior, x_safe, mount_y, z_wall, inward, y_floor);
}

fn brazier_spot(
    interior: KhufuInterior,
    hall: &Hall,
    at: Vec3,
    y_floor: f32,
    vertical_shaft: bool,
) -> Option<Vec3> {
    let wide_chamber = hall.hi.x - hall.lo.x > 4.0 && hall.hi.z - hall.lo.z > 4.0;
    if interior != KhufuInterior::Ancient || vertical_shaft || !wide_chamber || at.y <= 10.0 {
        return None;
    }
    let (z_in, x_pos) = if at.z < 0.5 * (hall.lo.z + hall.hi.z) {
        (hall.lo.z + 0.24, at.x)
    } else {
        let near_niche = at.x.abs() < 1.0 && hall.hi.z < 8.4 && y_floor < 30.0;
        (hall.hi.z - 0.24, if near_niche { 1.3 } else { at.x })
    };
    Some(Vec3::new(x_pos, y_floor, z_in))
}

fn floor_brazier(m: &mut Model, base: Vec3) {
    block(
        m.part(LIMESTONE),
        Vec3::new(base.x - 0.20, base.y, base.z - 0.20),
        Vec3::new(base.x + 0.20, base.y + 0.22, base.z + 0.20),
    );
    let bronze = m.part(BRONZE);
    block(
        bronze,
        Vec3::new(base.x - 0.06, base.y + 0.22, base.z - 0.06),
        Vec3::new(base.x + 0.06, base.y + 0.88, base.z + 0.06),
    );
    block(
        bronze,
        Vec3::new(base.x - 0.16, base.y + 0.88, base.z - 0.16),
        Vec3::new(base.x + 0.16, base.y + 1.02, base.z + 0.16),
    );
    block(
        m.part(FLAME_ANCIENT),
        Vec3::new(base.x - 0.06, base.y + 1.02, base.z - 0.06),
        Vec3::new(base.x + 0.06, base.y + 1.18, base.z + 0.06),
    );
}

fn wall_fixture_z(
    m: &mut Model,
    interior: KhufuInterior,
    x: f32,
    y: f32,
    z_wall: f32,
    inward: f32,
    y_floor: f32,
) {
    let z_span = |a: f32, b: f32| {
        let p0 = z_wall + inward * a;
        let p1 = z_wall + inward * b;
        (p0.min(p1), p0.max(p1))
    };
    match interior {
        KhufuInterior::Ancient => {
            let (za, zb) = z_span(0.0, 0.14);
            block(
                m.part(BRONZE),
                Vec3::new(x - 0.08, y - 0.06, za),
                Vec3::new(x + 0.08, y + 0.04, zb),
            );
            let (fa, fb) = z_span(0.05, 0.13);
            block(
                m.part(FLAME_ANCIENT),
                Vec3::new(x - 0.04, y + 0.04, fa),
                Vec3::new(x + 0.04, y + 0.16, fb),
            );
        }
        KhufuInterior::Forced => {
            let (za, zb) = z_span(0.0, 0.13);
            block(
                m.part(IRON),
                Vec3::new(x - 0.05, y - 0.12, za),
                Vec3::new(x + 0.05, y + 0.02, zb),
            );
            let (ta, tb) = z_span(0.06, 0.12);
            block(
                m.part(WOOD),
                Vec3::new(x - 0.03, y - 0.08, ta),
                Vec3::new(x + 0.03, y + 0.14, tb),
            );
            block(
                m.part(FLAME_TORCH),
                Vec3::new(x - 0.04, y + 0.14, ta),
                Vec3::new(x + 0.04, y + 0.28, tb),
            );
            let (sa, sb) = z_span(0.0, 0.015);
            block(
                m.part(SOOT),
                Vec3::new(x - 0.12, y + 0.22, sa),
                Vec3::new(x + 0.12, y + 0.56, sb),
            );
        }
        KhufuInterior::Modern => {
            let (za, zb) = z_span(0.0, 0.06);
            block(
                m.part(LED_BODY),
                Vec3::new(x - 0.28, y - 0.06, za),
                Vec3::new(x + 0.28, y + 0.06, zb),
            );
            let (ga, gb) = z_span(0.04, 0.075);
            block(
                m.part(LED_GLOW),
                Vec3::new(x - 0.24, y - 0.03, ga),
                Vec3::new(x + 0.24, y + 0.03, gb),
            );
            let (ca, cb) = z_span(0.0, 0.03);
            block(
                m.part(CONDUIT),
                Vec3::new(x - 0.45, y_floor + 0.06, ca),
                Vec3::new(x + 0.45, y_floor + 0.10, cb),
            );
        }
    }
}

fn wall_fixture_x(
    m: &mut Model,
    interior: KhufuInterior,
    x_wall: f32,
    y: f32,
    z: f32,
    y_floor: f32,
) {
    match interior {
        KhufuInterior::Ancient => {
            block(
                m.part(BRONZE),
                Vec3::new(x_wall - 0.14, y - 0.06, z - 0.08),
                Vec3::new(x_wall, y + 0.04, z + 0.08),
            );
            block(
                m.part(FLAME_ANCIENT),
                Vec3::new(x_wall - 0.13, y + 0.04, z - 0.04),
                Vec3::new(x_wall - 0.05, y + 0.16, z + 0.04),
            );
        }
        KhufuInterior::Forced => {
            block(
                m.part(IRON),
                Vec3::new(x_wall - 0.13, y - 0.12, z - 0.05),
                Vec3::new(x_wall, y + 0.02, z + 0.05),
            );
            block(
                m.part(WOOD),
                Vec3::new(x_wall - 0.12, y - 0.08, z - 0.03),
                Vec3::new(x_wall - 0.06, y + 0.14, z + 0.03),
            );
            block(
                m.part(FLAME_TORCH),
                Vec3::new(x_wall - 0.12, y + 0.14, z - 0.04),
                Vec3::new(x_wall - 0.06, y + 0.28, z + 0.04),
            );
            block(
                m.part(SOOT),
                Vec3::new(x_wall - 0.015, y + 0.22, z - 0.12),
                Vec3::new(x_wall, y + 0.56, z + 0.12),
            );
        }
        KhufuInterior::Modern => {
            block(
                m.part(LED_BODY),
                Vec3::new(x_wall - 0.06, y - 0.06, z - 0.28),
                Vec3::new(x_wall, y + 0.06, z + 0.28),
            );
            block(
                m.part(LED_GLOW),
                Vec3::new(x_wall - 0.075, y - 0.03, z - 0.24),
                Vec3::new(x_wall - 0.04, y + 0.03, z + 0.24),
            );
            block(
                m.part(CONDUIT),
                Vec3::new(x_wall - 0.03, y_floor + 0.06, z - 0.45),
                Vec3::new(x_wall, y_floor + 0.10, z + 0.45),
            );
        }
    }
}

/// Rough broken masonry rubble lining the outer floor edges of Al-Ma'mun's Tunnel (`Forced`).
pub(super) fn mamun_rubble(m: &mut Model) {
    let mut x = 72.5_f32;
    let mut i = 0u32;
    while x < 102.0 {
        let side = if i.is_multiple_of(2) {
            1.0_f32
        } else {
            -1.0_f32
        };
        let (za, zb) = if side > 0.0 {
            (0.68, 0.96)
        } else {
            (-0.96, -0.68)
        };
        let h = 0.12 + (i % 3) as f32 * 0.07;
        let col = if i.is_multiple_of(2) {
            MAMUN_STONE
        } else {
            MAMUN_FLOOR
        };
        block(
            m.part(col),
            Vec3::new(x, Y_JUNC, za),
            Vec3::new(x + 0.55, Y_JUNC + h, zb),
        );
        x += 2.6;
        i += 1;
    }
    for (za, zb, xa, xb, h) in [
        (1.6, 2.2, 69.25, 69.52, 0.22),
        (3.1, 3.8, 70.92, 71.18, 0.18),
        (4.6, 5.2, 69.25, 69.50, 0.26),
    ] {
        block(
            m.part(MAMUN_STONE),
            Vec3::new(xa, Y_JUNC, za),
            Vec3::new(xb, Y_JUNC + h, zb),
        );
    }
}

/// Expanded `Modern` wooden visitor walkways, cleats, handrails, and east-side Junction bridge.
pub(super) fn modern_walkways(m: &mut Model, x_mamun_door: f32) {
    mamun_walkway(m, x_mamun_door);
    junction_bridge(m);
    ascending_walkway(m);
    horizontal_queen_walkway(m);
}

fn mamun_walkway(m: &mut Model, x_mamun_door: f32) {
    let wb = m.part(WOOD);
    // N–S leg along Al-Ma'mun's Tunnel.
    block(
        wb,
        Vec3::new(69.6, Y_JUNC, -0.58),
        Vec3::new(x_mamun_door - 0.1, Y_JUNC + 0.08, 0.58),
    );
    let mut x = 70.5_f32;
    while x < x_mamun_door - 0.6 {
        block(
            wb,
            Vec3::new(x - 0.05, Y_JUNC + 0.08, -0.54),
            Vec3::new(x + 0.05, Y_JUNC + 0.11, 0.54),
        );
        x += 1.4;
    }
    for rz in [-0.62_f32, 0.62] {
        wb.prism(
            Vec3::new(71.0, Y_JUNC + 0.92, rz),
            Vec3::new(x_mamun_door - 0.2, Y_JUNC + 0.92, rz),
            0.03,
        );
        let mut px = 71.0_f32;
        while px < x_mamun_door - 0.4 {
            wb.prism(
                Vec3::new(px, Y_JUNC, rz),
                Vec3::new(px, Y_JUNC + 0.92, rz),
                0.025,
            );
            px += 3.2;
        }
    }
    // E–W turn connecting into the Junction room.
    block(
        wb,
        Vec3::new(69.6, Y_JUNC, 0.58),
        Vec3::new(70.8, Y_JUNC + 0.08, 6.22),
    );
    for rx in [69.56_f32, 70.84] {
        wb.prism(
            Vec3::new(rx, Y_JUNC + 0.92, 0.7),
            Vec3::new(rx, Y_JUNC + 0.92, 6.18),
            0.03,
        );
        for pz in [0.9_f32, 3.4, 5.9] {
            wb.prism(
                Vec3::new(rx, Y_JUNC, pz),
                Vec3::new(rx, Y_JUNC + 0.92, pz),
                0.025,
            );
        }
    }
}

fn junction_bridge(m: &mut Model) {
    // Slatted east-side footbridge keeping z <= 7.70 completely open over the dive drop at z = 7.3.
    let wb = m.part(WOOD);
    let mut x = 68.1_f32;
    while x < 72.35 {
        block(
            wb,
            Vec3::new(x, Y_JUNC - 0.12, 7.72),
            Vec3::new((x + 0.28).min(72.45), Y_JUNC, 8.46),
        );
        x += 0.36;
    }
    for sz in [7.78_f32, 8.38] {
        block(
            wb,
            Vec3::new(68.05, Y_JUNC - 0.22, sz - 0.05),
            Vec3::new(72.45, Y_JUNC - 0.12, sz + 0.05),
        );
    }
    for lx in [69.0_f32, 71.5] {
        block(
            wb,
            Vec3::new(lx - 0.06, Y_JUNC_LOW, 7.74),
            Vec3::new(lx + 0.06, Y_JUNC - 0.12, 7.86),
        );
    }
    wb.prism(
        Vec3::new(68.1, Y_JUNC + 0.92, 7.75),
        Vec3::new(72.4, Y_JUNC + 0.92, 7.75),
        0.03,
    );
    for px in [68.2_f32, 70.25, 72.3] {
        wb.prism(
            Vec3::new(px, Y_JUNC, 7.75),
            Vec3::new(px, Y_JUNC + 0.92, 7.75),
            0.025,
        );
    }
}

fn ascending_walkway(m: &mut Model) {
    let wb = m.part(WOOD);
    let fy = |x: f32| Y_QUEEN - SLOPE * (x - 40.0);
    let at = |x: f32, up: f32, z: f32| Vec3::new(x, fy(x) + up, z);
    sloped_box(wb, [40.0, 68.0], [6.82, 7.78], fy, [0.0, 0.08]);
    for i in 0..30 {
        let x = 40.45 + i as f32 * 0.9;
        block(
            wb,
            Vec3::new(x - 0.05, fy(x) + 0.08, 6.86),
            Vec3::new(x + 0.05, fy(x) + 0.12, 7.74),
        );
    }
    for rz in [6.72_f32, 7.88] {
        wb.prism(at(40.0, 0.92, rz), at(68.0, 0.92, rz), 0.03);
        let mut px = 40.6_f32;
        while px < 67.6 {
            wb.prism(at(px, 0.0, rz), at(px, 0.92, rz), 0.025);
            px += 3.5;
        }
    }
}

fn horizontal_queen_walkway(m: &mut Model) {
    let wb = m.part(WOOD);
    block(
        wb,
        Vec3::new(5.1, Y_QUEEN, 6.82),
        Vec3::new(36.0, Y_QUEEN + 0.08, 7.78),
    );
    for rz in [6.72_f32, 7.88] {
        wb.prism(
            Vec3::new(5.2, Y_QUEEN + 0.88, rz),
            Vec3::new(35.8, Y_QUEEN + 0.88, rz),
            0.03,
        );
        let mut px = 5.6_f32;
        while px < 35.5 {
            wb.prism(
                Vec3::new(px, Y_QUEEN, rz),
                Vec3::new(px, Y_QUEEN + 0.88, rz),
                0.025,
            );
            px += 3.8;
        }
    }
    // Three stepped timber treads down into the Queen's Chamber floor level.
    for (xa, xb, h) in [(4.25, 5.1, 0.44), (3.42, 4.25, 0.28), (2.6, 3.42, 0.12)] {
        block(
            wb,
            Vec3::new(xa, Y_QUEEN_FLOOR, 6.82),
            Vec3::new(xb, Y_QUEEN_FLOOR + h, 7.78),
        );
    }
}

/// Era-specific exterior portal framing around the Original and Al-Ma'mun entrances.
pub(super) fn portal_era_framing(
    m: &mut Model,
    interior: KhufuInterior,
    orig: bool,
    colour: [u8; 3],
    open: Opening,
    x_door: f32,
    face_at: &impl Fn(f32) -> f32,
) {
    let [z0, z1, y0, y1] = open;
    let x_out_lo = face_at(y0) + 0.15;
    let x_out_hi = face_at(y1) + 0.15;

    if orig && interior == KhufuInterior::Ancient {
        // Flush smooth Tura casing trim hinting at Strabo's concealed swivel-stone door.
        let b = m.part(colour);
        for z_range in [[z0 - 0.22, z0], [z1, z1 + 0.22]] {
            block(
                b,
                Vec3::new(x_door - 0.1, y0 - 0.18, z_range[0]),
                Vec3::new(x_out_hi - 0.08, y1 + 0.22, z_range[1]),
            );
        }
        block(
            b,
            Vec3::new(x_door - 0.1, y1, z0 - 0.22),
            Vec3::new(x_out_hi - 0.08, y1 + 0.22, z1 + 0.22),
        );
        let pivot = m.part(CASING_DOOR);
        for zp in [z0 + 0.15, z1 - 0.15] {
            block(
                pivot,
                Vec3::new(x_out_hi - 0.14, y1 - 0.02, zp - 0.07),
                Vec3::new(x_out_hi - 0.04, y1 + 0.08, zp + 0.07),
            );
        }
        return;
    }

    if !orig && interior == KhufuInterior::Forced {
        breached_mamun_frame(m, open, x_door, face_at);
        return;
    }

    let b = m.part(colour);
    for z_range in [[z0 - 0.7, z0], [z1, z1 + 0.7]] {
        block(
            b,
            Vec3::new(x_door - 0.3, y0 - 0.5, z_range[0]),
            Vec3::new(x_out_hi, y1 + 0.9, z_range[1]),
        );
    }
    block(
        b,
        Vec3::new(x_door - 0.3, y1, z0 - 0.7),
        Vec3::new(x_out_hi, y1 + 0.9, z1 + 0.7),
    );
    block(
        b,
        Vec3::new(x_door - 0.3, y0 - 0.5, z0 - 0.7),
        Vec3::new(x_out_lo, y0, z1 + 0.7),
    );

    if orig {
        orig_chevron_gable(m, colour, open, x_door, face_at);
    } else if interior == KhufuInterior::Modern {
        modern_mamun_entry(m, open, x_out_lo);
    }
}

fn orig_chevron_gable(
    m: &mut Model,
    colour: [u8; 3],
    [z0, z1, _, y1]: Opening,
    x_door: f32,
    face_at: &impl Fn(f32) -> f32,
) {
    let z_mid = 0.5 * (z0 + z1);
    for side in [-1.0_f32, 1.0] {
        for layer in [0.0_f32, 1.1] {
            let y_eave = y1 + 0.7 + layer;
            let y_peak = y1 + 3.4 + layer;
            let z_out = z_mid + side * 2.8;
            let x_in = x_door - 0.4;
            let x_front_eave = face_at(y_eave) + 0.35;
            let x_front_peak = face_at(y_peak) + 0.35;
            let b = m.part(if layer == 0.0 {
                colour
            } else {
                [204, 186, 152]
            });
            face(
                b,
                &[
                    Vec3::new(x_in, y_eave, z_out),
                    Vec3::new(x_front_eave, y_eave, z_out),
                    Vec3::new(x_front_peak, y_peak, z_mid),
                    Vec3::new(x_in, y_peak, z_mid),
                ],
                Vec3::new(0.0, 1.0, side),
            );
            face(
                b,
                &[
                    Vec3::new(x_front_eave, y_eave, z_out),
                    Vec3::new(x_front_peak, y_peak, z_mid),
                    Vec3::new(x_front_peak, y_peak + 0.95, z_mid),
                    Vec3::new(x_front_eave, y_eave + 0.95, z_out),
                ],
                Vec3::X,
            );
            face(
                b,
                &[
                    Vec3::new(x_in, y_eave + 0.95, z_out),
                    Vec3::new(x_front_eave, y_eave + 0.95, z_out),
                    Vec3::new(x_front_peak, y_peak + 0.95, z_mid),
                    Vec3::new(x_in, y_peak + 0.95, z_mid),
                ],
                Vec3::new(0.0, 1.0, side),
            );
        }
    }
}

fn breached_mamun_frame(
    m: &mut Model,
    [z0, z1, y0, y1]: Opening,
    x_door: f32,
    face_at: &impl Fn(f32) -> f32,
) {
    let chunks = [
        (z0 - 0.85, z0 - 0.02, y0 - 0.4, y0 + 0.9, 0.38, CORE_STONE),
        (z0 - 1.05, z0 - 0.02, y0 + 0.85, y1 + 0.1, 0.28, BREACH_EXT),
        (z0 - 0.72, z0 + 0.15, y1 + 0.02, y1 + 0.85, 0.42, CORE_STONE),
        (z1 + 0.02, z1 + 0.92, y0 - 0.3, y0 + 1.2, 0.34, BREACH_EXT),
        (z1 + 0.02, z1 + 1.15, y0 + 1.1, y1 + 0.3, 0.44, CORE_STONE),
        (z1 - 0.2, z1 + 0.78, y1 + 0.02, y1 + 0.95, 0.30, BREACH_EXT),
        (z0 - 0.1, z1 + 0.1, y1 + 0.02, y1 + 0.58, 0.26, CORE_STONE),
        (z0 - 0.3, z1 + 0.3, y1 + 0.52, y1 + 1.15, 0.18, BREACH_EXT),
        (z0 - 0.6, z1 + 0.6, y0 - 0.52, y0 - 0.01, 0.24, CORE_STONE),
    ];
    for (za, zb, ya, yb, out, col) in chunks {
        let x_out = face_at(0.5 * (ya + yb)) + out;
        block(
            m.part(col),
            Vec3::new(x_door - 0.25, ya, za),
            Vec3::new(x_out, yb, zb),
        );
    }
}

fn modern_mamun_entry(m: &mut Model, [z0, z1, y0, _]: Opening, x_out_lo: f32) {
    // Concrete tourist entry steps strictly below y0 = Y_JUNC and flanking steel handrails.
    let concrete = m.part(CONCRETE);
    for (i, (depth, h)) in [(0.75_f32, 0.26_f32), (1.45, 0.52), (2.2, 0.78)]
        .into_iter()
        .enumerate()
    {
        let xa = x_out_lo + i as f32 * 0.72;
        block(
            concrete,
            Vec3::new(xa, y0 - h, z0 - 0.55),
            Vec3::new(x_out_lo + depth, y0 - (h - 0.26), z1 + 0.55),
        );
    }
    let steel = m.part(STEEL);
    for rz in [z0 - 0.35, z1 + 0.35] {
        for h_rail in [0.52_f32, 0.96] {
            steel.prism(
                Vec3::new(x_out_lo + 0.05, y0 + h_rail, rz),
                Vec3::new(x_out_lo + 2.45, y0 - 0.55 + h_rail, rz),
                0.03,
            );
        }
        for i in 0..3 {
            let t = i as f32 / 2.0;
            let px = x_out_lo + 0.1 + t * 2.3;
            let py = y0 - t * 0.55;
            steel.prism(
                Vec3::new(px, py - 0.1, rz),
                Vec3::new(px, py + 0.96, rz),
                0.03,
            );
        }
    }
}
