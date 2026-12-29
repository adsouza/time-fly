//! The mushrooms, one LOD each, at most [`FUNGUS_TRIANGLES`] triangles, painted in their own
//! colours ([`PlantPart::Painted`]):
//!
//! - [`mushroom`]: a penny bun's brown cap on a stout pale stem, a tan cluster of honey fungus, a
//!   scaly parasol on a tall thin stem.
//! - [`fly_agaric`]: the red cap with large white warts, as it opens: a round button crowded with
//!   them, a dome with its skirt, a wide plate.
//! - [`woodland_mushroom`]: golden chanterelle funnels, a shaggy ink cap going to ink at its hem,
//!   a white puffball.
//! - [`tropical_mushroom`]: a veiled stinkhorn in its lace skirt, pink cup fungi, a troop of
//!   wine-red pinwheels.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;
use timefly_core::vegetation::kinds::PlantKind;

use super::build::{Normals, PlantBuilder, Rng, Tube, heading};
use super::{PlantLod, PlantVariantMeshes};
use crate::plants::material::PlantPart;

/// The most triangles of a mushroom of any kind: more than a grass tuft's, since they stand few
/// and are looked at closely.
pub const FUNGUS_TRIANGLES: usize = 200;

/// Colours (linear).
const RED: [f32; 3] = [0.62, 0.02, 0.012];
const WART: [f32; 3] = [0.86, 0.83, 0.74];
const PALE: [f32; 3] = [0.72, 0.66, 0.54];
const GILLS: [f32; 3] = [0.6, 0.54, 0.42];
const BUN: [f32; 3] = [0.24, 0.092, 0.03];
const BUN_PORES: [f32; 3] = [0.55, 0.46, 0.22];
const HONEY: [f32; 3] = [0.46, 0.25, 0.07];
const PARASOL: [f32; 3] = [0.55, 0.43, 0.29];
const PARASOL_SCALES: [f32; 3] = [0.2, 0.1, 0.045];
const GOLD: [f32; 3] = [0.8, 0.36, 0.025];
const GOLD_FOLDS: [f32; 3] = [0.72, 0.4, 0.09];
const INK_CAP: [f32; 3] = [0.76, 0.71, 0.62];
const INK_CROWN: [f32; 3] = [0.4, 0.26, 0.13];
const INK: [f32; 3] = [0.025, 0.02, 0.022];
const PUFFBALL: [f32; 3] = [0.8, 0.77, 0.69];
const LACE: [f32; 3] = [0.88, 0.86, 0.78];
const SLIME: [f32; 3] = [0.075, 0.07, 0.028];
const CUP: [f32; 3] = [0.78, 0.13, 0.12];
const CUP_OUTSIDE: [f32; 3] = [0.74, 0.34, 0.27];
const PINWHEEL: [f32; 3] = [0.4, 0.03, 0.075];
const WIRE: [f32; 3] = [0.06, 0.028, 0.018];

/// What builds a mushroom kind's variants.
pub(super) fn builder(kind: PlantKind) -> fn(usize, PlantLod) -> PlantVariantMeshes {
    match kind {
        PlantKind::FlyAgaric => |v, _| fly_agaric(v),
        PlantKind::WoodlandMushroom => |v, _| woodland_mushroom(v),
        PlantKind::TropicalMushroom => |v, _| tropical_mushroom(v),
        _ => |v, _| mushroom(v),
    }
}

/// A mushroom sways a little, all of it together.
fn sway(p: Vec3) -> f32 {
    0.25 * p.y.clamp(0.0, 1.0)
}

/// A turned shape of one colour: rings of `(radius, height)` over `at`, `sides` round.
fn turned(b: &mut PlantBuilder, at: Vec3, colour: [f32; 3], sides: usize, rings: &[(f32, f32)]) {
    turned_with(b, at, colour, sides, rings, |_, _| 1.0);
}

/// [`turned`], each ring vertex's radius times `shape(ring, side)`.
fn turned_with(
    b: &mut PlantBuilder,
    at: Vec3,
    colour: [f32; 3],
    sides: usize,
    rings: &[(f32, f32)],
    shape: impl Fn(usize, usize) -> f32,
) {
    b.paint(colour);
    let spine = rings.iter().map(|&(_, y)| at + Vec3::Y * y).collect();
    let radius = rings.iter().map(|&(r, _)| r).collect();
    b.tube(
        PlantPart::Painted,
        &Tube::along(spine, radius, sides, sway),
        shape,
    );
}

/// A domed cap: its rim's height, how far it reaches and how high it rises over the rim.
#[derive(Copy, Clone)]
struct Cap {
    at: Vec3,
    rim_y: f32,
    reach: f32,
    rise: f32,
}

impl Cap {
    /// The ring `s` of the way from the crown (0) to the rim (1): `(radius, height)`.
    fn ring(&self, s: f32) -> (f32, f32) {
        let (sin, cos) = (s * FRAC_PI_2).sin_cos();
        (self.reach * sin, self.rim_y + self.rise * cos)
    }

    /// The cap over its gills.
    fn draw(&self, b: &mut PlantBuilder, colour: [f32; 3], gills: [f32; 3], sides: usize) {
        let rings = [1.0, 0.7, 0.36, 0.0].map(|s| self.ring(s));
        turned(b, self.at, colour, sides, &rings);
        self.gills(b, gills, sides);
    }

    fn gills(&self, b: &mut PlantBuilder, colour: [f32; 3], sides: usize) {
        let under = [(self.reach, self.rim_y), (0.0, self.rim_y - 0.03)];
        turned(b, self.at, colour, sides, &under);
    }

    /// A wart on the cap, `s` out from the crown toward `angle`: a low white stud of half-width
    /// `size`, its foot sunk in the cap's flat facets.
    fn wart(&self, b: &mut PlantBuilder, s: f32, angle: f32, size: f32) {
        let (r, y) = self.ring(s);
        let (sin, cos) = (s * FRAC_PI_2).sin_cos();
        let out = heading(angle);
        let up = (out * (sin / self.reach) + Vec3::Y * (cos / self.rise)).normalize();
        let foot = self.at + out * r + Vec3::Y * y;
        let sunk = 0.04 * self.reach;
        let spine = vec![foot - up * sunk, foot + up * (0.55 * size)];
        b.paint(WART);
        let stud = Tube::along(spine, vec![size * 1.35, 0.0], 6, sway);
        b.tube(PlantPart::Painted, &stud, |_, _| 1.0);
    }
}

fn mushroom(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::Mushroom, v);
    let mut b = PlantBuilder::new(Normals::AsGiven);
    match v {
        0 => {
            let stem = [(0.2, 0.0), (0.21, 0.25), (0.13, 0.62)];
            turned(&mut b, Vec3::ZERO, PALE, 7, &stem);
            let cap = Cap {
                at: Vec3::ZERO,
                rim_y: 0.58,
                reach: 0.46,
                rise: 0.42,
            };
            cap.draw(&mut b, BUN, BUN_PORES, 10);
        }
        1 => {
            // A tuft leaning out from one foot.
            let turn = rng.range(0.0, TAU);
            for (k, height) in [1.0, 0.8, 0.62, 0.72].into_iter().enumerate() {
                let out = heading(turn + k as f32 * 1.9);
                let at = out * if k == 0 { 0.0 } else { 0.32 };
                let stem = [(0.055, 0.0), (0.045, height - 0.16)];
                turned(&mut b, at, PALE, 4, &stem);
                let cap = Cap {
                    at,
                    rim_y: height - 0.2,
                    reach: 0.25 * height.sqrt(),
                    rise: 0.2,
                };
                let rings = [1.0, 0.55, 0.0].map(|s| cap.ring(s));
                turned(&mut b, at, HONEY, 6, &rings);
                cap.gills(&mut b, GILLS, 6);
            }
        }
        _ => {
            turned(&mut b, Vec3::ZERO, PALE, 5, &[(0.075, 0.0), (0.04, 0.86)]);
            // The ring left on its stem.
            turned(&mut b, Vec3::ZERO, WART, 6, &[(0.1, 0.6), (0.04, 0.66)]);
            let cap = Cap {
                at: Vec3::ZERO,
                rim_y: 0.82,
                reach: 0.52,
                rise: 0.16,
            };
            cap.draw(&mut b, PARASOL, GILLS, 10);
            // The dark boss at its crown.
            let boss = [(0.13, 0.965), (0.0, 1.02)];
            turned(&mut b, Vec3::ZERO, PARASOL_SCALES, 6, &boss);
        }
    }
    b.finish()
}

fn fly_agaric(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::FlyAgaric, v);
    let mut b = PlantBuilder::new(Normals::AsGiven);
    let at = Vec3::ZERO;
    // The cap, the stem's half width, its warts' half width, and how many stand in the rings
    // round the one at the crown.
    let (rim_y, reach, rise, stem, wart, rings): (f32, f32, f32, f32, f32, [usize; 2]) = [
        (0.42, 0.4, 0.56, 0.15, 0.1, [4, 7]),
        (0.62, 0.52, 0.36, 0.09, 0.105, [4, 7]),
        (0.84, 0.66, 0.15, 0.075, 0.115, [5, 7]),
    ][v];
    // A swollen foot under a white stem.
    let foot = [
        (stem * 1.7, 0.0),
        (stem * 1.5, 0.1),
        (stem, 0.24),
        (stem * 0.85, rim_y),
    ];
    turned(&mut b, at, WART, 6, &foot);
    // The skirt, once the cap has opened.
    if v > 0 {
        let skirt = [(stem * 2.1, rim_y - 0.24), (stem * 0.9, rim_y - 0.12)];
        turned(&mut b, at, WART, 7, &skirt);
    }
    let cap = Cap {
        at,
        rim_y,
        reach,
        rise,
    };
    cap.draw(&mut b, RED, WART, 10);
    cap.wart(&mut b, 0.02, 0.0, wart);
    for (ring, s) in rings.into_iter().zip([0.4, 0.76]) {
        let turn = rng.range(0.0, TAU);
        for k in 0..ring {
            let angle = turn + TAU * (k as f32 + rng.range(-0.2, 0.2)) / ring as f32;
            let size = wart * rng.range(0.65, 1.05);
            let s = s + rng.range(-0.06, 0.06);
            cap.wart(&mut b, s, angle, size);
        }
    }
    b.finish()
}

fn woodland_mushroom(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::WoodlandMushroom, v);
    let mut b = PlantBuilder::new(Normals::AsGiven);
    match v {
        0 => {
            let turn = rng.range(0.0, TAU);
            for (k, h) in [1.0f32, 0.7, 0.5].into_iter().enumerate() {
                let at = heading(turn + k as f32 * 2.3) * if k == 0 { 0.0 } else { 0.55 };
                let lobes: Vec<f32> = (0..8).map(|_| rng.range(0.84, 1.14)).collect();
                // A funnel, its rim wavy, and the hollow it opens into.
                let wavy = |ring: usize, side: usize| if ring > 1 { lobes[side] } else { 1.0 };
                let funnel = [(0.1 * h, 0.0), (0.13 * h, 0.45 * h), (0.5 * h, h)];
                turned_with(&mut b, at, GOLD_FOLDS, 8, &funnel, wavy);
                let hollow = [(0.0, 0.8 * h), (0.5 * h, h)];
                b.paint(GOLD);
                b.hollow(at, hollow, 8, sway, |side| lobes[side]);
            }
        }
        1 => {
            turned(&mut b, Vec3::ZERO, PALE, 5, &[(0.06, 0.0), (0.05, 0.4)]);
            // Shaggy: each ring's scales stand out in turn.
            let shaggy = |ring: usize, side: usize| {
                if (ring + side).is_multiple_of(2) {
                    1.12
                } else {
                    0.9
                }
            };
            let hem = [(0.19, 0.27), (0.185, 0.36)];
            turned_with(&mut b, Vec3::ZERO, INK, 9, &hem, shaggy);
            let cap = [(0.185, 0.36), (0.175, 0.52), (0.155, 0.7), (0.115, 0.87)];
            turned_with(&mut b, Vec3::ZERO, INK_CAP, 9, &cap, shaggy);
            let crown = [(0.115, 0.87), (0.075, 0.96), (0.0, 1.0)];
            turned(&mut b, Vec3::ZERO, INK_CROWN, 9, &crown);
        }
        _ => {
            // A ball a little wider than high, its foot tucked under.
            let lumps: Vec<f32> = (0..60).map(|_| rng.range(0.95, 1.05)).collect();
            let ball = [
                (0.24, 0.0),
                (0.49, 0.2),
                (0.58, 0.46),
                (0.5, 0.74),
                (0.27, 0.94),
            ];
            let lumpy = |ring: usize, side: usize| lumps[ring * 11 + side];
            turned_with(&mut b, Vec3::ZERO, PUFFBALL, 11, &ball, lumpy);
            let crown = [(0.27, 0.94), (0.0, 1.0)];
            turned_with(&mut b, Vec3::ZERO, PUFFBALL, 11, &crown, |_, side| {
                lumps[44 + side]
            });
        }
    }
    b.finish()
}

fn tropical_mushroom(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::TropicalMushroom, v);
    let mut b = PlantBuilder::new(Normals::AsGiven);
    let turn = rng.range(0.0, TAU);
    match v {
        0 => {
            // The egg it broke from, the hollow stem and the slimy head with its white eye.
            turned(
                &mut b,
                Vec3::ZERO,
                PALE,
                6,
                &[(0.14, 0.0), (0.12, 0.09), (0.06, 0.13)],
            );
            turned(&mut b, Vec3::ZERO, LACE, 6, &[(0.065, 0.1), (0.05, 0.84)]);
            let head = [(0.12, 0.8), (0.105, 0.91), (0.045, 0.99)];
            turned(&mut b, Vec3::ZERO, SLIME, 7, &head);
            turned(&mut b, Vec3::ZERO, LACE, 5, &[(0.045, 0.985), (0.0, 1.0)]);
            // The veil: cords flaring from under the head, tied by two hoops.
            b.paint(LACE);
            let ribs = 8;
            let cord = |k: usize, t: f32| {
                let a = turn + TAU * k as f32 / ribs as f32;
                heading(a) * (0.09 + 0.29 * t.powf(0.8)) + Vec3::Y * (0.82 - 0.56 * t)
            };
            for k in 0..ribs {
                for (t0, t1) in [(0.0, 0.5), (0.5, 1.0)] {
                    b.strap(cord(k, t0), cord(k, t1), 0.016, sway);
                }
                b.strap(cord(k, 0.5), cord(k + 1, 0.5), 0.014, sway);
                b.strap(cord(k, 1.0), cord(k + 1, 1.0), 0.018, sway);
            }
        }
        1 => {
            for (k, h) in [1.0f32, 0.72, 0.85].into_iter().enumerate() {
                let at = heading(turn + k as f32 * TAU / 3.0) * 0.42;
                let goblet = [
                    (0.05, 0.0),
                    (0.045, 0.42 * h),
                    (0.27 * h, 0.66 * h),
                    (0.36 * h, h),
                ];
                turned(&mut b, at, CUP_OUTSIDE, 8, &goblet);
                b.paint(CUP);
                b.hollow(at, [(0.0, 0.6 * h), (0.36 * h, h)], 8, sway, |_| 1.0);
            }
        }
        _ => {
            for (k, h) in [1.0f32, 0.8, 0.62].into_iter().enumerate() {
                let at = heading(turn + k as f32 * TAU / 3.0) * 0.3;
                turned(&mut b, at, WIRE, 3, &[(0.018, 0.0), (0.014, h - 0.1)]);
                // Pleated: every other rib of the cap drawn in.
                let pleat = |ring: usize, side: usize| {
                    if ring == 0 && side % 2 == 1 {
                        0.82
                    } else {
                        1.0
                    }
                };
                let cap = [(0.24, h - 0.16), (0.17, h - 0.05), (0.0, h)];
                turned_with(&mut b, at, PINWHEEL, 10, &cap, pleat);
                turned_with(
                    &mut b,
                    at,
                    PALE,
                    10,
                    &[(0.24, h - 0.16), (0.0, h - 0.12)],
                    pleat,
                );
            }
        }
    }
    b.finish()
}
