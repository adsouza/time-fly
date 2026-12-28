//! Headless globe capture for verification: renders the globe through the real shaders into an
//! image, without a window, and classifies what landed at a given world direction. Used by the
//! ignored GPU fixture test and the `globe_shot` example (native only).

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bevy::app::PluginsState;
use bevy::asset::{AssetMetaCheck, RenderAssetUsages};
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::render_resource::{PollType, TextureFormat};
use bevy::render::renderer::RenderDevice;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};

use timefly_core::flight::cloud::globe_exaggeration;
use timefly_core::formats::{Grid, read_tfgrid};
use timefly_core::hydrology::LatticeSizes;
use timefly_core::region::coarse::frames_needed;
use timefly_core::region::tiles::TileSet;

use super::clip::{CLIP_ACTIVE_KM, CLIP_MAX_TILES, CLIP_TILE_RADIUS_M, GlobeClip, clip_focus};
use super::{EARTH_RADIUS_KM, GlobeDebugView, GlobeExaggeration, GlobePlugin, GlobeScene};
use crate::data::{GlobeData, GlobeDataPlugin};
use crate::downloads::AssetFolder;
use crate::hydro::climate::{CLIMATE_MANIFEST_PATH, ClimateManifest, climate_table};
use crate::hydro::job::{HydroInputs, run_parallel};
use crate::hydro::{HydroCache, HydroStatus};
use crate::region::globe_tiles::GlobeTileWants;
use crate::region::tiles::{OVERVIEW_PATH, TILE_MANIFEST_PATH, TileCache, TileManifest, tile_path};
use crate::scene::{GlobeCamera, GlobeRenderStatus};
use crate::time::{GlobeTime, GlobeTimeWriter, TimeChangeCause, TimePlugin, nearest_stop};
use timefly_core::region::clip::Clipmap;

/// Rendering, loading and capture together must finish within this.
const TIMEOUT: Duration = Duration::from_secs(120);
/// Frames rendered after the globe turns interactive, before the capture.
const SETTLE_FRAMES: u32 = 4;

/// What to render.
#[derive(Clone, Debug)]
pub struct CaptureRequest {
    /// The asset root holding `data/globe/manifest.json`.
    pub asset_root: PathBuf,
    pub age: YearsBp,
    pub size: (u32, u32),
    /// The camera looks at this point from above it.
    pub look_at_lat_lon: (f64, f64),
    pub distance_km: f64,
}

/// What a pixel shows.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Pixel {
    Land,
    Water,
    /// Space, or a direction off the visible hemisphere.
    Other,
}

/// A rendered globe image with the camera that took it.
pub struct GlobeCapture {
    pub image: Image,
    camera: Camera,
    camera_transform: GlobalTransform,
}

impl GlobeCapture {
    /// The sRGB pixel at the projection of the surface point in world direction `dir`.
    pub fn pixel_at(&self, dir: Vec3) -> Option<[u8; 4]> {
        let world = dir.normalize() * EARTH_RADIUS_KM as f32;
        if !faces(self.camera_transform.translation(), world) {
            return None;
        }
        let p = self
            .camera
            .world_to_viewport(&self.camera_transform, world)
            .ok()?;
        rgba_at(&self.image, p)
    }

    /// The direction the camera looks from (unit, world frame).
    pub fn view_dir(&self) -> Vec3 {
        self.camera_transform.translation().normalize()
    }

    /// Water is blue-dominant; land palette colours are not.
    pub fn classify(&self, dir: Vec3) -> Pixel {
        self.pixel_at(dir).map_or(Pixel::Other, classify_rgba)
    }

    pub fn save_png(&self, path: &std::path::Path) -> Result<(), String> {
        self.image
            .clone()
            .try_into_dynamic()
            .map_err(|e| e.to_string())?
            .to_rgb8()
            .save(path)
            .map_err(|e| e.to_string())
    }
}

/// Whether the surface point `world` faces the eye at `eye` (it is not on the far hemisphere).
fn faces(eye: Vec3, world: Vec3) -> bool {
    (eye - world).dot(world) > 0.0
}

/// The RGBA bytes of `image` at viewport point `p`; `None` off the image or without its data.
fn rgba_at(image: &Image, p: Vec2) -> Option<[u8; 4]> {
    let size = image.texture_descriptor.size;
    let (x, y) = (p.x.round() as u32, p.y.round() as u32);
    if x >= size.width || y >= size.height {
        return None;
    }
    let i = ((y * size.width + x) * 4) as usize;
    let data = image.data.as_ref()?;
    Some([data[i], data[i + 1], data[i + 2], data[i + 3]])
}

/// What an sRGB pixel shows: dark is space, blue-dominant is water, the rest land.
fn classify_rgba([r, g, b, _]: [u8; 4]) -> Pixel {
    let (r, g, b) = (i32::from(r), i32::from(g), i32::from(b));
    if r + g + b < 60 {
        Pixel::Other
    } else if b > r + 10 && b + 10 >= g {
        Pixel::Water
    } else {
        Pixel::Land
    }
}

/// A shot in progress: whether the camera and light are placed, the frames settled since the
/// globe was ready, and the screenshot, once requested and captured.
#[derive(Default)]
struct Shot {
    placed: bool,
    settle: u32,
    requested: bool,
    captured: Arc<Mutex<Option<Image>>>,
}

/// The Beyer et al. 2020 grids around an age and the older one's weight.
type ClimateBracket = ([Arc<Grid>; 2], f64);

/// One headless globe app that can render several ages and views.
pub struct CaptureSession {
    app: App,
    target: Handle<Image>,
    interactive: bool,
    assets: AssetFolder,
    /// Lights the globe as the game does ([`super::paint::dive_sun`]), its night side too, instead of
    /// always lighting the face the camera sees.
    pub game_sun: bool,
}

impl CaptureSession {
    /// Builds the headless app for `asset_root`; `verification_view` switches the globe to its
    /// plate-index view (and turns MSAA off so pixels are never blends).
    pub fn new(
        asset_root: &std::path::Path,
        size: (u32, u32),
        verification_view: bool,
    ) -> Result<CaptureSession, String> {
        Self::over(AssetFolder::new(asset_root), size, verification_view)
    }

    /// [`Self::new`] over `assets`, which may reach into the game's download cache for the
    /// terrain grids.
    pub fn over(
        assets: AssetFolder,
        size: (u32, u32),
        verification_view: bool,
    ) -> Result<CaptureSession, String> {
        let mut app = headless_app(&assets, verification_view);
        let (width, height) = size;
        let mut target =
            Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
        target.asset_usage = RenderAssetUsages::RENDER_WORLD;
        let target = app.world_mut().resource_mut::<Assets<Image>>().add(target);
        let mut session = CaptureSession {
            app,
            target,
            interactive: false,
            assets,
            game_sun: false,
        };
        session.aim_camera(verification_view)?;
        Ok(session)
    }

    /// Spawns the camera, then aims it at the target.
    fn aim_camera(&mut self, verification_view: bool) -> Result<(), String> {
        let deadline = Instant::now() + TIMEOUT;
        loop {
            self.step();
            let world = self.app.world_mut();
            let mut q = world.query_filtered::<Entity, With<GlobeCamera>>();
            if let Some(camera) = q.iter(world).next() {
                world
                    .entity_mut(camera)
                    .insert(RenderTarget::Image(self.target.clone().into()));
                if verification_view {
                    world.entity_mut(camera).insert(Msaa::Off);
                }
                return Ok(());
            }
            if Instant::now() > deadline {
                return Err("no globe camera".into());
            }
        }
    }

    fn step(&mut self) {
        self.app.update();
        if let Some(device) = self.app.world().get_resource::<RenderDevice>() {
            let _ = device.wgpu_device().poll(PollType::Wait {
                submission_index: None,
                timeout: None,
            });
        }
    }
}

/// The headless globe app over `assets`, its plugins built; `verification_view` switches the
/// globe to its plate-index view.
fn headless_app(assets: &AssetFolder, verification_view: bool) -> App {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            })
            .set(AssetPlugin {
                file_path: assets.root().to_string_lossy().into_owned(),
                meta_check: AssetMetaCheck::Never,
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<bevy::log::LogPlugin>(),
    )
    .add_plugins((
        crate::clusters::NoClusteringPlugin,
        TimePlugin,
        GlobeDataPlugin::default(),
        GlobePlugin,
    ))
    .insert_resource(GlobeDebugView(verification_view))
    // Each shot places its own light.
    .insert_resource(super::paint::SunFollowsDive(false));
    // The globe's continuous detail reads the 5′ overview, which the region loader keeps in
    // the game; read it straight from the bake when there is one.
    if let Some(tiles) = overview_cache(assets) {
        app.insert_resource(tiles);
    }
    while app.plugins_state() == PluginsState::Adding {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();
    app
}

impl CaptureSession {
    /// Runs the continental water pass for the stop nearest `age` and hands it to the globe,
    /// which then draws that era's rivers and lakes. The game runs the pass on a task once the
    /// slider settles; capture has no hydrology plugin, so it runs here, on this thread, from
    /// the bake's frames, climate and overview.
    #[tracing::instrument(level = "debug", skip(self), err)]
    pub fn load_water(&mut self, age: YearsBp) -> Result<(), String> {
        let stop = nearest_stop(age);
        self.wait_for_globe_data()?;
        let root = self.assets.root().to_path_buf();
        let world = self.app.world_mut();
        let data = world.resource::<GlobeData>();
        let (timeline, crust) = (data.timeline.clone(), data.crust.clone());
        let frames = read_frames(&root, data, stop)?;
        let (beyer, climate_today) = read_climate(&root, stop)?;
        let tiles = world
            .get_resource_mut::<TileCache>()
            .map_or_else(TileSet::new, |mut cache| cache.tile_set(&[]));
        let inputs = HydroInputs {
            age: stop,
            sizes: LatticeSizes::default(),
            timeline,
            crust,
            tiles,
            frames,
            climate: beyer,
            climate_today,
            table: climate_table(),
            ready: None,
        };
        let pass = run_parallel(&inputs, &AtomicBool::new(false))
            .map_err(|e| format!("the water pass at {} years: {e}", stop.0))?;
        world
            .get_resource_or_insert_with(HydroCache::default)
            .insert(Arc::new(pass.hydrology));
        Ok(())
    }

    /// Steps the app until the globe data has loaded.
    fn wait_for_globe_data(&mut self) -> Result<(), String> {
        let deadline = Instant::now() + TIMEOUT;
        while !self.app.world().contains_resource::<GlobeData>() {
            if Instant::now() > deadline {
                return Err("timed out waiting for the globe data".into());
            }
            self.step();
        }
        Ok(())
    }

    /// Renders the globe at `age`, looking at `(lat, lon)` from `distance_km`.
    pub fn shoot(
        &mut self,
        age: YearsBp,
        look_at_lat_lon: (f64, f64),
        distance_km: f64,
    ) -> Result<GlobeCapture, String> {
        let (lat, lon) = look_at_lat_lon;
        let look = geo_to_render(latlon_to_geo(lat, lon)).0.as_vec3();
        self.shoot_view(age, look * distance_km as f32, Vec3::ZERO)
    }

    /// Renders the globe at `age` from `eye` looking at `target` (world km), for oblique
    /// views. The sun lights the face under the eye from the upper left, as in [`Self::shoot`].
    pub fn shoot_view(
        &mut self,
        age: YearsBp,
        eye: Vec3,
        target: Vec3,
    ) -> Result<GlobeCapture, String> {
        let deadline = Instant::now() + TIMEOUT;
        let mut shot = Shot::default();
        loop {
            if Instant::now() > deadline {
                return Err("timed out waiting for the globe".into());
            }
            if let Some(capture) = self.frame(age, eye, target, &mut shot)? {
                return Ok(capture);
            }
        }
    }

    /// One frame of [`Self::shoot_view`]: the capture once it is taken.
    fn frame(
        &mut self,
        age: YearsBp,
        eye: Vec3,
        target: Vec3,
        shot: &mut Shot,
    ) -> Result<Option<GlobeCapture>, String> {
        self.set_age(age)?;
        if !shot.placed {
            shot.placed = self.place_camera(eye, target);
        }
        self.step();
        self.read_status()?;
        if self.ready(age, shot.placed) {
            shot.settle += 1;
        }
        self.request_or_take(shot)
    }

    /// Sets the globe's age to `age`, unless it is there already.
    fn set_age(&mut self, age: YearsBp) -> Result<(), String> {
        let world = self.app.world_mut();
        if world.resource::<GlobeTime>().years() != age {
            world
                .run_system_cached_with(
                    |In(age): In<YearsBp>, mut time: GlobeTimeWriter| {
                        time.set(age, TimeChangeCause::Capture)
                    },
                    age,
                )
                .map_err(|e| format!("setting capture age: {e}"))?;
        }
        Ok(())
    }

    /// Places the camera at `eye` looking at `target`, and the sun; whether the light was there
    /// to place (then the clipmap's tiles are read in too).
    fn place_camera(&mut self, eye: Vec3, target: Vec3) -> bool {
        let look = eye.normalize();
        // Straight down keeps the world up; an oblique view keeps the local vertical up.
        let up = if target == Vec3::ZERO { Vec3::Y } else { look };
        let world = self.app.world_mut();
        // Relief as globe flight draws it from the eye's altitude.
        let altitude_km = f64::from(eye.length()) - EARTH_RADIUS_KM;
        world.insert_resource(GlobeExaggeration(globe_exaggeration(altitude_km) as f32));
        let mut q = world.query_filtered::<&mut Transform, With<GlobeCamera>>();
        for mut t in q.iter_mut(world) {
            *t = Transform::from_translation(eye).looking_at(target, up);
        }
        // Light the face the camera looks at, from the upper left.
        let sun = if self.game_sun {
            let ground = if target == Vec3::ZERO {
                look
            } else {
                target.normalize()
            };
            super::paint::dive_sun(ground, altitude_km)
        } else {
            (Quat::from_rotation_y(-0.6) * Quat::from_rotation_x(-0.35)) * look
        };
        let mut lights = world.query_filtered::<&mut Transform, With<DirectionalLight>>();
        for mut t in lights.iter_mut(world) {
            *t = Transform::from_translation(sun).looking_at(Vec3::ZERO, Vec3::Y);
        }
        let placed = lights.iter(world).next().is_some();
        if placed {
            preload_clip_tiles(world, &self.assets, eye, target);
        }
        placed
    }

    /// Fails on a failed render; notes when the globe turns interactive.
    fn read_status(&mut self) -> Result<(), String> {
        match self.app.world().resource::<GlobeRenderStatus>().clone() {
            GlobeRenderStatus::Failed(message) => return Err(message),
            GlobeRenderStatus::Interactive { .. } => self.interactive = true,
            _ => {}
        }
        Ok(())
    }

    /// Whether the globe is ready for a shot at `age`: interactive, the camera `placed`, the
    /// clipmap filled and the era's water drawn.
    fn ready(&self, age: YearsBp, placed: bool) -> bool {
        let world = self.app.world();
        self.interactive && placed && clip_ready(world) && water_ready(world, age)
    }

    /// Requests the screenshot once the shot has settled; the capture once it has arrived.
    fn request_or_take(&mut self, shot: &mut Shot) -> Result<Option<GlobeCapture>, String> {
        let world = self.app.world_mut();
        if !shot.requested && shot.settle >= SETTLE_FRAMES {
            request_screenshot(world, &self.target, &shot.captured);
            shot.requested = true;
        }
        let Some(image) = shot.captured.lock().ok().and_then(|mut s| s.take()) else {
            return Ok(None);
        };
        let mut q = world.query_filtered::<(&Camera, &GlobalTransform), With<GlobeCamera>>();
        let (camera, transform) = q.iter(world).next().ok_or("no globe camera")?;
        Ok(Some(GlobeCapture {
            image,
            camera: camera.clone(),
            camera_transform: *transform,
        }))
    }
}

/// Whether the tile clipmap has filled and faded in, which takes several frames (a session
/// without tiles, as the plate fixtures, has none to wait for).
fn clip_ready(world: &World) -> bool {
    world.get_resource::<TileCache>().is_none_or(|cache| {
        world
            .resource::<GlobeClip>()
            .ready(&world.resource::<GlobeTileWants>().0, cache)
    })
}

/// Whether the era's water is drawn, for a session given it (it draws it before the shot).
fn water_ready(world: &World, age: YearsBp) -> bool {
    world.get_resource::<HydroCache>().is_none_or(|cache| {
        let stop = nearest_stop(age);
        !matches!(cache.status(stop), HydroStatus::Ready(_))
            || world
                .get_resource::<GlobeScene>()
                .is_some_and(|scene| scene.water.stop == Some(stop))
    })
}

/// Spawns a screenshot of `target` that fills `slot` when it is captured.
fn request_screenshot(world: &mut World, target: &Handle<Image>, slot: &Arc<Mutex<Option<Image>>>) {
    let slot = slot.clone();
    world
        .spawn(Screenshot::image(target.clone()))
        .observe(move |shot: On<ScreenshotCaptured>| {
            if let Ok(mut slot) = slot.lock() {
                *slot = Some(shot.image.clone());
            }
        });
}

/// The grid in the `.tfgrid` file at `path`.
#[tracing::instrument(level = "debug")]
fn read_grid(path: &std::path::Path) -> Result<Arc<Grid>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    read_tfgrid(&bytes)
        .map(Arc::new)
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Timeline frame `i`'s grid at index `i`, for every frame the pass at `stop` needs.
fn read_frames(
    root: &std::path::Path,
    data: &GlobeData,
    stop: YearsBp,
) -> Result<Vec<Option<Arc<Grid>>>, String> {
    let mut frames: Vec<Option<Arc<Grid>>> = vec![None; data.timeline.frames().len()];
    for i in frames_needed(&data.timeline, stop.myr()) {
        frames[i] = Some(read_grid(&root.join(data.frame_path(i).path()))?);
    }
    Ok(frames)
}

/// The climate grids around `stop` with the older one's weight (`None` outside the manifest),
/// and the 0 ka grid.
fn read_climate(
    root: &std::path::Path,
    stop: YearsBp,
) -> Result<(Option<ClimateBracket>, Option<Arc<Grid>>), String> {
    let climate = read_climate_manifest(root)?;
    let beyer = read_bracket(root, &climate, stop)?;
    let today = climate
        .today()
        .map(|t| read_grid(&root.join(t.path())))
        .transpose()?;
    Ok((beyer, today))
}

/// The climate manifest under `root`.
#[tracing::instrument(level = "debug")]
fn read_climate_manifest(root: &std::path::Path) -> Result<ClimateManifest, String> {
    let manifest_path = root.join(CLIMATE_MANIFEST_PATH);
    let bytes =
        std::fs::read(&manifest_path).map_err(|e| format!("{}: {e}", manifest_path.display()))?;
    ClimateManifest::parse(&bytes).map_err(|e| format!("{}: {e}", manifest_path.display()))
}

/// The climate grids around `stop` and the older one's weight; `None` outside the manifest.
fn read_bracket(
    root: &std::path::Path,
    climate: &ClimateManifest,
    stop: YearsBp,
) -> Result<Option<ClimateBracket>, String> {
    let Some(([young, old], w)) = climate.bracket(stop) else {
        return Ok(None);
    };
    let young = read_grid(&root.join(young.path()))?;
    let old = read_grid(&root.join(old.path()))?;
    Ok(Some(([young, old], w)))
}

/// Reads the tiles the globe's clipmap will want for a shot from `eye` toward `target` into the
/// [`TileCache`] (the game streams them through the region loader, which capture lacks).
#[tracing::instrument(level = "debug", skip(world, assets))]
fn preload_clip_tiles(world: &mut World, assets: &AssetFolder, eye: Vec3, target: Vec3) {
    let (lat, lon, altitude_km) =
        clip_focus(eye.as_dvec3(), (target - eye).as_dvec3(), EARTH_RADIUS_KM);
    if altitude_km >= CLIP_ACTIVE_KM || !world.contains_resource::<TileCache>() {
        return;
    }
    let Some(manifest) = read_manifest(assets) else {
        return;
    };
    let keys = Clipmap::new().tiles_wanted(lat, lon, CLIP_TILE_RADIUS_M, CLIP_MAX_TILES);
    let mut cache = world.resource_mut::<TileCache>();
    for &key in &keys {
        preload_tile(&mut cache, assets, &manifest, key, &keys);
    }
}

/// Reads tile `key` into `cache` unless it is there already (`keys` are the shot's tiles, which
/// the cache keeps).
#[tracing::instrument(level = "debug", skip(cache, assets, manifest, keys))]
fn preload_tile(
    cache: &mut TileCache,
    assets: &AssetFolder,
    manifest: &TileManifest,
    key: (u8, u8),
    keys: &[(u8, u8)],
) {
    if cache.contains(key) {
        return;
    }
    let grid = assets
        .read(&manifest.payload_path(&tile_path(key.0, key.1)))
        .ok()
        .and_then(|bytes| read_tfgrid(&bytes).ok());
    if let Some(grid) = grid {
        let _ = cache.insert(key, Arc::new(grid), keys);
    }
}

#[tracing::instrument(level = "debug", skip_all)]
fn read_manifest(assets: &AssetFolder) -> Option<TileManifest> {
    let manifest = assets.read(TILE_MANIFEST_PATH).ok()?;
    TileManifest::parse(&manifest).ok()
}

/// The tile cache holding just the bake's overview from `assets`, if it has one.
#[tracing::instrument(level = "debug", skip_all)]
fn overview_cache(assets: &AssetFolder) -> Option<TileCache> {
    let manifest = read_manifest(assets)?;
    let bytes = assets.read(&manifest.payload_path(OVERVIEW_PATH)).ok()?;
    let grid = read_tfgrid(&bytes).ok()?;
    let mut cache = TileCache::default();
    cache.set_overview(Arc::new(grid)).ok()?;
    Some(cache)
}

/// The id [`compare_with_reference`] uses for frame land on the ocean shell.
pub const GAP_LAND_ID: u32 = u32::MAX;

/// What the shader drew at a direction compared with what the CPU reference says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParityStats {
    /// Directions where both sides gave an answer away from any CPU boundary.
    pub compared: usize,
    /// Land/water agreement among those.
    pub mask_agree: usize,
    /// Exact agreement: ocean, or the same winning plate.
    pub plate_agree: usize,
    /// Skipped: the CPU answer changes within the tolerance.
    pub near_boundary: usize,
    /// Skipped: off the visible face, space, or an unreadable pixel.
    pub unreadable: usize,
    /// Mismatches beyond the tolerance: (direction, CPU, GPU).
    pub mismatches: Vec<(Vec3, Option<u32>, Option<u32>)>,
    /// Every compared direction.
    pub compared_dirs: Vec<Vec3>,
}

impl ParityStats {
    pub fn add(&mut self, other: &ParityStats) {
        self.compared += other.compared;
        self.mask_agree += other.mask_agree;
        self.plate_agree += other.plate_agree;
        self.near_boundary += other.near_boundary;
        self.unreadable += other.unreadable;
        self.mismatches.extend(other.mismatches.iter().copied());
        self.compared_dirs
            .extend(other.compared_dirs.iter().copied());
    }

    /// Counts a compared direction `d` where the CPU says `centre` and the GPU drew `gpu`.
    fn tally(&mut self, d: Vec3, centre: Option<u32>, gpu: Option<u32>) {
        self.compared += 1;
        self.compared_dirs.push(d);
        if centre.is_some() == gpu.is_some() {
            self.mask_agree += 1;
        }
        if centre == gpu {
            self.plate_agree += 1;
        } else {
            self.mismatches.push((d, centre, gpu));
        }
    }
}

/// Compares a verification-view capture with the CPU reference over `dirs`. `cpu(dir)` returns
/// the winning plate index, [`GAP_LAND_ID`] for gap land on the shell, or `None` for ocean. A direction counts only if the CPU answer is the
/// same everywhere within `tolerance_rad` of it (boundaries move with sampling and depth
/// interpolation) and the pixel decodes cleanly; `max_view_angle_rad` keeps to the face of the
/// globe the camera sees head-on.
pub fn compare_with_reference(
    capture: &GlobeCapture,
    dirs: impl IntoIterator<Item = Vec3>,
    cpu: impl FnMut(Vec3) -> Option<u32>,
    tolerance_rad: f32,
    max_view_angle_rad: f32,
) -> ParityStats {
    use super::material::{IdPixel, decode_plate_id};
    compare_with(
        capture,
        dirs,
        |c, d| match c.pixel_at(d).map(|[r, g, b, _]| decode_plate_id([r, g, b])) {
            Some(IdPixel::Ocean) => Some(None),
            Some(IdPixel::Plate(p)) => Some(Some(p)),
            Some(IdPixel::GapLand) => Some(Some(GAP_LAND_ID)),
            _ => None,
        },
        cpu,
        tolerance_rad,
        max_view_angle_rad,
    )
}

/// Like [`compare_with_reference`] for a normal (painterly) capture: land/water only, read with
/// [`GlobeCapture::classify`]. `cpu_land(dir)` is the CPU reference's land test.
pub fn compare_mask_with_reference(
    capture: &GlobeCapture,
    dirs: impl IntoIterator<Item = Vec3>,
    mut cpu_land: impl FnMut(Vec3) -> bool,
    tolerance_rad: f32,
    max_view_angle_rad: f32,
) -> ParityStats {
    compare_with(
        capture,
        dirs,
        |c, d| match c.classify(d) {
            Pixel::Land => Some(Some(0)),
            Pixel::Water => Some(None),
            Pixel::Other => None,
        },
        |d| cpu_land(d).then_some(0),
        tolerance_rad,
        max_view_angle_rad,
    )
}

fn compare_with(
    capture: &GlobeCapture,
    dirs: impl IntoIterator<Item = Vec3>,
    gpu: impl Fn(&GlobeCapture, Vec3) -> Option<Option<u32>>,
    cpu: impl FnMut(Vec3) -> Option<u32>,
    tolerance_rad: f32,
    max_view_angle_rad: f32,
) -> ParityStats {
    compare_dirs(
        capture.view_dir(),
        dirs,
        |d| gpu(capture, d),
        cpu,
        tolerance_rad,
        max_view_angle_rad,
    )
}

/// [`compare_with`] for a camera looking from `view` (unit): `gpu(dir)` is what the capture
/// drew there, `None` where it can't be read.
fn compare_dirs(
    view: Vec3,
    dirs: impl IntoIterator<Item = Vec3>,
    gpu: impl Fn(Vec3) -> Option<Option<u32>>,
    mut cpu: impl FnMut(Vec3) -> Option<u32>,
    tolerance_rad: f32,
    max_view_angle_rad: f32,
) -> ParityStats {
    let mut stats = ParityStats::default();
    for d in dirs {
        let d = d.normalize();
        if d.angle_between(view) > max_view_angle_rad {
            continue;
        }
        let Some(gpu) = gpu(d) else {
            stats.unreadable += 1;
            continue;
        };
        let centre = cpu(d);
        if near_boundary(d, tolerance_rad, centre, &mut cpu) {
            stats.near_boundary += 1;
            continue;
        }
        stats.tally(d, centre, gpu);
    }
    stats
}

/// Whether the CPU answer anywhere within `tolerance_rad` of `d` differs from `centre`, not only
/// on its rim: a thin feature (a sliver of gap land) can pass between the rim's probes and still
/// lie under the GPU's sampling.
fn near_boundary(
    d: Vec3,
    tolerance_rad: f32,
    centre: Option<u32>,
    cpu: &mut impl FnMut(Vec3) -> Option<u32>,
) -> bool {
    let up = if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
    let t1 = up.cross(d).normalize();
    let t2 = d.cross(t1);
    (1..=3).any(|ring| {
        let r = tolerance_rad * ring as f32 / 3.0;
        (0..8).any(|i| {
            let a = (i as f32 + 0.5 * (ring % 2) as f32) * std::f32::consts::TAU / 8.0;
            let q = (d + (t1 * a.cos() + t2 * a.sin()) * r).normalize();
            cpu(q) != centre
        })
    })
}

#[cfg(test)]
#[path = "capture_tests.rs"]
mod tests;
