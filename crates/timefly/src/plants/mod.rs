//! Plants in region worlds (M4 design §5.3–§5.4): kinds generated in code, placed around the fly
//! and drawn through instanced scatter pools ([`crate::scatter::ScatterPool`]) with their own
//! material.
//!
//! - [`crowds`]: on the web, all the plants of a mesh drawn at once instead of an entity each.
//! - [`material`]: the plants' material and shader (`plants.wesl`): their vertex layout and part
//!   codes, the instance tag (biome, era and seed), painterly sway, foliage that dithers out near
//!   the camera, Bevy's dithered LOD crossfade, palette tinting and base darkening.
//! - [`meshes`]: every kind's meshes, generated in code: three variants, a full and a low LOD
//!   (ground kinds one), each split into an opaque and a foliage mesh.
//! - [`thinning`]: draw-time distance thinning, the per-instance cap fade and the far colour
//!   blend, so the caps and the ranges agree (ruling R9-1).
//! - [`obstacles`]: the trunks and boulders near the fly that it collides with (M4 Task 11).
//! - [`tier`]: the plant tiers (native, web) and each size class's ranges and cap.
//! - [`tiles`]: the tiles of plants streamed around the camera (placement itself is
//!   `timefly_core::vegetation::place`, pure), one pool per (kind, LOD, material) a tile holds;
//!   the boulder fields' tiles too (M4 Task 10), their pools drawn with the scatter material.
//!
//! [`PlantPlugin`] is all of it; [`add_headless_plant_systems`] the same without the renderer,
//! for tests that set [`tiles::PlantView`] themselves.

mod beach;
mod canopy;
mod coconuts;
mod crops;
pub mod crowds;
mod flytraps;
mod fruit;
mod mangroves;
pub mod material;
pub mod meshes;
pub mod obstacles;
mod park;
mod sandcastles;
pub mod thinning;

pub mod tiles;

use bevy::prelude::*;

pub use material::{
    PlantExtension, PlantLook, PlantMaterial, PlantMaterialPlugin, PlantPart, PlantSurface,
    plant_material,
};
pub use tiles::{PlantSettings, PlantTiles, PlantsChanged};

/// The plants: their material, meshes and tile streaming, following the terrain scene and its
/// camera.
pub struct PlantPlugin;

impl Plugin for PlantPlugin {
    #[tracing::instrument(name = "PlantPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_plugins(PlantMaterialPlugin);
        canopy::add_systems(app);
        coconuts::install(app);
        flytraps::install(app);
        mangroves::install(app);
        fruit::install(app);
        crops::install(app);
        beach::install(app);
        sandcastles::install(app);
        park::install(app);
        tiles::add_plant_tile_systems(app);
        crowds::add_crowd_systems(app);
        app.add_plugins(crowds::CrowdDrawPlugin);
        obstacles::add_obstacle_systems(app);
        app.add_systems(
            PostUpdate,
            tiles::sync_plant_view
                .in_set(crate::scene::PlantViewSystems)
                .before(crate::scene::PlantTileSystems),
        );
    }
}

/// Everything but the renderer and the terrain (headless tests): the render origin, the scatter
/// pools' steps and anchors (the scatter material's and the plants'), and the tile streaming
/// from a [`tiles::PlantView`] the test writes. The app needs `Assets<Mesh>`, `Assets<Image>`
/// and `Assets<PlantMaterial>`.
pub fn add_headless_plant_systems(app: &mut App) {
    crate::scatter::add_scatter_systems(app);
    material::add_plant_material_systems(app);
    tiles::add_plant_tile_systems(app);
    crowds::add_crowd_systems(app);
    obstacles::add_obstacle_systems(app);
}
