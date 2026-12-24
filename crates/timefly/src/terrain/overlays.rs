//! Overlay buffers bound into [`super::TerrainScene::paint`] by sibling presentation
//! features (`railways` cuttings and `settlement` mapped roof paint).
//!
//! Each sibling writes its own single-writer resource keyed by the region grid it built from.
//! The terrain applies both handles inside `PostUpdate` (after `RenderOriginSystems`) and during
//! `finish_replace`, so the paint and the material that follows it stay owned by `terrain` and a
//! staged replace never clobbers an overlay already published for the new grid.

use std::sync::{Arc, Weak};

use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use timefly_core::region::grid::RegionGrid;

use super::TerrainScene;
use super::holes::HoleArea;
use crate::gpu_table::table;

/// A region-scoped GPU overlay buffer handle.
#[derive(Default, Debug)]
struct Slot {
    buffer: Option<(Weak<RegionGrid>, Handle<ShaderBuffer>)>,
    version: u64,
}

impl Slot {
    fn set(&mut self, grid: &Arc<RegionGrid>, buffer: Handle<ShaderBuffer>) {
        let weak = Arc::downgrade(grid);
        let unchanged = self
            .buffer
            .as_ref()
            .is_some_and(|(g, h)| g.ptr_eq(&weak) && *h == buffer);
        if unchanged {
            return;
        }
        self.buffer = Some((weak, buffer));
        self.version = self.version.wrapping_add(1);
    }

    fn clear(&mut self) {
        if self.buffer.take().is_some() {
            self.version = self.version.wrapping_add(1);
        }
    }

    fn for_grid(&self, grid: &Arc<RegionGrid>) -> Option<&Handle<ShaderBuffer>> {
        let (g, h) = self.buffer.as_ref()?;
        g.ptr_eq(&Arc::downgrade(grid)).then_some(h)
    }
}

/// Railway cutting buffer overlay, written by `crate::railways`.
#[derive(Resource, Default, Debug)]
pub struct TerrainRailCuts {
    slot: Slot,
    /// Where the buffer's cuttings lie, for the patches that need their holes ([`super::holes`]).
    areas: Vec<HoleArea>,
}

impl TerrainRailCuts {
    /// Publishes `grid`'s cuttings: the shader's `buffer`, and the `areas` that hold every one.
    pub fn set(
        &mut self,
        grid: &Arc<RegionGrid>,
        buffer: Handle<ShaderBuffer>,
        areas: Vec<HoleArea>,
    ) {
        self.slot.set(grid, buffer);
        self.areas = areas;
    }

    pub fn clear(&mut self) {
        self.slot.clear();
        self.areas.clear();
    }

    pub(crate) fn for_grid(&self, grid: &Arc<RegionGrid>) -> Option<&Handle<ShaderBuffer>> {
        self.slot.for_grid(grid)
    }

    /// The areas holding `grid`'s cuttings.
    pub(super) fn areas_for(&self, grid: &Arc<RegionGrid>) -> &[HoleArea] {
        self.for_grid(grid).map_or(&[], |_| &self.areas)
    }

    /// Changes whenever the cuttings do.
    pub(super) fn version(&self) -> u64 {
        self.slot.version
    }
}

/// Mapped roof & ground-feature buffer overlay, written by `crate::settlement::mapped_roofs`.
#[derive(Resource, Default, Debug)]
pub struct TerrainMappedFeatures(Slot);

impl TerrainMappedFeatures {
    pub fn set(&mut self, grid: &Arc<RegionGrid>, buffer: Handle<ShaderBuffer>) {
        self.0.set(grid, buffer);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub(crate) fn for_grid(&self, grid: &Arc<RegionGrid>) -> Option<&Handle<ShaderBuffer>> {
        self.0.for_grid(grid)
    }
}

/// The buffers for `grid`: the overlays', falling back to the base handles.
fn handles_for<'a>(
    grid: &Arc<RegionGrid>,
    base: [&'a Handle<ShaderBuffer>; 2],
    rail_cuts: Option<&'a TerrainRailCuts>,
    features: Option<&'a TerrainMappedFeatures>,
) -> [&'a Handle<ShaderBuffer>; 2] {
    [
        rail_cuts.and_then(|o| o.for_grid(grid)).unwrap_or(base[0]),
        features.and_then(|o| o.for_grid(grid)).unwrap_or(base[1]),
    ]
}

/// Puts the active overlays on `scene`'s paint, or its own base buffers. An idle frame changes
/// nothing.
pub(super) fn apply_to_paint(
    scene: &mut TerrainScene,
    rail_cuts: Option<&TerrainRailCuts>,
    features: Option<&TerrainMappedFeatures>,
) {
    let base = [&scene.no_rail_cuts, &scene.volcanic_features];
    let [cuts, features] = handles_for(&scene.grid, base, rail_cuts, features);
    let (cuts, features) = (cuts.clone(), table(features));
    scene.paint.rail_cuts = cuts;
    scene.paint.volcanic_features = features;
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};

    fn test_grid() -> Arc<RegionGrid> {
        let center = geo_to_render(latlon_to_geo(0.0, 0.0));
        let empty = Field::dry(2, 1.0, vec![0.0; 4], vec![[0, 0, 0, 0]; 4]);
        Arc::new(RegionGrid {
            spec: RegionSpec {
                inner_res: 2,
                apron_res: 2,
                ..RegionSpec::new(center, YearsBp(0.0), 1)
            },
            inner: empty.clone(),
            apron: empty,
            boulders: Vec::new(),
        })
    }

    #[test]
    fn slot_matches_only_its_own_grid_and_tracks_versions() {
        let g1 = test_grid();
        let g2 = test_grid();
        let mut buffers = Assets::<ShaderBuffer>::default();
        let h1 = buffers.add(ShaderBuffer::new(vec![[1.0_f32; 4]], default()));
        let h2 = buffers.add(ShaderBuffer::new(vec![[2.0_f32; 4]], default()));

        let mut slot = Slot::default();
        assert_eq!(slot.version, 0);
        assert!(slot.for_grid(&g1).is_none());

        slot.set(&g1, h1.clone());
        assert_eq!(slot.version, 1);
        assert_eq!(slot.for_grid(&g1), Some(&h1));
        assert!(slot.for_grid(&g2).is_none());

        // Setting the same grid & handle is a no-op (keeps version unchanged).
        slot.set(&g1, h1.clone());
        assert_eq!(slot.version, 1);

        // Replacing with a new grid & handle bumps version and switches ownership.
        slot.set(&g2, h2.clone());
        assert_eq!(slot.version, 2);
        assert!(slot.for_grid(&g1).is_none());
        assert_eq!(slot.for_grid(&g2), Some(&h2));

        slot.clear();
        assert_eq!(slot.version, 3);
        assert!(slot.for_grid(&g2).is_none());
        slot.clear();
        assert_eq!(slot.version, 3);
    }

    #[test]
    fn overlays_keep_new_grid_handles_and_fall_back_for_old_grid() {
        let old_grid = test_grid();
        let new_grid = test_grid();
        let mut buffers = Assets::<ShaderBuffer>::default();
        let base_cuts = buffers.add(ShaderBuffer::new(vec![[0.0_f32; 4]], default()));
        let base_features = buffers.add(ShaderBuffer::new(vec![[0.0_f32; 4]], default()));
        let old_cuts = buffers.add(ShaderBuffer::new(vec![[1.0_f32; 4]], default()));
        let new_cuts = buffers.add(ShaderBuffer::new(vec![[2.0_f32; 4]], default()));
        let new_features = buffers.add(ShaderBuffer::new(vec![[3.0_f32; 4]], default()));

        let mut rail = TerrainRailCuts::default();
        let mut features = TerrainMappedFeatures::default();
        let areas = vec![[bevy::math::DVec2::ZERO, bevy::math::DVec2::ONE]];
        rail.set(&old_grid, old_cuts, areas.clone());
        assert_eq!(rail.areas_for(&old_grid), areas);
        assert!(rail.areas_for(&new_grid).is_empty());
        features.set(&new_grid, new_features.clone());

        let base = [&base_cuts, &base_features];

        // For the new grid: old rail overlay falls back to base, new features overlay is kept.
        assert_eq!(
            handles_for(&new_grid, base, Some(&rail), Some(&features)),
            [&base_cuts, &new_features]
        );

        // Once rail cuts publish for the new grid, finish_replace keeps both.
        rail.set(&new_grid, new_cuts.clone(), areas);
        assert_eq!(
            handles_for(&new_grid, base, Some(&rail), Some(&features)),
            [&new_cuts, &new_features]
        );

        // Clearing falls back cleanly to base handles.
        rail.clear();
        features.clear();
        assert_eq!(
            handles_for(&new_grid, base, Some(&rail), Some(&features)),
            base
        );
    }
}
