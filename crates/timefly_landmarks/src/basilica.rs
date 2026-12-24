//! St. Peter's Basilica and its square (landmark plan Task 23): Constantine's basilica, the new
//! basilica's crossing rising inside it, Michelangelo's dome over the finished church, and
//! Bernini's colonnade round the square, each dated on its own (`st_peters`).
//!
//! Model space as [`super::models`]: `+x` along the entry's yaw (from the apse to the square),
//! `+z` across it, `+y` up from the footprint's graded ground. Every part is optional, so one
//! generator draws every stage:
//!
//! - **The old basilica:** a nave with double aisles under timber roofs, its transept and apse,
//!   the atrium before it and the bell tower; the round mausolea beside it (`rotundas_m`).
//! - **The crossing piers** (from 1506): four piers and the arches between them, and the walls
//!   of the new choir to the west.
//! - **The new basilica:** its plan raised to the attic (`body`), the nave's roof, the façade
//!   with its columns and statues, the dome on its drum with ribs and lantern, and the lesser
//!   domes.
//! - **The square:** the colonnade's two arms of four rows of columns under a statue-lined
//!   roof, the straight wings back to the façade, the paving, the obelisk and the fountains.

use crate::prelude::*;

use super::basilica_interior as interior;
use super::models::{GROUND_TOP_M, Lod, Model, jitter};
use super::parts::{block, face, lathe, prism, shell_collide_round, shell_seg};
use crate::geometry::Builder;
use timefly_core::landmarks::params::basilica::{
    Basilica, Body, Colonnade, Dome, Facade, Old, Piers,
};

/// Travertine, its shade and the lead of the roofs and the dome.
const TRAVERTINE: [u8; 3] = [214, 204, 180];
const SHADOW: [u8; 3] = [70, 64, 58];
const LEAD: [u8; 3] = [150, 152, 150];
/// The old basilica's plaster and brick, and its tiled roofs.
const PLASTER: [u8; 3] = [196, 172, 134];
const BRICK: [u8; 3] = [164, 108, 80];
const TILES: [u8; 3] = [152, 90, 66];
/// The square's cobbles, the travertine lines across them and the fountains' water.
const COBBLES: [u8; 3] = [150, 146, 140];
const WATER: [u8; 3] = [92, 122, 132];
/// The obelisk's red granite and the bronze on top.
const GRANITE: [u8; 3] = [168, 120, 100];
const BRONZE: [u8; 3] = [120, 104, 70];

/// How far (m) walls reach below the ground.
const FOOTING_M: f32 = 1.0;
/// Most points in an outline and most items in a list.
const MAX_ITEMS: usize = 200;

/// Whether the parsed parameters are well formed (sizes and orders the types cannot say).
fn valid(b: &Basilica) -> bool {
    b.old.as_ref().is_none_or(old_ok)
        && b.rotundas_m.len() <= MAX_ITEMS
        && b.rotundas_m.iter().all(round_ok)
        && b.piers.as_ref().is_none_or(piers_ok)
        && b.body.as_ref().is_none_or(body_ok)
        && b.facade.as_ref().is_none_or(facade_ok)
        && b.dome.as_ref().is_none_or(dome_ok)
        && b.minor_domes_m.len() <= MAX_ITEMS
        && b.minor_domes_m.iter().all(round_ok)
        && b.colonnade.as_ref().is_none_or(colonnade_ok)
        && square_ok(b)
}

/// Every value finite.
fn fin(v: &[f32]) -> bool {
    v.iter().all(|x| x.is_finite())
}

/// Every value finite and above zero.
fn pos(v: &[f32]) -> bool {
    v.iter().all(|x| x.is_finite() && *x > 0.0)
}

/// A rotunda or lesser dome: `[x, z, radius, base, top]`.
fn round_ok(r: &[f32; 5]) -> bool {
    fin(r) && pos(&r[2..]) && r[3] < r[4]
}

fn old_ok(o: &Old) -> bool {
    fin(&o.nave_m)
        && o.nave_m[0] < o.nave_m[1]
        && pos(&o.width_m)
        && o.width_m[0] < o.width_m[1]
        && pos(&o.nave_h_m)
        && pos(&o.aisle_h_m)
        && o.transept_m
            .is_none_or(|t| fin(&t) && t[0] < t[1] && pos(&t[2..]))
        && o.apse_m.is_none_or(|a| fin(&a) && pos(&a[1..]))
        && o.atrium_m
            .is_none_or(|a| fin(&a) && a[0] < a[1] && pos(&a[2..]))
        && o.tower_m.is_none_or(|t| fin(&t) && pos(&t[2..]))
}

fn piers_ok(p: &Piers) -> bool {
    fin(&p.centre_m)
        && pos(&[p.offset_m, p.side_m, p.spring_m, p.top_m])
        && p.spring_m < p.top_m
        && p.side_m < 2.0 * p.offset_m
        && p.choir_m.is_none_or(|c| fin(&c) && pos(&c[2..]))
}

fn body_ok(y: &Body) -> bool {
    (3..=MAX_ITEMS).contains(&y.outline_m.len())
        && y.outline_m.iter().all(|p| fin(p))
        && y.top_m > 0.0
        && fin(&y.nave_m)
        && y.nave_m[0] < y.nave_m[1]
        && y.nave_m[3] > y.top_m
}

fn facade_ok(f: &Facade) -> bool {
    f.x_m.is_finite() && pos(&[f.half_m, f.depth_m, f.top_m]) && f.statues_m >= 0.0
}

fn dome_ok(d: &Dome) -> bool {
    fin(&d.at_m)
        && pos(&d.drum_m)
        && d.drum_m[1] < d.drum_m[2]
        && (2..=MAX_ITEMS).contains(&d.shell_m.len())
        && d.shell_m.iter().all(|p| pos(p))
        && d.shell_m.windows(2).all(|w| w[1][1] > w[0][1])
        && d.shell_m[0][1] >= d.drum_m[2]
        && pos(&d.lantern_m)
        && d.lantern_m[1] > d.shell_m.last().map_or(0.0, |p| p[1])
        && d.cross_m > d.lantern_m[1]
}

fn colonnade_ok(c: &Colonnade) -> bool {
    c.centres_m.len() <= 4
        && c.centres_m.iter().all(|p| fin(p))
        && pos(&c.radii_m)
        && c.radii_m[0] < c.radii_m[1]
        && c.sweep_deg > 0.0
        && c.sweep_deg < 90.0
        && c.top_m > 3.0
        && c.statues_m >= 0.0
        && c.wings_m.iter().all(|w| fin(w) && w[4] > 0.0)
}

/// The paving, the obelisk and the fountains.
fn square_ok(b: &Basilica) -> bool {
    b.paving_m.is_none_or(|p| fin(&p) && pos(&p[2..]))
        && fin(&b.obelisk_m)
        && pos(&b.obelisk_m[2..])
        && b.fountains_m.iter().all(|f| fin(f) && f[2] > 0.0)
}

fn v3(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

/// A box from `[x0, z0]` to `[x1, z1]`, `y0` to `y1`.
fn boxed(b: &mut Builder, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) {
    block(
        b,
        Vec3::new(x0.min(x1), y0, z0.min(z1)),
        Vec3::new(x0.max(x1), y1, z0.max(z1)),
    );
}

fn collide_box(m: &mut Model, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) {
    let lo = Vec3::new(x0.min(x1), y0, z0.min(z1));
    let hi = Vec3::new(x0.max(x1), y1, z0.max(z1));
    m.collide((lo + hi) / 2.0, hi - lo);
}

/// A gabled roof over `[x0, x1] × [-half, half]` from the eaves `y0` to the ridge `y1`, its
/// ridge along `x` (or along `z` when `across`), with its gable ends.
#[allow(clippy::too_many_arguments)]
fn gable(b: &mut Builder, x0: f32, x1: f32, zc: f32, half: f32, y0: f32, y1: f32, across: bool) {
    let p = |a: f32, s: f32, y: f32| {
        if across {
            Vec3::new(zc + s, y, a)
        } else {
            Vec3::new(a, y, zc + s)
        }
    };
    let (side, end) = if across {
        (Vec3::X, Vec3::Z)
    } else {
        (Vec3::Z, Vec3::X)
    };
    face(
        b,
        &[
            p(x0, -half, y0),
            p(x1, -half, y0),
            p(x1, 0.0, y1),
            p(x0, 0.0, y1),
        ],
        -side + Vec3::Y,
    );
    face(
        b,
        &[
            p(x0, half, y0),
            p(x1, half, y0),
            p(x1, 0.0, y1),
            p(x0, 0.0, y1),
        ],
        side + Vec3::Y,
    );
    face(
        b,
        &[p(x0, -half, y0), p(x0, half, y0), p(x0, 0.0, y1)],
        -end,
    );
    face(b, &[p(x1, -half, y0), p(x1, half, y0), p(x1, 0.0, y1)], end);
}

/// A lean-to roof over `[x0, x1]` from `z_in` (at `y_in`) out to `z_out` (at `y_out`).
fn lean_to(b: &mut Builder, x0: f32, x1: f32, z_in: f32, z_out: f32, y_in: f32, y_out: f32) {
    let towards = Vec3::new(0.0, 1.0, (z_out - z_in).signum());
    face(
        b,
        &[
            Vec3::new(x0, y_in, z_in),
            Vec3::new(x1, y_in, z_in),
            Vec3::new(x1, y_out, z_out),
            Vec3::new(x0, y_out, z_out),
        ],
        towards,
    );
}

fn old_basilica(m: &mut Model, o: &Old, lod: Lod) {
    let [x0, x1] = o.nave_m;
    let [nave, all] = o.width_m;
    let [wall, ridge] = o.nave_h_m;
    let [aisle_in, aisle_out] = o.aisle_h_m;
    let walls = m.part(PLASTER);
    boxed(walls, x0, -nave, x1, nave, -FOOTING_M, wall);
    boxed(walls, x0, -all, x1, all, -FOOTING_M, aisle_out);
    gable(m.part(TILES), x0, x1, 0.0, nave + 0.6, wall, ridge, false);
    for s in [-1.0f32, 1.0] {
        lean_to(
            m.part(TILES),
            x0,
            x1,
            s * nave,
            s * (all + 0.6),
            aisle_in,
            aisle_out,
        );
        // The aisles' roofs meet the clerestory: close the gap under them at both ends.
        for (x, dir) in [(x0, -Vec3::X), (x1, Vec3::X)] {
            face(
                m.part(PLASTER),
                &[
                    Vec3::new(x, aisle_out, s * all),
                    Vec3::new(x, aisle_out, s * nave),
                    Vec3::new(x, aisle_in, s * nave),
                ],
                dir,
            );
        }
    }
    collide_box(m, x0, -all, x1, all, 0.0, wall);
    if lod != Lod::Far {
        // Clerestory windows down both sides, in shadow.
        let n = ((x1 - x0) / 7.0).floor() as usize;
        let shade = m.part(SHADOW);
        for i in 0..n {
            let cx = x0 + 3.5 + 7.0 * i as f32;
            for s in [-1.0f32, 1.0] {
                let z = s * (nave + 0.05);
                face(
                    shade,
                    &[
                        Vec3::new(cx - 1.2, aisle_in + 2.0, z),
                        Vec3::new(cx + 1.2, aisle_in + 2.0, z),
                        Vec3::new(cx + 1.2, wall - 2.5, z),
                        Vec3::new(cx - 1.2, wall - 2.5, z),
                    ],
                    Vec3::Z * s,
                );
                if lod == Lod::Full {
                    // The outer aisles' windows below.
                    let z = s * (all + 0.05);
                    face(
                        shade,
                        &[
                            Vec3::new(cx - 1.0, 4.0, z),
                            Vec3::new(cx + 1.0, 4.0, z),
                            Vec3::new(cx + 1.0, aisle_out - 3.0, z),
                            Vec3::new(cx - 1.0, aisle_out - 3.0, z),
                        ],
                        Vec3::Z * s,
                    );
                }
            }
        }
    }
    if let Some([t0, t1, half, tw, tr]) = o.transept_m {
        boxed(m.part(PLASTER), t0, -half, t1, half, -FOOTING_M, tw);
        gable(
            m.part(TILES),
            -half - 0.6,
            half + 0.6,
            (t0 + t1) / 2.0,
            (t1 - t0) / 2.0 + 0.6,
            tw,
            tr,
            true,
        );
        // The gable roof across: ridge along z, centred on the transept.
        collide_box(m, t0, -half, t1, half, 0.0, tw);
    }
    if let Some([ax, r, h]) = o.apse_m {
        let n = if lod == Lod::Far { 8 } else { 16 };
        lathe(
            m.part(PLASTER),
            Vec2::new(ax, 0.0),
            &[(r, -FOOTING_M), (r, h)],
            n,
            0.0,
        );
        lathe(
            m.part(TILES),
            Vec2::new(ax, 0.0),
            &[(r + 0.4, h), (0.0, h + r * 0.45)],
            n,
            0.0,
        );
    }
    if let Some([a0, a1, half, depth, h]) = o.atrium_m {
        let walls = m.part(PLASTER);
        // Four porticoes round the court, the east one the gatehouse.
        boxed(walls, a0, -half, a1, -half + depth, -FOOTING_M, h);
        boxed(walls, a0, half - depth, a1, half, -FOOTING_M, h);
        boxed(walls, a1 - depth, -half, a1, half, -FOOTING_M, h + 3.0);
        let roof = m.part(TILES);
        for s in [-1.0f32, 1.0] {
            lean_to(
                roof,
                a0,
                a1,
                s * (half - depth - 0.4),
                s * (half + 0.4),
                h - 1.5,
                h,
            );
        }
        gable(
            roof,
            a1 - depth - 0.4,
            a1 + 0.4,
            0.0,
            half + 0.4,
            h + 3.0,
            h + 7.0,
            false,
        );
        collide_box(m, a0, -half, a1, half, 0.0, 2.0);
        if lod != Lod::Far {
            let shade = m.part(SHADOW);
            // The court's portico fronts in shadow.
            for s in [-1.0f32, 1.0] {
                let z = s * (half - depth - 0.05);
                face(
                    shade,
                    &[
                        Vec3::new(a0, 0.0, z),
                        Vec3::new(a1 - depth, 0.0, z),
                        Vec3::new(a1 - depth, h - 2.0, z),
                        Vec3::new(a0, h - 2.0, z),
                    ],
                    -Vec3::Z * s,
                );
            }
            boxed(m.part(SHADOW), a1 + 0.05, -4.0, a1 + 0.1, 4.0, 0.0, h - 1.0);
        }
    }
    if let Some([tx, tz, side, top, spire]) = o.tower_m {
        let h = side / 2.0;
        boxed(
            m.part(BRICK),
            tx - h,
            tz - h,
            tx + h,
            tz + h,
            -FOOTING_M,
            top,
        );
        lathe(
            m.part(TILES),
            Vec2::new(tx, tz),
            &[(h * std::f32::consts::SQRT_2, top), (0.0, top + spire)],
            4,
            std::f32::consts::FRAC_PI_4,
        );
        collide_box(m, tx - h, tz - h, tx + h, tz + h, 0.0, top);
    }
}

fn rotundas(m: &mut Model, list: &[[f32; 5]], lod: Lod) {
    let n = if lod == Lod::Far { 8 } else { 16 };
    for &[x, z, r, wall, top] in list {
        lathe(
            m.part(PLASTER),
            Vec2::new(x, z),
            &[(r, -FOOTING_M), (r, wall)],
            n,
            0.0,
        );
        lathe(
            m.part(TILES),
            Vec2::new(x, z),
            &[(r + 0.5, wall), (0.0, top)],
            n,
            0.0,
        );
        collide_box(m, x - r, z - r, x + r, z + r, 0.0, wall);
    }
}

fn piers(m: &mut Model, p: &Piers, lod: Lod) {
    let [cx, cz] = p.centre_m;
    let (o, h) = (p.offset_m, p.side_m / 2.0);
    let stone = m.part(TRAVERTINE);
    for (sx, sz) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let (x, z) = (cx + sx * o, cz + sz * o);
        boxed(stone, x - h, z - h, x + h, z + h, -FOOTING_M, p.top_m);
    }
    // The four arches between them: the wall over each, from the springing to the top.
    let gap = o - h;
    let stone = m.part(TRAVERTINE);
    for s in [-1.0f32, 1.0] {
        boxed(
            stone,
            cx - gap,
            cz + s * (o - h),
            cx + gap,
            cz + s * (o + h),
            p.spring_m,
            p.top_m,
        );
        boxed(
            stone,
            cx + s * (o - h),
            cz - gap,
            cx + s * (o + h),
            cz + gap,
            p.spring_m,
            p.top_m,
        );
    }
    for (sx, sz) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let (x, z) = (cx + sx * o, cz + sz * o);
        collide_box(m, x - h, z - h, x + h, z + h, 0.0, p.top_m);
    }
    if lod != Lod::Far {
        // The arches' undersides in shade.
        let shade = m.part(SHADOW);
        for s in [-1.0f32, 1.0] {
            boxed(
                shade,
                cx - gap,
                cz + s * (o - h) - 0.05,
                cx + gap,
                cz + s * (o + h) + 0.05,
                p.spring_m - 0.05,
                p.spring_m,
            );
            boxed(
                shade,
                cx + s * (o - h) - 0.05,
                cz - gap,
                cx + s * (o + h) + 0.05,
                cz + gap,
                p.spring_m - 0.05,
                p.spring_m,
            );
        }
    }
    if let Some([x0, x1, half, hgt]) = p.choir_m {
        let brick = m.part(BRICK);
        let t = 4.0;
        for s in [-1.0f32, 1.0] {
            boxed(brick, x0, s * half, x1, s * (half - t), -FOOTING_M, hgt);
        }
        boxed(brick, x0, -half, x0 + t, half, -FOOTING_M, hgt * 0.8);
        collide_box(m, x0, -half, x1, half, 0.0, 3.0);
    }
}

fn body(m: &mut Model, y: &Body, has_cathedra: bool, lod: Lod) {
    let outline: Vec<Vec2> = y.outline_m.iter().map(|&p| Vec2::from(p)).collect();
    let [x0, x1, half, ridge] = y.nave_m;
    if lod != Lod::Far {
        interior::add_exterior_shell(m, &outline, y.top_m);
        gable(m.part(LEAD), x0, x1, 0.0, half, y.top_m, ridge, false);
        interior::add_interior(m, &outline, has_cathedra, lod);
        add_body_windows(m, &outline, y.top_m, lod);
        return;
    }
    prism(m.part(TRAVERTINE), &outline, -FOOTING_M, y.top_m, false);
    // The attic's balustrade and the lead roofs of the arms and the nave.
    let lead = m.part(LEAD);
    gable(lead, x0, x1, 0.0, half, y.top_m, ridge, false);
    let lo = outline
        .iter()
        .copied()
        .reduce(Vec2::min)
        .expect("an outline");
    let hi = outline
        .iter()
        .copied()
        .reduce(Vec2::max)
        .expect("an outline");
    // Colliders: the nave and the cross arms as boxes inside the plan.
    collide_box(m, x0, -half, x1, half, 0.0, ridge);
    collide_box(m, lo.x, lo.y * 0.55, x0, hi.y * 0.55, 0.0, y.top_m);
    collide_box(m, lo.x * 0.5 + x0 * 0.5, lo.y, x0, hi.y, 0.0, y.top_m);
}

fn add_body_windows(m: &mut Model, outline: &[Vec2], top_m: f32, lod: Lod) {
    // Window bays in shade round the attic.
    let shade = m.part(SHADOW);
    let n = outline.len();
    for i in 0..n {
        let (p, q) = (outline[i], outline[(i + 1) % n]);
        let e = q - p;
        if e.length() < 8.0 {
            continue;
        }
        let ccw = (0..n)
            .map(|k| {
                let (a, b) = (outline[k], outline[(k + 1) % n]);
                a.x * b.y - b.x * a.y
            })
            .sum::<f32>()
            > 0.0;
        let out = if ccw {
            Vec2::new(e.y, -e.x)
        } else {
            Vec2::new(-e.y, e.x)
        }
        .normalize();
        let k = (e.length() / 9.0).floor() as usize;
        for j in 0..k {
            let c = p + e * ((j as f32 + 0.5) / k as f32) + out * 0.05;
            let w = e.normalize() * 1.6;
            face(
                shade,
                &[
                    v3(c - w, 12.0),
                    v3(c + w, 12.0),
                    v3(c + w, 22.0),
                    v3(c - w, 22.0),
                ],
                v3(out, 0.0),
            );
            if lod == Lod::Full {
                face(
                    shade,
                    &[
                        v3(c - w * 0.6, top_m - 9.0),
                        v3(c + w * 0.6, top_m - 9.0),
                        v3(c + w * 0.6, top_m - 5.0),
                        v3(c - w * 0.6, top_m - 5.0),
                    ],
                    v3(out, 0.0),
                );
            }
        }
    }
}

fn facade(m: &mut Model, f: &Facade, lod: Lod) {
    let (x, half, top) = (f.x_m, f.half_m, f.top_m);
    if lod == Lod::Far {
        boxed(
            m.part(TRAVERTINE),
            x - f.depth_m,
            -half,
            x,
            half,
            -FOOTING_M,
            top,
        );
        collide_box(m, x - f.depth_m, -half, x, half, 0.0, top);
        return;
    }
    // Hollow portico facade carving three open portals at z = 0, ±14 m (7 m wide × 12 m tall).
    let x0 = x - f.depth_m;
    let stone = m.part(TRAVERTINE);
    boxed(stone, x0, -half, x, -17.5, -FOOTING_M, top);
    boxed(stone, x0, 17.5, x, half, -FOOTING_M, top);
    boxed(stone, x0, -10.5, x, -3.5, -FOOTING_M, 12.65);
    boxed(stone, x0, 3.5, x, 10.5, -FOOTING_M, 12.65);
    boxed(stone, x0, -17.5, x, 17.5, 12.65, top);
    collide_box(m, x0, -half, x, -17.5, 0.0, top);
    collide_box(m, x0, 17.5, x, half, 0.0, top);
    collide_box(m, x0, -10.5, x, -3.5, 0.0, 12.65);
    collide_box(m, x0, 3.5, x, 10.5, 0.0, 12.65);
    collide_box(m, x0, -17.5, x, 17.5, 12.65, top);
    let order = top * 0.62;
    let entab = top * 0.72;
    // The entablature standing proud across the front.
    boxed(m.part(TRAVERTINE), x, -half, x + 1.4, half, order, entab);
    let shade = m.part(SHADOW);
    // Outer blind doors, benediction loggia over the middle bays, and attic windows.
    for k in -2_i32..=2 {
        let z = k as f32 * half / 3.2;
        if k.abs() == 2 {
            boxed(
                shade,
                x + 0.02,
                z - 2.6,
                x + 0.06,
                z + 2.6,
                0.0,
                order * 0.42,
            );
        }
        boxed(
            shade,
            x + 0.02,
            z - 2.2,
            x + 0.06,
            z + 2.2,
            order * 0.58,
            order * 0.88,
        );
        if lod == Lod::Full {
            boxed(
                shade,
                x + 0.02,
                z - 1.4,
                x + 0.06,
                z + 1.4,
                entab + 2.0,
                top - 3.0,
            );
        }
    }
    if lod == Lod::Full {
        let stone = m.part(jitter(TRAVERTINE, 2, 8));
        // Eight giant columns framing the three open portals, pilasters at the ends.
        for z in [-25.5_f32, -19.0, -10.2, -5.2, 5.2, 10.2, 19.0, 25.5] {
            stone.prism(
                Vec3::new(x + 1.6, 0.0, z),
                Vec3::new(x + 1.6, order, z),
                1.4,
            );
        }
        for s in [-1.0f32, 1.0] {
            for k in 0..3 {
                let z = s * (half - 2.0 - k as f32 * 6.5);
                boxed(stone, x, z - 1.3, x + 0.9, z + 1.3, 0.0, order);
            }
        }
        // The pediment over the middle bays.
        let pz = half / 4.0;
        face(
            stone,
            &[
                Vec3::new(x + 1.4, entab, -pz),
                Vec3::new(x + 1.4, entab, pz),
                Vec3::new(x + 1.4, entab + 5.0, 0.0),
            ],
            Vec3::X,
        );
        // The statues along the attic: Christ, John the Baptist and eleven apostles.
        if f.statues_m > 0.0 {
            let b = m.part(jitter(TRAVERTINE, 9, 10));
            for k in 0..13 {
                let z = (k as f32 - 6.0) * half / 9.0;
                b.prism(
                    Vec3::new(x - 1.0, top, z),
                    Vec3::new(x - 1.0, top + f.statues_m, z),
                    0.7,
                );
            }
        }
    }
}

fn dome(m: &mut Model, d: &Dome, lod: Lod) {
    let c = Vec2::from(d.at_m);
    let [r, base, top] = d.drum_m;
    let n = match lod {
        Lod::Full => 48,
        Lod::Mid => 32,
        Lod::Far => 16,
    };
    let [lr, ltop] = d.lantern_m;
    let lb = d.shell_m.last().expect("a shell")[1];
    if lod == Lod::Far {
        lathe(m.part(TRAVERTINE), c, &[(r, base), (r, top)], n, 0.0);
        let shell: Vec<(f32, f32)> = d.shell_m.iter().map(|&[a, b]| (a, b)).collect();
        let mut prof = vec![(r + 0.6, top), shell[0]];
        prof.extend_from_slice(&shell[1..]);
        lathe(m.part(LEAD), c, &prof, n, 0.0);
    } else {
        add_hollow_drum_and_cupola(m, c, d, lod);
    }
    lathe(
        m.part(TRAVERTINE),
        c,
        &[(lr, lb), (lr, ltop - lr * 0.8), (lr * 0.3, ltop)],
        n / 2,
        0.0,
    );
    // Ball and cross.
    let bronze = m.part(BRONZE);
    let ball = ltop + (d.cross_m - ltop) * 0.3;
    lathe(
        bronze,
        c,
        &[
            (0.01, ltop),
            (1.2, ltop + 0.8),
            (1.2, ball),
            (0.01, ball + 0.8),
        ],
        8,
        0.0,
    );
    block(
        bronze,
        Vec3::new(c.x - 0.25, ball + 0.8, c.y - 0.25),
        Vec3::new(c.x + 0.25, d.cross_m, c.y + 0.25),
    );
    let arm = ball + 0.8 + (d.cross_m - ball - 0.8) * 0.65;
    block(
        bronze,
        Vec3::new(c.x - 0.25, arm - 0.25, c.y - 1.3),
        Vec3::new(c.x + 0.25, arm + 0.25, c.y + 1.3),
    );
    if lod != Lod::Far {
        add_dome_ribs_and_buttresses(m, c, d, lod);
        collide_box(m, c.x - lr, c.y - lr, c.x + lr, c.y + lr, lb, ltop);
        return;
    }
    let span = r + 2.0;
    let mut y = base;
    // Stacked boxes for the solid far drum and shell.
    while y < lb {
        let rad = if y < top {
            span
        } else {
            radius_at(&d.shell_m, y)
        } * 0.85;
        let step = 8.0f32.min(lb - y);
        collide_box(m, c.x - rad, c.y - rad, c.x + rad, c.y + rad, y, y + step);
        y += step;
    }
}

fn add_hollow_drum_and_cupola(m: &mut Model, c: Vec2, d: &Dome, lod: Lod) {
    let [r, base, top] = d.drum_m;
    let segs = if lod == Lod::Full { 32 } else { 20 };
    let r_in = 21.5_f32;
    for i in 0..segs {
        let a = i as f32 * std::f32::consts::TAU / segs as f32;
        let b = (i + 1) as f32 * std::f32::consts::TAU / segs as f32;
        shell_seg(
            m,
            c,
            [a, b],
            (r_in, r, base),
            (r_in, r, top),
            TRAVERTINE,
            interior::DOME_MOSAIC,
            TRAVERTINE,
            false,
            false,
            true,
            true,
        );
    }
    let drawn = std::f32::consts::TAU / segs as f32;
    for i in 0..16 {
        let a = i as f32 * std::f32::consts::TAU / 16.0;
        let b = (i + 1) as f32 * std::f32::consts::TAU / 16.0;
        shell_collide_round(m, c, [a, b], (r_in, r, base), (r_in, r, top), drawn);
    }
    // Hollow cupola shell following the surveyed profile stations up to the lantern oculus.
    let shell = &d.shell_m;
    for i in 0..segs {
        let a = i as f32 * std::f32::consts::TAU / segs as f32;
        let b = (i + 1) as f32 * std::f32::consts::TAU / segs as f32;
        for (j, w) in shell.windows(2).enumerate() {
            let ([r0, y0], [r1, y1]) = (w[0], w[1]);
            let ri0 = (r0 - 4.0).max(4.5);
            let ri1 = (r1 - 4.0).max(4.5);
            shell_seg(
                m,
                c,
                [a, b],
                (ri0, r0, y0),
                (ri1, r1, y1),
                LEAD,
                interior::DOME_MOSAIC,
                TRAVERTINE,
                false,
                false,
                j == 0,
                j + 2 == shell.len(),
            );
        }
    }
    // 16 radial × per-band shell colliders (128 total) that lean with the cupola's curve.
    for i in 0..16 {
        let a = i as f32 * std::f32::consts::TAU / 16.0;
        let b = (i + 1) as f32 * std::f32::consts::TAU / 16.0;
        for w in shell.windows(2) {
            let ([r0, y0], [r1, y1]) = (w[0], w[1]);
            let s0 = ((r0 - 4.0).max(4.5), r0, y0);
            let s1 = ((r1 - 4.0).max(4.5), r1, y1);
            shell_collide_round(m, c, [a, b], s0, s1, drawn);
        }
    }
}

fn add_dome_ribs_and_buttresses(m: &mut Model, c: Vec2, d: &Dome, lod: Lod) {
    let [r, base, top] = d.drum_m;
    // Sixteen ribs up the shell, and the paired columns round the drum between its windows.
    let ribs = m.part(jitter(LEAD, 4, 14));
    for k in 0..16 {
        let t = std::f32::consts::TAU * k as f32 / 16.0;
        let dir = Vec2::new(t.cos(), t.sin());
        let side = Vec2::new(-dir.y, dir.x) * 0.7;
        for w in d.shell_m.windows(2) {
            let ([r0, y0], [r1, y1]) = (w[0], w[1]);
            let (p0, p1) = (c + dir * (r0 + 0.5), c + dir * (r1 + 0.5));
            face(
                ribs,
                &[
                    v3(p0 - side, y0),
                    v3(p0 + side, y0),
                    v3(p1 + side, y1),
                    v3(p1 - side, y1),
                ],
                v3(dir, 0.0) * (y1 - y0) + Vec3::Y * (r0 - r1),
            );
        }
    }
    for k in 0..16 {
        let t = std::f32::consts::TAU * (k as f32 + 0.5) / 16.0;
        let dir = Vec2::new(t.cos(), t.sin());
        let p = c + dir * (r + 1.0);
        let side = Vec2::new(-dir.y, dir.x);
        let s = m.part(TRAVERTINE);
        if lod == Lod::Full {
            for o in [-1.0f32, 1.0] {
                s.prism(
                    v3(p + side * o * 1.3, base),
                    v3(p + side * o * 1.3, top - 3.0),
                    0.8,
                );
            }
        } else {
            block(
                s,
                v3(p - side * 2.0 - dir * 1.0, base),
                v3(p + side * 2.0 + dir * 1.0, top - 3.0),
            );
        }
        let t2 = std::f32::consts::TAU * k as f32 / 16.0;
        let wdir = Vec2::new(t2.cos(), t2.sin());
        let y0 = base + (top - base) * 0.25;
        let y1 = base + (top - base) * 0.7;
        for (rad, _sign) in [(r + 0.05, 1.0_f32), (21.45, -1.0)] {
            let wp = c + wdir * rad;
            let mut win = Model::default();
            win.glass_part(interior::WINDOW_GLASS).cuboid(
                Vec3::Y * ((y0 + y1) / 2.0),
                Vec3::new(0.18, y1 - y0, 3.6),
                Quat::IDENTITY,
            );
            m.extend_placed(win, wp, t2);
        }
    }
}

/// The shell's radius at the height `y`.
fn radius_at(shell: &[[f32; 2]], y: f32) -> f32 {
    for w in shell.windows(2) {
        let ([r0, y0], [r1, y1]) = (w[0], w[1]);
        if (y0..=y1).contains(&y) {
            return r0 + (r1 - r0) * (y - y0) / (y1 - y0).max(1e-3);
        }
    }
    shell.last().map_or(0.0, |p| p[0])
}

fn minor_domes(m: &mut Model, list: &[[f32; 5]], lod: Lod) {
    let n = if lod == Lod::Far { 12 } else { 24 };
    for &[x, z, r, base, top] in list {
        let c = Vec2::new(x, z);
        let h = top - base;
        let drum = base + h * 0.3;
        lathe(m.part(TRAVERTINE), c, &[(r, base), (r, drum)], n, 0.0);
        let shell: Vec<(f32, f32)> = (0..=6)
            .map(|k| {
                let a = std::f32::consts::FRAC_PI_2 * k as f32 / 6.0;
                ((r - 0.4) * a.cos().max(0.25), drum + h * 0.45 * a.sin())
            })
            .collect();
        lathe(m.part(LEAD), c, &shell, n, 0.0);
        let lb = drum + h * 0.45;
        lathe(
            m.part(TRAVERTINE),
            c,
            &[(r * 0.22, lb), (r * 0.22, top - 2.0), (0.01, top)],
            8,
            0.0,
        );
        collide_box(m, x - r, z - r, x + r, z + r, base, lb);
    }
}

/// The point at `r` from an arm's centre, `theta` (radians) round from the direction away
/// from the axis.
fn arm_at(c: Vec2, r: f32, theta: f32) -> Vec2 {
    let away = if c.y >= 0.0 { 1.0 } else { -1.0 };
    c + Vec2::new(theta.sin(), away * theta.cos()) * r
}

fn colonnade(m: &mut Model, c: &Colonnade, lod: Lod) {
    let [r0, r1] = c.radii_m;
    let sweep = c.sweep_deg.to_radians();
    let segs = match lod {
        Lod::Full => 48,
        Lod::Mid => 24,
        Lod::Far => 12,
    };
    let entab = c.top_m - 3.2;
    for &centre in &c.centres_m {
        let centre = Vec2::from(centre);
        let th = |i: usize| -sweep + 2.0 * sweep * i as f32 / segs as f32;
        for i in 0..segs {
            let (ta, tb) = (th(i), th(i + 1));
            let (ia, ib) = (arm_at(centre, r0, ta), arm_at(centre, r0, tb));
            let (oa, ob) = (arm_at(centre, r1, ta), arm_at(centre, r1, tb));
            let away = v3((oa + ob) / 2.0 - (ia + ib) / 2.0, 0.0).normalize();
            let roof = m.part(TRAVERTINE);
            // The entablature and roof: its top, its inner and outer faces.
            face(
                roof,
                &[
                    v3(ia, c.top_m),
                    v3(ib, c.top_m),
                    v3(ob, c.top_m),
                    v3(oa, c.top_m),
                ],
                Vec3::Y,
            );
            face(
                roof,
                &[
                    v3(ia, entab),
                    v3(ib, entab),
                    v3(ib, c.top_m),
                    v3(ia, c.top_m),
                ],
                -away,
            );
            face(
                roof,
                &[
                    v3(oa, entab),
                    v3(ob, entab),
                    v3(ob, c.top_m),
                    v3(oa, c.top_m),
                ],
                away,
            );
            face(
                m.part(SHADOW),
                &[v3(ia, entab), v3(ib, entab), v3(ob, entab), v3(oa, entab)],
                -Vec3::Y,
            );
            let lo = ia.min(ib).min(oa).min(ob);
            let hi = ia.max(ib).max(oa).max(ob);
            if i % 2 == 0 {
                collide_box(m, lo.x, lo.y, hi.x, hi.y, 0.0, c.top_m);
            }
            if lod != Lod::Full {
                // From afar the rows of columns read as a shaded band.
                let (ma, mb) = (
                    arm_at(centre, (r0 + r1) / 2.0, ta),
                    arm_at(centre, (r0 + r1) / 2.0, tb),
                );
                let b = m.part(SHADOW);
                b.add(
                    &[v3(ma, 0.0), v3(mb, 0.0), v3(mb, entab), v3(ma, entab)],
                    &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]],
                );
                let stone = m.part(jitter(TRAVERTINE, 6, 10));
                face(
                    stone,
                    &[v3(ia, 0.0), v3(ib, 0.0), v3(ib, entab), v3(ia, entab)],
                    -away,
                );
                face(
                    stone,
                    &[v3(oa, 0.0), v3(ob, 0.0), v3(ob, entab), v3(oa, entab)],
                    away,
                );
                let shade = m.part(SHADOW);
                for (pa, pb, dir) in [(ia, ib, -away), (oa, ob, away)] {
                    let (q0, q1) = (pa.lerp(pb, 0.15), pa.lerp(pb, 0.85));
                    let d = Vec2::new(dir.x, dir.z) * 0.05;
                    face(
                        shade,
                        &[
                            v3(q0 + d, 0.0),
                            v3(q1 + d, 0.0),
                            v3(q1 + d, entab - 1.0),
                            v3(q0 + d, entab - 1.0),
                        ],
                        dir,
                    );
                }
            }
        }
        if lod == Lod::Full {
            // Four rows of columns.
            let stone = m.part(TRAVERTINE);
            for row in 0..4 {
                let r = r0 + 1.4 + (r1 - r0 - 2.8) * row as f32 / 3.0;
                let n = ((2.0 * sweep * r) / 3.6).floor() as usize;
                for k in 0..=n {
                    let t = -sweep + 2.0 * sweep * k as f32 / n as f32;
                    let p = arm_at(centre, r, t);
                    stone.prism(v3(p, 0.0), v3(p, entab), 0.75);
                }
            }
            // The statues along the balustrade.
            let statues = m.part(jitter(TRAVERTINE, 11, 12));
            let rs = r0 + 0.8;
            let n = ((2.0 * sweep * rs) / 3.0).floor() as usize;
            for k in 0..=n {
                let t = -sweep + 2.0 * sweep * k as f32 / n as f32;
                let p = arm_at(centre, rs, t);
                statues.prism(v3(p, c.top_m), v3(p, c.top_m + c.statues_m), 0.45);
            }
        }
        if lod != Lod::Far {
            // The pavilions at each arm's ends.
            for t in [-sweep, sweep] {
                let (p, q) = (arm_at(centre, r0 - 1.0, t), arm_at(centre, r1 + 1.0, t));
                let along = (q - p).normalize();
                let side = Vec2::new(-along.y, along.x) * 6.0;
                let pts = [p - side, p + side, q + side, q - side];
                prism(m.part(TRAVERTINE), &pts, -FOOTING_M, c.top_m + 1.5, false);
            }
        }
    }
    for &[x0, z0, x1, z1, w] in &c.wings_m {
        let away = if (z0 + z1) >= 0.0 { 1.0 } else { -1.0 };
        let pts = [
            Vec2::new(x0, z0),
            Vec2::new(x1, z1),
            Vec2::new(x1, z1 + away * w),
            Vec2::new(x0, z0 + away * w),
        ];
        prism(m.part(TRAVERTINE), &pts, -FOOTING_M, c.top_m, false);
        let lo = pts.iter().copied().reduce(Vec2::min).expect("points");
        let hi = pts.iter().copied().reduce(Vec2::max).expect("points");
        collide_box(m, lo.x, lo.y, hi.x, hi.y, 0.0, c.top_m);
        if lod != Lod::Far {
            let len = Vec2::new(x1 - x0, z1 - z0).length();
            let n = (len / 6.0).floor() as usize;
            let shade = m.part(SHADOW);
            for k in 0..n {
                let u0 = (k as f32 + 0.2) / n as f32;
                let u1 = (k as f32 + 0.8) / n as f32;
                let p0 =
                    Vec2::new(x0, z0).lerp(Vec2::new(x1, z1), u0) - Vec2::new(0.0, away * 0.05);
                let p1 =
                    Vec2::new(x0, z0).lerp(Vec2::new(x1, z1), u1) - Vec2::new(0.0, away * 0.05);
                face(
                    shade,
                    &[
                        v3(p0, 2.0),
                        v3(p1, 2.0),
                        v3(p1, c.top_m * 0.55),
                        v3(p0, c.top_m * 0.55),
                    ],
                    Vec3::new(0.0, 0.0, -away),
                );
            }
        }
    }
}

fn paving(m: &mut Model, [x, z, hx, hz]: [f32; 4], centre: Vec2, lod: Lod) {
    let n = match lod {
        Lod::Full => 64,
        Lod::Mid => 32,
        Lod::Far => 16,
    };
    let ring: Vec<Vec3> = (0..n)
        .map(|k| {
            let t = std::f32::consts::TAU * k as f32 / n as f32;
            Vec3::new(x + hx * t.cos(), GROUND_TOP_M, z + hz * t.sin())
        })
        .collect();
    let mut pts = vec![Vec3::new(x, GROUND_TOP_M, z)];
    pts.extend(ring.iter().copied());
    let tris: Vec<[usize; 3]> = (0..n).map(|k| [0, 1 + (k + 1) % n, 1 + k]).collect();
    m.part(COBBLES).add(&pts, &tris);
    if lod == Lod::Full {
        // The travertine rays from the obelisk to the rim.
        let b = m.part(TRAVERTINE);
        for k in 0..16 {
            let t = std::f32::consts::TAU * k as f32 / 16.0;
            let end = Vec2::new(x + hx * t.cos(), z + hz * t.sin());
            let dir = (end - centre).normalize_or_zero();
            let side = Vec2::new(-dir.y, dir.x) * 0.4;
            face(
                b,
                &[
                    v3(centre - side, GROUND_TOP_M + 0.04),
                    v3(centre + side, GROUND_TOP_M + 0.04),
                    v3(end + side, GROUND_TOP_M + 0.04),
                    v3(end - side, GROUND_TOP_M + 0.04),
                ],
                Vec3::Y,
            );
        }
    }
}

fn obelisk(m: &mut Model, [x, z, ped, shaft]: [f32; 4], lod: Lod) {
    let c = Vec2::new(x, z);
    let q = std::f32::consts::FRAC_PI_4;
    let s2 = std::f32::consts::SQRT_2;
    lathe(
        m.part(GRANITE),
        c,
        &[
            (4.0 * s2, -FOOTING_M),
            (4.0 * s2, 1.0),
            (3.0 * s2, 1.0),
            (2.6 * s2, ped),
        ],
        4,
        q,
    );
    let tip = ped + shaft;
    lathe(
        m.part(GRANITE),
        c,
        &[(1.4 * s2, ped), (0.95 * s2, tip - 1.4), (0.01, tip)],
        4,
        q,
    );
    if lod != Lod::Far {
        let b = m.part(BRONZE);
        block(
            b,
            Vec3::new(x - 0.2, tip, z - 0.2),
            Vec3::new(x + 0.2, tip + 4.0, z + 0.2),
        );
        block(
            b,
            Vec3::new(x - 0.2, tip + 2.6, z - 1.0),
            Vec3::new(x + 0.2, tip + 3.0, z + 1.0),
        );
    }
    collide_box(m, x - 3.0, z - 3.0, x + 3.0, z + 3.0, 0.0, tip);
}

fn fountains(m: &mut Model, list: &[[f32; 3]], lod: Lod) {
    let n = if lod == Lod::Far { 8 } else { 24 };
    for &[x, z, r] in list {
        let c = Vec2::new(x, z);
        lathe(
            m.part(TRAVERTINE),
            c,
            &[(r, -FOOTING_M), (r, 0.9), (r - 0.4, 0.9)],
            n,
            0.0,
        );
        lathe(m.part(WATER), c, &[(r - 0.4, 0.7), (0.01, 0.7)], n, 0.0);
        if lod != Lod::Far {
            lathe(
                m.part(TRAVERTINE),
                c,
                &[
                    (1.0, 0.7),
                    (0.8, 4.0),
                    (r * 0.55, 4.3),
                    (r * 0.55, 4.9),
                    (0.7, 5.2),
                    (0.5, 7.0),
                    (1.6, 7.4),
                    (0.01, 7.8),
                ],
                n,
                0.0,
            );
        }
        collide_box(m, x - r, z - r, x + r, z + r, 0.0, 5.0);
    }
}

/// St. Peter's for `params` (module docs), or `None` if they don't describe it.
pub fn st_peters(b: &Basilica, lod: Lod) -> Option<Model> {
    if !valid(b) {
        return None;
    }
    let mut m = Model::default();
    if let Some(p) = &b.paving_m {
        paving(&mut m, *p, Vec2::new(b.obelisk_m[0], b.obelisk_m[1]), lod);
    }
    if let Some(o) = &b.old {
        old_basilica(&mut m, o, lod);
    }
    rotundas(&mut m, &b.rotundas_m, lod);
    if let Some(p) = &b.piers {
        piers(&mut m, p, lod);
    }
    if let Some(y) = &b.body {
        body(&mut m, y, b.colonnade.is_some(), lod);
    }
    if let Some(f) = &b.facade {
        facade(&mut m, f, lod);
    }
    if let Some(d) = &b.dome {
        dome(&mut m, d, lod);
    }
    minor_domes(&mut m, &b.minor_domes_m, lod);
    if let Some(c) = &b.colonnade {
        colonnade(&mut m, c, lod);
    }
    obelisk(&mut m, b.obelisk_m, lod);
    fountains(&mut m, &b.fountains_m, lod);
    m.batch_flat_parts();
    Some(m)
}

#[cfg(test)]
#[path = "basilica_tests.rs"]
mod tests;
