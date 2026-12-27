//! The Basílica de la Sagrada Família (landmark plan Task 24, rank 29): Gaudí's church in
//! Barcelona as it rose from the crypt of 1882 to the Tower of Jesus Christ of 2026
//! (`sagrada_familia`).
//!
//! Model space as [`super::models`]: `+x` along the nave from the apse toward the Glory façade,
//! `+z` across it toward the Passion façade (the Nativity façade at `-z`), `+y` up from the
//! footprint's graded ground; the origin is the crossing, under the Tower of Jesus Christ.
//!
//! A stage lists what stands, each part optional:
//!
//! - **The apse** (`apse`): a half disc behind the crossing, its walls to `wall_m` with a
//!   pinnacle over each of its chapels, and from 2010 its vault's roof rising to `roof_m`.
//! - **The nave and the transept** (`nave`, `transept`): rectangles to their aisles' height,
//!   the central nave's clerestory and a ridged roof over it once vaulted; while they rise, only
//!   their outer walls (`open`).
//! - **The crossing** (`crossing_m`): the stepped mass round the central towers, as
//!   `[top, half]` pairs from the foot up.
//! - **The façades** (`facades`): a porch across a transept's end with its portals, and a
//!   gable over it (the Nativity's cypress, the Passion's pediment).
//! - **The towers** (`towers`): the twelve apostles' bell towers (a shaft, a parabolic spire,
//!   a mosaic pinnacle), the four Evangelists', the Virgin Mary's under its star and Jesus
//!   Christ's under its cross, each at its surveyed foot; a tower still rising stands to
//!   `built_m`, cut flat, without its pinnacle.

use crate::prelude::*;

use super::gaudi_interior as interior;
use super::models::{Lod, Model, jitter};
use super::parts::{block, face, lathe, prism};
use crate::geometry::Builder;
use timefly_core::landmarks::params::gaudi::{Apse, Body, Church, Facade, Kind, Stone, Tower};

/// The Nativity's Montjuïc sandstone, darkened by a century of the city's air; the Passion's
/// paler stone; the nave's and the central towers' new stone.
const NATIVITY: [u8; 3] = [146, 124, 98];
const PASSION: [u8; 3] = [192, 178, 152];
const NEW_STONE: [u8; 3] = [212, 202, 182];
/// The central towers' cladding of pale ceramic and stone, and the glass of the star and the
/// cross.
const CERAMIC: [u8; 3] = [226, 226, 222];
const GLASS: [u8; 3] = [236, 240, 246];
/// The pinnacles' Venetian mosaic: red, gold and white.
const MOSAIC: [[u8; 3]; 3] = [[176, 54, 46], [214, 168, 62], [236, 232, 222]];
/// The shadow in a portal.
const VOID: [u8; 3] = [58, 50, 44];

/// How far (m) walls reach below the ground.
const FOOTING_M: f32 = 1.0;
/// The outer walls of a nave still rising, and a pinnacle's radius over the apse (m).
const OPEN_WALL_M: f32 = 2.0;
const APSE_PINNACLE_M: [f32; 2] = [1.6, 12.0];
/// The central nave's half width (m): the outer aisles stand lower either side of it.
const NAVE_HALF_M: f32 = 7.5;

/// How a material is drawn.
trait Look {
    fn colour(self) -> [u8; 3];
}

impl Look for Stone {
    fn colour(self) -> [u8; 3] {
        match self {
            Stone::Nativity => NATIVITY,
            Stone::Passion => PASSION,
            Stone::New => NEW_STONE,
        }
    }
}

/// Whether the parsed parameters are well formed (sizes and orders the types cannot say).
fn valid(c: &Church) -> bool {
    let ok = |v: f32| v.is_finite() && v > 0.0;
    let body_ok = |b: &Body| {
        b.x_m[0] < b.x_m[1]
            && b.x_m.iter().all(|v| v.is_finite())
            && ok(b.half_m)
            && ok(b.wall_m)
            && b.clerestory_m
                .is_none_or(|[c, r]| ok(c) && c >= b.wall_m && r >= c)
    };

    c.apse.as_ref().is_none_or(|a| {
        a.centre_x_m.is_finite()
            && ok(a.radius_m)
            && ok(a.wall_m)
            && (1..=16).contains(&a.chapels)
            && a.roof_m.is_none_or(|r| r >= a.wall_m)
    }) && c.nave.as_ref().is_none_or(body_ok)
        && c.transept.as_ref().is_none_or(body_ok)
        && c.crossing_m
            .windows(2)
            .all(|w| w[1][0] > w[0][0] && w[1][1] <= w[0][1])
        && c.crossing_m.iter().all(|&[y, h]| ok(y) && ok(h))
        && c.facades.iter().all(|f| {
            f.z_m.is_finite()
                && f.x_m[0] < f.x_m[1]
                && ok(f.depth_m)
                && ok(f.porch_m)
                && f.gable_m >= f.porch_m
        })
        && c.towers.iter().all(|t| {
            t.at_m.iter().all(|v| v.is_finite())
                && ok(t.radius_m)
                && ok(t.top_m)
                && t.built_m.is_none_or(|b| ok(b) && b < t.top_m)
        })
}

/// The ring of `n` sides used for a lathe at each level of detail.
fn sides(lod: Lod, full: usize) -> usize {
    match lod {
        Lod::Full => full,
        Lod::Mid => (full / 2).max(6),
        Lod::Far => 4,
    }
}

/// A tower's profile, `(radius, height)` from its foot, and where its stone ends and its
/// pinnacle (mosaic, star or cross) begins.
fn profile(t: &Tower) -> (Vec<(f32, f32)>, f32) {
    let (r, h) = (t.radius_m, t.top_m);
    match t.kind {
        // A shaft pierced by its louvres, then Gaudí's parabolic spire, then the mitre.
        Kind::Apostle => (
            vec![
                (r, -FOOTING_M),
                (r, 0.45 * h),
                (0.9 * r, 0.6 * h),
                (0.7 * r, 0.7 * h),
                (0.45 * r, 0.78 * h),
                (0.3 * r, 0.82 * h),
            ],
            0.82 * h,
        ),
        Kind::Evangelist => (
            vec![
                (r, -FOOTING_M),
                (r, 0.66 * h),
                (0.75 * r, 0.8 * h),
                (0.45 * r, 0.88 * h),
                (0.3 * r, 0.91 * h),
            ],
            0.91 * h,
        ),
        // Under the twelve-pointed star of glass, 7.5 m across.
        Kind::Mary => (
            vec![
                (r, -FOOTING_M),
                (r, 0.6 * h),
                (0.75 * r, 0.8 * h),
                (0.4 * r, 0.9 * h),
                (0.15 * r, h - 7.5),
            ],
            h - 7.5,
        ),
        // The surveyed taper from the crossing's mass to the cross's foot, 17 m under the top.
        Kind::Jesus => (
            vec![
                (r, -FOOTING_M),
                (r, h - 62.5),
                (0.93 * r, h - 52.5),
                (0.86 * r, h - 42.5),
                (0.74 * r, h - 32.5),
                (0.59 * r, h - 22.5),
                (0.2 * r, h - 17.0),
            ],
            h - 17.0,
        ),
    }
}

fn tower(m: &mut Model, t: &Tower, lod: Lod, seed: u32, foot: f32) {
    let c = Vec2::from(t.at_m);
    let (mut prof, stone_top) = profile(t);
    // Over a hollow church a tower stands on the vault under it.
    prof[0].1 = foot;
    let base = foot.max(0.0);
    let n = match t.kind {
        Kind::Apostle | Kind::Evangelist => sides(lod, 12),
        Kind::Mary | Kind::Jesus => sides(lod, 12),
    };
    let colour = match t.kind {
        Kind::Mary | Kind::Jesus => CERAMIC,
        _ => t.stone.colour(),
    };
    if let Some(b) = t.built_m {
        // Rising: the profile cut at its height, capped.
        let r_at = |y: f32| {
            prof.windows(2)
                .find(|w| w[0].1 <= y && y <= w[1].1)
                .map(|w| {
                    let s = (y - w[0].1) / (w[1].1 - w[0].1).max(1e-3);
                    w[0].0 + (w[1].0 - w[0].0) * s
                })
                .unwrap_or(prof.last().map_or(0.0, |p| p.0))
        };
        let cut = b.min(stone_top);
        let r = r_at(cut);
        prof.retain(|p| p.1 < cut);
        prof.push((r, cut));
        lathe(m.part(colour), c, &prof, n, 0.0);
        m.collide(
            Vec3::new(c.x, (base + cut) / 2.0, c.y),
            Vec3::new(2.0 * t.radius_m, cut - base, 2.0 * t.radius_m),
        );
        return;
    }
    lathe(m.part(colour), c, &prof, n, 0.0);
    let top = t.top_m;
    let foot_r = prof.last().map_or(0.5, |p| p.0.max(0.5));
    match t.kind {
        Kind::Apostle => {
            // The bishop's mitre: a swelling of mosaic, its colours by tower.
            let tint = jitter(MOSAIC[seed as usize % 3], seed, 6);
            let h = top - stone_top;
            lathe(
                m.part(tint),
                c,
                &[
                    (foot_r, stone_top),
                    (1.9 * foot_r, stone_top + 0.3 * h),
                    (1.6 * foot_r, stone_top + 0.6 * h),
                    (0.6 * foot_r, stone_top + 0.85 * h),
                    (0.0, top),
                ],
                sides(lod, 8),
                0.3,
            );
        }
        Kind::Evangelist => {
            // The symbol on a ball of gold mosaic.
            let h = top - stone_top;
            lathe(
                m.part(MOSAIC[1]),
                c,
                &[
                    (foot_r, stone_top),
                    (2.2 * foot_r, stone_top + 0.45 * h),
                    (1.2 * foot_r, stone_top + 0.8 * h),
                    (0.0, top),
                ],
                sides(lod, 8),
                0.0,
            );
        }
        Kind::Mary => {
            // The star: a double cone of glass, 7.5 m across.
            let y = top - 3.75;
            lathe(
                m.part(GLASS),
                c,
                &[(0.0, top - 7.5), (3.75, y), (0.0, top)],
                sides(lod, 12),
                0.0,
            );
        }
        Kind::Jesus => cross(m.part(GLASS), c, stone_top, top),
    }
    m.collide(
        Vec3::new(c.x, (base + top) / 2.0, c.y),
        Vec3::new(2.0 * t.radius_m, top - base, 2.0 * t.radius_m),
    );
}

/// The four-armed cross of glass and white ceramic on the Tower of Jesus Christ: a shaft
/// from `y0` to `y1` (17 m) and arms 13.5 m across both ways, two thirds of the way up.
fn cross(b: &mut Builder, c: Vec2, y0: f32, y1: f32) {
    let w = 1.25;
    let arm = 6.75;
    let at = y0 + 0.66 * (y1 - y0);
    block(
        b,
        Vec3::new(c.x - w, y0, c.y - w),
        Vec3::new(c.x + w, y1, c.y + w),
    );
    block(
        b,
        Vec3::new(c.x - arm, at - w, c.y - w),
        Vec3::new(c.x + arm, at + w, c.y + w),
    );
    block(
        b,
        Vec3::new(c.x - w, at - w, c.y - arm),
        Vec3::new(c.x + w, at + w, c.y + arm),
    );
}

fn apse(m: &mut Model, a: &Apse, lod: Lod, hollow: bool) {
    let n = sides(lod, 24);
    let c = Vec2::new(a.centre_x_m, 0.0);
    // The half disc behind the centre, closed along it.
    let mut outline: Vec<Vec2> = (0..=n)
        .map(|k| {
            let t = std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * k as f32 / n as f32;
            c + Vec2::new(t.cos(), t.sin()) * a.radius_m
        })
        .collect();
    outline.reverse();
    if hollow {
        interior::apse(m, a, lod, a.stone.colour());
    } else {
        prism(
            m.part(a.stone.colour()),
            &outline,
            -FOOTING_M,
            a.wall_m,
            false,
        );
    }
    if let Some(roof) = a.roof_m {
        // The vault's roof: a half cone from the walls' top to the roof's peak at the centre.
        let b = m.part(NEW_STONE);
        let apex = Vec3::new(c.x, roof, c.y);
        for w in outline.windows(2) {
            let (p, q) = (w[0], w[1]);
            let out = ((p + q) / 2.0 - c).extend(0.0);
            face(
                b,
                &[
                    Vec3::new(p.x, a.wall_m, p.y),
                    Vec3::new(q.x, a.wall_m, q.y),
                    apex,
                ],
                Vec3::new(out.x, a.radius_m / (roof - a.wall_m).max(1.0), out.y),
            );
        }
        // The flat end facing the crossing, under the roof's half cone.
        let top = Vec3::new(c.x, roof, c.y);
        let (p, q) = (outline[0], outline[outline.len() - 1]);
        face(
            b,
            &[
                Vec3::new(p.x, a.wall_m, p.y),
                Vec3::new(q.x, a.wall_m, q.y),
                top,
            ],
            Vec3::X,
        );
    }
    {
        // A pinnacle over each chapel.
        let [r, h] = APSE_PINNACLE_M;
        for k in 0..a.chapels {
            let t = std::f32::consts::FRAC_PI_2
                + std::f32::consts::PI * (k as f32 + 0.5) / a.chapels as f32;
            // Over a hollow apse the pinnacles stand on the wall's outer face, clear of the
            // half dome inside.
            let at = if hollow { a.radius_m } else { a.radius_m - r };
            let p = c + Vec2::new(t.cos(), t.sin()) * at;
            lathe(
                m.part(a.stone.colour()),
                p,
                &[
                    (r, a.wall_m - 1.0),
                    (r, a.wall_m + 0.4 * h),
                    (0.0, a.wall_m + h),
                ],
                sides(lod, 6),
                0.0,
            );
        }
    }
    if !hollow {
        m.collide(
            Vec3::new(c.x - a.radius_m / 2.0, a.wall_m / 2.0, 0.0),
            Vec3::new(a.radius_m, a.wall_m, 2.0 * a.radius_m),
        );
    }
}

/// A nave or the transept: `along_x` runs its length along the axis, else across it.
fn body(m: &mut Model, b: &Body, along_x: bool) {
    let [x0, x1] = b.x_m;
    let o = b.centre_m;
    let rect = |x0: f32, x1: f32, z0: f32, z1: f32| -> (Vec3, Vec3) {
        let (z0, z1) = (z0 + o, z1 + o);
        if along_x {
            (Vec3::new(x0, 0.0, z0), Vec3::new(x1, 0.0, z1))
        } else {
            (Vec3::new(z0, 0.0, x0), Vec3::new(z1, 0.0, x1))
        }
    };
    let part = m.part(NEW_STONE);
    let h = b.half_m;
    if b.open {
        for (z0, z1) in [(-h, -h + OPEN_WALL_M), (h - OPEN_WALL_M, h)] {
            let (lo, hi) = rect(x0, x1, z0, z1);
            block(part, lo.with_y(-FOOTING_M), hi.with_y(b.wall_m));
        }
        let (lo, hi) = rect(x1 - OPEN_WALL_M, x1, -h, h);
        block(part, lo.with_y(-FOOTING_M), hi.with_y(b.wall_m));
    } else {
        let (lo, hi) = rect(x0, x1, -h, h);
        block(part, lo.with_y(-FOOTING_M), hi.with_y(b.wall_m));
        if let Some([clere, _]) = b.clerestory_m {
            let (lo, hi) = rect(x0, x1, -NAVE_HALF_M, NAVE_HALF_M);
            block(part, lo.with_y(b.wall_m), hi.with_y(clere));
            roof(part, b, along_x, [x0, x1]);
        }
    }
    let top = b.clerestory_m.map_or(b.wall_m, |[c, _]| c);
    let (lo, hi) = rect(x0, x1, -h, h);
    m.collide(
        ((lo + hi) / 2.0).with_y(top / 2.0),
        (hi - lo).abs().with_y(top),
    );
}

/// The ridged roof over a body's central nave from `x0` to `x1` along it.
fn roof(part: &mut Builder, b: &Body, along_x: bool, [x0, x1]: [f32; 2]) {
    let Some([clere, ridge]) = b.clerestory_m else {
        return;
    };
    let o = b.centre_m;
    let v = |x: f32, z: f32, y: f32| {
        let z = z + o;
        if along_x {
            Vec3::new(x, y, z)
        } else {
            Vec3::new(z, y, x)
        }
    };
    let n = NAVE_HALF_M;
    for s in [-1.0f32, 1.0] {
        let out = if along_x {
            Vec3::new(0.0, n, s * (ridge - clere))
        } else {
            Vec3::new(s * (ridge - clere), n, 0.0)
        };
        face(
            part,
            &[
                v(x0, s * n, clere),
                v(x1, s * n, clere),
                v(x1, 0.0, ridge),
                v(x0, 0.0, ridge),
            ],
            out,
        );
    }
    for (x, d) in [(x0, -1.0f32), (x1, 1.0)] {
        face(
            part,
            &[v(x, -n, clere), v(x, n, clere), v(x, 0.0, ridge)],
            if along_x { Vec3::X * d } else { Vec3::Z * d },
        );
    }
}

/// The roofs of a hollow church: the nave's from the crossing's octagon to the Glory façade,
/// the transept's either side of it.
fn roofs_round_crossing(m: &mut Model, c: &Church) {
    let (Some(nave), Some(tr), Some(&[_, apothem])) = (&c.nave, &c.transept, c.crossing_m.first())
    else {
        return;
    };
    let part = m.part(NEW_STONE);
    roof(part, nave, true, [apothem, nave.x_m[1]]);
    roof(part, tr, false, [tr.x_m[0], -apothem]);
    roof(part, tr, false, [apothem, tr.x_m[1]]);
}

fn crossing(m: &mut Model, steps: &[[f32; 2]], lod: Lod, hollow: bool) {
    // Octagons with their flats to the axes, each step from the last one's top to its own.
    // Over a hollow church the first step is the crossing's octagon, built hollow.
    let (steps, mut foot) = match (hollow, steps.split_first()) {
        (true, Some((&[top, _], rest))) => (rest, top),
        _ => (steps, -FOOTING_M),
    };
    let floor = foot.max(0.0);
    let n = if lod == Lod::Far { 4 } else { 8 };
    let k = 1.0 / (std::f32::consts::PI / n as f32).cos();
    let mut prof = Vec::new();
    for &[top, half] in steps {
        prof.push((half * k, foot));
        prof.push((half * k, top));
        foot = top;
    }
    let (Some(&[_, base]), Some(&[top, _])) = (steps.first(), steps.last()) else {
        return;
    };
    lathe(
        m.part(NEW_STONE),
        Vec2::ZERO,
        &prof,
        n,
        std::f32::consts::PI / n as f32,
    );
    m.collide(
        Vec3::new(0.0, (floor + top) / 2.0, 0.0),
        Vec3::new(2.0 * base, top - floor, 2.0 * base),
    );
}

fn facade(m: &mut Model, f: &Facade, lod: Lod, hollow: bool) {
    let [x0, x1] = f.x_m;
    let out = f.z_m.signum();
    let z_out = f.z_m;
    let z_in = f.z_m - out * f.depth_m;
    let (za, zb) = (z_out.min(z_in), z_out.max(z_in));
    let colour = f.stone.colour();
    if hollow {
        interior::porch(m, f, colour);
    } else {
        block(
            m.part(colour),
            Vec3::new(x0, -FOOTING_M, za),
            Vec3::new(x1, f.porch_m, zb),
        );
    }
    // The gable rising over the porch's middle: the cypress or the pediment.
    let mid = (x0 + x1) / 2.0;
    let half = (x1 - x0) / 4.0;
    let b = m.part(colour);
    let peak = |z: f32| Vec3::new(mid, f.gable_m, z);
    for z in [za, zb] {
        face(
            b,
            &[
                Vec3::new(mid - half, f.porch_m, z),
                Vec3::new(mid + half, f.porch_m, z),
                peak(z),
            ],
            Vec3::Z * (z - (za + zb) / 2.0).signum(),
        );
    }
    for s in [-1.0f32, 1.0] {
        let foot = mid + s * half;
        face(
            b,
            &[
                Vec3::new(foot, f.porch_m, za),
                Vec3::new(foot, f.porch_m, zb),
                peak(zb),
                peak(za),
            ],
            Vec3::new(s * (f.gable_m - f.porch_m), half, 0.0),
        );
    }
    if lod == Lod::Full {
        // Three portals: Charity in the middle, Hope and Faith either side.
        let v = m.part(VOID);
        let face_z = z_out + out * 0.05;
        let span = x1 - x0;
        for (k, (w, h)) in [(0.16, 0.45), (0.22, 0.55), (0.16, 0.45)]
            .iter()
            .enumerate()
        {
            // Over a hollow church the Charity portal stands open.
            if hollow && k == 1 {
                continue;
            }
            let cx = x0 + span * (0.22 + 0.28 * k as f32);
            let hw = span * w / 2.0;
            face(
                v,
                &[
                    Vec3::new(cx - hw, 0.0, face_z),
                    Vec3::new(cx + hw, 0.0, face_z),
                    Vec3::new(cx + hw, f.porch_m * h, face_z),
                    Vec3::new(cx - hw, f.porch_m * h, face_z),
                ],
                Vec3::Z * out,
            );
        }
    }
    if !hollow {
        m.collide(
            Vec3::new(mid, f.porch_m / 2.0, (za + zb) / 2.0),
            Vec3::new(x1 - x0, f.porch_m, zb - za),
        );
    }
}

/// The Sagrada Família at one stage (see the module docs).
pub fn sagrada_familia(c: &Church, lod: Lod) -> Option<Model> {
    if !valid(c) {
        return None;
    }
    let mut m = Model::default();
    // Once vaulted, the church is hollow and open to the fly up close.
    let hollow = lod != Lod::Far && interior::vaulted(c);
    if let Some(a) = &c.apse {
        apse(&mut m, a, lod, hollow);
    }
    if hollow {
        interior::build(&mut m, c, lod);
        roofs_round_crossing(&mut m, c);
    } else {
        if let Some(b) = &c.nave {
            body(&mut m, b, true);
        }
        if let Some(b) = &c.transept {
            body(&mut m, b, false);
        }
    }
    crossing(&mut m, &c.crossing_m, lod, hollow);
    for f in &c.facades {
        facade(&mut m, f, lod, hollow);
    }
    for (k, t) in c.towers.iter().enumerate() {
        let foot = if hollow {
            interior::tower_foot(c, t)
        } else {
            -FOOTING_M
        };
        tower(&mut m, t, lod, k as u32, foot);
    }
    Some(m)
}

#[cfg(test)]
#[path = "gaudi_tests.rs"]
mod tests;
