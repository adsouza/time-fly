//! A headless app holding a terrain scene, for settlement tests.
use std::sync::Arc;

use bevy::{asset::AssetPlugin, prelude::*, render::storage::ShaderBuffer};
use timefly_core::region::grid::RegionGrid;

pub(crate) use timefly_shell::terrain::testkit::{enter, region};

use timefly_settlement::ranking::Ranking;
use timefly_settlement::tiles::{SettlementTileKey, TileLayout};

use crate::terrain::{add_terrain_systems, material::TerrainMaterial};

/// A headless app with the terrain systems, entered into `grid` and run until its scene exists.
pub(crate) fn scene_app(grid: &Arc<RegionGrid>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<ShaderBuffer>()
        .init_asset::<TerrainMaterial>()
        .init_asset::<StandardMaterial>()
        .init_asset::<crate::landmarks::surface::SurfaceMaterial>();
    add_terrain_systems(&mut app);
    enter(&mut app, grid);
    app
}

/// How high (m) the undersides of the moving boxes about the fly are.
pub(crate) fn moving_box_feet(moving: &crate::scene::obstacles::mobile::Mobile) -> Vec<f32> {
    use timefly_core::flight::obstacles::Obstacle;
    let foot = |o: &Obstacle| match o {
        Obstacle::MovingBox {
            centre_m, half_m, ..
        } => Some(centre_m.y as f32 - half_m.y),
        _ => None,
    };
    moving.0.iter().filter_map(foot).collect()
}

/// The tile `key` on `entity` as it is drawn with nothing but what is in its `layout`.
pub(crate) fn shown_tile(
    key: SettlementTileKey,
    entity: Entity,
    layout: TileLayout,
) -> crate::settlement::tiles::ShownTile {
    crate::settlement::tiles::ShownTile {
        key,
        max_height_m: 0.0,
        kite_roofs: default(),
        pens: default(),
        layout: Arc::new(layout),
        field: default(),
        ranking: Ranking::of(&[], bevy::math::DVec3::ZERO),
        obstacles: Arc::from([]),
        entity,
        full: Vec::new(),
        block: Vec::new(),
        block_hidden: Vec::new(),
        occupied_slots: 0,
    }
}
