//! The world under the water (nymph mode): what is drawn differently while
//! [`DiveState::view`] says the nymph is below the surface.
//!
//! The region stays the region: the bed, the hulls and the rocks keep their places and their
//! materials, and what is above the water is hidden behind it. Nine things change.
//!
//! - **The light and the murk** ([`flood_view`]). Every region material already fades into the
//!   camera's `DistanceFog`, so the water is that fog: its colour the water's, dimmed with the
//!   depth, its reach the water's sight. The sky's dome becomes the backdrop in the same colour,
//!   and the sun and the ambient light dim and turn the water's hue. Coming up puts the air's
//!   look back ([`crate::sky::camera_look`]).
//! - **The surface from below**: the region's water, made to be seen from above, is hidden, and
//!   a disc round the eye shows Snell's window and the mirror round it.
//! - **Specks** adrift in the water, which show that the nymph moves where nothing else is near.
//! - **The bed** close by ([`bed`]): what it is made of, for the ground's paint (`bed.wesl`), and
//!   its stones, in the material of everything that is only ever seen under water
//!   ([`submerged`]).
//! - **What grows on it** ([`growth`]): plants, corals and sunken trunks, in the shapes of
//!   [`growth_models`].
//! - **The famous wrecks** ([`wrecks`]), each where it lies and since the year it sank.
//! - **What swims there** ([`animals`]): fish, crabs, a turtle, penguins by their colony, and what
//!   lived in older seas.
//! - **The channels of a city's painted canals** ([`canal`]), with what was lost in them
//!   ([`finds`]).
//! - **What stands in the water** in a plain material ([`drowned`]) wears another while the nymph is
//!   below, with weed, silt and the ripples' light on it. The textured walls grow theirs in their
//!   own shaders (`growth.wesl`).
//!
//! In the air, a blue eye over a bouncing arrow shows the painted canals the fly can dive into
//! ([`plunge`]).
//!
//! The surface and the specks share one material and shader (`underwater.wesl`). The froth that
//! hides the change is the cloud's (`crate::cloud`).

mod animal_models;
mod animals;
mod ashore;
mod bed;
mod canal;
mod comb_jelly;
pub mod drowned;
mod electric_eel;
mod finds;
mod firefly_squid;
mod growth;
mod growth_models;
mod hunters;
mod looked_into;
mod manatee;
mod manta;
mod octopus;
mod plunge;
mod sea_star;
mod seahorse;
pub mod submerged;
mod wrecks;

use bevy::asset::{RenderAssetUsages, uuid_handle};
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{
    DistanceFog, FogFalloff, Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use timefly_core::flight::dive::MAX_DEPTH_M;

use crate::application::dive::{DiveState, WaterHere};
use crate::application::schedule::FlySystems;
use crate::application::view::{BedHere, BedObstacles};
use crate::render_origin::RenderOrigin;
use crate::scene::{
    REGION_AMBIENT, REGION_SUN_DIRECTION, RegionCamera, TERRAIN_LAYER, TerrainSun, UnderwaterOnly,
};
use crate::sky::{NightPreview, RegionSky, SkyMaterial, SkyParams, camera_look, regional_sky};
use crate::water::RegionWater;

/// `underwater.wesl`: the surface from below and the specks.
pub const UNDERWATER_SHADER: Handle<Shader> = uuid_handle!("0b0d7c6a-52c9-4f7e-8f43-6a2d4e5b9c10");

/// The disc that stands for the surface reaches this far (m) from the eye: its rim lies so near
/// the horizon, even from the deepest dive, that no hill or tower on the shore shows past it.
pub const SURFACE_RADIUS_M: f32 = 2_500.0;
/// Sides of the disc.
const SURFACE_SIDES: u32 = 32;
/// The disc lies this far (m) under the water's level, so the foam and the leaves that float on
/// it stay hidden above.
const SURFACE_SINK_M: f64 = 0.03;
/// The specks repeat in a box this wide (m) round the eye.
pub const SPECK_BOX_M: f32 = 12.0;
/// How many specks the box holds: fewer on the web.
pub const SPECKS: usize = if cfg!(target_arch = "wasm32") {
    350
} else {
    700
};
/// The eye's place in the water is taken modulo this (m), whole boxes, to keep its precision.
const EYE_WRAP_M: f64 = 256.0 * SPECK_BOX_M as f64;
/// The sun's glare through the surface.
const SUN_GLARE: f32 = 1.2;
/// The light that comes from all round under water, over the air's: water scatters it.
const AMBIENT_GAIN: f32 = 2.5;
/// How far the light under water has turned to the water's own hue at the surface...
const HUE_AT_SURFACE: f32 = 0.35;
/// ...and at [`MAX_DEPTH_M`].
const HUE_AT_DEPTH: f32 = 0.9;

/// The water straight up is this much brighter than level (`UP_GLOW` in `underwater.wesl`).
const UP_GLOW: f32 = 1.8;

/// The sine of the height over level at which the water starts to brighten toward the light above.
/// Whatever stands farther off than the murk lets through (a hull, a pier) has faded to the fog's
/// one colour, and reaches up to the surface no higher than this; behind it the water has that
/// colour too, so it is gone and not a dark outline.
pub fn glow_from(water: &WaterHere) -> f32 {
    (water.depth_m / (0.9 * water.murk.sight_m)).clamp(0.0, 0.6) as f32
}

/// What a material of this module draws.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Reflect)]
pub enum UnderwaterPart {
    Surface,
    Specks,
}

/// `UnderParams` in `underwater.wesl`.
#[derive(ShaderType, Copy, Clone, Debug, Default, PartialEq, Reflect)]
pub struct UnderParams {
    /// x: 0 the surface, 1 the specks; y: the specks' box (m); z: the surface's height in render
    /// space (m); w: the share of the surface's daylight left at the eye.
    pub state: Vec4,
    /// xyz: the eye's place in the water (m), modulo [`EYE_WRAP_M`]; w: [`glow_from`].
    pub eye: Vec4,
    /// rgb: the water's colour in the distance; w: its fog's density (1/m).
    pub fog: Vec4,
    /// The sky over the water, overhead and at the horizon.
    pub zenith: Vec4,
    pub horizon: Vec4,
    /// xyz: direction toward the sun; w: its glare.
    pub sun: Vec4,
}

/// The surface from below or the specks: one uniform.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct UnderwaterMaterial {
    #[uniform(0)]
    pub params: UnderParams,
    pub part: UnderwaterPart,
}

impl UnderwaterMaterial {
    /// The part's material before it is first seen.
    pub fn unseen(part: UnderwaterPart) -> UnderwaterMaterial {
        UnderwaterMaterial {
            params: UnderParams::default(),
            part,
        }
    }
}

impl Material for UnderwaterMaterial {
    fn vertex_shader() -> ShaderRef {
        UNDERWATER_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        UNDERWATER_SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        match self.part {
            UnderwaterPart::Surface => AlphaMode::Opaque,
            UnderwaterPart::Specks => AlphaMode::Blend,
        }
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // The disc is only ever seen from below, the specks always face the eye.
        descriptor.primitive.cull_mode = None;
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
        ])?];
        Ok(())
    }
}

fn mesh_of(positions: Vec<[f32; 3]>, uvs: Vec<[f32; 2]>, indices: Vec<u32>) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

/// The surface's disc, level, round the origin.
pub fn surface_mesh() -> Mesh {
    let mut positions = vec![[0.0; 3]];
    for k in 0..SURFACE_SIDES {
        let (s, c) = (k as f32 / SURFACE_SIDES as f32 * std::f32::consts::TAU).sin_cos();
        positions.push([SURFACE_RADIUS_M * c, 0.0, SURFACE_RADIUS_M * s]);
    }
    let indices = (0..SURFACE_SIDES)
        .flat_map(|k| [0, 1 + k, 1 + (k + 1) % SURFACE_SIDES])
        .collect();
    mesh_of(
        positions,
        vec![[0.0; 2]; 1 + SURFACE_SIDES as usize],
        indices,
    )
}

/// The specks: a quad each, all four corners at the speck's place in the box (0 to 1), told apart
/// by their `UV_0` (−1 to 1), which the shader spreads to face the eye.
pub fn specks_mesh() -> Mesh {
    // Roberts' sequence in three dimensions: evenly spread, never in rows.
    const G: f64 = 1.220_744_084_605_76;
    let steps = [1.0 / G, 1.0 / (G * G), 1.0 / (G * G * G)];
    let (mut positions, mut uvs, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..SPECKS as u32 {
        let at = steps.map(|step| (0.5 + step * f64::from(i)).fract() as f32);
        positions.extend([at; 4]);
        uvs.extend([[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]);
        indices.extend([0, 1, 2, 0, 2, 3].map(|k| 4 * i + k));
    }
    mesh_of(positions, uvs, indices)
}

/// The hue (its largest channel 1) and strength of the light `water` lets through to the nymph.
fn light_in(water: &WaterHere) -> (Vec3, f32) {
    let own = Vec3::from_array(water.murk.colour);
    let own = own / own.max_element().max(1e-4);
    let deep = (water.depth_m / MAX_DEPTH_M).clamp(0.0, 1.0) as f32;
    let hue = Vec3::ONE.lerp(own, HUE_AT_SURFACE + (HUE_AT_DEPTH - HUE_AT_SURFACE) * deep);
    (hue, water.daylight())
}

/// `rgb` as a linear colour.
fn linear_rgb(rgb: Vec3) -> Color {
    Color::linear_rgb(rgb.x, rgb.y, rgb.z)
}

fn falloff(water: &WaterHere) -> FogFalloff {
    FogFalloff::from_visibility_squared(water.murk.sight_m as f32)
}

/// The region camera's fog and ambient light in `water`.
pub fn water_look(water: &WaterHere) -> (DistanceFog, AmbientLight) {
    let (hue, daylight) = light_in(water);
    let fog = DistanceFog {
        color: linear_rgb(water.fog_colour()),
        // No sun glow (its alpha is 0): its red carries the water's level instead, and its
        // exponent the daylight, for the materials that ask (`daylight.wesl`).
        directional_light_color: Color::linear_rgba(water.level_m as f32, 0.0, 0.0, 0.0),
        // Never zero, which says the air.
        directional_light_exponent: -daylight.max(1e-3),
        falloff: falloff(water),
    };
    let ambient = AmbientLight {
        color: linear_rgb(hue),
        brightness: REGION_AMBIENT * AMBIENT_GAIN * daylight,
        ..default()
    };
    (fog, ambient)
}

/// The sky's dome as the water's backdrop: the fog's colour, brighter overhead ([`glow_from`]).
pub fn backdrop(water: &WaterHere, air: SkyParams) -> SkyParams {
    let fog = water.fog_colour().extend(0.0);
    SkyParams {
        zenith: (fog * UP_GLOW).truncate().extend(glow_from(water)),
        horizon: fog,
        sun: air.sun.truncate().extend(0.0),
        sun_color: Vec4::ZERO,
        fog,
        fog_sun: air.fog_sun,
    }
}

/// The uniform of `part` in `water` for an eye at `eye_m` (region-local), under the sky `air`.
pub fn under_params(
    part: UnderwaterPart,
    water: &WaterHere,
    eye_m: DVec3,
    air: &SkyParams,
) -> UnderParams {
    let FogFalloff::ExponentialSquared { density } = falloff(water) else {
        unreachable!("the water's fog is exponential squared");
    };
    let eye = eye_m.map(|v| v.rem_euclid(EYE_WRAP_M)).as_vec3();
    UnderParams {
        state: Vec4::new(
            f32::from(u8::from(part == UnderwaterPart::Specks)),
            SPECK_BOX_M,
            (water.level_m - SURFACE_SINK_M) as f32,
            water.daylight(),
        ),
        eye: eye.extend(glow_from(water)),
        fog: water.fog_colour().extend(density),
        zenith: air.zenith,
        horizon: air.horizon,
        sun: REGION_SUN_DIRECTION
            .normalize()
            .extend(SUN_GLARE * f32::from(u8::from(air.sun_color != Vec4::ZERO))),
    }
}

/// The parts' entities and materials, there for the whole session, hidden above the water.
#[derive(Component, Clone, Debug)]
pub struct UnderwaterScene(Handle<UnderwaterMaterial>);

pub struct UnderwaterPlugin;

impl Plugin for UnderwaterPlugin {
    #[tracing::instrument(name = "UnderwaterPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
        // It imports the shared noise; whichever plugin builds first registers it.
        crate::scene::add_noise_shader(&mut shaders);
        let shader = Shader::from_wesl(
            include_str!("../../assets/shaders/underwater.wesl"),
            "embedded://timefly/underwater.wesl",
        );
        let _ = shaders.insert(UNDERWATER_SHADER.id(), shader);
        app.add_plugins(MaterialPlugin::<UnderwaterMaterial>::default());
        submerged::register(app);
        drowned::register(app);
        add_underwater_systems(app);
    }
}

/// The systems without the render plugin and shader, for headless tests.
pub(crate) fn add_underwater_systems(app: &mut App) {
    app.init_resource::<BedHere>()
        .init_resource::<BedObstacles>()
        .init_resource::<growth::HabitatHere>()
        .init_resource::<looked_into::LookedInto>();
    app.add_systems(Startup, spawn_parts).add_systems(
        Update,
        (
            flood_view,
            draw_parts,
            bed::read_bed,
            bed::lay_stones,
            looked_into::look,
            growth::plant_bed,
            wrecks::lay_wrecks,
            growth::gather_solid,
            animals::stock,
            animals::swim_about,
            canal::dig_channels,
            plunge::show_canal,
            plunge::show_wrecks,
            reveal,
            drowned::drown,
        )
            .chain()
            .after(FlySystems::Apply)
            .after(crate::sky::SkySystems),
    );
    ashore::add_systems(app);
}

fn spawn_parts(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<UnderwaterMaterial>>,
) {
    let parts = [
        (
            "Water surface from below",
            UnderwaterPart::Surface,
            surface_mesh(),
        ),
        ("Specks in the water", UnderwaterPart::Specks, specks_mesh()),
    ];
    for (name, part, mesh) in parts {
        let material = materials.add(UnderwaterMaterial::unseen(part));
        commands.spawn((
            Name::new(name),
            UnderwaterScene(material.clone()),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material),
            Transform::IDENTITY,
            Visibility::Hidden,
            NoFrustumCulling,
            NotShadowCaster,
            RenderLayers::layer(TERRAIN_LAYER),
        ));
    }
}

/// The region's sun as it was in the air, to be put back.
#[derive(Clone, Debug)]
struct InAir {
    sun: Entity,
    illuminance: f32,
    color: Color,
}

/// Turns the region camera's fog, the lights and the sky's dome to the water's while the nymph is
/// under it, hides the water made to be seen from above, and puts the air's look back after.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn flood_view(
    dive: Res<DiveState>,
    sky: Option<Res<RegionSky>>,
    water: Option<Res<RegionWater>>,
    night: Option<Res<NightPreview>>,
    mut in_air: Local<Option<InAir>>,
    mut cameras: Query<(&mut DistanceFog, &mut AmbientLight), With<RegionCamera>>,
    mut suns: Query<(Entity, &mut DirectionalLight), With<TerrainSun>>,
    mut domes: ResMut<Assets<SkyMaterial>>,
    mut visibilities: Query<&mut Visibility>,
) {
    let here = dive.view();
    if here.is_none() && in_air.is_none() {
        return;
    }
    let night = night.is_some();
    if let Some(sky) = &sky {
        let air = regional_sky(sky.era, sky.biome, night);
        let (fog, ambient, params) = match &here {
            Some(water) => {
                let (fog, ambient) = water_look(water);
                (fog, ambient, backdrop(water, air))
            }
            None => {
                let (fog, ambient) = camera_look(sky.era, sky.biome, night);
                (fog, ambient, air)
            }
        };
        for (mut camera_fog, mut camera_ambient) in &mut cameras {
            *camera_fog = fog.clone();
            *camera_ambient = ambient.clone();
        }
        if let Some(mut dome) = domes.get_mut(&sky.material) {
            dome.params = params;
        }
    }
    if let Some(drawn) = water.as_ref().and_then(|w| w.drawn.as_ref())
        && let Ok(mut visibility) = visibilities.get_mut(drawn.entity)
    {
        visibility.set_if_neq(if here.is_some() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    let Ok((sun, mut light)) = suns.single_mut() else {
        *in_air = None;
        return;
    };
    // A sun not dimmed yet (another region's) is remembered as it is.
    if in_air.as_ref().is_none_or(|air| air.sun != sun) {
        *in_air = Some(InAir {
            sun,
            illuminance: light.illuminance,
            color: light.color,
        });
    }
    let air = in_air.as_ref().expect("set above");
    match &here {
        Some(water) => {
            let (hue, daylight) = light_in(water);
            let color = Vec3::from_array(air.color.to_linear().to_f32_array_no_alpha());
            light.illuminance = air.illuminance * daylight;
            light.color = linear_rgb(color * hue);
        }
        None => {
            light.illuminance = air.illuminance;
            light.color = air.color;
            *in_air = None;
        }
    }
}

/// Shows the surface and the specks round the eye while it is under the water.
fn draw_parts(
    dive: Res<DiveState>,
    sky: Option<Res<RegionSky>>,
    night: Option<Res<NightPreview>>,
    origin: Option<Res<RenderOrigin>>,
    eyes: Query<&Transform, With<RegionCamera>>,
    mut materials: ResMut<Assets<UnderwaterMaterial>>,
    mut parts: Query<(&UnderwaterScene, &mut Visibility)>,
) {
    let scene = dive.view().zip(sky).zip(eyes.single().ok());
    for (part, mut visibility) in &mut parts {
        let Some(((water, sky), eye)) = &scene else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let origin = origin.as_deref().copied().unwrap_or_default();
        let air = regional_sky(sky.era, sky.biome, night.is_some());
        if let Some(mut material) = materials.get_mut(&part.0) {
            let eye_m = origin.to_local(eye.translation);
            material.params = under_params(material.part, water, eye_m, &air);
        }
        visibility.set_if_neq(Visibility::Inherited);
    }
}

/// Shows what is drawn only from under the water ([`UnderwaterOnly`]) while the nymph is there.
fn reveal(
    dive: Res<DiveState>,
    mut was: Local<bool>,
    mut parts: Query<(Ref<UnderwaterOnly>, &mut Visibility)>,
) {
    let under = dive.view().is_some();
    let turned = std::mem::replace(&mut *was, under) != under;
    if !turned && !under {
        return;
    }
    for (part, mut visibility) in &mut parts {
        if turned || part.is_added() {
            visibility.set_if_neq(if under {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

#[cfg(test)]
mod tests;
