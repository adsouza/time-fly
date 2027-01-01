//! The region sky (M2 design §6.4, spec §9): a gradient dome behind the terrain and Bevy
//! `DistanceFog` for atmospheric perspective, both tinted per vegetation era and biome.
//!
//! [`sky_tint`] is the art direction in one pure table: dusty ochre skies before land plants,
//! humid hazes in the coal-swamp and greenhouse eras, clean blue today, and per-biome hazes on
//! top (desert dust, rainforest humidity, crisp polar air). The region's biome is the commonest
//! land biome of its inner field ([`region_look`]).
//!
//! - **Dome.** A unit sphere drawn at infinite depth around the camera (`sky.wesl`): the horizon
//!   colour at the geometric horizon (which dips below level as the camera climbs), the zenith
//!   overhead, and a warm glow and disc toward the region's sun. It tonemaps like the terrain,
//!   so the horizon meets the fogged far terrain. Below the horizon it is the fully fogged
//!   ground's colour (the fog's, with its sun scattering): from high up (M3) the apron ends
//!   inside the horizon, and the ground beyond its edge reads as more fogged ground.
//! - **Fog.** `DistanceFog` on the region camera: the [`sky_tint`] fog colour, an
//!   exponential-squared falloff from [`fog_visibility_m`], and the sun's colour scattered toward
//!   the sun.
//! - **Ambient.** The camera's `AmbientLight` takes the zenith colour, so shadow lit only by the
//!   sky is cool and era-tinted.
//!
//! The dome follows the [`TerrainScene`]: spawned with it, retinted when a snapshot change
//! replaces the grid, despawned when it goes.

use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::mesh::PrimitiveTopology;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use timefly_core::heavens::stars::{Sky, sky_at};
use timefly_core::region::biome::{BiomeClass, VegetationEra};
use timefly_core::region::grid::RegionGrid;
pub use timefly_materials::sky::{NightSky, SKY_SHADER, SkyMaterial, SkyParams};
use tracing::instrument;

use crate::night::{Night, NightSystems, air_light, night_gain, night_grading, night_sky};
use crate::render_origin::RenderOrigin;
use crate::scene::{
    REGION_AMBIENT, REGION_SUN_COLOR, REGION_SUN_DIRECTION, REGION_SUN_LUX, TERRAIN_LAYER,
    fog_visibility_m, region_look, sky_tint,
};
use crate::terrain::{TerrainScene, TerrainSceneSystems};

/// The fog's sun glow: the sun's colour times this, concentrated by [`FOG_SUN_EXPONENT`].
const FOG_SUN_GLOW: f32 = 0.35;
const FOG_SUN_EXPONENT: f32 = 10.0;
/// The dome's sun glow (`sun.w` in `SkyParams`).
const SKY_SUN_GLOW: f32 = 0.45;
/// What the night leaves of the day's sky overhead, and of its horizon and fog.
const NIGHT_ZENITH: Vec3 = Vec3::new(0.030, 0.034, 0.050);
const NIGHT_HORIZON: Vec3 = Vec3::new(0.018, 0.028, 0.050);
/// The moon's glow in the fog and on the dome, and its disc's colour (linear).
const FOG_MOON_GLOW: f32 = 0.05;
const SKY_MOON_GLOW: f32 = 0.10;
const MOON_COLOR: Vec3 = Vec3::new(0.80, 0.88, 1.0);

/// The dome's uniform for an era and biome.
pub fn sky_params(era: VegetationEra, biome: BiomeClass) -> SkyParams {
    let (zenith, horizon, fog) = sky_tint(era, biome);
    let v = |c: Color| Vec4::from_array(c.to_linear().to_f32_array());
    SkyParams {
        zenith: v(zenith).truncate().extend(0.0),
        horizon: v(horizon),
        sun: REGION_SUN_DIRECTION.normalize().extend(SKY_SUN_GLOW),
        sun_color: v(REGION_SUN_COLOR),
        fog: v(fog).truncate().extend(FOG_SUN_GLOW),
        fog_sun: (v(REGION_SUN_COLOR).truncate() * REGION_SUN_LUX).extend(FOG_SUN_EXPONENT),
    }
}

/// The region camera's fog for an era and biome.
pub fn distance_fog(era: VegetationEra, biome: BiomeClass) -> DistanceFog {
    let (_, _, fog) = sky_tint(era, biome);
    DistanceFog {
        color: fog,
        directional_light_color: REGION_SUN_COLOR.with_alpha(FOG_SUN_GLOW),
        directional_light_exponent: FOG_SUN_EXPONENT,
        // Exponential-squared: the near ground stays crisp, the far apron melts into the sky.
        falloff: FogFalloff::from_visibility_squared(fog_visibility_m(era, biome)),
    }
}

/// The dome's mesh: a position-only unit sphere (the shader puts it at infinity).
pub fn sky_mesh() -> Mesh {
    let sphere = Sphere::new(1.0).mesh().uv(48, 24);
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    if let Some(positions) = sphere.attribute(Mesh::ATTRIBUTE_POSITION) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions.clone());
    }
    if let Some(indices) = sphere.indices() {
        mesh.insert_indices(indices.clone());
    }
    mesh
}

/// The sky dome for the current region (present while its entity exists).
#[derive(Resource, Debug)]
pub struct RegionSky {
    /// The grid it was tinted for.
    pub grid: Arc<RegionGrid>,
    /// The share of the night it was tinted for.
    pub night: f32,
    pub dome: Entity,
    pub material: Handle<SkyMaterial>,
    pub era: VegetationEra,
    pub biome: BiomeClass,
}

/// The sky's system: what dresses the view over it (`crate::underwater`) runs after.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SkySystems;

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    #[tracing::instrument(name = "SkyPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
        crate::scene::add_daylight_shader(&mut shaders);
        let sky = Shader::from_wesl(
            include_str!("../../timefly/assets/shaders/sky.wesl"),
            "embedded://timefly/sky.wesl",
        );
        let _ = shaders.insert(SKY_SHADER.id(), sky);
        crate::night::add_aurora_shader(&mut shaders);
        timefly_materials::sky::register_sky_material(app);
        add_sky_systems(app);
    }
}

/// The systems without the render plugin and shader, for headless tests.
pub(crate) fn add_sky_systems(app: &mut App) {
    crate::night::add_night(app);
    app.add_systems(
        Update,
        (sync_sky, sync_night_sky)
            .chain()
            .in_set(SkySystems)
            .after(NightSystems)
            .after(TerrainSceneSystems),
    );
}

/// What the sky must do for the current terrain scene.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SkyAction {
    Keep,
    Build,
    Retint,
    Teardown,
}

/// The sky's action from the scene's grid and the grid the sky was tinted for.
pub fn sky_action(scene: Option<&Arc<RegionGrid>>, sky: Option<&Arc<RegionGrid>>) -> SkyAction {
    match (scene, sky) {
        (None, None) => SkyAction::Keep,
        (Some(_), None) => SkyAction::Build,
        (None, Some(_)) => SkyAction::Teardown,
        (Some(a), Some(b)) if Arc::ptr_eq(a, b) => SkyAction::Keep,
        (Some(_), Some(_)) => SkyAction::Retint,
    }
}

/// The dome's look in a region with this share of the night (0 by day, 1 in a polar night,
/// [`Night`]).
pub fn regional_sky(era: VegetationEra, biome: BiomeClass, night: f32) -> SkyParams {
    let mut p = sky_params(era, biome);
    if night > 0.0 {
        // The camera's exposure falls with the night, so what the dome shows is raised by as much.
        let gain = night_gain(night);
        let dark = |c: Vec4, tint: Vec3| {
            let c = c.truncate();
            c.lerp(c * tint * gain, night)
        };
        p.zenith = dark(p.zenith, NIGHT_ZENITH).extend(p.zenith.w);
        p.horizon = dark(p.horizon, NIGHT_HORIZON).extend(p.horizon.w);
        p.fog = dark(p.fog, NIGHT_HORIZON).extend(FOG_SUN_GLOW.lerp(FOG_MOON_GLOW, night));
        p.sun.w = SKY_SUN_GLOW.lerp(SKY_MOON_GLOW, night);
        p.sun_color = p.sun_color.lerp(MOON_COLOR.extend(1.0) * gain, night);
        let light = Vec3::from_array(air_light(night).1.to_linear().to_f32_array_no_alpha());
        p.fog_sun = (light * REGION_SUN_LUX).extend(FOG_SUN_EXPONENT);
    }
    p
}

/// Gathers the scene, the night and the sky, decides with [`sky_action`], and builds, retints or
/// removes the dome, the fog, the ambient colour and the sun's or moon's light.
fn sync_sky(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    sky: Option<ResMut<RegionSky>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
    night: Res<Night>,
    mut lights: Query<&mut DirectionalLight>,
) {
    let night = night.0;
    let action = match sky_action(
        scene.as_ref().map(|s| &s.grid),
        sky.as_ref().map(|s| &s.grid),
    ) {
        // Night falls, or lifts.
        SkyAction::Keep if sky.as_ref().is_some_and(|s| s.night != night) => SkyAction::Retint,
        action => action,
    };
    // A scene's own light is the day's; the water dims it on its own (`crate::underwater`).
    let lit_so = sky.as_ref().map_or(0.0, |s| s.night);
    if matches!(action, SkyAction::Build | SkyAction::Retint)
        && (night > 0.0 || lit_so > 0.0)
        && let Some(scene) = &scene
        && let Ok(mut light) = lights.get_mut(scene.sun)
    {
        (light.illuminance, light.color) = air_light(night);
    }
    match (action, scene, sky) {
        (SkyAction::Build, Some(scene), _) => {
            let (era, biome) = region_look(&scene.grid);
            let material = materials.add(SkyMaterial {
                params: regional_sky(era, biome, night),
                night: NightSky::default(),
            });
            let dome = commands
                .spawn((
                    Name::new("Region sky"),
                    Mesh3d(meshes.add(sky_mesh())),
                    MeshMaterial3d(material.clone()),
                    Transform::IDENTITY,
                    NoFrustumCulling,
                    RenderLayers::layer(TERRAIN_LAYER),
                ))
                .id();
            tint_camera(&mut commands, scene.camera, era, biome, night);
            info!(?era, ?biome, "region sky built");
            commands.insert_resource(RegionSky {
                grid: scene.grid.clone(),
                night,
                dome,
                material,
                era,
                biome,
            });
        }
        (SkyAction::Retint, Some(scene), Some(mut sky)) => {
            let (era, biome) = region_look(&scene.grid);
            if let Some(mut m) = materials.get_mut(&sky.material) {
                m.params = regional_sky(era, biome, night);
            }
            tint_camera(&mut commands, scene.camera, era, biome, night);
            debug!(?era, ?biome, night, "region sky retinted");
            sky.grid = scene.grid.clone();
            sky.night = night;
            sky.era = era;
            sky.biome = biome;
        }
        (SkyAction::Teardown, _, Some(sky)) => {
            commands.entity(sky.dome).despawn();
            commands.remove_resource::<RegionSky>();
            info!("region sky removed");
        }
        _ => {}
    }
}

/// Keeps the auroras and the Milky Way on the dome while it is night: from the region's date and
/// place, and the render origin as it moves.
fn sync_night_sky(
    night: Res<Night>,
    sky: Option<Res<RegionSky>>,
    origin: Option<Res<RenderOrigin>>,
    mut stars: Local<Option<(Arc<RegionGrid>, Sky)>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
) {
    let Some(sky) = sky else {
        *stars = None;
        return;
    };
    let want = if night.0 > 0.0 {
        if stars
            .as_ref()
            .is_none_or(|(g, _)| !Arc::ptr_eq(g, &sky.grid))
        {
            *stars = Some((sky.grid.clone(), sky_at(sky.grid.spec.snapshot)));
        }
        let (grid, stars) = stars.as_ref().expect("set above");
        let origin_m = origin.map_or(default(), |o| o.origin_m);
        night_sky(night.0, &grid.spec, stars, origin_m)
    } else {
        NightSky::default()
    };
    if materials
        .get(&sky.material)
        .is_some_and(|m| m.night != want)
        && let Some(mut m) = materials.get_mut(&sky.material)
    {
        m.night = want;
    }
}

/// What the sky lends the region camera: its fog and the ambient light.
pub fn camera_look(
    era: VegetationEra,
    biome: BiomeClass,
    night: f32,
) -> (DistanceFog, AmbientLight) {
    let (zenith, _, _) = sky_tint(era, biome);
    let mut fog = distance_fog(era, biome);
    if night > 0.0 {
        let p = regional_sky(era, biome, night);
        fog.color = Color::linear_rgb(p.fog.x, p.fog.y, p.fog.z);
        fog.directional_light_color =
            Color::linear_rgba(p.sun_color.x, p.sun_color.y, p.sun_color.z, p.fog.w);
    }
    // The camera's exposure dims it at night with everything else.
    let ambient = AmbientLight {
        color: zenith,
        brightness: REGION_AMBIENT,
        ..default()
    };
    (fog, ambient)
}

/// The fog, the sky-coloured ambient light and the night's exposure on the region camera.
#[instrument(level = "debug", skip_all, fields(?camera, ?era, ?biome))]
fn tint_camera(
    commands: &mut Commands,
    camera: Entity,
    era: VegetationEra,
    biome: BiomeClass,
    night: f32,
) {
    if let Ok(mut camera) = commands.get_entity(camera) {
        camera.insert((camera_look(era, biome, night), night_grading(night)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::centre_lat_deg;
    use crate::terrain::material::{ALL_BIOMES, ALL_ERAS};
    use timefly_core::deep_time::YearsBp;

    fn hsl(c: Color) -> Hsla {
        Hsla::from(c)
    }

    #[test]
    fn the_night_leaves_days_alone_and_darkens_every_era() {
        for era in ALL_ERAS {
            for biome in ALL_BIOMES {
                let day = sky_params(era, biome);
                assert_eq!(regional_sky(era, biome, 0.0), day);
                // As the screen shows it: through the camera's lowered exposure.
                let mut last = day.zenith.truncate().length();
                for share in [0.25, 0.5, 0.75, 1.0] {
                    let night = regional_sky(era, biome, share);
                    let shown = night.zenith.truncate().length() / night_gain(share);
                    assert!(shown < last, "{era:?} {biome:?} {share}");
                    last = shown;
                }
                assert!(last < 0.06 * day.zenith.truncate().length());
                let night = regional_sky(era, biome, 1.0);
                assert!(night.sun.w < day.sun.w && night.fog.w < day.fog.w);
                let (fog, _) = camera_look(era, biome, 1.0);
                assert_eq!(
                    fog.color.to_linear().to_vec4().truncate(),
                    night.fog.truncate()
                );
            }
        }
    }

    #[test]
    fn sky_tint_is_era_aware() {
        for biome in ALL_BIOMES {
            let (barren_zenith, barren_horizon, barren_fog) =
                sky_tint(VegetationEra::Barren, biome);
            let (modern_zenith, modern_horizon, _) = sky_tint(VegetationEra::Modern, biome);
            // Warmer: a Barren horizon is orange-ochre everywhere, and redder than today's
            // (a modern desert keeps a dusty horizon, but a less red one).
            let warm = hsl(barren_horizon).hue;
            assert!(
                (15.0..=60.0).contains(&warm),
                "{biome:?}: Barren horizon hue {warm}"
            );
            let red_over_blue = |c: Color| c.to_linear().red / c.to_linear().blue;
            assert!(
                red_over_blue(barren_horizon) > red_over_blue(modern_horizon),
                "{biome:?}"
            );
            // Dustier: a greyer zenith.
            assert!(
                hsl(barren_zenith).saturation < hsl(modern_zenith).saturation,
                "{biome:?}"
            );
            // The fog sits between the horizon and the zenith.
            let (f, h, z) = (
                barren_fog.to_linear(),
                barren_horizon.to_linear(),
                barren_zenith.to_linear(),
            );
            assert!(f.red <= h.red.max(z.red) && f.red >= h.red.min(z.red));
            assert!(f.blue <= h.blue.max(z.blue) && f.blue >= h.blue.min(z.blue));
        }
        // The pinned ordering on the horizon hue: Barren ochre, Modern blue (temperate air).
        let hue = |era| hsl(sky_tint(era, BiomeClass::TemperateBroadleaf).1).hue;
        assert!((15.0..=60.0).contains(&hue(VegetationEra::Barren)));
        assert!((180.0..=240.0).contains(&hue(VegetationEra::Modern)));
        // Every era's zenith is darker than its horizon, and bluer.
        for era in ALL_ERAS {
            for biome in ALL_BIOMES {
                let (z, h, _) = sky_tint(era, biome);
                assert!(z.luminance() < h.luminance(), "{era:?} {biome:?}");
                let z = z.to_linear();
                assert!(z.blue > z.red, "{era:?} {biome:?}");
            }
        }
    }

    #[test]
    fn region_look_takes_the_commonest_land_biome() {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::region::grid::{Field, RegionSpec};
        let res = 9u32;
        let n = (res * res) as usize;
        // Sea on the west third (tundra codes there must not count), desert on most of the
        // land, a strip of steppe.
        let mut elevation_m = vec![300.0f32; n];
        let mut surface = vec![[BiomeClass::HotDesert as u8, 5, 0, 0]; n];
        for row in 0..res as usize {
            for col in 0..res as usize {
                let i = row * res as usize + col;
                if col < 4 {
                    elevation_m[i] = -50.0;
                    surface[i][0] = BiomeClass::Tundra as u8;
                } else if col == 8 {
                    surface[i][0] = BiomeClass::Steppe as u8;
                }
            }
        }
        let field = Field::dry(res, 300_000.0, elevation_m, surface);
        let centre = geo_to_render(latlon_to_geo(23.0, 10.0));
        let grid = RegionGrid {
            spec: RegionSpec {
                inner_res: res,
                apron_res: res,
                ..RegionSpec::new(centre, YearsBp(0.0), 1)
            },
            inner: field.clone(),
            apron: field.clone(),
            boulders: Vec::new(),
        };
        assert_eq!(
            region_look(&grid),
            (VegetationEra::Modern, BiomeClass::HotDesert)
        );
        assert!((centre_lat_deg(&grid) - 23.0).abs() < 1e-4);
        // No land at all: the centre texel's biome. The era follows the snapshot.
        let mut sea = grid.clone();
        sea.inner
            .elevation_m_mut()
            .iter_mut()
            .for_each(|h| *h = -100.0);
        sea.spec.snapshot = YearsBp(540.0e6);
        assert_eq!(
            region_look(&sea),
            (VegetationEra::Barren, BiomeClass::HotDesert)
        );
    }

    #[test]
    fn sky_actions_follow_the_scene() {
        use timefly_core::region::grid::{Field, RegionSpec};
        let field = Field::dry(2, 1.0, vec![0.0; 4], vec![[0; 4]; 4]);
        let grid = |seed| {
            Arc::new(RegionGrid {
                spec: RegionSpec::new(
                    timefly_core::geo::RenderDir(bevy::math::DVec3::Y),
                    YearsBp(0.0),
                    seed,
                ),
                inner: field.clone(),
                apron: field.clone(),
                boulders: Vec::new(),
            })
        };
        let (a, b) = (grid(1), grid(1));
        assert_eq!(sky_action(None, None), SkyAction::Keep);
        assert_eq!(sky_action(Some(&a), None), SkyAction::Build);
        assert_eq!(sky_action(Some(&a), Some(&a)), SkyAction::Keep);
        // A replaced grid is retinted even when equal in value.
        assert_eq!(sky_action(Some(&b), Some(&a)), SkyAction::Retint);
        assert_eq!(sky_action(None, Some(&a)), SkyAction::Teardown);
    }

    #[test]
    fn fog_is_hazier_in_dust_than_in_polar_air() {
        for era in ALL_ERAS {
            for biome in ALL_BIOMES {
                let v = fog_visibility_m(era, biome);
                assert!(
                    (100_000.0..=600_000.0).contains(&v),
                    "{era:?} {biome:?}: {v}"
                );
            }
            assert!(
                fog_visibility_m(era, BiomeClass::HotDesert)
                    < fog_visibility_m(era, BiomeClass::Tundra)
            );
        }
        assert!(
            fog_visibility_m(VegetationEra::Barren, BiomeClass::TemperateBroadleaf)
                < fog_visibility_m(VegetationEra::Modern, BiomeClass::TemperateBroadleaf)
        );
    }
}
