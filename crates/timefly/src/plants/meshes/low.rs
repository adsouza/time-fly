//! The low LOD's pieces: crossed cards, flat crown cards, three-sided trunks and spires, all
//! built with [`Normals::OutOfAxis`](super::build::Normals::OutOfAxis) by their callers.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::build::{PlantBuilder, Tube, heading};
use crate::plants::material::PlantPart;

/// A three-sided trunk from the ground to `top` (6 triangles, open at the top: a crown or a
/// frond rosette covers it).
pub(super) fn trunk(b: &mut PlantBuilder, top: Vec3, r0: f32, r1: f32, sway: impl Fn(Vec3) -> f32) {
    b.tube(
        PlantPart::Bark,
        &Tube::along(vec![Vec3::ZERO, top], vec![r0, r1], 3, sway),
        |_, _| 1.0,
    );
}

/// A three-sided spire of `part` from `base` (`r` across) to a point at `tip` (3 triangles).
pub(super) fn spire(
    b: &mut PlantBuilder,
    part: PlantPart,
    base: Vec3,
    tip: Vec3,
    r: f32,
    sway: impl Fn(Vec3) -> f32,
) {
    b.tube(
        part,
        &Tube::along(vec![base, tip], vec![r, 0.0], 3, sway),
        |_, _| 1.0,
    );
}

/// A two-sided upright card through the plant's axis along `right`, its outline `levels` of
/// `(height, half-width)`.
pub(super) fn upright(
    b: &mut PlantBuilder,
    part: PlantPart,
    card: bool,
    right: Vec3,
    levels: &[(f32, f32)],
    sway: impl Fn(f32) -> f32,
) {
    b.upright_card(part, card, Vec3::ZERO, right, levels, sway);
}

/// A crown of leaf cards standing for the ellipsoid at `centre` with radii `extent`: `cards`
/// two-sided upright cards through its vertical axis, evenly turned, and with `flat` one
/// horizontal card for the view from above. The clump the shader paints fills about 0.8 of a
/// card, so the cards are a little larger than the crown.
pub(super) fn blob_crown(
    b: &mut PlantBuilder,
    centre: Vec3,
    extent: Vec3,
    cards: usize,
    flat: bool,
    sway: impl Fn(f32) -> f32 + Copy,
) {
    let w = extent.x.max(extent.z) * 1.15;
    let h = extent.y * 1.15;
    let axis = Vec3::new(centre.x, 0.0, centre.z);
    let turn = 0.3;
    let bottom = (centre.y - h).max(0.0);
    for k in 0..cards {
        let right = heading(turn + PI * k as f32 / cards as f32);
        b.upright_card(
            PlantPart::Leaf,
            true,
            axis,
            right,
            &[(bottom, w), (centre.y + h, w)],
            sway,
        );
    }
    if flat {
        let at = centre + Vec3::Y * (extent.y * 0.25);
        b.flat_card(at, w * 0.72, turn, sway(at.y));
    }
}

/// A broadleaf crown for the ellipsoid at `centre` with radii `extent`: two crossed upright
/// cards for the side view, and for the view from above a dome of five horizontal cards (one
/// on top, four round it a little lower and tipped out), each turned its own way, so the clumps the shader
/// paints overlap into a round, bumpy outline. One large flat card showed its five painted
/// lobes from above as a star, and with the upright cards' edges as spokes the tree read as a
/// palm (14 triangles).
pub(super) fn dome_crown(
    b: &mut PlantBuilder,
    centre: Vec3,
    extent: Vec3,
    sway: impl Fn(f32) -> f32 + Copy,
) {
    let w = extent.x.max(extent.z) * 1.15;
    let h = extent.y * 1.15;
    let axis = Vec3::new(centre.x, 0.0, centre.z);
    let turn = 0.3;
    let bottom = (centre.y - h).max(0.0);
    for k in 0..2 {
        let right = heading(turn + PI * k as f32 / 2.0);
        b.upright_card(
            PlantPart::Leaf,
            true,
            axis,
            right,
            &[(bottom, w), (centre.y + h, w * 0.85)],
            sway,
        );
    }
    let top = centre + Vec3::Y * (extent.y * 0.45);
    b.flat_card(top, w * 0.55, turn + 0.6, sway(top.y));
    for k in 0..4 {
        let a = turn + PI / 4.0 + PI / 2.0 * k as f32;
        let out = heading(a);
        let at = centre + out * (w * 0.4) + Vec3::Y * (extent.y * 0.05);
        // Tipped out and down like the dome's side, so from the side the crown rounds off
        // instead of standing in flat shelves.
        let facing = (Vec3::Y + out * 0.6).normalize();
        b.leaf_card(
            at,
            facing,
            a * 1.7,
            Vec2::splat(w * 0.5),
            facing,
            sway(at.y),
        );
    }
}
