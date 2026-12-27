//! Terrain paint from the dated OHM cap triangles and skyline footprints used by the meshes.
//! A 12 m survey cell holds sixteen 3 m roof samples. Only occupied 192 m pages are uploaded.

use std::sync::Weak;

use bevy::{asset::RenderAssetUsages, math::DVec2, prelude::*, render::storage::ShaderBuffer};
use timefly_core::region::grid::RegionGrid;
use timefly_core::vegetation::lattice::TileRect;

use super::{SettlementTiles, tiles::SettlementTileKey};
use crate::terrain::{TerrainMappedFeatures, TerrainScene, material::feature_rows};
pub(super) use timefly_settlement::mapped_roofs::*;

impl SettlementTiles {
    /// Regional crops and pumpkins read the same cells as the terrain's field paint. Roads,
    /// point proxies and open countryside contribute no cells; dated land cover comes first.
    pub fn mapped_block_excludes_farming(&self, grid: &RegionGrid, p: DVec2) -> bool {
        if !self.grid().is_some_and(|g| std::ptr::eq(g.as_ref(), grid)) {
            return false;
        }
        let cover = grid.surveyed_land().at(p.x, p.y);
        super::tiles::reaching_tiles(TileRect {
            min_m: p.to_array(),
            size_m: 0.,
        })
        .filter_map(|k| self.shown.get(&k))
        .any(|t| t.layout.survey.roofs.excludes_generated_fields(p, cover))
    }
}

#[derive(Default)]
pub(super) struct SurveyAtlas {
    base: Option<(Weak<RegionGrid>, Vec<[f32; 4]>)>,
    tiles: Vec<(SettlementTileKey, Entity)>,
}

/// Whether the atlas already paints the `shown` tiles: the same tiles in the same region, or
/// none before any region.
fn unchanged<T>(
    atlas: &SurveyAtlas,
    same_region: bool,
    shown: &[((SettlementTileKey, Entity), T)],
) -> bool {
    (same_region || (shown.is_empty() && atlas.base.is_none()))
        && shown.iter().map(|(id, _)| id).eq(atlas.tiles.iter())
}

/// On WebGL2, coalesce mapped-roof atlas rebuilds while settlement tiles stream in.
const MAPPED_ROOFS_COALESCE_TILES: usize = 8;

fn should_flush_roofs(
    same_region: bool,
    prev_len: usize,
    new_len: usize,
    settled: bool,
    coalesce: bool,
) -> bool {
    if !coalesce || settled || !same_region || prev_len == 0 || new_len == 0 {
        return true;
    }
    new_len.abs_diff(prev_len) >= MAPPED_ROOFS_COALESCE_TILES
}

pub(super) fn paint(
    scene: Option<Res<TerrainScene>>,
    tiles: Res<SettlementTiles>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut features: Option<ResMut<TerrainMappedFeatures>>,
    mut atlas: Local<SurveyAtlas>,
    mut changes: Option<ResMut<crate::terrain::ground_tiles::GroundChanges>>,
) {
    let Some(scene) = scene else {
        if let Some(features) = features.as_mut() {
            features.clear();
        }
        *atlas = SurveyAtlas::default();
        return;
    };
    let same_grid = tiles
        .grid()
        .is_some_and(|g| std::sync::Arc::ptr_eq(g, &scene.grid));
    let mut shown: Vec<_> = tiles
        .shown()
        .filter(|_| same_grid)
        .filter(|(_, t)| !t.layout.survey.roofs.is_empty())
        .map(|(k, t)| ((*k, t.entity), &*t.layout.survey.roofs))
        .collect();
    shown.sort_unstable_by_key(|(id, _)| *id);
    let weak = std::sync::Arc::downgrade(&scene.grid);
    let same_region = atlas.base.as_ref().is_some_and(|(g, _)| g.ptr_eq(&weak));
    if unchanged(&atlas, same_region, &shown) {
        return;
    }
    if !should_flush_roofs(
        same_region,
        atlas.tiles.len(),
        shown.len(),
        tiles.settled(),
        cfg!(all(feature = "webgl", target_arch = "wasm32")),
    ) {
        return;
    }
    let Some(features) = features.as_mut() else {
        return;
    };
    if shown.is_empty() {
        features.clear();
        *atlas = SurveyAtlas::default();
        return;
    }
    if !same_region {
        atlas.base = Some((weak, feature_rows(&scene.grid)));
    }
    let (ids, pages): (Vec<_>, Vec<_>) = shown.into_iter().unzip();
    if let Some(changes) = &mut changes {
        let areas = ids
            .iter()
            .map(|(_, e)| *e)
            .zip(pages.iter().map(|p| p.area()));
        changes.roofs(areas.collect());
    }
    let mut rows = atlas.base.as_ref().unwrap().1.clone();
    append_atlas(&mut rows, &pages);
    let mut buffer = ShaderBuffer::new(rows, RenderAssetUsages::RENDER_WORLD);
    buffer.label = "terrain features and mapped roof paint".into();
    features.set(&scene.grid, buffers.add(buffer));
    atlas.tiles = ids;
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use bevy::math::DVec3;
    use timefly_core::region::grid::RegionGrid;
    use timefly_settlement::ranking::Ranking;

    use super::*;
    use crate::settlement::scene_tests::{region, scene_app};
    use crate::settlement::tiles::{ShownTile, TileLayout};
    use crate::terrain::ground_tiles::GroundChanges;

    /// A tile with a mapped roof in the survey cell `(x, 0)`, or with none.
    fn tile(world: &mut World, key: SettlementTileKey, roof: Option<i32>) -> ShownTile {
        let mut layout = TileLayout::default();
        if let Some(x) = roof {
            Arc::make_mut(&mut layout.survey.roofs).cover(x, 0);
        }
        ShownTile {
            key,
            max_height_m: 0.0,
            kite_roofs: default(),
            pens: default(),
            layout: Arc::new(layout),
            field: default(),
            ranking: Ranking::of(&[], DVec3::ZERO),
            obstacles: Arc::from([]),
            entity: world.spawn_empty().id(),
            full: Vec::new(),
            block: Vec::new(),
            block_hidden: Vec::new(),
            occupied_slots: 0,
        }
    }

    fn put(app: &mut App, ix: i64, roof: Option<i32>) {
        let key = SettlementTileKey { ix, iz: 0 };
        let tile = tile(app.world_mut(), key, roof);
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles.shown.insert(key, tile);
    }

    /// The rows the ground reads the roofs from after a frame, if it reads any.
    fn painted(app: &mut App, grid: &Arc<RegionGrid>) -> Option<Handle<ShaderBuffer>> {
        app.update();
        let features = app.world().resource::<TerrainMappedFeatures>();
        features.for_grid(grid).cloned()
    }

    #[test]
    fn the_ground_is_painted_with_the_roofs_of_the_tiles_shown() {
        let grid = region(40.7, -74.0, 2026, |_, _| 5.0);
        let mut app = scene_app(&grid);
        app.init_resource::<SettlementTiles>()
            .init_resource::<GroundChanges>()
            .add_systems(PostUpdate, paint);
        // Tiles of no region, then of this one but without a mapped roof, paint nothing.
        put(&mut app, 0, None);
        assert_eq!(painted(&mut app, &grid), None);
        app.world_mut().resource_mut::<SettlementTiles>().grid = Some(grid.clone());
        assert_eq!(painted(&mut app, &grid), None);

        put(&mut app, 1, Some(0));
        let one = painted(&mut app, &grid).expect("the first roof is painted");
        assert_eq!(app.world().resource::<GroundChanges>().areas().len(), 1);
        assert_eq!(painted(&mut app, &grid), Some(one.clone()), "nothing new");
        put(&mut app, 2, Some(40));
        let two = painted(&mut app, &grid).expect("both roofs are painted");
        assert_ne!(one, two);
        assert_eq!(app.world().resource::<GroundChanges>().areas().len(), 2);

        // The last roof gone, the ground goes back to its own features.
        let mut tiles = app.world_mut().resource_mut::<SettlementTiles>();
        tiles.shown.retain(|key, _| key.ix == 0);
        assert_eq!(painted(&mut app, &grid), None);

        // And so it does when the region is left.
        put(&mut app, 1, Some(0));
        assert!(painted(&mut app, &grid).is_some());
        app.world_mut()
            .remove_resource::<crate::region::ActiveRegion>();
        app.update();
        assert_eq!(painted(&mut app, &grid), None);
    }

    #[test]
    fn roofs_coalesce_during_webgl_streaming_and_flush_on_boundaries() {
        assert!(should_flush_roofs(true, 1, 2, false, false));
        assert!(should_flush_roofs(false, 1, 2, false, true));
        assert!(should_flush_roofs(true, 0, 1, false, true));
        assert!(should_flush_roofs(true, 3, 0, false, true));
        assert!(should_flush_roofs(true, 1, 2, true, true));
        assert!(!should_flush_roofs(true, 1, 7, false, true));
        assert!(should_flush_roofs(true, 1, 9, false, true));
        assert!(!should_flush_roofs(true, 10, 4, false, true));
        assert!(should_flush_roofs(true, 10, 2, false, true));
    }
}
