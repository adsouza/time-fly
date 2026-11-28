//! Headless tests of the plant tile streaming (M4 Task 9) through the public API: a synthetic
//! region grid, the plants' systems without the renderer or the terrain, and the view written
//! by the test.

use std::sync::Arc;
use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly::plants::tiles::{PlantTiles, PlantView, TileKey, needed_tiles};
use timefly::plants::{PlantMaterial, PlantSettings, PlantTier, add_headless_plant_systems};
use timefly::region::GenMode;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::terrain::LodSettings;
use timefly_core::vegetation::continent::Continent;
use timefly_core::vegetation::kinds::SizeClass;
use timefly_core::worldgen::biome::{BiomeClass, VegetationEra};
use timefly_core::worldgen::generate::{Field, RegionGrid, RegionSpec};
use timefly_core::worldgen::{APRON_SIZE_M, REGION_SIZE_M};

/// Flat rainforest 300 m up: inner 257 texels, apron 129.
fn rainforest() -> Arc<RegionGrid> {
    let field = |res: u32, size_m: f64| {
        let n = (res * res) as usize;
        let mut f = Field::dry(
            res,
            size_m,
            vec![300.0; n],
            vec![
                [
                    BiomeClass::TropicalRainforest as u8,
                    VegetationEra::Modern as u8,
                    0,
                    0
                ];
                n
            ],
        );
        for e in f.ecology.iter_mut() {
            *e = [0, Continent::Americas as u8, 40, 255];
        }
        f
    };
    Arc::new(RegionGrid {
        spec: RegionSpec {
            inner_res: 257,
            apron_res: 129,
            ..RegionSpec::new(geo_to_render(latlon_to_geo(-3.5, -62.0)), YearsBp(0.0), 1)
        },
        inner: field(257, REGION_SIZE_M),
        apron: field(129, APRON_SIZE_M),
        boulders: Vec::new(),
    })
}

fn plant_app(settings: PlantSettings) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<PlantMaterial>();
    add_headless_plant_systems(&mut app);
    app.insert_resource(settings);
    app
}

fn view(grid: &Arc<RegionGrid>, x: f64, z: f64, agl_m: f64, heading: DVec2) -> PlantView {
    PlantView {
        grid: grid.clone(),
        settings: LodSettings::region(),
        camera_local_m: DVec3::new(x, 300.0 + agl_m, z),
        heading,
    }
}

fn settle(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
        if app.world().resource::<PlantTiles>().settled() {
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("not settled within {frames} frames");
}

/// Placed one tile a frame at most (a placement budget of a nanosecond steps a few cells of the
/// nearest tile per frame), tiles are placed in priority order: nearest first, ahead of the
/// heading counted 1.5 times nearer.
#[test]
fn tiles_fill_nearest_first() {
    let mut app = plant_app(PlantSettings {
        tier: PlantTier::Native,
        mode: GenMode::Budgeted {
            budget: Duration::from_nanos(1),
        },
        caps: PlantTier::Native.caps(),
    });
    let grid = rainforest();
    let heading = DVec2::new(1.0, 0.0);
    let v = view(&grid, 40.0, -20.0, 3.0, heading);
    let camera = v.camera_local_m;
    app.insert_resource(v);
    // Only the ground plants' few tiles, for speed: the order rule is the same for every class.
    let mut placed: Vec<(u64, TileKey, f64)> = Vec::new();
    for _ in 0..20_000 {
        app.update();
        let tiles = app.world().resource::<PlantTiles>();
        placed = tiles
            .placed()
            .filter(|t| t.key.class == SizeClass::Ground)
            .map(|t| (t.order, t.key, t.priority_m))
            .collect();
        let ground = needed_tiles(SizeClass::Ground, 35.0, camera, 300.0, heading).len();
        if placed.len() == ground {
            break;
        }
    }
    placed.sort_by_key(|p| p.0);
    let want: Vec<TileKey> = needed_tiles(SizeClass::Ground, 35.0, camera, 300.0, heading)
        .iter()
        .map(|t| t.key)
        .collect();
    let got: Vec<TileKey> = placed.iter().map(|p| p.1).collect();
    assert_eq!(got, want, "placed in priority order");
    assert!(want.len() > 12, "{} tiles", want.len());
    // The nearest tile holds the camera, and a tile ahead comes before one as near behind.
    assert_eq!((got[0].ix, got[0].iz), (2, -2));
    let at = |ix: i64, iz: i64| got.iter().position(|k| (k.ix, k.iz) == (ix, iz)).unwrap();
    assert!(at(4, -2) < at(0, -2), "east (ahead) before west (behind)");
}

/// Over a class's cap the nearest tiles show and the farthest are hidden: every shown tile is
/// nearer than every hidden needed one, the shown instances stay under the cap, and one
/// warning is logged however long the camera stays.
#[test]
fn the_cap_hides_the_farthest_tiles() {
    let mut caps = PlantTier::Native.caps();
    caps[SizeClass::Tree as usize] = 9_000;
    let mut app = plant_app(PlantSettings {
        tier: PlantTier::Native,
        mode: GenMode::Parallel,
        caps,
    });
    let grid = rainforest();
    app.insert_resource(view(&grid, 10.0, 10.0, 5.0, DVec2::X));
    settle(&mut app, 2_000);
    let warnings = app.world().resource::<PlantTiles>().cap_warnings();
    for _ in 0..10 {
        app.update();
    }
    let tiles = app.world().resource::<PlantTiles>();
    let trees: Vec<_> = tiles
        .placed()
        .filter(|t| t.key.class == SizeClass::Tree)
        .collect();
    let shown: Vec<_> = trees.iter().filter(|t| t.shown).collect();
    let hidden: Vec<_> = trees.iter().filter(|t| !t.shown).collect();
    let count: usize = shown.iter().map(|t| t.plants.len()).sum();
    println!(
        "{} tree tiles shown ({count} trees), {} hidden",
        shown.len(),
        hidden.len()
    );
    assert!(count <= 9_000 && count > 4_000, "{count} trees shown");
    assert!(!hidden.is_empty(), "the cap should bite");
    let far_shown = shown.iter().map(|t| t.distance_m).fold(0.0, f64::max);
    let near_hidden = hidden.iter().map(|t| t.distance_m).fold(f64::MAX, f64::min);
    assert!(far_shown <= near_hidden, "{far_shown} vs {near_hidden}");
    // One warning per capped class (the rainforest's shrubs reach theirs too), not one a frame.
    assert!(tiles.cap_reached(SizeClass::Tree) && !tiles.cap_reached(SizeClass::Ground));
    let capped = [SizeClass::Tree, SizeClass::Shrub]
        .iter()
        .filter(|&&c| tiles.cap_reached(c))
        .count() as u32;
    assert_eq!((warnings, tiles.cap_warnings()), (capped, capped));
    // Tiles beyond the cap's reach are not placed at all: far fewer than the class needs.
    let needed = needed_tiles(
        SizeClass::Tree,
        1_200.0,
        DVec3::new(10.0, 305.0, 10.0),
        300.0,
        DVec2::X,
    )
    .len();
    assert!(
        trees.len() < needed / 2,
        "{} placed of {needed}",
        trees.len()
    );
    // The ground plants are under their cap: all shown.
    assert!(
        tiles
            .placed()
            .filter(|t| t.key.class == SizeClass::Ground)
            .all(|t| t.shown)
    );
}
