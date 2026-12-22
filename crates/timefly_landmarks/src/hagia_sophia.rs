//! Hagia Sophia across its full architectural history (360 CE to the present):
//! First Church (Constantius II), its ruins, Second Church (Theodosius II) with its monumental
//! propylaeum, Justinian's construction campaign, the hollow enterable basilica with its 562 CE
//! dome heightening, the 558/989/1346 collapse breaches, the Justinianic atrium, Latin belfry,
//! Andronikos II's western flying buttresses, era-specific interior fittings, the four minarets
//! placed at their surveyed coordinates (always kept at `Lod::Far`), and the three surveyed
//! Ottoman imperial tombs loaded from `data/landmarks/sites/hagia-sophia.json`.
//!
//! Model space matches [`super::models`]: `+x` north, `+z` east, `+y` up from the graded pad.
//! Internally, the basilica is assembled in a building-aligned local frame (`+x` ESE toward the
//! apse, `+z` SSW toward the tombs) and placed via [`Model::extend_placed`].

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use timefly_core::deep_time::CalendarYear;

use super::domes::{self, BRICK, GILT, LEAD, STONE};
use super::doors::BRONZE;
use super::models::{Collider, Lod, Model};
use super::parts::{face, lathe, slab};
use crate::prelude::*;

mod ceilings;

/// Main dome center in model space (`+x` north, `+z` east), measured from the surveyed parts.
pub(crate) const DOME_ORIGIN: Vec2 = Vec2::new(11.97, 4.72);
/// Building longitudinal axis yaw (`+x` local toward ESE apse, clockwise from north).
pub(crate) const AXIS_YAW: f32 = 2.13805; // 0.8434_f32.atan2(-0.5374) ≈ +122.50°

/// Footprint half-extents in model space (`[175.7, 160.4]`).
const FOOTING_M: f32 = 1.0;
/// Floor top clearance above `GROUND_TOP_M` (0.55 m) so pad clearing tests stay happy.
const FLOOR_Y: f32 = 0.65;
const ATRIUM_FLOOR_Y: f32 = 0.62;

/// Unique sRGB palette (every matte color and the glass color are strictly distinct).
const WALL_BYZ: [u8; 3] = [214, 206, 188];
const WALL_FOSSATI: [u8; 3] = [222, 188, 122];
const STRIPE_FOSSATI: [u8; 3] = [176, 86, 68];
const WALL_MODERN: [u8; 3] = [206, 152, 116];
const MARBLE_PALE: [u8; 3] = [224, 220, 210];
const PORPHYRY: [u8; 3] = [118, 52, 66];
const TERRACOTTA: [u8; 3] = [166, 98, 68];
const WOOD: [u8; 3] = [116, 84, 52];
const CHARRED: [u8; 3] = [62, 56, 52];
const RUBBLE: [u8; 3] = [138, 126, 112];
const GOLD_MOSAIC: [u8; 3] = [204, 170, 82];
const OTTOMAN_PLASTER: [u8; 3] = [218, 196, 154];
const CARPET_CRIMSON: [u8; 3] = [142, 46, 44];
const CARPET_TURQUOISE: [u8; 3] = [44, 132, 118];
const MEDALLION_GREEN: [u8; 3] = [26, 62, 44];
const CURTAIN_CREAM: [u8; 3] = [234, 228, 214];
const WATER: [u8; 3] = [76, 118, 134];
/// Used exclusively with [`Model::glass_part`].
const WINDOW_GLASS: [u8; 3] = [58, 76, 92];

/// Surveyed model-space minaret coordinates (from OSM/Overture 3D parts).
pub(crate) const MINARET_SE_POS: Vec2 = Vec2::new(-38.7, 22.6);
pub(crate) const MINARET_NE_POS: Vec2 = Vec2::new(16.6, 70.1);
pub(crate) const MINARET_NW_POS: Vec2 = Vec2::new(74.2, -18.9);
pub(crate) const MINARET_SW_POS: Vec2 = Vec2::new(13.7, -58.3);

/// Build Hagia Sophia as it stood in `year` at `lod`. Returns `None` before 360 CE.
pub fn build(year: CalendarYear, lod: Lod) -> Option<Model> {
    let y = year.get();
    if y < 360 {
        return None;
    }
    let mut local = Model::default();
    if y < 404 {
        first_church(&mut local, lod);
    } else if y < 415 {
        first_church_ruins(&mut local, lod);
    } else if y < 532 {
        second_church(&mut local, lod);
    } else if y < 537 {
        justinian_construction(&mut local, lod);
    } else {
        basilica_and_precinct(&mut local, y, lod);
    }

    let mut m = Model::default();
    m.extend_placed(local, DOME_ORIGIN, AXIS_YAW);

    if y >= 537 {
        add_minarets(&mut m, y, lod);
        add_imperial_tombs(&mut m, year, lod);
    }

    m.batch_flat_parts();
    (!m.colliders.is_empty()).then_some(m)
}

// ---------------------------------------------------------------------------
// Low-level geometry helpers
// ---------------------------------------------------------------------------

fn box_part(m: &mut Model, colour: [u8; 3], lo: Vec3, hi: Vec3) {
    m.part(colour)
        .cuboid((lo + hi) * 0.5, hi - lo, Quat::IDENTITY);
}

fn box_glass(m: &mut Model, lo: Vec3, hi: Vec3) {
    m.glass_part(WINDOW_GLASS)
        .cuboid((lo + hi) * 0.5, hi - lo, Quat::IDENTITY);
}

fn box_solid(m: &mut Model, colour: [u8; 3], lo: Vec3, hi: Vec3) {
    box_part(m, colour, lo, hi);
    m.collide((lo + hi) * 0.5, hi - lo);
}

/// Add a closed outward-wound cylindrical column (visual + collider).
fn column(m: &mut Model, colour: [u8; 3], c: Vec2, y0: f32, y1: f32, r: f32, sides: usize) {
    lathe(m.part(colour), c, &[(r, y0), (r, y1)], sides, 0.0);
    m.collide(
        Vec3::new(c.x, (y0 + y1) * 0.5, c.y),
        Vec3::new(r * 2.0, y1 - y0, r * 2.0),
    );
}

/// Closed gabled roof with ridge running along `x` between `x0` and `x1`, centered at `z_mid`.
fn gabled_roof_x(
    m: &mut Model,
    (roof_c, gable_c): ([u8; 3], [u8; 3]),
    (x0, x1): (f32, f32),
    z_mid: f32,
    width: f32,
    (eaves, ridge): (f32, f32),
) {
    let hw = width * 0.5;
    slab(
        m.part(roof_c),
        x0,
        x1,
        &[
            Vec2::new(z_mid - hw, eaves),
            Vec2::new(z_mid, ridge),
            Vec2::new(z_mid + hw, eaves),
        ],
    );
    // Thin gable end caps in wall colour.
    for (x, out) in [(x0, Vec3::NEG_X), (x1, Vec3::X)] {
        face(
            m.part(gable_c),
            &[
                Vec3::new(x, eaves, z_mid - hw),
                Vec3::new(x, ridge, z_mid),
                Vec3::new(x, eaves, z_mid + hw),
            ],
            out,
        );
    }
    m.collide(
        Vec3::new((x0 + x1) * 0.5, (eaves + ridge) * 0.5, z_mid),
        Vec3::new(x1 - x0, ridge - eaves, width),
    );
}

/// Closed thick annular shell segment between angles `[a, b]` around `c`, from bottom cross-section
/// `(r_in0, r_out0, y0)` to top cross-section `(r_in1, r_out1, y1)`. Outer face uses `outer_c`,
/// inner face uses `inner_c`, caps use `edge_c`.
#[allow(clippy::too_many_arguments)]
fn shell_seg(
    m: &mut Model,
    c: Vec2,
    [a, b]: [f32; 2],
    (r_in0, r_out0, y0): (f32, f32, f32),
    (r_in1, r_out1, y1): (f32, f32, f32),
    outer_c: [u8; 3],
    inner_c: [u8; 3],
    edge_c: [u8; 3],
    cap_a: bool,
    cap_b: bool,
    cap_bot: bool,
    cap_top: bool,
) {
    let at = |t: f32, r: f32, y: f32| Vec3::new(c.x + r * t.cos(), y, c.y + r * t.sin());
    let mid_t = (a + b) * 0.5;
    let rad = Vec2::from_angle(mid_t);
    let dy = y1 - y0;
    let dr_out = r_out0 - r_out1;
    let dr_in = r_in0 - r_in1;

    let (ai0, ao0, bi0, bo0) = (
        at(a, r_in0, y0),
        at(a, r_out0, y0),
        at(b, r_in0, y0),
        at(b, r_out0, y0),
    );
    let (ai1, ao1, bi1, bo1) = (
        at(a, r_in1, y1),
        at(a, r_out1, y1),
        at(b, r_in1, y1),
        at(b, r_out1, y1),
    );

    let out_n = Vec3::new(rad.x * dy, dr_out, rad.y * dy);
    face(m.part(outer_c), &[ao0, bo0, bo1, ao1], out_n);

    let in_n = Vec3::new(-rad.x * dy, -dr_in, -rad.y * dy);
    face(m.part(inner_c), &[ai0, ai1, bi1, bi0], in_n);

    if cap_bot && r_out0 > r_in0 {
        face(m.part(edge_c), &[ai0, bi0, bo0, ao0], Vec3::NEG_Y);
    }
    if cap_top && r_out1 > r_in1 {
        face(m.part(edge_c), &[ai1, ao1, bo1, bi1], Vec3::Y);
    }
    if cap_a {
        let dir = Vec2::from_angle(a).perp() * -1.0;
        face(
            m.part(edge_c),
            &[ai0, ao0, ao1, ai1],
            Vec3::new(dir.x, 0.0, dir.y),
        );
    }
    if cap_b {
        let dir = Vec2::from_angle(b).perp();
        face(
            m.part(edge_c),
            &[ai0, ai1, ao1, ao0],
            Vec3::new(dir.x, 0.0, dir.y),
        );
    }
}

/// Add an oriented collider along a shell arc segment so hollow interiors stay clear.
fn shell_collide(
    m: &mut Model,
    c: Vec2,
    [a, b]: [f32; 2],
    (r_in0, r_out0, y0): (f32, f32, f32),
    (r_in1, r_out1, y1): (f32, f32, f32),
) {
    let mid_t = (a + b) * 0.5;
    let r_mid = 0.25 * (r_in0 + r_out0 + r_in1 + r_out1);
    let thick = 0.5 * ((r_out0 - r_in0) + (r_out1 - r_in1)).max(0.5);
    let arc = (r_mid * (b - a).abs()).max(0.5);
    let h = (y1 - y0).abs().max(0.5);
    let pos = Vec3::new(
        c.x + r_mid * mid_t.cos(),
        0.5 * (y0 + y1),
        c.y + r_mid * mid_t.sin(),
    );
    m.colliders.push(Collider {
        yaw: -mid_t,
        centre: pos,
        half: Vec3::new(thick * 0.5, h * 0.5, arc * 0.5),
    });
}

/// Gilt Byzantine cross finial.
fn finial_cross(m: &mut Model, c: Vec2, base_y: f32, scale: f32) {
    lathe(
        m.part(GILT),
        c,
        &[
            (0.0, base_y),
            (0.45 * scale, base_y + 0.35 * scale),
            (0.2 * scale, base_y + 0.7 * scale),
        ],
        8,
        0.0,
    );
    box_part(
        m,
        GILT,
        Vec3::new(c.x - 0.16 * scale, base_y + 0.6 * scale, c.y - 0.16 * scale),
        Vec3::new(c.x + 0.16 * scale, base_y + 3.2 * scale, c.y + 0.16 * scale),
    );
    box_part(
        m,
        GILT,
        Vec3::new(c.x - 0.15 * scale, base_y + 2.0 * scale, c.y - 0.95 * scale),
        Vec3::new(
            c.x + 0.15 * scale,
            base_y + 2.32 * scale,
            c.y + 0.95 * scale,
        ),
    );
}

/// Gilt Ottoman crescent (*alem*) finial.
fn finial_crescent(m: &mut Model, c: Vec2, base_y: f32, scale: f32) {
    lathe(
        m.part(GILT),
        c,
        &[
            (0.18 * scale, base_y),
            (0.42 * scale, base_y + 0.55 * scale),
            (0.14 * scale, base_y + 1.1 * scale),
            (0.28 * scale, base_y + 1.55 * scale),
            (0.11 * scale, base_y + 2.0 * scale),
        ],
        8,
        0.0,
    );
    // Crescent approximated by a curved arc of gilt segments in the (z, y) plane.
    let cy = base_y + 2.75 * scale;
    let r = 0.68 * scale;
    for k in 0..6 {
        let t0 = PI * 0.65 + k as f32 * (PI * 1.7 / 6.0);
        let t1 = PI * 0.65 + (k + 1) as f32 * (PI * 1.7 / 6.0);
        let p = Vec2::new(t0.cos() + t1.cos(), t0.sin() + t1.sin()) * (0.5 * r);
        let sz = 0.18 * scale;
        box_part(
            m,
            GILT,
            Vec3::new(c.x - sz, cy + p.y - sz, c.y + p.x - sz),
            Vec3::new(c.x + sz, cy + p.y + sz, c.y + p.x + sz),
        );
    }
}

// ---------------------------------------------------------------------------
// Pre-537 Churches & Construction Campaign
// ---------------------------------------------------------------------------

/// First Church (*Megale Ekklesia*, 360–404 CE): timber-roofed three-aisled basilica.
fn first_church(m: &mut Model, lod: Lod) {
    let segs = if lod == Lod::Far { 6 } else { 12 };
    // Raised floor
    box_solid(
        m,
        MARBLE_PALE,
        Vec3::new(-42.0, -FOOTING_M, -21.0),
        Vec3::new(32.0, FLOOR_Y, 21.0),
    );
    // Central nave body
    box_solid(
        m,
        WALL_BYZ,
        Vec3::new(-36.0, FLOOR_Y, -10.5),
        Vec3::new(32.0, 14.5, 10.5),
    );
    gabled_roof_x(
        m,
        (TERRACOTTA, WALL_BYZ),
        (-36.5, 32.5),
        0.0,
        22.0,
        (14.5, 21.0),
    );
    // Lower side aisles
    for s in [-1.0_f32, 1.0] {
        let z0 = if s < 0.0 { -21.0 } else { 10.5 };
        let z1 = if s < 0.0 { -10.5 } else { 21.0 };
        box_solid(
            m,
            WALL_BYZ,
            Vec3::new(-36.0, FLOOR_Y, z0),
            Vec3::new(32.0, 8.5, z1),
        );
        // Sloped aisle roof
        let z_in: f32 = if s < 0.0 { -10.5 } else { 10.5 };
        let z_out: f32 = if s < 0.0 { -21.5 } else { 21.5 };
        box_part(
            m,
            TERRACOTTA,
            Vec3::new(-36.2, 8.5, z_in.min(z_out)),
            Vec3::new(32.2, 10.2, z_in.max(z_out)),
        );
    }
    // Western narthex
    box_solid(
        m,
        WALL_BYZ,
        Vec3::new(-42.0, FLOOR_Y, -21.0),
        Vec3::new(-36.0, 11.0, 21.0),
    );
    box_part(
        m,
        TERRACOTTA,
        Vec3::new(-42.4, 11.0, -21.4),
        Vec3::new(-35.6, 12.2, 21.4),
    );
    // Clerestory windows
    if lod != Lod::Far {
        for i in 0..7 {
            let x = -30.0 + i as f32 * 9.5;
            for s in [-1.0_f32, 1.0] {
                box_glass(
                    m,
                    Vec3::new(x - 1.2, 10.8, s * 10.55 - 0.12),
                    Vec3::new(x + 1.2, 13.6, s * 10.55 + 0.12),
                );
            }
        }
    }
    // Semicircular eastern apse
    lathe(
        m.part(WALL_BYZ),
        Vec2::new(32.0, 0.0),
        &[(8.0, -FOOTING_M), (8.0, 11.5)],
        segs,
        0.0,
    );
    lathe(
        m.part(TERRACOTTA),
        Vec2::new(32.0, 0.0),
        &[(8.4, 11.5), (4.0, 14.5), (0.0, 15.8)],
        segs,
        0.0,
    );
    m.collide(Vec3::new(35.0, 7.0, 0.0), Vec3::new(8.0, 14.0, 16.0));
    finial_cross(m, Vec2::new(-35.5, 0.0), 21.0, 0.9);
}

/// First Church burned ruins (404–415 CE).
fn first_church_ruins(m: &mut Model, _lod: Lod) {
    box_solid(
        m,
        MARBLE_PALE,
        Vec3::new(-42.0, -FOOTING_M, -21.0),
        Vec3::new(36.0, FLOOR_Y, 21.0),
    );
    // Broken perimeter wall stubs
    let stubs = [
        (-42.0, -21.0, -30.0, -18.5, 5.2),
        (-22.0, -21.0, 8.0, -18.5, 3.8),
        (16.0, -21.0, 32.0, -18.5, 6.4),
        (-42.0, 18.5, -15.0, 21.0, 4.6),
        (-4.0, 18.5, 28.0, 21.0, 5.8),
        (-42.0, -18.5, -39.5, -5.0, 7.0),
        (-42.0, 5.0, -39.5, 18.5, 6.2),
        (29.5, -18.5, 32.0, -7.0, 6.8),
        (29.5, 7.0, 32.0, 18.5, 5.5),
    ];
    for (x0, z0, x1, z1, h) in stubs {
        box_solid(
            m,
            WALL_BYZ,
            Vec3::new(x0, FLOOR_Y, z0),
            Vec3::new(x1, h, z1),
        );
    }
    // Charred rubble mounds inside the ruined nave
    for (x, z, rx, rz, h) in [
        (-16.0, -4.0, 8.0, 6.0, 2.3),
        (6.0, 5.0, 9.0, 7.0, 2.6),
        (18.0, -6.0, 6.5, 5.5, 1.9),
        (-26.0, 8.0, 5.0, 4.5, 1.7),
    ] {
        box_solid(
            m,
            if x < 0.0 { CHARRED } else { RUBBLE },
            Vec3::new(x - rx, FLOOR_Y, z - rz),
            Vec3::new(x + rx, h, z + rz),
        );
    }
}

/// Second Church of Theodosius II (415–532 CE): larger five-aisled basilica with propylaeum.
fn second_church(m: &mut Model, lod: Lod) {
    let segs = if lod == Lod::Far { 6 } else { 14 };
    box_solid(
        m,
        MARBLE_PALE,
        Vec3::new(-45.0, -FOOTING_M, -25.0),
        Vec3::new(35.0, FLOOR_Y, 25.0),
    );
    // Tall central nave
    box_solid(
        m,
        WALL_BYZ,
        Vec3::new(-40.0, FLOOR_Y, -11.5),
        Vec3::new(35.0, 16.5, 11.5),
    );
    gabled_roof_x(
        m,
        (TERRACOTTA, WALL_BYZ),
        (-40.5, 35.5),
        0.0,
        24.0,
        (16.5, 24.0),
    );
    // Double side aisles (stepped heights)
    for s in [-1.0_f32, 1.0] {
        let (ia0, ia1) = if s < 0.0 {
            (-18.5, -11.5)
        } else {
            (11.5, 18.5)
        };
        let (oa0, oa1) = if s < 0.0 {
            (-25.0, -18.5)
        } else {
            (18.5, 25.0)
        };
        box_solid(
            m,
            WALL_BYZ,
            Vec3::new(-40.0, FLOOR_Y, ia0),
            Vec3::new(35.0, 12.0, ia1),
        );
        box_part(
            m,
            TERRACOTTA,
            Vec3::new(-40.2, 12.0, ia0),
            Vec3::new(35.2, 13.0, ia1),
        );
        box_solid(
            m,
            WALL_BYZ,
            Vec3::new(-40.0, FLOOR_Y, oa0),
            Vec3::new(35.0, 8.2, oa1),
        );
        box_part(
            m,
            TERRACOTTA,
            Vec3::new(-40.2, 8.2, oa0),
            Vec3::new(35.2, 9.2, oa1),
        );
    }
    // Inner western narthex
    box_solid(
        m,
        WALL_BYZ,
        Vec3::new(-45.0, FLOOR_Y, -25.0),
        Vec3::new(-40.0, 12.0, 25.0),
    );
    box_part(
        m,
        TERRACOTTA,
        Vec3::new(-45.3, 12.0, -25.3),
        Vec3::new(-39.7, 13.1, 25.3),
    );
    // Clerestory windows
    if lod != Lod::Far {
        for i in 0..8 {
            let x = -33.0 + i as f32 * 9.0;
            for s in [-1.0_f32, 1.0] {
                box_glass(
                    m,
                    Vec3::new(x - 1.3, 13.2, s * 11.55 - 0.12),
                    Vec3::new(x + 1.3, 15.8, s * 11.55 + 0.12),
                );
            }
        }
    }
    // Eastern apse
    lathe(
        m.part(WALL_BYZ),
        Vec2::new(35.0, 0.0),
        &[(9.2, -FOOTING_M), (9.2, 13.0)],
        segs,
        0.0,
    );
    lathe(
        m.part(TERRACOTTA),
        Vec2::new(35.0, 0.0),
        &[(9.6, 13.0), (4.6, 16.5), (0.0, 18.0)],
        segs,
        0.0,
    );
    m.collide(Vec3::new(38.0, 8.0, 0.0), Vec3::new(9.0, 16.0, 18.0));
    // Monumental Theodosian western propylaeum (x in [-54, -45], z in [-17, +17])
    box_solid(
        m,
        MARBLE_PALE,
        Vec3::new(-54.0, -FOOTING_M, -17.0),
        Vec3::new(-45.0, 1.6, 17.0),
    );
    let col_sides = if lod == Lod::Far { 6 } else { 8 };
    for i in 0..6 {
        let z = -14.0 + i as f32 * 5.6;
        column(
            m,
            MARBLE_PALE,
            Vec2::new(-52.5, z),
            1.6,
            10.5,
            0.72,
            col_sides,
        );
    }
    // Entablature & pediment
    box_solid(
        m,
        MARBLE_PALE,
        Vec3::new(-53.6, 10.5, -16.8),
        Vec3::new(-45.0, 12.0, 16.8),
    );
    slab(
        m.part(TERRACOTTA),
        -53.8,
        -44.8,
        &[
            Vec2::new(-17.0, 12.0),
            Vec2::new(0.0, 15.2),
            Vec2::new(17.0, 12.0),
        ],
    );
    face(
        m.part(MARBLE_PALE),
        &[
            Vec3::new(-53.8, 12.0, -16.8),
            Vec3::new(-53.8, 15.0, 0.0),
            Vec3::new(-53.8, 12.0, 16.8),
        ],
        Vec3::NEG_X,
    );
    finial_cross(m, Vec2::new(-39.5, 0.0), 24.0, 1.0);
}

/// Justinian's construction campaign (532–537 CE): rising walls, four great piers, scaffolding.
fn justinian_construction(m: &mut Model, lod: Lod) {
    box_solid(
        m,
        MARBLE_PALE,
        Vec3::new(-50.0, -FOOTING_M, -36.0),
        Vec3::new(38.0, FLOOR_Y, 36.0),
    );
    // Rising outer perimeter walls (leaving west entrance gap)
    box_solid(
        m,
        WALL_BYZ,
        Vec3::new(-38.0, FLOOR_Y, -36.5),
        Vec3::new(36.0, 13.5, -34.0),
    );
    box_solid(
        m,
        WALL_BYZ,
        Vec3::new(-38.0, FLOOR_Y, 34.0),
        Vec3::new(36.0, 13.5, 36.5),
    );
    box_solid(
        m,
        WALL_BYZ,
        Vec3::new(-50.0, FLOOR_Y, -36.5),
        Vec3::new(-47.5, 10.0, -4.5),
    );
    box_solid(
        m,
        WALL_BYZ,
        Vec3::new(-50.0, FLOOR_Y, 4.5),
        Vec3::new(-47.5, 10.0, 36.5),
    );
    box_solid(
        m,
        WALL_BYZ,
        Vec3::new(35.0, FLOOR_Y, -36.5),
        Vec3::new(37.5, 14.0, -8.0),
    );
    box_solid(
        m,
        WALL_BYZ,
        Vec3::new(35.0, FLOOR_Y, 8.0),
        Vec3::new(37.5, 14.0, 36.5),
    );
    // Four massive rising crossing piers
    for sx in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            let (cx, cz) = (sx * 16.5, sz * 16.5);
            box_solid(
                m,
                WALL_BYZ,
                Vec3::new(cx - 3.0, FLOOR_Y, cz - 3.0),
                Vec3::new(cx + 3.0, 26.0, cz + 3.0),
            );
        }
    }
    // Lower transverse arch stubs & scaffolding
    if lod != Lod::Far {
        for sx in [-1.0_f32, 1.0] {
            for sz in [-1.0_f32, 1.0] {
                let (px, pz) = (sx * 12.2, sz * 12.2);
                box_part(
                    m,
                    WOOD,
                    Vec3::new(px - 0.5, FLOOR_Y, pz - 0.5),
                    Vec3::new(px + 0.5, 29.0, pz + 0.5),
                );
            }
        }
        for y in [10.0_f32, 18.0, 25.0] {
            box_part(
                m,
                WOOD,
                Vec3::new(-13.0, y, -12.6),
                Vec3::new(13.0, y + 0.45, -11.8),
            );
            box_part(
                m,
                WOOD,
                Vec3::new(-13.0, y, 11.8),
                Vec3::new(13.0, y + 0.45, 12.6),
            );
            box_part(
                m,
                WOOD,
                Vec3::new(-12.6, y, -12.6),
                Vec3::new(-11.8, y + 0.45, 12.6),
            );
            box_part(
                m,
                WOOD,
                Vec3::new(11.8, y, -12.6),
                Vec3::new(12.6, y + 0.45, 12.6),
            );
        }
    }
    // Partial eastern apse walls
    lathe(
        m.part(WALL_BYZ),
        Vec2::new(36.9, 0.0),
        &[(6.8, -FOOTING_M), (6.8, 12.5)],
        if lod == Lod::Far { 6 } else { 12 },
        0.0,
    );
    m.collide(Vec3::new(38.0, 6.0, 0.0), Vec3::new(7.0, 12.0, 13.0));
}

// ---------------------------------------------------------------------------
// Justinian's Basilica (537 CE – present)
// ---------------------------------------------------------------------------

fn wall_palette(y: i32) -> ([u8; 3], Option<[u8; 3]>) {
    if y < 1847 {
        (WALL_BYZ, None)
    } else if y < 1935 {
        (WALL_FOSSATI, Some(STRIPE_FOSSATI))
    } else {
        (WALL_MODERN, None)
    }
}

fn basilica_and_precinct(m: &mut Model, y: i32, lod: Lod) {
    let (wall_c, stripe_c) = wall_palette(y);
    let inner_dome_c = if (1453..1935).contains(&y) {
        OTTOMAN_PLASTER
    } else {
        GOLD_MOSAIC
    };
    let east_collapsed = (558..562).contains(&y) || (1346..1354).contains(&y);
    let west_collapsed = (989..994).contains(&y);

    // Continuous nave + narthex floor (sits at y = 0.65 >= GROUND_TOP_M).
    box_solid(
        m,
        MARBLE_PALE,
        Vec3::new(-52.0, -FOOTING_M, -36.5),
        Vec3::new(38.0, FLOOR_Y, 36.5),
    );

    add_perimeter_and_galleries(m, wall_c, stripe_c, lod);
    add_narthex(m, wall_c, stripe_c);
    add_crossing_and_tympana(m, wall_c, stripe_c, lod);
    add_drum_and_main_dome(
        m,
        y,
        (east_collapsed, west_collapsed),
        (wall_c, stripe_c, inner_dome_c),
        lod,
    );
    add_semidomes_and_apse(m, east_collapsed, wall_c, inner_dome_c, lod);
    if lod != Lod::Far {
        ceilings::great_arches(m, wall_c);
        ceilings::corner_vaults(m, inner_dome_c);
        ceilings::exedra_arches(m, wall_c, inner_dome_c);
        ceilings::apse_arch(m, wall_c, inner_dome_c);
    }

    // Era-specific interior fittings (visible when flying inside at Full & Mid).
    if lod != Lod::Far {
        add_interior_fittings(m, y);
        add_door_and_lamps(m);
    }

    // Dated exterior & courtyard additions.
    add_courtyard_additions(m, y, wall_c, lod);
}

fn add_perimeter_and_galleries(
    m: &mut Model,
    wall_c: [u8; 3],
    stripe_c: Option<[u8; 3]>,
    lod: Lod,
) {
    // Outer perimeter side walls (north & south) with exterior glazed window bays.
    for s in [-1.0_f32, 1.0] {
        let z0 = if s < 0.0 { -36.5 } else { 34.1 };
        let z1 = if s < 0.0 { -34.1 } else { 36.5 };
        box_solid(
            m,
            wall_c,
            Vec3::new(-38.0, FLOOR_Y, z0),
            Vec3::new(36.0, 24.0, z1),
        );
        box_part(
            m,
            LEAD,
            Vec3::new(-38.1, 24.0, z0),
            Vec3::new(36.1, 24.8, z1),
        );
        if let Some(sc) = stripe_c {
            let z_face = if s < 0.0 { -36.58 } else { 36.42 };
            for by in [8.5_f32, 16.5, 22.0] {
                box_part(
                    m,
                    sc,
                    Vec3::new(-38.0, by, z_face),
                    Vec3::new(36.0, by + 1.15, z_face + 0.16),
                );
            }
        }
        if lod != Lod::Far {
            let z_face = if s < 0.0 { -36.62 } else { 36.52 };
            for i in 0..7 {
                let wx = -28.0 + i as f32 * 9.3;
                box_glass(
                    m,
                    Vec3::new(wx - 1.3, 4.0, z_face),
                    Vec3::new(wx + 1.3, 8.2, z_face + 0.10),
                );
                box_glass(
                    m,
                    Vec3::new(wx - 1.3, 14.0, z_face),
                    Vec3::new(wx + 1.3, 19.2, z_face + 0.10),
                );
            }
        }
    }

    // Two-story side aisles & galleries (open toward central nave along z = ±17.5).
    for s in [-1.0_f32, 1.0] {
        let z_in: f32 = if s < 0.0 { -18.0 } else { 18.0 };
        let z_out: f32 = if s < 0.0 { -34.1 } else { 34.1 };
        let (za, zb) = (z_in.min(z_out), z_in.max(z_out));
        // Gallery floor slab
        box_solid(
            m,
            wall_c,
            Vec3::new(-36.0, 11.0, za),
            Vec3::new(34.0, 12.4, zb),
        );
        // Upper gallery roof
        box_solid(
            m,
            wall_c,
            Vec3::new(-36.0, 22.4, za),
            Vec3::new(34.0, 24.0, zb),
        );
        box_part(
            m,
            LEAD,
            Vec3::new(-36.1, 24.0, za),
            Vec3::new(34.1, 24.8, zb),
        );
        // Arcade columns separating nave from aisles (Full & Mid only)
        if lod != Lod::Far {
            let z_col = s * 17.5;
            for i in 0..6 {
                let cx = -11.0 + i as f32 * 4.4;
                column(m, MARBLE_PALE, Vec2::new(cx, z_col), FLOOR_Y, 11.0, 0.55, 6);
                column(m, MARBLE_PALE, Vec2::new(cx, z_col), 12.4, 22.4, 0.45, 6);
            }
        }
    }
}

/// The west door, and the lamps: in the narthex, low round the nave and up under the dome.
fn add_door_and_lamps(m: &mut Model) {
    m.hang_doors(BRONZE, false, &[[-3.5, 3.5, 8.65]], [-51.4, 1.0], FLOOR_Y);
    let door = m.doors[0];
    m.light_doorway(&door);
    let narthex = [Vec3::new(-50.0, 0.0, -34.2), Vec3::new(-38.0, 22.0, 34.2)];
    m.light(Vec3::new(-41.0, 9.0, 0.0), 12.0, narthex);
    let nave = [Vec3::new(-38.0, 0.0, -34.2), Vec3::new(45.0, 40.0, 34.2)];
    for (x, z) in [(-20.0, 0.0), (0.0, -9.0), (0.0, 9.0), (22.0, 0.0)] {
        m.light(Vec3::new(x, 13.0, z), 20.0, nave);
    }
    let dome = [Vec3::new(-17.0, 38.0, -17.0), Vec3::new(17.0, 55.5, 17.0)];
    m.light(Vec3::Y * 40.0, 24.0, dome);
}

fn add_narthex(m: &mut Model, wall_c: [u8; 3], stripe_c: Option<[u8; 3]>) {
    // Exonarthex & Inner Narthex with CLEAR open western doorway: z in [-3.5, +3.5], y in [0.65, 8.65].
    for (x0, x1, h) in [
        (-52.0_f32, -50.0, 11.5),
        (-45.0, -43.0, 22.5),
        (-38.0, -36.0, 24.0),
    ] {
        box_solid(
            m,
            wall_c,
            Vec3::new(x0, FLOOR_Y, -36.5),
            Vec3::new(x1, h, -3.5),
        );
        box_solid(
            m,
            wall_c,
            Vec3::new(x0, FLOOR_Y, 3.5),
            Vec3::new(x1, h, 36.5),
        );
        // Lintel above the open 7 m wide × 8 m tall entrance doorway
        box_solid(m, wall_c, Vec3::new(x0, 8.65, -3.5), Vec3::new(x1, h, 3.5));
        if let Some(sc) = stripe_c
            && x0 < -51.0
        {
            box_part(
                m,
                sc,
                Vec3::new(x0 - 0.14, 9.2, -36.5),
                Vec3::new(x0, 10.4, 36.5),
            );
        }
    }
    // Exonarthex & inner narthex side end walls and lead roofs
    box_solid(
        m,
        wall_c,
        Vec3::new(-52.0, FLOOR_Y, -36.5),
        Vec3::new(-38.0, 11.5, -34.1),
    );
    box_solid(
        m,
        wall_c,
        Vec3::new(-52.0, FLOOR_Y, 34.1),
        Vec3::new(-38.0, 11.5, 36.5),
    );
    box_solid(
        m,
        wall_c,
        Vec3::new(-45.0, 11.5, -36.5),
        Vec3::new(-38.0, 22.5, -34.1),
    );
    box_solid(
        m,
        wall_c,
        Vec3::new(-45.0, 11.5, 34.1),
        Vec3::new(-38.0, 22.5, 36.5),
    );
    box_solid(
        m,
        wall_c,
        Vec3::new(-52.0, 11.0, -36.5),
        Vec3::new(-45.0, 12.2, 36.5),
    );
    box_part(
        m,
        LEAD,
        Vec3::new(-52.2, 12.2, -36.7),
        Vec3::new(-45.0, 12.8, 36.7),
    );
    box_solid(
        m,
        wall_c,
        Vec3::new(-45.0, 22.0, -36.5),
        Vec3::new(-36.0, 23.6, 36.5),
    );
    box_part(
        m,
        LEAD,
        Vec3::new(-45.2, 23.6, -36.7),
        Vec3::new(-36.0, 24.4, 36.7),
    );

    // Eastern flanking walls beside the apse (x = 34..36).
    box_solid(
        m,
        wall_c,
        Vec3::new(34.0, FLOOR_Y, -36.5),
        Vec3::new(36.0, 24.0, -7.0),
    );
    box_solid(
        m,
        wall_c,
        Vec3::new(34.0, FLOOR_Y, 7.0),
        Vec3::new(36.0, 24.0, 36.5),
    );
}

fn add_crossing_and_tympana(m: &mut Model, wall_c: [u8; 3], stripe_c: Option<[u8; 3]>, lod: Lod) {
    // Four great crossing piers & upper pendentive square transition (y = 24..40).
    for sx in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            let (cx, cz) = (sx * 16.5, sz * 16.5);
            box_solid(
                m,
                wall_c,
                Vec3::new(cx - 2.8, FLOOR_Y, cz - 2.8),
                Vec3::new(cx + 2.8, 32.0, cz + 2.8),
            );
            // Massive corner buttress turrets above the piers up to dome base
            box_solid(
                m,
                wall_c,
                Vec3::new(cx - 3.0, 32.0, cz - 3.0),
                Vec3::new(cx + 3.0, 40.5, cz + 3.0),
            );
            box_part(
                m,
                LEAD,
                Vec3::new(cx - 3.1, 40.5, cz - 3.1),
                Vec3::new(cx + 3.1, 41.2, cz + 3.1),
            );
        }
    }

    // Upper square pendentive frame around the dome springing (hollow inside!).
    for s in [-1.0_f32, 1.0] {
        box_solid(
            m,
            wall_c,
            Vec3::new(-19.5, 36.0, s * 17.5 - 1.5),
            Vec3::new(19.5, 40.2, s * 17.5 + 1.5),
        );
        box_solid(
            m,
            wall_c,
            Vec3::new(s * 17.5 - 1.5, 36.0, -16.0),
            Vec3::new(s * 17.5 + 1.5, 40.2, 16.0),
        );
        if let Some(sc) = stripe_c {
            box_part(
                m,
                sc,
                Vec3::new(-19.5, 38.2, s * 19.0 - 0.14),
                Vec3::new(19.5, 39.4, s * 19.0 + 0.14),
            );
        }
    }

    // Monumental North & South Tympanum walls (y = 24..36.5) with tiered arched window arrays.
    for s in [-1.0_f32, 1.0] {
        let z_in = s * 16.5;
        let z_out = s * 18.5;
        box_solid(
            m,
            wall_c,
            Vec3::new(-14.0, 24.0, z_in.min(z_out)),
            Vec3::new(14.0, 36.2, z_in.max(z_out)),
        );
        if lod != Lod::Far {
            let zf_out = s * 18.56;
            let zf_in = s * 16.44;
            for i in 0..7 {
                let wx = -10.5 + i as f32 * 3.5;
                box_glass(
                    m,
                    Vec3::new(wx - 0.9, 25.4, zf_out - 0.08),
                    Vec3::new(wx + 0.9, 29.8, zf_out + 0.08),
                );
                box_glass(
                    m,
                    Vec3::new(wx - 0.9, 25.4, zf_in - 0.08),
                    Vec3::new(wx + 0.9, 29.8, zf_in + 0.08),
                );
            }
            for i in 0..5 {
                let wx = -7.0 + i as f32 * 3.5;
                box_glass(
                    m,
                    Vec3::new(wx - 0.85, 31.2, zf_out - 0.08),
                    Vec3::new(wx + 0.85, 34.4, zf_out + 0.08),
                );
                box_glass(
                    m,
                    Vec3::new(wx - 0.85, 31.2, zf_in - 0.08),
                    Vec3::new(wx + 0.85, 34.4, zf_in + 0.08),
                );
            }
        }
        if let Some(sc) = stripe_c {
            box_part(
                m,
                sc,
                Vec3::new(-14.0, 30.1, s * 18.58 - 0.08),
                Vec3::new(14.0, 30.9, s * 18.58 + 0.08),
            );
        }
    }
}

fn add_drum_and_main_dome(
    m: &mut Model,
    y: i32,
    (east_collapsed, west_collapsed): (bool, bool),
    (wall_c, stripe_c, inner_dome_c): ([u8; 3], Option<[u8; 3]>, [u8; 3]),
    lod: Lod,
) {
    let any_collapse = east_collapsed || west_collapsed;
    let dome_rise = if y < 562 { 9.75 } else { 16.0 };

    // Hollow 40-window drum (y = 40.0..44.8).
    let dome_segs = match lod {
        Lod::Full => 24,
        Lod::Mid => 16,
        Lod::Far => 12,
    };
    let breach_fn = |t: f32| {
        if east_collapsed {
            t.cos() > 0.25
        } else if west_collapsed {
            t.cos() < -0.30
        } else {
            false
        }
    };
    let drum_r_in = 16.0_f32;
    let drum_r_out = 17.5_f32;
    let drum_segs = if lod == Lod::Full { 40 } else { dome_segs };
    for i in 0..drum_segs {
        let a = i as f32 * TAU / drum_segs as f32;
        let b = (i + 1) as f32 * TAU / drum_segs as f32;
        let mid_t = (a + b) * 0.5;
        if breach_fn(mid_t) {
            continue;
        }
        // Solid rib pier
        let pier_b = if lod == Lod::Full {
            a + (b - a) * 0.55
        } else {
            b
        };
        shell_seg(
            m,
            Vec2::ZERO,
            [a, pier_b],
            (drum_r_in, drum_r_out, 40.0),
            (drum_r_in, drum_r_out, 44.8),
            wall_c,
            inner_dome_c,
            wall_c,
            lod == Lod::Full,
            lod == Lod::Full,
            true,
            true,
        );
        if lod == Lod::Full {
            // Glazed window bay between piers
            let r_win = 16.75;
            let wt = (pier_b + b) * 0.5;
            let pos = Vec3::new(r_win * wt.cos(), 42.3, r_win * wt.sin());
            let mut bld = Model::default();
            bld.glass_part(WINDOW_GLASS).cuboid(
                Vec3::ZERO,
                Vec3::new(0.28, 3.0, 1.1),
                Quat::IDENTITY,
            );
            m.extend_placed(bld, Vec2::new(pos.x, pos.z), wt);
            // Window sill and lintel
            shell_seg(
                m,
                Vec2::ZERO,
                [pier_b, b],
                (drum_r_in, drum_r_out, 40.0),
                (drum_r_in, drum_r_out, 40.9),
                wall_c,
                inner_dome_c,
                wall_c,
                false,
                false,
                true,
                true,
            );
            shell_seg(
                m,
                Vec2::ZERO,
                [pier_b, b],
                (drum_r_in, drum_r_out, 43.8),
                (drum_r_in, drum_r_out, 44.8),
                stripe_c.unwrap_or(wall_c),
                inner_dome_c,
                wall_c,
                false,
                false,
                true,
                true,
            );
        }
        shell_collide(
            m,
            Vec2::ZERO,
            [a, b],
            (drum_r_in, drum_r_out, 40.0),
            (drum_r_in, drum_r_out, 44.8),
        );
    }

    // Hollow main dome: 49.75 m crown in 537–561 CE; 56.0 m crown (+6.25 m) from 562 CE.
    // Springing at 40.0 m; outer crown exactly 40.0 + dome_rise (so 49.75 m or 56.0 m!).
    let dome_rings = match lod {
        Lod::Full => 5,
        Lod::Mid => 4,
        Lod::Far => 3,
    };
    hollow_dome_exact_crown(
        m,
        Vec2::ZERO,
        0.0,
        TAU,
        15.8,
        17.1,
        40.0,
        dome_rise,
        dome_segs,
        dome_rings,
        LEAD,
        inner_dome_c,
        wall_c,
        breach_fn,
    );

    if lod == Lod::Full {
        ceilings::pendentives(m, inner_dome_c, breach_fn);
    }

    // Rooftop finial (absent during active collapse years)
    if !any_collapse {
        let crown_y = 40.0 + dome_rise;
        if y < 1453 {
            finial_cross(m, Vec2::ZERO, crown_y, 1.0);
        } else {
            finial_crescent(m, Vec2::ZERO, crown_y, 1.0);
        }
    } else {
        // Collapsed rubble inside the breached side of the nave floor
        let rx = if east_collapsed { 11.0 } else { -11.0 };
        for (ox, oz, w, h) in [
            (0.0, 0.0, 7.0, 3.2),
            (3.5, 4.0, 5.0, 2.2),
            (-2.5, -4.5, 4.5, 2.4),
        ] {
            box_solid(
                m,
                RUBBLE,
                Vec3::new(rx + ox - w * 0.5, FLOOR_Y, oz - w * 0.4),
                Vec3::new(rx + ox + w * 0.5, h, oz + w * 0.4),
            );
        }
    }
}

fn add_semidomes_and_apse(
    m: &mut Model,
    east_collapsed: bool,
    wall_c: [u8; 3],
    inner_dome_c: [u8; 3],
    lod: Lod,
) {
    // West & East great semi-domes (hollow shells opening into the nave).
    let semi_segs = if lod == Lod::Far { 6 } else { 12 };
    let semi_rings = if lod == Lod::Far { 2 } else { 3 };
    hollow_dome_exact_crown(
        m,
        Vec2::new(ceilings::SEMI_X[0], 0.0),
        FRAC_PI_2,
        PI,
        15.0,
        16.5,
        23.0,
        16.0,
        semi_segs,
        semi_rings,
        LEAD,
        inner_dome_c,
        wall_c,
        |_| false,
    );
    hollow_dome_exact_crown(
        m,
        Vec2::new(ceilings::SEMI_X[1], 0.0),
        -FRAC_PI_2,
        PI,
        15.0,
        16.5,
        23.0,
        16.0,
        semi_segs,
        semi_rings,
        LEAD,
        inner_dome_c,
        wall_c,
        |t| east_collapsed && t.cos() > 0.35,
    );

    // Four true semi-domed exedrae flanking the half-domes.
    let ex_segs = if lod == Lod::Far { 4 } else { 8 };
    for (Vec2 { x: ex, y: ez }, bearing) in ceilings::exedrae() {
        let a_start = bearing - FRAC_PI_2;
        // Curved cylindrical lower wall
        for i in 0..ex_segs {
            let a = a_start + i as f32 * PI / ex_segs as f32;
            let b = a + PI / ex_segs as f32;
            shell_seg(
                m,
                Vec2::new(ex, ez),
                [a, b],
                (5.0, 6.2, FLOOR_Y),
                (5.0, 6.2, 29.0),
                wall_c,
                inner_dome_c,
                wall_c,
                i == 0,
                i + 1 == ex_segs,
                false,
                true,
            );
            if i == 0 || i == ex_segs / 2 || i + 1 == ex_segs {
                shell_collide(
                    m,
                    Vec2::new(ex, ez),
                    [a, b],
                    (5.0, 6.2, FLOOR_Y),
                    (5.0, 6.2, 29.0),
                );
            }
        }
        hollow_dome_exact_crown(
            m,
            Vec2::new(ex, ez),
            a_start,
            PI,
            5.0,
            6.3,
            29.0,
            5.5,
            ex_segs,
            2,
            LEAD,
            inner_dome_c,
            wall_c,
            |_| false,
        );
    }

    // True semi-domed eastern apse (with 3 glazed east windows at Full/Mid).
    let apse_segs = if lod == Lod::Far { 5 } else { 8 };
    for i in 0..apse_segs {
        let a = -FRAC_PI_2 + i as f32 * PI / apse_segs as f32;
        let b = a + PI / apse_segs as f32;
        shell_seg(
            m,
            Vec2::new(36.9, 0.0),
            [a, b],
            (5.8, 7.2, FLOOR_Y),
            (5.8, 7.2, 27.0),
            wall_c,
            inner_dome_c,
            wall_c,
            i == 0,
            i + 1 == apse_segs,
            false,
            true,
        );
        shell_collide(
            m,
            Vec2::new(36.9, 0.0),
            [a, b],
            (5.8, 7.2, FLOOR_Y),
            (5.8, 7.2, 27.0),
        );
    }
    if lod != Lod::Far {
        for wt in [-0.45_f32, 0.0, 0.45] {
            let p = Vec2::new(36.9 + 7.25 * wt.cos(), 7.25 * wt.sin());
            let mut bld = Model::default();
            bld.glass_part(WINDOW_GLASS).cuboid(
                Vec3::ZERO,
                Vec3::new(0.22, 6.2, 2.0),
                Quat::IDENTITY,
            );
            m.extend_placed(bld, p, wt);
        }
    }
    hollow_dome_exact_crown(
        m,
        Vec2::new(36.9, 0.0),
        -FRAC_PI_2,
        PI,
        5.8,
        7.3,
        27.0,
        6.0,
        apse_segs,
        2,
        LEAD,
        inner_dome_c,
        wall_c,
        |_| false,
    );
}

/// Exact-crown variant of [`hollow_dome`]: the outer peak reaches precisely `base_y + rise`.
#[allow(clippy::too_many_arguments)]
fn hollow_dome_exact_crown(
    m: &mut Model,
    c: Vec2,
    angle_start: f32,
    angle_span: f32,
    r_in: f32,
    r_out: f32,
    base_y: f32,
    rise: f32,
    segs: usize,
    rings: usize,
    outer_c: [u8; 3],
    inner_c: [u8; 3],
    edge_c: [u8; 3],
    breached: impl Fn(f32) -> bool,
) {
    let full_circle = (angle_span - TAU).abs() < 1e-3;
    let kept: Vec<bool> = (0..segs)
        .map(|i| {
            let t = angle_start + (i as f32 + 0.5) * angle_span / segs as f32;
            !breached(t)
        })
        .collect();
    for i in 0..segs {
        if !kept[i] {
            continue;
        }
        let a = angle_start + i as f32 * angle_span / segs as f32;
        let b = a + angle_span / segs as f32;
        let prev_open = if i == 0 {
            !full_circle || !kept[segs - 1]
        } else {
            !kept[i - 1]
        };
        let next_open = if i + 1 == segs {
            !full_circle || !kept[0]
        } else {
            !kept[i + 1]
        };
        for j in 0..rings {
            let p0 = FRAC_PI_2 * j as f32 / rings as f32;
            let p1 = FRAC_PI_2 * (j + 1) as f32 / rings as f32;
            let ri0 = (r_in * p0.cos()).max(0.0);
            let ri1 = (r_in * p1.cos()).max(0.0);
            let ro0 = (r_out * p0.cos()).max(0.15);
            let ro1 = (r_out * p1.cos()).max(0.15);
            let y0 = base_y + rise * p0.sin();
            let y1 = base_y + rise * p1.sin();
            let s0 = (ri0, ro0, y0);
            let s1 = (ri1, ro1, y1);
            shell_seg(
                m,
                c,
                [a, b],
                s0,
                s1,
                outer_c,
                inner_c,
                edge_c,
                prev_open,
                next_open,
                j == 0,
                j + 1 == rings,
            );
            if j == 0 || j == rings / 2 || j + 1 == rings {
                shell_collide(m, c, [a, b], s0, s1);
            }
        }
    }
}

fn add_interior_fittings(m: &mut Model, y: i32) {
    if y < 1453 {
        // Byzantine church fittings:
        // Porphyry & gold circular omphalion on nave floor (offset south so z=0 path stays open).
        lathe(
            m.part(PORPHYRY),
            Vec2::new(4.0, 7.0),
            &[(3.5, FLOOR_Y), (3.5, FLOOR_Y + 0.08)],
            16,
            0.0,
        );
        lathe(
            m.part(GOLD_MOSAIC),
            Vec2::new(4.0, 7.0),
            &[(1.6, FLOOR_Y + 0.08), (1.6, FLOOR_Y + 0.12)],
            12,
            0.0,
        );
        // Raised eastern bema & marble altar
        box_solid(
            m,
            MARBLE_PALE,
            Vec3::new(25.0, FLOOR_Y, -10.0),
            Vec3::new(39.0, 1.35, 10.0),
        );
        box_solid(
            m,
            GOLD_MOSAIC,
            Vec3::new(31.0, 1.35, -2.0),
            Vec3::new(33.2, 2.75, 2.0),
        );
        // Colonnaded chancel screen (iconostasis) with central royal gate
        for z in [-7.5_f32, -5.0, -2.5, 2.5, 5.0, 7.5] {
            column(m, MARBLE_PALE, Vec2::new(25.2, z), 1.35, 5.6, 0.28, 6);
        }
        box_solid(
            m,
            GOLD_MOSAIC,
            Vec3::new(24.9, 5.6, -8.2),
            Vec3::new(25.5, 6.2, 8.2),
        );
        // Gilded ambo on the central axis toward the east (behind x=0).
        lathe(
            m.part(MARBLE_PALE),
            Vec2::new(11.0, 3.8),
            &[(1.6, FLOOR_Y), (1.6, 2.8)],
            8,
            0.0,
        );
        box_part(
            m,
            GOLD_MOSAIC,
            Vec3::new(10.0, 2.8, 2.8),
            Vec3::new(12.0, 3.6, 4.8),
        );
    } else {
        // Ottoman mosque fittings (retained in museum & post-2020 mosque stages):
        if y < 1935 {
            // Crimson prayer carpets (1453–1935)
            box_part(
                m,
                CARPET_CRIMSON,
                Vec3::new(-33.0, FLOOR_Y, -15.5),
                Vec3::new(32.0, FLOOR_Y + 0.08, 15.5),
            );
        } else if y < 2020 {
            // Museum: exposed pale marble floor + omphalion
            lathe(
                m.part(PORPHYRY),
                Vec2::new(4.0, 7.0),
                &[(3.5, FLOOR_Y), (3.5, FLOOR_Y + 0.08)],
                16,
                0.0,
            );
        } else {
            // 2020+ Grand Mosque: turquoise prayer carpets
            box_part(
                m,
                CARPET_TURQUOISE,
                Vec3::new(-33.0, FLOOR_Y, -15.5),
                Vec3::new(32.0, FLOOR_Y + 0.08, 15.5),
            );
            // Two tall cream drapery curtains screening the upper apse mosaics
            box_part(
                m,
                CURTAIN_CREAM,
                Vec3::new(34.5, 14.0, -5.8),
                Vec3::new(34.9, 28.5, -0.6),
            );
            box_part(
                m,
                CURTAIN_CREAM,
                Vec3::new(34.5, 14.0, 0.6),
                Vec3::new(34.9, 28.5, 5.8),
            );
        }

        // Gilded marble mihrab inside the eastern apse (angled slightly south toward Mecca)
        box_solid(
            m,
            GOLD_MOSAIC,
            Vec3::new(40.2, FLOOR_Y, 1.0),
            Vec3::new(41.8, 7.6, 3.6),
        );
        // Stepped marble minbar
        for step in 0..6 {
            let x = 28.0 + step as f32 * 0.7;
            let h = FLOOR_Y + 0.6 + step as f32 * 0.85;
            box_solid(
                m,
                MARBLE_PALE,
                Vec3::new(x, FLOOR_Y, 4.8),
                Vec3::new(x + 0.72, h, 6.4),
            );
        }
        // Sultan's lodge (hünkâr mahfili) beside the NE pier
        box_solid(
            m,
            GOLD_MOSAIC,
            Vec3::new(15.5, 3.8, -13.5),
            Vec3::new(22.5, 8.2, -9.8),
        );
        for (px, pz) in [
            (16.0_f32, -13.0),
            (22.0, -13.0),
            (16.0, -10.3),
            (22.0, -10.3),
        ] {
            column(m, MARBLE_PALE, Vec2::new(px, pz), FLOOR_Y, 3.8, 0.25, 6);
        }

        // Eight giant Fossati calligraphy medallions (from 1847 onward)
        if y >= 1847 {
            let medallions = [
                (Vec3::new(-13.5, 19.5, -13.8), -0.65_f32),
                (Vec3::new(-13.5, 19.5, 13.8), 0.65),
                (Vec3::new(13.5, 19.5, -13.8), -2.49),
                (Vec3::new(13.5, 19.5, 13.8), 2.49),
                (Vec3::new(-22.5, 18.5, -11.5), -0.5),
                (Vec3::new(-22.5, 18.5, 11.5), 0.5),
                (Vec3::new(22.5, 18.5, -11.5), -2.64),
                (Vec3::new(22.5, 18.5, 11.5), 2.64),
            ];
            for (pos, yaw) in medallions {
                let mut disc = Model::default();
                // Disc lying in local (z, y) plane facing +x
                let ring_green: Vec<Vec2> = (0..12)
                    .map(|k| {
                        let a = k as f32 * TAU / 12.0;
                        Vec2::new(a.cos() * 3.4, pos.y + a.sin() * 3.4)
                    })
                    .collect();
                slab(disc.part(MEDALLION_GREEN), -0.22, 0.22, &ring_green);
                let ring_gold: Vec<Vec2> = (0..12)
                    .map(|k| {
                        let a = k as f32 * TAU / 12.0;
                        Vec2::new(a.cos() * 3.75, pos.y + a.sin() * 3.75)
                    })
                    .collect();
                slab(disc.part(GILT), -0.14, 0.14, &ring_gold);
                m.extend_placed(disc, Vec2::new(pos.x, pos.z), yaw);
            }
        }
    }
}

fn add_courtyard_additions(m: &mut Model, y: i32, wall_c: [u8; 3], lod: Lod) {
    if y < 1453 {
        add_western_atrium(m, wall_c, lod);
    }
    add_baptistery(m, y, wall_c, lod);
    if (1204..1453).contains(&y) {
        add_latin_belfry(m, wall_c, lod);
    }
    add_buttresses(m, y, wall_c);
    if (1453..1481).contains(&y) {
        let wc = Vec2::new(-46.0, 32.0);
        lathe(m.part(WOOD), wc, &[(1.6, 20.0), (1.4, 38.0)], 8, 0.0);
        lathe(m.part(WOOD), wc, &[(2.3, 35.0), (2.3, 36.2)], 8, 0.0);
        lathe(m.part(LEAD), wc, &[(1.7, 38.0), (0.0, 44.0)], 8, 0.0);
        m.collide(Vec3::new(wc.x, 32.0, wc.y), Vec3::new(3.4, 24.0, 3.4));
    }
    if (1481..1935).contains(&y) {
        add_madrasa(m, wall_c, lod);
    }
    add_ottoman_courtyard_monuments(m, y, wall_c, lod);
}

fn add_western_atrium(m: &mut Model, wall_c: [u8; 3], lod: Lod) {
    let col_sides = if lod == Lod::Far { 6 } else { 8 };
    // Justinianic Western Atrium (537–1453): open central archway along z in [-4.5, +4.5]!
    box_solid(
        m,
        MARBLE_PALE,
        Vec3::new(-73.0, -FOOTING_M, -25.0),
        Vec3::new(-52.0, ATRIUM_FLOOR_Y, 25.0),
    );
    // Side porticos (north & south)
    for s in [-1.0_f32, 1.0] {
        let (za, zb) = if s < 0.0 {
            (-25.0, -21.0)
        } else {
            (21.0, 25.0)
        };
        box_solid(
            m,
            wall_c,
            Vec3::new(-73.0, ATRIUM_FLOOR_Y, za),
            Vec3::new(-52.0, 7.6, zb),
        );
        box_part(
            m,
            LEAD,
            Vec3::new(-73.2, 7.6, za),
            Vec3::new(-52.0, 8.6, zb),
        );
        if lod != Lod::Far {
            for i in 0..4 {
                let cx = -69.0 + i as f32 * 4.8;
                column(
                    m,
                    MARBLE_PALE,
                    Vec2::new(cx, s * 20.2),
                    ATRIUM_FLOOR_Y,
                    7.2,
                    0.42,
                    col_sides,
                );
            }
        }
    }
    // West portico with clear central entrance gap (z in [-4.5, +4.5])
    box_solid(
        m,
        wall_c,
        Vec3::new(-73.0, ATRIUM_FLOOR_Y, -25.0),
        Vec3::new(-69.0, 7.6, -4.5),
    );
    box_solid(
        m,
        wall_c,
        Vec3::new(-73.0, ATRIUM_FLOOR_Y, 4.5),
        Vec3::new(-69.0, 7.6, 25.0),
    );
    box_solid(
        m,
        wall_c,
        Vec3::new(-73.0, 7.6, -25.0),
        Vec3::new(-69.0, 8.6, 25.0),
    );
    box_part(
        m,
        LEAD,
        Vec3::new(-73.2, 8.6, -25.2),
        Vec3::new(-68.8, 9.4, 25.2),
    );
    // Central marble phiale fountain (offset slightly south so z=0 flight path is clear!)
    lathe(
        m.part(MARBLE_PALE),
        Vec2::new(-61.5, 9.0),
        &[(2.8, ATRIUM_FLOOR_Y), (2.8, 1.8)],
        8,
        0.0,
    );
    lathe(
        m.part(WATER),
        Vec2::new(-61.5, 9.0),
        &[(2.3, 1.8), (2.3, 1.9)],
        8,
        0.0,
    );
    m.collide(Vec3::new(-61.5, 1.2, 9.0), Vec3::new(5.2, 1.6, 5.2));
}

fn add_baptistery(m: &mut Model, y: i32, wall_c: [u8; 3], lod: Lod) {
    // Byzantine Baptistery (537+, converted to Tomb of Mustafa I & Ibrahim in 1639).
    let bap_c = Vec2::new(-29.0, 46.0);
    lathe(
        m.part(wall_c),
        bap_c,
        &[(7.2, -FOOTING_M), (7.2, 10.0)],
        8,
        0.0,
    );
    lathe(
        m.part(LEAD),
        bap_c,
        &[(7.4, 10.0), (5.5, 12.6), (2.6, 14.0), (0.0, 14.5)],
        if lod == Lod::Far { 8 } else { 12 },
        0.0,
    );
    m.collide(
        Vec3::new(bap_c.x, 7.0, bap_c.y),
        Vec3::new(13.0, 14.0, 13.0),
    );
    if y >= 1639 {
        finial_crescent(m, bap_c, 14.5, 0.55);
    }
}

fn add_latin_belfry(m: &mut Model, wall_c: [u8; 3], lod: Lod) {
    // Latin / Late-Byzantine Western Bell Tower (1204–1453) above the west narthex.
    box_solid(
        m,
        wall_c,
        Vec3::new(-49.8, 22.0, -3.2),
        Vec3::new(-43.2, 40.0, 3.2),
    );
    if lod != Lod::Far {
        for s in [-1.0_f32, 1.0] {
            box_glass(
                m,
                Vec3::new(-49.9, 34.0, s * 1.3 - 0.8),
                Vec3::new(-49.75, 38.2, s * 1.3 + 0.8),
            );
        }
    }
    lathe(
        m.part(LEAD),
        Vec2::new(-46.5, 0.0),
        &[(4.6, 40.0), (0.0, 44.0)],
        4,
        PI * 0.25,
    );
    m.collide(Vec3::new(-46.5, 42.0, 0.0), Vec3::new(6.6, 4.0, 6.6));
    finial_cross(m, Vec2::new(-46.5, 0.0), 44.0, 0.65);
}

fn add_buttresses(m: &mut Model, y: i32, wall_c: [u8; 3]) {
    // Andronikos II Palaiologos's great western flying buttresses (1317+; clear of z in [-4.5, +4.5]).
    if y >= 1317 {
        for bz in [-25.0_f32, -11.0, 11.0, 25.0] {
            box_solid(
                m,
                wall_c,
                Vec3::new(-59.0, -FOOTING_M, bz - 2.0),
                Vec3::new(-54.5, 11.5, bz + 2.0),
            );
            box_solid(
                m,
                wall_c,
                Vec3::new(-55.5, 8.0, bz - 1.8),
                Vec3::new(-51.5, 19.5, bz + 1.8),
            );
        }
    }
    // Mimar Sinan's south & east retaining buttresses (1577+).
    if y >= 1577 {
        for bx in [-26.0_f32, -9.0, 9.0, 26.0] {
            box_solid(
                m,
                wall_c,
                Vec3::new(bx - 2.6, -FOOTING_M, 36.5),
                Vec3::new(bx + 2.6, 17.5, 41.5),
            );
            box_solid(
                m,
                wall_c,
                Vec3::new(bx - 2.6, -FOOTING_M, -41.5),
                Vec3::new(bx + 2.6, 17.5, -36.5),
            );
        }
        for bz in [-20.0_f32, 20.0] {
            box_solid(
                m,
                wall_c,
                Vec3::new(36.0, -FOOTING_M, bz - 2.6),
                Vec3::new(42.5, 16.0, bz + 2.6),
            );
        }
    }
}

fn add_madrasa(m: &mut Model, wall_c: [u8; 3], lod: Lod) {
    // Ottoman Madrasa (1481–1935) along the north flank.
    box_solid(
        m,
        wall_c,
        Vec3::new(-22.0, -FOOTING_M, -59.0),
        Vec3::new(14.0, 6.5, -53.0),
    );
    box_solid(
        m,
        wall_c,
        Vec3::new(-22.0, -FOOTING_M, -53.0),
        Vec3::new(-16.0, 6.5, -45.0),
    );
    box_solid(
        m,
        wall_c,
        Vec3::new(8.0, -FOOTING_M, -53.0),
        Vec3::new(14.0, 6.5, -45.0),
    );
    if lod != Lod::Far {
        for i in 0..5 {
            let mx = -19.0 + i as f32 * 7.5;
            lathe(
                m.part(LEAD),
                Vec2::new(mx, -56.0),
                &[(2.4, 6.5), (1.6, 8.0), (0.0, 8.5)],
                8,
                0.0,
            );
        }
    }
}

fn add_ottoman_courtyard_monuments(m: &mut Model, y: i32, wall_c: [u8; 3], lod: Lod) {
    // Princes' Tomb (Şehzadeler Türbesi, 1600+).
    if y >= 1600 {
        let pt = Vec2::new(35.0, 55.0);
        box_solid(
            m,
            wall_c,
            Vec3::new(pt.x - 4.75, -FOOTING_M, pt.y - 4.75),
            Vec3::new(pt.x + 4.75, 9.0, pt.y + 4.75),
        );
        lathe(
            m.part(LEAD),
            pt,
            &[(4.6, 9.0), (3.4, 12.0), (0.0, 14.0)],
            if lod == Lod::Far { 6 } else { 12 },
            0.0,
        );
        finial_crescent(m, pt, 14.0, 0.45);
    }

    // Mahmud I's Ablution Fountain (Şadırvan, 1740+).
    if y >= 1740 {
        let sc = Vec2::new(-44.0, 57.0);
        lathe(
            m.part(MARBLE_PALE),
            sc,
            &[(3.8, -FOOTING_M), (3.8, 2.5)],
            8,
            0.0,
        );
        if lod != Lod::Far {
            for k in 0..8 {
                let a = k as f32 * TAU / 8.0;
                column(
                    m,
                    MARBLE_PALE,
                    sc + Vec2::from_angle(a) * 4.4,
                    FLOOR_Y,
                    5.5,
                    0.26,
                    6,
                );
            }
        }
        lathe(
            m.part(LEAD),
            sc,
            &[(5.8, 5.5), (4.6, 7.6), (2.2, 8.9), (0.0, 9.6)],
            if lod == Lod::Far { 8 } else { 12 },
            0.0,
        );
        m.collide(Vec3::new(sc.x, 4.5, sc.y), Vec3::new(9.5, 9.0, 9.5));
        finial_crescent(m, sc, 9.6, 0.4);
    }

    // Fossati Muvakkithane / Clock House (1847+).
    if y >= 1847 {
        let mc = Vec2::new(-59.5, 45.0);
        box_solid(
            m,
            wall_c,
            Vec3::new(mc.x - 4.2, -FOOTING_M, mc.y - 3.6),
            Vec3::new(mc.x + 4.2, 7.0, mc.y + 3.6),
        );
        lathe(
            m.part(LEAD),
            mc,
            &[(3.4, 7.0), (2.2, 8.6), (0.0, 9.4)],
            if lod == Lod::Far { 6 } else { 10 },
            0.0,
        );
    }

    // Excavated Theodosian Propylaeum Ruins (1935+).
    if y >= 1935 {
        box_solid(
            m,
            MARBLE_PALE,
            Vec3::new(-68.0, -FOOTING_M, -17.0),
            Vec3::new(-59.0, 1.4, 17.0),
        );
        if lod != Lod::Far {
            for (dx, dz, h) in [
                (-64.5_f32, -12.0, 2.8),
                (-63.0, -7.5, 2.2),
                (-65.0, 8.0, 3.1),
                (-62.5, 13.5, 2.5),
            ] {
                column(m, MARBLE_PALE, Vec2::new(dx, dz), 1.4, h, 0.68, 8);
            }
            box_solid(
                m,
                MARBLE_PALE,
                Vec3::new(-66.0, 1.4, -14.5),
                Vec3::new(-64.2, 2.3, -9.8),
            );
            box_solid(
                m,
                MARBLE_PALE,
                Vec3::new(-65.2, 1.4, 9.5),
                Vec3::new(-63.4, 2.3, 14.0),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Four Surveyed Masonry Minarets (always drawn at Full, Mid, and Far!)
// ---------------------------------------------------------------------------

struct MinaretSpec {
    pos: Vec2,
    from: i32,
    colour: [u8; 3],
    plinth_half: f32,
    plinth_h: f32,
    shaft_r: f32,
    balcony_y: f32,
    balcony_r: f32,
    eaves_y: f32,
    cone_top_y: f32,
    finial_scale: f32,
}

fn add_minarets(m: &mut Model, y: i32, lod: Lod) {
    let specs = [
        // SE Red-Brick Minaret (Mehmed II, by 1481)
        MinaretSpec {
            pos: MINARET_SE_POS,
            from: 1481,
            colour: BRICK,
            plinth_half: 2.9,
            plinth_h: 19.0,
            shaft_r: 1.65,
            balcony_y: 43.0,
            balcony_r: 2.6,
            eaves_y: 49.0,
            cone_top_y: 58.0,
            finial_scale: 0.62,
        },
        // NE Limestone Minaret (Bayezid II, c. 1500) — includes its şerefe balcony!
        MinaretSpec {
            pos: MINARET_NE_POS,
            from: 1500,
            colour: STONE,
            plinth_half: 3.1,
            plinth_h: 21.0,
            shaft_r: 1.80,
            balcony_y: 45.0,
            balcony_r: 2.8,
            eaves_y: 52.0,
            cone_top_y: 62.0,
            finial_scale: 0.65,
        },
        // NW Limestone Minaret (Mimar Sinan, 1577)
        MinaretSpec {
            pos: MINARET_NW_POS,
            from: 1577,
            colour: STONE,
            plinth_half: 3.6,
            plinth_h: 24.0,
            shaft_r: 2.05,
            balcony_y: 48.0,
            balcony_r: 3.2,
            eaves_y: 55.0,
            cone_top_y: 65.0,
            finial_scale: 0.72,
        },
        // SW Limestone Minaret (Mimar Sinan, 1577)
        MinaretSpec {
            pos: MINARET_SW_POS,
            from: 1577,
            colour: STONE,
            plinth_half: 3.6,
            plinth_h: 24.0,
            shaft_r: 2.05,
            balcony_y: 48.0,
            balcony_r: 3.2,
            eaves_y: 55.0,
            cone_top_y: 65.0,
            finial_scale: 0.72,
        },
    ];
    let sides = match lod {
        Lod::Full => 12,
        Lod::Mid => 10,
        Lod::Far => 8,
    };
    for s in specs {
        if y < s.from {
            continue;
        }
        if lod == Lod::Far {
            lathe(
                m.part(s.colour),
                s.pos,
                &[(s.shaft_r * 1.15, -FOOTING_M), (s.shaft_r, s.eaves_y)],
                sides,
                0.0,
            );
            lathe(
                m.part(LEAD),
                s.pos,
                &[(s.shaft_r * 1.1, s.eaves_y), (0.0, s.cone_top_y)],
                sides,
                0.0,
            );
        } else {
            // Square plinth base
            box_solid(
                m,
                STONE,
                Vec3::new(s.pos.x - s.plinth_half, -FOOTING_M, s.pos.y - s.plinth_half),
                Vec3::new(s.pos.x + s.plinth_half, s.plinth_h, s.pos.y + s.plinth_half),
            );
            // Tapered shaft
            lathe(
                m.part(s.colour),
                s.pos,
                &[
                    (s.shaft_r * 1.08, s.plinth_h),
                    (s.shaft_r * 0.94, s.eaves_y),
                ],
                sides,
                0.0,
            );
            // Projecting şerefe balcony
            lathe(
                m.part(s.colour),
                s.pos,
                &[
                    (s.shaft_r, s.balcony_y - 1.2),
                    (s.balcony_r, s.balcony_y),
                    (s.balcony_r, s.balcony_y + 1.8),
                    (s.shaft_r, s.balcony_y + 1.9),
                ],
                sides,
                0.0,
            );
            // Conical lead roof
            lathe(
                m.part(LEAD),
                s.pos,
                &[(s.shaft_r * 1.02, s.eaves_y), (0.0, s.cone_top_y)],
                sides,
                0.0,
            );
            finial_crescent(m, s.pos, s.cone_top_y, s.finial_scale);
        }
        m.collide(
            Vec3::new(s.pos.x, s.cone_top_y * 0.5, s.pos.y),
            Vec3::new(s.shaft_r * 2.2, s.cone_top_y, s.shaft_r * 2.2),
        );
    }
}

// ---------------------------------------------------------------------------
// Three Surveyed Ottoman Imperial Tombs (loaded from hagia-sophia.json)
// ---------------------------------------------------------------------------

fn add_imperial_tombs(m: &mut Model, year: CalendarYear, lod: Lod) {
    let Some(site) = domes::Site::named("hagia-sophia") else {
        return;
    };
    let walls = site
        .walls
        .iter()
        .rev()
        .find(|w| w.from <= year)
        .unwrap_or(&site.walls[0])
        .rgb;
    for p in site.parts.iter().filter(|p| p.stands(year)) {
        domes::part(m, p, walls, lod);
        if p.roof == domes::Roof::Dome {
            let outline = p.outline();
            let c = outline.iter().copied().sum::<Vec2>() / outline.len() as f32;
            finial_crescent(m, c, p.top_m, 0.45);
        }
    }
}
