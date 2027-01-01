//! A headless app holding a terrain scene, for tests of the systems that follow the region, here and
//! in the crates on the shell (through the `test-support` feature).
use std::sync::Arc;

use bevy::{asset::AssetPlugin, prelude::*, render::storage::ShaderBuffer};
use timefly_core::{
    deep_time::YearsBp,
    geo::{geo_to_render, latlon_to_geo},
    region::grid::{Field, RegionSpec},
    region::{APRON_SIZE_M, REGION_SIZE_M, frame::RegionFrame, grid::RegionGrid},
};

use crate::region::ActiveRegion;
use crate::terrain::{TerrainScene, add_terrain_systems, material::TerrainMaterial};

/// A dry region at (`lat`, `lon`) in `year`, with ground `height(x, z)` (m, region-local).
pub fn region(lat: f64, lon: f64, year: i32, height: impl Fn(f64, f64) -> f32) -> Arc<RegionGrid> {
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
pub fn scene_app(grid: &Arc<RegionGrid>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<ShaderBuffer>()
        .init_asset::<TerrainMaterial>()
        .init_asset::<StandardMaterial>();
    add_terrain_systems(&mut app);
    enter(&mut app, grid);
    app
}

/// Makes `grid` the active region and runs `app` until the terrain scene holds it.
pub fn enter(app: &mut App, grid: &Arc<RegionGrid>) {
    app.insert_resource(ActiveRegion {
        grid: grid.clone(),
        frame: RegionFrame {
            center: grid.spec.center,
        },
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    for step in 0.. {
        let ready = app
            .world()
            .get_resource::<TerrainScene>()
            .is_some_and(|s| Arc::ptr_eq(&s.grid, grid) && s.steps_remaining() == 0);
        if ready {
            return;
        }
        if step >= 8 {
            assert!(
                std::time::Instant::now() < deadline,
                "the terrain scene never held the region"
            );
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        app.update();
    }
}
