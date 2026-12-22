//! Dome of the Rock (rank 104): hollow, enterable Umayyad octagonal shrine across its three
//! historical phases (`"umayyad"` 692, `"ottoman"` 1560, `"gold"` 1964) with four open cardinal
//! entrance portals, concentric outer octagonal arcade (8 piers + 16 porphyry columns) and inner
//! circular colonnade (4 piers + 12 porphyry columns) circling the exposed Foundation Stone
//! (*al-Sakhrah*) beneath the gilded/lead dome.
//!
//! Model space matches [`super::models`]: centered at `(0, 0)` within `footprint.rect = [64, 64]`,
//! seated on the Haram al-Sharif upper platform (`FLOOR_Y = 0.65` above `GROUND_TOP_M`).

use std::f32::consts::{FRAC_PI_2, TAU};

use super::castles::{Colour, segment};
use super::doors::{BRONZE, Door};
use super::historic_sanctuaries::sides;
use super::models::{Lod, Model};
use super::parts::{hollow_dome, lathe, prism, shell_collide, shell_seg};
use crate::prelude::*;

/// Floor clearance above `GROUND_TOP_M` (0.55 m) and the shared Haram terrace paving.
const FLOOR_Y: f32 = 0.65;
const FOOTING_M: f32 = 0.3;

/// Strictly unique sRGB palette (no two parts share an RGB triple, including glass).
const MARBLE_EXT: Colour = [224, 215, 184];
const MARBLE_WHITE: Colour = [232, 228, 214];
const MARBLE_VEINED: Colour = [206, 198, 184];
const PORPHYRY_COL: Colour = [128, 72, 74];
const UMAYYAD_EXT: Colour = [148, 131, 85];
const TILE_BLUE: Colour = [51, 112, 144];
const TILE_ACCENT: Colour = [44, 88, 118];
const LEAD: Colour = [104, 114, 125];
const GOLD_BRIGHT: Colour = [229, 178, 65];
const GOLD_UMAYYAD: Colour = [176, 153, 87];
const MOSAIC_GOLD: Colour = [198, 162, 72];
const DOME_SOFFIT: Colour = [172, 126, 54];
const ROCK_LIMESTONE: Colour = [168, 152, 124];
const ROCK_CREST: Colour = [148, 132, 106];
const WOOD_SCREEN: Colour = [102, 70, 44];
const CARPET_WARM: Colour = [146, 52, 48];
/// Used exclusively with [`Model::glass_part`].
const WINDOW_GLASS: Colour = [66, 98, 122];

fn phase_colours(phase: &str) -> (Colour, Colour, bool) {
    let ext_upper = if phase == "umayyad" {
        UMAYYAD_EXT
    } else {
        TILE_BLUE
    };
    let dome_c = if phase == "gold" {
        GOLD_BRIGHT
    } else if phase == "umayyad" {
        GOLD_UMAYYAD
    } else {
        LEAD
    };
    let carpets = phase != "umayyad";
    (ext_upper, dome_c, carpets)
}

/// Build the Dome of the Rock for `phase` (`"umayyad"`, `"ottoman"`, or `"gold"`) at `lod`.
pub(super) fn build(m: &mut Model, phase: &str, lod: Lod) {
    let (ext_upper, dome_c, carpets) = phase_colours(phase);
    if lod == Lod::Far {
        add_far_massing(m, ext_upper, dome_c, lod);
        return;
    }
    add_floor_and_carpets(m, carpets);
    add_octagonal_walls_and_porches(m, ext_upper, lod);
    add_sloped_roof(m);
    add_outer_arcade(m, lod);
    add_inner_colonnade(m, lod);
    add_drum_and_dome(m, ext_upper, dome_c, lod);
    add_foundation_stone(m, lod);
    // Lamps round the rock, and under the dome.
    let hall = Vec3::new(24.4, 0.0, 24.4);
    for k in 0..4 {
        let at = Vec2::from_angle((k as f32 + 0.5) * FRAC_PI_2) * 17.0;
        let room = [-hall, hall.with_y(15.0)];
        m.light(Vec3::new(at.x, 7.0, at.y), 14.0, room);
    }
    let drum = Vec3::new(11.0, 0.0, 11.0);
    m.light(Vec3::Y * 15.0, 14.0, [-drum, drum.with_y(34.0)]);
}

fn box_part(m: &mut Model, colour: Colour, lo: Vec3, hi: Vec3) {
    m.part(colour)
        .cuboid((lo + hi) * 0.5, hi - lo, Quat::IDENTITY);
}

fn box_solid(m: &mut Model, colour: Colour, lo: Vec3, hi: Vec3) {
    box_part(m, colour, lo, hi);
    m.collide((lo + hi) * 0.5, hi - lo);
}

fn octagon_ring(r: f32, phase_offset: f32) -> Vec<Vec2> {
    (0..8)
        .map(|j| Vec2::from_angle(phase_offset + j as f32 * TAU / 8.0) * r)
        .collect()
}

fn add_finial(m: &mut Model) {
    lathe(
        m.part(GOLD_BRIGHT),
        Vec2::ZERO,
        &[(0.65, 34.0), (0.27, 35.9), (0.05, 37.0)],
        8,
        0.0,
    );
    m.collide(Vec3::new(0.0, 35.5, 0.0), Vec3::new(0.9, 3.0, 0.9));
}

/// Simplified closed octagonal massing for `Lod::Far` preserving the 37 m dome and 4 porches.
fn add_far_massing(m: &mut Model, ext_upper: Colour, dome_c: Colour, lod: Lod) {
    let n = sides(lod);
    let offset = -TAU / 16.0;
    let outer = octagon_ring(26.75, offset);
    prism(m.part(MARBLE_EXT), &outer, -FOOTING_M, 5.6, true);
    prism(m.part(ext_upper), &outer, 5.6, 11.0, false);
    m.collide(Vec3::new(0.0, 5.5, 0.0), Vec3::new(49.0, 11.0, 49.0));
    lathe(
        m.part(LEAD),
        Vec2::ZERO,
        &[(27.0, 11.0), (12.7, 16.0)],
        8,
        offset,
    );
    lathe(
        m.part(ext_upper),
        Vec2::ZERO,
        &[(12.5, 15.8), (12.2, 21.6)],
        n,
        0.0,
    );
    let prof: Vec<_> = (0..=6)
        .map(|i| {
            let a = FRAC_PI_2 * i as f32 / 6.0;
            (11.1 * a.cos().max(0.0), 21.6 + 12.7 * a.sin())
        })
        .collect();
    lathe(m.part(dome_c), Vec2::ZERO, &prof, n, 0.0);
    m.collide(Vec3::new(0.0, 25.0, 0.0), Vec3::new(21.0, 18.0, 21.0));
    add_finial(m);
    for j in (0..8).step_by(2) {
        add_porch(m, j as f32 * TAU / 8.0, lod);
    }
}

fn add_floor_and_carpets(m: &mut Model, carpets: bool) {
    let floor = octagon_ring(26.5, -TAU / 16.0);
    prism(m.part(MARBLE_WHITE), &floor, -FOOTING_M, FLOOR_Y, true);
    m.collide(
        Vec3::new(0.0, 0.5 * (FLOOR_Y - FOOTING_M), 0.0),
        Vec3::new(49.0, FLOOR_Y + FOOTING_M, 49.0),
    );
    if carpets {
        for j in 0..8 {
            let a = (j as f32 - 0.5) * TAU / 8.0;
            let b = a + TAU / 8.0;
            shell_seg(
                m,
                Vec2::ZERO,
                [a, b],
                (16.5, 22.5, FLOOR_Y),
                (16.5, 22.5, FLOOR_Y + 0.06),
                CARPET_WARM,
                CARPET_WARM,
                CARPET_WARM,
                false,
                false,
                false,
                true,
            );
        }
    }
}

fn add_octagonal_walls_and_porches(m: &mut Model, ext_upper: Colour, lod: Lod) {
    let (r_in, r_out) = (24.4_f32, 26.75_f32);
    for j in 0..8 {
        let mid = j as f32 * TAU / 8.0;
        let a = mid - TAU / 16.0;
        let b = mid + TAU / 16.0;
        if j % 2 == 0 {
            // Cardinal face with open entrance portal (4.87 m wide × 5.2 m tall).
            let (pa, pb) = (mid - 0.10, mid + 0.10);
            for (s0, s1, cap_a, cap_b) in [(a, pa, false, true), (pb, b, true, false)] {
                shell_seg(
                    m,
                    Vec2::ZERO,
                    [s0, s1],
                    (r_in, r_out, FLOOR_Y),
                    (r_in, r_out, 5.6),
                    MARBLE_EXT,
                    MARBLE_VEINED,
                    MARBLE_EXT,
                    cap_a,
                    cap_b,
                    true,
                    true,
                );
                shell_collide(
                    m,
                    Vec2::ZERO,
                    [s0, s1],
                    (r_in, r_out, FLOOR_Y),
                    (r_in, r_out, 5.6),
                );
            }
            shell_seg(
                m,
                Vec2::ZERO,
                [pa, pb],
                (r_in, r_out, 5.85),
                (r_in, r_out, 11.0),
                ext_upper,
                MOSAIC_GOLD,
                MARBLE_EXT,
                true,
                true,
                true,
                true,
            );
            shell_collide(
                m,
                Vec2::ZERO,
                [pa, pb],
                (r_in, r_out, 5.85),
                (r_in, r_out, 11.0),
            );
            // Flanking upper wall panels.
            for (s0, s1) in [(a, pa), (pb, b)] {
                shell_seg(
                    m,
                    Vec2::ZERO,
                    [s0, s1],
                    (r_in, r_out, 5.6),
                    (r_in, r_out, 11.0),
                    ext_upper,
                    MOSAIC_GOLD,
                    MARBLE_EXT,
                    false,
                    false,
                    true,
                    true,
                );
            }
            let inward = -Vec2::from_angle(mid);
            // The doorway's jambs run along the building's radii.
            let plane = r_out * (TAU / 16.0).cos() - 0.3;
            let door = Door {
                at: -inward * plane,
                inward,
                half_m: plane * 0.10_f32.tan(),
                y: [FLOOR_Y, 5.85],
                colour: BRONZE,
            };
            m.hang_door(door);
            m.light_doorway(&door);
            add_porch(m, mid, lod);
        } else {
            shell_seg(
                m,
                Vec2::ZERO,
                [a, b],
                (r_in, r_out, FLOOR_Y),
                (r_in, r_out, 5.6),
                MARBLE_EXT,
                MARBLE_VEINED,
                MARBLE_EXT,
                false,
                false,
                true,
                true,
            );
            shell_seg(
                m,
                Vec2::ZERO,
                [a, b],
                (r_in, r_out, 5.6),
                (r_in, r_out, 11.0),
                ext_upper,
                MOSAIC_GOLD,
                MARBLE_EXT,
                false,
                false,
                true,
                true,
            );
            shell_collide(
                m,
                Vec2::ZERO,
                [a, b],
                (r_in, r_out, FLOOR_Y),
                (r_in, r_out, 11.0),
            );
        }
        add_face_windows(m, a, b, lod);
    }
}

fn add_porch(m: &mut Model, angle: f32, lod: Lod) {
    let dir = Vec2::from_angle(angle);
    let edge = dir.perp();
    let q = dir * 28.2;
    let col_sides = if lod == Lod::Full { 10 } else { 6 };
    for s in [-1.0_f32, 1.0] {
        let p = q + edge * (3.0 * s);
        lathe(
            m.part(MARBLE_WHITE),
            p,
            &[(0.54, FLOOR_Y), (0.48, 5.85)],
            col_sides,
            0.0,
        );
        m.collide(Vec3::new(p.x, 3.25, p.y), Vec3::new(0.95, 5.2, 0.95));
    }
    let canopy_c = dir * 28.3;
    segment(
        m,
        TILE_ACCENT,
        canopy_c - edge * 3.4,
        canopy_c + edge * 3.4,
        5.85,
        6.85,
        3.2,
    );
}

fn add_face_windows(m: &mut Model, a: f32, b: f32, lod: Lod) {
    let count = if lod == Lod::Full { 7 } else { 5 };
    let u = Vec2::from_angle(a) * 26.82;
    let v = Vec2::from_angle(b) * 26.82;
    let ui = Vec2::from_angle(a) * 24.32;
    let vi = Vec2::from_angle(b) * 24.32;
    let mid_t = 0.5 * (a + b);
    for k in 0..count {
        let frac = (k as f32 + 0.5) / count as f32;
        for wp in [u.lerp(v, frac), ui.lerp(vi, frac)] {
            let mut win = Model::default();
            win.glass_part(WINDOW_GLASS).cuboid(
                Vec3::new(0.0, 8.0, 0.0),
                Vec3::new(0.16, 2.4, 1.15),
                Quat::IDENTITY,
            );
            m.extend_placed(win, wp, mid_t);
        }
    }
}

fn add_sloped_roof(m: &mut Model) {
    for j in 0..8 {
        let a = (j as f32 - 0.5) * TAU / 8.0;
        let b = a + TAU / 8.0;
        shell_seg(
            m,
            Vec2::ZERO,
            [a, b],
            (24.4, 27.0, 11.0),
            (11.4, 12.7, 16.0),
            LEAD,
            DOME_SOFFIT,
            MARBLE_EXT,
            false,
            false,
            true,
            true,
        );
        shell_collide(
            m,
            Vec2::ZERO,
            [a, b],
            (24.4, 27.0, 11.0),
            (11.4, 12.7, 16.0),
        );
    }
}

/// Outer octagonal arcade at `r = 18.2`: 8 corner piers + 16 porphyry columns (2 per side).
fn add_outer_arcade(m: &mut Model, lod: Lod) {
    let col_sides = if lod == Lod::Full { 10 } else { 6 };
    let r = 18.2_f32;
    for j in 0..8 {
        let corner_t = (j as f32 + 0.5) * TAU / 8.0;
        let cp = Vec2::from_angle(corner_t) * r;
        box_solid(
            m,
            MARBLE_VEINED,
            Vec3::new(cp.x - 0.8, FLOOR_Y, cp.y - 0.8),
            Vec3::new(cp.x + 0.8, 8.5, cp.y + 0.8),
        );
        // Two porphyry columns per face framing the wide central cardinal archways.
        let mid_t = j as f32 * TAU / 8.0;
        for off in [-7.5_f32.to_radians(), 7.5_f32.to_radians()] {
            let qp = Vec2::from_angle(mid_t + off) * r;
            lathe(
                m.part(PORPHYRY_COL),
                qp,
                &[(0.42, FLOOR_Y), (0.38, 6.5)],
                col_sides,
                0.0,
            );
            m.collide(Vec3::new(qp.x, 3.575, qp.y), Vec3::new(0.76, 5.85, 0.76));
        }
        // Upper mosaic arch beam & wooden tie-beam connecting piers over the columns.
        let a = mid_t - TAU / 16.0;
        let b = mid_t + TAU / 16.0;
        shell_seg(
            m,
            Vec2::ZERO,
            [a, b],
            (r - 0.55, r + 0.55, 6.5),
            (r - 0.55, r + 0.55, 12.8),
            MOSAIC_GOLD,
            MOSAIC_GOLD,
            MARBLE_EXT,
            false,
            false,
            true,
            true,
        );
        shell_collide(
            m,
            Vec2::ZERO,
            [a, b],
            (r - 0.55, r + 0.55, 6.5),
            (r - 0.55, r + 0.55, 12.8),
        );
        shell_seg(
            m,
            Vec2::ZERO,
            [a, b],
            (r - 0.45, r + 0.45, 6.2),
            (r - 0.45, r + 0.45, 6.5),
            WOOD_SCREEN,
            WOOD_SCREEN,
            WOOD_SCREEN,
            false,
            false,
            true,
            false,
        );
    }
}

/// Inner circular colonnade at `r = 11.5`: 4 piers + 12 porphyry columns (16 evenly spaced bays).
fn add_inner_colonnade(m: &mut Model, lod: Lod) {
    let col_sides = if lod == Lod::Full { 10 } else { 6 };
    let r = 11.5_f32;
    for k in 0..16 {
        let t = (k as f32 + 0.5) * TAU / 16.0;
        let p = Vec2::from_angle(t) * r;
        let is_pier = matches!(k, 1 | 5 | 9 | 13);
        if is_pier {
            box_solid(
                m,
                MARBLE_VEINED,
                Vec3::new(p.x - 0.75, FLOOR_Y, p.y - 0.75),
                Vec3::new(p.x + 0.75, 7.5, p.y + 0.75),
            );
        } else {
            lathe(
                m.part(PORPHYRY_COL),
                p,
                &[(0.42, FLOOR_Y), (0.38, 7.5)],
                col_sides,
                0.0,
            );
            m.collide(Vec3::new(p.x, 4.075, p.y), Vec3::new(0.76, 6.85, 0.76));
        }
    }
    for j in 0..8 {
        let a = j as f32 * TAU / 8.0;
        let b = (j + 1) as f32 * TAU / 8.0;
        shell_seg(
            m,
            Vec2::ZERO,
            [a, b],
            (r - 0.65, r + 0.65, 7.5),
            (r - 0.65, r + 0.65, 13.0),
            MOSAIC_GOLD,
            MOSAIC_GOLD,
            MARBLE_EXT,
            false,
            false,
            true,
            true,
        );
        shell_collide(
            m,
            Vec2::ZERO,
            [a, b],
            (r - 0.65, r + 0.65, 7.5),
            (r - 0.65, r + 0.65, 13.0),
        );
    }
}

fn add_drum_and_dome(m: &mut Model, ext_upper: Colour, dome_c: Colour, lod: Lod) {
    let drum_segs = if lod == Lod::Full { 32 } else { 16 };
    let (r_in, r_out) = (10.6_f32, 12.2_f32);
    for i in 0..drum_segs {
        let a = i as f32 * TAU / drum_segs as f32;
        let b = (i + 1) as f32 * TAU / drum_segs as f32;
        shell_seg(
            m,
            Vec2::ZERO,
            [a, b],
            (r_in, r_out, 13.0),
            (r_in, r_out, 21.8),
            ext_upper,
            MOSAIC_GOLD,
            MARBLE_EXT,
            false,
            false,
            true,
            true,
        );
    }
    for i in 0..16 {
        let a = i as f32 * TAU / 16.0;
        let b = (i + 1) as f32 * TAU / 16.0;
        let wt = 0.5 * (a + b);
        shell_collide(
            m,
            Vec2::ZERO,
            [a, b],
            (r_in, r_out, 13.0),
            (r_in, r_out, 21.8),
        );
        for rad in [12.28_f32, 10.52] {
            let wp = Vec2::from_angle(wt) * rad;
            let mut win = Model::default();
            win.glass_part(WINDOW_GLASS).cuboid(
                Vec3::new(0.0, 18.15, 0.0),
                Vec3::new(0.16, 3.3, 1.35),
                Quat::IDENTITY,
            );
            m.extend_placed(win, wp, wt);
        }
    }
    let dome_segs = if lod == Lod::Full { 24 } else { 16 };
    let dome_rings = 4;
    hollow_dome(
        m,
        Vec2::ZERO,
        0.0,
        TAU,
        9.8,
        11.1,
        21.6,
        12.7,
        dome_segs,
        dome_rings,
        dome_c,
        DOME_SOFFIT,
        MARBLE_EXT,
        16,
    );
    add_finial(m);
}

/// Exposed Foundation Stone (*al-Sakhrah*) surrounded by a low carved wooden balustrade.
fn add_foundation_stone(m: &mut Model, lod: Lod) {
    let base_pts = [
        Vec2::new(-6.4, -2.5),
        Vec2::new(-4.8, -4.9),
        Vec2::new(1.5, -5.1),
        Vec2::new(5.8, -3.4),
        Vec2::new(6.6, 1.2),
        Vec2::new(4.2, 4.6),
        Vec2::new(-2.2, 4.9),
        Vec2::new(-5.9, 2.8),
    ];
    prism(m.part(ROCK_LIMESTONE), &base_pts, FLOOR_Y, 1.65, true);
    let crest_pts = [
        Vec2::new(-4.5, -1.8),
        Vec2::new(-2.2, -3.2),
        Vec2::new(2.0, -2.8),
        Vec2::new(4.1, -0.5),
        Vec2::new(3.2, 2.5),
        Vec2::new(-1.5, 2.9),
        Vec2::new(-4.2, 1.2),
    ];
    prism(m.part(ROCK_CREST), &crest_pts, 1.65, 2.6, false);
    m.collide(Vec3::new(0.0, 1.625, 0.0), Vec3::new(8.2, 1.95, 5.8));
    m.collide(Vec3::new(-3.2, 1.15, 0.2), Vec3::new(4.5, 1.0, 6.2));
    m.collide(Vec3::new(3.2, 1.15, -0.2), Vec3::new(4.5, 1.0, 6.0));
    // Low carved wooden balustrade around the rock (leaving a south entry opening).
    let segs = if lod == Lod::Full { 12 } else { 8 };
    for i in 0..segs {
        let a = i as f32 * TAU / segs as f32;
        let b = (i + 1) as f32 * TAU / segs as f32;
        let mid = 0.5 * (a + b);
        if mid.sin() > 0.85 && mid.cos().abs() < 0.5 {
            continue;
        }
        shell_seg(
            m,
            Vec2::ZERO,
            [a, b],
            (8.25, 8.55, FLOOR_Y),
            (8.25, 8.55, 2.1),
            WOOD_SCREEN,
            WOOD_SCREEN,
            WOOD_SCREEN,
            false,
            false,
            false,
            true,
        );
        if i % 2 == 0 {
            let b_c = (a + TAU * 2.0 / segs as f32).min(TAU);
            shell_collide(
                m,
                Vec2::ZERO,
                [a, b_c],
                (8.25, 8.55, FLOOR_Y),
                (8.25, 8.55, 2.1),
            );
        }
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

    fn top(m: &Model) -> f32 {
        m.triangles()
            .flatten()
            .map(|p| p.y)
            .fold(f32::MIN, f32::max)
    }

    fn has_colour(m: &Model, colour: Colour) -> bool {
        m.meshes().iter().any(|(c, _)| *c == colour)
    }

    fn build_stage(phase: &str, lod: Lod) -> Model {
        let mut m = Model::default();
        build(&mut m, phase, lod);
        m.batch_flat_parts();
        m
    }

    #[test]
    fn every_phase_and_lod_fits_footprint_with_positive_volume_and_unique_colours() {
        for phase in ["umayyad", "ottoman", "gold"] {
            let mut prev_tris = usize::MAX;
            for lod in [Lod::Full, Lod::Mid, Lod::Far] {
                let m = build_stage(phase, lod);
                assert!(volume(&m) > 0.0, "{phase} {lod:?} non-positive volume");
                assert!(
                    m.triangles()
                        .flatten()
                        .all(|p| p.is_finite() && p.x.abs() <= 32.0 && p.z.abs() <= 32.0),
                    "{phase} {lod:?} escapes footprint"
                );
                assert!(
                    (top(&m) - 37.0).abs() < 0.05,
                    "{phase} {lod:?} top {}",
                    top(&m)
                );
                assert!(
                    m.colliders.len() < 250,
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
                assert!(tris < prev_tris, "{phase} {lod:?}: {tris} >= {prev_tris}");
                prev_tris = tris;
            }
        }
    }

    #[test]
    fn fly_enters_all_four_cardinal_portals_and_rises_under_hollow_dome() {
        for phase in ["umayyad", "ottoman", "gold"] {
            let m = build_stage(phase, Lod::Full);
            for dir in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                for r in (0..=31).rev().step_by(2) {
                    let q = dir * r as f32;
                    let p = Vec3::new(q.x, 3.5, q.y);
                    assert!(
                        !collider_hits(&m.colliders, p, 0.1),
                        "{phase} blocked on cardinal axis {dir} at {p}"
                    );
                }
            }
            for y in (4..=30).step_by(2) {
                let p = Vec3::new(0.0, y as f32, 0.0);
                assert!(
                    !collider_hits(&m.colliders, p, 0.1),
                    "{phase} blocked under dome at {p}"
                );
            }
            // Foundation Stone, diagonal outer wall, and dome shell must collide.
            assert!(collider_hits(&m.colliders, Vec3::new(0.0, 1.5, 0.0), 0.1));
            assert!(collider_hits(&m.colliders, Vec3::new(18.0, 4.0, 18.0), 0.1));
            assert!(collider_hits(&m.colliders, Vec3::new(10.5, 25.0, 0.0), 0.1));
        }
    }

    #[test]
    fn phases_change_exterior_dome_and_interior_carpets() {
        let umayyad = build_stage("umayyad", Lod::Full);
        let ottoman = build_stage("ottoman", Lod::Full);
        let gold = build_stage("gold", Lod::Full);

        assert!(has_colour(&umayyad, UMAYYAD_EXT));
        assert!(has_colour(&umayyad, GOLD_UMAYYAD));
        assert!(!has_colour(&umayyad, CARPET_WARM));

        assert!(has_colour(&ottoman, TILE_BLUE));
        assert!(has_colour(&ottoman, LEAD));
        assert!(has_colour(&ottoman, CARPET_WARM));

        assert!(has_colour(&gold, TILE_BLUE));
        assert!(has_colour(&gold, GOLD_BRIGHT));
        assert!(has_colour(&gold, CARPET_WARM));
    }
}
