//! A headless app holding a terrain scene, for settlement tests.
use std::sync::Arc;

use bevy::{asset::AssetPlugin, prelude::*, render::storage::ShaderBuffer};
use timefly_core::{
    deep_time::YearsBp,
    geo::{geo_to_render, latlon_to_geo},
    region::grid::{Field, RegionSpec},
    region::{APRON_SIZE_M, REGION_SIZE_M, frame::RegionFrame, grid::RegionGrid},
};

use timefly_settlement::ranking::Ranking;
use timefly_settlement::tiles::{SettlementTileKey, TileLayout};

use crate::region::ActiveRegion;
use crate::terrain::{TerrainScene, add_terrain_systems, material::TerrainMaterial};

/// A dry region at (`lat`, `lon`) in `year`, with ground `height(x, z)` (m, region-local).
pub(crate) fn region(
    lat: f64,
    lon: f64,
    year: i32,
    height: impl Fn(f64, f64) -> f32,
) -> Arc<RegionGrid> {
    let field = |res: u32, size_m: f64| {
        let n = res as usize;
        let cell = size_m / f64::from(res - 1);
        let elevation = (0..n * n)
            .map(|k| {
                let (r, c) = ((k / n) as f64, (k % n) as f64);
                height(c * cell - size_m / 2., r * cell - size_m / 2.)
            })
            .collect();
        Field::dry(res, size_m, elevation, vec![[0, 0, 0, 255]; n * n])
    };
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 257,
            apron_res: 129,
            ..RegionSpec::new(
                geo_to_render(latlon_to_geo(lat, lon)),
                YearsBp::of_year(year),
                1,
            )
        },
        inner: field(257, REGION_SIZE_M),
        apron: field(129, APRON_SIZE_M),
        boulders: Vec::new(),
    })
}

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

/// Makes `grid` the active region and runs `app` until the terrain scene holds it.
pub(crate) fn enter(app: &mut App, grid: &Arc<RegionGrid>) {
    app.insert_resource(ActiveRegion {
        grid: grid.clone(),
        frame: RegionFrame {
            center: grid.spec.center,
        },
    });
    for _ in 0..8 {
        let ready = app
            .world()
            .get_resource::<TerrainScene>()
            .is_some_and(|s| Arc::ptr_eq(&s.grid, grid) && s.steps_remaining() == 0);
        if ready {
            return;
        }
        app.update();
    }
    panic!("the terrain scene never held the region");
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
