//! The player's creature: a dragonfly (M3 design §5.1, M4 Task 12), drawn on its own render
//! layer ([`FLY_LAYER`]) that both the region and the globe cameras see.
//!
//! - **Mesh** ([`mesh`]): a segmented body with compound eyes and legs (opaque) and four
//!   translucent veined wings, generated in code (M4 Task 12). The two parts are separate
//!   entities under the [`Dragonfly`] root so the body draws in the opaque pass and the wings
//!   blend at [`WING_ALPHA`].
//! - **Flap and rim** (`dragonfly.wesl`): the vertex stage turns each wing about its hinge line
//!   (parallel to the body axis, [`WING_HINGE_Y`] above it) by `sin(2π × phase) ×
//!   FLAP_AMPLITUDE_RAD`, the phase stepping [`FLAP_CYCLES_PER_FRAME`] each frame
//!   ([`flap_phase`]) and the hind pair's lagging [`HIND_WING_PHASE`] ([`wing_flap_phase`]); the
//!   wings blur toward [`WING_BLUR_ALPHA`] at full flap speed ([`wing_alpha`]). The fragment
//!   stage draws the wings' veins from their UVs, lights the fly with Bevy's PBR and adds a
//!   subtle rim light ([`RIM_COLOR`], [`RIM_STRENGTH`], [`RIM_POWER`]) so it reads over dark
//!   ground.
//! - **The nymph** ([`nymph`]): under the water the same root shows another body instead
//!   ([`change_shape`]), changed while the froth hides it.
//! - **Pose** ([`FlyPose`]): whichever world is active writes it (the region's
//!   `crate::fly_camera::apply_fly`, the globe's `crate::globe_flight`); [`follow_fly_pose`]
//!   copies it to the root's transform, adding the pitch and the bank. The bank into turns
//!   ([`bank_step`]), the pitch with climbs ([`pitch_step`]) and the idle bob ([`hover_offset`])
//!   are visual only: they never move the flight state.
//! - **Shown** while the region camera is active, or while the globe camera is and the globe
//!   is interactive (not over the loading screen).
//! - **Lit** by exactly one sun in each world: the region's sun shares the region camera's
//!   terrain layer, so only the region's view lists it, and the globe's sun (layer 0) is in
//!   only the globe's view. Bevy keeps a view's directional lights whose layers meet the
//!   view's, and lights every mesh in that view with them.

pub mod mesh;
pub mod nymph;

use bevy::asset::uuid_handle;
use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPlugin,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use timefly_core::flight::dive::{SWIM_MPS, leg_sweep};

use crate::application::dive::DiveState;
use crate::fly_camera::FlySystems;
use crate::globe_flight::GlobeFlightSystems;
use crate::scene::FLY_LAYER;
use crate::scene::RegionCamera;
use crate::scene::{GlobeCamera, GlobeRenderStatus};
pub use mesh::{
    ATTRIBUTE_WING, BODY_UV, WING_HINGE_Y, dragonfly_body_mesh, dragonfly_mesh,
    dragonfly_wings_mesh,
};

/// `dragonfly.wesl`: the wing flap.
pub const DRAGONFLY_SHADER: Handle<Shader> = uuid_handle!("6f2d0f0e-7a4b-4c2e-9d61-3b1f9a0c9e41");

/// How far the wing beat steps each frame (cycles) *(call)*: locked to frames, so it never aliases.
/// A beat in time (25 Hz in M3 Task 4) folds around the frame rate: about 1 Hz at 26 fps, 5 Hz
/// at 30, and held near one place at 50. A step just under half a cycle sweeps the stroke from
/// one side to the other every frame, a fast flutter at any frame rate (12 beats a second at
/// 30 fps, 24 at 60).
pub const FLAP_CYCLES_PER_FRAME: f32 = 0.4;
/// The frame count wraps every this many frames in the flap (`dragonfly.wesl`), a whole number
/// of cycles at [`FLAP_CYCLES_PER_FRAME`], so the stroke runs on across the wrap and `f32` keeps
/// the phase exact.
pub const FLAP_WRAP_FRAMES: u32 = 1_000;
/// The wing beat's amplitude about each wing's hinge, parallel to the body axis (radians).
pub const FLAP_AMPLITUDE_RAD: f32 = 0.6;
/// The hind pair's lag behind the fore pair in the beat (cycles): a quarter, so the two pairs
/// stroke out of phase, as a dragonfly's do.
pub const HIND_WING_PHASE: f32 = 0.25;
/// The wings' opacity at rest: at the ends of the stroke, where they stand still.
pub const WING_ALPHA: f32 = 0.45;
/// The wings' opacity at full flap speed, mid-stroke: a blur ([`wing_alpha`]).
pub const WING_BLUR_ALPHA: f32 = 0.25;
/// How much more opaque the veins are than the membrane around them (`dragonfly.wesl`'s
/// `look.wing.z`; clamped to opaque).
pub const VEIN_OPACITY: f32 = 2.0;
/// The rim light's colour (linear): a pale blue-green, so the fly's outline reads over dark
/// forest *(call)*.
pub const RIM_COLOR: Vec3 = Vec3::new(0.55, 0.9, 1.0);
/// The rim light's strength where the surface is edge-on to the view, in the lit colour's units
/// (sunlit white is about 2.2 there) *(call: subtle)*.
pub const RIM_STRENGTH: f32 = 0.35;
/// The nymph's: just enough to part it from the murk.
pub const NYMPH_RIM_STRENGTH: f32 = 0.06;
/// How tightly the rim hugs the outline: the brightening goes as `(1 − N·V)^power`.
pub const RIM_POWER: f32 = 3.0;
/// Bank (radians) per radian a second of turn *(call)*: the full arrow-key turn (60°/s) banks
/// about 30°.
pub const BANK_PER_YAW_RATE: f32 = 0.5;
/// The bank's smoothing time constant (s).
pub const BANK_SMOOTHING_S: f32 = 0.25;
/// The steepest bank *(call)*.
pub const MAX_BANK_DEG: f32 = 40.0;
/// The steepest pitch, nose up climbing or down diving at the climb keys' full speed *(call)*:
/// a climb fraction of 1 (the vertical speed over the speed the climb keys fly at) pitches
/// this far; a boost or a lift's faster climb is clamped to it.
pub const MAX_PITCH_DEG: f32 = 20.0;
/// The pitch's smoothing time constant (s), the bank's.
pub const PITCH_SMOOTHING_S: f32 = BANK_SMOOTHING_S;
/// The idle bob's frequency (Hz).
pub const HOVER_HZ: f32 = 0.3;
/// The idle bob's amplitude, as a fraction of the fly's drawn scale.
pub const HOVER_AMPLITUDE: f32 = 0.02;
/// How quickly the idle bob fades in once the fly is left alone, and out once it moves (s).
pub const HOVER_EASE_S: f32 = 0.5;

/// Marks the dragonfly's root entity (its body and wings are children).
#[derive(Component, Copy, Clone, Debug, Default)]
pub struct Dragonfly;

/// Where the dragonfly is drawn, written by whichever world is active: its position (the idle
/// bob included; in a region, in render space, `crate::render_origin`), its heading frame (`−z` forward, `+y` up, no bank), its uniform scale (the
/// body length, from `fly_scale`), its pitch (nose up positive) about its right axis and its
/// bank about the body axis. The drawn rotation is `rotation × Rx(pitch_rad) × Rz(bank_rad)`.
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
pub struct FlyPose {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: f32,
    pub bank_rad: f32,
    pub pitch_rad: f32,
}

impl Default for FlyPose {
    fn default() -> Self {
        FlyPose {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: 1.0,
            bank_rad: 0.0,
            pitch_rad: 0.0,
        }
    }
}

impl FlyPose {
    /// The dragonfly root's transform: the pose with the pitch and the bank applied.
    pub fn transform(&self) -> Transform {
        Transform {
            translation: self.translation,
            rotation: self.rotation
                * Quat::from_rotation_x(self.pitch_rad)
                * Quat::from_rotation_z(self.bank_rad),
            scale: Vec3::splat(self.scale),
        }
    }
}

/// The next bank (radians) after `dt_s` seconds turning at `yaw_rate` (rad/s, positive to the
/// left): toward [`BANK_PER_YAW_RATE`] × the rate, within [`MAX_BANK_DEG`], smoothed with
/// [`BANK_SMOOTHING_S`]. A positive bank lifts the right wing (a lean into a left turn).
pub fn bank_step(bank_rad: f32, yaw_rate: f32, dt_s: f32) -> f32 {
    let limit = MAX_BANK_DEG.to_radians();
    let want = if yaw_rate.is_finite() {
        (BANK_PER_YAW_RATE * yaw_rate).clamp(-limit, limit)
    } else {
        0.0
    };
    let dt = if dt_s.is_finite() { dt_s.max(0.0) } else { 0.0 };
    bank_rad + (want - bank_rad) * (1.0 - (-dt / BANK_SMOOTHING_S).exp())
}

/// The next pitch (radians, nose up positive) after `dt_s` seconds climbing at `climb` (the
/// vertical speed over the speed the climb keys fly at: 1 climbing at full speed, −1 descending):
/// toward `climb` × [`MAX_PITCH_DEG`], clamped to it, smoothed with [`PITCH_SMOOTHING_S`], as
/// [`bank_step`] is.
pub fn pitch_step(pitch_rad: f32, climb: f32, dt_s: f32) -> f32 {
    let limit = MAX_PITCH_DEG.to_radians();
    let want = if climb.is_finite() {
        climb.clamp(-1.0, 1.0) * limit
    } else {
        0.0
    };
    let dt = if dt_s.is_finite() { dt_s.max(0.0) } else { 0.0 };
    pitch_rad + (want - pitch_rad) * (1.0 - (-dt / PITCH_SMOOTHING_S).exp())
}

/// The wing beat's phase (cycles, `0..1`) on frame `frame_count` (Bevy's `FrameCount`, the
/// shader's `globals.frame_count`): [`FLAP_CYCLES_PER_FRAME`] a frame, as `dragonfly.wesl`
/// reckons it.
pub fn flap_phase(frame_count: u32) -> f32 {
    ((frame_count % FLAP_WRAP_FRAMES) as f32 * FLAP_CYCLES_PER_FRAME).fract()
}

/// A wing's phase in the beat (cycles, `0..1`) on frame `frame_count`, by its
/// [`ATTRIBUTE_WING`] value `wing`: a fore wing (`1`) beats on [`flap_phase`], a hind wing (`2`)
/// [`HIND_WING_PHASE`] behind it, as `dragonfly.wesl` reckons it.
pub fn wing_flap_phase(frame_count: u32, wing: f32) -> f32 {
    let lag = if wing > 1.5 { HIND_WING_PHASE } else { 0.0 };
    (flap_phase(frame_count) - lag).rem_euclid(1.0)
}

/// A wing's opacity at `phase` in its beat: [`WING_ALPHA`] where it stands still at the ends of
/// the stroke, falling to [`WING_BLUR_ALPHA`] with the stroke's speed (`|cos(2π × phase)|` of
/// full, the flap being `sin(2π × phase)`), a blur at full flap speed mid-stroke.
pub fn wing_alpha(phase: f32) -> f32 {
    let speed = (core::f32::consts::TAU * phase).cos().abs();
    WING_ALPHA + (WING_BLUR_ALPHA - WING_ALPHA) * speed
}

/// The idle bob's height at `t_s` for a fly drawn at `scale`: [`HOVER_AMPLITUDE`] × `scale` at
/// [`HOVER_HZ`].
pub fn hover_offset(t_s: f32, scale: f32) -> f32 {
    HOVER_AMPLITUDE * scale * (core::f32::consts::TAU * HOVER_HZ * t_s).sin()
}

/// The dragonfly's material: `StandardMaterial` lighting with the flapping vertex stage.
pub type DragonflyMaterial = ExtendedMaterial<StandardMaterial, DragonflyExtension>;

/// The flap, rim and wing parameters, as `dragonfly.wesl`'s `DragonflyLook`.
#[derive(Clone, Copy, Debug, ShaderType, Reflect)]
pub struct DragonflyLook {
    /// x: the beat's step (cycles per frame); y: amplitude (radians); z: the hind pair's lag
    /// ([`HIND_WING_PHASE`], cycles); w: the wings' hinge height ([`WING_HINGE_Y`]).
    pub flap: Vec4,
    /// rgb: the rim colour; w: its strength.
    pub rim: Vec4,
    /// x: the rim's power.
    pub rim_shape: Vec4,
    /// x: the blurred over the resting wing alpha ([`WING_BLUR_ALPHA`] / [`WING_ALPHA`]);
    /// z: the veins' opacity over the membrane's ([`VEIN_OPACITY`]).
    pub wing: Vec4,
    /// x: how far the nymph's legs are swept back (0 to 1); y: its abdomen's beat (cycles);
    /// z: that beat's strength (0 to 1); w: how far the dragonfly's wings are folded away (0 to
    /// 1): [`swim_look`].
    pub swim: Vec4,
}

impl Default for DragonflyLook {
    fn default() -> Self {
        DragonflyLook {
            flap: Vec4::new(
                FLAP_CYCLES_PER_FRAME,
                FLAP_AMPLITUDE_RAD,
                HIND_WING_PHASE,
                WING_HINGE_Y,
            ),
            rim: RIM_COLOR.extend(RIM_STRENGTH),
            rim_shape: Vec4::new(RIM_POWER, 0.0, 0.0, 0.0),
            wing: Vec4::new(WING_BLUR_ALPHA / WING_ALPHA, 0.0, VEIN_OPACITY, 0.0),
            swim: Vec4::ZERO,
        }
    }
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct DragonflyExtension {
    #[uniform(100)]
    pub look: DragonflyLook,
}

impl MaterialExtension for DragonflyExtension {
    fn vertex_shader() -> ShaderRef {
        DRAGONFLY_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        DRAGONFLY_SHADER.into()
    }
    // The fly is drawn at a scale that follows the chase distance (kilometres high up), so its
    // shadow would mislead; it sits in no prepass either (the vertex stage needs the wing
    // attribute, which Bevy's prepass shader does not read).
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(5),
            ATTRIBUTE_WING.at_shader_location(8),
        ])?];
        Ok(())
    }
}

/// The body's material: opaque, a little glossy, colour from the vertices.
pub fn body_material() -> DragonflyMaterial {
    DragonflyMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.35,
            metallic: 0.3,
            // Seen from up to tens of kilometres away, fog would wash the fly out.
            fog_enabled: false,
            ..default()
        },
        extension: DragonflyExtension::default(),
    }
}

/// The wings' material: translucent at [`WING_ALPHA`] and seen from both sides.
pub fn wing_material() -> DragonflyMaterial {
    DragonflyMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE.with_alpha(WING_ALPHA),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.2,
            double_sided: true,
            cull_mode: None,
            fog_enabled: false,
            ..default()
        },
        extension: DragonflyExtension::default(),
    }
}

/// The nymph's material: opaque, dull and seen through the water's murk like all else down there.
pub fn nymph_material() -> DragonflyMaterial {
    let look = DragonflyLook::default();
    DragonflyMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.55,
            ..default()
        },
        extension: DragonflyExtension {
            look: DragonflyLook {
                rim: look.rim.truncate().extend(NYMPH_RIM_STRENGTH),
                ..look
            },
        },
    }
}

/// Which of the creature's shapes a part belongs to: the dragonfly in the air or the nymph
/// under the water.
#[derive(Component, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    #[default]
    Dragonfly,
    Nymph,
}

/// What the fly is over a long hold's picture (`crate::cloud`), whatever water it is really
/// in: a nymph paddling, a dragonfly with its wings folded away so far (0 to 1), or nothing to
/// be seen while it is `away`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct FlyGuise {
    pub shape: Shape,
    pub folded: f32,
    pub away: bool,
}

pub struct CreaturePlugin;

impl Plugin for CreaturePlugin {
    #[tracing::instrument(name = "CreaturePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let shader = Shader::from_wesl(
            include_str!("../../assets/shaders/dragonfly.wesl"),
            "embedded://timefly/dragonfly.wesl",
        );
        let _ = app
            .world_mut()
            .resource_mut::<Assets<Shader>>()
            .insert(DRAGONFLY_SHADER.id(), shader);
        app.add_plugins(MaterialPlugin::<DragonflyMaterial>::default())
            .add_systems(Startup, spawn_dragonfly);
        add_creature_systems(app);
    }
}

/// Draws the creature at its [`FlyPose`]; what moves the pose comes before.
#[derive(SystemSet, Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FollowPose;

/// The systems without the render plugin and shader, for headless tests.
pub(crate) fn add_creature_systems(app: &mut App) {
    app.init_resource::<FlyPose>()
        .init_resource::<FlyGuise>()
        .add_systems(
            Update,
            (follow_fly_pose, change_shape, swim_creature)
                .in_set(FollowPose)
                .after(FlySystems::Apply)
                .after(GlobeFlightSystems::Apply),
        );
}

/// Spawns the dragonfly, hidden: a root with the opaque body and the translucent wings, and the
/// nymph it is under the water.
fn spawn_dragonfly(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<DragonflyMaterial>>,
) {
    let layer = RenderLayers::layer(FLY_LAYER);
    let body = (
        Name::new("Dragonfly body"),
        Shape::Dragonfly,
        Mesh3d(meshes.add(dragonfly_body_mesh())),
        MeshMaterial3d(materials.add(body_material())),
        layer.clone(),
        NotShadowCaster,
    );
    let wings = (
        Name::new("Dragonfly wings"),
        Shape::Dragonfly,
        Mesh3d(meshes.add(dragonfly_wings_mesh())),
        MeshMaterial3d(materials.add(wing_material())),
        layer.clone(),
        NotShadowCaster,
    );
    let nymph = (
        Name::new("Nymph"),
        Shape::Nymph,
        Mesh3d(meshes.add(nymph::nymph_mesh())),
        MeshMaterial3d(materials.add(nymph_material())),
        Visibility::Hidden,
        layer.clone(),
        NotShadowCaster,
    );
    commands.spawn((
        Name::new("Dragonfly"),
        Dragonfly,
        Transform::default(),
        Visibility::Hidden,
        layer,
        children![body, wings, nymph],
    ));
}

/// Places the dragonfly at [`FlyPose`] and shows it while a world that flies it is on screen:
/// a region, or the globe once it is interactive.
fn follow_fly_pose(
    pose: Res<FlyPose>,
    regions: Query<&Camera, With<RegionCamera>>,
    globes: Query<&Camera, With<GlobeCamera>>,
    status: Option<Res<GlobeRenderStatus>>,
    mut flies: Query<(&mut Transform, &mut Visibility), With<Dragonfly>>,
) {
    let globe_ready = status.is_none_or(|s| matches!(*s, GlobeRenderStatus::Interactive { .. }));
    let shown =
        regions.iter().any(|c| c.is_active) || (globe_ready && globes.iter().any(|c| c.is_active));
    for (mut transform, mut visibility) in &mut flies {
        let want = pose.transform();
        if *transform != want {
            *transform = want;
        }
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Shows the creature's shape for the side of the water it is on, or for its guise.
fn change_shape(
    dive: Option<Res<DiveState>>,
    guise: Res<FlyGuise>,
    mut parts: Query<(&Shape, &mut Visibility)>,
) {
    let shape = if dive.is_some_and(|d| d.submerged()) {
        Some(Shape::Nymph)
    } else {
        (!guise.away).then_some(guise.shape)
    };
    for (part, mut visibility) in &mut parts {
        visibility.set_if_neq(if Some(*part) == shape {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// The tail's beat while the nymph hangs still, over its beat at full strength.
const IDLE_BEAT: f32 = 0.18;
/// How many times a second the tail beats while the nymph hangs still.
const IDLE_BEAT_HZ: f32 = 0.35;

/// [`DragonflyLook::swim`] for the creature in `dive`, `t_s` into the game: the legs follow the
/// stroke, the tail beats once with each and stirs at rest, and the wings fold as the froth
/// closes.
pub fn swim_look(dive: &DiveState, t_s: f32) -> Vec4 {
    let fold = dive.dive.fold();
    if !dive.submerged() {
        return Vec4::new(0.0, 0.0, 0.0, fold);
    }
    let speed = dive.swim.velocity_mps.length() / SWIM_MPS;
    let strength = IDLE_BEAT + (1.0 - IDLE_BEAT) * speed.min(1.0) as f32;
    let beat = if dive.swim.stroke > 0.0 {
        dive.swim.stroke as f32
    } else {
        (t_s * IDLE_BEAT_HZ).fract()
    };
    Vec4::new(leg_sweep(dive.swim.stroke) as f32, beat, strength, fold)
}

/// How many times a second a nymph in guise kicks its legs, and how hard its tail beats.
const GUISE_KICK_HZ: f32 = 1.1;
const GUISE_BEAT: f32 = 0.7;

/// [`DragonflyLook::swim`] for the creature in `guise`, `t_s` into the game.
fn guise_look(guise: FlyGuise, t_s: f32) -> Vec4 {
    let kick = (t_s * GUISE_KICK_HZ).fract();
    match guise.shape {
        Shape::Dragonfly => Vec4::new(0.0, 0.0, 0.0, guise.folded),
        Shape::Nymph => Vec4::new(leg_sweep(f64::from(kick)) as f32, kick, GUISE_BEAT, 1.0),
    }
}

/// Moves the creature's parts with its swimming. The materials are touched only when that
/// changes them, so nothing is uploaded in the air.
fn swim_creature(
    dive: Option<Res<DiveState>>,
    guise: Res<FlyGuise>,
    time: Option<Res<Time>>,
    parts: Query<&MeshMaterial3d<DragonflyMaterial>, With<Shape>>,
    materials: Option<ResMut<Assets<DragonflyMaterial>>>,
    mut drawn: Local<Vec4>,
) {
    let (Some(dive), Some(mut materials)) = (dive, materials) else {
        return;
    };
    let t_s = time.map_or(0.0, |t| t.elapsed_secs_wrapped());
    let look = if *guise == FlyGuise::default() || dive.submerged() {
        swim_look(&dive, t_s)
    } else {
        guise_look(*guise, t_s)
    };
    if *drawn == look {
        return;
    }
    *drawn = look;
    for part in &parts {
        if let Some(mut material) = materials.get_mut(&part.0) {
            material.extension.look.swim = look;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nymph_paddles_and_the_wings_fold() {
        use timefly_core::flight::dive::{Dive, Swim};
        assert_eq!(swim_look(&DiveState::default(), 3.0), Vec4::ZERO);
        let closed = DiveState {
            dive: Dive::GoingUnder { elapsed_s: 0.39 },
            ..default()
        };
        assert!(swim_look(&closed, 3.0).w > 0.95);
        let at = |stroke, mps| {
            let dive = DiveState {
                dive: Dive::Under { held_s: 0.0 },
                swim: Swim {
                    velocity_mps: bevy::math::DVec3::X * mps,
                    stroke,
                },
                ..default()
            };
            swim_look(&dive, 1.0)
        };
        let (rest, kick) = (at(0.0, 0.0), at(0.3, SWIM_MPS));
        assert_eq!(rest.x, 0.0);
        assert!(kick.x > 0.9 && kick.z > 0.99 && rest.z < 0.2);
    }

    /// The shader turns the legs about the hips the mesh gives them.
    #[test]
    fn the_shader_knows_the_nymphs_hips() {
        let source = include_str!("../../assets/shaders/dragonfly.wesl");
        let [a, b, c] = nymph::hips_z();
        assert!(source.contains(&format!(
            "HIP_Z: vec3<f32> = vec3<f32>({a:.3}, {b:.3}, {c:.3});"
        )));
        assert!(source.contains(&format!("ABDOMEN_Z: f32 = {:.2};", nymph::ABDOMEN_Z[0])));
    }

    #[test]
    fn the_bank_leans_into_turns_and_settles() {
        // Turning left (positive yaw rate) banks left: a positive roll about −z's opposite,
        // `Quat::from_rotation_z`, lifts the right wing.
        let mut bank = 0.0;
        for _ in 0..240 {
            bank = bank_step(bank, TURN_RATE, 1.0 / 60.0);
        }
        let steady = BANK_PER_YAW_RATE * TURN_RATE;
        assert!((bank - steady).abs() < 1e-3, "{bank} vs {steady}");
        assert!(bank_step(0.0, -TURN_RATE, 1.0 / 60.0) < 0.0);
        // Smoothed with a 0.25 s time constant: after one time constant, 1 − 1/e of the way.
        let one_tau = bank_step(0.0, TURN_RATE, BANK_SMOOTHING_S);
        assert!(
            (one_tau / steady - (1.0 - (-1.0f32).exp())).abs() < 1e-3,
            "{one_tau}"
        );
        // A frantic drag never rolls the fly past the limit.
        let wild = bank_step(0.0, 1.0e4, 10.0);
        assert!(wild <= MAX_BANK_DEG.to_radians() + 1e-6, "{wild}");
        // No turn: the bank decays back to level.
        let mut b = steady;
        for _ in 0..240 {
            b = bank_step(b, 0.0, 1.0 / 60.0);
        }
        assert!(b.abs() < 1e-3, "{b}");
    }

    const TURN_RATE: f32 = 1.0;

    #[test]
    fn the_pitch_follows_climbs_and_settles() {
        // Climbing at the climb keys' full speed (a climb fraction of 1) pitches the nose up to
        // the limit; diving, down to it.
        let limit = MAX_PITCH_DEG.to_radians();
        let settle = |climb: f32| {
            let mut p = 0.0;
            for _ in 0..240 {
                p = pitch_step(p, climb, 1.0 / 60.0);
            }
            p
        };
        assert!((settle(1.0) - limit).abs() < 1e-3);
        assert!((settle(-1.0) + limit).abs() < 1e-3);
        assert!((settle(0.5) - 0.5 * limit).abs() < 1e-3);
        // Boosted (4x) or a placement's jump: never past the limit.
        assert!((settle(4.0) - limit).abs() < 1e-3);
        assert!(pitch_step(0.0, 1.0e6, 10.0) <= limit + 1e-6);
        assert!(pitch_step(0.1, f32::NAN, 1.0 / 60.0).is_finite());
        // Smoothed like the bank: one time constant is 1 − 1/e of the way.
        let one_tau = pitch_step(0.0, 1.0, PITCH_SMOOTHING_S);
        assert!((one_tau / limit - (1.0 - (-1.0f32).exp())).abs() < 1e-3);
        // Level flight decays back to level.
        let mut p = limit;
        for _ in 0..240 {
            p = pitch_step(p, 0.0, 1.0 / 60.0);
        }
        assert!(p.abs() < 1e-3, "{p}");
        // Drawn: a positive pitch lifts the nose (−z) about the fly's own right axis, before
        // the bank about the body axis.
        let pose = FlyPose {
            rotation: Quat::from_rotation_y(0.7),
            pitch_rad: 0.3,
            bank_rad: 0.2,
            ..default()
        };
        let nose = pose.transform().rotation * Vec3::NEG_Z;
        assert!((nose.y - 0.3f32.sin()).abs() < 1e-5, "{nose}");
        let flat = Quat::from_rotation_y(0.7) * Vec3::NEG_Z;
        assert!(
            (Vec2::new(nose.x, nose.z).normalize() - Vec2::new(flat.x, flat.z)).length() < 1e-5
        );
    }

    #[test]
    fn the_dragonfly_follows_the_pose_in_either_world() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        add_creature_systems(&mut app);
        let fly = app
            .world_mut()
            .spawn((Dragonfly, Transform::default(), Visibility::Hidden))
            .id();
        let camera = app
            .world_mut()
            .spawn((
                RegionCamera,
                Camera {
                    is_active: false,
                    ..default()
                },
            ))
            .id();
        let pose = FlyPose {
            translation: Vec3::new(10.0, 2_000.0, -30.0),
            rotation: Quat::from_rotation_y(0.4),
            scale: 120.0,
            bank_rad: 0.3,
            pitch_rad: 0.0,
        };
        app.insert_resource(pose);
        app.update();
        let t = *app.world().get::<Transform>(fly).unwrap();
        assert_eq!(t.translation, pose.translation);
        assert_eq!(t.scale, Vec3::splat(120.0));
        // Banked about its own body axis: the heading is kept, the right wing lifts.
        assert!((t.rotation * Vec3::NEG_Z).abs_diff_eq(pose.rotation * Vec3::NEG_Z, 1e-6));
        assert!((t.rotation * Vec3::X).y > 0.2, "{t:?}");
        // Hidden with neither world on screen, shown with the region.
        let visibility = |app: &App| *app.world().get::<Visibility>(fly).unwrap();
        assert_eq!(visibility(&app), Visibility::Hidden);
        app.world_mut().get_mut::<Camera>(camera).unwrap().is_active = true;
        app.update();
        assert_eq!(visibility(&app), Visibility::Inherited);
        // Shown with the globe once it is interactive; not over its loading screen.
        app.world_mut().get_mut::<Camera>(camera).unwrap().is_active = false;
        app.world_mut().spawn((GlobeCamera, Camera::default()));
        app.insert_resource(GlobeRenderStatus::PreparingGpu);
        app.update();
        assert_eq!(visibility(&app), Visibility::Hidden);
        app.insert_resource(GlobeRenderStatus::Interactive { first_frame: 1 });
        app.update();
        assert_eq!(visibility(&app), Visibility::Inherited);
    }

    #[test]
    fn the_rim_light_brightens_the_outline() {
        // A fragment stage of our own adds the rim to Bevy's lit colour, on body and wings.
        assert!(
            matches!(DragonflyExtension::fragment_shader(), ShaderRef::Handle(h) if h == DRAGONFLY_SHADER)
        );
        let look = DragonflyLook::default();
        assert_eq!(look.rim, Vec4::new(0.55, 0.9, 1.0, 0.35));
        assert_eq!(look.rim_shape.x, 3.0);
        let wesl = include_str!("../../assets/shaders/dragonfly.wesl");
        assert!(wesl.contains("@fragment"));
        assert!(wesl.contains("pow(1.0 - facing, look.rim_shape.x) * look.rim.w"));
        assert!(wesl.contains("apply_pbr_lighting(pbr_input)"));
    }

    #[test]
    fn hind_wings_lag_the_fore_wings() {
        use core::f32::consts::TAU;
        assert_eq!(HIND_WING_PHASE, 0.25);
        // The fore pair (wing 1) beats on the flap's own phase, the hind pair (wing 2) a quarter
        // cycle behind it, across the frame count's wrap too.
        for frame in 0..FLAP_WRAP_FRAMES + 10 {
            let fore = wing_flap_phase(frame, 1.0);
            let hind = wing_flap_phase(frame, 2.0);
            assert_eq!(fore, flap_phase(frame), "{frame}");
            assert!((0.0..1.0).contains(&hind), "{frame}: {hind}");
            let lag = (fore - hind).rem_euclid(1.0);
            assert!((lag - HIND_WING_PHASE).abs() < 1e-5, "{frame}: lag {lag}");
            // The hind wings' stroke is the fore wings' a quarter cycle late.
            let late = (TAU * (fore - HIND_WING_PHASE)).sin();
            assert!(((TAU * hind).sin() - late).abs() < 1e-4, "{frame}");
        }
        // With the fore pair at the top of its stroke, the hind pair is level, still rising.
        let hind = (0.25 - HIND_WING_PHASE).rem_euclid(1.0);
        assert!((TAU * hind).sin().abs() < 1e-6 && (TAU * hind).cos() > 0.99);
        // The shader lags the hind wings (wing > 1.5) by the look's `flap.z`.
        assert_eq!(DragonflyLook::default().flap.z, HIND_WING_PHASE);
        let wesl = include_str!("../../assets/shaders/dragonfly.wesl");
        assert!(wesl.contains("let lag = select(0.0, look.flap.z, v.wing > 1.5);"));
        assert!(wesl.contains("let phase = fract(flap_phase() - lag);"));
        assert!(wesl.contains("sin(TAU * phase) * look.flap.y * on_wing * side"));
    }

    #[test]
    fn the_wings_blur_at_full_flap_speed() {
        use core::f32::consts::TAU;
        assert_eq!(WING_BLUR_ALPHA, 0.25);
        // At the ends of the stroke the wing stands still: WING_ALPHA. At its middle it moves at
        // full speed: WING_BLUR_ALPHA.
        for (phase, want) in [
            (0.25, WING_ALPHA),
            (0.75, WING_ALPHA),
            (0.0, WING_BLUR_ALPHA),
            (0.5, WING_BLUR_ALPHA),
        ] {
            assert!((wing_alpha(phase) - want).abs() < 1e-6, "{phase}");
        }
        // Between, it falls with the stroke's speed, |cos(2π × phase)| of full.
        for k in 0..=200 {
            let phase = k as f32 / 200.0;
            let speed = (TAU * phase).cos().abs();
            let want = WING_ALPHA + (WING_BLUR_ALPHA - WING_ALPHA) * speed;
            assert!((wing_alpha(phase) - want).abs() < 1e-5, "{phase}");
        }
        // The shader scales each wing vertex's alpha by the blurred over the resting alpha at
        // that speed, so the wings' material keeps WING_ALPHA as the resting alpha and the body
        // (speed 0) is untouched.
        let look = DragonflyLook::default();
        assert!((look.wing.x - WING_BLUR_ALPHA / WING_ALPHA).abs() < 1e-6);
        let wesl = include_str!("../../assets/shaders/dragonfly.wesl");
        assert!(wesl.contains("let speed = abs(cos(TAU * phase)) * on_wing;"));
        assert!(wesl.contains("v.color.a * mix(1.0, look.wing.x, speed)"));
    }

    #[test]
    fn the_wings_are_veined() {
        // The veins are drawn in the fragment from the wings' UVs, into the base colour before
        // the lighting, so they are lit as the membrane is; antialiased by their screen size.
        let wesl = include_str!("../../assets/shaders/dragonfly.wesl");
        assert!(wesl.contains("@location(2) uv: vec2<f32>"));
        assert!(wesl.contains("fn wing_veins(uv: vec2<f32>) -> f32"));
        assert!(wesl.contains("fwidth(uv)"));
        let veins = wesl
            .find("pbr_input.material.base_color = ")
            .expect("veins");
        let lit = wesl
            .find("apply_pbr_lighting(pbr_input)")
            .expect("lighting");
        assert!(veins < lit, "veins after the lighting");
        // The body's UVs lie outside the wings' [0, 1]², so it draws no veins.
        assert!(BODY_UV.iter().all(|c| !(0.0..=1.0).contains(c)));
    }

    #[test]
    fn the_flap_and_wing_constants_reach_the_shader() {
        let look = DragonflyLook::default();
        assert_eq!(look.flap.x, 0.4);
        assert_eq!(look.flap.y, 0.6);
        assert_eq!(wing_material().base.alpha_mode, AlphaMode::Blend);
        assert_eq!(wing_material().base.base_color.alpha(), 0.45);
        assert_eq!(body_material().base.alpha_mode, AlphaMode::Opaque);
        let wesl = include_str!("../../assets/shaders/dragonfly.wesl");
        // The phase is `flap_phase`'s: the frame count, wrapped, times the step.
        assert!(wesl.contains(&format!(
            "fract(f32(globals.frame_count % {FLAP_WRAP_FRAMES}u) * look.flap.x)"
        )));
        // Each wing turns about the hinge line at WING_HINGE_Y over the body axis.
        assert_eq!(look.flap.w, WING_HINGE_Y);
        assert!(wesl.contains("let hinge = vec3<f32>(0.0, look.flap.w, 0.0);"));
        // Never on time, which aliases (`the_flap_reads_fast_at_every_frame_rate`).
        assert!(!wesl.contains("globals.time"), "the flap reads the clock");
        assert!(wesl.contains("@location(8) wing: f32"));
        // The wrap falls on a whole number of cycles, so the stroke runs on across it.
        let cycles = f64::from(FLAP_WRAP_FRAMES) * f64::from(FLAP_CYCLES_PER_FRAME);
        assert!((cycles - cycles.round()).abs() < 1e-4, "{cycles}");
        let step = flap_phase(0) + 1.0 - flap_phase(FLAP_WRAP_FRAMES - 1);
        assert!((step - FLAP_CYCLES_PER_FRAME).abs() < 1e-4, "{step}");
        assert_eq!(flap_phase(FLAP_WRAP_FRAMES), flap_phase(0));
    }

    /// The beat as seen on screen at `fps`, for a phase rule `phase_at(frame, seconds)`: the
    /// apparent beat (Hz: the median frame-to-frame step, wrapped to the nearest half cycle, ×
    /// `fps`) and the narrowest sweep any five consecutive frames show (the peak-to-peak flap,
    /// in amplitudes, 0 to 2).
    fn seen_beat(phase_at: impl Fn(u32, f32) -> f32, fps: f32) -> (f32, f32) {
        let frames: Vec<f32> = (0..400u32).map(|k| phase_at(k, k as f32 / fps)).collect();
        let mut steps: Vec<f32> = frames
            .windows(2)
            .map(|w| {
                let d = w[1] - w[0];
                (d - d.round()).abs()
            })
            .collect();
        steps.sort_by(f32::total_cmp);
        let apparent_hz = steps[steps.len() / 2] * fps;
        let flaps: Vec<f32> = frames
            .iter()
            .map(|p| (core::f32::consts::TAU * p).sin())
            .collect();
        let sweep = flaps
            .windows(5)
            .map(|w| {
                let max = w.iter().copied().fold(f32::MIN, f32::max);
                let min = w.iter().copied().fold(f32::MAX, f32::min);
                max - min
            })
            .fold(f32::MAX, f32::min);
        (apparent_hz, sweep)
    }

    #[test]
    fn the_flap_reads_fast_at_every_frame_rate() {
        // A real dragonfly's beat, which the M3 Task 4 shader drew in time.
        const REAL_BEAT_HZ: f32 = 25.0;
        let in_time = |_: u32, t: f32| (t * REAL_BEAT_HZ).fract();
        // The measure sees the owner's report in the beat drawn in time: a slow flutter near
        // 26 fps, and the stroke held still at 50.
        let (slow, _) = seen_beat(in_time, 26.0);
        assert!((slow - 1.0).abs() < 0.05, "{slow}");
        let (_, held) = seen_beat(in_time, 50.0);
        assert!(held < 0.01, "{held}");
        // The shader's beat: at every frame rate from 20 to 144 (and the video rates), at least
        // three quarters as fast as the real beat or the fastest the frame rate can show (half
        // the frame rate), whichever is slower, and every five frames sweep most of the stroke.
        let rates = (20..=144)
            .map(|f| f as f32)
            .chain([23.976, 29.97, 47.952, 59.94, 119.88]);
        for fps in rates {
            let (hz, sweep) = seen_beat(|frame, _| flap_phase(frame), fps);
            let fastest = REAL_BEAT_HZ.min(fps / 2.0);
            assert!(
                hz >= 0.75 * fastest,
                "{fps} fps: the beat reads at {hz} Hz, want at least {}",
                0.75 * fastest
            );
            assert!(
                sweep >= 1.2,
                "{fps} fps: five frames sweep only {sweep} amplitudes"
            );
        }
    }

    /// The wings' triangles in the model frame: which side each is on (`±1`, the shader's
    /// `side`), its pair's lag behind the flap (cycles: 0 on a fore wing, [`HIND_WING_PHASE`]
    /// on a hind one, as the shader reads [`ATTRIBUTE_WING`]) and its plane's unit normal, from
    /// the mesh's positions.
    fn wing_faces() -> Vec<(f32, f32, Vec3)> {
        let mesh = dragonfly_wings_mesh();
        let p = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .expect("positions")
            .to_vec();
        let Some(bevy::mesh::VertexAttributeValues::Float32(wing)) = mesh.attribute(ATTRIBUTE_WING)
        else {
            panic!("no wing attribute");
        };
        let indices: Vec<usize> = mesh.indices().expect("indices").iter().collect();
        indices
            .chunks(3)
            .map(|t| {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(p[i]));
                let lag = if wing[t[0]] > 1.5 {
                    HIND_WING_PHASE
                } else {
                    0.0
                };
                (a.x.signum(), lag, (b - a).cross(c - a).normalize())
            })
            .collect()
    }

    /// The least angle (degrees) the wings must show the chase view: the brightest of them at
    /// every point of the stroke, and each of them on average through it.
    const MIN_VIEW_DEG: f32 = 10.0;

    /// Checks the wings are never edge-on to an eye in the direction `behind` from the fly (in
    /// the fly's heading frame: `−z` forward, `+y` up), at every pitch to `pitch_deg` (a full-speed
    /// descent is the steepest, nose down `MAX_PITCH_DEG`), bank, swing of the eye to either side (the
    /// chase eye glides, so in turns it swings a little off behind) and point of the stroke.
    /// `Err` names the first failure.
    fn wings_never_edge_on_from(behind: Vec3, pitch_deg: f32) -> Result<(), String> {
        // The chase eye glides, so in turns it swings a little to either side of behind.
        const SWING_DEG: i32 = 10;
        const STROKE_SAMPLES: usize = 40;
        let least = MIN_VIEW_DEG.to_radians().sin();
        let faces = wing_faces();
        assert!(faces.len() >= 8, "four wings");
        for (side, lag) in [
            (1.0, 0.0),
            (-1.0, 0.0),
            (1.0, HIND_WING_PHASE),
            (-1.0, HIND_WING_PHASE),
        ] {
            assert!(
                faces.iter().any(|f| (f.0, f.1) == (side, lag)),
                "no wing {side} {lag}"
            );
        }
        let degrees = |limit: f32, step: usize| {
            let limit = limit.round() as i32;
            (-limit..=limit)
                .step_by(step)
                .map(|d| (d as f32).to_radians())
        };
        for pitch_rad in degrees(pitch_deg, 2) {
            for bank_rad in degrees(MAX_BANK_DEG, 4) {
                for swing in degrees(SWING_DEG as f32, 5) {
                    let eye = Quat::from_rotation_y(swing) * behind;
                    let drawn = FlyPose {
                        pitch_rad,
                        bank_rad,
                        ..default()
                    }
                    .transform()
                    .rotation;
                    let mut mean = vec![0.0; faces.len()];
                    for k in 0..STROKE_SAMPLES {
                        // `dragonfly.wesl`: each wing turns about the body axis (its hinge line
                        // is parallel to it, so its normal turns the same) by its pair's flap,
                        // mirrored between the sides.
                        let phase = k as f32 / STROKE_SAMPLES as f32;
                        let flap = |lag: f32| {
                            (core::f32::consts::TAU * (phase - lag)).sin() * FLAP_AMPLITUDE_RAD
                        };
                        let seen: Vec<f32> = faces
                            .iter()
                            .map(|&(side, lag, n)| {
                                (drawn * Quat::from_rotation_z(side * flap(lag)) * n)
                                    .dot(eye)
                                    .abs()
                            })
                            .collect();
                        let best = seen.iter().copied().fold(0.0, f32::max);
                        if best < least {
                            return Err(format!(
                                "every wing edge-on: pitch {:.0}°, bank {:.0}°, swing {:.0}°, \
                                 fore flap {:.2}: best {:.1}°",
                                pitch_rad.to_degrees(),
                                bank_rad.to_degrees(),
                                swing.to_degrees(),
                                flap(0.0),
                                best.asin().to_degrees()
                            ));
                        }
                        for (m, s) in mean.iter_mut().zip(&seen) {
                            *m += s / STROKE_SAMPLES as f32;
                        }
                    }
                    // No wing stays edge-on through its stroke either.
                    if let Some((i, m)) = mean.iter().enumerate().find(|(_, m)| **m < least) {
                        return Err(format!(
                            "wing face {i} edge-on through the stroke: pitch {:.0}°, bank \
                             {:.0}°, swing {:.0}°: {:.1}°",
                            pitch_rad.to_degrees(),
                            bank_rad.to_degrees(),
                            swing.to_degrees(),
                            m.asin().to_degrees()
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn the_wings_never_lie_edge_on_to_the_chase_view() {
        use bevy::math::DVec3;
        use timefly_core::flight::altitudes::CHASE_MIN_DISTANCE_M;
        use timefly_core::flight::chase::{
            CHASE_LOWEST_ELEVATION_DEG, CHASE_START_LOOK_DEG, chase_pose,
        };
        // The fly heading −z from the origin; the region's chase eye behind it, raised
        // CHASE_ELEVATION_DEG above its horizon at the start look.
        let chase = chase_pose(
            DVec3::ZERO,
            DVec3::NEG_Z,
            DVec3::Y,
            1_000.0,
            CHASE_START_LOOK_DEG,
            CHASE_MIN_DISTANCE_M,
        );
        if let Err(e) = wings_never_edge_on_from(chase.eye.normalize().as_vec3(), MAX_PITCH_DEG) {
            panic!("region: {e}");
        }
        // A tilt of the view moves the eye too. In level flight the wings show from all of it, the
        // lowest eye included; only a full-speed descent seen with the view tilted up is thinner.
        let mut elevation = CHASE_LOWEST_ELEVATION_DEG as f32;
        while elevation <= 50.0 {
            let (sin, cos) = elevation.to_radians().sin_cos();
            if let Err(e) = wings_never_edge_on_from(Vec3::new(0.0, sin, cos), 0.0) {
                panic!("region, eye {elevation}° up: {e}");
            }
            elevation += 5.0;
        }
    }

    #[test]
    fn the_wings_never_lie_edge_on_to_the_globe_chase_view() {
        use timefly_core::flight::altitudes::GLOBE_MAX_ALTITUDE_KM;
        use timefly_core::flight::chase::{globe_chase_pose, globe_look_offset_range};
        use timefly_core::flight::globe::{GLOBE_MIN_ALTITUDE_KM, GlobeFlight};
        // On the globe the drag raises and lowers the eye itself (in a
        // region too, from CHASE_ELEVATION_DEG): every altitude from the floor to the top, every drag offset
        // across its range there and past it (the pose clamps). The eye's direction from the
        // fly depends only on its elevation, so each whole degree of it is checked once.
        let mut checked = std::collections::BTreeMap::new();
        let (lo, hi) = (GLOBE_MIN_ALTITUDE_KM.ln(), GLOBE_MAX_ALTITUDE_KM.ln());
        for i in 0..=24 {
            let alt = (lo + (hi - lo) * f64::from(i) / 24.0).exp();
            let f = GlobeFlight {
                altitude_km: alt,
                ..GlobeFlight::start(20.0, 30.0)
            };
            let (fwd, up) = (f.heading, f.up());
            let right = fwd.cross(up);
            let (low, high) = globe_look_offset_range(alt);
            for k in -2..=42 {
                let offset = low + (high - low) * f64::from(k) / 40.0;
                let back = globe_chase_pose(&f, offset).eye - f.position_km();
                // In the fly's heading frame.
                let behind = bevy::math::DVec3::new(back.dot(right), back.dot(up), -back.dot(fwd))
                    .normalize()
                    .as_vec3();
                let elevation = behind.y.asin().to_degrees();
                checked
                    .entry(elevation.round() as i32)
                    .or_insert((alt, offset, behind));
            }
        }
        // The whole range, the dragged-low eye included.
        let lowest = *checked.keys().next().unwrap();
        let highest = *checked.keys().next_back().unwrap();
        assert!(
            (lowest as f64 - timefly_core::flight::chase::GLOBE_CHASE_MIN_ELEVATION_DEG).abs()
                <= 0.5,
            "{lowest}"
        );
        assert!(highest >= 45, "{highest}");
        for (elevation, (alt, offset, behind)) in checked {
            if let Err(e) = wings_never_edge_on_from(behind, MAX_PITCH_DEG) {
                panic!("globe, eye {elevation}° up ({alt:.0} km, drag {offset:.1}°): {e}");
            }
        }
    }

    #[test]
    fn the_hover_bobs_at_a_third_of_a_hertz() {
        let scale = 500.0;
        let amp = HOVER_AMPLITUDE * scale;
        let samples: Vec<f32> = (0..400)
            .map(|k| hover_offset(k as f32 / 100.0, scale))
            .collect();
        let max = samples.iter().copied().fold(f32::MIN, f32::max);
        let min = samples.iter().copied().fold(f32::MAX, f32::min);
        assert!((max - amp).abs() < 0.01 * amp, "{max} vs {amp}");
        assert!((min + amp).abs() < 0.01 * amp, "{min} vs {amp}");
        // Periodic at HOVER_HZ.
        let period = 1.0 / HOVER_HZ;
        for t in [0.0, 0.7, 1.9] {
            let a = hover_offset(t, scale);
            let b = hover_offset(t + period, scale);
            assert!((a - b).abs() < 1e-3 * amp, "{a} vs {b}");
        }
    }
}
