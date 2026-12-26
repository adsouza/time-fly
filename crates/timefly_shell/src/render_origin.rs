//! The floating render origin (M4 Task 1): everything the region draws is placed relative to a
//! point near the camera, so positions near the fly keep full f32 precision anywhere in the
//! 300 km field (grass-height motion 149 km out moves in steps of microns, not of 1.6 cm).
//!
//! - **Two spaces.** The fly's position, patch selection (ruling R-P1), the chase camera's
//!   maths, collision and placement stay in **region-local** f64 metres (`+x` east, `−z` north,
//!   `+y` up from sea level). **Render space** is region-local space shifted horizontally by
//!   [`RenderOrigin::origin_m`]: only what is drawn lives there (the region camera's and the
//!   fly's transforms, the terrain patches, the water, the scatter sets). Heights are the same in
//!   both. [`RenderOrigin::to_render`] subtracts in f64 and then casts.
//! - **Whole steps.** The origin is always a whole number of [`RENDER_ORIGIN_STEP_M`]
//!   (4,687.5 m, a whole number of finest terrain cells at every LOD depth: 16,384 at the
//!   region's 20 levels of 16 quads, 32 at M3's 10 of 32), so it sits on the terrain's cell grid ([`RenderOrigin::cells`]) and the
//!   terrain shader can draw a vertex from its whole cells relative to it, exactly.
//! - **Recentring.** The chase camera (`crate::fly_camera::apply_fly`, which holds its eye in
//!   f64) calls [`RenderOrigin::recentre`] before it writes the camera's and the fly's
//!   transforms: once the eye is more than [`RENDER_ORIGIN_RECENTRE_M`] from the origin on
//!   either axis, the origin snaps to the step nearest the eye. So every frame's render-space
//!   transforms are written against the origin they are drawn with, and nothing written later
//!   in the frame needs shifting.
//! - **Anchored entities.** Whatever is placed in region-local space and drawn in render space
//!   (a scatter set, `crate::scatter::ScatterAnchor`) is re-placed in [`RenderOriginSystems`], a
//!   `PostUpdate` set after the fly's systems (`Update`) and before the transforms propagate,
//!   so a recentre moves the set's one transform and none of its instances.
//! - **The terrain** takes the origin's cells and the render-space camera in its patch buffer
//!   (`crate::terrain::material::TerrainParams`). A new region starts with the origin at its
//!   centre.

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use timefly_core::terrain::LodSettings;

/// The render origin moves in whole steps of this many metres: 16,384 finest cells at the
/// region's 20 levels of 16 quads (32 at M3's 10 of 32), so it always lies on the terrain's cell
/// grid.
pub const RENDER_ORIGIN_STEP_M: f64 = 4_687.5;
/// The origin recentres once the camera is more than this far from it on either axis.
pub const RENDER_ORIGIN_RECENTRE_M: f64 = 9_375.0;

/// The render origin: region-local `x` and `z` (metres) of render space's `(0, 0)`. Always a
/// whole number of [`RENDER_ORIGIN_STEP_M`] on each axis; `(0, 0)` (the region centre) by
/// default.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq)]
pub struct RenderOrigin {
    pub origin_m: DVec2,
}

impl RenderOrigin {
    /// The origin in finest cells of `settings`' grid, from the root's minimum corner (the
    /// terrain's cell space). Exact, since the origin is whole steps.
    pub fn cells(&self, settings: &LodSettings) -> [u32; 2] {
        let quad = settings.finest_quad_m();
        let centre = f64::from(settings.centre_cells());
        let cell = |o: f64| {
            let c = o / quad + centre;
            debug_assert_eq!(c, c.round(), "a render origin off the cell grid: {o} m");
            c.round() as u32
        };
        [cell(self.origin_m.x), cell(self.origin_m.y)]
    }

    /// A region-local point in render space: the origin subtracted in f64, then cast.
    pub fn to_render(&self, local_m: DVec3) -> Vec3 {
        Vec3::new(
            (local_m.x - self.origin_m.x) as f32,
            local_m.y as f32,
            (local_m.z - self.origin_m.y) as f32,
        )
    }

    /// A render-space point in region-local metres.
    pub fn to_local(&self, render: Vec3) -> DVec3 {
        DVec3::new(
            f64::from(render.x) + self.origin_m.x,
            f64::from(render.y),
            f64::from(render.z) + self.origin_m.y,
        )
    }

    /// Recentres on a camera at region-local `camera_local_m` (`x`, `z`): once it is more than
    /// [`RENDER_ORIGIN_RECENTRE_M`] from the origin on either axis, the origin snaps to the
    /// whole step nearest the camera on both axes. Returns whether the origin moved. A camera
    /// that is not finite leaves it alone.
    pub fn recentre(&mut self, camera_local_m: DVec2) -> bool {
        if !camera_local_m.is_finite() {
            return false;
        }
        let off = camera_local_m - self.origin_m;
        if off.abs().max_element() <= RENDER_ORIGIN_RECENTRE_M {
            return false;
        }
        let snapped = (camera_local_m / RENDER_ORIGIN_STEP_M).round() * RENDER_ORIGIN_STEP_M;
        let moved = snapped != self.origin_m;
        self.origin_m = snapped;
        moved
    }
}

/// Re-places everything anchored in region-local space against the current origin
/// (`crate::scatter::ScatterAnchor`): in `PostUpdate`, after the fly's systems (in `Update`,
/// where the chase camera recentres) and before the transforms propagate.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RenderOriginSystems;

/// The [`RenderOrigin`] resource and the [`RenderOriginSystems`] set.
pub struct RenderOriginPlugin;

impl Plugin for RenderOriginPlugin {
    #[tracing::instrument(name = "RenderOriginPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        add_render_origin(app);
    }
}

/// Adds [`RenderOrigin`] and orders [`RenderOriginSystems`], once: every plugin that draws in
/// render space calls it, so each also runs in headless tests without the others.
pub fn add_render_origin(app: &mut App) {
    if !app.world().contains_resource::<RenderOrigin>() {
        app.init_resource::<RenderOrigin>().configure_sets(
            PostUpdate,
            RenderOriginSystems.before(TransformSystems::Propagate),
        );
    }
}

#[cfg(test)]
mod tests {
    use timefly_core::region::APRON_SIZE_M;

    use super::*;

    #[test]
    fn the_origin_recentres_in_whole_steps() {
        let mut origin = RenderOrigin::default();
        // Exact in f32 before and after, so the change is exact too.
        let fixed = DVec3::new(12_345.5, 250.0, -3_210.25);
        let before = origin.to_render(fixed);
        // Up to the recentre distance on either axis, the origin stays.
        let edge = RENDER_ORIGIN_RECENTRE_M;
        assert!(!origin.recentre(DVec2::new(edge, -edge)));
        assert_eq!(origin, RenderOrigin::default());
        // 9,400 m east: past it, so the origin snaps to the nearest whole step.
        assert!(origin.recentre(DVec2::new(9_400.0, 0.0)));
        assert_eq!(origin.origin_m, DVec2::new(9_375.0, 0.0));
        let after = origin.to_render(fixed);
        assert_eq!(f64::from(after.x) - f64::from(before.x), -9_375.0);
        assert_eq!((after.y, after.z), (before.y, before.z));
        assert_eq!(origin.to_local(after), fixed);
        // Both axes at once, either sign: each to its nearest step, the camera left within
        // half a step of it.
        let camera = DVec2::new(-60_000.0, 149_000.0);
        assert!(origin.recentre(camera));
        assert_eq!(origin.origin_m, DVec2::new(-60_937.5, 150_000.0));
        let off = camera - origin.origin_m;
        assert!(
            off.abs().max_element() <= RENDER_ORIGIN_STEP_M / 2.0,
            "{off}"
        );
        // A camera that is not a number moves nothing.
        assert!(!origin.recentre(DVec2::new(f64::NAN, 1.0e9)));
        assert_eq!(origin.origin_m, DVec2::new(-60_937.5, 150_000.0));
    }

    #[test]
    fn the_step_is_whole_finest_cells_at_every_depth() {
        // The region's twenty levels of 16 quads (Task 2, ruling R2-3, 0.286 m quads) and M3's ten
        // of 32 (146.484375 m).
        let twenty = LodSettings::region();
        let ten = LodSettings {
            levels: 10,
            finest_patch_m: APRON_SIZE_M / f64::from(1u32 << 9),
            patch_quads: 32,
            ..twenty
        };
        assert_eq!(twenty.finest_quad_m(), 0.286_102_294_921_875);
        for (settings, cells) in [(ten, 32.0), (twenty, 16_384.0)] {
            assert_eq!(RENDER_ORIGIN_STEP_M / settings.finest_quad_m(), cells);
        }
        assert_eq!(RENDER_ORIGIN_RECENTRE_M, 2.0 * RENDER_ORIGIN_STEP_M);
        // The origin's cells count from the root's corner.
        let mut origin = RenderOrigin::default();
        assert_eq!(origin.cells(&ten), [8_192, 8_192]);
        assert_eq!(origin.cells(&twenty), [1 << 22, 1 << 22]);
        origin.recentre(DVec2::new(-60_000.0, 149_000.0));
        assert_eq!(origin.cells(&ten), [8_192 - 13 * 32, 8_192 + 32 * 32]);
        assert_eq!(
            origin.cells(&twenty),
            [(1 << 22) - 13 * 16_384, (1 << 22) + 32 * 16_384]
        );
    }
}
