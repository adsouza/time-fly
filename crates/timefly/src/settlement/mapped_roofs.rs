//! Terrain paint from the dated OHM cap triangles and skyline footprints used by the meshes.
//! A 12 m survey cell holds sixteen 3 m roof samples. Only occupied 192 m pages are uploaded.
use std::collections::HashMap;

use bevy::{asset::RenderAssetUsages, math::DVec2, prelude::*, render::storage::ShaderBuffer};
use timefly_core::region::grid::RegionGrid;
use timefly_core::region::land_cover::Cover;
use timefly_core::settlement::city::survey::MAPPED_CELL_M;
use timefly_core::vegetation::lattice::TileRect;

use super::{SettlementTiles, tiles::SettlementTileKey};
use crate::terrain::{
    TerrainScene,
    material::{TerrainMaterial, feature_rows},
};

const PAGE: i32 = 16;
const SAMPLES: i32 = 4;
const MAPPED: u32 = 1 << 28;
// Measured skyline pieces share an entity pool. Keep their projected roofs at all distances
// so exhausting that pool never replaces them with invented houses or empty ground.
const POOLED: u32 = 1 << 29;
type PageKey = (i32, i32);
type Page = [u32; (PAGE * PAGE) as usize];

#[derive(Debug, Default, Clone)]
pub(super) struct RoofPages {
    pages: HashMap<PageKey, Box<Page>>,
}

impl RoofPages {
    fn cell(&mut self, x: i32, z: i32) -> &mut u32 {
        let page = self
            .pages
            .entry((x.div_euclid(PAGE), z.div_euclid(PAGE)))
            .or_insert_with(|| Box::new([0; (PAGE * PAGE) as usize]));
        &mut page[(z.rem_euclid(PAGE) * PAGE + x.rem_euclid(PAGE)) as usize]
    }

    #[cfg(test)]
    pub(super) fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }

    fn excludes_generated_fields(&self, p: DVec2, cover: Option<Cover>) -> bool {
        if cover.is_some() {
            return false;
        }
        let cell = (p / MAPPED_CELL_M).floor().as_ivec2();
        let page = (cell.x.div_euclid(PAGE), cell.y.div_euclid(PAGE));
        self.pages.get(&page).is_some_and(|p| {
            p[(cell.y.rem_euclid(PAGE) * PAGE + cell.x.rem_euclid(PAGE)) as usize] & MAPPED != 0
        })
    }

    pub(super) fn cover(&mut self, x: i32, z: i32) {
        *self.cell(x, z) |= MAPPED;
    }

    /// Rasterize sample centres between the two crossings of each horizontal scanline. Caps
    /// already exclude all interior rings. OR joins wings and the independent building parts.
    pub(super) fn triangle(&mut self, cap: [DVec2; 3], rgb: [u8; 3], pooled: bool) {
        let [r, g, b] = rgb.map(|v| u32::from(v >> 4));
        let colour = (((r << 8) | (g << 4) | b) << 16) | if pooled { POOLED } else { 0 };
        let [a, b, c] = cap.map(|p| p * (f64::from(SAMPLES) / MAPPED_CELL_M));
        let first = |v: f64| (v - 0.5).ceil() as i32;
        for z in first(a.y.min(b.y).min(c.y))..first(a.y.max(b.y).max(c.y)) {
            let y = f64::from(z) + 0.5;
            let mut left = f64::INFINITY;
            let mut right = f64::NEG_INFINITY;
            for (p, q) in [(a, b), (b, c), (c, a)] {
                if (p.y > y) != (q.y > y) {
                    let x = p.x + (q.x - p.x) * (y - p.y) / (q.y - p.y);
                    left = left.min(x);
                    right = right.max(x);
                }
            }
            let mut x = first(left);
            let end = first(right);
            while x < end {
                let cx = x.div_euclid(SAMPLES);
                let next = end.min((cx + 1) * SAMPLES);
                let bits = ((1u32 << (next - x)) - 1)
                    << (z.rem_euclid(SAMPLES) * SAMPLES + x.rem_euclid(SAMPLES));
                let cell = self.cell(cx, z.div_euclid(SAMPLES));
                *cell = merge(*cell, MAPPED | colour | bits);
                x = next;
            }
        }
    }
}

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

fn merge(a: u32, b: u32) -> u32 {
    // Where overlapping roofs at a pixel share a colour slot, use a stable representative.
    ((a | b) & (MAPPED | POOLED | 0xffff)) | ((a & 0x0fff0000).max(b & 0x0fff0000))
}

/// Absolute page directory and packed sample masks after the immutable terrain features. The
/// final row gives the header index; a zero trailer on the ordinary feature buffer disables it.
fn append_atlas(rows: &mut Vec<[f32; 4]>, tiles: &[&RoofPages]) {
    let keys = tiles.iter().flat_map(|tile| tile.pages.keys().copied());
    let Some(((min_x, min_z), (max_x, max_z))) = keys.map(|k| (k, k)).reduce(|(lo, hi), (a, b)| {
        (
            (lo.0.min(a.0), lo.1.min(a.1)),
            (hi.0.max(b.0), hi.1.max(b.1)),
        )
    }) else {
        return;
    };
    let width = (max_x - min_x + 1) as usize;
    let height = (max_z - min_z + 1) as usize;
    let header = rows.len();
    rows.push([min_x as f32, min_z as f32, width as f32, height as f32]);
    rows.resize(rows.len() + (width * height).div_ceil(4), [0.; 4]);
    for tile in tiles {
        for (&(x, z), page) in &tile.pages {
            let i = (z - min_z) as usize * width + (x - min_x) as usize;
            let first = rows[header + 1 + i / 4][i % 4] as usize;
            let (words, _) = page.as_chunks::<4>();
            if first == 0 {
                rows[header + 1 + i / 4][i % 4] = rows.len() as f32;
                rows.extend(words.iter().map(|word| word.map(f32::from_bits)));
            } else {
                for (row, word) in rows[first..].iter_mut().zip(words) {
                    for (out, bits) in row.iter_mut().zip(word) {
                        *out = f32::from_bits(merge(out.to_bits(), *bits));
                    }
                }
            }
        }
    }
    let mut trailer = rows[header - 1];
    trailer[0] = header as f32;
    rows.push(trailer);
}

#[derive(Default)]
pub(super) struct SurveyAtlas {
    base: Option<(AssetId<TerrainMaterial>, Vec<[f32; 4]>)>,
    tiles: Vec<(SettlementTileKey, Entity)>,
}

pub(super) fn paint(
    scene: Option<Res<TerrainScene>>,
    tiles: Res<SettlementTiles>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut materials: ResMut<Assets<TerrainMaterial>>,
    mut atlas: Local<SurveyAtlas>,
) {
    let Some(scene) = scene else {
        *atlas = SurveyAtlas::default();
        return;
    };
    let same_grid = tiles
        .grid()
        .is_some_and(|g| std::sync::Arc::ptr_eq(g, &scene.grid));
    let mut shown: Vec<_> = tiles
        .shown()
        .filter(|_| same_grid)
        .filter(|(_, t)| !t.layout.survey.roofs.pages.is_empty())
        .map(|(k, t)| ((*k, t.entity), &*t.layout.survey.roofs))
        .collect();
    shown.sort_unstable_by_key(|(id, _)| *id);
    let same_region = atlas
        .base
        .as_ref()
        .is_some_and(|(id, _)| *id == scene.material.id());
    if (same_region || (shown.is_empty() && atlas.base.is_none()))
        && shown.iter().map(|(id, _)| id).eq(atlas.tiles.iter())
    {
        return;
    }
    let Some(mut material) = materials.get_mut(&scene.material) else {
        return;
    };
    if shown.is_empty() {
        material.extension.volcanic_features = scene.volcanic_features.clone();
        *atlas = SurveyAtlas::default();
        return;
    }
    if !same_region {
        atlas.base = Some((scene.material.id(), feature_rows(&scene.grid)));
    }
    let (ids, pages): (Vec<_>, Vec<_>) = shown.into_iter().unzip();
    let mut rows = atlas.base.as_ref().unwrap().1.clone();
    append_atlas(&mut rows, &pages);
    let mut buffer = ShaderBuffer::new(rows, RenderAssetUsages::RENDER_WORLD);
    buffer.label = "terrain features and mapped roof paint".into();
    material.extension.volcanic_features = buffers.add(buffer);
    atlas.tiles = ids;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::survey::{CHUNK_M, MESH_RANGE_M};

    fn word(rows: &[[f32; 4]], x: i32, z: i32) -> u32 {
        let header = rows.last().unwrap()[0] as usize;
        if header == 0 {
            return 0;
        }
        let [px, pz, w, h] = rows[header].map(|f| f as i32);
        let i = x.div_euclid(PAGE) - px;
        let j = z.div_euclid(PAGE) - pz;
        if !(0..w).contains(&i) || !(0..h).contains(&j) {
            return 0;
        }
        let i = (j * w + i) as usize;
        let page = rows[header + 1 + i / 4][i % 4] as usize;
        if page == 0 {
            return 0;
        }
        let i = (z.rem_euclid(PAGE) * PAGE + x.rem_euclid(PAGE)) as usize;
        rows[page + i / 4][i % 4].to_bits()
    }

    fn rectangle(page: &mut RoofPages, x: f64, z: f64, width: f64, depth: f64) {
        let a = DVec2::new(x, z);
        let b = a + DVec2::new(width, 0.);
        let c = a + DVec2::new(width, depth);
        let d = a + DVec2::new(0., depth);
        for t in [[a, b, c], [d, c, a]] {
            page.triangle(t, [176, 80, 32], true);
        }
    }

    #[test]
    fn courtyard_and_cross_tile_roofs_keep_their_surveyed_shapes() {
        let mut west = RoofPages::default();
        let mut east = RoofPages::default();
        // An L extending across both zero axes, with an empty courtyard inside the survey.
        rectangle(&mut west, -12., -12., 6., 24.);
        rectangle(&mut east, -6., 6., 18., 6.);
        west.cover(0, -1);
        // A separate occupied page leaves an empty directory slot in between.
        west.cover(40, 0);
        let mut rows = vec![[0., 7., 0., 0.]];
        append_atlas(&mut rows, &[&east, &west]);
        assert_eq!(rows.last().unwrap()[1], 7.); // basin header survives streaming
        assert_eq!(word(&rows, -1, -1) & 0xffff, 0x3333);
        assert_eq!(word(&rows, -1, 0) & 0xffff, 0xff33);
        assert_eq!(word(&rows, 0, 0) & 0xffff, 0xff00);
        assert_eq!(word(&rows, 0, -1), MAPPED);
        assert_eq!(word(&rows, 0, 0) >> 16, (MAPPED | POOLED) >> 16 | 0xb52);
        assert_eq!(word(&rows, 19, 0), 0);
        assert_eq!(word(&rows, -50, 4), 0);
    }

    #[test]
    fn dated_building_blocks_replace_only_inferred_farmland() {
        let mut roofs = RoofPages::default();
        roofs.cover(-1, 0);
        let courtyard = DVec2::new(-7., 2.);
        assert!(roofs.excludes_generated_fields(courtyard, None));
        assert!(!roofs.excludes_generated_fields(courtyard, Some(Cover::Crops)));
        assert!(!roofs.excludes_generated_fields(courtyard, Some(Cover::Open)));
        assert!(!roofs.excludes_generated_fields(DVec2::new(1., 2.), None));
    }

    #[test]
    fn off_world_and_empty_surveys_leave_the_ordinary_paint_untouched() {
        let mut rows = vec![[1.; 4], [0.; 4]];
        append_atlas(&mut rows, &[&RoofPages::default()]);
        assert_eq!(rows.len(), 2);
        assert_eq!(word(&rows, 0, 0), 0);
        let shader = include_str!("../../assets/shaders/terrain.wesl");
        for (name, value) in [("SURVEY_MESH_M", MESH_RANGE_M), ("SURVEY_CHUNK_M", CHUNK_M)] {
            assert!(shader.contains(&format!("const {name}: f32 = {value:.1};")));
        }
        assert_eq!(MAPPED_CELL_M, 12.);
    }
}
