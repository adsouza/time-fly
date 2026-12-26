//! The era's rivers and lakes on the globe (Plan B step 4): once the continental water pass of
//! the stop nearest the globe's time is in the [`HydroCache`] (the regions' cache, which the
//! globe's settled era prefetches), its [`GlobeWater`] is packed in
//! the background ([`StopBuild`]) and uploaded to the plate, recent and
//! ocean-shell (for its gap land) materials; the water draws at full strength at its stop and
//! fades out halfway, in slider position, to the neighbouring stop, where the geography it was
//! routed on no longer holds.

use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};
use timefly_core::deep_time::{StopCatalog, YearsBp, years_to_slider};
use timefly_core::hydrology::EraHydrology;
use timefly_core::hydrology::globe_water::{GlobeWater, NO_LAKE_M};
use timefly_core::work::Checkpoint;

use super::GlobeScene;
use super::build::StopBuild;
use super::material::{GlobeParamsMaterial, OceanMaterial, PlateMaterial, RecentGlobeMaterial};
use crate::hydro::{HydroCache, HydroStatus};
use crate::time::{GlobeTime, nearest_stop};

/// The width (texels) of the rivers' data textures, read by index in `globe.wesl`.
pub const DATA_TEXTURE_WIDTH: u32 = 1024;

/// The water's GPU images and the stop they hold.
#[derive(Debug, Default)]
pub struct WaterImages {
    pub lakes: Handle<Image>,
    pub river_index: Handle<Image>,
    pub river_points: Handle<Image>,
    /// The stop whose water the images hold.
    pub stop: Option<YearsBp>,
    pub bucket_n: u32,
    /// Where the rivers' run caps start in the points image ([`GlobeWater::run_base`]).
    pub run_base: u32,
    /// The build in flight.
    build: Option<StopBuild<BuiltWater>>,
}

/// A stop's water, ready to upload.
struct BuiltWater {
    lakes: Image,
    river_index: Image,
    river_points: Image,
    bucket_n: u32,
    run_base: u32,
}

/// Lattice nodes converted between two checkpoints of a build.
const CHECK_TEXELS: usize = 1 << 15;

/// The lake levels (`[face][row][col]` on an `n`-per-face cube) as an `Rg16Float` cube map: the
/// level in red (gathered), and in green 1 on a lake's footprint and 0 off it, which linear
/// sampling turns into how far into the footprint a point lies (the shore's ramp).
pub fn lake_image(levels: &[f32], n: u32) -> Image {
    lake_cube(lake_texels(levels).collect(), n)
}

/// [`lake_image`]'s texels.
fn lake_texels(levels: &[f32]) -> impl Iterator<Item = u8> + '_ {
    levels.iter().flat_map(|&l| {
        let on = if l > NO_LAKE_M { 1.0 } else { 0.0 };
        let [a, b] = half::f16::from_f32(l).to_le_bytes();
        let [c, d] = half::f16::from_f32(on).to_le_bytes();
        [a, b, c, d]
    })
}

/// [`lake_image`] from its texels.
fn lake_cube(data: Vec<u8>, n: u32) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: n,
            height: n,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rg16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image.sampler = ImageSampler::linear();
    image
}

/// A data texture [`DATA_TEXTURE_WIDTH`] wide holding `texels` (of `bytes_per_texel` bytes each)
/// in reading order, the last row padded with zeros.
fn data_image(
    mut data: Vec<u8>,
    texels: usize,
    bytes_per_texel: usize,
    format: TextureFormat,
) -> Image {
    let width = DATA_TEXTURE_WIDTH as usize;
    let rows = texels.div_ceil(width).max(1);
    data.resize(rows * width * bytes_per_texel, 0);
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: rows as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}

/// The rivers' bucket lists ([`GlobeWater::index`]) as an `R32Uint` data texture.
pub fn index_image(words: &[u32]) -> Image {
    let data = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    data_image(data, words.len(), 4, TextureFormat::R32Uint)
}

/// The rivers' points ([`GlobeWater::points`]) as an `Rgba32Float` data texture.
pub fn points_image(points: &[[f32; 4]]) -> Image {
    let data = points
        .iter()
        .flat_map(|p| p.iter().flat_map(|c| c.to_le_bytes()))
        .collect();
    data_image(data, points.len(), 16, TextureFormat::Rgba32Float)
}

/// Placeholder images until a stop's water arrives (the water draws at strength 0 meanwhile),
/// each added by `add`.
pub fn placeholder_images(mut add: impl FnMut(Image) -> Handle<Image>) -> WaterImages {
    WaterImages {
        lakes: add(lake_image(&[NO_LAKE_M; 6], 1)),
        river_index: add(index_image(&[0])),
        river_points: add(points_image(&[[0.0; 4]])),
        stop: None,
        bucket_n: 0,
        run_base: 0,
        build: None,
    }
}

/// How strongly the water of `stop` draws at `age`: fully out to a quarter of the way, in
/// slider position, to the neighbouring stop on `age`'s side, then fading to nothing halfway,
/// where the nearest stop changes.
pub fn water_strength(age: YearsBp, stop: YearsBp) -> f32 {
    let catalog = StopCatalog::shipped();
    let s = years_to_slider(stop);
    let at = years_to_slider(age);
    let older = age.0 > stop.0;
    let neighbour = if older {
        catalog.next(stop)
    } else {
        catalog.prev(stop)
    };
    let mut gap = (years_to_slider(neighbour) - s).abs();
    if gap <= 0.0 {
        // The end of the catalog: the other side's gap.
        let other = if older {
            catalog.prev(stop)
        } else {
            catalog.next(stop)
        };
        gap = (years_to_slider(other) - s).abs();
    }
    if gap <= 0.0 {
        return 1.0;
    }
    let off = (at - s).abs() / gap;
    let t = ((off - 0.25) / 0.25).clamp(0.0, 1.0);
    (1.0 - t * t * (3.0 - 2.0 * t)) as f32
}

/// Builds the nearest stop's water once its pass is cached, uploads it when ready, and keeps the materials' water
/// parameters in step with the time (writing only a material whose value differs; the view for
/// the age rebuilds their parameters).
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn sync_water(
    time: Res<GlobeTime>,
    features: Res<super::GlobeFeatures>,
    cache: Option<Res<HydroCache>>,
    mut scene: ResMut<GlobeScene>,
    mut images: ResMut<Assets<Image>>,
    mut plates_m: ResMut<Assets<PlateMaterial>>,
    mut recents_m: ResMut<Assets<RecentGlobeMaterial>>,
    mut oceans_m: ResMut<Assets<OceanMaterial>>,
) {
    let age = time.years();
    let stop = nearest_stop(age);
    take_built_water(&mut scene.water, &mut images);
    // A build for another stop is dropped (which cancels it).
    if scene.water.build.as_ref().is_some_and(|b| b.stop() != stop) {
        scene.water.build = None;
    }
    if scene.water.stop != Some(stop)
        && scene.water.build.is_none()
        && let Some(cache) = cache
        && let HydroStatus::Ready(hydro) = cache.status(stop)
    {
        scene.water.build = Some(StopBuild::start(stop, |slice| {
            build_water(hydro, stop, slice)
        }));
    }
    let strength = shown_strength(scene.water.stop, stop, features.water, age);
    let water = (strength, scene.water.bucket_n, scene.water.run_base);
    set_water(&mut plates_m, &scene.plate, water);
    set_water(&mut recents_m, &scene.recent, water);
    set_water(&mut oceans_m, &scene.ocean, water);
}

/// Packs a stop's lakes and rivers and lays out their images.
async fn build_water(
    hydro: Arc<EraHydrology>,
    stop: YearsBp,
    mut checkpoint: impl Checkpoint,
) -> BuiltWater {
    let water = GlobeWater::build_sliced(&hydro, Some(stop.year()), &mut checkpoint).await;
    let mut lakes = Vec::with_capacity(water.lake_levels.len() * 4);
    for levels in water.lake_levels.chunks(CHECK_TEXELS) {
        checkpoint.checkpoint().await;
        lakes.extend(lake_texels(levels));
    }
    checkpoint.checkpoint().await;
    let river_index = index_image(&water.index);
    checkpoint.checkpoint().await;
    let river_points = points_image(&water.point_texels());
    info!(
        stop_years = stop.0,
        points = water.points.len(),
        runs = water.runs.len(),
        bytes = water.bytes(),
        "globe draws the era's rivers and lakes"
    );
    BuiltWater {
        lakes: lake_cube(lakes, water.lake_n),
        river_index,
        river_points,
        bucket_n: water.bucket_n,
        run_base: water.run_base(),
    }
}

/// Writes a finished build into the globe's water images.
fn take_built_water(water: &mut WaterImages, images: &mut Assets<Image>) {
    let Some(build) = &mut water.build else {
        return;
    };
    let stop = build.stop();
    let Some(built) = build.poll() else {
        return;
    };
    water.build = None;
    let slots = [
        (&water.lakes, built.lakes),
        (&water.river_index, built.river_index),
        (&water.river_points, built.river_points),
    ];
    for (handle, image) in slots {
        if let Some(mut slot) = images.get_mut(handle) {
            *slot = image;
        }
    }
    water.stop = Some(stop);
    water.bucket_n = built.bucket_n;
    water.run_base = built.run_base;
}

/// How strongly the globe draws water: only the uploaded stop's, while water is on.
fn shown_strength(uploaded: Option<YearsBp>, stop: YearsBp, on: bool, age: YearsBp) -> f32 {
    match uploaded {
        Some(s) if s == stop && on => water_strength(age, stop),
        _ => 0.0,
    }
}

/// Sets a material's water parameters, writing it only when they differ (a write re-uploads
/// the material).
fn set_water<M: GlobeParamsMaterial>(
    materials: &mut Assets<M>,
    handle: &Handle<M>,
    (strength, bucket_n, run_base): (f32, u32, u32),
) {
    if let Some(m) = materials.get(handle)
        && m.params().water
            != super::material::with_water(*m.params(), strength, bucket_n, run_base).water
        && let Some(mut m) = materials.get_mut(handle)
    {
        let params = m.params_mut();
        *params = super::material::with_water(*params, strength, bucket_n, run_base);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_draws_fully_at_its_stop_and_fades_out_by_the_midpoint() {
        let catalog = StopCatalog::shipped();
        for stop in catalog.stops().iter().map(|s| s.age) {
            assert_eq!(water_strength(stop, stop), 1.0, "{stop:?}");
            let older = catalog.next(stop);
            if older != stop {
                // Halfway in slider position to the older stop: nothing.
                let mid = slider_midpoint(stop, older);
                assert!(water_strength(mid, stop) < 1e-3, "{stop:?} → {older:?}");
            }
        }
    }

    #[test]
    fn only_the_uploaded_stop_draws_water_while_water_is_on() {
        let stop = YearsBp(0.0);
        assert_eq!(shown_strength(Some(stop), stop, true, stop), 1.0);
        assert_eq!(shown_strength(Some(stop), stop, false, stop), 0.0);
        assert_eq!(shown_strength(None, stop, true, stop), 0.0);
        assert_eq!(
            shown_strength(Some(YearsBp(21_000.0)), stop, true, stop),
            0.0
        );
    }

    fn slider_midpoint(a: YearsBp, b: YearsBp) -> YearsBp {
        let target = 0.5 * (years_to_slider(a) + years_to_slider(b));
        // Bisect the monotonic slider mapping.
        let (mut lo, mut hi) = (a.0.min(b.0), a.0.max(b.0));
        for _ in 0..200 {
            let m = 0.5 * (lo + hi);
            if years_to_slider(YearsBp(m)) < target {
                lo = m;
            } else {
                hi = m;
            }
        }
        YearsBp(0.5 * (lo + hi))
    }

    #[test]
    fn data_images_hold_their_texels_in_reading_order() {
        let words: Vec<u32> = (0..2500).collect();
        let image = index_image(&words);
        assert_eq!(image.width(), DATA_TEXTURE_WIDTH);
        assert_eq!(image.height(), 3);
        let bytes = image.data.as_ref().expect("cpu data");
        let at = |i: usize| u32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
        assert_eq!(at(1500), 1500);
        assert_eq!(at(2600), 0);
        let lakes = lake_image(&[NO_LAKE_M, 12.5, 0.0, 0.0, 0.0, 0.0], 1);
        assert_eq!(lakes.texture_descriptor.size.depth_or_array_layers, 6);
        assert_eq!(lakes.texture_descriptor.format, TextureFormat::Rg16Float);
        // Texel 1: level 12.5 on the footprint; texel 0 off it.
        let texels = lakes.data.as_ref().expect("cpu data");
        let f16_at = |i: usize| half::f16::from_le_bytes([texels[2 * i], texels[2 * i + 1]]);
        assert_eq!(f32::from(f16_at(2)), 12.5);
        assert_eq!(f32::from(f16_at(3)), 1.0);
        assert_eq!(f32::from(f16_at(1)), 0.0);
    }
}
