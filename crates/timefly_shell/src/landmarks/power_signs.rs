//! What a power plant carries besides its walls ([`timefly_landmarks::power`]): Megawatt Mogul's
//! logo on its halls and towers, and the steam and smoke over it, which go with the wind as the
//! chimneys' smoke does.

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use timefly_landmarks::models::{Lod, Model};
use timefly_landmarks::paintings::Painting;
use timefly_landmarks::power::plume_mesh;

use crate::scene::TERRAIN_LAYER;

/// A plant's logos and its steam as drawn, each in one mesh, where it has them.
#[derive(Default)]
pub(super) struct Drawn {
    logos: Option<Handle<Mesh>>,
    steam: Option<Handle<Mesh>>,
}

/// The two materials, one of each for all the plants.
#[derive(Default)]
pub(super) struct Looks {
    logo: Option<Handle<StandardMaterial>>,
    steam: Option<Handle<StandardMaterial>>,
}

/// Uploads what `m` carries, with the wind blowing toward `wind` in the model's own frame. From far
/// off a logo is less than a speck.
pub(super) fn upload(m: &Model, lod: Lod, wind: Vec2, meshes: &mut Assets<Mesh>) -> Drawn {
    let logos = m.logos.iter().cloned().reduce(Painting::with);
    Drawn {
        logos: logos
            .filter(|_| lod != Lod::Far)
            .map(|l| meshes.add(l.mesh())),
        steam: (!m.plumes.is_empty()).then(|| meshes.add(plume_mesh(&m.plumes, wind))),
    }
}

/// Puts them on the landmark `parent`.
pub(super) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    drawn: Option<&Drawn>,
    looks: &mut Looks,
    materials: &mut Assets<StandardMaterial>,
    images: Option<&mut Assets<Image>>,
) {
    let Some(drawn) = drawn else { return };
    let mut add = |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>| {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            NotShadowCaster,
            RenderLayers::layer(TERRAIN_LAYER),
            ChildOf(parent),
        ));
    };
    if let (Some(mesh), Some(images)) = (&drawn.logos, images) {
        let logo = looks
            .logo
            .get_or_insert_with(|| crate::signs::megawatt_mogul(materials, images));
        add(mesh, logo);
    }
    if let Some(mesh) = &drawn.steam {
        let steam = looks.steam.get_or_insert_with(|| {
            materials.add(StandardMaterial {
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            })
        });
        add(mesh, steam);
    }
}
