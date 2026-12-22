//! Hollow enterable interior geometry for St. Peter's Basilica (1626+ stages at `Lod::Full` and
//! `Lod::Mid`): open portico narthex, coffered barrel-vaulted nave with giant fluted piers and
//! side aisles, crossing with colossal piers and Bernini's bronze baldacchino, north/south
//! transepts, west choir and apse (with Bernini's Cathedra Petri and Holy Spirit window from
//! 1667+), and the roof deck notched open beneath Michelangelo's hollow drum and cupola.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::doors;
use super::models::{Lod, Model};
use super::parts::{block, face, lathe, prism, shell_collide, shell_seg, slab, triangulate};
use crate::prelude::*;

/// Floor clearance above `GROUND_TOP_M` (0.55 m) so pad clearing tests stay happy.
pub(super) const FLOOR_Y: f32 = 0.65;
const FOOTING_M: f32 = 1.0;
/// Crossing center under Michelangelo's dome.
pub(super) const CROSSING: Vec2 = Vec2::new(-163.0, 0.0);

/// Strictly unique interior sRGB palette (distinct from all colours and jitter bands in `basilica.rs`).
pub(super) const MARBLE_FLOOR: [u8; 3] = [230, 226, 218];
pub(super) const MARBLE_INLAY: [u8; 3] = [136, 98, 92];
pub(super) const VAULT_CREAM: [u8; 3] = [238, 228, 200];
pub(super) const GILT_INTERIOR: [u8; 3] = [216, 176, 76];
pub(super) const DOME_MOSAIC: [u8; 3] = [218, 194, 132];
pub(super) const MARBLE_DARK: [u8; 3] = [112, 102, 96];
/// Used exclusively with [`Model::glass_part`].
pub(super) const WINDOW_GLASS: [u8; 3] = [78, 108, 136];
/// Used exclusively with [`Model::glass_part`].
pub(super) const APSE_GLOW: [u8; 3] = [232, 192, 98];

const TRAVERTINE: [u8; 3] = [214, 204, 180];
const BRONZE: [u8; 3] = [120, 104, 70];

/// The basilica's doors, between the portico and the nave (the portico's own arches stand open),
/// and its lamps: down the nave, round the crossing, in the arms and up in the dome.
fn add_doors_and_lamps(m: &mut Model) {
    let doorway = [[-3.5, 3.5, 12.65]];
    m.hang_doors(doors::BRONZE, false, &doorway, [-38.9, -1.0], FLOOR_Y);
    let door = m.doors[0];
    m.light_doorway(&door);
    // Short of the facade's face, whose columns and pilasters stand in the daylight.
    let portico = [Vec3::new(-38.5, 0.0, -30.0), Vec3::new(-26.0, 13.0, 30.0)];
    m.light(Vec3::new(-35.0, 9.0, 0.0), 14.0, portico);
    let nave = [Vec3::new(-141.0, 0.0, -31.0), Vec3::new(-41.0, 44.0, 31.0)];
    for x in [-58.0, -88.0, -118.0] {
        m.light(Vec3::new(x, 22.0, 0.0), 24.0, nave);
    }
    let c = Vec3::new(CROSSING.x, 0.0, CROSSING.y);
    // Out past the far sides of the four great piers.
    let piers = Vec3::new(29.5, 0.0, 29.5);
    m.light(
        c + Vec3::Y * 30.0,
        30.0,
        [c - piers, c + piers.with_y(47.0)],
    );
    // The arms and the choir, each with the apse that ends it.
    for s in [-1.0_f32, 1.0] {
        let (near, end) = (c + Vec3::Z * s * 20.0, c + Vec3::Z * s * 72.0);
        let half = Vec3::X * 15.0;
        let room = [near.min(end) - half, near.max(end) + half + Vec3::Y * 44.0];
        m.light(c + Vec3::new(0.0, 22.0, s * 48.0), 22.0, room);
    }
    let choir = [Vec3::new(-232.0, 0.0, -15.0), Vec3::new(-183.0, 44.0, 15.0)];
    m.light(Vec3::new(-209.0, 22.0, 0.0), 22.0, choir);
    let arm = Vec3::new(22.0, 0.0, 22.0);
    let dome = [c - arm.with_y(-46.0), c + arm.with_y(121.0)];
    m.light(c + Vec3::Y * 66.0, 34.0, dome);
}

fn box_part(m: &mut Model, colour: [u8; 3], lo: Vec3, hi: Vec3) {
    block(m.part(colour), lo, hi);
}

fn box_solid(m: &mut Model, colour: [u8; 3], lo: Vec3, hi: Vec3) {
    box_part(m, colour, lo, hi);
    m.collide((lo + hi) * 0.5, hi - lo);
}

/// Build the exterior vertical walls of the surveyed outline (skipping the east facade face)
/// plus the `y = top_m` roof deck notched around the hollow crossing dome opening.
pub(super) fn add_exterior_shell(m: &mut Model, outline: &[Vec2], top_m: f32) {
    let n = outline.len();
    let ccw = (0..n)
        .map(|i| {
            let (a, b) = (outline[i], outline[(i + 1) % n]);
            a.x * b.y - b.x * a.y
        })
        .sum::<f32>()
        > 0.0;
    for i in 0..n {
        let (p, q) = (outline[i], outline[(i + 1) % n]);
        // Skip the east facade face; `facade()` closes it with three open portico portals.
        if p.x > -28.0 && q.x > -28.0 {
            continue;
        }
        let e = q - p;
        let out = if ccw {
            Vec2::new(e.y, -e.x)
        } else {
            Vec2::new(-e.y, e.x)
        };
        face(
            m.part(TRAVERTINE),
            &[
                Vec3::new(p.x, -FOOTING_M, p.y),
                Vec3::new(q.x, -FOOTING_M, q.y),
                Vec3::new(q.x, top_m, q.y),
                Vec3::new(p.x, top_m, p.y),
            ],
            Vec3::new(out.x, 0.0, out.y),
        );
    }
    add_notched_roof(m, outline, top_m);
}

/// Split the surveyed outline along `z = 0`, notch each half with a semicircle of radius 22 m
/// around `CROSSING`, and emit upward-facing roof triangles at `y = top_m`.
fn add_notched_roof(m: &mut Model, outline: &[Vec2], top_m: f32) {
    let n = outline.len();
    let mut hits: Vec<(usize, f32)> = Vec::new();
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        if (a.y <= 0.0 && b.y > 0.0) || (b.y <= 0.0 && a.y > 0.0) {
            let t = -a.y / (b.y - a.y);
            hits.push((i, a.x + t * (b.x - a.x)));
        }
    }
    if hits.len() != 2 {
        return;
    }
    let ((i0, x0), (i1, x1)) = (hits[0], hits[1]);
    let mut half_a = vec![Vec2::new(x0, 0.0)];
    let mut k = (i0 + 1) % n;
    while k != (i1 + 1) % n {
        half_a.push(outline[k]);
        k = (k + 1) % n;
    }
    half_a.push(Vec2::new(x1, 0.0));
    let mut half_b = vec![Vec2::new(x1, 0.0)];
    let mut k = (i1 + 1) % n;
    while k != (i0 + 1) % n {
        half_b.push(outline[k]);
        k = (k + 1) % n;
    }
    half_b.push(Vec2::new(x0, 0.0));
    for poly in [half_a, half_b] {
        let notched = notch_dome_opening(poly, 22.0);
        let tris = triangulate(&notched);
        let b = m.part(TRAVERTINE);
        for t in tris {
            let pts: Vec<Vec3> = t
                .iter()
                .map(|&idx| Vec3::new(notched[idx].x, top_m, notched[idx].y))
                .collect();
            face(b, &pts, Vec3::Y);
        }
    }
}

/// Replace the straight `z = 0` return between the two endpoints of a half-outline with a
/// semicircular notch around `CROSSING` curving into that half's interior.
fn notch_dome_opening(mut poly: Vec<Vec2>, radius: f32) -> Vec<Vec2> {
    let sign = if poly.iter().map(|p| p.y).sum::<f32>() >= 0.0 {
        1.0_f32
    } else {
        -1.0
    };
    let (start_x, end_x) = (poly.last().unwrap().x, poly[0].x);
    let going_west = end_x < start_x;
    let steps = 12usize;
    for s in 0..=steps {
        let frac = s as f32 / steps as f32;
        let ang = if going_west {
            frac * PI
        } else {
            PI - frac * PI
        };
        poly.push(Vec2::new(
            CROSSING.x + radius * ang.cos(),
            sign * radius * ang.sin(),
        ));
    }
    poly
}

/// Build the full hollow interior of the basilica: floor, narthex, nave, crossing, transepts,
/// west choir/apse, Bernini's baldacchino, and (from 1667+) the Cathedra Petri.
pub(super) fn add_interior(m: &mut Model, outline: &[Vec2], has_cathedra: bool, lod: Lod) {
    add_floor(m, outline);
    add_narthex_and_nave(m, lod);
    add_crossing(m, lod);
    add_transepts_and_choir(m, has_cathedra, lod);
    add_baldacchino(m, lod);
    add_doors_and_lamps(m);
}

fn add_floor(m: &mut Model, outline: &[Vec2]) {
    prism(m.part(MARBLE_FLOOR), outline, -FOOTING_M, FLOOR_Y, true);
    // Floor colliders covering the nave, crossing, transepts, and west apse.
    m.collide(
        Vec3::new(-138.0, 0.5 * (FLOOR_Y - FOOTING_M), 0.0),
        Vec3::new(210.0, FLOOR_Y + FOOTING_M, 58.0),
    );
    m.collide(
        Vec3::new(-163.0, 0.5 * (FLOOR_Y - FOOTING_M), 0.0),
        Vec3::new(66.0, FLOOR_Y + FOOTING_M, 150.0),
    );
    // Inlaid porphyry floor strips along the nave and roundel under the crossing.
    box_part(
        m,
        MARBLE_INLAY,
        Vec3::new(-134.0, FLOOR_Y, -2.6),
        Vec3::new(-33.5, FLOOR_Y + 0.04, 2.6),
    );
    lathe(
        m.part(MARBLE_INLAY),
        CROSSING,
        &[(11.5, FLOOR_Y), (11.5, FLOOR_Y + 0.04)],
        24,
        0.0,
    );
}

/// Barrel vault along the `x` axis from `x0` to `x1`, centered at `z = zc`, half-width `hw`,
/// springing at `y0` and curving up to crown `y0 + rise`, with inward-facing coffering ribs.
#[allow(clippy::too_many_arguments)]
fn barrel_vault_x(
    m: &mut Model,
    x0: f32,
    x1: f32,
    zc: f32,
    hw: f32,
    y0: f32,
    rise: f32,
    segs: usize,
) {
    let pt = |x: f32, ang: f32| Vec3::new(x, y0 + rise * ang.sin(), zc - hw * ang.cos());
    let vault = m.part(VAULT_CREAM);
    for i in 0..segs {
        let a0 = PI * i as f32 / segs as f32;
        let a1 = PI * (i + 1) as f32 / segs as f32;
        let mid = 0.5 * (a0 + a1);
        let in_n = Vec3::new(0.0, -mid.sin(), mid.cos());
        face(
            vault,
            &[pt(x0, a0), pt(x1, a0), pt(x1, a1), pt(x0, a1)],
            in_n,
        );
    }
    // Transverse marble ribs framing each bay.
    let bays = ((x1 - x0).abs() / 22.0).round().max(1.0) as usize;
    for b in 0..=bays {
        let rx = x0 + (x1 - x0) * b as f32 / bays as f32;
        for i in 0..segs {
            let a0 = PI * i as f32 / segs as f32;
            let a1 = PI * (i + 1) as f32 / segs as f32;
            let mid = 0.5 * (a0 + a1);
            let in_n = Vec3::new(0.0, -mid.sin(), mid.cos());
            let rib_hw = 0.65_f32;
            let p0 = pt(rx - rib_hw, a0) + in_n * 0.35;
            let p1 = pt(rx + rib_hw, a0) + in_n * 0.35;
            let p2 = pt(rx + rib_hw, a1) + in_n * 0.35;
            let p3 = pt(rx - rib_hw, a1) + in_n * 0.35;
            face(m.part(TRAVERTINE), &[p0, p1, p2, p3], in_n);
        }
    }
}

/// Barrel vault along the `z` axis from `z0` to `z1`, centered at `x = xc`.
#[allow(clippy::too_many_arguments)]
fn barrel_vault_z(
    m: &mut Model,
    z0: f32,
    z1: f32,
    xc: f32,
    hw: f32,
    y0: f32,
    rise: f32,
    segs: usize,
) {
    let pt = |z: f32, ang: f32| Vec3::new(xc - hw * ang.cos(), y0 + rise * ang.sin(), z);
    let vault = m.part(VAULT_CREAM);
    for i in 0..segs {
        let a0 = PI * i as f32 / segs as f32;
        let a1 = PI * (i + 1) as f32 / segs as f32;
        let mid = 0.5 * (a0 + a1);
        let in_n = Vec3::new(mid.cos(), -mid.sin(), 0.0);
        face(
            vault,
            &[pt(z0, a0), pt(z1, a0), pt(z1, a1), pt(z0, a1)],
            in_n,
        );
    }
}

/// The half-dome over an apse centred on `c`, from the bearing `start` half way round: over
/// the apse wall's `sides`, carrying on the barrel vault of `segs` sides that ends there.
fn half_dome(m: &mut Model, c: Vec2, start: f32, [sides, segs]: [usize; 2]) {
    let at = |bearing: usize, ring: usize| {
        let (up, out) = (PI * ring as f32 / segs as f32).sin_cos();
        let level = Vec2::from_angle(start + PI * bearing as f32 / sides as f32) * 13.5 * out;
        Vec3::new(c.x + level.x, 29.0 + 14.5 * up, c.y + level.y)
    };
    let mid = Vec3::new(c.x, 29.0, c.y);
    for i in 0..sides {
        for j in 0..segs / 2 {
            let mut panel = vec![at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            panel.dedup_by(|a, b| a.distance(*b) < 1e-3);
            let inward = mid - panel[0];
            face(m.part(VAULT_CREAM), &panel, inward);
        }
    }
}

/// The walls over the arches where the four arms' vaults, of `segs` sides, meet the crossing,
/// and the flat ceiling between each and the ring under the drum.
fn add_crossing_arches(m: &mut Model, segs: usize) {
    const TOP: f32 = 44.9;
    for (bearing, mouth) in [
        (0.0, 29.0_f32),
        (FRAC_PI_2, 29.0),
        (PI, 27.0),
        (-FRAC_PI_2, 29.0),
    ] {
        let mut arch = Model::default();
        for i in 0..segs {
            let at = |i: usize| {
                let (sin, cos) = (PI * i as f32 / segs as f32).sin_cos();
                Vec2::new(-13.5 * cos, 29.0 + 14.5 * sin)
            };
            let (a, b) = (at(i), at(i + 1));
            let over = [a, b, Vec2::new(b.x, TOP), Vec2::new(a.x, TOP)];
            slab(arch.part(TRAVERTINE), mouth, mouth + 0.5, &over);
        }
        box_part(
            &mut arch,
            VAULT_CREAM,
            Vec3::new(23.9, 43.6, -15.1),
            Vec3::new(mouth + 0.4, TOP, 15.1),
        );
        m.extend_placed(arch, CROSSING, bearing);
    }
}

fn add_narthex_and_nave(m: &mut Model, lod: Lod) {
    // Inner narthex wall at x = -41.0..-38.5 with open central doorway z in [-3.5, 3.5], y in [0.65, 12.65].
    box_solid(
        m,
        TRAVERTINE,
        Vec3::new(-41.0, FLOOR_Y, -30.5),
        Vec3::new(-38.5, 44.5, -3.5),
    );
    box_solid(
        m,
        TRAVERTINE,
        Vec3::new(-41.0, FLOOR_Y, 3.5),
        Vec3::new(-38.5, 44.5, 30.5),
    );
    box_solid(
        m,
        TRAVERTINE,
        Vec3::new(-41.0, 12.65, -3.5),
        Vec3::new(-38.5, 44.5, 3.5),
    );
    // The narthex's own ceiling and end walls, back to the facade.
    box_solid(
        m,
        VAULT_CREAM,
        Vec3::new(-38.6, 20.0, -31.0),
        Vec3::new(-33.3, 21.0, 31.0),
    );
    for s in [-30.75_f32, 30.75] {
        box_solid(
            m,
            TRAVERTINE,
            Vec3::new(-38.6, FLOOR_Y, s - 0.25),
            Vec3::new(-33.3, 20.0, s + 0.25),
        );
    }
    // Four pairs of giant nave piers flanking the 27 m wide central nave.
    for x in [-52.0_f32, -74.0, -96.0, -118.0] {
        for s in [-1.0_f32, 1.0] {
            let z0 = (s * 15.5) - 2.0;
            let z1 = (s * 15.5) + 2.0;
            box_solid(
                m,
                MARBLE_FLOOR,
                Vec3::new(x - 3.0, FLOOR_Y, z0),
                Vec3::new(x + 3.0, 28.0, z1),
            );
            box_part(
                m,
                GILT_INTERIOR,
                Vec3::new(x - 3.15, 27.2, z0 - 0.15),
                Vec3::new(x + 3.15, 28.2, z1 + 0.15),
            );
        }
    }
    // Outer side-aisle walls, aisle ceilings, gilded nave cornices, and clerestory upper walls.
    for s in [-1.0_f32, 1.0] {
        let (wz0, wz1) = if s < 0.0 {
            (-30.5_f32, -28.5)
        } else {
            (28.5, 30.5)
        };
        box_solid(
            m,
            TRAVERTINE,
            Vec3::new(-134.0, FLOOR_Y, wz0),
            Vec3::new(-41.0, 44.8, wz1),
        );
        let (az0, az1) = if s < 0.0 {
            (-28.5_f32, -17.5)
        } else {
            (17.5, 28.5)
        };
        box_part(
            m,
            VAULT_CREAM,
            Vec3::new(-134.0, 18.0, az0),
            Vec3::new(-41.0, 19.5, az1),
        );
        let (cz0, cz1) = if s < 0.0 {
            (-17.5_f32, -13.5)
        } else {
            (13.5, 17.5)
        };
        box_solid(
            m,
            TRAVERTINE,
            Vec3::new(-134.0, 20.0, cz0),
            Vec3::new(-41.0, 44.5, cz1),
        );
        box_part(
            m,
            GILT_INTERIOR,
            Vec3::new(-134.0, 27.8, s * 13.4 - 0.3),
            Vec3::new(-41.0, 29.4, s * 13.4 + 0.3),
        );
    }
    let segs = if lod == Lod::Full { 14 } else { 8 };
    barrel_vault_x(m, -134.0, -41.0, 0.0, 13.5, 29.0, 14.5, segs);
    m.collide(Vec3::new(-87.5, 44.75, 0.0), Vec3::new(93.0, 2.5, 32.0));
}

fn add_crossing(m: &mut Model, lod: Lod) {
    // Four colossal piers supporting Michelangelo's drum and dome.
    for sx in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            let cx = CROSSING.x + sx * 22.0;
            let cz = CROSSING.y + sz * 22.0;
            box_solid(
                m,
                MARBLE_FLOOR,
                Vec3::new(cx - 7.0, FLOOR_Y, cz - 7.0),
                Vec3::new(cx + 7.0, 45.0, cz + 7.0),
            );
            box_part(
                m,
                GILT_INTERIOR,
                Vec3::new(cx - 7.2, 28.0, cz - 7.2),
                Vec3::new(cx + 7.2, 30.0, cz + 7.2),
            );
            if lod == Lod::Full {
                let face_x = cx - sx * 7.08;
                box_part(
                    m,
                    MARBLE_DARK,
                    Vec3::new(face_x - 0.12, 4.0, cz - 2.6),
                    Vec3::new(face_x + 0.12, 16.0, cz + 2.6),
                );
            }
        }
    }
    add_crossing_arches(m, if lod == Lod::Full { 12 } else { 8 });
    // Hollow pendentive ring framing the circular opening straight up into the drum.
    for i in 0..16 {
        let a = i as f32 * TAU / 16.0;
        let b = (i + 1) as f32 * TAU / 16.0;
        shell_seg(
            m,
            CROSSING,
            [a, b],
            (21.5, 29.8, 41.5),
            (21.5, 29.8, 45.0),
            TRAVERTINE,
            DOME_MOSAIC,
            GILT_INTERIOR,
            false,
            false,
            true,
            true,
        );
    }
}

fn add_transepts_and_choir(m: &mut Model, has_cathedra: bool, lod: Lod) {
    let vault_segs = if lod == Lod::Full { 12 } else { 8 };
    let apse_segs = if lod == Lod::Full { 10 } else { 6 };
    // North & South transept arms (z in [-58, -29] and [29, 58]) with semicircular end apses.
    for s in [-1.0_f32, 1.0] {
        let (za, zb) = if s < 0.0 {
            (-58.0_f32, -29.0)
        } else {
            (29.0, 58.0)
        };
        for side in [-1.0_f32, 1.0] {
            let x_mid = CROSSING.x + side * 14.5;
            box_solid(
                m,
                TRAVERTINE,
                Vec3::new(x_mid - 1.5, FLOOR_Y, za),
                Vec3::new(x_mid + 1.5, 44.5, zb),
            );
        }
        barrel_vault_z(m, za, zb, CROSSING.x, 13.5, 29.0, 14.5, vault_segs);
        m.collide(
            Vec3::new(CROSSING.x, 44.75, 0.5 * (za + zb)),
            Vec3::new(32.0, 2.5, 29.0),
        );
        let apse_c = Vec2::new(CROSSING.x, s * 58.0);
        let start = if s < 0.0 { PI } else { 0.0 };
        half_dome(m, apse_c, start, [apse_segs, vault_segs]);
        for i in 0..apse_segs {
            let a = start + i as f32 * PI / apse_segs as f32;
            let b = a + PI / apse_segs as f32;
            shell_seg(
                m,
                apse_c,
                [a, b],
                (13.5, 15.5, FLOOR_Y),
                (13.5, 15.5, 44.5),
                TRAVERTINE,
                VAULT_CREAM,
                TRAVERTINE,
                i == 0,
                i + 1 == apse_segs,
                false,
                true,
            );
            if i % 2 == 0 {
                let b_c = (a + PI * 2.0 / apse_segs as f32).min(start + PI);
                shell_collide(
                    m,
                    apse_c,
                    [a, b_c],
                    (13.5, 15.5, FLOOR_Y),
                    (13.5, 15.5, 44.5),
                );
            }
        }
    }
    // West choir (x in [-218, -190]) and semicircular west apse centered at (-218, 0).
    for s in [-1.0_f32, 1.0] {
        let z_mid = s * 14.5;
        box_solid(
            m,
            TRAVERTINE,
            Vec3::new(-218.0, FLOOR_Y, z_mid - 1.5),
            Vec3::new(-190.0, 44.5, z_mid + 1.5),
        );
    }
    barrel_vault_x(m, -218.0, -190.0, 0.0, 13.5, 29.0, 14.5, vault_segs);
    m.collide(Vec3::new(-204.0, 44.75, 0.0), Vec3::new(28.0, 2.5, 32.0));
    let west_c = Vec2::new(-218.0, 0.0);
    half_dome(m, west_c, FRAC_PI_2, [apse_segs, vault_segs]);
    for i in 0..apse_segs {
        let a = FRAC_PI_2 + i as f32 * PI / apse_segs as f32;
        let b = a + PI / apse_segs as f32;
        shell_seg(
            m,
            west_c,
            [a, b],
            (13.5, 15.5, FLOOR_Y),
            (13.5, 15.5, 44.5),
            TRAVERTINE,
            VAULT_CREAM,
            TRAVERTINE,
            i == 0,
            i + 1 == apse_segs,
            false,
            true,
        );
        if i % 2 == 0 {
            let b_c = (a + PI * 2.0 / apse_segs as f32).min(FRAC_PI_2 + PI);
            shell_collide(
                m,
                west_c,
                [a, b_c],
                (13.5, 15.5, FLOOR_Y),
                (13.5, 15.5, 44.5),
            );
        }
    }
    // Era progression: Bernini's Cathedra Petri & glowing Holy Spirit window from 1667+.
    if has_cathedra {
        box_part(
            m,
            GILT_INTERIOR,
            Vec3::new(-230.6, 5.0, -4.5),
            Vec3::new(-228.8, 15.5, 4.5),
        );
        m.glass_part(APSE_GLOW).cuboid(
            Vec3::new(-231.0, 19.5, 0.0),
            Vec3::new(0.4, 7.0, 5.2),
            Quat::IDENTITY,
        );
    }
}

/// Bernini's bronze baldacchino rising 29 m over the Papal Altar beneath the dome.
fn add_baldacchino(m: &mut Model, lod: Lod) {
    let col_sides = if lod == Lod::Full { 10 } else { 6 };
    // Stepped marble altar dais and Papal Altar.
    box_solid(
        m,
        MARBLE_FLOOR,
        Vec3::new(CROSSING.x - 5.5, FLOOR_Y, -5.5),
        Vec3::new(CROSSING.x + 5.5, 2.0, 5.5),
    );
    box_solid(
        m,
        MARBLE_INLAY,
        Vec3::new(CROSSING.x - 2.0, 2.0, -1.4),
        Vec3::new(CROSSING.x + 2.0, 3.6, 1.4),
    );
    // Four Solomonic bronze columns on marble pedestals.
    for sx in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            let p = CROSSING + Vec2::new(sx * 4.6, sz * 4.6);
            box_part(
                m,
                MARBLE_DARK,
                Vec3::new(p.x - 0.85, 2.0, p.y - 0.85),
                Vec3::new(p.x + 0.85, 4.8, p.y + 0.85),
            );
            lathe(
                m.part(BRONZE),
                p,
                &[(0.58, 4.8), (0.52, 12.5), (0.58, 17.5), (0.65, 21.0)],
                col_sides,
                0.0,
            );
            m.collide(Vec3::new(p.x, 11.5, p.y), Vec3::new(1.2, 19.0, 1.2));
        }
    }
    // Cantilevered bronze canopy & scrolled ribs meeting at the gilt globe and cross (y = 29.0).
    box_solid(
        m,
        BRONZE,
        Vec3::new(CROSSING.x - 5.25, 21.0, -5.25),
        Vec3::new(CROSSING.x + 5.25, 23.5, 5.25),
    );
    box_part(
        m,
        GILT_INTERIOR,
        Vec3::new(CROSSING.x - 5.35, 20.95, -5.35),
        Vec3::new(CROSSING.x + 5.35, 21.7, 5.35),
    );
    for sx in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            let p = Vec3::new(CROSSING.x + sx * 4.4, 23.5, sz * 4.4);
            let q = Vec3::new(CROSSING.x + sx * 0.8, 26.8, sz * 0.8);
            super::parts::wire(m.part(BRONZE), p, q, 0.35);
        }
    }
    lathe(
        m.part(GILT_INTERIOR),
        CROSSING,
        &[(0.0, 26.2), (0.75, 26.95), (0.0, 27.7)],
        8,
        0.0,
    );
    box_part(
        m,
        GILT_INTERIOR,
        Vec3::new(CROSSING.x - 0.16, 27.5, -0.16),
        Vec3::new(CROSSING.x + 0.16, 29.0, 0.16),
    );
    box_part(
        m,
        GILT_INTERIOR,
        Vec3::new(CROSSING.x - 0.16, 28.25, -0.55),
        Vec3::new(CROSSING.x + 0.16, 28.55, 0.55),
    );
}
