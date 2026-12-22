//! Sultan Ahmed Mosque ("Blue Mosque", rank 96): foundation stage (1609) and complete hollow,
//! enterable sanctuary (1617–present) with four elephant-foot piers, blue Iznik tilework,
//! cascading half-domes, corner cupolas, mihrab, minbar, chandelier ring, arcaded courtyard with
//! şadırvan fountain, and six surveyed minarets.
//!
//! Model space matches [`super::models`]: `+x` along the courtyard-to-qibla axis (courtyard at
//! `-x`, prayer hall centered at `P = (34, 0)`), `+z` across, `+y` up from the graded pad.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::castles::{Colour, block, segment};
use super::doors::OAK;
use super::historic_sanctuaries::sides;
use super::models::{Lod, Model};
use super::parts::{hollow_dome, lathe, shell_collide, shell_seg};
use crate::prelude::*;

/// Prayer-hall center in model space (`footprint.rect = [127, 83]`).
const P: Vec2 = Vec2::new(34.0, 0.0);
/// Floor top clearance above `GROUND_TOP_M` (0.55 m) so pad clearing tests stay happy.
const FLOOR_Y: f32 = 0.65;
const FOOTING_M: f32 = 1.0;

/// Six surveyed minaret positions (east/south metres around the mosque center).
const MINARETS: [(f32, f32); 6] = [
    (7.5, -30.7),
    (60.8, -31.0),
    (61.2, 30.65),
    (6.5, 29.6),
    (-50.2, 29.4),
    (-49.3, -33.4),
];

/// Strictly unique sRGB palette (no two parts share an RGB triple, including glass).
const STONE_EXT: Colour = [224, 215, 184];
const MARBLE_WHITE: Colour = [232, 228, 214];
const COURT_FLOOR: Colour = [215, 208, 191];
const LEAD: Colour = [104, 119, 130];
const GILT: Colour = [218, 174, 64];
const IZNIK_BLUE: Colour = [56, 112, 168];
const IZNIK_TURQ: Colour = [72, 148, 162];
const PLASTER_CREAM: Colour = [228, 216, 192];
const PIER_FLUTED: Colour = [206, 196, 176];
const CARPET_RED: Colour = [148, 42, 46];
const WOOD_DARK: Colour = [106, 74, 46];
const CHANDELIER_BRASS: Colour = [178, 142, 62];
/// Used exclusively with [`Model::glass_part`].
const WINDOW_GLASS: Colour = [64, 96, 128];

/// Build the Blue Mosque for `phase` (`"foundation"` or `"complete"`) at `lod`.
pub(super) fn build(m: &mut Model, phase: &str, lod: Lod) {
    if phase != "complete" {
        add_foundation(m);
        add_minarets(m, false, lod);
        return;
    }
    if lod == Lod::Far {
        add_far_massing(m, lod);
        add_courtyard(m, lod);
        add_minarets(m, true, lod);
        return;
    }
    add_floor_and_carpet(m);
    add_perimeter_walls(m, lod);
    add_elephant_piers_and_arches(m, lod);
    add_main_dome(m, lod);
    add_cascading_half_domes(m, lod);
    add_interior_fittings(m, lod);
    // The low rings of lamps, and one up in the dome.
    let (lo, hi) = (Vec3::new(10.5, 0.0, -26.5), Vec3::new(57.5, 23.0, 26.5));
    for (dx, dz) in [(-15.0, -15.0), (-15.0, 15.0), (15.0, -15.0), (15.0, 15.0)] {
        m.light(Vec3::new(P.x + dx, 9.0, P.y + dz), 16.0, [lo, hi]);
    }
    let dome = Vec3::new(23.0, 0.0, 23.0);
    let c = Vec3::new(P.x, 0.0, P.y);
    let room = [c - dome.with_y(-14.0), c + dome.with_y(43.0)];
    m.light(c + Vec3::Y * 22.0, 20.0, room);
    add_courtyard(m, lod);
    add_minarets(m, true, lod);
}

fn box_part(m: &mut Model, colour: Colour, lo: Vec3, hi: Vec3) {
    m.part(colour)
        .cuboid((lo + hi) * 0.5, hi - lo, Quat::IDENTITY);
}

fn box_glass(m: &mut Model, lo: Vec3, hi: Vec3) {
    m.glass_part(WINDOW_GLASS)
        .cuboid((lo + hi) * 0.5, hi - lo, Quat::IDENTITY);
}

fn box_solid(m: &mut Model, colour: Colour, lo: Vec3, hi: Vec3) {
    box_part(m, colour, lo, hi);
    m.collide((lo + hi) * 0.5, hi - lo);
}

fn gilt_alem(m: &mut Model, c: Vec2, base_y: f32, scale: f32) {
    lathe(
        m.part(GILT),
        c,
        &[
            (0.16 * scale, base_y),
            (0.36 * scale, base_y + 0.5 * scale),
            (0.12 * scale, base_y + 1.0 * scale),
            (0.24 * scale, base_y + 1.45 * scale),
            (0.08 * scale, base_y + 2.5 * scale),
        ],
        8,
        0.0,
    );
}

/// 1609 foundation campaign: raised floor, low hollow walls with west portal, rising piers,
/// timber scaffolding, and six minaret bases.
fn add_foundation(m: &mut Model) {
    box_solid(
        m,
        STONE_EXT,
        Vec3::new(8.5, -FOOTING_M, -28.5),
        Vec3::new(59.5, FLOOR_Y, 28.5),
    );
    // Rising hollow perimeter walls leaving the west entrance gap z in [-4, 4].
    box_solid(
        m,
        STONE_EXT,
        Vec3::new(8.5, FLOOR_Y, -28.5),
        Vec3::new(10.5, 5.0, -4.0),
    );
    box_solid(
        m,
        STONE_EXT,
        Vec3::new(8.5, FLOOR_Y, 4.0),
        Vec3::new(10.5, 5.0, 28.5),
    );
    box_solid(
        m,
        STONE_EXT,
        Vec3::new(57.5, FLOOR_Y, -28.5),
        Vec3::new(59.5, 5.0, 28.5),
    );
    for (z0, z1) in [(-28.5_f32, -26.5), (26.5, 28.5)] {
        box_solid(
            m,
            STONE_EXT,
            Vec3::new(10.5, FLOOR_Y, z0),
            Vec3::new(57.5, 5.0, z1),
        );
    }
    // Four rising elephant-foot pier bases and timber scaffolding.
    for sx in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            let c = P + Vec2::new(sx * 10.5, sz * 10.5);
            lathe(
                m.part(PIER_FLUTED),
                c,
                &[(2.5, FLOOR_Y), (2.5, 6.5)],
                12,
                0.0,
            );
            m.collide(Vec3::new(c.x, 3.575, c.y), Vec3::new(5.0, 5.85, 5.0));
            box_part(
                m,
                WOOD_DARK,
                Vec3::new(c.x - 3.2, FLOOR_Y, c.y - 3.2),
                Vec3::new(c.x - 2.9, 7.5, c.y - 2.9),
            );
            box_part(
                m,
                WOOD_DARK,
                Vec3::new(c.x + 2.9, FLOOR_Y, c.y + 2.9),
                Vec3::new(c.x + 3.2, 7.5, c.y + 3.2),
            );
            box_part(
                m,
                WOOD_DARK,
                Vec3::new(c.x - 3.2, 5.0, c.y - 3.2),
                Vec3::new(c.x + 3.2, 5.25, c.y - 2.9),
            );
        }
    }
}

/// Simplified closed massing for `Lod::Far` keeping the cascading dome silhouette.
fn add_far_massing(m: &mut Model, lod: Lod) {
    let n = sides(lod);
    let far_dome = |m: &mut Model, p: Vec2, base: f32, r: f32, h: f32| {
        let prof: Vec<_> = (0..=6)
            .map(|i| {
                let a = FRAC_PI_2 * i as f32 / 6.0;
                (r * a.cos().max(0.0), base + h * a.sin())
            })
            .collect();
        lathe(m.part(LEAD), p, &prof, n, 0.0);
        m.collide(
            Vec3::new(p.x, base + h * 0.5, p.y),
            Vec3::new(r * 1.7, h, r * 1.7),
        );
    };
    block(m, STONE_EXT, P, 0.0, 14.0, Vec2::new(51.0, 57.0));
    block(m, MARBLE_WHITE, P, 14.0, 22.8, Vec2::splat(27.0));
    lathe(
        m.part(STONE_EXT),
        P,
        &[(12.8, 22.8), (12.6, 30.2), (12.4, 31.0)],
        n,
        0.0,
    );
    m.collide(Vec3::new(P.x, 26.9, P.y), Vec3::new(22.0, 8.2, 22.0));
    far_dome(m, P, 31.0, 12.4, 12.0);
    gilt_alem(m, P, 43.0, 1.0);
    for axis in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let q = P + axis * 12.0;
        lathe(m.part(STONE_EXT), q, &[(10.5, 14.0), (10.5, 22.8)], n, 0.0);
        m.collide(Vec3::new(q.x, 18.4, q.y), Vec3::new(18.0, 8.8, 18.0));
        far_dome(m, q, 22.8, 10.5, 9.0);
    }
    for sx in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            let t = P + Vec2::new(sx * 16.5, sz * 16.5);
            far_dome(m, t, 14.0, 6.5, 6.1);
        }
    }
}

fn add_floor_and_carpet(m: &mut Model) {
    box_solid(
        m,
        STONE_EXT,
        Vec3::new(8.5, -FOOTING_M, -28.5),
        Vec3::new(59.5, FLOOR_Y, 28.5),
    );
    // Crimson carpet laid inside the prayer hall above the marble floor.
    box_part(
        m,
        CARPET_RED,
        Vec3::new(10.6, FLOOR_Y, -26.4),
        Vec3::new(57.4, FLOOR_Y + 0.07, 26.4),
    );
}

fn add_perimeter_walls(m: &mut Model, lod: Lod) {
    let wall_h = 14.0_f32;
    m.hang_doors(OAK, false, &[[-4.0, 4.0, 8.5]], [9.1, 1.0], FLOOR_Y);
    for s in [-1.0_f32, 1.0] {
        m.hang_doors(OAK, true, &[[30.5, 37.5, 7.5]], [s * 27.9, -s], FLOOR_Y);
    }
    for door in m.doors.clone() {
        m.light_doorway(&door);
    }
    // West courtyard wall (x = 8.5..10.5) with open central portal z in [-4.0, 4.0], y in [0.65, 8.5].
    box_solid(
        m,
        STONE_EXT,
        Vec3::new(8.5, FLOOR_Y, -28.5),
        Vec3::new(10.5, wall_h, -4.0),
    );
    box_solid(
        m,
        STONE_EXT,
        Vec3::new(8.5, FLOOR_Y, 4.0),
        Vec3::new(10.5, wall_h, 28.5),
    );
    box_solid(
        m,
        STONE_EXT,
        Vec3::new(8.5, 8.5, -4.0),
        Vec3::new(10.5, wall_h, 4.0),
    );
    // East qibla wall (x = 57.5..59.5), solid.
    box_solid(
        m,
        STONE_EXT,
        Vec3::new(57.5, FLOOR_Y, -28.5),
        Vec3::new(59.5, wall_h, 28.5),
    );
    // North & South walls (z = ±26.5..±28.5) with open portals x in [30.5, 37.5], y in [0.65, 7.5].
    for s in [-1.0_f32, 1.0] {
        let (z0, z1) = if s < 0.0 {
            (-28.5_f32, -26.5)
        } else {
            (26.5, 28.5)
        };
        box_solid(
            m,
            STONE_EXT,
            Vec3::new(10.5, FLOOR_Y, z0),
            Vec3::new(30.5, wall_h, z1),
        );
        box_solid(
            m,
            STONE_EXT,
            Vec3::new(37.5, FLOOR_Y, z0),
            Vec3::new(57.5, wall_h, z1),
        );
        box_solid(
            m,
            STONE_EXT,
            Vec3::new(30.5, 7.5, z0),
            Vec3::new(37.5, wall_h, z1),
        );
    }
    add_iznik_tiles_and_windows(m, lod);
}

fn add_iznik_tiles_and_windows(m: &mut Model, lod: Lod) {
    // Blue Iznik tiled dado (y = 0.65..6.8) and turquoise gallery band (y = 6.8..11.2) on interior faces.
    let dado_hi = 6.8_f32;
    let band_hi = 11.2_f32;
    for (z_in, sign) in [(-26.42_f32, 1.0_f32), (26.42, -1.0)] {
        let (za, zb) = (z_in.min(z_in + sign * 0.14), z_in.max(z_in + sign * 0.14));
        for (x0, x1) in [(10.6_f32, 30.4), (37.6, 57.4)] {
            box_part(
                m,
                IZNIK_BLUE,
                Vec3::new(x0, FLOOR_Y, za),
                Vec3::new(x1, dado_hi, zb),
            );
            box_part(
                m,
                IZNIK_TURQ,
                Vec3::new(x0, dado_hi, za),
                Vec3::new(x1, band_hi, zb),
            );
        }
        box_part(
            m,
            IZNIK_TURQ,
            Vec3::new(30.4, 7.6, za),
            Vec3::new(37.6, band_hi, zb),
        );
    }
    // East qibla interior tiling.
    box_part(
        m,
        IZNIK_BLUE,
        Vec3::new(57.34, FLOOR_Y, -26.4),
        Vec3::new(57.48, dado_hi, 26.4),
    );
    box_part(
        m,
        IZNIK_TURQ,
        Vec3::new(57.34, dado_hi, -26.4),
        Vec3::new(57.48, band_hi, 26.4),
    );
    // West interior tiling flanking the main portal.
    for (z0, z1) in [(-26.4_f32, -4.1), (4.1, 26.4)] {
        box_part(
            m,
            IZNIK_BLUE,
            Vec3::new(10.52, FLOOR_Y, z0),
            Vec3::new(10.66, dado_hi, z1),
        );
        box_part(
            m,
            IZNIK_TURQ,
            Vec3::new(10.52, dado_hi, z0),
            Vec3::new(10.66, band_hi, z1),
        );
    }
    // Perimeter arched window glazing (visual only, no colliders).
    let step = if lod == Lod::Full { 1 } else { 2 };
    for n in (-5..=5).step_by(step) {
        let wx = P.x + n as f32 * 4.2;
        if (wx - P.x).abs() < 4.5 {
            continue;
        }
        for s in [-1.0_f32, 1.0] {
            let z_out = s * 28.56;
            let z_in = s * 26.32;
            for zf in [z_out, z_in] {
                box_glass(
                    m,
                    Vec3::new(wx - 0.9, 3.8, zf - 0.06),
                    Vec3::new(wx + 0.9, 8.2, zf + 0.06),
                );
                box_glass(
                    m,
                    Vec3::new(wx - 0.65, 10.0, zf - 0.06),
                    Vec3::new(wx + 0.65, 12.6, zf + 0.06),
                );
            }
        }
    }
    for n in (-5..=5).step_by(step) {
        let wz = n as f32 * 4.2;
        if wz.abs() < 4.8 {
            continue;
        }
        for xf in [59.56_f32, 57.28] {
            box_glass(
                m,
                Vec3::new(xf - 0.06, 3.8, wz - 0.9),
                Vec3::new(xf + 0.06, 8.2, wz + 0.9),
            );
            box_glass(
                m,
                Vec3::new(xf - 0.06, 10.0, wz - 0.65),
                Vec3::new(xf + 0.06, 12.6, wz + 0.65),
            );
        }
    }
}

fn add_elephant_piers_and_arches(m: &mut Model, lod: Lod) {
    let pier_sides = if lod == Lod::Full { 12 } else { 8 };
    for sx in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            let c = P + Vec2::new(sx * 10.5, sz * 10.5);
            // Marble plinth.
            lathe(
                m.part(MARBLE_WHITE),
                c,
                &[(2.75, FLOOR_Y), (2.75, 1.8)],
                pier_sides,
                0.0,
            );
            // Fluted cylindrical elephant-foot pier shaft.
            lathe(
                m.part(PIER_FLUTED),
                c,
                &[(2.5, 1.8), (2.5, 22.0)],
                pier_sides,
                0.0,
            );
            // Decorative Iznik band around upper shaft.
            lathe(
                m.part(IZNIK_BLUE),
                c,
                &[(2.58, 13.8), (2.58, 15.0)],
                pier_sides,
                0.0,
            );
            m.collide(Vec3::new(c.x, 11.325, c.y), Vec3::new(5.0, 21.35, 5.0));
            // Exterior weight turret rising above the crossing corner.
            lathe(
                m.part(STONE_EXT),
                c,
                &[(2.65, 22.0), (2.65, 29.2)],
                pier_sides,
                0.0,
            );
            lathe(
                m.part(LEAD),
                c,
                &[(2.8, 29.2), (0.15, 31.8)],
                pier_sides,
                0.0,
            );
            m.collide(Vec3::new(c.x, 26.0, c.y), Vec3::new(5.3, 8.0, 5.3));
        }
    }
    // Hollow upper pendentive square (y = 20.0..23.5) leaving central 16x16 m shaft completely open.
    for s in [-1.0_f32, 1.0] {
        box_solid(
            m,
            STONE_EXT,
            Vec3::new(P.x - 13.0, 20.0, s * 10.5 - 2.0),
            Vec3::new(P.x + 13.0, 23.5, s * 10.5 + 2.0),
        );
        box_solid(
            m,
            STONE_EXT,
            Vec3::new(P.x + s * 10.5 - 2.0, 20.0, -8.5),
            Vec3::new(P.x + s * 10.5 + 2.0, 23.5, 8.5),
        );
    }
}

fn add_main_dome(m: &mut Model, lod: Lod) {
    let drum_segs = if lod == Lod::Full { 28 } else { 16 };
    let (r_in, r_out) = (11.4_f32, 12.8_f32);
    for i in 0..drum_segs {
        let a = i as f32 * TAU / drum_segs as f32;
        let b = (i + 1) as f32 * TAU / drum_segs as f32;
        let pier_b = if lod == Lod::Full {
            a + (b - a) * 0.56
        } else {
            b
        };
        shell_seg(
            m,
            P,
            [a, pier_b],
            (r_in, r_out, 23.0),
            (r_in, r_out, 31.0),
            STONE_EXT,
            PLASTER_CREAM,
            STONE_EXT,
            lod == Lod::Full,
            lod == Lod::Full,
            true,
            true,
        );
        if lod == Lod::Full {
            shell_seg(
                m,
                P,
                [pier_b, b],
                (r_in, r_out, 23.0),
                (r_in, r_out, 25.0),
                STONE_EXT,
                IZNIK_BLUE,
                STONE_EXT,
                false,
                false,
                true,
                true,
            );
            shell_seg(
                m,
                P,
                [pier_b, b],
                (r_in, r_out, 29.2),
                (r_in, r_out, 31.0),
                STONE_EXT,
                PLASTER_CREAM,
                STONE_EXT,
                false,
                false,
                true,
                true,
            );
            let wt = 0.5 * (pier_b + b);
            let wp = P + Vec2::from_angle(wt) * 12.1;
            let mut win = Model::default();
            win.glass_part(WINDOW_GLASS).cuboid(
                Vec3::ZERO,
                Vec3::new(0.24, 4.2, 1.0),
                Quat::IDENTITY,
            );
            m.extend_placed(win, wp, wt);
        }
    }
    for i in 0..16 {
        let a = i as f32 * TAU / 16.0;
        let b = (i + 1) as f32 * TAU / 16.0;
        shell_collide(m, P, [a, b], (r_in, r_out, 23.0), (r_in, r_out, 31.0));
    }
    let dome_segs = if lod == Lod::Full { 24 } else { 16 };
    let dome_rings = if lod == Lod::Full { 5 } else { 4 };
    hollow_dome(
        m,
        P,
        0.0,
        TAU,
        11.2,
        12.4,
        31.0,
        12.0,
        dome_segs,
        dome_rings,
        LEAD,
        PLASTER_CREAM,
        STONE_EXT,
        16,
    );
    gilt_alem(m, P, 43.0, 1.0);
}

fn add_cascading_half_domes(m: &mut Model, lod: Lod) {
    let semi_segs = if lod == Lod::Full { 12 } else { 8 };
    let semi_rings = if lod == Lod::Full { 3 } else { 2 };
    let axes = [
        (Vec2::X, -FRAC_PI_2),
        (Vec2::NEG_X, FRAC_PI_2),
        (Vec2::Y, 0.0),
        (Vec2::NEG_Y, PI),
    ];
    for (axis, start) in axes {
        let q = P + axis * 12.0;
        for i in 0..semi_segs {
            let a = start + i as f32 * PI / semi_segs as f32;
            let b = a + PI / semi_segs as f32;
            shell_seg(
                m,
                q,
                [a, b],
                (9.3, 10.5, 14.0),
                (9.3, 10.5, 22.8),
                STONE_EXT,
                PLASTER_CREAM,
                STONE_EXT,
                i == 0,
                i + 1 == semi_segs,
                true,
                true,
            );
        }
        for i in 0..4 {
            let a = start + i as f32 * PI / 4.0;
            let b = a + PI / 4.0;
            shell_collide(m, q, [a, b], (9.3, 10.5, 14.0), (9.3, 10.5, 22.8));
        }
        hollow_dome(
            m, q, start, PI, 9.3, 10.5, 22.8, 9.0, semi_segs, semi_rings, LEAD, IZNIK_BLUE,
            STONE_EXT, 6,
        );
    }
    // Four corner flat roof decks + hollow corner cupolas enclosing the square prayer hall.
    let cup_segs = if lod == Lod::Full { 10 } else { 8 };
    for sx in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            let (xa, xb) = if sx < 0.0 {
                (8.5_f32, 23.5)
            } else {
                (44.5, 59.5)
            };
            let (za, zb) = if sz < 0.0 {
                (-28.5_f32, -13.5)
            } else {
                (13.5, 28.5)
            };
            // Corner roof framing slab with central open square for the cupola.
            let c = Vec2::new(0.5 * (xa + xb), 0.5 * (za + zb));
            box_part(
                m,
                LEAD,
                Vec3::new(xa, 14.0, za),
                Vec3::new(xb, 14.4, c.y - 5.4),
            );
            box_part(
                m,
                LEAD,
                Vec3::new(xa, 14.0, c.y + 5.4),
                Vec3::new(xb, 14.4, zb),
            );
            box_part(
                m,
                LEAD,
                Vec3::new(xa, 14.0, c.y - 5.4),
                Vec3::new(c.x - 5.4, 14.4, c.y + 5.4),
            );
            box_part(
                m,
                LEAD,
                Vec3::new(c.x + 5.4, 14.0, c.y - 5.4),
                Vec3::new(xb, 14.4, c.y + 5.4),
            );
            m.collide(
                Vec3::new(c.x, 14.2, c.y - 6.4),
                Vec3::new(xb - xa, 0.4, 2.0),
            );
            let t = P + Vec2::new(sx * 16.5, sz * 16.5);
            hollow_dome(
                m,
                t,
                0.0,
                TAU,
                5.4,
                6.5,
                14.0,
                6.1,
                cup_segs,
                2,
                LEAD,
                PLASTER_CREAM,
                STONE_EXT,
                4,
            );
        }
    }
    // Bridge flat lead roofs between the corner cupolas and the half-domes.
    for (lo, hi) in [
        (Vec3::new(10.5, 13.6, -13.5), Vec3::new(22.0, 14.2, -8.5)),
        (Vec3::new(10.5, 13.6, 8.5), Vec3::new(22.0, 14.2, 13.5)),
        (Vec3::new(46.0, 13.6, -13.5), Vec3::new(57.5, 14.2, -8.5)),
        (Vec3::new(46.0, 13.6, 8.5), Vec3::new(57.5, 14.2, 13.5)),
    ] {
        box_part(m, LEAD, lo, hi);
    }
    for (lo, hi) in [
        (Vec3::new(21.5, 13.6, -26.5), Vec3::new(24.0, 14.2, -13.5)),
        (Vec3::new(44.0, 13.6, -26.5), Vec3::new(46.5, 14.2, -13.5)),
        (Vec3::new(21.5, 13.6, 13.5), Vec3::new(24.0, 14.2, 26.5)),
        (Vec3::new(44.0, 13.6, 13.5), Vec3::new(46.5, 14.2, 26.5)),
    ] {
        box_part(m, LEAD, lo, hi);
    }
}

fn add_interior_fittings(m: &mut Model, lod: Lod) {
    // Marble mihrab centered on the east qibla wall.
    box_solid(
        m,
        MARBLE_WHITE,
        Vec3::new(56.4, FLOOR_Y, -2.6),
        Vec3::new(57.5, 8.5, 2.6),
    );
    box_part(
        m,
        GILT,
        Vec3::new(56.3, FLOOR_Y + 0.2, -2.3),
        Vec3::new(56.42, 8.0, 2.3),
    );
    box_part(
        m,
        IZNIK_TURQ,
        Vec3::new(56.24, FLOOR_Y + 0.2, -1.2),
        Vec3::new(56.32, 5.6, 1.2),
    );
    // Marble minbar (pulpit) right of the mihrab.
    box_solid(
        m,
        MARBLE_WHITE,
        Vec3::new(53.5, FLOOR_Y, 5.5),
        Vec3::new(56.5, 5.0, 8.0),
    );
    lathe(
        m.part(GILT),
        Vec2::new(55.5, 6.75),
        &[(0.95, 5.0), (0.95, 7.0), (0.05, 9.0)],
        8,
        0.0,
    );
    // Low-hung circular brass chandelier ring (visual only so center flight stays clear).
    let segs = if lod == Lod::Full { 24 } else { 14 };
    shell_seg(
        m,
        P,
        [0.0, TAU],
        (8.2, 8.6, 7.6),
        (8.2, 8.6, 7.95),
        CHANDELIER_BRASS,
        CHANDELIER_BRASS,
        CHANDELIER_BRASS,
        false,
        false,
        true,
        true,
    );
    if lod == Lod::Full {
        for i in 0..segs {
            let a = i as f32 * TAU / segs as f32;
            let q = P + Vec2::from_angle(a) * 8.4;
            box_part(
                m,
                CHANDELIER_BRASS,
                Vec3::new(q.x - 0.12, 7.2, q.y - 0.12),
                Vec3::new(q.x + 0.12, 7.6, q.y + 0.12),
            );
        }
    }
}

/// Open colonnade with a roof and a clear walk below.
fn colonnade(m: &mut Model, a: Vec2, b: Vec2, height: f32, bays: usize, lod: Lod) {
    segment(m, STONE_EXT, a, b, height - 0.8, height, 4.0);
    for i in 0..=bays {
        let p = a.lerp(b, i as f32 / bays as f32);
        lathe(
            m.part(MARBLE_WHITE),
            p,
            &[
                (0.7, 0.0),
                (0.55, 0.8),
                (0.5, height - 1.2),
                (0.8, height - 0.8),
            ],
            8,
            0.0,
        );
        m.collide(
            Vec3::new(p.x, (height - 0.8) * 0.5, p.y),
            Vec3::new(1.2, height - 0.8, 1.2),
        );
        if lod != Lod::Far && i < bays {
            let dp = a.lerp(b, (i as f32 + 0.5) / bays as f32);
            let prof: Vec<_> = (0..=5)
                .map(|k| {
                    let ang = FRAC_PI_2 * k as f32 / 5.0;
                    (2.0 * ang.cos().max(0.0), height + 1.7 * ang.sin())
                })
                .collect();
            lathe(m.part(LEAD), dp, &prof, 8, 0.0);
        }
    }
}

fn add_courtyard(m: &mut Model, lod: Lod) {
    // Raised marble court west of the prayer hall (clear of pad surface check at y = 0.72).
    block(
        m,
        COURT_FLOOR,
        Vec2::new(-20.0, 0.0),
        0.0,
        0.72,
        Vec2::new(59.0, 56.0),
    );
    for z in [-27.0_f32, 27.0] {
        colonnade(m, Vec2::new(-48.0, z), Vec2::new(7.0, z), 7.0, 9, lod);
    }
    // West colonnade split to leave a clear 8 m central gateway z in [-4, 4].
    colonnade(
        m,
        Vec2::new(-48.0, -27.0),
        Vec2::new(-48.0, -4.5),
        7.0,
        4,
        lod,
    );
    colonnade(
        m,
        Vec2::new(-48.0, 4.5),
        Vec2::new(-48.0, 27.0),
        7.0,
        4,
        lod,
    );
    segment(
        m,
        STONE_EXT,
        Vec2::new(-48.0, -4.5),
        Vec2::new(-48.0, 4.5),
        6.2,
        7.2,
        4.0,
    );
    // Hexagonal şadırvan ablution fountain.
    let f = Vec2::new(-21.0, 0.0);
    lathe(
        m.part(MARBLE_WHITE),
        f,
        &[(3.0, 0.0), (2.8, 1.3), (2.4, 1.5)],
        6,
        0.0,
    );
    m.collide(Vec3::new(f.x, 0.75, f.y), Vec3::new(5.6, 1.5, 5.6));
    for k in 0..6 {
        let a = k as f32 * TAU / 6.0;
        let q = f + 2.5 * Vec2::from_angle(a);
        lathe(m.part(STONE_EXT), q, &[(0.2, 1.3), (0.2, 4.0)], 6, 0.0);
    }
    let cap: Vec<_> = (0..=5)
        .map(|k| {
            let ang = FRAC_PI_2 * k as f32 / 5.0;
            (3.4 * ang.cos().max(0.0), 4.0 + 2.1 * ang.sin())
        })
        .collect();
    lathe(m.part(LEAD), f, &cap, 10, 0.0);
    m.collide(Vec3::new(f.x, 4.9, f.y), Vec3::new(5.6, 2.2, 5.6));
}

fn add_minarets(m: &mut Model, built: bool, lod: Lod) {
    let shaft_sides = (sides(lod) / 2).max(6);
    for (x, z) in MINARETS {
        let q = Vec2::new(x, z);
        if !built {
            lathe(m.part(STONE_EXT), q, &[(2.2, 0.0), (1.7, 5.0)], 8, 0.0);
            m.collide(Vec3::new(q.x, 2.5, q.y), Vec3::new(3.8, 5.0, 3.8));
            continue;
        }
        let count = if x < 0.0 { 2 } else { 3 };
        let h = if count == 2 { 59.0 } else { 66.0 };
        lathe(
            m.part(STONE_EXT),
            q,
            &[(2.1, 0.0), (2.0, 8.0), (1.42, 12.0), (1.0, h - 9.0)],
            shaft_sides,
            0.0,
        );
        for k in 0..count {
            let y = 21.0 + k as f32 * 12.0;
            lathe(
                m.part(MARBLE_WHITE),
                q,
                &[
                    (1.3, y - 1.0),
                    (2.05, y),
                    (2.05, y + 0.65),
                    (1.25, y + 0.95),
                ],
                12,
                0.0,
            );
        }
        lathe(m.part(LEAD), q, &[(1.45, h - 9.0), (0.16, h)], 12, 0.0);
        m.collide(Vec3::new(q.x, h * 0.5, q.y), Vec3::new(2.8, h, 2.8));
        gilt_alem(m, q, h, 0.45);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Collider;

    fn collider_hits(colliders: &[Collider], p: Vec3, radius: f32) -> bool {
        colliders.iter().any(|c| {
            let d = p - c.centre;
            let (sin, cos) = (-c.yaw).sin_cos();
            let u = Vec2::new(cos, sin);
            let v = Vec2::new(-sin, cos);
            let d2 = Vec2::new(d.x, d.z);
            let dx = (d2.dot(u).abs() - c.half.x).max(0.0);
            let dy = (d.y.abs() - c.half.y).max(0.0);
            let dz = (d2.dot(v).abs() - c.half.z).max(0.0);
            dx * dx + dy * dy + dz * dz < radius * radius
        })
    }

    fn volume(m: &Model) -> f32 {
        m.triangles().map(|[a, b, c]| a.dot(b.cross(c)) / 6.0).sum()
    }

    fn top_near(m: &Model, x: f32, z: f32, r: f32) -> f32 {
        m.triangles()
            .flatten()
            .filter(|p| Vec2::new(p.x - x, p.z - z).length() < r)
            .map(|p| p.y)
            .fold(f32::MIN, f32::max)
    }

    fn build_stage(phase: &str, lod: Lod) -> Model {
        let mut m = Model::default();
        build(&mut m, phase, lod);
        m.batch_flat_parts();
        m
    }

    #[test]
    fn every_stage_and_lod_fits_footprint_with_positive_volume_and_unique_colours() {
        for phase in ["foundation", "complete"] {
            let mut prev_tris = usize::MAX;
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = build_stage(phase, lod);
                assert!(volume(&m) > 0.0, "{phase} {lod:?} non-positive volume");
                assert!(
                    m.triangles()
                        .flatten()
                        .all(|p| p.is_finite() && p.x.abs() <= 63.5 && p.z.abs() <= 41.5),
                    "{phase} {lod:?} escapes footprint"
                );
                assert!(
                    m.colliders.len() < 350,
                    "{phase} {lod:?} has {} colliders",
                    m.colliders.len()
                );
                let meshes = m.meshes();
                for (i, (c, _)) in meshes.iter().enumerate() {
                    assert!(
                        meshes[..i].iter().all(|(d, _)| d != c),
                        "{phase} {lod:?} duplicate colour {c:?}"
                    );
                }
                let tris = m.triangles().count();
                if phase == "complete" {
                    assert!(tris < prev_tris, "{phase} {lod:?}: {tris} >= {prev_tris}");
                }
                prev_tris = tris;
            }
        }
        // All 6 tall minarets survive at Lod::Far.
        let far = build_stage("complete", Lod::Far);
        for (x, z) in MINARETS {
            assert!(
                top_near(&far, x, z, 3.0) > 55.0,
                "minaret ({x}, {z}) missing at Lod::Far"
            );
        }
    }

    #[test]
    fn fly_enters_through_portals_and_rises_under_hollow_dome() {
        for lod in [Lod::Full, Lod::Mid] {
            let m = build_stage("complete", lod);
            // West portal from courtyard (-14, 3, 0) into prayer hall center (34, 3, 0).
            for x in (-14..=34).step_by(2) {
                let p = Vec3::new(x as f32, 3.0, 0.0);
                assert!(
                    !collider_hits(&m.colliders, p, 0.1),
                    "{lod:?} blocked along west portal at {p}"
                );
            }
            // Rise straight up under the hollow main dome (y = 3..38).
            for y in (3..=38).step_by(2) {
                let p = Vec3::new(P.x, y as f32, 0.0);
                assert!(
                    !collider_hits(&m.colliders, p, 0.1),
                    "{lod:?} blocked under dome at {p}"
                );
            }
            // North & South portals clear into center.
            for z in (-32..=32).step_by(2) {
                let p = Vec3::new(P.x, 3.0, z as f32);
                assert!(
                    !collider_hits(&m.colliders, p, 0.1),
                    "{lod:?} blocked along N/S portal at {p}"
                );
            }
            // All four elephant-foot piers and main dome shell still collide.
            for sx in [-1.0_f32, 1.0] {
                for sz in [-1.0_f32, 1.0] {
                    let pier = Vec3::new(P.x + sx * 10.5, 10.0, sz * 10.5);
                    assert!(
                        collider_hits(&m.colliders, pier, 0.1),
                        "{lod:?} missing elephant-foot pier collider at {pier}"
                    );
                }
            }
            assert!(collider_hits(
                &m.colliders,
                Vec3::new(P.x + 11.8, 32.0, 0.0),
                0.1
            ));
        }
    }
}
