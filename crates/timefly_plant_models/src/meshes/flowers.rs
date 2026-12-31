//! The wild flowers, their petals and stems painted in their own colours
//! ([`PlantPart::Painted`]):
//!
//! - [`daisy`]: a drift of oxeye daisies on wiry stems, at most [`FLOWER_TRIANGLES`] triangles.
//! - [`wild_tulip`]: three short tulips between broad grey-green leaves; red, yellow, or white
//!   with a yellow heart by the variant.
//! - [`corn_poppy`]: scarlet bowls with a black heart on hairy stems.
//! - [`golden_poppy`]: a clump of orange cups over feathery blue-green leaves.
//! - [`heather`]: a mound of dark sprigs, each ending in a purple spike.
//! - [`wild_rose`]: the plain shrub set with pink flowers.
//! - [`bougainvillea`]: the plain shrub, most of its leaf cards in the bracts' magenta
//!   ([`LEAF_BRACT`]).

use std::f32::consts::TAU;

use crate::prelude::*;
use timefly_core::vegetation::kinds::PlantKind;

use super::PlantVariantMeshes;
use super::build::{PlantBuilder, Rng, Tube, heading};
use super::understorey::{Bush, bush};
use crate::look::{LEAF_BRACT, LEAF_CANOPY, PlantPart};
use timefly_core::vegetation::kinds::PlantLod;

/// The most triangles of a low flower: more than a grass tuft's, as it is looked at closely.
pub const FLOWER_TRIANGLES: usize = 280;
/// The most triangles of a rose bush in flower.
pub const ROSE_TRIANGLES: usize = 500;

/// Colours (linear).
const STEM: [f32; 3] = [0.09, 0.17, 0.035];
const STRAP_LEAF: [f32; 3] = [0.13, 0.22, 0.09];
const WHITE: [f32; 3] = [0.86, 0.86, 0.82];
const WHITE_BACK: [f32; 3] = [0.6, 0.63, 0.5];
const YOLK: [f32; 3] = [0.86, 0.5, 0.02];
const TULIPS: [[f32; 3]; 3] = [[0.68, 0.025, 0.02], [0.86, 0.6, 0.03], [0.84, 0.82, 0.72]];
const TULIP_HEARTS: [[f32; 3]; 3] = [[0.05, 0.02, 0.03], [0.7, 0.42, 0.02], [0.86, 0.56, 0.03]];
const SCARLET: [f32; 3] = [0.78, 0.03, 0.012];
const SCARLET_BACK: [f32; 3] = [0.6, 0.05, 0.03];
const POPPY_HEART: [f32; 3] = [0.012, 0.012, 0.01];
const ORANGE: [f32; 3] = [0.92, 0.27, 0.008];
const ORANGE_BACK: [f32; 3] = [0.88, 0.36, 0.02];
const ORANGE_HEART: [f32; 3] = [0.7, 0.13, 0.004];
const FEATHERY: [f32; 3] = [0.12, 0.21, 0.12];
const SPRIG: [f32; 3] = [0.06, 0.085, 0.03];
const HEATHER: [[f32; 3]; 3] = [[0.46, 0.13, 0.4], [0.56, 0.2, 0.46], [0.36, 0.09, 0.33]];
const PINK: [f32; 3] = [0.84, 0.2, 0.34];
const PINK_BACK: [f32; 3] = [0.72, 0.3, 0.38];

/// What builds a flower's variants.
pub(super) fn builder(kind: PlantKind) -> fn(usize, PlantLod) -> PlantVariantMeshes {
    match kind {
        PlantKind::Daisy => |v, _| daisy(v),
        PlantKind::WildTulip => |v, _| wild_tulip(v),
        PlantKind::CornPoppy => |v, _| corn_poppy(v),
        PlantKind::GoldenPoppy => |v, _| golden_poppy(v),
        PlantKind::Heather => |v, _| heather(v),
        PlantKind::WildRose => wild_rose,
        _ => bougainvillea,
    }
}

/// Stems bend from just above the ground up.
fn sway(p: Vec3) -> f32 {
    0.6 * (p.y - 0.01).clamp(0.0, 1.0)
}

fn daisy(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::Daisy, v);
    let mut b = PlantBuilder::new(super::build::Normals::AsGiven);
    let turn = rng.range(0.0, TAU);
    // How many stand in the drift, and how wide it is for its height.
    let (count, spread) = [(7, 1.0), (6, 0.75), (7, 1.25)][v];
    for k in 0..count {
        // Evenly over the disc, by the golden angle.
        let out = ((k as f32 + 0.3) / count as f32).sqrt() * spread;
        let root = heading(turn + k as f32 * 2.4) * (out * rng.range(0.8, 1.1));
        let height = if k == 0 { 1.0 } else { rng.range(0.62, 0.95) };
        let lean = heading(rng.range(0.0, TAU)) * rng.range(0.03, 0.14);
        let top = root + lean + Vec3::Y * height;
        b.paint(STEM);
        b.strap(root, top, 0.016, sway);
        // The heads look up and a little to the light in the south.
        let up = Vec3::Y + lean * 1.4 + Vec3::Z * 0.25;
        let petals = (10, rng.range(0.13, 0.17), 0.012);
        b.bloom((top, up), petals, [WHITE, YOLK, WHITE_BACK], sway(top));
    }
    b.finish()
}

fn corn_poppy(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::CornPoppy, v);
    let mut b = PlantBuilder::new(super::build::Normals::AsGiven);
    let turn = rng.range(0.0, TAU);
    let (count, spread) = [(6, 0.9), (5, 0.65), (6, 1.15)][v];
    for k in 0..count {
        let out = ((k as f32 + 0.3) / count as f32).sqrt() * spread;
        let root = heading(turn + k as f32 * 2.4) * (out * rng.range(0.8, 1.1));
        let height = if k == 0 { 1.0 } else { rng.range(0.6, 0.92) };
        let lean = heading(rng.range(0.0, TAU)) * rng.range(0.04, 0.16);
        let top = root + lean + Vec3::Y * (height - 0.06);
        b.paint(STEM);
        b.strap(root, top, 0.013, sway);
        for side in 0..3 {
            let out = heading(turn + k as f32 + side as f32 * TAU / 3.0);
            b.strap(root, root + out * 0.22 + Vec3::Y * 0.2, 0.03, sway);
        }
        let up = Vec3::Y + lean * 2.0;
        // Four broad petals, cupped.
        let petals = (4, rng.range(0.15, 0.19), 0.06);
        b.bloom(
            (top, up),
            petals,
            [SCARLET, POPPY_HEART, SCARLET_BACK],
            sway(top),
        );
    }
    b.finish()
}

fn golden_poppy(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::GoldenPoppy, v);
    let mut b = PlantBuilder::new(super::build::Normals::AsGiven);
    let turn = rng.range(0.0, TAU);
    let (count, spread) = [(8, 1.2), (7, 0.9), (8, 1.5)][v];
    for k in 0..count {
        let out = ((k as f32 + 0.3) / count as f32).sqrt() * spread;
        let root = heading(turn + k as f32 * 2.4) * (out * rng.range(0.85, 1.1));
        let height = if k == 0 { 1.0 } else { rng.range(0.62, 0.95) };
        let lean = heading(rng.range(0.0, TAU)) * rng.range(0.04, 0.2);
        let top = root + lean + Vec3::Y * (height - 0.12);
        b.paint(FEATHERY);
        b.strap(root, top, 0.016, sway);
        for side in 0..2 {
            let out = heading(turn + k as f32 * 1.7 + side as f32 * 2.6);
            b.strap(root, root + out * 0.34 + Vec3::Y * 0.36, 0.05, sway);
        }
        let petals = (4, rng.range(0.22, 0.28), 0.12);
        let up = Vec3::Y + lean;
        b.bloom(
            (top, up),
            petals,
            [ORANGE, ORANGE_HEART, ORANGE_BACK],
            sway(top),
        );
    }
    b.finish()
}

fn heather(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::Heather, v);
    let mut b = PlantBuilder::new(super::build::Normals::AsGiven);
    let turn = rng.range(0.0, TAU);
    let spread = [0.9, 0.75, 1.05][v];
    let count = 34;
    for k in 0..count {
        let share = (k as f32 + 0.4) / count as f32;
        let out = heading(turn + k as f32 * 2.4);
        let root = out * (share.sqrt() * spread * rng.range(0.8, 1.05));
        // A mound: the middle sprigs stand highest, the outer ones lean away.
        let height = (1.0 - 0.45 * share) * rng.range(0.82, 1.0);
        let tip = root + out * (0.3 * share) + Vec3::Y * height;
        let neck = root.lerp(tip, 0.45);
        b.paint(SPRIG);
        b.strap(root, neck, 0.045, sway);
        b.paint(HEATHER[k % 3]);
        b.strap(neck, tip, 0.042, sway);
    }
    b.finish()
}

fn wild_tulip(v: usize) -> PlantVariantMeshes {
    let mut rng = Rng::new(PlantKind::WildTulip, v);
    let mut b = PlantBuilder::new(super::build::Normals::AsGiven);
    let turn = rng.range(0.0, TAU);
    for k in 0..3 {
        let root = heading(turn + k as f32 * TAU / 3.0) * rng.range(0.3, 0.55);
        let height = if k == 0 { 1.0 } else { rng.range(0.7, 0.9) };
        let lean = heading(rng.range(0.0, TAU)) * rng.range(0.0, 0.08);
        let at = |t: f32| root + lean * t + Vec3::Y * (height * t);
        b.paint(STEM);
        b.strap(at(0.0), at(0.72), 0.022, sway);
        // The cup: six petals drawn in at the rim to their points.
        b.paint(TULIPS[v]);
        let spine = [0.68, 0.74, 0.88, 1.0].map(at).to_vec();
        let cup = Tube::along(spine, vec![0.02, 0.12, 0.15, 0.12], 6, sway);
        b.tube(PlantPart::Painted, &cup, |ring, side| {
            [1.0, 1.0, 1.0, [1.25, 0.8][side % 2]][ring]
        });
        b.paint(TULIP_HEARTS[v]);
        let (floor, rim) = ((0.0, 0.78 * height), (0.12, 0.985 * height));
        b.hollow(root + lean * 0.95, [floor, rim], 6, sway, |side| {
            [1.25, 0.8][side % 2]
        });
        b.paint(STRAP_LEAF);
        for side in 0..3 {
            let out = heading(turn + k as f32 * 2.1 + side as f32 * TAU / 3.0);
            let bend = root + out * 0.16 + Vec3::Y * (0.3 * height);
            b.strap(root, bend, 0.06, sway);
            b.strap(bend, bend + out * 0.2 + Vec3::Y * 0.14, 0.035, sway);
        }
    }
    b.finish()
}

fn wild_rose(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    let flowers = |b: &mut PlantBuilder, shape: &Bush| {
        let mut rng = Rng::new(PlantKind::WildRose, v);
        for k in 0..15 {
            let (centre, radius) = shape.lobes[k % shape.lobes.len()];
            let mut out = rng.direction();
            out.y = 0.7 * out.y + 0.25;
            let out = (out + (centre - shape.crown).normalize_or(Vec3::Y) * 0.5).normalize();
            // Proud of the leaf cards, and none below the bush's foot.
            let at = centre + out * (radius * rng.range(1.0, 1.15));
            if at.y < 0.08 {
                continue;
            }
            let petals = (5, rng.range(0.06, 0.08), 0.014);
            b.bloom(
                (at, out),
                petals,
                [PINK, YOLK, PINK_BACK],
                0.15 + 0.6 * at.y,
            );
        }
    };
    bush(PlantKind::WildRose, v, lod, |_| LEAF_CANOPY, flowers)
}

fn bougainvillea(v: usize, lod: PlantLod) -> PlantVariantMeshes {
    // Three cards in four are bracts; from afar, all of them.
    let tone = |card: usize| {
        if card % 4 == 3 {
            LEAF_CANOPY
        } else {
            LEAF_BRACT
        }
    };
    bush(PlantKind::Bougainvillea, v, lod, tone, |_, _| {})
}
