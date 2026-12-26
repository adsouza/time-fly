//! The ground class's builders (one LOD each, at most 60 triangles): grass tufts, bulrushes, mushrooms,
//! moss cushions, early stalked plants and microbial mats.

use std::f32::consts::TAU;

use bevy::prelude::*;
use timefly_core::vegetation::kinds::PlantKind;

use super::PlantVariantMeshes;
use super::build::{Normals, PlantBuilder, Rng, Tube, heading};
use crate::plants::material::PlantPart;

/// Grass: crossed, two-sided blades, each bent in two segments (6 triangles a blade).
pub(super) fn grass_tuft(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::GrassTuft, v);
    // Upright; splayed and arching; tall and sparse.
    let (count, lean, bend, spread, width) = [
        (10, (0.15, 0.4), (0.1, 0.4), 0.06, 0.035),
        (10, (0.4, 0.8), (0.4, 0.9), 0.1, 0.04),
        (9, (0.1, 0.3), (0.05, 0.3), 0.04, 0.03),
    ][v];
    let mut b = PlantBuilder::new(Normals::AsGiven);
    let turn = rng.range(0.0, TAU);
    for k in 0..count {
        let dir = heading(turn + TAU * (k as f32 + rng.range(-0.3, 0.3)) / count as f32);
        let base = dir * (spread * rng.range(0.0, 1.0));
        let length = rng.range(0.7, 1.0);
        let (l, bnd) = (rng.range(lean.0, lean.1), rng.range(bend.0, bend.1));
        // Leaning out from upright by `l`, bending further by `bnd` toward the tip.
        let at = |t: f32| {
            let a = l + bnd * t;
            base + (dir * a.sin() + Vec3::Y * a.cos()) * (length * t)
        };
        b.blade(
            PlantPart::Grass,
            [base, at(0.55), at(1.0)],
            dir,
            width * rng.range(0.8, 1.2),
            [0.0, 0.55, 1.0],
        );
    }
    b.finish()
}

/// A fan of strap leaves round one or two stems with brown cylindrical seed heads.
pub(super) fn bulrush(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::Bulrush, v);
    let mut b = PlantBuilder::new(Normals::AsGiven);
    let (stems, leaves, spread) = [(1, 6, 0.23), (2, 4, 0.32), (2, 4, 0.18)][v];
    let turn = rng.range(0.0, TAU);
    for i in 0..leaves {
        let dir = heading(turn + TAU * (i as f32 + rng.range(-0.2, 0.2)) / leaves as f32);
        let h = rng.range(0.48, 0.84);
        let reach = dir * spread * rng.range(0.65, 1.2);
        b.blade(
            PlantPart::Grass,
            [
                dir * 0.025,
                reach * 0.24 + Vec3::Y * h * 0.62,
                reach + Vec3::Y * h,
            ],
            dir,
            0.019,
            [0.0, 0.26, 0.68],
        );
    }
    for i in 0..stems {
        let dir = heading(turn) * if i == 0 { 1.0 } else { -1.0 };
        let h = if i == 0 { 1.0 } else { rng.range(0.72, 0.88) };
        let lean = dir * rng.range(0.04, 0.13);
        let at = |t: f32| Vec3::Y * (h * t) + lean * t;
        let sway = |p: Vec3| p.y * 0.45;
        b.tube(
            PlantPart::Grass,
            &Tube::along(vec![Vec3::ZERO, at(0.84)], vec![0.009, 0.006], 3, sway),
            |_, _| 1.0,
        );
        b.tube(
            PlantPart::Bark,
            &Tube::along(
                vec![at(0.79), at(0.81), at(0.98), at(1.0)],
                vec![0.0, 0.024, 0.022, 0.0],
                if stems == 1 { 4 } else { 3 },
                sway,
            ),
            |_, _| 1.0,
        );
    }
    b.finish()
}

/// A mushroom's shape: `height` tall, its cap `cap` across and `depth` deep, its stem `stem`
/// across in `stem_rings` segments, `sides` round.
struct Toadstool {
    height: f32,
    cap: f32,
    depth: f32,
    stem: f32,
    sides: usize,
    stem_rings: usize,
}

/// A mushroom at `at`: a stem, and a domed cap with an underside.
fn mushroom_at(b: &mut PlantBuilder, at: Vec3, m: Toadstool) {
    let Toadstool {
        height,
        cap,
        depth,
        stem,
        sides,
        stem_rings,
    } = m;
    let sway = |p: Vec3| 0.25 * p.y.clamp(0.0, 1.0);
    let rim = at + Vec3::Y * (height - depth);
    let stem_spine: Vec<Vec3> = (0..=stem_rings)
        .map(|i| at + Vec3::Y * ((height - depth) * i as f32 / stem_rings as f32))
        .collect();
    let stem_radius: Vec<f32> = (0..=stem_rings)
        .map(|i| stem * if i == 0 { 1.2 } else { 1.0 })
        .collect();
    b.tube(
        PlantPart::Cap,
        &Tube::along(stem_spine, stem_radius, sides.clamp(4, 6), sway),
        |_, _| 1.0,
    );
    // The cap: up from the rim to its crown...
    let spine = vec![rim, rim + Vec3::Y * (depth * 0.6), at + Vec3::Y * height];
    b.tube(
        PlantPart::Cap,
        &Tube::along(spine, vec![cap, cap * 0.78, 0.0], sides, sway),
        |_, _| 1.0,
    );
    // ...and its gills, from the rim in under it.
    let under = vec![rim, rim - Vec3::Y * (depth * 0.15)];
    b.tube(
        PlantPart::Cap,
        &Tube::along(under, vec![cap, 0.0], sides, sway),
        |_, _| 1.0,
    );
}

/// A [`Toadstool`] from its numbers, in field order.
fn toadstool(
    height: f32,
    cap: f32,
    depth: f32,
    stem: f32,
    sides: usize,
    stem_rings: usize,
) -> Toadstool {
    Toadstool {
        height,
        cap,
        depth,
        stem,
        sides,
        stem_rings,
    }
}

pub(super) fn mushroom(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::Mushroom, v);
    let mut b = PlantBuilder::new(Normals::AsGiven);
    match v {
        // One with a domed cap.
        0 => mushroom_at(&mut b, Vec3::ZERO, toadstool(1.0, 0.42, 0.38, 0.08, 7, 2)),
        // Two, one smaller, leaning together.
        1 => {
            mushroom_at(&mut b, Vec3::ZERO, toadstool(1.0, 0.36, 0.32, 0.07, 5, 1));
            let d = heading(rng.range(0.0, TAU));
            mushroom_at(&mut b, d * 0.38, toadstool(0.62, 0.26, 0.22, 0.055, 5, 1));
        }
        // A parasol: a tall thin stem and a wide flat cap.
        _ => mushroom_at(&mut b, Vec3::ZERO, toadstool(1.0, 0.55, 0.16, 0.05, 7, 2)),
    }
    b.finish()
}

/// A moss cushion: a lumpy dome at `at`, `radius` across and `height` high, `sides` round, its
/// outline and flanks irregular so it reads as a clump of moss, not a disc. `domed` adds a ring
/// so its flanks round over (5 triangles a side against 3). Rigid: moss does not sway.
#[allow(clippy::too_many_arguments)]
fn cushion(
    b: &mut PlantBuilder,
    rng: &mut Rng,
    at: Vec3,
    radius: f32,
    height: f32,
    sides: usize,
    domed: bool,
) {
    let (heights, radii): (&[f32], &[f32]) = if domed {
        (&[0.0, 0.4, 0.8, 1.0], &[1.0, 0.88, 0.55, 0.0])
    } else {
        (&[0.0, 0.55, 1.0], &[1.0, 0.68, 0.0])
    };
    let rings = heights.len();
    // The rim wanders most, so the outline is a ragged patch; the flanks less.
    let lumps: Vec<f32> = (0..sides * rings)
        .map(|k| {
            if k < sides {
                rng.range(0.8, 1.2)
            } else {
                rng.range(0.85, 1.15)
            }
        })
        .collect();
    let spine = heights
        .iter()
        .map(|y| at + Vec3::Y * (height * y))
        .collect();
    let radius = radii.iter().map(|r| radius * r).collect();
    b.tube(
        PlantPart::Moss,
        &Tube::along(spine, radius, sides, |_| 0.0),
        |ring, side| lumps[ring * sides + side],
    );
}

pub(super) fn moss(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::Moss, v);
    let mut b = PlantBuilder::new(Normals::AsGiven);
    match v {
        // One rounded polster.
        0 => cushion(&mut b, &mut rng, Vec3::ZERO, 1.8, 1.0, 11, true),
        // Three hummocks run together.
        1 => {
            let turn = rng.range(0.0, TAU);
            cushion(&mut b, &mut rng, Vec3::ZERO, 1.4, 1.0, 6, false);
            cushion(&mut b, &mut rng, heading(turn) * 1.6, 1.1, 0.8, 6, false);
            cushion(
                &mut b,
                &mut rng,
                heading(turn + 2.2) * 1.5,
                0.9,
                0.65,
                6,
                false,
            );
        }
        // A ragged low mound with a hummock rising from its side.
        _ => {
            let turn = rng.range(0.0, TAU);
            cushion(&mut b, &mut rng, Vec3::ZERO, 2.1, 0.7, 12, false);
            cushion(&mut b, &mut rng, heading(turn) * 1.0, 1.0, 1.0, 6, false);
        }
    }
    b.finish()
}

/// An early land plant's stem: three-sided, from `from` to `to`, `r` across, a spore case
/// (a swelling closed to a point) at the top if `tip`.
fn stalk(b: &mut PlantBuilder, from: Vec3, to: Vec3, r: f32, tip: bool) {
    let sway = |p: Vec3| 0.9 * p.y.clamp(0.0, 1.0);
    if tip {
        let end = to + (to - from).normalize() * (r * 3.0);
        b.tube(
            PlantPart::Grass,
            &Tube::along(vec![from, to, end], vec![r, r * 1.8, 0.0], 3, sway),
            |_, _| 1.0,
        );
    } else {
        b.tube(
            PlantPart::Grass,
            &Tube::along(vec![from, to], vec![r, r * 0.9], 3, sway),
            |_, _| 1.0,
        );
    }
}

pub(super) fn early_stalk(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::EarlyStalk, v);
    let mut b = PlantBuilder::new(Normals::AsGiven);
    let r = 0.018;
    // A stem forking at `at` into two tips `length` on.
    let fork = |b: &mut PlantBuilder, rng: &mut Rng, at: Vec3, length: f32, levels: u32| {
        let mut tips = vec![(at, heading(rng.range(0.0, TAU)))];
        for level in 0..levels {
            let mut next = Vec::new();
            for &(from, dir) in &tips {
                for s in [-1.0f32, 1.0] {
                    let d = (dir + Vec3::new(-dir.z, 0.0, dir.x) * s).normalize();
                    let to = from + d * (length * 0.35) + Vec3::Y * length;
                    stalk(b, from, to, r * 0.8, level + 1 == levels);
                    next.push((to, d));
                }
            }
            tips = next;
        }
    };
    match v {
        // *Cooksonia*: two stems, each forking once into spore-tipped branches.
        0 => {
            for k in 0..2 {
                let base = heading(rng.range(0.0, TAU)) * (0.06 * k as f32);
                let at = base + Vec3::Y * 0.55;
                stalk(&mut b, base, at, r, false);
                fork(&mut b, &mut rng, at, 0.35, 1);
            }
        }
        // A clump of six unbranched stalks, each with its spore case.
        1 => {
            for k in 0..6 {
                let d = heading(TAU * k as f32 / 6.0 + rng.range(-0.3, 0.3));
                let base = d * rng.range(0.0, 0.08);
                let top = base + d * rng.range(0.05, 0.2) + Vec3::Y * rng.range(0.7, 0.95);
                stalk(&mut b, base, top, r, true);
            }
        }
        // *Rhynia*: one stem forking twice.
        _ => {
            let at = Vec3::Y * 0.4;
            stalk(&mut b, Vec3::ZERO, at, r * 1.2, false);
            fork(&mut b, &mut rng, at, 0.25, 2);
        }
    }
    b.finish()
}

/// A microbial mat: a thin, wrinkled film, `radius` across, rising to its height at the
/// middle; rigid (no sway).
fn mat(b: &mut PlantBuilder, rng: &mut Rng, at: Vec3, radius: f32, height: f32, sides: usize) {
    let lobes: Vec<f32> = (0..sides * 2).map(|_| rng.range(0.7, 1.25)).collect();
    let spine = vec![at, at + Vec3::Y * (height * 0.6), at + Vec3::Y * height];
    b.tube(
        PlantPart::Rock,
        &Tube::along(spine, vec![radius, radius * 0.55, 0.0], sides, |_| 0.0),
        |ring, side| lobes[(ring * sides + side) % lobes.len()],
    );
}

pub(super) fn microbial_mat(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::MicrobialMat, v);
    let mut b = PlantBuilder::new(Normals::AsGiven);
    match v {
        0 => mat(&mut b, &mut rng, Vec3::ZERO, 14.0, 1.0, 10),
        1 => mat(&mut b, &mut rng, Vec3::ZERO, 16.0, 1.0, 12),
        _ => {
            mat(&mut b, &mut rng, Vec3::ZERO, 11.0, 1.0, 8);
            let at = heading(rng.range(0.0, TAU)) * 12.0;
            mat(&mut b, &mut rng, at, 8.0, 0.7, 8);
        }
    }
    b.finish()
}
