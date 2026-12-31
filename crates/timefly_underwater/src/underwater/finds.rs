//! Lays the things lost in a city's canals on their bottom, in the shapes of
//! [`timefly_underwater_models::finds`].

use bevy::prelude::*;
use timefly_core::landmarks::channels::{Lost, Thing};
use timefly_underwater_models::finds::{SHADES, mesh};

use super::submerged::{SubmergedMaterial, submerged_material};

/// How far (radians) a thing has tipped from the way it usually lies.
const TIP: f32 = 0.22;

/// The things' meshes and the material they share, made when the first is seen.
pub(super) struct FindAssets {
    meshes: Vec<[Handle<Mesh>; SHADES]>,
    material: Handle<SubmergedMaterial>,
}

impl FindAssets {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<SubmergedMaterial>) -> FindAssets {
        FindAssets {
            meshes: Thing::ALL
                .iter()
                .map(|&thing| std::array::from_fn(|shade| meshes.add(mesh(thing, shade))))
                .collect(),
            material: materials.add(submerged_material(0.8)),
        }
    }

    /// `lost` lying at `at` on the bed.
    pub fn lying(&self, lost: &Lost, at: Vec3) -> impl Bundle {
        let shade = ((lost.shade * SHADES as f32) as usize).min(SHADES - 1);
        (
            Name::new(format!("Lost{:?}", lost.thing)),
            Mesh3d(self.meshes[lost.thing as usize][shade].clone()),
            MeshMaterial3d(self.material.clone()),
            Transform::from_translation(at).with_rotation(
                Quat::from_rotation_y(lost.turn) * Quat::from_rotation_x(lost.tip * TIP),
            ),
        )
    }
}
