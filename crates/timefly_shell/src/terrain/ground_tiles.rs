//! The ground's paint, saved in textures.
//!
//! What the ground looks like before the light (`terrain.wesl`) takes far more work for a pixel
//! than all the rest of it, and hardly changes. So it is drawn once into square tiles of texels,
//! and the drawn ground (`ground.wesl`) reads those. The light, the shadows, the fog and the
//! close-up natural detail stay live.
//!
//! - **What is saved.** A tile's texels are `2^k` finest cells wide (its "level" `k`). It fills one
//!   page of three array textures ([`SavedImages`]). A pixel reads the level whose texel is about
//!   its own size.
//! - **Which** ([`select`]). The tiles the camera sees at the level its pixels there need, and all
//!   their parents. Ground out of view is wanted two levels coarser, so a turn finds it.
//! - **When** ([`pages`]). A few tiles are drawn a frame, those in view and coarse ones first;
//!   until a tile is there its parent shows, and it fades in. Tiles over ground that changed
//!   ([`GroundChanges`]) keep their old picture until their turn. A new region has nothing to show
//!   at first: the cloud waits for it ([`GroundTiles::waits`]).
//! - **How** ([`render`]). A pass draws a tile from the scene's [`GroundPaint`]. Its shader is drawn
//!   once while the game loads ([`first_draw`]).

mod changes;
mod first_draw;
mod pages;
mod render;
mod select;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use bevy::render::render_resource::{
    BufferUsages, Extent3d, TextureDimension, TextureFormat, TextureUsages, TextureViewDescriptor,
    TextureViewDimension,
};
use bevy::render::storage::ShaderBuffer;
use timefly_core::region::biome::{BiomeClass, sand_sea_weight};
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{blended_height_m, taps};

pub use changes::{GroundChanges, GroundChangesWriter};
use select::{Eye, Sample, Tile, Wanted, finest_at, first_step_for, sample, select_for};

use super::material::GroundPaint;
use super::noise_quality::NoiseQuality;
use super::{TerrainPatchSystems, TerrainScene, bind_ground};
use crate::render_origin::RenderOrigin;

/// The table that finds a tile's page (`ground.wesl`'s `SavedTable`).
pub(super) const SAVED_TABLE: Handle<ShaderBuffer> =
    uuid_handle!("5b0c1c6e-1df1-4b2e-8e0a-0d5c5f1a7002");

/// What stands in for the pages before there are any: a texel each, on the one layer of an array.
/// A default handle is Bevy's plain white texture, which the ground's bind group can't take.
const NO_PAGES: [Handle<Image>; 3] = [
    uuid_handle!("5b0c1c6e-1df1-4b2e-8e0a-0d5c5f1a7003"),
    uuid_handle!("5b0c1c6e-1df1-4b2e-8e0a-0d5c5f1a7004"),
    uuid_handle!("5b0c1c6e-1df1-4b2e-8e0a-0d5c5f1a7005"),
];

/// The pages' formats, 12 bytes a texel: `terrain.wesl`'s `Texel` says what each holds.
const SAVED_FORMATS: [TextureFormat; 3] = [
    TextureFormat::Rgba8UnormSrgb,
    TextureFormat::Rgb10a2Unorm,
    TextureFormat::Rgba8Unorm,
];
/// The pages lie this many by this many on a layer: WebGPU promises only 256 layers.
const PAGES_A_SIDE: u32 = 2;
/// The layers after the pages' of [`SavedImages::kinds`] that hold the table of the tiles: on WebGL2
/// the ground has no place left for a texture of the table's own ([`crate::gpu_table`]).
const TABLE_LAYERS: u32 = cfg!(feature = "webgl") as u32;
/// Pages are added this many at once.
const PAGE_STEP: u32 = 64;
/// The fewest and most pages: 100 MB and 400 MB.
const FEWEST_PAGES: u32 = 128;
const MOST_PAGES: u32 = 512;
/// The most on a phone or tablet: 300 MB. An iPad ended Safari's graphics process at 1.4 GB
/// (#1201), of which the game's textures and buffers were about 1. With 256, fields in the middle
/// distance blurred at an iPad's full size.
const MOST_PAGES_MOBILE: u32 = 384;
/// WebGL2 page caps: 256 desktop (64 layers, ~193 MB) and 128 mobile (32 layers, ~97 MB).
/// Neither layer count (nor +1 for `kinds`) is a multiple of 6, avoiding WebGL2 cube-padding waste.
const MOST_PAGES_WEBGL: u32 = 256;
const MOST_PAGES_MOBILE_WEBGL: u32 = 128;
/// The pages for each million pixels of the view, over the fewest: a view of 2560 x 1440 gets the
/// most.
const PAGES_A_MEGAPIXEL: f64 = 105.0;
/// The ground passes by fast where it crosses the view at more than this (radians a second).
const FAST_TURN: f64 = 0.25;
/// The most frames the cloud waits for a new region's ground.
const LONGEST_WAIT: u32 = 120;

/// The pages for a view of `size` pixels, on a phone or tablet or not, for `webgl` or not.
fn pages_for_backend(size: UVec2, mobile: bool, webgl: bool) -> u32 {
    let pixels = f64::from(size.x) * f64::from(size.y) / 1e6;
    let pages = f64::from(FEWEST_PAGES) + pixels * PAGES_A_MEGAPIXEL;
    let cap = match (webgl, mobile) {
        (true, true) => MOST_PAGES_MOBILE_WEBGL,
        (true, false) => MOST_PAGES_WEBGL,
        (false, true) => MOST_PAGES_MOBILE,
        (false, false) => MOST_PAGES,
    };
    (pages as u32)
        .next_multiple_of(PAGE_STEP)
        .clamp(FEWEST_PAGES, cap)
}

/// The pages for a view of `size` pixels, on a phone or tablet or not.
fn pages_for(size: UVec2, mobile: bool) -> u32 {
    pages_for_backend(
        size,
        mobile,
        cfg!(all(feature = "webgl", target_arch = "wasm32")),
    )
}

/// The textures that hold the ground's paint. Without a view yet, no pages ([`NO_PAGES`]).
#[derive(Clone, Debug, PartialEq)]
pub struct SavedImages {
    pub albedo: Handle<Image>,
    pub shape: Handle<Image>,
    pub kinds: Handle<Image>,
    pages: u32,
}

impl Default for SavedImages {
    fn default() -> SavedImages {
        let [albedo, shape, kinds] = NO_PAGES;
        SavedImages {
            albedo,
            shape,
            kinds,
            pages: 0,
        }
    }
}

impl SavedImages {
    /// Textures of `pages` pages, a multiple of a layer's.
    pub fn new(pages: u32, images: &mut Assets<Image>) -> SavedImages {
        let side = PAGES_A_SIDE * select::PAGE;
        let layers = (pages / PAGES_A_SIDE.pow(2)).max(1);
        let [albedo, shape] =
            [SAVED_FORMATS[0], SAVED_FORMATS[1]].map(|f| images.add(page_image(side, layers, f)));
        let mut kinds = page_image(side, layers + TABLE_LAYERS, SAVED_FORMATS[2]);
        kinds.texture_descriptor.usage |= TextureUsages::COPY_DST;
        let kinds = images.add(kinds);
        SavedImages {
            albedo,
            shape,
            kinds,
            pages,
        }
    }

    fn handles(&self) -> [&Handle<Image>; 3] {
        [&self.albedo, &self.shape, &self.kinds]
    }
}

/// Makes [`NO_PAGES`].
fn stand_in(images: &mut Assets<Image>) {
    for (handle, format) in NO_PAGES.iter().zip(SAVED_FORMATS) {
        images
            .insert(handle.id(), page_image(1, 1, format))
            .expect("the ground's stand-in pages have fixed asset IDs");
    }
}

fn page_image(side: u32, layers: u32, format: TextureFormat) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: layers,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT;
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        // Twice `select::MOST_STRETCH`: the finer of the two levels a pixel reads has up to half the
        // texels' size it asks for.
        anisotropy_clamp: page_anisotropy(
            cfg!(all(feature = "webgl", target_arch = "wasm32")),
            crate::region::worker::on_mobile(),
        ),
        ..default()
    });
    image
}

fn page_anisotropy(webgl: bool, mobile: bool) -> u16 {
    match (webgl, mobile) {
        (true, true) => 2,
        (true, false) => 4,
        (false, _) => 8,
    }
}

/// The heights whose ground in view has all been drawn, told by the render world.
#[derive(Clone, Debug, Default)]
struct Painted(Arc<Mutex<Option<AssetId<Image>>>>);

impl Painted {
    fn is(&self, heights: AssetId<Image>) -> bool {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) == Some(heights)
    }

    fn set(&self, heights: AssetId<Image>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(heights);
    }
}

/// The tiles this frame's camera wants.
#[derive(Resource, Default)]
pub struct GroundTiles {
    /// The pages, while there is a scene.
    pub(super) images: SavedImages,
    wanted: Wanted,
    /// A pixel's side at a metre, and the camera's height above the ground (m).
    lens: [f64; 2],
    /// Those in view that have dunes, which creep.
    creeping: Vec<Tile>,
    /// Whether the ground passes by fast.
    flies: bool,
    /// Where the ground changed since the last frame.
    changed: Vec<Rect>,
    painted: Painted,
    /// The frames the current region's ground has been wanted for and not all been there.
    waited: u32,
    /// Whether this is a phone or tablet, with less memory for the pages.
    mobile: bool,
}

impl GroundTiles {
    /// Current ground-tile lens `(bias, stretch)` when tiles are selected.
    pub(super) fn detail(&self) -> Option<(f32, f32)> {
        (!self.wanted.tiles.is_empty()).then(|| {
            let d = select::Detail::step_for(
                self.wanted.step,
                cfg!(all(feature = "webgl", target_arch = "wasm32")),
                self.mobile,
            );
            (d.bias as f32, d.stretch as f32)
        })
    }

    /// Whether `scene`'s ground isn't drawn yet, so the cloud should hide it.
    pub fn waits(&self, scene: &TerrainScene) -> bool {
        self.waited < LONGEST_WAIT && !self.painted.is(scene.paint.inner_height.id())
    }
}

/// Marker resource inserted in the main world when the render app's `first_draw` system is active.
pub use first_draw::GroundFirstDrawInstalled;

/// Sub-phase of [`GroundWarmUp`], shown on a second line below the caption on WebGL.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum GroundWarmUpStage {
    /// Waiting a few frames so the caption paints before GPU work begins.
    #[default]
    Starting = 0,
    /// Waiting for the ground tile render pipeline to finish building.
    BuildingPipeline = 1,
    /// Waiting for the stand-in ground textures and buffers to upload.
    UploadingTextures = 2,
    /// Waiting a couple frames to present the label, then issuing the blocking first draw.
    CompilingShader = 3,
}

impl GroundWarmUpStage {
    /// Converts a stored `u8` back to a stage, defaulting unknown values to [`Self::Starting`].
    pub const fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::BuildingPipeline,
            2 => Self::UploadingTextures,
            3 => Self::CompilingShader,
            _ => Self::Starting,
        }
    }
}

/// The warm-up's first draw of the ground's shader (`crate::warmup`), while it is under way.
#[derive(Resource, Debug)]
pub struct GroundWarmUp {
    /// The stand-in region's.
    pub paint: GroundPaint,
    /// Whether to draw now. On WebGL that can hold the browser for seconds, so the line that says
    /// so (`crate::ui::notices`) is on the screen first.
    pub due: bool,
    /// Set by the render world (`first_draw::draw`) once the warm-up texel has been submitted.
    pub drawn: Arc<std::sync::atomic::AtomicBool>,
    /// Current [`GroundWarmUpStage`] as a `u8`, updated by the render world (`first_draw::draw`).
    pub stage: Arc<std::sync::atomic::AtomicU8>,
}

impl GroundWarmUp {
    pub fn new(paint: GroundPaint) -> Self {
        Self {
            paint,
            due: false,
            drawn: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            stage: Arc::new(std::sync::atomic::AtomicU8::new(
                GroundWarmUpStage::Starting as u8,
            )),
        }
    }

    pub fn is_drawn(&self) -> bool {
        self.drawn.load(std::sync::atomic::Ordering::Acquire)
    }

    pub fn stage(&self) -> GroundWarmUpStage {
        GroundWarmUpStage::from_u8(self.stage.load(std::sync::atomic::Ordering::Acquire))
    }
}

/// Saves the ground's paint, and lends the drawn ground the table of its tiles.
pub(super) fn add_ground_tiles(app: &mut App) {
    let mut table = ShaderBuffer::new(
        vec![[0u32; 2]; 2 + pages::TABLE_SLOTS],
        RenderAssetUsages::RENDER_WORLD,
    );
    table.buffer_usage = BufferUsages::STORAGE | BufferUsages::COPY_DST;
    table.label = "ground tile table".into();
    app.world_mut()
        .resource_mut::<Assets<ShaderBuffer>>()
        .insert(SAVED_TABLE.id(), table)
        .expect("the ground's tile table has a fixed asset ID");
    let mut images = app.world_mut().resource_mut::<Assets<Image>>();
    stand_in(&mut images);
    let tiles = GroundTiles {
        mobile: crate::region::worker::on_mobile(),
        ..default()
    };
    render::add_drawing(app, tiles.painted.clone());
    first_draw::add_first_draw(app);
    app.insert_resource(tiles)
        .init_resource::<GroundChanges>()
        .add_systems(
            PostUpdate,
            choose.after(TerrainPatchSystems).before(bind_ground),
        );
}

/// What [`choose`] remembers between frames.
struct Known {
    grid: Weak<RegionGrid>,
    samples: HashMap<Tile, Places>,
    /// Monotonic frame counter for LRU eviction of [`Self::samples`].
    tick: u64,
    /// Where the camera was, and how fast it lately flew (m/s).
    at: DVec3,
    speed: f64,
    /// The last frame's [`Wanted::step`].
    step: i32,
    /// The paint, without what tells its own changes, and the noise's reduction.
    paint: GroundPaint,
    reduction: f32,
}

impl Default for Known {
    fn default() -> Self {
        Self {
            grid: Weak::new(),
            samples: HashMap::default(),
            tick: 0,
            at: DVec3::ZERO,
            speed: 0.0,
            step: 0,
            paint: super::material::default_ground_paint(),
            reduction: 0.0,
        }
    }
}

impl Known {
    /// The camera is at `at`, `secs` after the last frame. Its speed falls off over some frames, so
    /// a slow one among them doesn't call for finer ground.
    fn moved(&mut self, at: DVec3, secs: f64) {
        if secs > 0.0 {
            self.speed = (at.distance(self.at) / secs).max(self.speed * 0.9);
        }
        self.at = at;
    }
}

/// What [`choose`] knows of a tile's ground.
struct Places {
    samples: Arc<Vec<Sample>>,
    dunes: bool,
    last_used: u64,
}

/// Default ground-tile level bias for [`crate::terrain::material::TerrainLook`].
pub(super) const DEFAULT_BIAS: f32 = select::BIAS as f32;

/// The most tiles' samples kept.
const MOST_SAMPLES: usize = 8_192;

/// Chooses the tiles for the region camera, and makes the pages to hold them.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn choose(
    scene: Option<Res<TerrainScene>>,
    origin: Res<RenderOrigin>,
    noise: Res<NoiseQuality>,
    time: Res<Time>,
    cameras: Query<(&Camera, &Transform, &Projection)>,
    mut images: ResMut<Assets<Image>>,
    mut changes: GroundChangesWriter,
    mut ground: ResMut<GroundTiles>,
    mut known: Local<Known>,
) {
    let ground = &mut *ground;
    ground.wanted = Wanted::default();
    ground.changed.clear();
    let Some(scene) = scene else {
        ground.images = SavedImages::default();
        changes.clear_areas();
        *known = Known::default();
        return;
    };
    // While the fields are swapped the old ground stays as it was drawn.
    if scene.fields_pending() {
        return;
    }
    if !known.grid.ptr_eq(&Arc::downgrade(&scene.grid)) {
        known.grid = Arc::downgrade(&scene.grid);
        known.samples.clear();
        ground.waited = 0;
    }
    known.tick = known.tick.wrapping_add(1);
    if known.samples.len() > MOST_SAMPLES {
        evict_oldest_samples(&mut known.samples, MOST_SAMPLES / 2);
    }
    // The mapped roofs tell their own changes, and the rail cuttings aren't painted.
    let paint = GroundPaint {
        rail_cuts: default(),
        volcanic_features: default(),
        ..scene.paint.clone()
    };
    let paint_changed = known.paint != paint;
    let noise_spoiled = should_spoil_for_noise(&mut known.reduction, &noise);
    if paint_changed {
        known.paint = paint;
        known.reduction = noise.reduction();
    }
    if paint_changed || noise_spoiled {
        changes.everywhere();
    }
    changes.drain_into(&mut ground.changed);

    let Ok((camera, transform, Projection::Perspective(lens))) = cameras.get(scene.camera) else {
        return;
    };
    let Some(size) = camera
        .physical_viewport_size()
        .filter(|size| camera.is_active && size.min_element() > 0)
    else {
        return;
    };
    // They only ever grow: the quality ladder changes the view's size in flight.
    let pages = pages_for(size, ground.mobile).max(ground.images.pages);
    if pages != ground.images.pages {
        ground.images = SavedImages::new(pages, &mut images);
    }
    let size = size.as_dvec2();
    let tan = (f64::from(lens.fov) / 2.0).tan();
    let at = origin.to_local(transform.translation);
    known.moved(at, time.delta_secs_f64());
    let grid = &scene.grid;
    let height = |x: f64, z: f64| f64::from(blended_height_m(grid, x, z));
    let above = (at.y - height(at.x, at.z)).max(1.0);
    let turn = known.speed / above;
    ground.flies = turn > FAST_TURN;
    let webgl = cfg!(all(feature = "webgl", target_arch = "wasm32"));
    let eye = Eye {
        at,
        right: transform.right().as_dvec3(),
        up: transform.up().as_dvec3(),
        forward: transform.forward().as_dvec3(),
        tan: DVec2::new(tan * size.x / size.y, tan),
        pixel: 2.0 * tan / size.y,
        finest: finest_at(known.speed),
        first: first_step_for(turn, webgl, ground.mobile),
    };
    let known = &mut *known;
    let tick = known.tick;
    ground.wanted = select_for(
        &eye,
        pages as usize,
        known.step,
        webgl,
        ground.mobile,
        &mut |tile| {
            let places = known.samples.entry(tile).or_insert_with(|| {
                let samples = sample(tile, &height);
                Places {
                    dunes: samples.iter().any(|(p, _)| is_sand_sea(grid, p.x, p.z)),
                    samples: Arc::new(samples),
                    last_used: tick,
                }
            });
            places.last_used = tick;
            places.samples.clone()
        },
    );
    known.step = ground.wanted.step;
    let in_view = ground.wanted.tiles[..ground.wanted.seen].iter();
    ground.creeping.clear();
    if scene.paint.look.wind.w > 0.5 {
        let creeping = in_view.filter(|tile| known.samples.get(tile).is_some_and(|s| s.dunes));
        ground.creeping.extend(creeping);
    }
    ground.lens = [eye.pixel, above];
    ground.waited = if ground.waits(&scene) {
        ground.waited + 1
    } else {
        ground.waited
    };
}

/// Whether a change in [`NoiseQuality`] should mark saved ground tiles stale.
///
/// Pinned changes (`--noise`, bug-shot repros) spoil immediately so the ground matches the pin.
/// Adaptive simplification (`0 -> 1`) never spoils already-baked higher-detail tiles — sampling
/// them costs no more than simplified ones, and rebaking during overload would multiply tile-pass
/// work on every frame of the 0.8 s fade. Adaptive restoration (`1 -> 0`) spoils once when the
/// fade settles back at full detail (`0.0`) rather than on every intermediate fade frame.
fn should_spoil_for_noise(known_reduction: &mut f32, noise: &NoiseQuality) -> bool {
    let reduction = noise.reduction();
    if noise.is_pinned() {
        let changed = *known_reduction != reduction;
        *known_reduction = reduction;
        return changed;
    }
    if reduction > *known_reduction {
        *known_reduction = reduction;
        return false;
    }
    if reduction == 0.0 && *known_reduction > 0.0 {
        *known_reduction = 0.0;
        return true;
    }
    false
}

/// Evicts the oldest entries from `samples`, keeping at most `keep` most recently used tiles so
/// active tiles stay cached instead of causing a full-recompute stutter spike.
fn evict_oldest_samples(samples: &mut HashMap<Tile, Places>, keep: usize) {
    if samples.len() <= keep {
        return;
    }
    let mut ticks: Vec<u64> = samples.values().map(|p| p.last_used).collect();
    let split = ticks.len() - keep;
    let (_, &mut cutoff, _) = ticks.select_nth_unstable(split);
    samples.retain(|_, p| p.last_used >= cutoff);
}

/// Whether the ground of `grid` at local `(x, z)` can be a sand sea.
fn is_sand_sea(grid: &RegionGrid, x: f64, z: f64) -> bool {
    [&grid.inner, &grid.apron].iter().any(|field| {
        taps(field, x, z).0.iter().any(|&i| {
            BiomeClass::from_u8(field.surface()[i][0]).is_some_and(|b| sand_sea_weight(b) > 0.0)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_larger_view_gets_more_pages_within_the_limits() {
        let sizes = [
            (640, 360),
            (1280, 720),
            (1920, 1080),
            (2560, 1440),
            (5120, 2880),
        ];
        let pages = |mobile| sizes.map(|(x, y)| pages_for(UVec2::new(x, y), mobile));
        assert_eq!(pages(false), [192, 256, 384, MOST_PAGES, MOST_PAGES]);
        assert_eq!(pages(true), [192, 256, 384, 384, 384]);
        // WebGPU promises 256 layers of 2048 texels a side.
        assert!(MOST_PAGES / PAGES_A_SIDE.pow(2) <= 256 && PAGES_A_SIDE * select::PAGE <= 2048);
        assert_eq!(PAGE_STEP % PAGES_A_SIDE.pow(2), 0);
        // WebGL2 caps stay smaller and avoid layer counts divisible by 6 (which WebGL2 pads).
        let webgl_desktop = sizes.map(|(x, y)| pages_for_backend(UVec2::new(x, y), false, true));
        let webgl_mobile = sizes.map(|(x, y)| pages_for_backend(UVec2::new(x, y), true, true));
        assert_eq!(webgl_desktop, [192, 256, 256, 256, 256]);
        assert_eq!(webgl_mobile, [128, 128, 128, 128, 128]);
        for cap in [MOST_PAGES_WEBGL, MOST_PAGES_MOBILE_WEBGL] {
            let layers = cap / PAGES_A_SIDE.pow(2);
            assert!(!layers.is_multiple_of(6) && !(layers + 1).is_multiple_of(6));
        }
    }

    /// A flat region with a running camera over it, which looks down.
    pub(super) fn app_over_ground() -> App {
        use crate::terrain::testkit::{region, scene_app};
        let mut app = scene_app(&region(10.0, 20.0, 2026, |_, _| 50.0));
        app.init_resource::<GroundTiles>()
            .init_resource::<GroundChanges>()
            .add_systems(PostUpdate, choose.after(TerrainPatchSystems));
        let camera = app.world().resource::<TerrainScene>().camera;
        let mut camera = app.world_mut().entity_mut(camera);
        *camera.get_mut::<Transform>().unwrap() =
            Transform::from_xyz(0.0, 250.0, 0.0).looking_to(Vec3::new(0.0, -1.0, -1.0), Vec3::Y);
        let mut view = camera.get_mut::<Camera>().unwrap();
        view.is_active = true;
        view.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(1280, 720),
            scale_factor: 1.0,
        });
        app
    }

    /// Takes the picture the camera draws to away.
    pub(super) fn lose_view(app: &mut App) {
        let camera = app.world().resource::<TerrainScene>().camera;
        let mut view = app.world_mut().get_mut::<Camera>(camera).unwrap();
        view.computed.target_info = None;
    }

    #[test]
    fn the_tiles_under_the_camera_are_wanted_while_there_is_a_view() {
        let mut app = app_over_ground();
        app.update();
        let ground = app.world().resource::<GroundTiles>();
        let pages = ground.images.pages;
        assert_eq!(pages, 256, "a view of 1280 x 720");
        assert!(ground.wanted.seen > 0 && ground.wanted.tiles.len() <= pages as usize);
        assert!((ground.lens[1] - 200.0).abs() < 1.0, "{:?}", ground.lens);
        assert_eq!(ground.changed.len(), 1, "a new region's ground is all new");
        assert_eq!(ground.waited, 1);
        assert!(ground.waits(app.world().resource::<TerrainScene>()));

        // At rest nothing changed, and the cloud goes on waiting for the pages to be drawn.
        app.update();
        let ground = app.world().resource::<GroundTiles>();
        assert!(ground.changed.is_empty());
        assert_eq!(ground.waited, 2);
        let heights = app
            .world()
            .resource::<TerrainScene>()
            .paint
            .inner_height
            .id();
        ground.painted.set(heights);
        app.update();
        assert_eq!(app.world().resource::<GroundTiles>().waited, 2);

        // Without a view nothing is wanted, but the pages stay; without a scene they go.
        lose_view(&mut app);
        app.update();
        let ground = app.world().resource::<GroundTiles>();
        assert!(ground.wanted.tiles.is_empty());
        assert_eq!(ground.images.pages, pages);
        app.world_mut()
            .remove_resource::<crate::region::ActiveRegion>();
        app.update();
        app.update();
        let ground = app.world().resource::<GroundTiles>();
        assert_eq!(ground.images, SavedImages::default());
    }

    /// The ground is bound before its first pages exist, and again while there is no view.
    #[test]
    fn without_pages_the_ground_still_gets_texture_arrays() {
        let mut images = Assets::<Image>::default();
        stand_in(&mut images);
        let made = SavedImages::new(FEWEST_PAGES, &mut images);
        for saved in [&SavedImages::default(), &made] {
            for (handle, format) in saved.handles().into_iter().zip(SAVED_FORMATS) {
                let image = images.get(handle).expect("the ground's page image");
                let view = image.texture_view_descriptor.as_ref();
                let dimension = view.and_then(|view| view.dimension);
                assert_eq!(dimension, Some(TextureViewDimension::D2Array));
                assert_eq!(image.texture_descriptor.format, format);
            }
        }
    }

    #[test]
    fn the_shaders_mirror_the_layout() {
        let ground = include_str!("../../../timefly/assets/shaders/ground.wesl");
        for line in [
            format!("const FINEST: i32 = {};", select::FINEST),
            format!("const COARSEST: i32 = {};", select::COARSEST),
            format!("const PAGE: i32 = {};", select::PAGE),
            format!("const PAGE_OWN: i32 = {};", select::OWN),
            format!("const PAGE_BORDER: i32 = {};", select::BORDER),
            format!("const PAGES_A_SIDE: i32 = {PAGES_A_SIDE};"),
            format!("const SLOTS: i32 = {};", pages::SLOTS),
            format!("const FADE_FRAMES: f32 = {}.0;", pages::FADE),
            format!("slots: array<vec2<u32>, {}>,", pages::TABLE_SLOTS),
        ] {
            assert!(ground.contains(&line), "ground.wesl lacks {line}");
        }
        let paint = include_str!("../../../timefly/assets/shaders/terrain.wesl");
        let jobs = format!("list: array<Job, {}>", pages::MOST_JOBS);
        assert!(paint.contains(&jobs), "{jobs}");
        assert!(paint.contains(&format!("const PAGE: i32 = {};", select::PAGE)));
        for name in ["GROUND_ROUGHNESS", "GROUND_GLOSS_RANGE"] {
            let line = |src: &'static str| {
                let mut lines = src.lines();
                lines.find(|l| l.starts_with(&format!("const {name}: f32 = ")))
            };
            assert!(line(ground).is_some());
            assert_eq!(line(ground), line(paint));
        }
    }

    #[test]
    fn adaptive_noise_fade_does_not_spoil_tiles_every_frame() {
        let mut known = 0.0;
        let mut noise = NoiseQuality::default();
        // Simplifying 0 -> 1 never spoils already-baked higher-detail tiles.
        for step in 1..=20 {
            noise.set_reduction_for_test(step as f32 / 20.0);
            assert!(!should_spoil_for_noise(&mut known, &noise));
        }
        assert_eq!(known, 1.0);
        // Restoring 1 -> 0 does not spoil on intermediate fade frames...
        for step in (1..20).rev() {
            noise.set_reduction_for_test(step as f32 / 20.0);
            assert!(!should_spoil_for_noise(&mut known, &noise));
        }
        // ...and spoils exactly once when full detail settles at 0.0.
        noise.set_reduction_for_test(0.0);
        assert!(should_spoil_for_noise(&mut known, &noise));
        assert!(!should_spoil_for_noise(&mut known, &noise));

        // Pinned changes still spoil immediately once.
        let pinned = NoiseQuality::pinned_at(0.5);
        assert!(should_spoil_for_noise(&mut known, &pinned));
        assert!(!should_spoil_for_noise(&mut known, &pinned));
    }

    #[test]
    fn sample_cache_eviction_keeps_recently_used_tiles() {
        let mut map = HashMap::new();
        for i in 0..16 {
            map.insert(
                Tile {
                    level: 0,
                    at: IVec2::new(i, 0),
                },
                Places {
                    samples: Arc::new(Vec::new()),
                    dunes: false,
                    last_used: i as u64,
                },
            );
        }
        evict_oldest_samples(&mut map, 8);
        assert_eq!(map.len(), 8);
        for i in 8..16 {
            assert!(map.contains_key(&Tile {
                level: 0,
                at: IVec2::new(i, 0),
            }));
        }
    }

    #[test]
    fn page_anisotropy_clamps_by_backend_and_device() {
        assert_eq!(page_anisotropy(true, true), 2);
        assert_eq!(page_anisotropy(true, false), 4);
        assert_eq!(page_anisotropy(false, true), 8);
        assert_eq!(page_anisotropy(false, false), 8);
    }
}
