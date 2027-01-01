//! Textures generated in code (M5 plan D7, owner ruling O16): the generator and the natural
//! surfaces' texels are in [`timefly_texgen`] (re-exported here); this module packs them into
//! GPU texture arrays. The settlement kit's surfaces are in [`crate::settlement::textures`].
//!
//! - **The generator.** Value noise on a lattice that wraps ([`periodic_noise`], [`fbm`]),
//!   cellular noise that wraps ([`worley`]), integer hashes, normals from a height field, mip
//!   chains and texture arrays. A texture is a pure function of its surface (no clock, no thread),
//!   so every run makes the same bytes, and every pattern is periodic over the texture, so it
//!   tiles seamlessly.
//! - **Natural surfaces** ([`Natural`]): soil, sand, rock faces, gravel, grass and moss for the
//!   terrain; rock for the boulders; bark and leaf detail for the plants. Each is a detail layer
//!   and a normal-and-roughness layer of [`TEXTURE_PX`]², with mips, in one `Rgba8Unorm` array
//!   ([`natural_texture_array`]): layer `2 × i` is surface `i`'s detail, `2 × i + 1` its normals.
//! - **Detail, not colour.** The palettes stay the colour source (biome and era): a detail
//!   texel's red, green and blue hold the factor (halved, so 0.5 is 1) that multiplies the
//!   palette colour, with a mean of 1 over the texture, so the palette entry tints it and each
//!   biome and era keeps its look; its alpha is the height. [`Natural::palette`] is the colour
//!   each surface was drawn for, the factor times which is the surface's look in tests and docs.
//! - **Shared.** The array is one image at a fixed handle ([`NATURAL_TEXTURES`]), with its
//!   sampling functions in `natural.wesl` (`package::natural`, [`NATURAL_SHADER`]); the terrain,
//!   scatter and plant plugins each add both ([`add_natural_textures`]), the first one building
//!   the array.
//! - **Budget.** Every generated texture, the kit's included, fits [`GENERATED_TEXTURE_BUDGET_BYTES`]
//!   (25 MB) with mips.

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
pub use timefly_texgen::*;

mod painting;

/// One layer's texels, a level of mips after the other ([`mip_chain`]).
type Mips = Vec<Vec<[u8; 4]>>;

/// A texture array of `layers` (each a [`mip_chain`]), repeating, filtered trilinearly.
pub fn texture_array(layers: &[Mips], format: TextureFormat) -> Image {
    // Layer-major: each layer's mips in order, then the next layer's.
    let bytes: Vec<u8> = layers
        .iter()
        .flatten()
        .flatten()
        .flatten()
        .copied()
        .collect();
    let mut image = blank_array(layers.len(), format);
    image.data = Some(bytes);
    image
}

/// [`texture_array`] of `layers` layers before anything is on them ([`painting`]).
fn blank_array(layers: usize, format: TextureFormat) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: TEXTURE_PX,
            height: TEXTURE_PX,
            depth_or_array_layers: layers as u32,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = mip_levels();
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 4,
        ..Default::default()
    });
    image
}

/// A [`PaintTexture`]'s two images: the shades that multiply a paint, halved, and the relief.
#[derive(Clone)]
pub struct PaintImages {
    pub shade: Handle<Image>,
    pub relief: Handle<Image>,
}

impl PaintImages {
    pub fn new(texture: &PaintTexture, images: &mut Assets<Image>) -> Self {
        let mut add = |levels| images.add(texture_array(&[levels], TextureFormat::Rgba8Unorm));
        Self {
            shade: add(mip_chain(&texture.shade, linear_mip)),
            relief: add(mip_chain(&texture.normal_rough, normal_mip)),
        }
    }
}

/// The natural surfaces' array (`Rgba8Unorm`): for each surface in [`Natural::ALL`] order its
/// detail layer then its normal-and-roughness layer, each with every mip. The terrain, the
/// boulders and the plants share it.
pub fn natural_texture_array() -> Image {
    let layers: Vec<Mips> = Natural::ALL
        .into_iter()
        .flat_map(natural_surface_layers)
        .collect();
    texture_array(&layers, TextureFormat::Rgba8Unorm)
}

/// `surface`'s two layers: its detail, and its normals and roughness.
fn natural_surface_layers(surface: Natural) -> [Mips; 2] {
    let texture = natural_texture(surface);
    [
        mip_chain(&texture.detail, linear_mip),
        mip_chain(&texture.normal_rough, normal_mip),
    ]
}

/// Whether the shared arrays start blank ([`painting`]).
const PAINTED_LATER: bool = cfg!(target_arch = "wasm32");

/// The natural surfaces' array ([`natural_texture_array`]), shared by every material that binds it.
pub const NATURAL_TEXTURES: Handle<Image> = uuid_handle!("4f0c6a52-2d1e-4b7a-9a43-6c1e8d2b5a71");

/// `natural.wesl`: the natural detail's sampling, imported as `package::natural`.
pub const NATURAL_SHADER: Handle<Shader> = uuid_handle!("4f0c6a52-2d1e-4b7a-9a43-6c1e8d2b5a72");

/// Shared kit colour texture array (`Rgba8UnormSrgb`), reused by settlements and landmarks.
pub const KIT_COLOUR_TEXTURES: Handle<Image> = uuid_handle!("8c4d2e91-7b3a-4f10-9e65-2a7c1d8b4e31");
/// Shared kit normal-and-roughness texture array (`Rgba8Unorm`), reused by settlements and landmarks.
pub const KIT_NORMAL_TEXTURES: Handle<Image> = uuid_handle!("8c4d2e91-7b3a-4f10-9e65-2a7c1d8b4e32");

/// The kit textures' two arrays: colour (`Rgba8UnormSrgb`) and normal-and-roughness
/// (`Rgba8Unorm`), one layer per surface in `timefly_settlement::textures::Surface::ALL` order.
pub fn kit_texture_arrays() -> (Image, Image) {
    let [colour, normal] = timefly_settlement::textures::kit_texture_layers();
    (
        texture_array(&colour, TextureFormat::Rgba8UnormSrgb),
        texture_array(&normal, TextureFormat::Rgba8Unorm),
    )
}

/// Inserts the shared kit texture arrays once (if missing) and returns both handles.
pub fn ensure_kit_textures(images: &mut Assets<Image>) -> (Handle<Image>, Handle<Image>) {
    if !images.contains(KIT_COLOUR_TEXTURES.id()) || !images.contains(KIT_NORMAL_TEXTURES.id()) {
        let (colour, normal) = kit_texture_arrays();
        let _ = images.insert(KIT_COLOUR_TEXTURES.id(), colour);
        let _ = images.insert(KIT_NORMAL_TEXTURES.id(), normal);
    }
    (KIT_COLOUR_TEXTURES, KIT_NORMAL_TEXTURES)
}

/// Ensures the shared kit texture arrays are registered on `app`. Idempotent.
pub fn add_kit_textures(app: &mut App) {
    add_kit_textures_mode(app, PAINTED_LATER);
}

fn add_kit_textures_mode(app: &mut App, painted_later: bool) {
    use timefly_settlement::textures::Surface;
    let missing = |images: &Assets<Image>| !images.contains(KIT_COLOUR_TEXTURES.id());
    if painted_later
        && app
            .world()
            .get_resource::<Assets<Image>>()
            .is_some_and(missing)
        && painting::paint_later(app, Surface::ALL.map(painting::Blank::Kit))
    {
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        for (handle, format) in [
            (KIT_COLOUR_TEXTURES, TextureFormat::Rgba8UnormSrgb),
            (KIT_NORMAL_TEXTURES, TextureFormat::Rgba8Unorm),
        ] {
            let blank = blank_array(Surface::ALL.len(), format);
            let _ = images.insert(handle.id(), blank);
        }
        return;
    }
    if let Some(mut images) = app.world_mut().get_resource_mut::<Assets<Image>>() {
        let _ = ensure_kit_textures(&mut images);
    }
}

/// Adds `natural.wesl` and, once, the natural surfaces' array at [`NATURAL_TEXTURES`].
/// Idempotent: the terrain, scatter and plant plugins each call it, so their order does not
/// matter and the array is built once.
pub fn add_natural_textures(app: &mut App) {
    let shader = Shader::from_wesl(
        include_str!("../../timefly/assets/shaders/natural.wesl"),
        "embedded://timefly/natural.wesl",
    );
    if let Some(mut shaders) = app.world_mut().get_resource_mut::<Assets<Shader>>() {
        let _ = shaders.insert(NATURAL_SHADER.id(), shader);
    }
    let images = app.world().get_resource::<Assets<Image>>();
    if images.is_none_or(|images| images.contains(NATURAL_TEXTURES.id())) {
        return;
    }
    if PAINTED_LATER && painting::paint_later(app, Natural::ALL.map(painting::Blank::Natural)) {
        let blank = blank_array(2 * Natural::ALL.len(), TextureFormat::Rgba8Unorm);
        let _ = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .insert(NATURAL_TEXTURES.id(), blank);
        return;
    }
    let started = bevy::platform::time::Instant::now();
    let array = natural_texture_array();
    let bytes = array.data.as_ref().map_or(0, Vec::len);
    app.world_mut()
        .resource_mut::<Assets<Image>>()
        .insert(NATURAL_TEXTURES.id(), array)
        .expect("the natural textures have a fixed asset ID");
    info!(
        ms = started.elapsed().as_secs_f64() * 1000.0,
        bytes, "natural textures generated"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_textures_are_byte_identical_across_runs() {
        for s in Natural::ALL {
            assert_eq!(natural_texture(s), natural_texture(s), "{s:?}");
        }
        assert_eq!(natural_texture_array().data, natural_texture_array().data);
    }

    /// The shaders' layer constants are these layers.
    #[test]
    fn the_shaders_name_the_layers() {
        for (file, source, surfaces) in [
            (
                "ground.wesl",
                include_str!("../../timefly/assets/shaders/ground.wesl"),
                &[
                    Natural::Soil,
                    Natural::Sand,
                    Natural::RockFace,
                    Natural::Gravel,
                    Natural::Grass,
                    Natural::Moss,
                ][..],
            ),
            (
                "scatter.wesl",
                include_str!("../../timefly/assets/shaders/scatter.wesl"),
                &[Natural::BoulderRock][..],
            ),
            (
                "plants.wesl",
                include_str!("../../timefly/assets/shaders/plants.wesl"),
                &[Natural::Moss, Natural::Bark, Natural::Leaf][..],
            ),
        ] {
            for s in surfaces {
                let line = format!("const {}: u32 = {}u;", s.shader_name(), s.detail_layer());
                assert!(source.contains(&line), "{file}: {line}");
            }
        }
    }

    #[test]
    fn add_kit_textures_covers_native_and_painted_later_modes() {
        // Without Assets<Image>, no panic.
        let mut bare = App::new();
        add_kit_textures(&mut bare);

        // Native mode populates both arrays idempotently.
        let mut native = App::new();
        native.init_resource::<Assets<Image>>();
        add_kit_textures(&mut native);
        assert!(
            native
                .world()
                .resource::<Assets<Image>>()
                .get(KIT_COLOUR_TEXTURES.id())
                .is_some_and(|i| i.data.is_some())
        );
        assert!(
            native
                .world()
                .resource::<Assets<Image>>()
                .contains(KIT_NORMAL_TEXTURES.id())
        );
        add_kit_textures(&mut native);

        // painted_later without RenderApp falls back to eager kit textures.
        let mut fallback = App::new();
        fallback.init_resource::<Assets<Image>>();
        add_kit_textures_mode(&mut fallback, true);
        assert!(
            fallback
                .world()
                .resource::<Assets<Image>>()
                .get(KIT_COLOUR_TEXTURES.id())
                .is_some_and(|i| i.data.is_some())
        );

        // painted_later with RenderApp inserts blank arrays idempotently.
        let mut web = App::new();
        web.init_resource::<Assets<Image>>();
        web.insert_sub_app(bevy::render::RenderApp, bevy::app::SubApp::new());
        add_kit_textures_mode(&mut web, true);
        let blank = web
            .world()
            .resource::<Assets<Image>>()
            .get(KIT_COLOUR_TEXTURES.id())
            .unwrap();
        assert!(blank.data.is_none());
        assert_eq!(
            blank.texture_descriptor.size.depth_or_array_layers,
            timefly_settlement::textures::Surface::ALL.len() as u32
        );
        add_kit_textures_mode(&mut web, true);
    }
}
