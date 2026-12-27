//! Globe data: loads manifest v2, the cube frames, plate footprints and rotations; builds the
//! validated [`Timeline`] and [`CrustModel`]; and maps timeline image slots to image handles.
//!
//! The manifest loader does the CPU work off the main thread: it parses the manifest, reads the
//! footprint and rotation files, builds both aggregates through their validating constructors and
//! starts one image load per unique frame file. `poll_globe_load` waits for the images, checks
//! their formats against the frame sources and enters [`GlobeLoadState::Ready`] or
//! [`GlobeLoadState::Failed`].

use std::fmt;
use std::sync::Arc;

use bevy::asset::io::{AssetReaderError, Reader};
use bevy::asset::{
    AssetLoadError, AssetLoader, AssetPath, LoadContext, LoadState, ReadAssetBytesError,
    RecursiveDependencyLoadState, RenderAssetUsages,
};
use bevy::image::ImageSampler;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};
use serde::Deserialize;
use timefly_core::formats::{
    DType, FormatError, Grid, GridKind, read_tfgrid, read_tfplates, read_tfrot,
};
use timefly_core::geodynamics::{CrustModel, CrustModelError};
use timefly_core::surface::{FrameMeta, FrameSource, Timeline, TimelineError};
use tracing::instrument;

use crate::asset_retry::AssetRetry;
use crate::diagnostics::DiagnosticsContext;
use crate::diagnostics::aspects::DiagnosticsAppExt;

/// The production manifest, relative to the asset root.
pub const MANIFEST_PATH: &str = "data/globe/manifest.json";
pub const MANIFEST_VERSION: u32 = 2;

/// Whether the globe's CPU data is loaded. `Ready` lets the render plugins build the globe.
#[derive(States, Copy, Clone, Debug, PartialEq, Eq, Hash, Default)]
pub enum GlobeLoadState {
    #[default]
    Loading,
    Ready,
    Failed,
}

/// The validated globe data, published before the transition to [`GlobeLoadState::Ready`].
#[derive(Resource)]
pub struct GlobeData {
    /// Which bake this is: manifest version and `manifest.json` hash.
    pub revision: BakeRevision,
    pub cube_size: u32,
    /// Shared, so region generation can take it off the main thread without a copy.
    pub timeline: Arc<Timeline>,
    /// One handle per unique frame file, indexed by [`FrameMeta::image_slot`].
    pub images: Vec<Handle<Image>>,
    /// Each frame file's asset path, indexed like [`images`](Self::images). Region generation
    /// loads the frames it needs again as CPU grids (`region::frames::CpuGrid`), since the
    /// images keep no CPU bytes.
    pub frame_paths: Vec<AssetPath<'static>>,
    /// Shared, like [`timeline`](Self::timeline).
    pub crust: Arc<CrustModel>,
    pub attribution: Vec<String>,
}

impl GlobeData {
    /// The image of timeline frame `frame`.
    pub fn frame_image(&self, frame: usize) -> &Handle<Image> {
        &self.images[self.timeline.frames()[frame].image_slot as usize]
    }

    /// The asset path of timeline frame `frame`'s file.
    pub fn frame_path(&self, frame: usize) -> &AssetPath<'static> {
        &self.frame_paths[self.timeline.frames()[frame].image_slot as usize]
    }
}

/// Why the globe data failed to load, for the "data failed to load" message.
#[derive(Resource, Clone, Debug, thiserror::Error)]
pub enum GlobeLoadError {
    #[error("{}",describe_load_error(path,source).trim_end())]
    Asset {
        path: String,
        source: Arc<AssetLoadError>,
    },
    #[error("a frame image failed to load")]
    Image,
    #[error("the manifest asset is missing after loading")]
    MissingManifest,
    #[error("{0}")]
    Invalid(#[source] Arc<GlobeDataError>),
}

impl GlobeLoadError {
    /// Whether loading again may succeed: a dropped connection or a server's passing trouble
    /// (an HTTP 503 from the host, say) rather than a missing or broken file.
    pub fn retryable(&self) -> bool {
        match self {
            GlobeLoadError::Asset { source, .. } => {
                crate::asset_retry::retryable_manifest_error::<GlobeDataError>(source, |e| {
                    matches!(
                        e,
                        GlobeDataError::Io(_)
                            | GlobeDataError::Read {
                                retryable: true,
                                ..
                            }
                    )
                })
            }
            GlobeLoadError::Image | GlobeLoadError::MissingManifest => true,
            GlobeLoadError::Invalid(_) => false,
        }
    }
}

/// Everything that can go wrong loading the globe data.
#[derive(thiserror::Error, Debug)]
pub enum GlobeDataError {
    Io(String),
    Manifest(String),
    Version {
        got: u32,
    },
    MissingSourceRotationAge {
        frame: usize,
    },
    Read {
        path: String,
        error: String,
        /// Whether reading again may succeed ([`crate::asset_retry::reader_failure`]).
        retryable: bool,
    },
    Format {
        path: String,
        #[source]
        error: FormatError,
    },
    Crust(#[source] CrustModelError),
    Timeline(#[source] TimelineError),
    CubeSize {
        what: String,
        expected: u32,
        got: u32,
    },
    Grid(String),
    ImageFormat {
        frame: usize,
        expected: TextureFormat,
        got: TextureFormat,
    },
    ImageMissing {
        slot: usize,
    },
}

impl fmt::Display for GlobeDataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GlobeDataError::Io(e) => write!(f, "could not read: {e}"),
            GlobeDataError::Manifest(e) => write!(f, "invalid manifest: {e}"),
            GlobeDataError::Version { got } => write!(
                f,
                "manifest version {got} is not supported (expected {MANIFEST_VERSION})"
            ),
            GlobeDataError::MissingSourceRotationAge { frame } => {
                write!(f, "paleodem frame {frame} has no source_rotation_age_myr")
            }
            GlobeDataError::Read { path, error, .. } => {
                write!(f, "could not read {path}: {error}")
            }
            GlobeDataError::Format { path, error } => write!(f, "{path}: {error}"),
            GlobeDataError::Crust(e) => write!(f, "{e}"),
            GlobeDataError::Timeline(e) => write!(f, "invalid timeline: {e}"),
            GlobeDataError::CubeSize {
                what,
                expected,
                got,
            } => write!(
                f,
                "{what} has cube size {got}, but the manifest says {expected}"
            ),
            GlobeDataError::Grid(why) => write!(f, "unsupported frame grid: {why}"),
            GlobeDataError::ImageFormat {
                frame,
                expected,
                got,
            } => write!(
                f,
                "frame {frame}: image format {got:?} does not match its source (expected {expected:?})"
            ),
            GlobeDataError::ImageMissing { slot } => {
                write!(f, "image slot {slot} is not in the image assets")
            }
        }
    }
}

#[derive(Deserialize)]
struct ManifestFile {
    version: u32,
    cube_size: u32,
    frames: Vec<ManifestFrame>,
    footprints: String,
    rotations: String,
    sea_level_curve: Vec<(f64, f64)>,
    #[serde(default)]
    attribution: Vec<String>,
}

#[derive(Deserialize)]
struct ManifestFrame {
    age_myr: f64,
    file: String,
    source: SourceName,
    #[serde(default)]
    source_rotation_age_myr: Option<f64>,
}

#[derive(Deserialize, Copy, Clone, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
enum SourceName {
    Ice6g,
    Paleodem,
}

/// Frame metadata with image slots assigned by first occurrence of each file, and the unique
/// files in slot order. Repeated files share one slot.
fn frames_and_files(
    frames: &[ManifestFrame],
) -> Result<(Vec<FrameMeta>, Vec<String>), GlobeDataError> {
    let mut files: Vec<String> = Vec::new();
    let mut metas = Vec::with_capacity(frames.len());
    for (index, frame) in frames.iter().enumerate() {
        let slot = match files.iter().position(|f| *f == frame.file) {
            Some(slot) => slot,
            None => {
                files.push(frame.file.clone());
                files.len() - 1
            }
        };
        let source = match frame.source {
            SourceName::Ice6g => FrameSource::Ice6g,
            SourceName::Paleodem => FrameSource::PaleoDem {
                source_rotation_age_myr: frame
                    .source_rotation_age_myr
                    .ok_or(GlobeDataError::MissingSourceRotationAge { frame: index })?,
            },
        };
        metas.push(FrameMeta {
            age_myr: frame.age_myr,
            source,
            image_slot: slot as u32,
        });
    }
    Ok((metas, files))
}

/// Identifies a bake: the manifest version and the SHA-256 of `manifest.json` (which lists every
/// frame file with its own hash-relevant metadata), so reports can confirm the same bake.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BakeRevision {
    pub manifest_version: u32,
    /// Lowercase hex SHA-256 of the manifest file (`shasum -a 256 manifest.json`).
    pub manifest_sha256: String,
}

impl BakeRevision {
    /// e.g. `manifest v2, sha256 013f81f437f19736`.
    pub fn summary(&self) -> String {
        format!(
            "manifest v{}, sha256 {}",
            self.manifest_version,
            &self.manifest_sha256[..16.min(self.manifest_sha256.len())]
        )
    }
}

/// The manifest, with its aggregates validated and its frame images loading.
#[derive(Asset, TypePath)]
pub struct GlobeManifest {
    pub revision: BakeRevision,
    pub cube_size: u32,
    pub timeline: Timeline,
    pub crust: CrustModel,
    /// The asset path of each unique frame image, in slot order.
    pub frame_paths: Vec<AssetPath<'static>>,
    pub attribution: Vec<String>,
    /// The plate files' bytes, kept for the web's region worker ([`PlateFiles`]).
    pub plate_files: PlateFiles,
}

/// The `.tfplates` and `.tfrot` files the globe's plates were read from: the web's region
/// worker builds its own [`CrustModel`] from them (`region::worker`), and drops this once sent.
#[derive(Resource, Clone, Debug, Default)]
pub struct PlateFiles {
    pub footprints: Arc<Vec<u8>>,
    pub rotations: Arc<Vec<u8>>,
}

#[derive(Default, TypePath)]
pub struct GlobeManifestLoader;

impl AssetLoader for GlobeManifestLoader {
    type Asset = GlobeManifest;
    type Settings = ();
    type Error = GlobeDataError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        load_context: &mut LoadContext<'_>,
    ) -> Result<GlobeManifest, GlobeDataError> {
        let mut bytes = Vec::new();
        reader
            .read_to_end(&mut bytes)
            .await
            .map_err(|e| GlobeDataError::Io(e.to_string()))?;
        load_manifest(&bytes, load_context).await
    }

    fn extensions(&self) -> &[&str] {
        &["json"]
    }
}

/// A read error without the absolute file path some variants carry (spec §20: no personal
/// data in logs); the caller names the asset path.
fn describe_read_error(e: &ReadAssetBytesError) -> String {
    match e {
        ReadAssetBytesError::AssetReaderError(e) => describe_reader_error(e),
        ReadAssetBytesError::Io { source, .. } => source.to_string(),
        other => other.to_string(),
    }
}

fn describe_reader_error(e: &AssetReaderError) -> String {
    match e {
        AssetReaderError::NotFound(_) => "file not found".to_string(),
        other => other.to_string(),
    }
}

/// A load error for the message and log, naming the asset path instead of the file path.
pub fn describe_load_error(path: &str, e: &AssetLoadError) -> String {
    match e {
        AssetLoadError::AssetReaderError(e) => format!("{path}: {}", describe_reader_error(e)),
        other => other.to_string(),
    }
}

fn sibling_path(parent: &AssetPath<'_>, file: &str) -> Result<AssetPath<'static>, GlobeDataError> {
    let path = AssetPath::try_parse(file)
        .map_err(|e| GlobeDataError::Manifest(format!("invalid asset path {file:?}: {e}")))?;
    Ok(parent.resolve_embed(&path))
}

async fn read_sibling(
    load_context: &mut LoadContext<'_>,
    file: &str,
) -> Result<(String, Vec<u8>), GlobeDataError> {
    let path = sibling_path(load_context.path(), file)?;
    let bytes = load_context
        .read_asset_bytes(path.clone())
        .await
        .map_err(|e| GlobeDataError::Read {
            path: path.to_string(),
            error: describe_read_error(&e),
            retryable: match &e {
                ReadAssetBytesError::AssetReaderError(e) => {
                    crate::asset_retry::reader_failure(e).retryable
                }
                ReadAssetBytesError::Io { .. } => true,
                _ => false,
            },
        })?;
    Ok((path.to_string(), bytes))
}

#[instrument(level = "debug", skip_all, fields(path = %load_context.path(), len = bytes.len()), err)]
async fn load_manifest(
    bytes: &[u8],
    load_context: &mut LoadContext<'_>,
) -> Result<GlobeManifest, GlobeDataError> {
    let manifest: ManifestFile =
        serde_json::from_slice(bytes).map_err(|e| GlobeDataError::Manifest(e.to_string()))?;
    if manifest.version != MANIFEST_VERSION {
        return Err(GlobeDataError::Version {
            got: manifest.version,
        });
    }
    let revision = BakeRevision {
        manifest_version: manifest.version,
        manifest_sha256: timefly_core::sha256::sha256_hex(bytes),
    };
    let (frames, files) = frames_and_files(&manifest.frames)?;

    let (path, footprint_bytes) = read_sibling(load_context, &manifest.footprints).await?;
    let footprints = read_tfplates(&footprint_bytes).map_err(|error| GlobeDataError::Format {
        path: path.clone(),
        error,
    })?;
    if footprints.cube_size != manifest.cube_size {
        return Err(GlobeDataError::CubeSize {
            what: path,
            expected: manifest.cube_size,
            got: footprints.cube_size,
        });
    }
    let (path, rotation_bytes) = read_sibling(load_context, &manifest.rotations).await?;
    let rotations =
        read_tfrot(&rotation_bytes).map_err(|error| GlobeDataError::Format { path, error })?;
    let crust = CrustModel::new(rotations, footprints).map_err(GlobeDataError::Crust)?;

    let timeline =
        Timeline::new(frames, manifest.sea_level_curve).map_err(GlobeDataError::Timeline)?;
    timeline
        .check_rotation_coverage(&crust.rotations().times_myr)
        .map_err(GlobeDataError::Timeline)?;

    // Frame images are started in `poll_globe_load`: opening-age slots first, the rest streamed
    // in the background once the globe is ready.
    let frame_paths = files
        .iter()
        .map(|file| sibling_path(load_context.path(), file))
        .collect::<Result<Vec<_>, GlobeDataError>>()?;
    Ok(GlobeManifest {
        revision,
        cube_size: manifest.cube_size,
        timeline,
        crust,
        frame_paths,
        attribution: manifest.attribution,
        plate_files: PlateFiles {
            footprints: Arc::new(footprint_bytes),
            rotations: Arc::new(rotation_bytes),
        },
    })
}

/// Loads a cube `.tfgrid` as a cube-map [`Image`].
#[derive(Default, TypePath)]
pub struct TfgridLoader;

impl AssetLoader for TfgridLoader {
    type Asset = Image;
    type Settings = ();
    type Error = GlobeDataError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        load_context: &mut LoadContext<'_>,
    ) -> Result<Image, GlobeDataError> {
        let mut bytes = Vec::new();
        reader
            .read_to_end(&mut bytes)
            .await
            .map_err(|e| GlobeDataError::Io(e.to_string()))?;
        decode_tfgrid(&bytes, load_context.path())
    }

    fn extensions(&self) -> &[&str] {
        &["tfgrid"]
    }
}

#[instrument(level = "debug", skip_all, fields(path = %path, len = bytes.len()), err)]
fn decode_tfgrid(bytes: &[u8], path: &AssetPath<'_>) -> Result<Image, GlobeDataError> {
    let grid = read_tfgrid(bytes).map_err(|error| GlobeDataError::Format {
        path: path.to_string(),
        error,
    })?;
    grid_to_image(grid)
}

/// The texture format of a frame grid: two f16 channels (PaleoDEM) → `Rg16Float`, four
/// (ICE-6G_C) → `Rgba16Float`. Both are filterable WebGPU baseline formats.
pub fn grid_texture_format(grid: &Grid) -> Result<TextureFormat, GlobeDataError> {
    if grid.kind != GridKind::Cube {
        return Err(GlobeDataError::Grid("frames must be cube grids".into()));
    }
    if grid.dtype != DType::F16 {
        return Err(GlobeDataError::Grid(format!(
            "frames must be f16, got {:?}",
            grid.dtype
        )));
    }
    match grid.channels {
        2 => Ok(TextureFormat::Rg16Float),
        4 => Ok(TextureFormat::Rgba16Float),
        n => Err(GlobeDataError::Grid(format!(
            "frames must have 2 or 4 channels, got {n}"
        ))),
    }
}

/// A cube grid as a six-layer cube-map image. The `[face][row][col][channel]` layout is wgpu's
/// layer-major order, with faces in cube-layer order (+X, −X, +Y, −Y, +Z, −Z). Only the render
/// world keeps the image, so Bevy drops the CPU bytes once they are uploaded.
pub fn grid_to_image(grid: Grid) -> Result<Image, GlobeDataError> {
    let format = grid_texture_format(&grid)?;
    let mut image = Image::new(
        Extent3d {
            width: grid.width,
            height: grid.height,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        grid.data,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image.sampler = ImageSampler::linear();
    Ok(image)
}

/// What [`check_frame_images`] needs to know about a loaded image.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ImageInfo {
    pub format: TextureFormat,
    pub size: u32,
    pub layers: u32,
}

impl ImageInfo {
    fn of(image: &Image) -> ImageInfo {
        let size = image.texture_descriptor.size;
        ImageInfo {
            format: image.texture_descriptor.format,
            size: if size.width == size.height {
                size.width
            } else {
                0
            },
            layers: size.depth_or_array_layers,
        }
    }
}

/// Checks loaded frame images against their source format and the manifest's cube size.
/// Slots with `None` are skipped when `require_all` is `false` (background streaming).
pub fn check_frame_images(
    timeline: &Timeline,
    cube_size: u32,
    images: &[Option<ImageInfo>],
) -> Result<(), GlobeDataError> {
    check_frame_slots(timeline, cube_size, images, None)
}

fn check_frame_slots(
    timeline: &Timeline,
    cube_size: u32,
    images: &[Option<ImageInfo>],
    only: Option<&[usize]>,
) -> Result<(), GlobeDataError> {
    let check_slot = |slot: usize| only.is_none_or(|slots| slots.contains(&slot));
    for (slot, info) in images.iter().enumerate() {
        if !check_slot(slot) {
            continue;
        }
        let info = info.ok_or(GlobeDataError::ImageMissing { slot })?;
        if info.size != cube_size || info.layers != 6 {
            return Err(GlobeDataError::CubeSize {
                what: format!("image slot {slot}"),
                expected: cube_size,
                got: info.size,
            });
        }
    }
    for (frame, meta) in timeline.frames().iter().enumerate() {
        let slot = meta.image_slot as usize;
        if !check_slot(slot) {
            continue;
        }
        let expected = expected_slot_format(meta.source);
        let got = images
            .get(slot)
            .copied()
            .flatten()
            .ok_or(GlobeDataError::ImageMissing { slot })?
            .format;
        if got != expected {
            return Err(GlobeDataError::ImageFormat {
                frame,
                expected,
                got,
            });
        }
    }
    Ok(())
}

fn expected_slot_format(source: FrameSource) -> TextureFormat {
    match source {
        FrameSource::Ice6g => TextureFormat::Rgba16Float,
        FrameSource::PaleoDem { .. } => TextureFormat::Rg16Float,
    }
}

/// Unique image slots required immediately so the opening age (0.0 Myr) and bridge frame render
/// without waiting for all ~136 historical frames.
pub(crate) fn critical_image_slots(timeline: &Timeline) -> Vec<usize> {
    let frames = timeline.frames();
    let mut slots = Vec::new();
    let mut push_frame = |frame: usize| {
        if let Some(meta) = frames.get(frame) {
            let slot = meta.image_slot as usize;
            if !slots.contains(&slot) {
                slots.push(slot);
            }
        }
    };
    push_frame(0);
    push_frame(timeline.bridge_frame_index());
    match timeline.select_frames(0.0) {
        timefly_core::surface::FrameSelection::Recent(b) => {
            push_frame(b.younger);
            push_frame(b.older);
        }
        timefly_core::surface::FrameSelection::Deep(d) => {
            push_frame(d.frames.younger);
            push_frame(d.frames.older);
        }
        timefly_core::surface::FrameSelection::Bridge { recent, deep, .. } => {
            push_frame(recent);
            push_frame(deep.frames.younger);
            push_frame(deep.frames.older);
        }
    }
    slots.sort_unstable();
    slots
}

/// A 1×1×6 cube placeholder matching a frame slot's format until its real `.tfgrid` arrives.
fn placeholder_cube(format: TextureFormat) -> Image {
    let bytes_per_pixel = match format {
        TextureFormat::Rg16Float => 4,
        _ => 8,
    };
    let mut image = Image::new(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        vec![0; 6 * bytes_per_pixel],
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image.sampler = ImageSampler::linear();
    image
}

/// Where the progress of a load stands, from the manifest's load states.
#[derive(Clone, Debug)]
pub enum LoadProgress {
    Waiting,
    ManifestFailed(std::sync::Arc<AssetLoadError>),
    /// A frame image failed; which one is looked up from the images' own states.
    ImageFailed,
    Loaded,
}

/// Decides the load progress from the manifest's own and recursive dependency load states.
pub fn load_progress(own: &LoadState, deps: &RecursiveDependencyLoadState) -> LoadProgress {
    match (own, deps) {
        (LoadState::Failed(e), _) => LoadProgress::ManifestFailed(e.clone()),
        (_, RecursiveDependencyLoadState::Failed(_)) => LoadProgress::ImageFailed,
        (LoadState::Loaded, RecursiveDependencyLoadState::Loaded) => LoadProgress::Loaded,
        _ => LoadProgress::Waiting,
    }
}

/// Maximum number of non-opening globe frames downloaded at once in the background.
const BACKGROUND_FRAME_CONCURRENCY: usize = 6;

/// Remaining globe frame slots still streaming in after [`GlobeLoadState::Ready`].
#[derive(Resource)]
struct BackgroundGlobeFrames {
    /// `(slot, representative_age_myr)` waiting to start loading.
    pending: Vec<(usize, f64)>,
    /// Currently loading `(slot, handle)`.
    in_flight: Vec<(usize, Handle<Image>)>,
    /// Transient retry state per slot that failed at least once.
    retries: Vec<(usize, f64, AssetRetry)>,
}

/// The manifest being loaded: `None` between a failed try and the next
/// ([`crate::asset_retry::RETRY_DELAYS_S`]), so the failed load's assets are freed and the next
/// try reads every file again.
#[derive(Resource)]
struct GlobeLoad {
    manifest: Option<Handle<GlobeManifest>>,
    /// Once the manifest loads, the critical opening-age slots being fetched before `Ready`.
    critical: Vec<(usize, Handle<Image>)>,
    started_at: Instant,
    retry: AssetRetry,
}

/// Progress through the manifest's unique globe frame files, once the manifest is loaded.
#[derive(Resource, Default, PartialEq, Eq)]
pub struct GlobeFrameLoadProgress {
    pub loaded: usize,
    pub total: usize,
}

#[derive(Resource)]
struct GlobeManifestPath(String);

/// Loads the globe data and drives [`GlobeLoadState`].
pub struct GlobeDataPlugin {
    /// The manifest, relative to the asset root.
    pub manifest_path: String,
}

impl Default for GlobeDataPlugin {
    fn default() -> Self {
        GlobeDataPlugin {
            manifest_path: MANIFEST_PATH.to_string(),
        }
    }
}

impl Plugin for GlobeDataPlugin {
    #[tracing::instrument(name = "GlobeDataPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_asset::<GlobeManifest>()
            .init_asset_loader::<GlobeManifestLoader>()
            .init_asset_loader::<TfgridLoader>()
            .add_logged_state::<GlobeLoadState>()
            .init_resource::<GlobeFrameLoadProgress>()
            .insert_resource(GlobeManifestPath(self.manifest_path.clone()))
            .add_systems(Startup, start_globe_load)
            .add_systems(
                Update,
                poll_globe_load.run_if(in_state(GlobeLoadState::Loading)),
            )
            .add_systems(
                Update,
                stream_remaining_globe_frames
                    .run_if(in_state(GlobeLoadState::Ready))
                    .run_if(resource_exists::<BackgroundGlobeFrames>),
            );
    }
}

fn start_globe_load(
    mut commands: Commands,
    server: Res<AssetServer>,
    path: Res<GlobeManifestPath>,
    context: Option<ResMut<DiagnosticsContext>>,
) {
    commands.insert_resource(GlobeLoad {
        started_at: Instant::now(),
        manifest: Some(server.load(path.0.clone())),
        critical: Vec::new(),
        retry: AssetRetry::default(),
    });
    if let Some(mut context) = context {
        context.load_state = Some("Loading".into());
    }
}

/// Gathers the manifest's load states, fetches only the opening-age critical frame images before
/// transitioning to [`GlobeLoadState::Ready`], and queues remaining frames for background streaming.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn poll_globe_load(
    mut commands: Commands,
    load: Option<ResMut<GlobeLoad>>,
    path: Res<GlobeManifestPath>,
    time: Res<Time<Real>>,
    server: Res<AssetServer>,
    mut manifests: ResMut<Assets<GlobeManifest>>,
    mut images: ResMut<Assets<Image>>,
    mut progress: ResMut<GlobeFrameLoadProgress>,
    mut next: ResMut<NextState<GlobeLoadState>>,
    context: Option<ResMut<DiagnosticsContext>>,
) {
    let Some(mut load) = load else { return };
    let now_s = time.elapsed_secs_f64();
    let Some(handle) = load.manifest.clone() else {
        if load.retry.due(now_s) {
            load.retry.retry_at_s = None;
            load.critical.clear();
            load.manifest = Some(server.load(path.0.clone()));
        }
        return;
    };
    let Some(own) = server.get_load_state(&handle) else {
        return;
    };
    let outcome = match own {
        LoadState::Failed(source) => Err(GlobeLoadError::Asset {
            path: path.0.clone(),
            source,
        }),
        LoadState::Loaded => match manifests.get(&handle) {
            None => Err(GlobeLoadError::MissingManifest),
            Some(manifest) => {
                if load.critical.is_empty() {
                    let critical_slots = critical_image_slots(&manifest.timeline);
                    load.critical = critical_slots
                        .into_iter()
                        .map(|slot| {
                            let h = server.load::<Image>(manifest.frame_paths[slot].clone());
                            (slot, h)
                        })
                        .collect();
                }
                let mut loaded_count = 0;
                let mut failed = None;
                for (_, h) in &load.critical {
                    match server.get_load_state(h) {
                        Some(LoadState::Loaded) => loaded_count += 1,
                        Some(LoadState::Failed(e)) => {
                            let image_path = server.get_path(h).map(|p| p.to_string());
                            failed = Some(GlobeLoadError::Asset {
                                path: image_path.unwrap_or_else(|| "?".into()),
                                source: e,
                            });
                            break;
                        }
                        _ => {}
                    }
                }
                if let Some(err) = failed {
                    Err(err)
                } else if loaded_count < load.critical.len() {
                    progress.set_if_neq(GlobeFrameLoadProgress {
                        loaded: loaded_count,
                        total: load.critical.len(),
                    });
                    return;
                } else {
                    let critical_slots: Vec<usize> =
                        load.critical.iter().map(|(s, _)| *s).collect();
                    let mut infos: Vec<Option<ImageInfo>> = vec![None; manifest.frame_paths.len()];
                    for &(slot, ref h) in &load.critical {
                        infos[slot] = images.get(h).map(ImageInfo::of);
                    }
                    check_frame_slots(
                        &manifest.timeline,
                        manifest.cube_size,
                        &infos,
                        Some(&critical_slots),
                    )
                    .map_err(|e| GlobeLoadError::Invalid(Arc::new(e)))
                }
            }
        },
        _ => return,
    };

    // A passing failure (the host's 503, a dropped connection): drop this try, so its assets
    // are freed, and load everything again shortly; the last try's failure stands.
    if let Err(error) = &outcome
        && error.retryable()
    {
        load.retry.record(true, now_s);
        if let Some(at) = load.retry.retry_at_s {
            warn!(
                startup_stage = "globe data loading",
                elapsed_ms = load.started_at.elapsed().as_millis(),
                %error,
                retry_in_s = format!("{:.0}", at - now_s),
                "globe data failed to load; trying again"
            );
            load.critical.clear();
            load.manifest = None;
            return;
        }
    }
    let state = match outcome {
        Ok(()) => {
            let manifest = manifests.remove(&handle).expect("checked present above");
            let slot_count = manifest.frame_paths.len();
            let mut slot_formats = vec![TextureFormat::Rgba16Float; slot_count];
            let mut slot_ages = vec![f64::MAX; slot_count];
            for meta in manifest.timeline.frames() {
                let s = meta.image_slot as usize;
                slot_formats[s] = expected_slot_format(meta.source);
                slot_ages[s] = slot_ages[s].min(meta.age_myr);
            }
            let placeholder_rgba = images.add(placeholder_cube(TextureFormat::Rgba16Float));
            let placeholder_rg = images.add(placeholder_cube(TextureFormat::Rg16Float));
            let mut handles: Vec<Handle<Image>> = slot_formats
                .iter()
                .map(|&fmt| {
                    if fmt == TextureFormat::Rg16Float {
                        placeholder_rg.clone()
                    } else {
                        placeholder_rgba.clone()
                    }
                })
                .collect();
            let mut is_loaded = vec![false; slot_count];
            for (slot, h) in std::mem::take(&mut load.critical) {
                handles[slot] = h;
                is_loaded[slot] = true;
            }
            let pending: Vec<(usize, f64)> = (0..slot_count)
                .filter(|&slot| !is_loaded[slot])
                .map(|slot| (slot, slot_ages[slot]))
                .collect();
            let critical_count = slot_count - pending.len();
            info!(
                startup_stage = "globe data loading",
                elapsed_ms = load.started_at.elapsed().as_millis(),
                frames = manifest.timeline.frames().len(),
                images = slot_count,
                critical_images = critical_count,
                plates = manifest.crust.rotations().plate_ids.len(),
                cube_size = manifest.cube_size,
                revision = %manifest.revision.summary(),
                "globe data loaded"
            );
            progress.set_if_neq(GlobeFrameLoadProgress {
                loaded: critical_count,
                total: critical_count,
            });
            if !pending.is_empty() {
                commands.insert_resource(BackgroundGlobeFrames {
                    pending,
                    in_flight: Vec::new(),
                    retries: Vec::new(),
                });
            }
            #[cfg(target_arch = "wasm32")]
            commands.insert_resource(manifest.plate_files.clone());
            commands.insert_resource(GlobeData {
                revision: manifest.revision,
                cube_size: manifest.cube_size,
                timeline: Arc::new(manifest.timeline),
                images: handles,
                frame_paths: manifest.frame_paths,
                crust: Arc::new(manifest.crust),
                attribution: manifest.attribution,
            });
            GlobeLoadState::Ready
        }
        Err(error) => {
            error!(
                startup_stage = "globe data loading",
                elapsed_ms = load.started_at.elapsed().as_millis(),
                %error,
                "globe data failed to load"
            );
            commands.insert_resource(error);
            GlobeLoadState::Failed
        }
    };
    commands.remove_resource::<GlobeLoad>();
    next.set(state);
    if let Some(mut context) = context {
        context.load_state = Some(format!("{state:?}"));
    }
}

fn is_valid_globe_frame_image(
    timeline: &Timeline,
    cube_size: u32,
    slot: usize,
    info: ImageInfo,
) -> bool {
    let expected = timeline
        .frames()
        .iter()
        .find(|m| m.image_slot as usize == slot)
        .map(|m| expected_slot_format(m.source));
    info.size == cube_size && info.layers == 6 && expected.is_none_or(|e| e == info.format)
}

fn record_failed_globe_frame(
    bg: &mut BackgroundGlobeFrames,
    timeline: &Timeline,
    slot: usize,
    err: &AssetLoadError,
    now_s: f64,
) {
    let retryable = crate::asset_retry::retryable_manifest_error::<GlobeDataError>(err, |e| {
        matches!(
            e,
            GlobeDataError::Io(_)
                | GlobeDataError::Read {
                    retryable: true,
                    ..
                }
        )
    });
    let age = timeline
        .frames()
        .iter()
        .find(|m| m.image_slot as usize == slot)
        .map_or(f64::MAX, |m| m.age_myr);
    let mut retry = AssetRetry::default();
    if let Some(pos) = bg.retries.iter().position(|(s, _, _)| *s == slot) {
        retry = bg.retries.remove(pos).2;
    }
    retry.record(retryable, now_s);
    if retry.retry_at_s.is_some() {
        bg.retries.push((slot, age, retry));
    } else {
        warn!(slot, %err, "background globe frame failed to load");
    }
}

fn poll_in_flight_globe_frames(
    bg: &mut BackgroundGlobeFrames,
    data: &mut GlobeData,
    server: &AssetServer,
    images: &Assets<Image>,
    now_s: f64,
) {
    let mut completed = Vec::new();
    let mut still_in_flight = Vec::with_capacity(bg.in_flight.len());
    for (slot, handle) in std::mem::take(&mut bg.in_flight) {
        match server.get_load_state(&handle) {
            Some(LoadState::Loaded) => {
                if let Some(info) = images.get(&handle).map(ImageInfo::of) {
                    if is_valid_globe_frame_image(&data.timeline, data.cube_size, slot, info) {
                        completed.push((slot, handle));
                    } else {
                        warn!(
                            slot,
                            ?info,
                            "background globe frame failed validation; keeping placeholder"
                        );
                    }
                }
            }
            Some(LoadState::Failed(err)) => {
                record_failed_globe_frame(bg, &data.timeline, slot, &err, now_s);
            }
            _ => still_in_flight.push((slot, handle)),
        }
    }
    bg.in_flight = still_in_flight;
    for (slot, handle) in completed {
        data.images[slot] = handle;
    }
}

fn queue_due_globe_retries(bg: &mut BackgroundGlobeFrames, now_s: f64) {
    let mut waiting_retries = Vec::new();
    for (slot, age, retry) in std::mem::take(&mut bg.retries) {
        if retry.due(now_s) {
            bg.pending.push((slot, age));
        } else {
            waiting_retries.push((slot, age, retry));
        }
    }
    bg.retries = waiting_retries;
}

fn launch_pending_globe_frames(
    bg: &mut BackgroundGlobeFrames,
    data: &GlobeData,
    server: &AssetServer,
    target_age: f64,
) {
    let room = BACKGROUND_FRAME_CONCURRENCY.saturating_sub(bg.in_flight.len());
    if room == 0 || bg.pending.is_empty() {
        return;
    }
    bg.pending.sort_by(|a, b| {
        (a.1 - target_age)
            .abs()
            .total_cmp(&(b.1 - target_age).abs())
            .then_with(|| a.0.cmp(&b.0))
    });
    let take = room.min(bg.pending.len());
    let batch: Vec<_> = bg.pending.drain(..take).collect();
    for (slot, _) in batch {
        let h = server.load::<Image>(data.frame_paths[slot].clone());
        bg.in_flight.push((slot, h));
    }
}

/// Streams non-opening globe frame images in the background once the globe is ready, prioritizing
/// slots closest to the current [`crate::time::GlobeTime`] age.
fn stream_remaining_globe_frames(
    mut commands: Commands,
    mut bg: ResMut<BackgroundGlobeFrames>,
    mut data: ResMut<GlobeData>,
    server: Res<AssetServer>,
    images: Res<Assets<Image>>,
    time: Res<Time<Real>>,
    globe_time: Option<Res<crate::time::GlobeTime>>,
) {
    let now_s = time.elapsed_secs_f64();
    let target_age = globe_time.map_or(0.0, |t| t.years().myr());

    poll_in_flight_globe_frames(&mut bg, &mut data, &server, &images, now_s);
    queue_due_globe_retries(&mut bg, now_s);
    launch_pending_globe_frames(&mut bg, &data, &server, target_age);

    if bg.pending.is_empty() && bg.in_flight.is_empty() && bg.retries.is_empty() {
        info!(
            images = data.images.len(),
            "all background globe frames loaded"
        );
        commands.remove_resource::<BackgroundGlobeFrames>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(age_myr: f64, file: &str, source: SourceName, rot: Option<f64>) -> ManifestFrame {
        ManifestFrame {
            age_myr,
            file: file.into(),
            source,
            source_rotation_age_myr: rot,
        }
    }

    #[test]
    fn globe_load_errors_expose_the_underlying_domain_error() {
        use std::error::Error;
        let bad = GlobeDataError::Format {
            path: "frame.tfgrid".into(),
            error: FormatError::Truncated,
        };
        assert_eq!(
            bad.source().unwrap().downcast_ref::<FormatError>(),
            Some(&FormatError::Truncated)
        );
        assert!(
            GlobeDataError::Timeline(TimelineError::NoFrames)
                .source()
                .unwrap()
                .is::<TimelineError>()
        );
        assert!(
            GlobeDataError::Crust(CrustModelError::Rotations("invalid table"))
                .source()
                .unwrap()
                .is::<CrustModelError>()
        );
        assert!(GlobeDataError::Version { got: 0 }.source().is_none());
    }

    #[test]
    fn repeated_files_share_one_image_slot() {
        let frames = [
            frame(0.0, "frames/f0000.tfgrid", SourceName::Ice6g, None),
            frame(0.000076, "frames/f0000.tfgrid", SourceName::Ice6g, None),
            frame(0.03, "frames/f0001.tfgrid", SourceName::Paleodem, Some(0.0)),
            frame(
                540.0,
                "frames/f0002.tfgrid",
                SourceName::Paleodem,
                Some(540.0),
            ),
        ];
        let (metas, files) = frames_and_files(&frames).unwrap();
        assert_eq!(
            files,
            [
                "frames/f0000.tfgrid",
                "frames/f0001.tfgrid",
                "frames/f0002.tfgrid"
            ]
        );
        let slots: Vec<u32> = metas.iter().map(|m| m.image_slot).collect();
        assert_eq!(slots, [0, 0, 1, 2]);
        assert_eq!(
            metas[3].source,
            FrameSource::PaleoDem {
                source_rotation_age_myr: 540.0
            }
        );
    }

    #[test]
    fn paleodem_frames_need_a_source_rotation_age() {
        let frames = [frame(0.03, "f.tfgrid", SourceName::Paleodem, None)];
        assert!(matches!(
            frames_and_files(&frames),
            Err(GlobeDataError::MissingSourceRotationAge { frame: 0 })
        ));
    }

    #[test]
    fn manifest_source_names_parse() {
        let f: ManifestFrame = serde_json::from_str(
            r#"{"age_myr": 0.03, "file": "a.tfgrid", "source": "paleodem", "source_rotation_age_myr": 0.0}"#,
        )
        .unwrap();
        assert_eq!(f.source, SourceName::Paleodem);
        let f: ManifestFrame =
            serde_json::from_str(r#"{"age_myr": 0.0, "file": "a.tfgrid", "source": "ice6g"}"#)
                .unwrap();
        assert_eq!(f.source, SourceName::Ice6g);
    }

    fn grid(kind: GridKind, dtype: DType, channels: u8, n: u32) -> Grid {
        let faces = if kind == GridKind::Cube { 6 } else { 1 };
        let width = if kind == GridKind::Cube { n } else { 2 * n };
        let bytes = faces * (n * width) as usize * usize::from(channels) * 2;
        Grid {
            kind,
            dtype,
            channels,
            width,
            height: n,
            data: vec![0; bytes],
        }
    }

    #[test]
    fn grids_map_to_cube_images() {
        for (channels, format) in [
            (2, TextureFormat::Rg16Float),
            (4, TextureFormat::Rgba16Float),
        ] {
            let image = grid_to_image(grid(GridKind::Cube, DType::F16, channels, 8)).unwrap();
            let d = &image.texture_descriptor;
            assert_eq!(d.format, format);
            assert_eq!(d.dimension, TextureDimension::D2);
            assert_eq!(
                d.size,
                Extent3d {
                    width: 8,
                    height: 8,
                    depth_or_array_layers: 6
                }
            );
            assert_eq!(
                image.texture_view_descriptor.as_ref().unwrap().dimension,
                Some(TextureViewDimension::Cube)
            );
            assert_eq!(image.asset_usage, RenderAssetUsages::RENDER_WORLD);
            assert_eq!(
                image.data.as_ref().unwrap().len(),
                6 * 8 * 8 * usize::from(channels) * 2
            );
        }
    }

    #[test]
    fn unsupported_grids_are_rejected() {
        for g in [
            grid(GridKind::LatLon, DType::F16, 2, 4),
            grid(GridKind::Cube, DType::U16, 2, 4),
            grid(GridKind::Cube, DType::F16, 3, 4),
        ] {
            assert!(matches!(grid_to_image(g), Err(GlobeDataError::Grid(_))));
        }
    }

    fn tiny_timeline() -> Timeline {
        let ice = |age_myr| FrameMeta {
            age_myr,
            source: FrameSource::Ice6g,
            image_slot: 0,
        };
        let paleo = |age_myr, source_rotation_age_myr, image_slot| FrameMeta {
            age_myr,
            source: FrameSource::PaleoDem {
                source_rotation_age_myr,
            },
            image_slot,
        };
        Timeline::new(
            vec![
                ice(0.0),
                ice(0.000076),
                paleo(0.03, 0.0, 1),
                paleo(540.0, 540.0, 2),
            ],
            vec![(0.000076, 0.5)],
        )
        .unwrap()
    }

    #[test]
    fn load_progress_and_errors_name_the_asset_not_the_file() {
        use std::path::PathBuf;
        use std::sync::Arc;
        let not_found = Arc::new(AssetLoadError::AssetReaderError(
            AssetReaderError::NotFound(PathBuf::from(
                "/home/someone/game/assets/data/globe/manifest.json",
            )),
        ));
        let loaded = RecursiveDependencyLoadState::Loaded;
        assert!(matches!(
            load_progress(&LoadState::Loading, &RecursiveDependencyLoadState::Loading),
            LoadProgress::Waiting
        ));
        assert!(matches!(
            load_progress(&LoadState::Loaded, &loaded),
            LoadProgress::Loaded
        ));
        assert!(matches!(
            load_progress(&LoadState::Failed(not_found.clone()), &loaded),
            LoadProgress::ManifestFailed(_)
        ));
        assert!(matches!(
            load_progress(
                &LoadState::Loaded,
                &RecursiveDependencyLoadState::Failed(not_found.clone())
            ),
            LoadProgress::ImageFailed
        ));
        assert_eq!(
            describe_load_error("data/globe/manifest.json", &not_found),
            "data/globe/manifest.json: file not found"
        );
    }

    #[test]
    fn frame_images_must_match_source_and_cube_size() {
        let t = tiny_timeline();
        let info = |format, size| {
            Some(ImageInfo {
                format,
                size,
                layers: 6,
            })
        };
        let good = [
            info(TextureFormat::Rgba16Float, 8),
            info(TextureFormat::Rg16Float, 8),
            info(TextureFormat::Rg16Float, 8),
        ];
        assert!(check_frame_images(&t, 8, &good).is_ok());

        let mut swapped = good;
        swapped[0] = info(TextureFormat::Rg16Float, 8);
        assert!(matches!(
            check_frame_images(&t, 8, &swapped),
            Err(GlobeDataError::ImageFormat { frame: 0, .. })
        ));
        assert!(matches!(
            check_frame_images(&t, 16, &good),
            Err(GlobeDataError::CubeSize { .. })
        ));
        let mut missing = good;
        missing[2] = None;
        assert!(matches!(
            check_frame_images(&t, 8, &missing),
            Err(GlobeDataError::ImageMissing { slot: 2 })
        ));
    }

    #[test]
    fn critical_slots_prioritize_opening_age_and_partial_validation_skips_pending() {
        let t = tiny_timeline();
        let critical = critical_image_slots(&t);
        assert!(critical.contains(&0));
        assert!(critical.len() < 3 || critical.len() == 3);
        let partial = [
            Some(ImageInfo {
                format: TextureFormat::Rgba16Float,
                size: 8,
                layers: 6,
            }),
            None,
            None,
        ];
        assert!(check_frame_slots(&t, 8, &partial, Some(&[0])).is_ok());
        assert!(matches!(
            check_frame_slots(&t, 8, &partial, Some(&[0, 1])),
            Err(GlobeDataError::ImageMissing { slot: 1 })
        ));
    }

    #[test]
    fn background_frame_helpers_validate_retry_and_requeue() {
        use std::sync::Arc;
        let timeline = tiny_timeline();
        assert!(is_valid_globe_frame_image(
            &timeline,
            8,
            0,
            ImageInfo {
                format: TextureFormat::Rgba16Float,
                size: 8,
                layers: 6,
            }
        ));
        assert!(!is_valid_globe_frame_image(
            &timeline,
            8,
            0,
            ImageInfo {
                format: TextureFormat::Rg16Float,
                size: 8,
                layers: 6,
            }
        ));
        assert!(!is_valid_globe_frame_image(
            &timeline,
            8,
            0,
            ImageInfo {
                format: TextureFormat::Rgba16Float,
                size: 16,
                layers: 6,
            }
        ));
        assert!(!is_valid_globe_frame_image(
            &timeline,
            8,
            0,
            ImageInfo {
                format: TextureFormat::Rgba16Float,
                size: 8,
                layers: 1,
            }
        ));

        let mut bg = BackgroundGlobeFrames {
            pending: Vec::new(),
            in_flight: Vec::new(),
            retries: Vec::new(),
        };
        let fatal = AssetLoadError::AssetReaderError(AssetReaderError::NotFound("x".into()));
        record_failed_globe_frame(&mut bg, &timeline, 1, &fatal, 10.0);
        assert!(bg.retries.is_empty());

        let io = AssetLoadError::AssetReaderError(AssetReaderError::Io(Arc::new(
            std::io::Error::other("transient"),
        )));
        record_failed_globe_frame(&mut bg, &timeline, 1, &io, 10.0);
        assert_eq!(bg.retries.len(), 1);
        let due_at = bg.retries[0].2.retry_at_s.unwrap();
        queue_due_globe_retries(&mut bg, due_at - 0.1);
        assert!(bg.pending.is_empty() && bg.retries.len() == 1);
        queue_due_globe_retries(&mut bg, due_at + 0.1);
        assert_eq!(bg.pending, vec![(1, 0.03)]);
        assert!(bg.retries.is_empty());
    }
}
