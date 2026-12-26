//! The globe's tile clipmap in the game (Plan B step 1): as the fly descends, the land below
//! shades from the region's own 1′ tiles instead of the 5′ overview.
//!
//! Each frame [`follow_clip`] finds where the globe camera looks, centres the core
//! [`Clipmap`] there, names the tiles it can show to the region loader
//! ([`GlobeTileWants`], which loads them into the [`TileCache`]), fills the windows from the
//! cached tiles within a budget, and hands `globe.wesl` the two levels, each tile's weight and
//! the valid rectangles. Only while the camera is low enough for the 2′ level to show and the
//! globe draws present-day terrain (the recent globe, or a deep endpoint that reads ETOPO).

use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::geo::{RenderDir, geo_to_latlon, render_to_geo};
use timefly_core::region::clip::{CLIP_STRIDES, Clipmap, NodeRect};
use timefly_core::region::tiles::{TILE_COLS, TILE_ROWS};

use super::material::{
    GlobeParams, GlobeParamsMaterial, PlateMaterial, RecentGlobeMaterial, clip_image,
    tile_weight_image,
};
use super::{EARTH_RADIUS_KM, GlobeScene, etopo_endpoints};
use crate::data::GlobeData;
use crate::region::globe_tiles::GlobeTileWants;
use crate::region::tiles::TileCache;
use crate::scene::GlobeCamera;

/// Below this altitude (km) the clipmap runs: a 2′ node (3.7 km) spans two pixels from about
/// here on a 1440-pixel-tall view.
pub const CLIP_ACTIVE_KM: f64 = 2_500.0;
/// The clipmap asks for tiles within this distance (m) of where the camera looks; farther
/// ground is too oblique for 2′ nodes to show.
pub const CLIP_TILE_RADIUS_M: f64 = 2_000_000.0;
/// At most this many tiles (about 17 MB decoded), nearest first.
pub const CLIP_MAX_TILES: usize = 48;
/// The fill budget per frame (fine nodes; a coarse node costs nine): a whole window takes
/// about 30 frames, a band or a tile one.
pub const CLIP_STEP_BUDGET: u64 = 150_000;
/// A level's texture is replaced at most this often (s) while it changes.
pub const CLIP_UPLOAD_INTERVAL_S: f64 = 0.1;
/// A filled tile's weight rises from 0 to 1 over this long (s), so the detail fades in.
pub const TILE_FADE_S: f32 = 0.5;

/// The clipmap and what the GPU has of it.
#[derive(Resource)]
pub struct GlobeClip {
    map: Clipmap,
    /// Each level's valid rectangle as of its last upload (the GPU's).
    shown: [Option<NodeRect>; 2],
    upload_due: [bool; 2],
    uploaded_s: [f64; 2],
    /// Each tile's weight, rows from the north, and the bytes last uploaded.
    weights: Vec<f32>,
    weight_bytes: Vec<u8>,
    active: bool,
}

impl Default for GlobeClip {
    fn default() -> Self {
        let tiles = usize::from(TILE_COLS) * usize::from(TILE_ROWS);
        GlobeClip {
            map: Clipmap::new(),
            shown: [None; 2],
            upload_due: [false; 2],
            uploaded_s: [f64::NEG_INFINITY; 2],
            weights: vec![0.0; tiles],
            weight_bytes: Vec::new(),
            active: false,
        }
    }
}

impl GlobeClip {
    /// Whether the clipmap shows what it can: inactive, or every wanted tile that is cached is
    /// filled, faded in and on the GPU (a capture waits for this).
    pub fn ready(&self, wants: &[(u8, u8)], cache: &TileCache) -> bool {
        if !self.active {
            return true;
        }
        self.map.settled()
            && self.upload_due == [false; 2]
            && wants
                .iter()
                .filter(|&&k| cache.contains(k))
                .all(|&k| self.map.is_filled(k) && self.weights[tile_index(k)] >= 1.0)
    }

    pub fn active(&self) -> bool {
        self.active
    }
}

fn tile_index((row, col): (u8, u8)) -> usize {
    usize::from(row) * usize::from(TILE_COLS) + usize::from(col)
}

/// Where a camera at `eye` looking along `forward` (world km, the globe at the origin) looks on
/// a sphere of `radius_km`: the latitude and longitude its ray meets, or the point beneath the
/// eye when it misses; and the eye's altitude (km).
pub fn clip_focus(eye: DVec3, forward: DVec3, radius_km: f64) -> (f64, f64, f64) {
    let altitude_km = eye.length() - radius_km;
    let f = forward.normalize_or_zero();
    let b = eye.dot(f);
    let c = eye.length_squared() - radius_km * radius_km;
    let disc = b * b - c;
    let hit = (disc >= 0.0)
        .then(|| -b - disc.sqrt())
        .filter(|&t| t > 0.0)
        .map_or(eye, |t| eye + f * t);
    let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(hit.normalize())));
    (lat, lon, altitude_km)
}

/// Follows the globe camera with the clipmap and keeps the GPU's copy in step (see the module
/// docs).
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn follow_clip(
    cameras: Query<(&Camera, &GlobalTransform), With<GlobeCamera>>,
    scene: Res<GlobeScene>,
    data: Res<GlobeData>,
    cache: Option<Res<TileCache>>,
    mut clip: ResMut<GlobeClip>,
    mut wants: ResMut<GlobeTileWants>,
    mut images: ResMut<Assets<Image>>,
    mut plates_m: ResMut<Assets<PlateMaterial>>,
    mut recents_m: ResMut<Assets<RecentGlobeMaterial>>,
    time: Res<Time<Real>>,
) {
    let now_s = time.elapsed_secs_f64();
    let present = shows_present(&scene, &data);
    let focus = active_focus(&cameras)
        .filter(|&(_, _, altitude_km)| present && altitude_km < CLIP_ACTIVE_KM);
    clip.active = focus.is_some() && cache.is_some();
    let want = clip.follow(focus);
    if wants.0 != want {
        wants.0 = want;
    }
    if clip.active
        && let Some(cache) = cache.as_deref()
    {
        let tiles = cache.peek_set(&wants.0);
        clip.map.step(&tiles, CLIP_STEP_BUDGET);
    }
    clip.upload_levels(&scene, &mut images, now_s);
    clip.fade_weights(time.delta_secs() / TILE_FADE_S);
    clip.upload_weights(&scene, &mut images);
    // The valid rectangles, or none while the clipmap is off.
    let valid = if clip.active { clip.shown } else { [None; 2] };
    set_clip(&mut plates_m, &scene.plate, valid);
    set_clip(&mut recents_m, &scene.recent, valid);
}

/// Whether the globe shows the present day's terrain (the recent view, or a deep view that
/// reaches an ETOPO endpoint).
fn shows_present(scene: &GlobeScene, data: &GlobeData) -> bool {
    scene.view.as_ref().is_some_and(|v| {
        v.recent.is_some() || etopo_endpoints(&data.timeline, v.deep.as_ref()) != 0
    })
}

/// Where the active globe camera looks, and its height.
fn active_focus(
    cameras: &Query<(&Camera, &GlobalTransform), With<GlobeCamera>>,
) -> Option<(f64, f64, f64)> {
    cameras
        .iter()
        .find(|(camera, _)| camera.is_active)
        .map(|(_, t)| {
            clip_focus(
                t.translation().as_dvec3(),
                t.forward().as_vec3().as_dvec3(),
                EARTH_RADIUS_KM,
            )
        })
}

impl GlobeClip {
    /// Recentres on the focus while active, returning the tiles it wants nearest first.
    fn follow(&mut self, focus: Option<(f64, f64, f64)>) -> Vec<(u8, u8)> {
        match (focus, self.active) {
            (Some((lat, lon, _)), true) => {
                self.map.follow(lat, lon);
                self.map
                    .tiles_wanted(lat, lon, CLIP_TILE_RADIUS_M, CLIP_MAX_TILES)
            }
            _ => Vec::new(),
        }
    }

    /// Uploads changed levels, no more often than the interval.
    fn upload_levels(&mut self, scene: &GlobeScene, images: &mut Assets<Image>, now_s: f64) {
        for k in 0..CLIP_STRIDES.len() {
            if self.map.take_dirty(k) {
                self.upload_due[k] = true;
            }
            if self.upload_due[k]
                && now_s - self.uploaded_s[k] >= CLIP_UPLOAD_INTERVAL_S
                && let Some(mut slot) = images.get_mut(&scene.clip[k])
            {
                *slot = clip_image(self.map.data(k));
                self.upload_due[k] = false;
                self.uploaded_s[k] = now_s;
                self.shown[k] = self.map.valid(k);
            }
        }
    }

    /// Tile weights: down at once, up over the fade (`step` of it this frame).
    fn fade_weights(&mut self, step: f32) {
        for row in 0..TILE_ROWS {
            for col in 0..TILE_COLS {
                let w = &mut self.weights[tile_index((row, col))];
                *w = faded(*w, self.map.is_filled((row, col)), step);
            }
        }
    }

    fn upload_weights(&mut self, scene: &GlobeScene, images: &mut Assets<Image>) {
        let bytes: Vec<u8> = self
            .weights
            .iter()
            .map(|w| (w * 255.0).round() as u8)
            .collect();
        if bytes != self.weight_bytes
            && let Some(mut slot) = images.get_mut(&scene.tile_weights)
        {
            *slot = tile_weight_image(&bytes);
            self.weight_bytes = bytes;
        }
    }
}

/// A tile's weight after a frame: up by `step` while filled, else gone at once.
fn faded(weight: f32, filled: bool, step: f32) -> f32 {
    if filled {
        (weight + step).min(1.0)
    } else {
        0.0
    }
}

/// Sets a material's clipmap rectangles, writing it only when they differ.
fn set_clip<M: GlobeParamsMaterial>(
    materials: &mut Assets<M>,
    handle: &Handle<M>,
    valid: [Option<NodeRect>; 2],
) {
    let want = |p: GlobeParams| super::material::with_clip(p, valid);
    if let Some(m) = materials.get(handle)
        && want(*m.params()) != *m.params()
        && let Some(mut m) = materials.get_mut(handle)
    {
        let params = m.params_mut();
        *params = want(*params);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_fades_in_and_drops_out_at_once() {
        assert_eq!(faded(0.0, true, 0.25), 0.25);
        assert_eq!(faded(0.9, true, 0.25), 1.0);
        assert_eq!(faded(0.9, false, 0.25), 0.0);
    }

    #[test]
    fn the_focus_is_where_the_camera_looks() {
        let r = EARTH_RADIUS_KM;
        // Straight down over the render frame's +Z axis (0°N 0°E in render axes).
        let eye = DVec3::new(0.0, 0.0, r + 800.0);
        let (lat, lon, alt) = clip_focus(eye, -DVec3::Z, r);
        assert!((alt - 800.0).abs() < 1e-9);
        let (want_lat, want_lon) = geo_to_latlon(render_to_geo(RenderDir(DVec3::Z)));
        assert!((lat - want_lat).abs() < 1e-9 && (lon - want_lon).abs() < 1e-9);
        // Looking out to space: the point beneath the eye.
        let (lat2, lon2, _) = clip_focus(eye, DVec3::Z, r);
        assert!((lat2 - want_lat).abs() < 1e-9 && (lon2 - want_lon).abs() < 1e-9);
        // Oblique: the ray meets the ground ahead of the eye, not beneath it.
        let (lat3, _, _) = clip_focus(eye, DVec3::new(0.0, 0.5, -1.0), r);
        assert!(lat3 > want_lat + 1.0, "{lat3}");
    }
}
