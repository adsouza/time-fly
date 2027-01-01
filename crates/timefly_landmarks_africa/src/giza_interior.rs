//! Enterable interior of the Great Pyramid of Khufu (`giza-khufu`).
//!
//! Model coordinates (with `yaw_deg: 359.94`):
//! - `+x`: north (north face is at `x = +face_at(y)`, inward is `-x`)
//! - `+z`: east (main passage axis sits at `Z_MAIN = 7.3`; Al-Ma'mun's tunnel sits at `z = 0.0`)
//! - `+y`: up (`y = 0` is `base_m`, `0.3 m` below the graded desert pad)
//!
//! Passages are widened comfortably to ~2.0 m × 2.4 m (matching the royal tombs) while chambers
//! and the Grand Gallery follow surveyed dimensions. Exterior portal surrounds use `ext_finish`
//! (`Finish::Plaster` / `Finish::Stone`) so they stay sunlit while `Dusk` darkens the
//! `Finish::Matte` interior and room-scoped lamps light it.

use crate::carved::Cutting;
use crate::doors::{Door, OAK};
use crate::giza::Opening;
use crate::mine::{Hall, Mine};
use crate::models::{Dusk, Finish, Model};
use crate::parts::{block, face};
use crate::prelude::*;
use timefly_core::landmarks::params::monuments::{Casing, KhufuInterior, Pyramid};

/// Main passage axis east of the pyramid centreline (m).
pub(crate) const Z_MAIN: f32 = 7.3;
/// Half width of comfortable passages (m → 2.0 m wide).
const HALF_W: f32 = 1.0;
/// Height of level passages (m).
const PASS_H: f32 = 2.4;
/// Drawn height of sloped passages (m) so stepped `Mine::collide` boxes stay strictly inside.
const SLOPE_DRAW_H: f32 = 2.9;
/// Collider height of sloped passages (m): steps vary ±0.35 m → clear height ∈ [2.20, 2.90] m.
const SLOPE_COL_H: f32 = 2.55;
/// Passage slope magnitude (tan ~26.57°).
const SLOPE: f32 = 0.50;

/// Key floor elevations (m above `base_m`).
const Y_ORIG: f32 = 17.0;
const Y_JUNC: f32 = 7.25;
const Y_JUNC_LOW: f32 = 3.6;
const Y_GROTTO: f32 = 2.0;
const Y_WELL_BOT: f32 = -10.65;
const Y_SUB_FLOOR: f32 = -25.4;
const Y_QUEEN: f32 = 21.25;
const Y_QUEEN_FLOOR: f32 = 20.75;
const Y_GG_START: f32 = 24.0;
const Y_KING: f32 = 43.0;

/// Main passage north-face opening (`[z0, z1, y0, y1]`).
const ORIG_OPEN: Opening = [Z_MAIN - HALF_W, Z_MAIN + HALF_W, Y_ORIG, Y_ORIG + PASS_H];
/// Al-Ma'mun's forced tunnel north-face opening (`[z0, z1, y0, y1]`).
const MAMUN_OPEN: Opening = [-HALF_W, HALF_W, Y_JUNC, Y_JUNC + PASS_H];

#[path = "giza_bonus.rs"]
mod bonus;
#[path = "giza_details.rs"]
mod details;

// Interior palette (`Finish::Matte`).
const LIMESTONE: [u8; 3] = [196, 178, 144];
const LIMESTONE_ALT: [u8; 3] = [188, 170, 136];
const LIMESTONE_WALL: [u8; 3] = [184, 165, 132];
const LIMESTONE_WALL_ALT: [u8; 3] = [174, 155, 122];
const LIMESTONE_FLOOR: [u8; 3] = [156, 138, 108];
const LIMESTONE_ROOF: [u8; 3] = [168, 150, 118];
const MAMUN_STONE: [u8; 3] = [142, 126, 100];
const MAMUN_FLOOR: [u8; 3] = [122, 106, 84];
const BEDROCK_WALL: [u8; 3] = [118, 108, 92];
const BEDROCK_ROOF: [u8; 3] = [104, 96, 82];
const BEDROCK_FLOOR: [u8; 3] = [96, 88, 76];
const PIT_DARK: [u8; 3] = [58, 52, 46];
const GRANITE: [u8; 3] = [138, 86, 74];
const GRANITE_ALT: [u8; 3] = [126, 77, 66];
const GRANITE_LIGHT: [u8; 3] = [150, 96, 82];
const GRANITE_DARK: [u8; 3] = [108, 66, 58];
const GRANITE_FLOOR: [u8; 3] = [118, 74, 64];
const SHAFT_DARK: [u8; 3] = [28, 22, 18];
const WOOD: [u8; 3] = [128, 88, 52];
const BRONZE: [u8; 3] = [132, 98, 56];
const GOLD: [u8; 3] = [212, 172, 72];
const ALABASTER: [u8; 3] = [228, 218, 194];
const CASING_DOOR: [u8; 3] = [208, 194, 164];
const CORE_STONE: [u8; 3] = [184, 162, 126];
const CASING_STONE: [u8; 3] = [226, 214, 186];

const OIL: Vec3 = Vec3::new(1.0, 0.72, 0.42);
const ELECTRIC: Vec3 = Vec3::new(1.0, 0.90, 0.76);

/// Active north-face openings for the given historical stage.
pub(crate) fn openings(interior: KhufuInterior) -> Vec<Opening> {
    let mut out = vec![ORIG_OPEN];
    if has_mamun(interior) {
        out.push(MAMUN_OPEN);
    }
    out
}

/// Terrain cutouts where the Lower Descending Passage and Well Shaft cross the desert pad.
pub fn mouths() -> [crate::Mouth; 2] {
    [
        // Lower Descending Passage piercing the desert pad around x = 55.6..61.4.
        crate::Mouth {
            ends: [
                bevy_math::DVec3::new(54.5, -1.0, f64::from(Z_MAIN)),
                bevy_math::DVec3::new(63.0, -1.0, f64::from(Z_MAIN)),
            ],
            half_width_m: 1.8,
            height_m: 3.0,
        },
        // Well Shaft piercing the desert pad at (x = 36.4..39.6, z = 0.4..3.6).
        crate::Mouth {
            ends: [
                bevy_math::DVec3::new(36.0, -1.0, 2.0),
                bevy_math::DVec3::new(40.0, -1.0, 2.0),
            ],
            half_width_m: 2.2,
            height_m: 3.0,
        },
    ]
}

fn has_mamun(interior: KhufuInterior) -> bool {
    matches!(interior, KhufuInterior::Forced | KhufuInterior::Modern)
}

struct KhufuHalls {
    orig_vestibule: Hall,
    orig_porch: Hall,
    nfc_hatch: Hall,
    nfc_chamber: Hall,
    desc_upper: Hall,
    junction: Hall,
    mamun_ns: Hall,
    mamun_ew: Hall,
    mamun_porch: Hall,
    desc_mid: Hall,
    well_landing: Hall,
    desc_deep: Hall,
    sub_entry: Hall,
    sub_niche: Hall,
    sub_chamber: Hall,
    sub_pit: Hall,
    sub_south: Hall,
    well_top_conn: Hall,
    well_shaft: Hall,
    grotto: Hall,
    well_bottom_conn: Hall,
    ascending: Hall,
    gg_landing: Hall,
    queen_passage: Hall,
    queen_step: Hall,
    queen_chamber: Hall,
    queen_breach: Hall,
    grand_gallery: Hall,
    gg_top: Hall,
    ante_entry: Hall,
    antechamber: Hall,
    king_entry: Hall,
    kings_chamber: Hall,
    davison_tunnel: Hall,
    davison_chamber: Hall,
    wellington_chamber: Hall,
    nelson_chamber: Hall,
    arbuthnot_chamber: Hall,
    campbell_chamber: Hall,
    vyse_shaft: Hall,
}

fn paint_tri(wall: [u8; 3], roof: [u8; 3], floor: [u8; 3], out: Vec3) -> [u8; 3] {
    if out.y > 0.5 {
        floor
    } else if out.y < -0.5 {
        roof
    } else {
        wall
    }
}

fn paint_coursed(
    at: Vec3,
    out: Vec3,
    courses: &[f32],
    wall_a: [u8; 3],
    wall_b: [u8; 3],
    roof: [u8; 3],
    floor: [u8; 3],
) -> [u8; 3] {
    let wall = if out.y.abs() < 0.5 && courses.iter().filter(|&&c| at.y > c).count() % 2 == 1 {
        wall_b
    } else {
        wall_a
    };
    paint_tri(wall, roof, floor, out)
}

fn paint_well(at: Vec3, out: Vec3) -> [u8; 3] {
    if at.y < 6.0 {
        paint_tri(BEDROCK_WALL, BEDROCK_ROOF, BEDROCK_FLOOR, out)
    } else {
        paint_tri(LIMESTONE_WALL, LIMESTONE_ROOF, LIMESTONE_FLOOR, out)
    }
}

fn paint_sub(at: Vec3, out: Vec3) -> [u8; 3] {
    if at.y < Y_SUB_FLOOR - 0.1 {
        PIT_DARK
    } else {
        paint_tri(BEDROCK_WALL, BEDROCK_ROOF, BEDROCK_FLOOR, out)
    }
}

const QUEEN_COURSES: &[f32] = &[21.6, 22.5, 23.4, 24.3, 25.2];
const TOP_COURSES: &[f32] = &[44.17, 45.34, 46.50, 47.67];
const LANDING_COURSES: &[f32] = &[22.4, 23.6, 25.2, 26.8, 28.4, 30.0, 31.4];
const JUNCTION_COURSES: &[f32] = &[4.8, 6.0, 7.25, 8.5];

fn paint_queen(at: Vec3, out: Vec3) -> [u8; 3] {
    if at.z > 9.25 {
        paint_tri(MAMUN_STONE, MAMUN_STONE, MAMUN_FLOOR, out)
    } else {
        paint_coursed(
            at,
            out,
            QUEEN_COURSES,
            LIMESTONE,
            LIMESTONE_ALT,
            LIMESTONE_ROOF,
            LIMESTONE_FLOOR,
        )
    }
}

fn paint_royal(at: Vec3, out: Vec3) -> [u8; 3] {
    if at.y > 63.3 {
        return paint_coursed(
            at,
            out,
            &[64.4, 65.2],
            LIMESTONE,
            LIMESTONE_ALT,
            LIMESTONE_ROOF,
            GRANITE_FLOOR,
        );
    }
    if at.y > 49.5 {
        return paint_coursed(
            at,
            out,
            &[51.0, 54.4, 57.8, 61.2],
            LIMESTONE_WALL,
            MAMUN_STONE,
            GRANITE_DARK,
            GRANITE_FLOOR,
        );
    }
    if at.x < -6.55 {
        paint_coursed(
            at,
            out,
            TOP_COURSES,
            GRANITE,
            GRANITE_ALT,
            GRANITE_DARK,
            GRANITE_FLOOR,
        )
    } else {
        paint_coursed(
            at,
            out,
            TOP_COURSES,
            LIMESTONE_WALL,
            LIMESTONE_WALL_ALT,
            LIMESTONE_ROOF,
            LIMESTONE_FLOOR,
        )
    }
}

fn build_halls(x_orig_door: f32, x_mamun_door: f32) -> KhufuHalls {
    KhufuHalls {
        orig_vestibule: Hall::level(
            [92.0, x_orig_door + 0.2],
            [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
            Y_ORIG,
            PASS_H,
        ),
        orig_porch: Hall::level(
            [x_orig_door, x_orig_door + 2.5],
            [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
            Y_ORIG,
            PASS_H,
        ),
        nfc_hatch: Hall::level([92.1, 93.9], [6.4, 8.2], 19.2, 1.8),
        nfc_chamber: Hall::level([85.5, 94.0], [6.2, 8.4], 20.6, 1.8),
        // Descending going south (-x): higher at north (hi.x), lower at south (lo.x) -> negative fall.
        desc_upper: Hall {
            fall: -SLOPE,
            ..Hall::level(
                [72.0, 92.5],
                [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
                Y_JUNC - 0.25,
                SLOPE_COL_H,
            )
        },
        junction: Hall::level(
            [68.0, 72.5],
            [6.1, 8.5],
            Y_JUNC_LOW,
            (Y_JUNC + 2.6) - Y_JUNC_LOW,
        ),
        mamun_ns: Hall::level(
            [69.2, x_mamun_door + 0.2],
            [-HALF_W, HALF_W],
            Y_JUNC,
            PASS_H,
        ),
        mamun_ew: Hall::level([69.2, 71.2], [0.0, 6.3], Y_JUNC, PASS_H),
        mamun_porch: Hall::level(
            [x_mamun_door, x_mamun_door + 2.5],
            [-HALF_W, HALF_W],
            Y_JUNC,
            PASS_H,
        ),
        // Lower Descending Passage split by a level landing at the Well Shaft mouth.
        desc_mid: Hall {
            fall: -SLOPE,
            ..Hall::level(
                [39.3, 68.4],
                [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
                Y_WELL_BOT - 0.1,
                SLOPE_COL_H,
            )
        },
        well_landing: Hall::level(
            [36.5, 39.5],
            [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
            Y_WELL_BOT,
            SLOPE_DRAW_H,
        ),
        desc_deep: Hall {
            fall: -SLOPE,
            ..Hall::level(
                [6.8, 36.7],
                [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
                Y_SUB_FLOOR - 0.1,
                SLOPE_COL_H,
            )
        },
        sub_entry: Hall::level(
            [4.1, 7.2],
            [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
            Y_SUB_FLOOR,
            PASS_H,
        ),
        sub_niche: Hall::level([4.8, 6.2], [5.0, 6.5], Y_SUB_FLOOR, PASS_H),
        sub_chamber: Hall::level([-4.1, 4.2], [-5.7, 8.3], Y_SUB_FLOOR, 4.0),
        sub_pit: Hall::level([-1.7, 0.8], [0.8, 3.3], Y_SUB_FLOOR - 3.2, 3.4),
        sub_south: Hall::level([-18.0, -4.0], [3.0, 5.0], Y_SUB_FLOOR, 2.2),
        // Well Shaft & Grotto connecting the Grand Gallery landing down to the Lower Descending Passage.
        well_top_conn: Hall::level([37.0, 39.0], [2.0, 6.2], Y_QUEEN, PASS_H),
        well_shaft: Hall::level(
            [36.4, 39.6],
            [0.4, 3.6],
            Y_WELL_BOT,
            (Y_QUEEN + PASS_H) - Y_WELL_BOT,
        ),
        grotto: Hall::level([35.0, 41.0], [-1.0, 4.5], Y_GROTTO, 4.0),
        well_bottom_conn: Hall::level([37.0, 39.0], [2.0, 6.5], Y_WELL_BOT, PASS_H),
        // Ascending going south (-x): lower at north (hi.x), higher at south (lo.x) -> positive fall.
        ascending: Hall {
            fall: SLOPE,
            ..Hall::level(
                [39.6, 68.4],
                [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
                Y_QUEEN + 0.2,
                SLOPE_COL_H,
            )
        },
        gg_landing: Hall::level([35.9, 40.4], [5.8, 8.8], Y_QUEEN, 33.0 - Y_QUEEN),
        queen_passage: Hall::level(
            [5.0, 36.2],
            [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
            Y_QUEEN,
            2.3,
        ),
        queen_step: Hall::level(
            [2.5, 5.2],
            [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
            Y_QUEEN_FLOOR,
            2.8,
        ),
        queen_chamber: Hall::level([-2.6, 2.6], [2.5, 8.3], Y_QUEEN_FLOOR, 6.05),
        queen_breach: Hall::level([-0.75, 0.75], [8.0, 14.5], Y_QUEEN_FLOOR, 2.0),
        grand_gallery: Hall {
            fall: SLOPE,
            ..Hall::level([-2.2, 36.4], [6.1, 8.5], Y_KING + 0.1, 8.25)
        },
        gg_top: Hall::level([-4.5, -1.8], [6.1, 8.5], Y_KING, 8.6),
        ante_entry: Hall::level(
            [-6.6, -4.3],
            [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
            Y_KING,
            PASS_H,
        ),
        antechamber: Hall::level([-10.0, -6.5], [6.1, 8.5], Y_KING, 3.8),
        king_entry: Hall::level(
            [-12.6, -9.9],
            [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
            Y_KING,
            PASS_H,
        ),
        kings_chamber: Hall::level([-17.73, -12.5], [-2.17, 8.3], Y_KING, 5.84),
        davison_tunnel: Hall::level([-12.6, -4.2], [6.3, 8.3], 49.9, 1.7),
        davison_chamber: Hall::level([-17.73, -12.5], [-2.17, 8.3], 49.9, 2.2),
        wellington_chamber: Hall::level([-17.73, -12.5], [-2.17, 8.3], 53.3, 2.2),
        nelson_chamber: Hall::level([-17.73, -12.5], [-2.17, 8.3], 56.7, 2.2),
        arbuthnot_chamber: Hall::level([-17.73, -12.5], [-2.17, 8.3], 60.1, 2.2),
        campbell_chamber: Hall::level([-17.73, -12.5], [-2.17, 8.3], 63.5, 2.0),
        vyse_shaft: Hall::level([-14.3, -12.5], [6.3, 8.3], 49.9, 15.4),
    }
}

fn build_colliders(m: &mut Model, h: &KhufuHalls, interior: KhufuInterior) {
    let mamun = has_mamun(interior);
    let mut halls = vec![
        h.orig_vestibule,
        h.desc_upper,
        h.junction,
        h.desc_mid,
        h.well_landing,
        h.desc_deep,
        h.sub_entry,
        h.sub_niche,
        h.sub_chamber,
        h.sub_pit,
        h.sub_south,
        h.well_top_conn,
        h.well_shaft,
        h.grotto,
        h.well_bottom_conn,
        h.ascending,
        h.gg_landing,
        h.queen_passage,
        h.queen_step,
        h.queen_chamber,
        h.grand_gallery,
        h.gg_top,
        h.ante_entry,
        h.antechamber,
        h.king_entry,
        h.kings_chamber,
    ];
    if mamun {
        halls.push(h.mamun_ns);
        halls.push(h.mamun_ew);
        halls.push(h.queen_breach);
    }
    if interior == KhufuInterior::Modern {
        halls.extend([
            h.nfc_hatch,
            h.nfc_chamber,
            h.davison_tunnel,
            h.davison_chamber,
            h.wellington_chamber,
            h.nelson_chamber,
            h.arbuthnot_chamber,
            h.campbell_chamber,
            h.vyse_shaft,
        ]);
    }
    let mine = Mine {
        halls,
        porch: h.orig_porch,
        sky: f32::INFINITY,
    };
    let mut col_model = Model::default();
    mine.collide(&mut col_model);
    if mamun {
        // `Mine` takes one `porch`; strip the end wall generated across Al-Ma'mun's doorway.
        let door_x = h.mamun_ns.hi.x;
        col_model.colliders.retain(|c| {
            let x_ok =
                c.centre.x - c.half.x > door_x - 0.15 && c.centre.x - c.half.x < door_x + 0.15;
            let z_ok = c.centre.z.abs() < 0.2;
            let y_ok = c.centre.y > Y_JUNC && c.centre.y < Y_JUNC + PASS_H;
            !(x_ok && z_ok && y_ok)
        });
        col_model.rooms.push(h.mamun_porch.to_room());
    }
    compact_sloped_side_walls(
        &mut col_model,
        &[
            (&h.desc_upper, &[[72.5, 92.0]]),
            (&h.ascending, &[[40.0, 68.0]]),
            (&h.desc_mid, &[[39.5, 68.0]]),
            (&h.desc_deep, &[[7.0, 36.5]]),
            (&h.grand_gallery, &[[-2.0, 17.0], [17.0, 36.0]]),
        ],
    );
    m.colliders.extend(col_model.colliders);
    m.rooms.extend(col_model.rooms);
}

fn build_lower_visuals(m: &mut Model, interior: KhufuInterior) {
    // Lower descending passage, upper leg (x: 39.5..68.0, floor: -10.65..3.60, crosses y = 0.3).
    sloped_passage(
        m,
        [39.5, 68.0],
        [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
        Y_WELL_BOT,
        -SLOPE,
        SLOPE_DRAW_H,
        [LIMESTONE_WALL, LIMESTONE_ROOF, LIMESTONE_FLOOR],
        &[],
    );

    // Level landing connecting desc_mid, desc_deep, and the Well Shaft bottom connector.
    carve_visual(
        m,
        Vec3::new(36.5, Y_WELL_BOT - 0.5, 5.2),
        Vec3::new(39.5, Y_WELL_BOT + SLOPE_DRAW_H + 0.5, 8.9),
        &[
            [
                Vec3::new(36.5, Y_WELL_BOT, Z_MAIN - HALF_W),
                Vec3::new(39.5, Y_WELL_BOT + SLOPE_DRAW_H, Z_MAIN + HALF_W),
            ],
            [
                Vec3::new(37.0, Y_WELL_BOT, 5.2),
                Vec3::new(39.0, Y_WELL_BOT + PASS_H, 6.4),
            ],
        ],
        &[],
        &|_, out| paint_tri(BEDROCK_WALL, BEDROCK_ROOF, BEDROCK_FLOOR, out),
    );

    // Well Shaft, Grotto, and top/bottom connectors (exact z = 5.2 joins to gg_landing and well_landing).
    carve_visual(
        m,
        Vec3::new(34.4, Y_WELL_BOT - 0.5, -1.6),
        Vec3::new(41.6, Y_QUEEN + PASS_H + 0.5, 5.2),
        &[
            [
                Vec3::new(37.0, Y_WELL_BOT, 2.0),
                Vec3::new(39.0, Y_WELL_BOT + PASS_H, 5.2),
            ],
            [
                Vec3::new(36.4, Y_WELL_BOT, 0.4),
                Vec3::new(39.6, Y_QUEEN + PASS_H, 3.6),
            ],
            [
                Vec3::new(35.0, Y_GROTTO, -1.0),
                Vec3::new(41.0, Y_GROTTO + 4.0, 4.5),
            ],
            [
                Vec3::new(37.0, Y_QUEEN, 2.0),
                Vec3::new(39.0, Y_QUEEN + PASS_H, 5.2),
            ],
        ],
        &[],
        &paint_well,
    );
    details::grotto_and_well_details(m, interior);

    // Lower descending passage, bedrock leg (x: 7.0..36.5, floor: -25.4..-10.65).
    sloped_passage(
        m,
        [7.0, 36.5],
        [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
        Y_SUB_FLOOR,
        -SLOPE,
        SLOPE_DRAW_H,
        [BEDROCK_WALL, BEDROCK_ROOF, BEDROCK_FLOOR],
        &[(7.0, PASS_H, Vec3::X)],
    );

    // Subterranean entrance passage, west guard niche, main chamber, pit, and dead-end south passage.
    carve_visual(
        m,
        Vec3::new(-18.6, Y_SUB_FLOOR - 3.7, -6.3),
        Vec3::new(7.0, Y_SUB_FLOOR + 4.5, 8.9),
        &[
            [
                Vec3::new(4.1, Y_SUB_FLOOR, Z_MAIN - HALF_W),
                Vec3::new(7.0, Y_SUB_FLOOR + PASS_H, Z_MAIN + HALF_W),
            ],
            [
                Vec3::new(4.8, Y_SUB_FLOOR, 5.0),
                Vec3::new(6.2, Y_SUB_FLOOR + PASS_H, 6.4),
            ],
            [
                Vec3::new(-4.1, Y_SUB_FLOOR, -5.7),
                Vec3::new(4.2, Y_SUB_FLOOR + 4.0, 8.3),
            ],
            [
                Vec3::new(-1.7, Y_SUB_FLOOR - 3.2, 0.8),
                Vec3::new(0.8, Y_SUB_FLOOR + 0.1, 3.3),
            ],
            [
                Vec3::new(-18.0, Y_SUB_FLOOR, 3.0),
                Vec3::new(-4.0, Y_SUB_FLOOR + 2.2, 5.0),
            ],
        ],
        &[],
        &paint_sub,
    );
    details::subterranean_details(m);
}

fn build_upper_visuals(
    m: &mut Model,
    interior: KhufuInterior,
    x_orig_door: f32,
    x_mamun_door: f32,
) {
    let mamun = has_mamun(interior);
    // Original vestibule (exact boundaries at x = 92.0, x = x_orig_door + 0.2, and y = 20.0 in Modern).
    let mut orig_rooms = vec![[
        Vec3::new(92.0, Y_ORIG, Z_MAIN - HALF_W),
        Vec3::new(x_orig_door + 0.2, Y_ORIG + PASS_H, Z_MAIN + HALF_W),
    ]];
    let orig_hi_y = if interior == KhufuInterior::Modern {
        orig_rooms.push([
            Vec3::new(92.1, Y_ORIG + PASS_H - 0.1, 6.4),
            Vec3::new(93.9, 20.0, 8.2),
        ]);
        20.0
    } else {
        Y_ORIG + PASS_H + 0.5
    };
    carve_visual(
        m,
        Vec3::new(92.0, Y_ORIG - 0.5, Z_MAIN - HALF_W - 0.5),
        Vec3::new(x_orig_door + 0.2, orig_hi_y, Z_MAIN + HALF_W + 0.5),
        &orig_rooms,
        &[],
        &|_, out| paint_tri(LIMESTONE_WALL, LIMESTONE_ROOF, LIMESTONE_FLOOR, out),
    );
    if interior == KhufuInterior::Modern {
        bonus::north_face_corridor_visual(m);
    }

    // Junction room (exact boundaries at x = 68.0 and x = 72.5; optional south-west stub to z = 5.5).
    let mut junc_rooms = vec![[
        Vec3::new(68.0, Y_JUNC_LOW, 6.1),
        Vec3::new(72.5, Y_JUNC + 2.6, 8.5),
    ]];
    if mamun {
        junc_rooms.push([
            Vec3::new(69.2, Y_JUNC, 5.5),
            Vec3::new(71.2, Y_JUNC + PASS_H, 6.3),
        ]);
    }
    carve_visual(
        m,
        Vec3::new(68.0, Y_JUNC_LOW - 0.5, 5.5),
        Vec3::new(72.5, Y_JUNC + 2.6 + 0.5, 9.1),
        &junc_rooms,
        JUNCTION_COURSES,
        &|at, out| {
            paint_coursed(
                at,
                out,
                JUNCTION_COURSES,
                LIMESTONE_WALL,
                LIMESTONE_WALL_ALT,
                LIMESTONE_ROOF,
                LIMESTONE_FLOOR,
            )
        },
    );
    // Frame the passage openings on junction's +x (desc_upper) and -x (desc_mid + ascending) walls.
    wall_with_hole(
        m,
        LIMESTONE_WALL,
        72.5,
        [6.1, 8.5],
        [Y_JUNC_LOW, Y_JUNC + 2.6],
        [Z_MAIN - HALF_W, Z_MAIN + HALF_W, Y_JUNC, Y_JUNC + 2.6],
        Vec3::NEG_X,
    );
    wall_with_two_holes(
        m,
        LIMESTONE_WALL,
        68.0,
        [6.1, 8.5],
        [Y_JUNC_LOW, Y_JUNC + 2.6],
        [
            Z_MAIN - HALF_W,
            Z_MAIN + HALF_W,
            Y_JUNC_LOW,
            Y_JUNC_LOW + SLOPE_DRAW_H,
        ],
        [Z_MAIN - HALF_W, Z_MAIN + HALF_W, Y_JUNC, Y_JUNC + 2.6],
        Vec3::X,
    );

    if mamun {
        carve_visual(
            m,
            Vec3::new(68.6, Y_JUNC - 0.5, -1.6),
            Vec3::new(x_mamun_door + 0.2, Y_JUNC + PASS_H + 0.5, 5.5),
            &[
                [
                    Vec3::new(69.2, Y_JUNC, -HALF_W),
                    Vec3::new(x_mamun_door + 0.2, Y_JUNC + PASS_H, HALF_W),
                ],
                [
                    Vec3::new(69.2, Y_JUNC, 0.0),
                    Vec3::new(71.2, Y_JUNC + PASS_H, 5.5),
                ],
            ],
            &[],
            &|_, out| {
                if out.y > 0.5 {
                    MAMUN_FLOOR
                } else {
                    MAMUN_STONE
                }
            },
        );
    }

    // Upper descending passage (x: 72.5..92.0, floor: 7.25..17.0).
    sloped_passage(
        m,
        [72.5, 92.0],
        [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
        Y_JUNC,
        -SLOPE,
        SLOPE_DRAW_H,
        [LIMESTONE_WALL, LIMESTONE_ROOF, LIMESTONE_FLOOR],
        &[(92.0, PASS_H, Vec3::NEG_X), (72.5, 2.6, Vec3::X)],
    );

    // Ascending passage (x: 40.0..68.0, floor: 21.25..7.25).
    sloped_passage(
        m,
        [40.0, 68.0],
        [Z_MAIN - HALF_W, Z_MAIN + HALF_W],
        Y_QUEEN,
        SLOPE,
        SLOPE_DRAW_H,
        [LIMESTONE_WALL, LIMESTONE_ROOF, LIMESTONE_FLOOR],
        &[(68.0, 2.6, Vec3::NEG_X)],
    );

    // Grand Gallery landing (exact boundaries at x = 36.0, x = 40.0, and west well stub at z = 5.2).
    carve_visual(
        m,
        Vec3::new(36.0, Y_QUEEN - 0.5, 5.2),
        Vec3::new(40.0, 33.1, 9.4),
        &[
            [Vec3::new(36.0, Y_QUEEN, 5.8), Vec3::new(40.0, 32.6, 8.8)],
            [
                Vec3::new(37.0, Y_QUEEN, 5.2),
                Vec3::new(39.0, Y_QUEEN + PASS_H, 6.0),
            ],
        ],
        LANDING_COURSES,
        &|at, out| {
            paint_coursed(
                at,
                out,
                LANDING_COURSES,
                LIMESTONE,
                LIMESTONE_ALT,
                LIMESTONE_ROOF,
                LIMESTONE_FLOOR,
            )
        },
    );
    // Landing +x wall framing ascending passage (z: 6.3..8.3, y: 21.25..24.15).
    wall_with_hole(
        m,
        LIMESTONE,
        40.0,
        [5.8, 8.8],
        [Y_QUEEN, 32.6],
        [
            Z_MAIN - HALF_W,
            Z_MAIN + HALF_W,
            Y_QUEEN,
            Y_QUEEN + SLOPE_DRAW_H,
        ],
        Vec3::NEG_X,
    );
    // Landing -x wall framing both Queen's passage (below) and Grand Gallery (above).
    wall_with_two_holes(
        m,
        LIMESTONE,
        36.0,
        [5.8, 8.8],
        [Y_QUEEN, 32.6],
        [Z_MAIN - HALF_W, Z_MAIN + HALF_W, Y_QUEEN, Y_QUEEN + 2.3],
        [6.1, 8.5, Y_GG_START, 32.6],
        Vec3::X,
    );

    // Horizontal Passage + step down + Queen's Chamber (exact boundary at x = 36.0).
    let mut queen_rooms = vec![
        [
            Vec3::new(5.0, Y_QUEEN, Z_MAIN - HALF_W),
            Vec3::new(36.0, Y_QUEEN + 2.3, Z_MAIN + HALF_W),
        ],
        [
            Vec3::new(2.5, Y_QUEEN_FLOOR, Z_MAIN - HALF_W),
            Vec3::new(5.1, Y_QUEEN + 2.3, Z_MAIN + HALF_W),
        ],
        [
            Vec3::new(-2.6, Y_QUEEN_FLOOR, 2.5),
            Vec3::new(2.6, 26.95, 8.3),
        ],
        [
            Vec3::new(-0.8, Y_QUEEN_FLOOR, 8.2),
            Vec3::new(0.8, 25.4, 9.2),
        ],
    ];
    let queen_hi_z = if mamun {
        queen_rooms.push([
            Vec3::new(-0.75, Y_QUEEN_FLOOR, 9.1),
            Vec3::new(0.75, Y_QUEEN_FLOOR + 2.0, 14.5),
        ]);
        15.1
    } else {
        9.7
    };
    carve_visual(
        m,
        Vec3::new(-3.2, Y_QUEEN_FLOOR - 0.5, 1.9),
        Vec3::new(36.0, 27.5, queen_hi_z),
        &queen_rooms,
        QUEEN_COURSES,
        &paint_queen,
    );
    // Queen's Chamber gabled ceiling above y = 25.4 (ridge at x = 0, y = 26.95).
    queen_gable_and_niche(m, interior);
    if mamun {
        details::queen_breach_details(m);
    }

    // Grand Gallery (x: -2.0..36.0, floor: 43.0..24.0, drawn height 8.6 m).
    grand_gallery_visual(m, interior);

    // Upper royal suite: Great Step landing (exact boundary at x = -2.0), Antechamber, King's
    // Chamber, plus the five Relieving Chambers above it in Modern.
    let mut top_rooms = vec![
        [Vec3::new(-4.4, Y_KING, 6.1), Vec3::new(-2.0, 51.6, 8.5)],
        [
            Vec3::new(-6.6, Y_KING, Z_MAIN - HALF_W),
            Vec3::new(-4.3, Y_KING + PASS_H, Z_MAIN + HALF_W),
        ],
        [
            Vec3::new(-10.0, Y_KING, 6.1),
            Vec3::new(-6.5, Y_KING + 3.8, 8.5),
        ],
        [
            Vec3::new(-12.6, Y_KING, Z_MAIN - HALF_W),
            Vec3::new(-9.9, Y_KING + PASS_H, Z_MAIN + HALF_W),
        ],
        [
            Vec3::new(-17.73, Y_KING, -2.17),
            Vec3::new(-12.5, 48.84, 8.3),
        ],
    ];
    let (top_hi_y, top_courses): (f32, &[f32]) = if interior == KhufuInterior::Modern {
        top_rooms.extend([
            [Vec3::new(-12.6, 49.9, 6.3), Vec3::new(-4.3, 51.6, 8.3)],
            [Vec3::new(-17.73, 49.9, -2.17), Vec3::new(-12.5, 52.1, 8.3)],
            [Vec3::new(-17.73, 53.3, -2.17), Vec3::new(-12.5, 55.5, 8.3)],
            [Vec3::new(-17.73, 56.7, -2.17), Vec3::new(-12.5, 58.9, 8.3)],
            [Vec3::new(-17.73, 60.1, -2.17), Vec3::new(-12.5, 62.3, 8.3)],
            [Vec3::new(-17.73, 63.5, -2.17), Vec3::new(-12.5, 67.6, 8.3)],
            [Vec3::new(-14.3, 49.9, 6.3), Vec3::new(-12.5, 65.2, 8.3)],
        ]);
        (
            68.2,
            &[
                44.17, 45.34, 46.50, 47.67, 51.0, 54.4, 57.8, 61.2, 64.4, 65.2,
            ],
        )
    } else {
        (52.1, TOP_COURSES)
    };
    carve_visual(
        m,
        Vec3::new(-18.3, Y_KING - 0.5, -2.8),
        Vec3::new(-2.0, top_hi_y, 9.1),
        &top_rooms,
        top_courses,
        &paint_royal,
    );
    details::antechamber_details(m, interior);
    details::kings_chamber_details(m, interior);
    if interior == KhufuInterior::Modern {
        bonus::relieving_details(m);
    }
    if mamun {
        plugging_blocks(m);
    }
    if interior == KhufuInterior::Forced {
        details::mamun_rubble(m);
    } else if interior == KhufuInterior::Modern {
        details::modern_walkways(m, x_mamun_door);
    }
}

/// Builds the full enterable interior and exterior portal surrounds into `m`.
pub(crate) fn build(
    m: &mut Model,
    p: &Pyramid,
    interior: KhufuInterior,
    ext_finish: Finish,
    size_at: &impl Fn(f32) -> f32,
) {
    let stepped = p.casing == Casing::Stripped;
    let inset = if stepped { 1.6 } else { 0.0 };
    let face_at = |y: f32| (size_at(y) - inset).max(0.5);
    let x_orig_door = face_at(Y_ORIG + PASS_H) - 0.6;
    let x_mamun_door = face_at(Y_JUNC + PASS_H) - 0.6;
    let ext_colour = if stepped { CORE_STONE } else { CASING_STONE };
    let mamun = has_mamun(interior);
    let halls = build_halls(x_orig_door, x_mamun_door);

    // 1. Exterior sunlit portal surrounds, era framing, collar colliders, and doors.
    let orig_door = Door {
        at: Vec2::new(x_orig_door, Z_MAIN),
        inward: Vec2::NEG_X,
        half_m: HALF_W,
        y: [Y_ORIG, Y_ORIG + PASS_H],
        colour: if interior == KhufuInterior::Ancient {
            CASING_DOOR
        } else {
            OAK
        },
    };
    portal_surround(
        m,
        interior,
        ext_finish,
        ext_colour,
        ORIG_OPEN,
        x_orig_door,
        &face_at,
        true,
    );
    m.hang_door(orig_door);
    m.light_doorway(&orig_door);

    if mamun {
        let mamun_door = Door {
            at: Vec2::new(x_mamun_door, 0.0),
            inward: Vec2::NEG_X,
            half_m: HALF_W,
            y: [Y_JUNC, Y_JUNC + PASS_H],
            colour: OAK,
        };
        portal_surround(
            m,
            interior,
            ext_finish,
            ext_colour,
            MAMUN_OPEN,
            x_mamun_door,
            &face_at,
            false,
        );
        m.hang_door(mamun_door);
        m.light_doorway(&mamun_door);
    }

    // 2. Collision hulls & rooms via `Mine::collide`.
    build_colliders(m, &halls, interior);

    // 3. Watertight interior visual geometry (`Finish::Matte`).
    m.set_finish(Finish::Matte);
    build_upper_visuals(m, interior, x_orig_door, x_mamun_door);
    build_lower_visuals(m, interior);

    // 4. Dusk, tomb flag, and room-scoped lamps.
    let (mouth_x, mouth_y, mouth_z, fade_m) = if mamun {
        (x_mamun_door, Y_JUNC, 0.0, 6.0)
    } else {
        (x_orig_door, Y_ORIG, Z_MAIN, 4.5)
    };
    m.dusk = Some(Dusk {
        mouth: Vec3::new(mouth_x, mouth_y, mouth_z),
        inward: Vec3::NEG_X,
        fade_m,
    });
    m.tomb = true;
    add_lamps(m, interior, &halls, mamun);
}

/// Replaces the stepped `±z` wall slices emitted by `Mine::collide` along sloped passages with
/// 1–2 solid bounding wall boxes per side across each passage's interior `x` spans.
fn compact_sloped_side_walls(col_model: &mut Model, passages: &[(&Hall, &[[f32; 2]])]) {
    col_model.colliders.retain(|c| {
        if (c.half.z - 0.5).abs() >= 0.02 || c.half.x > 3.0 {
            return true;
        }
        !passages.iter().any(|(h, _)| {
            let z_match = (c.centre.z - (h.lo.z - 0.5)).abs() < 0.02
                || (c.centre.z - (h.hi.z + 0.5)).abs() < 0.02;
            let x_match = c.centre.x >= h.lo.x - 0.01 && c.centre.x <= h.hi.x + 0.01;
            let fy = h.floor(c.centre.x);
            let y_match = c.centre.y >= fy - 0.5 && c.centre.y <= fy + (h.hi.y - h.lo.y) + 0.5;
            z_match && x_match && y_match
        })
    });
    for (h, spans) in passages {
        for &[xa, xb] in *spans {
            let y_min = h.floor(xa).min(h.floor(xb));
            let y_max = h.floor(xa).max(h.floor(xb)) + (h.hi.y - h.lo.y);
            let (xm, dx) = (0.5 * (xa + xb), xb - xa);
            let (ym, dy) = (0.5 * (y_min + y_max), y_max - y_min);
            col_model.collide(Vec3::new(xm, ym, h.lo.z - 0.5), Vec3::new(dx, dy, 1.0));
            col_model.collide(Vec3::new(xm, ym, h.hi.z + 0.5), Vec3::new(dx, dy, 1.0));
        }
    }
}

trait ToRoom {
    fn to_room(&self) -> timefly_core::flight::underground::Room;
}

impl ToRoom for Hall {
    fn to_room(&self) -> timefly_core::flight::underground::Room {
        let z = 0.5 * f64::from(self.lo.z + self.hi.z);
        let end = |x: f32| bevy_math::DVec3::new(f64::from(x), f64::from(self.floor(x)), z);
        timefly_core::flight::underground::Room {
            ends: [end(self.lo.x), end(self.hi.x)],
            half_width_m: 0.5 * f64::from(self.hi.z - self.lo.z),
            height_m: f64::from(self.hi.y - self.lo.y),
        }
    }
}

/// Draws a sunlit exterior portal surround, era-specific framing, and jamb/lintel/sill collar
/// colliders.
#[allow(clippy::too_many_arguments)]
fn portal_surround(
    m: &mut Model,
    interior: KhufuInterior,
    ext_finish: Finish,
    colour: [u8; 3],
    open: Opening,
    x_door: f32,
    face_at: &impl Fn(f32) -> f32,
    orig: bool,
) {
    let [z0, z1, y0, y1] = open;
    let x_out_lo = face_at(y0) + 0.15;
    let x_out_hi = face_at(y1) + 0.15;
    let x_back = x_door - 0.5;
    m.set_finish(ext_finish);
    let b = m.part(colour);
    // Floor threshold, ceiling soffit, and side cheeks running from door plane out to north face.
    face(
        b,
        &[
            Vec3::new(x_back, y0, z0),
            Vec3::new(x_out_lo, y0, z0),
            Vec3::new(x_out_lo, y0, z1),
            Vec3::new(x_back, y0, z1),
        ],
        Vec3::Y,
    );
    face(
        b,
        &[
            Vec3::new(x_back, y1, z0),
            Vec3::new(x_out_hi, y1, z0),
            Vec3::new(x_out_hi, y1, z1),
            Vec3::new(x_back, y1, z1),
        ],
        Vec3::NEG_Y,
    );
    for (z, out) in [(z0, Vec3::Z), (z1, Vec3::NEG_Z)] {
        face(
            b,
            &[
                Vec3::new(x_back, y0, z),
                Vec3::new(x_out_lo, y0, z),
                Vec3::new(x_out_hi, y1, z),
                Vec3::new(x_back, y1, z),
            ],
            out,
        );
    }

    details::portal_era_framing(m, interior, orig, colour, open, x_door, face_at);

    // Explicit solid doorway collar colliders (jambs, lintel, sill) strictly around the clear gap.
    m.collide(
        Vec3::new(0.5 * (x_back + x_out_hi), 0.5 * (y0 + y1), z0 - 0.5),
        Vec3::new(x_out_hi - x_back, y1 - y0 + 1.0, 1.0),
    );
    m.collide(
        Vec3::new(0.5 * (x_back + x_out_hi), 0.5 * (y0 + y1), z1 + 0.5),
        Vec3::new(x_out_hi - x_back, y1 - y0 + 1.0, 1.0),
    );
    m.collide(
        Vec3::new(0.5 * (x_back + x_out_hi), y1 + 0.55, 0.5 * (z0 + z1)),
        Vec3::new(x_out_hi - x_back, 1.1, z1 - z0 + 2.0),
    );
    m.collide(
        Vec3::new(0.5 * (x_back + x_out_lo), y0 - 0.45, 0.5 * (z0 + z1)),
        Vec3::new(x_out_lo - x_back, 0.9, z1 - z0 + 2.0),
    );
    m.set_finish(Finish::Matte);
}

/// Visual-only `Cutting` into `m` (colliders come from `Mine::collide`).
fn carve_visual(
    m: &mut Model,
    lo: Vec3,
    hi: Vec3,
    rooms: &[[Vec3; 2]],
    courses: &[f32],
    paint: &dyn Fn(Vec3, Vec3) -> [u8; 3],
) {
    let mut temp = Model::default();
    Cutting {
        lo,
        hi,
        rooms,
        courses,
        skin: None,
    }
    .carve(&mut temp, paint);
    temp.colliders.clear();
    m.extend(temp);
}

/// Draws a flat wall at `x` across `[z0, z1] × [y0, y1]` facing `out`, leaving one rectangular hole
/// `[hz0, hz1, hy0, hy1]` open.
fn wall_with_hole(
    m: &mut Model,
    colour: [u8; 3],
    x: f32,
    [z0, z1]: [f32; 2],
    [y0, y1]: [f32; 2],
    [hz0, hz1, hy0, hy1]: [f32; 4],
    out: Vec3,
) {
    let mut quad = |za: f32, zb: f32, ya: f32, yb: f32| {
        if zb - za > 1e-3 && yb - ya > 1e-3 {
            face(
                m.part(colour),
                &[
                    Vec3::new(x, ya, za),
                    Vec3::new(x, ya, zb),
                    Vec3::new(x, yb, zb),
                    Vec3::new(x, yb, za),
                ],
                out,
            );
        }
    };
    quad(z0, hz0, y0, y1);
    quad(hz1, z1, y0, y1);
    quad(hz0, hz1, y0, hy0);
    quad(hz0, hz1, hy1, y1);
}

/// Draws a flat wall at `x` facing `out` with two vertically stacked openings (Queen's passage
/// below and Grand Gallery above).
#[allow(clippy::too_many_arguments)]
fn wall_with_two_holes(
    m: &mut Model,
    colour: [u8; 3],
    x: f32,
    [z0, z1]: [f32; 2],
    [y0, y1]: [f32; 2],
    lower: [f32; 4],
    upper: [f32; 4],
    out: Vec3,
) {
    let mid_y = 0.5 * (lower[3] + upper[2]);
    wall_with_hole(m, colour, x, [z0, z1], [y0, mid_y], lower, out);
    wall_with_hole(m, colour, x, [z0, z1], [mid_y, y1], upper, out);
}

/// Draws a sloping passage along `x` with optional brow closures `(x, level_open_h, outward_normal)`.
#[allow(clippy::too_many_arguments)]
fn sloped_passage(
    m: &mut Model,
    [x0, x1]: [f32; 2],
    [z0, z1]: [f32; 2],
    y_at_x0: f32,
    fall: f32,
    height: f32,
    [wall_col, roof_col, floor_col]: [[u8; 3]; 3],
    brows: &[(f32, f32, Vec3)],
) {
    let fy = |x: f32| y_at_x0 - fall * (x - x0);
    let at = |x: f32, up: f32, z: f32| Vec3::new(x, fy(x) + up, z);

    face(
        m.part(floor_col),
        &[
            at(x0, 0.0, z0),
            at(x1, 0.0, z0),
            at(x1, 0.0, z1),
            at(x0, 0.0, z1),
        ],
        Vec3::Y,
    );
    face(
        m.part(roof_col),
        &[
            at(x0, height, z0),
            at(x1, height, z0),
            at(x1, height, z1),
            at(x0, height, z1),
        ],
        Vec3::NEG_Y,
    );
    for (z, out) in [(z0, Vec3::Z), (z1, Vec3::NEG_Z)] {
        face(
            m.part(wall_col),
            &[
                at(x0, 0.0, z),
                at(x1, 0.0, z),
                at(x1, height, z),
                at(x0, height, z),
            ],
            out,
        );
    }
    for &(bx, open_h, out) in brows {
        if height > open_h + 0.01 {
            let y0 = fy(bx) + open_h;
            let y1 = fy(bx) + height;
            face(
                m.part(wall_col),
                &[
                    Vec3::new(bx, y0, z0),
                    Vec3::new(bx, y0, z1),
                    Vec3::new(bx, y1, z1),
                    Vec3::new(bx, y1, z0),
                ],
                out,
            );
        }
    }
}

/// Queen's Chamber gabled ceiling, east corbelled niche steps, air shafts, and ancient statue.
fn queen_gable_and_niche(m: &mut Model, interior: KhufuInterior) {
    let (x0, x1, z0, z1) = (-2.6_f32, 2.6, 2.5, 8.3);
    let (y_eave, y_ridge) = (25.4_f32, 26.95);
    let b = m.part(LIMESTONE_ROOF);
    // Sloped north/south roof planes facing inward.
    face(
        b,
        &[
            Vec3::new(x0, y_eave, z0),
            Vec3::new(0.0, y_ridge, z0),
            Vec3::new(0.0, y_ridge, z1),
            Vec3::new(x0, y_eave, z1),
        ],
        Vec3::new(1.0, -1.0, 0.0),
    );
    face(
        b,
        &[
            Vec3::new(0.0, y_ridge, z0),
            Vec3::new(x1, y_eave, z0),
            Vec3::new(x1, y_eave, z1),
            Vec3::new(0.0, y_ridge, z1),
        ],
        Vec3::new(-1.0, -1.0, 0.0),
    );
    // East/west triangular gable tympana.
    let w = m.part(LIMESTONE);
    face(
        w,
        &[
            Vec3::new(x0, y_eave, z0),
            Vec3::new(x1, y_eave, z0),
            Vec3::new(0.0, y_ridge, z0),
        ],
        Vec3::Z,
    );
    face(
        w,
        &[
            Vec3::new(x0, y_eave, z1),
            Vec3::new(x1, y_eave, z1),
            Vec3::new(0.0, y_ridge, z1),
        ],
        Vec3::NEG_Z,
    );

    // Corbelled limestone steps inside the east (+z) niche (`z = 8.3..9.2`).
    let nb = m.part(LIMESTONE_WALL);
    for k in 0..5 {
        let inset = 0.12 * (k + 1) as f32;
        let y_bot = 22.8 + k as f32 * 0.52;
        let y_top = y_bot + 0.52;
        block(
            nb,
            Vec3::new(-0.8, y_bot, 8.28),
            Vec3::new(-0.8 + inset, y_top, 9.2),
        );
        block(
            nb,
            Vec3::new(0.8 - inset, y_bot, 8.28),
            Vec3::new(0.8, y_top, 9.2),
        );
    }

    // Air-shaft slots on north (+x) and south (-x) walls (Waynman Dixon broke them open in 1872).
    if interior == KhufuInterior::Modern {
        let s = m.part(SHAFT_DARK);
        block(s, Vec3::new(2.54, 22.1, 5.2), Vec3::new(2.61, 22.35, 5.45));
        block(
            s,
            Vec3::new(-2.61, 22.1, 5.2),
            Vec3::new(-2.54, 22.35, 5.45),
        );
    }

    if interior == KhufuInterior::Ancient {
        let p = m.part(WOOD);
        block(
            p,
            Vec3::new(-0.35, Y_QUEEN_FLOOR, 8.45),
            Vec3::new(0.35, Y_QUEEN_FLOOR + 0.9, 9.05),
        );
        block(
            m.part(GOLD),
            Vec3::new(-0.18, Y_QUEEN_FLOOR + 0.9, 8.6),
            Vec3::new(0.18, Y_QUEEN_FLOOR + 2.2, 8.95),
        );
    }
}

/// Grand Gallery: 7-step corbelled vault, side ramps, Great Step, sockets, threshold lip, and
/// modern walkway.
fn grand_gallery_visual(m: &mut Model, interior: KhufuInterior) {
    let (x0, x1) = (-2.0_f32, 36.0);
    let x_ramp_lo = -0.4_f32;
    let (z0, z1) = (6.1_f32, 8.5);
    let y0 = Y_KING; // at x0 = -2.0; floor(36.0) = 24.0
    let fy = |x: f32| y0 - SLOPE * (x - x0);
    let at = |x: f32, up: f32, z: f32| Vec3::new(x, fy(x) + up, z);

    // Outer shell of the gallery.
    sloped_passage(
        m,
        [x0, x1],
        [z0, z1],
        y0,
        SLOPE,
        8.6,
        [LIMESTONE_WALL, LIMESTONE_ROOF, LIMESTONE_FLOOR],
        &[],
    );
    // Solid threshold lip at north end (x = 36.0) between Queen's passage ceiling (23.55) and GG floor (24.0).
    face(
        m.part(LIMESTONE_WALL),
        &[
            Vec3::new(x1, 23.55, z0),
            Vec3::new(x1, 23.55, z1),
            Vec3::new(x1, Y_GG_START, z1),
            Vec3::new(x1, Y_GG_START, z0),
        ],
        Vec3::X,
    );

    // Raised stone side benches / ramps along both walls stopping at the Great Step (`x = -0.4`).
    let rb = m.part(LIMESTONE);
    for (za, zb, inner_z, out_z) in [
        (z0, z0 + 0.35, z0 + 0.35, Vec3::Z),
        (z1 - 0.35, z1, z1 - 0.35, Vec3::NEG_Z),
    ] {
        face(
            rb,
            &[
                at(x_ramp_lo, 0.55, za),
                at(x1, 0.55, za),
                at(x1, 0.55, zb),
                at(x_ramp_lo, 0.55, zb),
            ],
            Vec3::Y,
        );
        face(
            rb,
            &[
                at(x_ramp_lo, 0.0, inner_z),
                at(x1, 0.0, inner_z),
                at(x1, 0.55, inner_z),
                at(x_ramp_lo, 0.55, inner_z),
            ],
            out_z,
        );
        face(
            rb,
            &[
                at(x1, 0.0, za),
                at(x1, 0.0, zb),
                at(x1, 0.55, zb),
                at(x1, 0.55, za),
            ],
            Vec3::X,
        );
    }

    // 7-step corbelled side walls narrowing from ±1.2 m to ±0.65 m at ceiling height 8.6 m.
    let cb = m.part(LIMESTONE_WALL);
    for tier in 1..=7 {
        let up0 = 1.6 + (tier - 1) as f32 * 1.0;
        let up1 = (up0 + 1.0).min(8.6);
        let inset = 0.078 * tier as f32;
        for (wall_z, inner_z, out_z) in [(z0, z0 + inset, Vec3::Z), (z1, z1 - inset, Vec3::NEG_Z)] {
            face(
                cb,
                &[
                    at(x0, up0, wall_z),
                    at(x1, up0, wall_z),
                    at(x1, up0, inner_z),
                    at(x0, up0, inner_z),
                ],
                Vec3::NEG_Y,
            );
            face(
                cb,
                &[
                    at(x0, up0, inner_z),
                    at(x1, up0, inner_z),
                    at(x1, up1, inner_z),
                    at(x0, up1, inner_z),
                ],
                out_z,
            );
            face(
                cb,
                &[
                    at(x1, up0, wall_z),
                    at(x1, up0, inner_z),
                    at(x1, up1, inner_z),
                    at(x1, up1, wall_z),
                ],
                Vec3::X,
            );
        }
    }

    details::grand_gallery_details(m);

    if interior == KhufuInterior::Modern {
        // Modern timber visitor walkway with cleats and handrails along the slope and Great Step.
        let wb = m.part(WOOD);
        let (wz0, wz1) = (Z_MAIN - 0.55, Z_MAIN + 0.55);
        details::sloped_box(wb, [x_ramp_lo, x1], [wz0, wz1], fy, [0.0, 0.08]);
        block(
            wb,
            Vec3::new(x0, Y_KING, wz0),
            Vec3::new(x_ramp_lo, Y_KING + 0.06, wz1),
        );
        for i in 0..36 {
            let x = x_ramp_lo + 0.5 + i as f32;
            let y = fy(x) + 0.09;
            block(
                wb,
                Vec3::new(x - 0.06, y, Z_MAIN - 0.52),
                Vec3::new(x + 0.06, y + 0.04, Z_MAIN + 0.52),
            );
        }
        for rz in [Z_MAIN - 0.65, Z_MAIN + 0.65] {
            wb.prism(at(x_ramp_lo, 0.95, rz), at(x1, 0.95, rz), 0.035);
            wb.prism(
                Vec3::new(x0, Y_KING + 0.95, rz),
                Vec3::new(x_ramp_lo, Y_KING + 0.95, rz),
                0.035,
            );
            wb.prism(at(x_ramp_lo, 0.0, rz), at(x_ramp_lo, 0.95, rz), 0.03);
            wb.prism(
                at(x_ramp_lo, 0.95, rz),
                Vec3::new(x_ramp_lo, Y_KING + 0.95, rz),
                0.03,
            );
            for i in 0..10 {
                let x = x_ramp_lo + 1.5 + i as f32 * 3.6;
                if x < x1 - 0.5 {
                    wb.prism(at(x, 0.0, rz), at(x, 0.95, rz), 0.03);
                }
            }
        }
    }
}

/// Visible granite plugging blocks beside Al-Ma'mun's turn into the Junction.
fn plugging_blocks(m: &mut Model) {
    let g = m.part(GRANITE);
    block(
        g,
        Vec3::new(69.22, Y_JUNC, 5.2),
        Vec3::new(69.56, Y_JUNC + 1.1, 6.2),
    );
    block(
        g,
        Vec3::new(69.22, Y_JUNC + 1.1, 5.4),
        Vec3::new(69.52, Y_JUNC + 2.0, 6.2),
    );
}

fn add_lamps(m: &mut Model, interior: KhufuInterior, h: &KhufuHalls, mamun: bool) {
    let tint = match interior {
        KhufuInterior::Ancient => OIL * 1.15,
        KhufuInterior::Forced => OIL * 1.05,
        KhufuInterior::Modern => ELECTRIC * 1.3,
    };
    let light_hall = |m: &mut Model, hall: &Hall, at: Vec3, reach_m: f32| {
        let low = hall.floor(hall.hi.x).min(hall.lo.y);
        let high = hall.floor(hall.lo.x).max(hall.floor(hall.hi.x)) + (hall.hi.y - hall.lo.y);
        m.light_in(
            tint,
            at,
            reach_m,
            [
                Vec3::new(hall.lo.x - 0.3, low - 0.3, hall.lo.z - 0.3),
                Vec3::new(hall.hi.x + 0.3, high + 0.3, hall.hi.z + 0.3),
            ],
        );
        details::lamp_fixture(m, interior, hall, at);
    };

    // Original vestibule & upper descending passage.
    light_hall(
        m,
        &h.orig_vestibule,
        Vec3::new(
            0.5 * (h.orig_vestibule.lo.x + h.orig_vestibule.hi.x),
            Y_ORIG + 1.8,
            Z_MAIN,
        ),
        8.0,
    );
    for x in [87.0_f32, 81.0, 75.5] {
        light_hall(
            m,
            &h.desc_upper,
            Vec3::new(x, h.desc_upper.floor(x) + 1.8, Z_MAIN),
            8.0,
        );
    }
    light_hall(m, &h.junction, Vec3::new(70.2, Y_JUNC + 2.0, Z_MAIN), 8.0);
    light_hall(
        m,
        &h.junction,
        Vec3::new(70.2, Y_JUNC_LOW + 2.0, Z_MAIN),
        8.0,
    );

    if mamun {
        for x in [100.0_f32, 91.0, 82.0, 73.5] {
            light_hall(m, &h.mamun_ns, Vec3::new(x, Y_JUNC + 1.8, 0.0), 10.0);
        }
        light_hall(m, &h.mamun_ew, Vec3::new(70.2, Y_JUNC + 1.8, 3.2), 7.5);
    }

    // Lower descending passage, well landing, subterranean chamber, and south dead-end passage.
    for x in [61.0_f32, 52.0, 43.0] {
        light_hall(
            m,
            &h.desc_mid,
            Vec3::new(x, h.desc_mid.floor(x) + 1.6, Z_MAIN),
            10.0,
        );
    }
    light_hall(
        m,
        &h.well_landing,
        Vec3::new(38.0, Y_WELL_BOT + 1.8, Z_MAIN),
        7.0,
    );
    for x in [30.0_f32, 21.0, 12.0] {
        light_hall(
            m,
            &h.desc_deep,
            Vec3::new(x, h.desc_deep.floor(x) + 1.6, Z_MAIN),
            10.0,
        );
    }
    light_hall(
        m,
        &h.sub_chamber,
        Vec3::new(-1.5, Y_SUB_FLOOR + 2.6, -1.5),
        10.0,
    );
    light_hall(
        m,
        &h.sub_chamber,
        Vec3::new(1.5, Y_SUB_FLOOR + 2.6, 5.0),
        10.0,
    );
    light_hall(
        m,
        &h.sub_south,
        Vec3::new(-11.0, Y_SUB_FLOOR + 1.6, 4.0),
        9.0,
    );

    // Well Shaft & Grotto.
    light_hall(m, &h.well_shaft, Vec3::new(38.0, 14.0, 2.0), 12.0);
    light_hall(m, &h.well_shaft, Vec3::new(38.0, -4.0, 2.0), 12.0);
    light_hall(m, &h.grotto, Vec3::new(38.0, Y_GROTTO + 2.5, 1.8), 8.5);

    // Ascending passage.
    for x in [64.0_f32, 57.0, 50.0, 43.0] {
        light_hall(
            m,
            &h.ascending,
            Vec3::new(x, h.ascending.floor(x) + 1.8, Z_MAIN),
            8.5,
        );
    }
    light_hall(
        m,
        &h.gg_landing,
        Vec3::new(38.0, Y_QUEEN + 2.8, Z_MAIN),
        9.0,
    );
    light_hall(
        m,
        &h.gg_landing,
        Vec3::new(38.0, Y_GG_START + 4.5, Z_MAIN),
        10.0,
    );

    // Queen's horizontal passage & chamber.
    for x in [31.0_f32, 22.0, 13.0, 5.5] {
        light_hall(
            m,
            &h.queen_passage,
            Vec3::new(x, Y_QUEEN + 1.8, Z_MAIN),
            10.0,
        );
    }
    light_hall(
        m,
        &h.queen_chamber,
        Vec3::new(-0.8, Y_QUEEN_FLOOR + 3.2, 4.4),
        10.0,
    );
    light_hall(
        m,
        &h.queen_chamber,
        Vec3::new(0.8, Y_QUEEN_FLOOR + 3.2, 6.8),
        10.0,
    );
    if mamun {
        light_hall(
            m,
            &h.queen_breach,
            Vec3::new(0.0, Y_QUEEN_FLOOR + 1.5, 11.8),
            7.0,
        );
    }

    // Grand Gallery (5 lamps rising up the slope) & top landing.
    for x in [32.0_f32, 24.0, 16.0, 8.0, 1.0] {
        light_hall(
            m,
            &h.grand_gallery,
            Vec3::new(x, h.grand_gallery.floor(x) + 4.2, Z_MAIN),
            12.0,
        );
    }
    light_hall(m, &h.gg_top, Vec3::new(-3.2, Y_KING + 3.0, Z_MAIN), 8.0);

    // Antechamber & King's Chamber.
    light_hall(
        m,
        &h.antechamber,
        Vec3::new(-8.2, Y_KING + 2.4, Z_MAIN),
        7.5,
    );
    light_hall(
        m,
        &h.kings_chamber,
        Vec3::new(-15.1, Y_KING + 3.8, 0.2),
        11.0,
    );
    light_hall(
        m,
        &h.kings_chamber,
        Vec3::new(-15.1, Y_KING + 3.8, 5.5),
        11.0,
    );

    if interior == KhufuInterior::Modern {
        let davison_at = Vec3::new(-14.0, 51.4, 5.5);
        m.light_in(
            tint,
            davison_at,
            12.0,
            [Vec3::new(-18.0, 49.6, -2.5), Vec3::new(-4.0, 52.5, 8.6)],
        );
        details::lamp_fixture(m, interior, &h.davison_chamber, davison_at);
        light_hall(m, &h.wellington_chamber, Vec3::new(-15.1, 54.8, 3.0), 10.0);
        light_hall(m, &h.nelson_chamber, Vec3::new(-15.1, 58.2, 3.0), 10.0);
        light_hall(m, &h.arbuthnot_chamber, Vec3::new(-15.1, 61.6, 3.0), 10.0);
        light_hall(m, &h.campbell_chamber, Vec3::new(-15.1, 64.9, 3.0), 11.0);
        light_hall(m, &h.vyse_shaft, Vec3::new(-14.0, 57.5, Z_MAIN), 10.0);
        let nfc_at = Vec3::new(90.0, 21.8, Z_MAIN);
        m.light_in(
            tint,
            nfc_at,
            9.0,
            [Vec3::new(85.2, 19.0, 5.9), Vec3::new(94.3, 23.6, 8.7)],
        );
        details::lamp_fixture(m, interior, &h.nfc_chamber, nfc_at);
    }
}

#[cfg(test)]
#[path = "giza_interior_tests.rs"]
mod tests;
