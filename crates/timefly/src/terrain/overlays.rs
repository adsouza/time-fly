//! Overlay buffers bound into [`super::TerrainScene::material`] by sibling presentation
//! features (`railways` cuttings and `settlement` mapped roof paint).
//!
//! Each sibling writes its own single-writer resource keyed by the region grid it built from.
//! The terrain applies both handles inside `PostUpdate` (after `RenderOriginSystems`) and during
//! `finish_replace`, so `Assets<TerrainMaterial>` stays owned by `terrain` and a staged replace
//! never clobbers an overlay already published for the new grid.

use std::sync::{Arc, Weak};

use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use timefly_core::region::grid::RegionGrid;

use super::TerrainScene;
use super::holes::HoleArea;
use super::material::TerrainMaterial;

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

/// Track the last overlay versions applied so idle frames never touch `Assets<TerrainMaterial>`.
#[derive(Default)]
pub(super) struct AppliedOverlays {
    grid: Weak<RegionGrid>,
    rail_version: u64,
    features_version: u64,
}

/// Apply active overlay handles for `grid` to `material`, falling back to base handles.
fn apply_handles(
    grid: &Arc<RegionGrid>,
    base_cuts: &Handle<ShaderBuffer>,
    base_features: &Handle<ShaderBuffer>,
    material: &mut TerrainMaterial,
    rail_cuts: Option<&TerrainRailCuts>,
    features: Option<&TerrainMappedFeatures>,
) {
    let want_cuts = rail_cuts
        .and_then(|o| o.for_grid(grid))
        .unwrap_or(base_cuts);
    if material.extension.rail_cuts != *want_cuts {
        material.extension.rail_cuts = want_cuts.clone();
    }
    let want_features = features
        .and_then(|o| o.for_grid(grid))
        .unwrap_or(base_features);
    if material.extension.volcanic_features != *want_features {
        material.extension.volcanic_features = want_features.clone();
    }
}

/// Apply active overlay handles to `material`, falling back to `scene`'s base handles.
pub(super) fn apply_to_material(
    scene: &TerrainScene,
    material: &mut TerrainMaterial,
    rail_cuts: Option<&TerrainRailCuts>,
    features: Option<&TerrainMappedFeatures>,
) {
    apply_handles(
        &scene.grid,
        &scene.no_rail_cuts,
        &scene.volcanic_features,
        material,
        rail_cuts,
        features,
    );
}

/// Syncs `TerrainRailCuts` and `TerrainMappedFeatures` onto `TerrainScene::material`.
pub(super) fn apply_material_overlays(
    scene: Option<Res<TerrainScene>>,
    rail_cuts: Option<Res<TerrainRailCuts>>,
    features: Option<Res<TerrainMappedFeatures>>,
    mut materials: ResMut<Assets<TerrainMaterial>>,
    mut applied: Local<AppliedOverlays>,
) {
    let Some(scene) = scene else {
        *applied = AppliedOverlays::default();
        return;
    };
    let rail_v = rail_cuts.as_ref().map_or(0, |r| r.version());
    let feat_v = features.as_ref().map_or(0, |f| f.0.version);
    let weak = Arc::downgrade(&scene.grid);
    if applied.grid.ptr_eq(&weak)
        && applied.rail_version == rail_v
        && applied.features_version == feat_v
    {
        return;
    }
    let Some(mut material) = materials.get_mut(&scene.material) else {
        return;
    };
    apply_to_material(
        &scene,
        &mut material,
        rail_cuts.as_deref(),
        features.as_deref(),
    );
    applied.grid = weak;
    applied.rail_version = rail_v;
    applied.features_version = feat_v;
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

        let mut mat = crate::terrain::material::TerrainMaterial {
            base: default(),
            extension: crate::terrain::material::TerrainExtension {
                patches: base_cuts.clone(),
                rail_cuts: base_cuts.clone(),
                volcanic_features: base_features.clone(),
                inner_height: Handle::default(),
                apron_height: Handle::default(),
                inner_surface: Handle::default(),
                apron_surface: Handle::default(),
                palette: Handle::default(),
                look: default(),
                inner_ecology: Handle::default(),
                apron_ecology: Handle::default(),
                coarse_paint_noise: Handle::default(),
                natural: default(),
                landuse: Handle::default(),
                inner_water: Handle::default(),
            },
        };

        // For the new grid: old rail overlay falls back to base, new features overlay is kept.
        apply_handles(
            &new_grid,
            &base_cuts,
            &base_features,
            &mut mat,
            Some(&rail),
            Some(&features),
        );
        assert_eq!(mat.extension.rail_cuts, base_cuts);
        assert_eq!(mat.extension.volcanic_features, new_features);

        // Once rail cuts publish for the new grid, re-applying during finish_replace keeps both.
        rail.set(&new_grid, new_cuts.clone(), areas);
        apply_handles(
            &new_grid,
            &base_cuts,
            &base_features,
            &mut mat,
            Some(&rail),
            Some(&features),
        );
        assert_eq!(mat.extension.rail_cuts, new_cuts);
        assert_eq!(mat.extension.volcanic_features, new_features);

        // Clearing falls back cleanly to base handles.
        rail.clear();
        features.clear();
        apply_handles(
            &new_grid,
            &base_cuts,
            &base_features,
            &mut mat,
            Some(&rail),
            Some(&features),
        );
        assert_eq!(mat.extension.rail_cuts, base_cuts);
        assert_eq!(mat.extension.volcanic_features, base_features);
    }
}
