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
    pub(crate) fn mapped_block_excludes_farming(&self, grid: &RegionGrid, p: DVec2) -> bool {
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
