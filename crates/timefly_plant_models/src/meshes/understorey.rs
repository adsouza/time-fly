//! The shrub class's builders: cycads, seed ferns, ferns, shrubs, cacti and succulents. Their
//! low LODs drop what a few pixels cannot show (a shrub's stems), so a low mesh may lack the
//! opaque part its full mesh has.

use std::f32::consts::TAU;

use crate::prelude::*;
use timefly_core::vegetation::kinds::PlantKind;

use super::PlantVariantMeshes;
use super::build::{Normals, PlantBuilder, Rng, Tube, arc, frond, heading, pinnate};
use super::low;
use crate::look::{LEAF_CANOPY, PlantPart};
use timefly_core::vegetation::kinds::PlantLod;

/// Sway rising with height from nothing at the ground: `top` at the top.
fn rising(top: f32) -> impl Fn(Vec3) -> f32 + Copy {
    move |p: Vec3| top * p.y.clamp(0.0, 1.0)
}

/// A frond in a rosette or crown.
#[derive(Copy, Clone, Debug)]
struct Frond {
    base: Vec3,
    heading: f32,
    rise: f32,
    droop: f32,
    length: f32,
}

impl Frond {
    fn spine(&self, segments: usize) -> Vec<Vec3> {
        arc(
            self.base,
            heading(self.heading),
            self.length,
            self.rise,
            self.droop,
            segments,
        )
    }
}

/// `count` fronds from `base(k)`, evenly turned with jitter.
fn fronds(
    rng: &mut Rng,
    count: usize,
    base: impl Fn(usize) -> Vec3,
    rise: (f32, f32),
    droop: (f32, f32),
    length: f32,
) -> Vec<Frond> {
    let turn = rng.range(0.0, TAU);
    (0..count)
        .map(|k| Frond {
            base: base(k),
            heading: turn + TAU * (k as f32 + rng.range(-0.2, 0.2)) / count as f32,
            rise: rng.range(rise.0, rise.1),
            droop: rng.range(droop.0, droop.1),
            length: length * rng.range(0.88, 1.12),
        })
        .collect()
}

/// A plant of fronds, with or without a trunk.
struct Fronded {
    /// The trunk's spine and radii.
    trunk: Option<(Vec<Vec3>, Vec<f32>)>,
    fronds: Vec<Frond>,
    width: f32,
    gap: f32,
    fold: f32,
    segments: usize,
    sway: (f32, f32),
}

impl Fronded {
    fn full(&self, shape: impl Fn(usize, usize) -> f32) -> PlantVariantMeshes {
        let mut b = PlantBuilder::new(Normals::AsGiven);
        if let Some((spine, radius)) = &self.trunk {
            b.tube(
                PlantPart::Bark,
                &Tube::along(spine.clone(), radius.clone(), 7, |p| {
                    0.3 * p.y.clamp(0.0, 1.0).powf(1.5)
                }),
                shape,
            );
        }
        let (w, gap) = (self.width, self.gap);
        for f in &self.fronds {
            let sway = if f.base.y <= 1e-4 {
                (0.0, self.sway.1)
            } else {
                self.sway
            };
            b.ribbon(
                PlantPart::Frond,
                &frond(
                    f.spine(self.segments),
                    |i, t| pinnate(t, i, w, gap),
                    sway,
                    self.fold,
                ),
            );
        }
        b.finish()
    }

    /// `count` fronds as bent diamonds (2 triangles each), the trunk as a spire.
    fn low(&self, count: usize) -> PlantVariantMeshes {
        let mut b = PlantBuilder::new(Normals::OutOfAxis);
        if let Some((spine, radius)) = &self.trunk {
            let tip = *spine.last().unwrap();
            low::spire(
                &mut b,
                PlantPart::Bark,
                Vec3::ZERO,
                tip + Vec3::Y * 0.05,
                radius[0],
                |p| 0.3 * p.y.clamp(0.0, 1.0).powf(1.5),
            );
        }
        let step = self.fronds.len() as f32 / count as f32;
        for k in 0..count.min(self.fronds.len()) {
            let f = &self.fronds[(k as f32 * step) as usize];
            let w = self.width * 0.9;
            let sway = if f.base.y <= 1e-4 {
                (0.0, self.sway.1)
            } else {
                self.sway
            };
            b.ribbon(
                PlantPart::Frond,
                &frond(f.spine(2), |i, _| if i == 1 { w } else { 0.0 }, sway, 0.0),
            );
        }
        b.finish()
    }
}

/// A short trunk of `segments` up to `height`, `r` across, flared at the base.
fn short_trunk(height: f32, r: f32, segments: usize) -> (Vec<Vec3>, Vec<f32>) {
    let spine = (0..=segments)
        .map(|i| Vec3::Y * (height * i as f32 / segments as f32))
        .collect();
    let radius = (0..=segments)
        .map(|i| {
            if i == 0 {
                r * 1.25
            } else {
                r * (1.0 - 0.15 * i as f32 / segments as f32)
            }
        })
        .collect();
    (spine, radius)
}

// --- Cycads, seed ferns, ferns ---------------------------------------------------------------

fn cycad_layout(v: usize) -> Fronded {
    let mut rng = Rng::new(PlantKind::Cycad, v);
    // A squat pineapple trunk; a taller *Cycas* with drooping fronds; a near-trunkless
    // *Zamia* with upright ones.
    let (height, r, count, rise, droop, length) = [
        (0.26, 0.09, 12, (0.45, 0.85), (0.5, 0.9), 0.62),
        (0.48, 0.07, 10, (0.35, 0.7), (1.1, 1.6), 0.55),
        (0.1, 0.08, 9, (0.9, 1.2), (0.4, 0.8), 0.75),
    ][v];
    let trunk = short_trunk(height, r, 4);
    let top = Vec3::Y * height;
    let fronds = fronds(&mut rng, count, |_| top, rise, droop, length);
    Fronded {
        trunk: Some(trunk),
        fronds,
        width: 0.05,
        gap: 0.3,
        fold: 0.0,
        segments: 8,
        sway: (0.15, 0.6),
    }
}

pub(super) fn cycad(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let l = cycad_layout(v);
    match lod {
        // The pineapple trunk: a diamond pattern of leaf bases.
        PlantLod::Full | PlantLod::Mid => {
            l.full(|ring, side| if (ring + side) % 2 == 0 { 1.1 } else { 0.95 })
        }
        PlantLod::Low => l.low(4),
    }
}

fn seed_fern_layout(v: usize) -> Fronded {
    let mut rng = Rng::new(PlantKind::SeedFern, v);
    // *Medullosa*: big drooping fronds spiralling off the upper stem; shorter and bushier;
    // a lean, sprawling one.
    let (height, count, length, droop) = [
        (0.5, 8, 0.6, (2.2, 2.7)),
        (0.32, 9, 0.55, (1.9, 2.4)),
        (0.42, 7, 0.68, (2.3, 2.8)),
    ][v];
    let trunk = short_trunk(height, 0.05, 4);
    let fronds = fronds(
        &mut rng,
        count,
        |k| Vec3::Y * (height * (0.6 + 0.4 * k as f32 / count as f32)),
        (0.9, 1.3),
        droop,
        length,
    );
    Fronded {
        trunk: Some(trunk),
        fronds,
        width: 0.09,
        gap: 0.6,
        fold: 0.2,
        segments: 7,
        sway: (0.2, 0.75),
    }
}

pub(super) fn seed_fern(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let l = seed_fern_layout(v);
    match lod {
        PlantLod::Full | PlantLod::Mid => l.full(|_, _| 1.0),
        PlantLod::Low => l.low(4),
    }
}

fn fern_layout(v: usize) -> Fronded {
    let mut rng = Rng::new(PlantKind::Fern, v);
    // An arching rosette; an upright shuttlecock; a low spreading bracken. The droop stays
    // short of twice the rise, so no frond tip reaches the ground.
    let (count, rise, droop, length, width) = [
        (10, (1.1, 1.35), (1.6, 2.0), 1.0, 0.11),
        (9, (1.3, 1.45), (0.5, 0.9), 1.0, 0.1),
        (7, (0.6, 0.8), (0.6, 1.0), 1.2, 0.16),
    ][v];
    let fronds = fronds(&mut rng, count, |_| Vec3::ZERO, rise, droop, length);
    Fronded {
        trunk: None,
        fronds,
        width,
        gap: 0.5,
        fold: 0.25,
        segments: 7,
        sway: (0.0, 0.9),
    }
}

pub(super) fn fern(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let l = fern_layout(v);
    match lod {
        PlantLod::Full | PlantLod::Mid => l.full(|_, _| 1.0),
        PlantLod::Low => l.low(6),
    }
}

// --- Shrubs ----------------------------------------------------------------------------------

/// The shape of a bush of any kind.
pub(super) struct Bush {
    /// Its crown's lobes, each at a stem's end: the middle and the radius.
    pub lobes: Vec<(Vec3, f32)>,
    /// The middle of the whole crown, and how far it reaches from there.
    pub crown: Vec3,
    extent: Vec3,
}

fn bush_layout(kind: PlantKind, v: usize) -> Bush {
    let mut rng = Rng::new(kind, v);
    // A round bush; a wide low spreading one; an upright broom.
    let (count, spread, height, radius) = [
        (4, 0.32, 0.55, 0.26),
        (5, 0.55, 0.38, 0.24),
        (4, 0.18, 0.62, 0.18),
    ][v];
    let turn = rng.range(0.0, TAU);
    let mut lobes: Vec<(Vec3, f32)> = (0..count)
        .map(|k| {
            let d = heading(turn + TAU * (k as f32 + rng.range(-0.2, 0.2)) / count as f32);
            let c = d * (spread * rng.range(0.7, 1.0)) + Vec3::Y * (height * rng.range(0.8, 1.1));
            (c, radius * rng.range(0.85, 1.1))
        })
        .collect();
    lobes.push((Vec3::Y * (height + radius * 0.6), radius * 0.9));
    // The crown reaches the ground (the stems' feet), so the low cards stand on it.
    let lo = lobes
        .iter()
        .map(|(c, r)| *c - Vec3::splat(*r))
        .fold(Vec3::MAX, Vec3::min);
    let lo = Vec3::new(lo.x, 0.0, lo.z);
    let hi = lobes
        .iter()
        .map(|(c, r)| *c + Vec3::splat(*r))
        .fold(Vec3::MIN, Vec3::max);
    Bush {
        lobes,
        crown: (lo + hi) / 2.0,
        extent: (hi - lo) / 2.0,
    }
}

pub(super) fn shrub(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    bush(PlantKind::Shrub, v, lod, |_| LEAF_CANOPY, |_, _| {})
}

/// A bush of `kind`: its leaf cards in the `tone` of each (by its number), and what `flowers` adds
/// to the full mesh.
pub(super) fn bush(
    kind: PlantKind,
    v: usize,
    lod: PlantLod,
    tone: impl Fn(usize) -> f32,
    flowers: impl Fn(&mut PlantBuilder, &Bush),
) -> PlantVariantMeshes {
    let l = bush_layout(kind, v);
    let (crown, extent) = (l.crown, l.extent);
    let leaf_sway = |y: f32| 0.15 + 0.6 * y;
    match lod {
        PlantLod::Full | PlantLod::Mid => {
            let mut b = PlantBuilder::new(Normals::AsGiven);
            let mut rng = Rng::new(kind, v + 16);
            let mut cards = 0;
            for &(c, r) in &l.lobes {
                let foot = Vec3::new(c.x * 0.15, 0.0, c.z * 0.15);
                let mid = (foot + c) / 2.0 + Vec3::Y * 0.05;
                b.tube(
                    PlantPart::Bark,
                    &Tube::along(vec![foot, mid, c], vec![0.02, 0.014, 0.008], 4, |p| {
                        0.5 * p.y.clamp(0.0, 1.0).powf(1.5)
                    }),
                    |_, _| 1.0,
                );
                for _ in 0..8 {
                    b.leaf_tone(tone(cards));
                    cards += 1;
                    let mut d = rng.direction();
                    d.y = d.y.abs() * 0.7 + d.y * 0.3;
                    let at = c + d * r * rng.range(0.3, 1.0);
                    let facing = (d + rng.direction() * 0.6).normalize_or(Vec3::Y);
                    let normal =
                        (((at - crown) / extent).normalize_or(Vec3::Y) + Vec3::Y * 0.4).normalize();
                    b.leaf_card(
                        at,
                        facing,
                        rng.range(0.0, TAU),
                        Vec2::splat(r * rng.range(0.6, 0.8)),
                        normal,
                        leaf_sway(at.y),
                    );
                }
            }
            flowers(&mut b, &l);
            b.finish()
        }
        PlantLod::Low => {
            let mut b = PlantBuilder::new(Normals::OutOfAxis);
            b.leaf_tone(tone(0));
            low::blob_crown(&mut b, crown, extent, 2, true, leaf_sway);
            b.finish()
        }
    }
}

// --- Cacti and succulents --------------------------------------------------------------------

/// A ribbed stem: `spine`, `radius`, `sides` (even; every other side a rib's groove at
/// `groove` of the radius), closed with a rounded top.
struct Stem {
    spine: Vec<Vec3>,
    radius: Vec<f32>,
    sides: usize,
    groove: f32,
}

impl Stem {
    fn build(&self, b: &mut PlantBuilder, sway: impl Fn(Vec3) -> f32) {
        let groove = self.groove;
        b.tube(
            PlantPart::Leaf,
            &Tube::along(self.spine.clone(), self.radius.clone(), self.sides, sway).top(0.7),
            move |_, side| if side % 2 == 1 { groove } else { 1.0 },
        );
    }

    fn tip(&self) -> Vec3 {
        *self.spine.last().unwrap()
    }
}

/// An arm from a column at height `y`: out along `dir`, then up.
fn arm(dir: Vec3, y: f32, out: f32, up: f32, r: f32) -> Stem {
    let spine = vec![
        Vec3::Y * y + dir * (r * 0.5),
        Vec3::Y * (y + 0.03) + dir * (out * 0.7),
        Vec3::Y * (y + 0.1) + dir * out,
        Vec3::Y * (y + up * 0.7) + dir * (out * 1.05),
        Vec3::Y * (y + up) + dir * (out * 1.05),
    ];
    Stem {
        spine,
        radius: vec![r * 0.85, r, r, r, r * 0.8],
        sides: 8,
        groove: 0.8,
    }
}

fn cactus_layout(v: usize) -> Vec<Stem> {
    let mut rng = Rng::new(PlantKind::Cactus, v);
    match v {
        // A saguaro: a ribbed column and two arms.
        0 => {
            let r = 0.075;
            let column = Stem {
                spine: [0.0, 0.2, 0.4, 0.6, 0.78, 0.9]
                    .iter()
                    .map(|y| Vec3::Y * *y)
                    .collect(),
                radius: vec![r, r, r, r, r * 0.95, r * 0.7],
                sides: 12,
                groove: 0.82,
            };
            let a = rng.range(0.0, TAU);
            vec![
                column,
                arm(heading(a), 0.4, 0.14, 0.32, 0.05),
                arm(heading(a + 2.6), 0.48, 0.12, 0.22, 0.045),
            ]
        }
        // A barrel.
        1 => vec![Stem {
            spine: [0.0, 0.2, 0.42, 0.62, 0.75]
                .iter()
                .map(|y| Vec3::Y * *y)
                .collect(),
            radius: vec![0.3, 0.36, 0.36, 0.3, 0.18],
            sides: 16,
            groove: 0.85,
        }],
        // An organ pipe: five columns from one clump.
        _ => {
            let turn = rng.range(0.0, TAU);
            (0..5)
                .map(|k| {
                    let (d, h) = if k == 0 {
                        (Vec3::ZERO, 1.0)
                    } else {
                        (heading(turn + TAU * k as f32 / 4.0), rng.range(0.6, 0.9))
                    };
                    let lean = d * 0.06;
                    let spine = [0.0, 0.25, 0.6, 1.0]
                        .iter()
                        .map(|t| d * 0.07 + lean * *t + Vec3::Y * (h * *t))
                        .collect();
                    Stem {
                        spine,
                        radius: vec![0.05, 0.05, 0.048, 0.042],
                        sides: 8,
                        groove: 0.8,
                    }
                })
                .collect()
        }
    }
}

pub(super) fn cactus(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let stems = cactus_layout(v);
    let sway = rising(0.25);
    match lod {
        PlantLod::Full | PlantLod::Mid => {
            let mut b = PlantBuilder::new(Normals::AsGiven);
            for s in &stems {
                s.build(&mut b, sway);
            }
            b.finish()
        }
        PlantLod::Low => {
            let mut b = PlantBuilder::new(Normals::OutOfAxis);
            if v == 1 {
                // The barrel as a four-sided dome.
                let spine = vec![Vec3::ZERO, Vec3::Y * 0.42, Vec3::Y * 0.8];
                b.tube(
                    PlantPart::Leaf,
                    &Tube::along(spine, vec![0.32, 0.38, 0.0], 4, sway),
                    |_, _| 1.0,
                );
            } else {
                for s in stems.iter().take(4) {
                    let tip = s.tip()
                        + (s.tip() - s.spine[s.spine.len() - 2]).normalize()
                            * (s.radius[s.radius.len() - 1] * 0.7);
                    low::spire(
                        &mut b,
                        PlantPart::Leaf,
                        s.spine[0],
                        tip,
                        s.radius[1] * 1.15,
                        sway,
                    );
                }
            }
            b.finish()
        }
    }
}

fn succulent_layout(v: usize) -> Vec<Stem> {
    let mut rng = Rng::new(PlantKind::Succulent, v);
    let turn = rng.range(0.0, TAU);
    match v {
        // A candelabra spurge: four-ribbed columns curving up from one short stem.
        1 => (0..6)
            .map(|k| {
                let (d, out, h) = if k == 0 {
                    (Vec3::ZERO, 0.0, 1.0)
                } else {
                    (
                        heading(turn + TAU * k as f32 / 5.0),
                        rng.range(0.18, 0.28),
                        rng.range(0.6, 0.85),
                    )
                };
                let spine = vec![
                    Vec3::Y * 0.0,
                    d * (out * 0.6) + Vec3::Y * (h * 0.25),
                    d * out + Vec3::Y * h,
                ];
                Stem {
                    spine,
                    radius: vec![0.06, 0.055, 0.045],
                    sides: 8,
                    groove: 0.6,
                }
            })
            .collect(),
        // A cluster of fat fingers.
        _ => (0..7)
            .map(|k| {
                let d = heading(turn + TAU * k as f32 / 7.0 + rng.range(-0.3, 0.3));
                let (out, h) = if k == 0 {
                    (0.0, 1.0)
                } else {
                    (rng.range(0.12, 0.22), rng.range(0.55, 0.85))
                };
                let spine = vec![
                    d * (out * 0.3),
                    d * (out * 0.7) + Vec3::Y * (h * 0.5),
                    d * out + Vec3::Y * h,
                ];
                Stem {
                    spine,
                    radius: vec![0.07, 0.075, 0.065],
                    sides: 6,
                    groove: 0.9,
                }
            })
            .collect(),
    }
}

/// An aloe's rosette of thick, channelled, pointed leaves.
fn aloe(rng: &mut Rng) -> Vec<Frond> {
    fronds(rng, 14, |_| Vec3::ZERO, (0.5, 1.2), (0.2, 0.7), 1.0)
}

pub(super) fn succulent(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let sway = rising(0.25);
    let mut rng = Rng::new(PlantKind::Succulent, v + 16);
    match (v, lod) {
        (0, PlantLod::Full | PlantLod::Mid) => {
            let mut b = PlantBuilder::new(Normals::AsGiven);
            for f in aloe(&mut rng) {
                let spine = f.spine(3);
                b.ribbon(
                    PlantPart::Leaf,
                    &frond(spine, |_, t| 0.075 * (1.0 - t).powf(0.8), (0.0, 0.3), 0.6),
                );
            }
            b.finish()
        }
        (0, PlantLod::Low) => {
            let mut b = PlantBuilder::new(Normals::OutOfAxis);
            let leaves = aloe(&mut rng);
            for f in leaves.iter().step_by(3).take(4) {
                let tip = *f.spine(3).last().unwrap();
                low::spire(&mut b, PlantPart::Leaf, Vec3::ZERO, tip, 0.12, sway);
            }
            b.finish()
        }
        (_, PlantLod::Full | PlantLod::Mid) => {
            let mut b = PlantBuilder::new(Normals::AsGiven);
            for s in succulent_layout(v) {
                s.build(&mut b, sway);
            }
            b.finish()
        }
        (_, PlantLod::Low) => {
            let mut b = PlantBuilder::new(Normals::OutOfAxis);
            let stems = succulent_layout(v);
            let n = stems.len();
            for k in 0..4 {
                let s = &stems[k * n / 4];
                let tip = s.tip() + Vec3::Y * s.radius[2] * 0.7;
                low::spire(
                    &mut b,
                    PlantPart::Leaf,
                    s.spine[0],
                    tip,
                    s.radius[1] * 1.2,
                    sway,
                );
            }
            b.finish()
        }
    }
}
