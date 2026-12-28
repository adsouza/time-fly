//! The handoff paint (Plan B step 5): near the dive the globe blends its painterly palette
//! toward the colours the era's regions paint, so the land just above the cloud reads as the
//! land below it. Once the water of the stop nearest the globe's time is drawn, a background
//! build ([`StopBuild`]) classifies every texel of a cube map by the regions' own biome rule
//! ([`GlobeBiomes`]) and turns each biome into the mean colour a region's paint gives it from
//! afar ([`far_colour`]); the plate, recent and ocean-shell (gap land) materials blend toward
//! it by [`paint_strength`]: full from [`PAINT_FULL_KM`] of camera altitude down, none
//! from [`PAINT_NONE_KM`] up, and, like the water, only near its stop.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};
use timefly_core::deep_time::YearsBp;
use timefly_core::hydrology::globe_paint::{GlobeBiomes, NO_BIOME};
use timefly_core::region::biome::{BiomeClass, VegetationEra, palette};
use timefly_core::work::Checkpoint;

use super::build::StopBuild;
use super::material::{
    GlobeParams, GlobeParamsMaterial, OceanMaterial, PlateMaterial, RecentGlobeMaterial,
};
use super::water::water_strength;
use super::{EARTH_RADIUS_KM, GlobeScene};
use crate::globe_flight::GlobeFlightState;
use crate::hydro::HydroCache;
use crate::scene::REGION_SUN_DIRECTION;
use crate::scene::{GlobeCamera, GlobeSun, SUN_DIRECTION};
use crate::terrain::material::canopy_cover;
use crate::time::{GlobeTime, nearest_stop};
use timefly_core::heavens::polar::globe_night_share;

/// Texels per face side of the paint cube: about 39 km natively, finer than the 1° climate
/// grids and the zonal rule, coarser than the 5′ overview's Köppen codes (whose edges a region
/// warps anyway). The web builds it in slices of its one thread, so it takes a quarter of the
/// texels.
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
    /// The build in flight.
    build: Option<StopBuild<Option<Vec<u8>>>>,
}

impl PaintImages {
    /// A placeholder cube (no paint) until a stop's biomes arrive.
    pub fn placeholder(add: impl FnOnce(Image) -> Handle<Image>) -> PaintImages {
        PaintImages {
            cube: add(paint_image(&[0; 4 * 6], 1)),
            stop: None,
            build: None,
        }
    }
}

/// How many rings of sea texels round the land take the land's colour: the shader's warp of
/// the lookup ([`PAINT_WARP_KM`]) reads up to about this far past a coast.
pub const PAINT_DILATE_RINGS: usize = 2;
/// The largest displacement (km) the shader's lookup warp reaches: the sum of `globe.wesl`'s
/// `PAINT_WARP` amplitudes, which are the region's own class-warp octaves (`class_warp`) down to
/// 9 km cells.
pub const PAINT_WARP_KM: f64 = 30.0 + 12.0 + 4.0;

/// `Rgba8UnormSrgb` bytes of the biomes' far colours, `[face][row][col]`. Land texels hold
/// their biome's colour; the sea texels within [`PAINT_DILATE_RINGS`] of land (on the same
/// face) hold the mean of the colours beside them, so a filtered or warped read along a coast
/// blends no foreign colour into the land's. Both carry alpha 255: the paint draws only on the
/// globe's land, so a sea texel's alpha would only fade the paint inside the coast (the 20 to
/// 40 km band of the globe's own palette the first renders showed). Texels farther out to sea
/// carry alpha 0. It comes to `checkpoint` every row or so of texels.
pub async fn paint_texels(biomes: &GlobeBiomes, checkpoint: &mut impl Checkpoint) -> Vec<u8> {
    let n = biomes.n as usize;
    let mut colours: Vec<Option<[f32; 3]>> = biomes
        .biomes
        .iter()
        .map(|&b| {
            (b != NO_BIOME)
                .then(|| BiomeClass::from_u8(b))
                .flatten()
                .map(|b| far_colour(biomes.era, b))
        })
        .collect();
    for _ in 0..PAINT_DILATE_RINGS {
        let mut ring: Vec<(usize, [f32; 3])> = Vec::new();
        for i in 0..colours.len() {
            if i.is_multiple_of(n) {
                checkpoint.checkpoint().await;
            }
            if colours[i].is_none()
                && let Some(rgb) = mean_beside(&colours, n, i)
            {
                ring.push((i, rgb));
            }
        }
        for (i, rgb) in ring {
            colours[i] = Some(rgb);
        }
    }
    let mut out = Vec::with_capacity(colours.len() * 4);
    for (i, c) in colours.iter().enumerate() {
        if i.is_multiple_of(n) {
            checkpoint.checkpoint().await;
        }
        let (alpha, rgb) = match c {
            Some(c) => (255, *c),
            None => (0, [0.2; 3]),
        };
        let [r, g, b, _] = Srgba::from(LinearRgba::rgb(rgb[0], rgb[1], rgb[2])).to_u8_array();
        out.extend_from_slice(&[r, g, b, alpha]);
    }
    mark_varied(&mut out, n, checkpoint).await;
    out
}

/// The mean of the colours beside texel `i` on its face of `n` × `n`, if any has one.
fn mean_beside(colours: &[Option<[f32; 3]>], n: usize, i: usize) -> Option<[f32; 3]> {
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
    (count > 0.0).then(|| sum.map(|v| v / count))
}

/// How far (texels, on the face) a painted texel's neighbourhood must hold its colour alone for
/// the shader to skip the lookup's warp there: past the warp's reach ([`PAINT_WARP_KM`], at
/// most about 1.2 texels natively) and the two bilinear footprints, with room to spare.
pub const PAINT_UNIFORM_RINGS: usize = 4;
/// The alpha of a painted texel whose neighbourhood varies: the shader warps its lookup there.
/// One step short of whole, so the paint's blend is unchanged to the eye (0.4%).
pub const PAINT_VARIED_ALPHA: u8 = 254;

/// Marks each painted texel (alpha 255) whose [`PAINT_UNIFORM_RINGS`] neighbourhood is not all
/// painted in its colour (or runs off its face) with [`PAINT_VARIED_ALPHA`]. Where a bilinear
/// read of the cube is whole (every tap 255), every texel the warped read could reach holds
/// that one colour, so `globe.wesl` reads it unwarped and skips the warp's nine noise octaves
/// (Plan B step 6: the warp was a third of the handoff's GPU time).
async fn mark_varied(texels: &mut [u8], n: usize, checkpoint: &mut impl Checkpoint) {
    let r = PAINT_UNIFORM_RINGS as i64;
    let px = |t: &[u8], i: usize| [t[4 * i], t[4 * i + 1], t[4 * i + 2], t[4 * i + 3]];
    let is_varied = |texels: &[u8], i: usize| {
        let here = px(texels, i);
        if here[3] != 255 {
            return false;
        }
        let (face, rest) = (i / (n * n), i % (n * n));
        let (row, col) = ((rest / n) as i64, (rest % n) as i64);
        (-r..=r).any(|dr| {
            (-r..=r).any(|dc| {
                let (y, x) = (row + dr, col + dc);
                if y < 0 || x < 0 || y >= n as i64 || x >= n as i64 {
                    return true;
                }
                px(texels, face * n * n + y as usize * n + x as usize) != here
            })
        })
    };
    let mut varied: Vec<usize> = Vec::new();
    for row in 0..texels.len() / 4 / n {
        checkpoint.checkpoint().await;
        varied.extend((row * n..(row + 1) * n).filter(|&i| is_varied(texels, i)));
    }
    for i in varied {
        texels[4 * i + 3] = PAINT_VARIED_ALPHA;
    }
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
    handoff_share(altitude_km) * water_strength(age, stop)
}

/// How far (0 to 1) the handoff has come at camera `altitude_km`: whole at and below
/// [`PAINT_FULL_KM`], none from [`PAINT_NONE_KM`], smooth in between.
pub fn handoff_share(altitude_km: f64) -> f32 {
    let t = ((PAINT_NONE_KM - altitude_km) / (PAINT_NONE_KM - PAINT_FULL_KM)).clamp(0.0, 1.0);
    (t * t * (3.0 - 2.0 * t)) as f32
}

/// The height (degrees) of the globe's sun over the fly near the dive. The region's own sun
/// stands 26° up, which suits its fine relief; on the globe's coarser heights so low a sun
/// draws stair-stepped streaks and dark rims along the coast steps (fix round 1 renders), and
/// darkens the land under the fly against the hazy, bright region below the cloud.
pub const DIVE_SUN_ELEVATION_DEG: f32 = 45.0;
/// The same over a fly in a polar night: well under the horizon, so the ground about it is dark
/// and the auroras over it are bright.
pub const DIVE_NIGHT_ELEVATION_DEG: f32 = -28.0;

/// The globe's sun over the unit ground direction `ground` near the dive: from the region's
/// sun's compass direction (`REGION_SUN_DIRECTION`, x east and z south in a region's frame:
/// west-south-west), [`DIVE_SUN_ELEVATION_DEG`] up, in the frame a region there would take
/// (`RegionFrame::north_east`: north toward +Y, or +Z at the poles). Beyond the polar circles it
/// has set ([`DIVE_NIGHT_ELEVATION_DEG`]), sinking over the last degrees before them.
pub fn region_sun_over(ground: Vec3) -> Vec3 {
    let up = ground.normalize_or(Vec3::Y);
    let east = Vec3::Y.cross(up);
    let east = if east.length() < 1e-6 {
        Vec3::Z.cross(up).normalize()
    } else {
        east.normalize()
    };
    let north = up.cross(east).normalize();
    let s = REGION_SUN_DIRECTION;
    let toward = (east * s.x - north * s.z).normalize();
    let night = globe_night_share(f64::from(up.y.clamp(-1.0, 1.0).asin().to_degrees()));
    let elevation = DIVE_SUN_ELEVATION_DEG.lerp(DIVE_NIGHT_ELEVATION_DEG, night);
    let (sin, cos) = elevation.to_radians().sin_cos();
    (toward * cos + up * sin).normalize()
}

/// The globe's sun at camera `altitude_km` with the fly over `ground`: the globe's own fixed
/// sun ([`SUN_DIRECTION`]) from orbit, turning by [`handoff_share`] to a sun from the region's
/// sun's direction over the fly ([`region_sun_over`]), so the land above the cloud is lit as
/// the region below it is (the handoff, Plan B step 5; a region is in daylight, or in a polar night).
/// Turned along the arc between them, so a sun on the far side swings round rather than
/// through the planet.
pub fn dive_sun(ground: Vec3, altitude_km: f64) -> Vec3 {
    let own = SUN_DIRECTION.normalize();
    let k = handoff_share(altitude_km);
    if k <= 0.0 {
        return own;
    }
    let turn = Quat::from_rotation_arc(own, region_sun_over(ground));
    (Quat::IDENTITY.slerp(turn, k) * own).normalize()
}

/// Whether the globe's sun follows the dive ([`follow_dive_sun`]): on in the game, off where
/// a capture places its own light (`CaptureSession`).
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SunFollowsDive(pub bool);

impl Default for SunFollowsDive {
    fn default() -> Self {
        SunFollowsDive(true)
    }
}

/// Turns the globe's sun light toward the dive's sun over the fly as the camera descends
/// ([`dive_sun`]); `sync_sun` carries the light into the materials and the cloud reads it.
pub(super) fn follow_dive_sun(
    follows: Res<SunFollowsDive>,
    flight: Res<GlobeFlightState>,
    cameras: Query<(&Camera, &GlobalTransform), With<GlobeCamera>>,
    mut lights: Query<&mut Transform, With<GlobeSun>>,
) {
    if !follows.0 {
        return;
    }
    let altitude_km = cameras
        .iter()
        .find(|(camera, _)| camera.is_active)
        .map_or(f64::INFINITY, |(_, t)| {
            t.translation().as_dvec3().length() - EARTH_RADIUS_KM
        });
    let sun = dive_sun(flight.0.dir.as_vec3(), altitude_km);
    for mut light in &mut lights {
        let up = if sun.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y };
        let want = Transform::from_translation(sun).looking_at(Vec3::ZERO, up);
        if light.translation.distance(want.translation) > 1e-6 {
            *light = want;
        }
    }
}

/// Builds the nearest stop's paint once its water is drawn and its water pass is cached with its
/// inputs, uploads it when ready, and keeps the materials' paint strength in step with the time
/// and the camera's altitude. It waits for the water so that the web never runs both builds'
/// slices in one frame.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn sync_paint(
    time: Res<GlobeTime>,
    features: Res<super::GlobeFeatures>,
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
    take_built_paint(&mut scene.paint, &mut images);
    // A build for another stop is dropped (which cancels it).
    if scene.paint.build.as_ref().is_some_and(|b| b.stop() != stop) {
        scene.paint.build = None;
    }
    if scene.paint.stop != Some(stop)
        && scene.paint.build.is_none()
        && scene.water.stop == Some(stop)
    {
        scene.paint.build = start_paint(cache.as_deref(), stop);
    }
    let altitude_km = active_altitude_km(&cameras);
    let strength = shown_paint(scene.paint.stop, stop, features.paint, age, altitude_km);
    set_paint(&mut plates_m, &scene.plate, strength);
    set_paint(&mut recents_m, &scene.recent, strength);
    set_paint(&mut oceans_m, &scene.ocean, strength);
}

/// Uploads a finished paint build.
fn take_built_paint(paint: &mut PaintImages, images: &mut Assets<Image>) {
    let Some(build) = &mut paint.build else {
        return;
    };
    let built = build.stop();
    let Some(result) = build.poll() else {
        return;
    };
    paint.build = None;
    if let Some(texels) = result
        && let Some(mut slot) = images.get_mut(&paint.cube)
    {
        *slot = paint_image(&texels, PAINT_N);
        paint.stop = Some(built);
        info!(
            stop_years = built.0,
            "globe paints the era's biomes near the dive"
        );
    }
}

/// Starts building a stop's paint once its water pass is cached with its inputs.
fn start_paint(cache: Option<&HydroCache>, stop: YearsBp) -> Option<StopBuild<Option<Vec<u8>>>> {
    let (hydro, inputs) = cache?.with_inputs(stop)?;
    Some(StopBuild::start(stop, |mut slice| async move {
        let biomes = inputs.globe_biomes(&hydro, PAINT_N, &mut slice).await?;
        Some(paint_texels(&biomes, &mut slice).await)
    }))
}

/// The active globe camera's height above the surface (infinite with none active).
fn active_altitude_km(cameras: &Query<(&Camera, &GlobalTransform), With<GlobeCamera>>) -> f64 {
    cameras
        .iter()
        .find(|(camera, _)| camera.is_active)
        .map_or(f64::INFINITY, |(_, t)| {
            t.translation().as_dvec3().length() - EARTH_RADIUS_KM
        })
}

/// How strongly the land takes the paint: only the built stop's, while paint is on.
fn shown_paint(
    built: Option<YearsBp>,
    stop: YearsBp,
    on: bool,
    age: YearsBp,
    altitude_km: f64,
) -> f32 {
    match built {
        Some(s) if s == stop && on => paint_strength(age, stop, altitude_km),
        _ => 0.0,
    }
}

/// Sets a material's paint strength, writing it only when it differs.
fn set_paint<M: GlobeParamsMaterial>(materials: &mut Assets<M>, handle: &Handle<M>, strength: f32) {
    let want = |p: GlobeParams| p.with_paint(strength);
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
    fn only_the_built_stop_paints_while_paint_is_on() {
        let stop = YearsBp(0.0);
        let full = paint_strength(stop, stop, 50.0);
        assert_eq!(shown_paint(Some(stop), stop, true, stop, 50.0), full);
        assert_eq!(shown_paint(Some(stop), stop, false, stop, 50.0), 0.0);
        assert_eq!(shown_paint(None, stop, true, stop, 50.0), 0.0);
        assert_eq!(
            shown_paint(Some(YearsBp(21_000.0)), stop, true, stop, 50.0),
            0.0
        );
    }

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
    fn only_texels_deep_inside_one_colour_stay_whole() {
        // One face of 32 × 32: tundra left of column 16, rainforest from it; the rest sea.
        let n = 32usize;
        let mut b = vec![NO_BIOME; 6 * n * n];
        for row in 0..n {
            for col in 0..n {
                b[row * n + col] = if col < 16 {
                    BiomeClass::Tundra as u8
                } else {
                    BiomeClass::TropicalRainforest as u8
                };
            }
        }
        let biomes = GlobeBiomes {
            n: n as u32,
            era: VegetationEra::Modern,
            biomes: b,
        };
        let t = bevy::tasks::block_on(paint_texels(&biomes, &mut ()));
        let alpha = |row: usize, col: usize| t[(row * n + col) * 4 + 3];
        let r = PAINT_UNIFORM_RINGS;
        // Deep inside each half: whole.
        assert_eq!(alpha(16, 16 - r - 1), 255);
        assert_eq!(alpha(16, 16 + r), 255);
        // Within the rings of the boundary or the face's edge: marked, still painted.
        for col in 16 - r..16 + r {
            assert_eq!(alpha(16, col), PAINT_VARIED_ALPHA, "col {col}");
        }
        assert_eq!(alpha(r - 1, 5), PAINT_VARIED_ALPHA);
        assert_eq!(alpha(16, n - 1), PAINT_VARIED_ALPHA);
        // The colours themselves are untouched.
        assert_eq!(
            t[(16 * n + 3) * 4..(16 * n + 3) * 4 + 3],
            t[(16 * n) * 4..(16 * n) * 4 + 3]
        );
    }

    #[test]
    fn sea_texels_near_land_carry_its_colour_whole() {
        // One face of 4 × 4 texels: the first row tundra, the rest sea; the other faces all
        // sea.
        let n = 4;
        let mut b = vec![NO_BIOME; 6 * 16];
        b[..4].fill(BiomeClass::Tundra as u8);
        let biomes = GlobeBiomes {
            n,
            era: VegetationEra::Modern,
            biomes: b,
        };
        let t = bevy::tasks::block_on(paint_texels(&biomes, &mut ()));
        assert_eq!(t.len(), 6 * 16 * 4);
        let px = |row: usize, col: usize| &t[(row * 4 + col) * 4..(row * 4 + col) * 4 + 4];
        let land = px(0, 1);
        // Whole but for the varied mark (a face this small is all near its edge).
        assert_eq!(land[3], PAINT_VARIED_ALPHA);
        // The two rows of sea beside the land take its colour, whole; the row past them none.
        for row in 1..=PAINT_DILATE_RINGS {
            for col in 0..4 {
                assert_eq!(px(row, col), land, "row {row} col {col}");
            }
        }
        assert!((0..4).all(|col| px(3, col)[3] == 0));
        // A face with no land at all: alpha 0 throughout.
        assert!(t[16 * 4..].chunks(4).all(|px| px[3] == 0));
    }

    #[test]
    fn the_sun_turns_to_the_regions_over_the_fly_near_the_dive() {
        // A place on the globe's night side, from orbit: the globe's own sun.
        let plains = Vec3::new(-0.75, 0.64, 0.13).normalize();
        assert!(SUN_DIRECTION.normalize().dot(plains) < 0.0);
        assert!(dive_sun(plains, PAINT_NONE_KM).distance(SUN_DIRECTION.normalize()) < 1e-6);
        // Near the dive: from the region's sun's direction, DIVE_SUN_ELEVATION_DEG up.
        let near = dive_sun(plains, PAINT_FULL_KM);
        assert!(near.distance(region_sun_over(plains)) < 1e-5);
        let up = near.dot(plains).asin().to_degrees();
        assert!((up - DIVE_SUN_ELEVATION_DEG).abs() < 0.01, "{up}");
        // From the west-south-west: west of the meridian, south of the parallel.
        let east = Vec3::Y.cross(plains).normalize();
        let north = plains.cross(east);
        assert!(near.dot(east) < 0.0 && near.dot(north) < 0.0);
        // In between it stays a unit direction.
        for km in [2_400.0, 2_000.0, 1_600.0, 1_200.0] {
            assert!(
                (dive_sun(plains, km).length() - 1.0).abs() < 1e-5,
                "{km} km"
            );
        }
        // At the pole the frame falls back to +Z for north, as a region's does.
        let pole = region_sun_over(Vec3::Y);
        assert!((pole.length() - 1.0).abs() < 1e-5);
        // It is night there, and wherever the regions have it: the sun is under the horizon.
        for lat in [90.0f32, 69.65, 66.6, -66.6, -77.85] {
            let ground = Quat::from_rotation_x(-lat.to_radians()) * Vec3::Z;
            let up = region_sun_over(ground).dot(ground).asin().to_degrees();
            assert!((up - DIVE_NIGHT_ELEVATION_DEG).abs() < 0.01, "{lat}: {up}");
        }
        let iceland = Quat::from_rotation_x(-63.0f32.to_radians()) * Vec3::Z;
        assert!(region_sun_over(iceland).dot(iceland) > 0.7);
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
