//! Looking glasses that show the room and the dragonfly in it.
//!
//! What an eye sees in a glass is what an eye as far behind it sees through it. So a second
//! camera stands at the eye's image behind the glass and draws the room, its view cut to the
//! glass ([`Through`]), on a picture that then hangs in the glass, left and right changed over.
//!
//! One glass at a time does this, the nearest before the eye; the others are dull. The camera
//! and its picture are gone when no glass is near.

use std::collections::BTreeMap;

use bevy::camera::visibility::RenderLayers;
use bevy::camera::{
    CameraProjection, ClearColorConfig, Exposure, Hdr, RenderTarget, SubCameraView,
};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::image::ImageSampler;
use bevy::light::NotShadowCaster;
use bevy::light::cluster::ClusterConfig;
use bevy::math::{Affine2, DVec3, Vec3A};
use bevy::pbr::DistanceFog;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use timefly_homes::build::Space;
use timefly_homes::furnish::Mirror as Placed;

use super::{Drawing, Homes, Stand};
use crate::render_origin::RenderOrigin;
use crate::scene::{
    FLY_LAYER, HOME_LAYER, REGION_AMBIENT, REGION_EV100, RegionCamera, TERRAIN_LAYER,
};
use timefly_shell::night::Night;

/// A glass farther than this (m) from the eye is dull.
const REACH_M: f32 = 9.0;
/// The picture's longer side (texels).
const SIDE: f32 = if cfg!(target_arch = "wasm32") {
    320.0
} else {
    640.0
};
/// The picture is hung this many frames after its camera first draws: by then the room is on it.
const FRAMES: u32 = 4;
/// Nothing in a glass is farther off than this (m).
const FAR_M: f32 = 60.0;
/// The room's camera is not under the sun, whose light on the dragonfly this stands in for.
const AMBIENT: f32 = 6.0 * REGION_AMBIENT;
/// What is beyond the windows, by day and at night.
const SKY: [Vec3; 2] = [Vec3::new(0.30, 0.46, 0.66), Vec3::new(0.004, 0.007, 0.016)];

/// A looking glass on the wall of an open home.
pub(super) struct Hung {
    pane: Entity,
    /// Its middle, the way it faces and its size (m), in the region.
    middle: DVec3,
    front: Vec3,
    size: Vec2,
    /// Its room, from corner to corner in its building's axes.
    room: [Vec3; 2],
}

impl Hung {
    /// Its middle and the way it faces.
    pub(super) fn place(&self) -> (DVec3, Vec3) {
        (self.middle, self.front)
    }
}

/// The glass that shows something, and what the glasses are made of.
#[derive(Default)]
pub(super) struct Mirror {
    pane: Option<Handle<Mesh>>,
    dull: Option<Handle<StandardMaterial>>,
    live: Option<Live>,
}

struct Live {
    pane: Entity,
    camera: Entity,
    material: Handle<StandardMaterial>,
    frames: u32,
}

impl Mirror {
    /// Hangs a glass in the home whose root is `root`.
    pub(super) fn hang(
        &mut self,
        commands: &mut Commands,
        assets: &mut Drawing,
        root: Entity,
        (stand, placed, space): (Stand, &Placed, &Space),
    ) -> Hung {
        let glass = &placed.glass;
        let front = Vec3::new(glass.front.x, 0.0, glass.front.y);
        let mesh = self
            .pane
            .get_or_insert_with(|| assets.meshes.add(Rectangle::new(1.0, 1.0)))
            .clone();
        let dull = self.dull.get_or_insert_with(|| {
            assets.materials.add(StandardMaterial {
                base_color: Color::srgb(0.68, 0.75, 0.78),
                unlit: true,
                ..default()
            })
        });
        let pane = commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(dull.clone()),
                Transform::from_translation(glass.middle)
                    .looking_to(-front, Vec3::Y)
                    .with_scale(glass.size.extend(1.0)),
                RenderLayers::layer(TERRAIN_LAYER),
                NotShadowCaster,
                ChildOf(root),
            ))
            .id();
        let (plan, y) = (space.plan, space.y);
        Hung {
            pane,
            middle: stand.region(glass.middle),
            front: stand.turn().as_quat() * front,
            size: glass.size,
            room: [
                Vec3::new(plan.lo.x, y[0], plan.lo.y),
                Vec3::new(plan.hi.x, y[1], plan.hi.y),
            ],
        }
    }

    /// Makes every glass dull again and drops the camera and its picture.
    fn dim(&mut self, commands: &mut Commands) {
        if let (Some(live), Some(dull)) = (self.live.take(), &self.dull) {
            commands.entity(live.camera).despawn();
            if let Ok(mut pane) = commands.get_entity(live.pane) {
                pane.try_insert(MeshMaterial3d(dull.clone()));
            }
        }
    }
}

/// The view from an eye before (or behind) a pane through it: a frustum whose sides are the
/// pane's, with nothing nearer than the pane drawn.
#[derive(Clone, Debug, PartialEq)]
struct Through {
    /// The pane's left, right, bottom and top (m) in the view's axes, `near` ahead of the eye.
    sides: [f32; 4],
    near: f32,
}

impl Through {
    /// The part of its view that `corners` (left, right, bottom, top, 0 to 1 from the left and
    /// the bottom) of the picture cover.
    fn matrix(&self, corners: [f32; 4]) -> Mat4 {
        let [l, r, b, t] = self.sides;
        let (l, r) = (l + (r - l) * corners[0], l + (r - l) * corners[1]);
        let (b, t) = (b + (t - b) * corners[2], b + (t - b) * corners[3]);
        // Reversed and without end, as Bevy's own: 1 at the near plane, 0 at infinity.
        Mat4::from_cols(
            Vec4::new(2.0 * self.near / (r - l), 0.0, 0.0, 0.0),
            Vec4::new(0.0, 2.0 * self.near / (t - b), 0.0, 0.0),
            Vec4::new((r + l) / (r - l), (t + b) / (t - b), 0.0, -1.0),
            Vec4::new(0.0, 0.0, self.near, 0.0),
        )
    }
}

impl CameraProjection for Through {
    fn get_clip_from_view(&self) -> Mat4 {
        self.matrix([0.0, 1.0, 0.0, 1.0])
    }

    fn get_clip_from_view_for_sub(&self, sub: &SubCameraView) -> Mat4 {
        let (full, size) = (sub.full_size.as_vec2(), sub.size.as_vec2());
        let (lo, hi) = (sub.offset / full, (sub.offset + size) / full);
        self.matrix([lo.x, hi.x, 1.0 - hi.y, 1.0 - lo.y])
    }

    fn update(&mut self, _: f32, _: f32) {}

    fn far(&self) -> f32 {
        FAR_M
    }

    fn get_frustum_corners(&self, z_near: f32, z_far: f32) -> [Vec3A; 8] {
        let [l, r, b, t] = self.sides;
        let at = |x: f32, y: f32, z: f32| {
            let k = -z / self.near;
            Vec3A::new(x * k, y * k, z)
        };
        let [near, far] =
            [z_near, z_far].map(|z| [at(r, b, z), at(r, t, z), at(l, t, z), at(l, b, z)]);
        [
            near[0], near[1], near[2], near[3], far[0], far[1], far[2], far[3],
        ]
    }
}

/// Where the camera of the pane at `middle`, facing `front`, stands for an eye at `eye`, and what
/// it sees. `None` for an eye behind the pane, or in it.
fn behind(eye: Vec3, middle: Vec3, front: Vec3, size: Vec2) -> Option<(Transform, Through)> {
    let before = (eye - middle).dot(front);
    if before < 0.02 {
        return None;
    }
    let at = Transform::from_translation(eye - 2.0 * before * front).looking_to(front, Vec3::Y);
    let to = middle - at.translation;
    let (x, y) = (to.dot(*at.right()), to.dot(*at.up()));
    // From just past the pane, so that the wall it hangs on does not hide the room.
    let near = before + 0.01;
    let grown = near / before;
    let half = size / 2.0;
    let sides = [x - half.x, x + half.x, y - half.y, y + half.y].map(|s| s * grown);
    Some((at, Through { sides, near }))
}

fn nearest_glass<'a>(
    open: &'a BTreeMap<super::Key, super::Open>,
    origin: &RenderOrigin,
    eye: Vec3,
) -> Option<(f32, &'a Hung, (Transform, Through))> {
    let glasses = open.values().flat_map(|h| {
        let own = h.stand.own(origin.to_local(eye));
        h.glasses.iter().map(move |g| (g, own))
    });
    let mut best: Option<(f32, &Hung, (Transform, Through))> = None;
    for (g, own) in glasses {
        let middle = origin.to_render(g.middle);
        // A glass in another room is seen only through a doorway: those here come first.
        let [lo, hi] = g.room;
        let here = own.cmpge(lo - 0.2).all() && own.cmple(hi + 0.2).all();
        let away = eye.distance(middle) + if here { 0.0 } else { REACH_M / 2.0 };
        if away < REACH_M
            && best.as_ref().is_none_or(|(d, ..)| away < *d)
            && let Some(view) = behind(eye, middle, g.front, g.size)
        {
            best = Some((away, g, view));
        }
    }
    best
}

/// Has the glass nearest before the eye show its room.
pub(super) fn reflect(
    mut commands: Commands,
    mut assets: Drawing,
    origin: Res<RenderOrigin>,
    night: Option<Res<Night>>,
    eyes: Query<(&Transform, &Camera), With<RegionCamera>>,
    mut homes: ResMut<Homes>,
) {
    let eye = eyes
        .iter()
        .find(|(_, c)| c.is_active)
        .map(|(t, _)| t.translation);
    let homes = &mut *homes;
    let seen = eye.and_then(|eye| nearest_glass(&homes.open, &origin, eye));
    let mirror = &mut homes.mirror;
    let Some((_, glass, (at, view))) = seen else {
        mirror.dim(&mut commands);
        return;
    };
    if mirror.live.as_ref().is_some_and(|l| l.pane != glass.pane) {
        mirror.dim(&mut commands);
    }
    let Some(live) = &mut mirror.live else {
        let night = night.map_or(0.0, |n| n.0);
        mirror.live = Some(light(&mut commands, &mut assets, glass, (at, view), night));
        return;
    };
    commands
        .entity(live.camera)
        .insert((at, Projection::custom(view)));
    live.frames += 1;
    if live.frames == FRAMES {
        commands
            .entity(live.pane)
            .try_insert(MeshMaterial3d(live.material.clone()));
    }
}

/// How a glass's camera draws the room.
fn lens() -> impl Bundle {
    (
        Hdr,
        Msaa::Off,
        Tonemapping::None,
        ClusterConfig::None,
        Exposure {
            ev100: REGION_EV100,
        },
        AmbientLight {
            brightness: AMBIENT,
            ..default()
        },
        // The people's shader asks the fog how deep under water it is (`daylight.wesl`), and does
        // not compile for a camera without any: this one is too thin to be seen.
        DistanceFog {
            color: Color::NONE,
            ..default()
        },
        RenderLayers::from_layers(&[HOME_LAYER, FLY_LAYER]),
    )
}

/// The camera of `glass`, its picture and the pane's paint.
fn light(
    commands: &mut Commands,
    assets: &mut Drawing,
    glass: &Hung,
    (at, view): (Transform, Through),
    night: f32,
) -> Live {
    let texels = (glass.size * SIDE / glass.size.max_element())
        .as_uvec2()
        .max(UVec2::splat(16));
    // As bright as the room is, whatever that is: the region's camera shows it on the pane, and
    // sets its exposure and its colours once.
    let format = TextureFormat::Rgba16Float;
    let mut picture = Image::new_target_texture(texels.x, texels.y, format, None);
    picture.sampler = ImageSampler::linear();
    let picture = assets.images.add(picture);
    let [x, y, z] = SKY[0].lerp(SKY[1], night).to_array();
    let camera = commands
        .spawn((
            Name::new("Looking glass"),
            Camera3d::default(),
            Camera {
                // Before the region's.
                order: -1,
                clear_color: ClearColorConfig::Custom(Color::linear_rgb(x, y, z)),
                ..default()
            },
            RenderTarget::Image(picture.clone().into()),
            lens(),
            at,
            Projection::custom(view),
        ))
        .id();
    Live {
        pane: glass.pane,
        camera,
        material: assets.materials.add(StandardMaterial {
            // Silvered glass gives back a little less than it gets, the greens best.
            base_color: Color::linear_rgb(0.88, 0.92, 0.9),
            base_color_texture: Some(picture),
            // The picture is seen from behind the pane.
            uv_transform: Affine2::from_scale_angle_translation(Vec2::new(-1.0, 1.0), 0.0, Vec2::X),
            unlit: true,
            ..default()
        }),
        frames: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A thing in the room is drawn where a ray from the eye meets the glass and is thrown back
    /// to it.
    #[test]
    fn a_glass_shows_each_thing_where_it_throws_the_eyes_ray_back() {
        let (middle, size) = (Vec3::new(2.0, 1.5, -1.0), Vec2::new(0.6, 0.8));
        let front = Vec3::new(0.6, 0.0, 0.8);
        let across = front.cross(Vec3::Y);
        let eye = middle + front * 1.4 + across * 0.5 + Vec3::Y * 0.3;
        let (at, view) = behind(eye, middle, front, size).unwrap();
        for spot in [Vec2::ZERO, Vec2::new(0.21, -0.3), Vec2::new(-0.29, 0.38)] {
            let on = middle + across * spot.x + Vec3::Y * spot.y;
            let ray = (on - eye).normalize();
            let thrown = ray - 2.0 * ray.dot(front) * front;
            let seen = on + thrown * 2.5;
            let clip = view.get_clip_from_view() * at.to_matrix().inverse() * seen.extend(1.0);
            let ndc = clip.truncate() / clip.w;
            assert!((0.0..1.0).contains(&ndc.z), "{ndc}");
            let want = spot / size * 2.0;
            // `across` is to the right of the camera behind the glass.
            assert!((ndc.truncate() - want).length() < 1e-4, "{ndc} {want}");
        }
        // The wall behind the glass is not drawn, nor is there a view from behind it.
        let wall = view.get_clip_from_view()
            * at.to_matrix().inverse()
            * (middle - front * 0.03).extend(1.0);
        assert!(wall.z > wall.w);
        assert!(behind(middle - front, middle, front, size).is_none());
    }

    /// Without a fog the people at home break the globe's and the region's pictures once a glass
    /// shows them; one that is seen, or that says it is water, would change the room.
    #[test]
    fn a_glass_has_a_fog_that_is_not_seen() {
        let mut world = World::new();
        let camera = world.spawn(lens());
        let fog = camera.get::<DistanceFog>().expect("a fog");
        assert_eq!(fog.color.alpha(), 0.0);
        assert!(fog.directional_light_exponent >= 0.0);
        assert_eq!(fog.directional_light_color.alpha(), 0.0);
    }

    #[test]
    fn a_part_of_the_view_is_that_part_of_the_picture() {
        let view = Through {
            sides: [-0.1, 0.5, -0.3, 0.2],
            near: 0.4,
        };
        let whole = view.get_clip_from_view_for_sub(&SubCameraView {
            full_size: UVec2::new(64, 32),
            offset: Vec2::ZERO,
            size: UVec2::new(64, 32),
        });
        assert!(whole.abs_diff_eq(view.get_clip_from_view(), 1e-6));
    }

    #[test]
    fn reflect_lights_switches_and_dims_looking_glasses() {
        use bevy::asset::AssetPlugin;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<super::super::FirelightMaterial>()
            .init_asset::<super::super::PersonMaterial>()
            .init_resource::<super::super::Patterns>()
            .insert_resource(RenderOrigin::default())
            .insert_resource(Night(0.5))
            .add_systems(Update, reflect);

        let dull: Handle<StandardMaterial> = Handle::default();
        let pane_a = app.world_mut().spawn(MeshMaterial3d(dull.clone())).id();
        let pane_b = app.world_mut().spawn(MeshMaterial3d(dull.clone())).id();
        let glass_a = Hung {
            pane: pane_a,
            middle: DVec3::new(0.0, 1.5, -2.0),
            front: Vec3::Z,
            size: Vec2::new(0.8, 1.2),
            room: [Vec3::splat(-5.0), Vec3::splat(5.0)],
        };
        let glass_b = Hung {
            pane: pane_b,
            middle: DVec3::new(3.0, 1.5, -2.0),
            front: Vec3::Z,
            size: Vec2::new(0.8, 1.2),
            room: [Vec3::new(2.0, -5.0, -5.0), Vec3::new(5.0, 5.0, 5.0)],
        };
        let root = app.world_mut().spawn_empty().id();
        let open = super::super::Open {
            stand: super::super::Stand {
                foot: DVec3::ZERO,
                yaw: 0.0,
            },
            half: bevy::math::DVec2::splat(5.0),
            height_m: 4.0,
            tile: root,
            drawn: super::super::Drawn::Built {
                cut: Handle::default(),
                whole: Handle::default(),
            },
            root,
            rooms: Vec::new(),
            own: Vec::new(),
            outer: Vec::new(),
            inner: Vec::new(),
            glasses: vec![glass_a, glass_b],
            night: 0.0,
            opens_m: 20.0,
            shops: Vec::new(),
        };
        let mut homes = Homes::default();
        homes.mirror.dull = Some(dull);
        homes.open.insert(
            (
                timefly_settlement::tiles::SettlementTileKey::containing(bevy::math::DVec2::ZERO),
                super::super::Slot::Built(0),
            ),
            open,
        );
        app.insert_resource(homes);
        let eye = app
            .world_mut()
            .spawn((
                RegionCamera,
                Camera::default(),
                Transform::from_xyz(0.0, 1.5, 0.0),
            ))
            .id();

        // Light glass A and step through FRAMES + 1 so live.material swaps onto pane_a.
        for _ in 0..=FRAMES + 1 {
            app.update();
        }
        assert!(app.world().resource::<Homes>().mirror.live.is_some());

        // Move in front of glass B -> dims A and lights B.
        app.world_mut()
            .entity_mut(eye)
            .insert(Transform::from_xyz(3.0, 1.5, 0.0));
        app.update();
        assert!(app.world().resource::<Homes>().mirror.live.is_some());
        assert_eq!(
            app.world()
                .resource::<Homes>()
                .mirror
                .live
                .as_ref()
                .unwrap()
                .pane,
            pane_b
        );

        // Move far behind all glasses -> dims B.
        app.world_mut()
            .entity_mut(eye)
            .insert(Transform::from_xyz(0.0, 1.5, -50.0));
        app.update();
        assert!(app.world().resource::<Homes>().mirror.live.is_none());
    }
}
