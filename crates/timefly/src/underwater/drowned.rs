//! The region's plain things seen from under the water: ships' hulls, bridge piers, the columns of
//! elevated roads. In the air they are `StandardMaterial`s, which know nothing of the water, so
//! while the nymph is below those that reach into it near by wear a [`DrownedMaterial`] made from
//! their own instead: weed and silt grow on them, the ripples' light plays over them, and their
//! shade floor sinks with the daylight. Each gets its own back when the nymph comes up, behind
//! the froth both times.

use std::collections::HashMap;

use bevy::asset::uuid_handle;
use bevy::camera::primitives::Aabb;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use crate::application::dive::DiveState;
use crate::scene::RegionCamera;

pub const DROWNED_SHADER: Handle<Shader> = uuid_handle!("0b0d7c6a-52c9-4f7e-8f43-6a2d4e5b9c12");

pub type DrownedMaterial = ExtendedMaterial<StandardMaterial, DrownedExtension>;

/// `DrownedLook` in `drowned.wesl`.
#[derive(ShaderType, Copy, Clone, Debug, PartialEq, Reflect)]
pub struct DrownedLook {
    /// x: how much of the growth it takes.
    pub growth: Vec4,
}

impl Default for DrownedLook {
    fn default() -> Self {
        DrownedLook { growth: Vec4::X }
    }
}

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug, Default)]
pub struct DrownedExtension {
    #[uniform(100)]
    pub look: DrownedLook,
}

impl MaterialExtension for DrownedExtension {
    fn fragment_shader() -> ShaderRef {
        DROWNED_SHADER.into()
    }

    // The region camera's prepass is the plants'.
    fn enable_prepass() -> bool {
        false
    }
}

/// `dry` as it looks under water.
pub fn drowned_material(dry: &StandardMaterial) -> DrownedMaterial {
    DrownedMaterial {
        base: dry.clone(),
        extension: DrownedExtension::default(),
    }
}

/// Things farther than this (m) from the eye are left as they are: past the clearest sight.
const REACH_M: f32 = 110.0;
/// How often (s) the things round the nymph are looked over again.
const EVERY_S: f32 = 0.25;

/// What a drowned thing wears in the air.
#[derive(Component, Clone, Debug)]
pub(super) struct Dry(Handle<StandardMaterial>);

/// The drowned materials in use, by the plain ones they stand for.
#[derive(Default)]
pub(super) struct Wardrobe {
    drowned: HashMap<AssetId<StandardMaterial>, Handle<DrownedMaterial>>,
    since_s: f32,
}

/// Whether the box `aabb` placed at `at` reaches under `level` (render space, m) within reach of
/// `eye`.
fn reaches_in(aabb: &Aabb, at: &GlobalTransform, level: f32, eye: Vec3) -> bool {
    let centre = at.transform_point(aabb.center.into());
    let half = at.affine().matrix3.abs() * aabb.half_extents;
    let nearest = eye.clamp(centre - Vec3::from(half), centre + Vec3::from(half));
    centre.y - half.y < level && nearest.distance_squared(eye) < REACH_M * REACH_M
}

type DryQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static MeshMaterial3d<StandardMaterial>,
        &'static Aabb,
        &'static GlobalTransform,
        &'static InheritedVisibility,
    ),
    Without<Dry>,
>;

/// Changes the plain things round the nymph into their drowned selves, and back.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn drown(
    mut commands: Commands,
    dive: Res<DiveState>,
    time: Res<Time>,
    dry_materials: Res<Assets<StandardMaterial>>,
    mut materials: ResMut<Assets<DrownedMaterial>>,
    eyes: Query<&GlobalTransform, With<RegionCamera>>,
    plain: DryQuery,
    changed: Query<(Entity, &Dry)>,
    mut wardrobe: Local<Wardrobe>,
) {
    let Some((water, eye)) = dive.view().zip(eyes.single().ok()) else {
        for (entity, dry) in &changed {
            commands
                .entity(entity)
                .try_remove::<(Dry, MeshMaterial3d<DrownedMaterial>)>()
                .try_insert(MeshMaterial3d(dry.0.clone()));
        }
        *wardrobe = Wardrobe::default();
        return;
    };
    wardrobe.since_s -= time.delta_secs();
    if wardrobe.since_s > 0.0 {
        return;
    }
    wardrobe.since_s = EVERY_S;
    let (level, eye) = (water.level_m as f32, eye.translation());
    for (entity, material, aabb, at, seen) in &plain {
        if !seen.get() || !reaches_in(aabb, at, level, eye) {
            continue;
        }
        let drowned = match wardrobe.drowned.get(&material.id()) {
            Some(drowned) => drowned.clone(),
            None => {
                // Smoke, foam and glass stay themselves.
                let Some(dry) = dry_materials
                    .get(&material.0)
                    .filter(|m| matches!(m.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_)))
                else {
                    continue;
                };
                let drowned = materials.add(drowned_material(dry));
                wardrobe.drowned.insert(material.id(), drowned.clone());
                drowned
            }
        };
        commands
            .entity(entity)
            .try_remove::<MeshMaterial3d<StandardMaterial>>()
            .try_insert((Dry(material.0.clone()), MeshMaterial3d(drowned)));
    }
}

/// The shader and the material's render plugin.
pub(super) fn register(app: &mut App) {
    let shader = Shader::from_wesl(
        include_str!("../../assets/shaders/drowned.wesl"),
        "embedded://timefly/drowned.wesl",
    );
    let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
    crate::scene::add_growth_shader(&mut shaders);
    let _ = shaders.insert(DROWNED_SHADER.id(), shader);
    app.add_plugins(MaterialPlugin::<DrownedMaterial>::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_reaches_the_water_near_by_is_drowned() {
        let pier = Aabb::from_min_max(Vec3::new(-2.0, -40.0, -2.0), Vec3::new(2.0, 10.0, 2.0));
        let at = |x: f32, y: f32| GlobalTransform::from_translation(Vec3::new(x, y, 0.0));
        let eye = Vec3::new(0.0, -3.0, 0.0);
        assert!(reaches_in(&pier, &at(20.0, 0.0), 0.0, eye));
        assert!(!reaches_in(&pier, &at(500.0, 0.0), 0.0, eye), "far off");
        assert!(
            !reaches_in(&pier, &at(20.0, 45.0), 0.0, eye),
            "above the water"
        );
        // A long hull whose middle is far away still comes near.
        let hull = Aabb::from_min_max(Vec3::new(-150.0, -9.0, -20.0), Vec3::new(150.0, 9.0, 20.0));
        assert!(reaches_in(&hull, &at(180.0, 0.0), 0.0, eye));
    }

    #[test]
    fn things_change_under_water_and_change_back() {
        use timefly_core::flight::dive::{Column, Dive, Water};

        use crate::application::dive::WaterHere;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<StandardMaterial>()
            .init_asset::<DrownedMaterial>()
            .init_resource::<DiveState>()
            .add_systems(Update, drown);
        let mut plain = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        let stone = plain.add(StandardMaterial::default());
        let smoke = plain.add(StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        app.world_mut()
            .spawn((RegionCamera, GlobalTransform::from_xyz(0.0, -2.0, 0.0)));
        let thing = |app: &mut App, material: &Handle<StandardMaterial>| {
            let mut entity = app.world_mut().spawn((
                MeshMaterial3d(material.clone()),
                Aabb::from_min_max(Vec3::splat(-4.0), Vec3::splat(4.0)),
                GlobalTransform::from_xyz(10.0, 0.0, 0.0),
                InheritedVisibility::VISIBLE,
            ));
            entity.insert(InheritedVisibility::VISIBLE).id()
        };
        let (pier, puff) = (thing(&mut app, &stone), thing(&mut app, &smoke));
        let drowned = |app: &App, e| {
            app.world()
                .get::<MeshMaterial3d<DrownedMaterial>>(e)
                .is_some()
        };
        app.update();
        assert!(!drowned(&app, pier), "dry in the air");
        let column = Column {
            bed_m: -10.0,
            level_m: 0.0,
        };
        *app.world_mut().resource_mut::<DiveState>() = DiveState {
            dive: Dive::Under { held_s: 0.0 },
            water: Some(WaterHere::new(column, Water::Sea, -2.0)),
            ..default()
        };
        app.update();
        assert!(drowned(&app, pier) && !drowned(&app, puff));
        assert!(
            app.world()
                .get::<MeshMaterial3d<StandardMaterial>>(pier)
                .is_none()
        );
        *app.world_mut().resource_mut::<DiveState>() = DiveState::default();
        app.update();
        let back = app.world().get::<MeshMaterial3d<StandardMaterial>>(pier);
        assert_eq!(back.map(|m| &m.0), Some(&stone));
        assert!(!drowned(&app, pier));
    }
}
