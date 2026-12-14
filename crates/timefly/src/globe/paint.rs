//! The handoff paint (Plan B step 5): near the dive the globe blends its painterly palette
//! toward the colours the era's regions paint, so the land just above the cloud reads as the
//! land below it. Once the water pass of the stop nearest the globe's time is cached with its
//! inputs, a background task classifies every texel of a cube map by the regions' own biome
//! rule ([`GlobeBiomes`]) and turns each biome into the mean colour a region's paint gives it
//! from afar ([`far_colour`]); the plate, recent and ocean-shell (gap land) materials blend
//! toward it by [`paint_strength`]: full from [`PAINT_FULL_KM`] of camera altitude down, none
//! from [`PAINT_NONE_KM`] up, and, like the water, only near its stop.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};
use bevy::tasks::{AsyncComputeTaskPool, Task};
use timefly_core::deep_time::YearsBp;
use timefly_core::hydrology::globe_paint::{GlobeBiomes, NO_BIOME};
use timefly_core::region::biome::{BiomeClass, VegetationEra, palette};

use super::material::{OceanMaterial, PlateMaterial, RecentGlobeMaterial};
use super::water::water_strength;
use super::{EARTH_RADIUS_KM, GlobeCamera, GlobeScene};
use crate::hydro::HydroCache;
use crate::terrain::material::canopy_cover;
use crate::time::{GlobeTime, nearest_stop};

/// Texels per face side of the paint cube: about 39 km natively, finer than the 1° climate
/// grids and the zonal rule, coarser than the 5′ overview's Köppen codes (whose edges a region
/// warps anyway). The web builds it on the main thread, so it takes a quarter of the texels.
pub const PAINT_N: u32 = if cfg!(target_arch = "wasm32") {
    128
} else {
    256
};
/// The camera altitude (km) at and below which the paint is whole: about where the chase eye
/// sits with the fly at the cloud top.
pub const PAINT_FULL_KM: f64 = 900.0;
/// The camera altitude (km) at and above which the globe keeps its own painterly palette.
pub const PAINT_NONE_KM: f64 = 2_500.0;
/// The share of the ground a region's canopy patches cover at a biome's canopy cover: its
/// paint lays canopy where a soft patch noise (mean 0.5) falls under the cover, at most 0.9.
fn canopy_share(cover: f32) -> f32 {
    let t = ((cover - 0.25) / 0.5).clamp(0.0, 1.0);
    0.9 * t * t * (3.0 - 2.0 * t)
}

/// The linear colour a region's paint shows for `biome` in `era` from afar: its ground under
/// the canopy's share of patches (`terrain.wesl` `paint`, without the slopes' rock, the land
/// use, the snow or the brush, which average out or are drawn by the globe itself).
pub fn far_colour(era: VegetationEra, biome: BiomeClass) -> [f32; 3] {
    let p = palette(era, biome);
    let share = canopy_share(canopy_cover(biome));
    [0, 1, 2].map(|i| p.ground[i] + (p.canopy[i] - p.ground[i]) * share)
}

/// The paint's GPU image and the stop it holds.
#[derive(Debug, Default)]
pub struct PaintImages {
    pub cube: Handle<Image>,
    /// The stop whose biomes the cube holds.
    pub stop: Option<YearsBp>,
    /// The build in flight and its stop.
    task: Option<(YearsBp, Task<Option<Vec<u8>>>)>,
}

impl PaintImages {
    /// A placeholder cube (no paint) until a stop's biomes arrive.
    pub fn placeholder(add: impl FnOnce(Image) -> Handle<Image>) -> PaintImages {
        PaintImages {
            cube: add(paint_image(&[0; 4 * 6], 1)),
            stop: None,
            task: None,
        }
    }
}

/// `Rgba8UnormSrgb` bytes of the biomes' far colours, `[face][row][col]`: alpha 255 on land and
/// 0 at sea, where the colour is the mean of the land texels beside it (or a neutral grey), so
/// a filtered read along a coast blends no foreign colour into the land's.
pub fn paint_texels(biomes: &GlobeBiomes) -> Vec<u8> {
    let n = biomes.n as usize;
    let colours: Vec<Option<[f32; 3]>> = biomes
        .biomes
        .iter()
        .map(|&b| {
            (b != NO_BIOME)
                .then(|| BiomeClass::from_u8(b))
                .flatten()
                .map(|b| far_colour(biomes.era, b))
        })
        .collect();
    let mut out = Vec::with_capacity(colours.len() * 4);
    for (i, c) in colours.iter().enumerate() {
        let (alpha, rgb) = match c {
            Some(c) => (255, *c),
            None => {
                let (face, rest) = (i / (n * n), i % (n * n));
                let (row, col) = (rest / n, rest % n);
                let mut sum = [0.0f32; 3];
                let mut count = 0.0f32;
                for dr in -1i64..=1 {
                    for dc in -1i64..=1 {
                        let (r, c) = (row as i64 + dr, col as i64 + dc);
                        if r < 0 || c < 0 || r >= n as i64 || c >= n as i64 {
                            continue;
                        }
                        if let Some(rgb) = colours[face * n * n + r as usize * n + c as usize] {
                            (0..3).for_each(|k| sum[k] += rgb[k]);
                            count += 1.0;
                        }
                    }
                }
                let rgb = if count > 0.0 {
                    sum.map(|v| v / count)
                } else {
                    [0.2; 3]
                };
                (0, rgb)
            }
        };
        let [r, g, b, _] = Srgba::from(LinearRgba::rgb(rgb[0], rgb[1], rgb[2])).to_u8_array();
        out.extend_from_slice(&[r, g, b, alpha]);
    }
    out
}

/// The paint cube (`Rgba8UnormSrgb`, filtered) from [`paint_texels`]' bytes on an `n`-per-face
/// cube.
pub fn paint_image(texels: &[u8], n: u32) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: n,
            height: n,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        texels.to_vec(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image.sampler = ImageSampler::linear();
    image
}

/// How strongly the paint of `stop` draws at `age` with the camera `altitude_km` up: whole at
/// and below [`PAINT_FULL_KM`], none from [`PAINT_NONE_KM`], smooth in between; times the
/// water's fade between stops ([`water_strength`]), since both belong to the stop.
pub fn paint_strength(age: YearsBp, stop: YearsBp, altitude_km: f64) -> f32 {
    let t = ((PAINT_NONE_KM - altitude_km) / (PAINT_NONE_KM - PAINT_FULL_KM)).clamp(0.0, 1.0);
    (t * t * (3.0 - 2.0 * t)) as f32 * water_strength(age, stop)
}

/// Builds the nearest stop's paint once its water pass is cached with its inputs (on the async
/// compute pool), uploads it when ready, and keeps the materials' paint strength in step with
/// the time and the camera's altitude.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn sync_paint(
    time: Res<GlobeTime>,
    cache: Option<Res<HydroCache>>,
    cameras: Query<(&Camera, &GlobalTransform), With<GlobeCamera>>,
    mut scene: ResMut<GlobeScene>,
    mut images: ResMut<Assets<Image>>,
    mut plates_m: ResMut<Assets<PlateMaterial>>,
    mut recents_m: ResMut<Assets<RecentGlobeMaterial>>,
    mut oceans_m: ResMut<Assets<OceanMaterial>>,
) {
    let age = time.years();
    let stop = nearest_stop(age);
    // A finished build is uploaded; a build for another stop is dropped (which cancels it).
    if let Some((built, task)) = &mut scene.paint.task
        && let Some(result) = bevy::tasks::futures::check_ready(task)
    {
        let built = *built;
        scene.paint.task = None;
        if let Some(texels) = result
            && let Some(mut slot) = images.get_mut(&scene.paint.cube)
        {
            *slot = paint_image(&texels, PAINT_N);
            scene.paint.stop = Some(built);
            info!(
                stop_years = built.0,
                "globe paints the era's biomes near the dive"
            );
        }
    }
    if scene.paint.task.as_ref().is_some_and(|(s, _)| *s != stop) {
        scene.paint.task = None;
    }
    if scene.paint.stop != Some(stop)
        && scene.paint.task.is_none()
        && let Some((hydro, inputs)) = cache.as_deref().and_then(|c| c.with_inputs(stop))
    {
        let task = AsyncComputeTaskPool::get().spawn(async move {
            let biomes = inputs.globe_biomes(&hydro, PAINT_N)?;
            Some(paint_texels(&biomes))
        });
        scene.paint.task = Some((stop, task));
    }

    let altitude_km = cameras
        .iter()
        .find(|(camera, _)| camera.is_active)
        .map_or(f64::INFINITY, |(_, t)| {
            t.translation().as_dvec3().length() - EARTH_RADIUS_KM
        });
    let strength = match scene.paint.stop {
        Some(s) if s == stop => paint_strength(age, stop, altitude_km),
        _ => 0.0,
    };
    let want = |p: super::material::GlobeParams| p.with_paint(strength);
    if let Some(m) = plates_m.get(&scene.plate)
        && want(m.params) != m.params
        && let Some(mut m) = plates_m.get_mut(&scene.plate)
    {
        m.params = want(m.params);
    }
    if let Some(m) = recents_m.get(&scene.recent)
        && want(m.params) != m.params
        && let Some(mut m) = recents_m.get_mut(&scene.recent)
    {
        m.params = want(m.params);
    }
    if let Some(m) = oceans_m.get(&scene.ocean)
        && want(m.params) != m.params
        && let Some(mut m) = oceans_m.get_mut(&scene.ocean)
    {
        m.params = want(m.params);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn far_colours_lie_between_the_ground_and_the_canopy() {
        for biome in BiomeClass::ALL {
            let p = palette(VegetationEra::Modern, biome);
            let c = far_colour(VegetationEra::Modern, biome);
            for i in 0..3 {
                let (lo, hi) = (p.ground[i].min(p.canopy[i]), p.ground[i].max(p.canopy[i]));
                assert!(c[i] >= lo - 1e-6 && c[i] <= hi + 1e-6, "{biome:?}");
            }
        }
        // A closed forest reads as its canopy, a desert as its ground.
        let forest = palette(VegetationEra::Modern, BiomeClass::TropicalRainforest);
        let c = far_colour(VegetationEra::Modern, BiomeClass::TropicalRainforest);
        let to_canopy = (0..3).map(|i| (c[i] - forest.canopy[i]).abs()).sum::<f32>();
        let to_ground = (0..3).map(|i| (c[i] - forest.ground[i]).abs()).sum::<f32>();
        assert!(to_canopy < to_ground);
        let desert = palette(VegetationEra::Modern, BiomeClass::HotDesert);
        let c = far_colour(VegetationEra::Modern, BiomeClass::HotDesert);
        assert!((0..3).all(|i| (c[i] - desert.ground[i]).abs() < 1e-6));
    }

    #[test]
    fn sea_texels_carry_their_coast_colour_unweighted() {
        // One face of 2 × 2 texels: three of tundra, one sea; the other faces all sea.
        let n = 2;
        let mut b = vec![NO_BIOME; 6 * 4];
        b[..3].fill(BiomeClass::Tundra as u8);
        let biomes = GlobeBiomes {
            n,
            era: VegetationEra::Modern,
            biomes: b,
        };
        let t = paint_texels(&biomes);
        assert_eq!(t.len(), 6 * 4 * 4);
        let land = &t[0..4];
        assert_eq!(land[3], 255);
        let sea = &t[12..16];
        assert_eq!(sea[3], 0);
        assert_eq!(
            &sea[..3],
            &land[..3],
            "the sea texel takes its land neighbours' colour"
        );
        // A face with no land at all: alpha 0 throughout.
        assert!(t[16..].chunks(4).all(|px| px[3] == 0));
    }

    #[test]
    fn the_paint_is_whole_near_the_ground_and_gone_from_orbit() {
        let stop = YearsBp(0.0);
        assert_eq!(paint_strength(stop, stop, 500.0), 1.0);
        assert_eq!(paint_strength(stop, stop, PAINT_FULL_KM), 1.0);
        assert_eq!(paint_strength(stop, stop, PAINT_NONE_KM), 0.0);
        let mid = paint_strength(stop, stop, (PAINT_FULL_KM + PAINT_NONE_KM) / 2.0);
        assert!(mid > 0.0 && mid < 1.0);
    }
}
