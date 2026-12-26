//! The far shadow maps, kept between frames ([`hold_cascades`]).
//!
//! Each of the sun's cascades past the first is drawn a little wider than the view needs, and then
//! read for as long as it still covers its slice of the view: its matrices stay as they were drawn
//! with, and the render world leaves its layer of the shadow map alone. It is drawn again once the
//! slice reaches past it, and in turn every so often for what moves or has loaded since.

use bevy::ecs::entity::EntityHashMap;
use bevy::light::cascade::Cascade;
use bevy::light::{CascadeShadowConfig, Cascades, DirectionalLightShadowMap};
use bevy::math::{DVec2, Vec3A};
use bevy::pbr::{LightEntity, ShadowView, ViewLightEntities, ViewShadowBindings};
use bevy::prelude::*;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_resource::TextureId;
use bevy::render::sync_world::MainEntity;
use bevy::render::{Render, RenderApp, RenderSystems};

use super::view::SHADOW_CASCADES;
use crate::render_origin::RenderOrigin;
use crate::scene::{RegionCamera, TerrainSun};

/// The first cascade that is kept (cascade 0 too on WebGL2's single-cascade shadow map).
const FIRST_HELD: usize = if cfg!(all(feature = "webgl", target_arch = "wasm32")) {
    0
} else {
    1
};
/// How much wider and deeper than its slice's own a kept cascade is.
const MARGIN: f32 = 0.25;
/// The frames until each cascade is drawn again although it still covers its slice.
const REFRESHED: [u32; SHADOW_CASCADES] = if cfg!(all(feature = "webgl", target_arch = "wasm32")) {
    [15, 24, 48, 90]
} else {
    [0, 12, 30, 60]
};
/// Shadow map resolution on WebGL2 (1024 vs 2048 cuts shadow-map VRAM and rasterization 4×).
const WEBGL_SHADOW_MAP_SIZE: usize = 1024;
/// How far the sun turns (radians) before its shadows are drawn again.
const SUN_TURN: f32 = 1e-4;

/// Which of a camera's cascades are drawn this frame.
#[derive(Resource, ExtractResource, Clone, Default, Debug)]
#[extract_app(RenderApp)]
pub(super) struct DrawnCascades(EntityHashMap<[bool; SHADOW_CASCADES]>);

/// A cascade as its layer of the shadow map was last drawn.
#[derive(Clone, Debug)]
pub(super) struct Held {
    cascade: Cascade,
    /// Its square's side (m).
    side: f32,
    /// Its near and far planes along the light.
    depth: [f32; 2],
    sun: Quat,
    origin: DVec2,
    /// The slice's own bounds, and the map's side in texels.
    bounds: [f32; 2],
    texels: usize,
    age: u32,
}

impl Held {
    /// A cascade for a slice of the view whose corners lie between `lo` and `hi` along the light's
    /// axes, wider than `side` by the margin.
    fn new(lo: Vec3A, hi: Vec3A, side: f32, sun: Quat, texels: usize) -> Held {
        let side = (side * (1.0 + MARGIN)).ceil();
        let texel = side / texels as f32;
        let snap = |v: f32| (v / texel).floor() * texel;
        let spare = MARGIN * (hi.z - lo.z);
        let [near, far] = [hi.z + spare, lo.z - spare];
        let centre = Vec3::new(snap(0.5 * (lo.x + hi.x)), snap(0.5 * (lo.y + hi.y)), near);
        // As Bevy's `calculate_cascade` does: stable, for whole texels.
        let turn = Mat4::from_quat(sun);
        let cascade_from_world = Mat4::from_translation(-centre) * turn.transpose();
        let clip_from_cascade = Mat4::from_cols(
            Vec4::new(2.0 / side, 0.0, 0.0, 0.0),
            Vec4::new(0.0, 2.0 / side, 0.0, 0.0),
            Vec4::new(0.0, 0.0, (near - far).recip(), 0.0),
            Vec4::new(0.0, 0.0, 1.0, 1.0),
        );
        Held {
            cascade: Cascade {
                world_from_cascade: turn * Mat4::from_translation(centre),
                clip_from_cascade,
                clip_from_world: clip_from_cascade * cascade_from_world,
                texel_size: texel,
            },
            side,
            depth: [near, far],
            sun,
            origin: DVec2::ZERO,
            bounds: [0.0; 2],
            texels,
            age: 0,
        }
    }

    /// Follows the render origin to `origin`.
    fn follow(&mut self, origin: DVec2) {
        let moved = (self.origin - origin).as_vec2();
        if moved == Vec2::ZERO {
            return;
        }
        let moved = Vec3::new(moved.x, 0.0, moved.y);
        let cascade = &mut self.cascade;
        cascade.world_from_cascade = Mat4::from_translation(moved) * cascade.world_from_cascade;
        cascade.clip_from_world *= Mat4::from_translation(-moved);
        let along = (self.sun.inverse() * moved).z;
        self.depth = self.depth.map(|z| z + along);
        self.origin = origin;
    }

    /// Whether it covers the slice between `lo` and `hi`, with a texel to spare.
    fn covers(&self, lo: Vec3A, hi: Vec3A) -> bool {
        let centre = self.sun.inverse() * self.cascade.world_from_cascade.w_axis.truncate();
        let half = 0.5 * self.side - 2.0 * self.cascade.texel_size;
        let [near, far] = self.depth;
        lo.x >= centre.x - half
            && hi.x <= centre.x + half
            && lo.y >= centre.y - half
            && hi.y <= centre.y + half
            && hi.z <= near
            && lo.z >= far
    }
}

pub(super) fn add_held_shadows(app: &mut App) {
    app.init_resource::<DrawnCascades>()
        .add_plugins(ExtractResourcePlugin::<DrawnCascades>::default());
    if cfg!(all(feature = "webgl", target_arch = "wasm32")) {
        app.insert_resource(DirectionalLightShadowMap {
            size: WEBGL_SHADOW_MAP_SIZE,
        });
    } else {
        app.init_resource::<DirectionalLightShadowMap>();
    }
    if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
        render_app.init_resource::<DrawnCascades>().add_systems(
            Render,
            leave_held_layers
                .after(RenderSystems::CreateViews)
                .before(RenderSystems::PrepareResources),
        );
    }
}

/// The angle between two turns that are close to each other: `Quat::angle_between` is off by more
/// than [`SUN_TURN`] there.
fn turned(a: Quat, b: Quat) -> f32 {
    let [a, b] = [Vec4::from(a), Vec4::from(b)];
    2.0 * (a - b).length().min((a + b).length())
}

/// Puts the kept cascades in the place of the frame's own, and says which are to be drawn.
pub(super) fn hold_cascades(
    cameras: Query<(&Projection, &GlobalTransform), With<RegionCamera>>,
    mut suns: Query<(&mut Cascades, &CascadeShadowConfig, &GlobalTransform), With<TerrainSun>>,
    origin: Option<Res<RenderOrigin>>,
    map: Res<DirectionalLightShadowMap>,
    mut drawn: ResMut<DrawnCascades>,
    mut held: Local<EntityHashMap<[Option<Held>; SHADOW_CASCADES]>>,
) {
    drawn.0.clear();
    let origin = origin.map_or(DVec2::ZERO, |origin| origin.origin_m);
    let Ok((mut cascades, config, sun)) = suns.single_mut() else {
        held.clear();
        return;
    };
    let sun = sun.rotation();
    held.retain(|camera, _| cascades.cascades.contains_key(camera));
    for (&camera, cascades) in &mut cascades.cascades {
        let Ok((projection, eye)) = cameras.get(camera) else {
            continue;
        };
        let held = held.entry(camera).or_default();
        let mut draws = [true; SHADOW_CASCADES];
        let light_from_view = Mat4::from_quat(sun).transpose() * eye.to_matrix();
        // Only one a frame is drawn in turn.
        let mut turn_taken = false;
        for i in FIRST_HELD..cascades.len().min(SHADOW_CASCADES) {
            let near_bound = if i == 0 {
                config.minimum_distance
            } else {
                (1.0 - config.overlap_proportion) * config.bounds[i - 1]
            };
            let bounds = [near_bound, config.bounds[i]];
            let corners = projection.get_frustum_corners(-bounds[0], -bounds[1]);
            let (mut lo, mut hi) = (Vec3A::MAX, Vec3A::MIN);
            for corner in corners {
                let p = light_from_view.transform_point3a(corner);
                (lo, hi) = (lo.min(p), hi.max(p));
            }
            if let Some(held) = &mut held[i] {
                held.follow(origin);
            }
            let kept = held[i].as_mut().filter(|held| {
                turned(held.sun, sun) < SUN_TURN
                    && held.bounds == bounds
                    && held.texels == map.size
                    && held.covers(lo, hi)
            });
            if let Some(kept) = kept {
                kept.age += 1;
                let due = kept.age >= REFRESHED[i] && !turn_taken;
                turn_taken |= due;
                if !due {
                    draws[i] = false;
                    cascades[i] = kept.cascade.clone();
                    continue;
                }
            }
            let side = cascades[i].texel_size * map.size as f32;
            let new = Held {
                origin,
                bounds,
                ..Held::new(lo, hi, side, sun, map.size)
            };
            cascades[i] = new.cascade.clone();
            held[i] = Some(new);
        }
        drawn.0.insert(camera, draws);
    }
}

/// A camera's cascades whose layers keep what they hold: those not drawn this frame, in the
/// shadow map `held` from the last one. A new `map` holds nothing yet. A camera without `draws`
/// draws them all, and its map is forgotten.
fn left_alone<T: PartialEq>(
    draws: Option<&[bool; SHADOW_CASCADES]>,
    map: T,
    held: &mut Option<T>,
) -> [bool; SHADOW_CASCADES] {
    let known = held.as_ref() == Some(&map);
    *held = draws.map(|_| map);
    draws
        .filter(|_| known)
        .map_or([false; SHADOW_CASCADES], |draws| draws.map(|drawn| !drawn))
}

/// The cascade a shadow view is of, if it is the sun's.
fn cascade_of(light: &LightEntity) -> Option<usize> {
    match light {
        LightEntity::Directional { cascade_index, .. } => Some(*cascade_index),
        _ => None,
    }
}

/// Without its [`ShadowView`] a cascade's pass is skipped, and its layer keeps what it holds.
fn leave_held_layers(
    drawn: Res<DrawnCascades>,
    views: Query<(&MainEntity, &ViewLightEntities, &ViewShadowBindings)>,
    lights: Query<&LightEntity>,
    mut held: Local<EntityHashMap<Option<TextureId>>>,
    mut commands: Commands,
) {
    for (camera, view_lights, bindings) in &views {
        let camera = camera.id();
        let map = bindings.directional_light_depth_texture.id();
        let left = left_alone(drawn.0.get(&camera), map, held.entry(camera).or_default());
        for &light in &view_lights.lights {
            let cascade = lights.get(light).ok().and_then(cascade_of);
            if cascade.is_some_and(|i| left.get(i) == Some(&true)) {
                commands.entity(light).remove::<ShadowView>();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::light::DirectionalLight;
    use bevy::light::cascade::build_directional_light_cascades;

    use crate::terrain::view::{
        REGION_FAR_M, REGION_FOV_DEG, REGION_NEAR_M, region_cascades, view_ranges,
    };

    struct Scene {
        app: App,
        camera: Entity,
        sun: Entity,
    }

    impl Scene {
        fn new() -> Scene {
            let mut app = App::new();
            app.init_resource::<DirectionalLightShadowMap>()
                .init_resource::<DrawnCascades>()
                .insert_resource(RenderOrigin::default())
                .add_systems(
                    Update,
                    (build_directional_light_cascades, hold_cascades).chain(),
                );
            let lens = PerspectiveProjection {
                fov: REGION_FOV_DEG.to_radians(),
                aspect_ratio: 16.0 / 9.0,
                near: REGION_NEAR_M,
                far: REGION_FAR_M,
                ..default()
            };
            let camera = app
                .world_mut()
                .spawn((
                    Camera::default(),
                    RegionCamera,
                    Projection::Perspective(lens),
                    GlobalTransform::default(),
                ))
                .id();
            let down = -crate::scene::REGION_SUN_DIRECTION.normalize();
            let sun = app
                .world_mut()
                .spawn((
                    TerrainSun,
                    DirectionalLight {
                        shadow_maps_enabled: true,
                        ..default()
                    },
                    region_cascades(&view_ranges(0.0)),
                    Cascades::default(),
                    GlobalTransform::from(Transform::default().looking_to(down, Vec3::Y)),
                ))
                .id();
            Scene { app, camera, sun }
        }

        /// A frame with the camera at `eye`, turned `yaw`; what was drawn and with which cascades.
        fn frame(&mut self, eye: Vec3, yaw: f32) -> ([bool; SHADOW_CASCADES], Vec<Cascade>) {
            let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.25);
            let at = Transform::from_translation(eye).with_rotation(turn);
            let world = self.app.world_mut();
            *world.get_mut(self.camera).unwrap() = GlobalTransform::from(at);
            self.app.update();
            let world = self.app.world();
            let cascades = &world.get::<Cascades>(self.sun).unwrap().cascades[&self.camera];
            (
                world.resource::<DrawnCascades>().0[&self.camera],
                cascades.clone(),
            )
        }

        fn origin(&mut self, x: f64, z: f64) {
            let origin_m = DVec2::new(x, z);
            self.app.insert_resource(RenderOrigin { origin_m });
        }
    }

    const EYE: Vec3 = Vec3::new(120.0, 330.0, -75.0);

    /// Every place of the slice lies in the cascade that is read for it, drawn this frame or not.
    #[test]
    fn a_kept_cascade_always_covers_its_slice() {
        let mut scene = Scene::new();
        assert_eq!(scene.frame(EYE, 0.0).0, [true; SHADOW_CASCADES]);
        let mut drawn = [0; SHADOW_CASCADES];
        for i in 0..600_u16 {
            let i = f32::from(i);
            let eye = EYE + Vec3::new(4.0 * i, 0.0, -3.0 * i);
            let yaw = 0.6 * (i / 90.0).sin();
            let (draws, cascades) = scene.frame(eye, yaw);
            let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.25);
            for (n, cascade) in cascades.iter().enumerate().skip(FIRST_HELD) {
                drawn[n] += u32::from(draws[n]);
                let far = region_cascades(&view_ranges(0.0)).bounds[n];
                let tan = (REGION_FOV_DEG / 2.0).to_radians().tan() * 0.999;
                for [x, y] in [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]] {
                    let ray = Vec3::new(x * tan * 16.0 / 9.0, y * tan, -1.0);
                    let p = cascade
                        .clip_from_world
                        .project_point3(eye + turn * ray * far * 0.999);
                    assert!(p.xy().abs().max_element() <= 1.0, "{n} {i} {p}");
                    assert!((0.0..=1.0).contains(&p.z), "{n} {i} {p}");
                }
            }
        }
        println!("drawn of 600: {drawn:?}");
        assert!(drawn[2] < 120 && drawn[3] < 120, "{drawn:?}");
    }

    #[test]
    fn a_kept_cascade_follows_the_render_origin() {
        let mut scene = Scene::new();
        scene.frame(EYE, 0.3);
        let (_, before) = scene.frame(EYE, 0.3);
        scene.origin(4_687.5, -9_375.0);
        let moved = Vec3::new(-4_687.5, 0.0, 9_375.0);
        let (draws, after) = scene.frame(EYE + moved, 0.3);
        assert_eq!(draws, [true, false, false, false]);
        for n in FIRST_HELD..SHADOW_CASCADES {
            for p in [Vec3::ZERO, Vec3::new(900.0, 40.0, -2_500.0)] {
                let a = before[n].clip_from_world.project_point3(p);
                let b = after[n].clip_from_world.project_point3(p + moved);
                assert!((a - b).abs().max_element() < 1e-4, "{n}: {a} {b}");
            }
        }
    }

    /// A layer is left alone only while the map it was drawn in is still the camera's.
    #[test]
    fn only_a_known_maps_layers_are_left_alone() {
        const ALL_DRAWN: [bool; SHADOW_CASCADES] = [false; SHADOW_CASCADES];
        let draws = Some(&[true, false, true, false]);
        let mut held = None;
        assert_eq!(left_alone(draws, 1, &mut held), ALL_DRAWN);
        assert_eq!(left_alone(draws, 1, &mut held), [false, true, false, true]);
        assert_eq!(left_alone(draws, 2, &mut held), ALL_DRAWN, "a new map");
        assert_eq!(left_alone(draws, 2, &mut held), [false, true, false, true]);
        assert_eq!(left_alone(None, 2, &mut held), ALL_DRAWN);
        assert_eq!(held, None);
        assert_eq!(left_alone(draws, 2, &mut held), ALL_DRAWN, "forgotten");
        let light_entity = Entity::PLACEHOLDER;
        let sun = LightEntity::Directional {
            light_entity,
            cascade_index: 2,
        };
        assert_eq!(cascade_of(&sun), Some(2));
        assert_eq!(cascade_of(&LightEntity::Spot { light_entity }), None);
    }

    /// At rest each is drawn again in turn, never two in one frame.
    #[test]
    fn at_rest_the_far_ones_are_drawn_in_turn() {
        let mut scene = Scene::new();
        scene.frame(EYE, 0.0);
        let mut drawn = [0; SHADOW_CASCADES];
        for _ in 0..240 {
            let (draws, _) = scene.frame(EYE, 0.0);
            assert!(draws[0]);
            assert!(draws[FIRST_HELD..].iter().filter(|d| **d).count() <= 1);
            for (n, draw) in draws.into_iter().enumerate() {
                drawn[n] += u32::from(draw);
            }
        }
        for n in FIRST_HELD..SHADOW_CASCADES {
            let expected = 240 / REFRESHED[n];
            assert!(drawn[n].abs_diff(expected) <= 2, "{n}: {drawn:?}");
        }
    }

    #[test]
    fn cascade_zero_bounds_hold_when_included() {
        let config = region_cascades(&view_ranges(0.0));
        let near = config.minimum_distance;
        let far = config.bounds[0];
        assert!(far > near);
        let lens = PerspectiveProjection {
            fov: REGION_FOV_DEG.to_radians(),
            aspect_ratio: 16.0 / 9.0,
            near: REGION_NEAR_M,
            far: REGION_FAR_M,
            ..default()
        };
        let corners = Projection::Perspective(lens).get_frustum_corners(-near, -far);
        let sun = Quat::from_rotation_x(-0.6);
        let light_from_view = Mat4::from_quat(sun).transpose();
        let (mut lo, mut hi) = (Vec3A::MAX, Vec3A::MIN);
        for c in corners {
            let p = light_from_view.transform_point3a(c);
            (lo, hi) = (lo.min(p), hi.max(p));
        }
        let held = Held::new(lo, hi, (hi.x - lo.x).max(hi.y - lo.y), sun, 2048);
        assert!(held.covers(lo, hi));
    }
}
