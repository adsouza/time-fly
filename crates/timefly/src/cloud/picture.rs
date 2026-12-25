//! A picture over the transition cloud and under the fly: the hourglass or faucet of a long
//! hold. The UI draws over the whole 3D view, so a picture that is a UI node hides the fly
//! behind it. `ui::notices` instead draws its pictures into an image, says where on the view it
//! goes ([`CloudPicture`]), and this lays it there as one quad (`cloud_picture.wesl`).

use bevy::asset::uuid_handle;
use bevy::camera::CameraProjection;
use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::circle::{self, FlyCircle};
use super::{
    Cloud, CloudMaterial, CloudScene, CloudSystems, DEPTH_PAST_FLY, WorldCamera, WorldCameraFilter,
    fly_hole, fly_view_depth, update_cloud,
};
use crate::creature::{FlyPose, FollowPose};
use crate::fly_camera::FlySystems;
use crate::globe_flight::GlobeFlightSystems;
use crate::scene::CLOUD_LAYER;

const PICTURE_SHADER: Handle<Shader> = uuid_handle!("2f7c3a9e-84d1-4b06-9e5d-c1a70b86f3d2");
/// The quad's view depth over the distance to the fly: past the fly and its wings, short of the
/// cloud ([`DEPTH_PAST_FLY`]).
const PICTURE_PAST_FLY: f32 = 1.1;

/// The picture to lay over the cloud, or none. Its image holds premultiplied colours, as a
/// camera with a clear background leaves them.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct CloudPicture {
    pub image: Option<Handle<Image>>,
    /// Where it goes, in shares of the view: (0, 0) the top left, (1, 1) the bottom right.
    pub area: Rect,
    /// What the fly does round it (`super::circle`).
    pub tour: Tour,
}

/// What the fly does while a picture shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tour {
    /// It flies on in front of it.
    #[default]
    None,
    /// It circles the dive's hourglass.
    Glass,
    /// It plays its part in the faucet's water, whose tap opened so long ago
    /// ([`super::waterworks`]).
    Water { elapsed_s: f32 },
}

impl Tour {
    /// The same tour `s` later.
    pub(super) fn later(self, s: f32) -> Self {
        match self {
            Tour::Water { elapsed_s } => Tour::Water {
                elapsed_s: elapsed_s + s,
            },
            tour => tour,
        }
    }
}

/// `PictureParams` in `cloud_picture.wesl`.
#[derive(ShaderType, Copy, Clone, Debug, Default, PartialEq)]
struct PictureParams {
    area: Vec4,
    fly: Vec4,
    state: Vec4,
    in_front: [Vec4; 2],
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct PictureMaterial {
    #[uniform(0)]
    params: PictureParams,
    #[texture(1)]
    #[sampler(2)]
    image: Handle<Image>,
}

impl Material for PictureMaterial {
    fn vertex_shader() -> ShaderRef {
        PICTURE_SHADER.into()
    }
    fn fragment_shader() -> ShaderRef {
        PICTURE_SHADER.into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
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
        super::draw_in_clip_space(descriptor, layout)
    }
}

/// Marks the picture's quads: the one the fly is in front of, and the one with what is in front
/// of the fly.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
enum PictureQuad {
    Back,
    Front,
}

type Quad = (
    &'static PictureQuad,
    &'static mut Transform,
    &'static mut Visibility,
    &'static MeshMaterial3d<PictureMaterial>,
);

/// Adds the quad, where there is a renderer (`CloudPlugin`).
pub(super) fn add_picture(app: &mut App) {
    let shader = Shader::from_wesl(
        include_str!("../../assets/shaders/cloud_picture.wesl"),
        "embedded://timefly/cloud_picture.wesl",
    );
    let _ = app
        .world_mut()
        .resource_mut::<Assets<Shader>>()
        .insert(PICTURE_SHADER.id(), shader);
    app.add_plugins(MaterialPlugin::<PictureMaterial>::default())
        .init_resource::<CloudPicture>()
        .init_resource::<FlyCircle>()
        .add_systems(
            Update,
            circle::circle_glass
                .after(FlySystems::Apply)
                .after(GlobeFlightSystems::Apply)
                .before(FollowPose),
        )
        .add_systems(
            PostUpdate,
            lay_picture.after(update_cloud).in_set(CloudSystems),
        );
}

/// `area` (shares of the view, down from the top) as a centre and size in NDC.
fn ndc_area(area: Rect) -> Vec4 {
    let (centre, size) = (area.center(), area.size());
    Vec4::new(
        2.0 * centre.x - 1.0,
        1.0 - 2.0 * centre.y,
        2.0 * size.x,
        2.0 * size.y,
    )
}

/// `areas` of the picture's square (shares of its width) as `cloud_picture.wesl` reads them:
/// in the picture's own coordinates, for an `area` of a view `aspect` wide over its height.
fn in_picture(areas: [Rect; 2], area: Rect, aspect: f32) -> [Vec4; 2] {
    let down = area.width() * aspect / area.height().max(1e-6);
    areas.map(|a| Vec4::new(a.min.x, a.min.y * down, a.max.x, a.max.y * down))
}

/// Shows the quads over the active world while there is a picture, with the cloud's own hole for
/// the fly: none in the froth, which covers the fly too. A resumed flight's glass can show with
/// no cloud up, so the hole is then the camera's.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn lay_picture(
    mut commands: Commands,
    picture: Res<CloudPicture>,
    pose: Res<FlyPose>,
    cloud: Res<CloudScene>,
    circle: Res<FlyCircle>,
    clouds: Query<&Visibility, (With<Cloud>, Without<PictureQuad>)>,
    cloud_materials: Res<Assets<CloudMaterial>>,
    cameras: Query<WorldCamera, (WorldCameraFilter, Without<PictureQuad>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<PictureMaterial>>,
    mut quads: Query<Quad, Without<Cloud>>,
) {
    let camera = cameras.iter().filter(|c| c.1.is_active).max_by_key(|c| c.4);
    let (Some(image), Some((_, _, eye, Projection::Perspective(lens), _))) =
        (&picture.image, camera)
    else {
        for (_, _, mut visibility, _) in &mut quads {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let clouded = clouds
        .get(cloud.entity)
        .is_ok_and(|visibility| *visibility != Visibility::Hidden);
    let cloud_hole = cloud_materials
        .get(&cloud.material)
        .filter(|_| clouded)
        .map(|material| material.params.fly);
    let mut fly = cloud_hole
        .unwrap_or_else(|| fly_hole(eye, lens.get_clip_from_view(), &pose, lens.fov, lens.near));
    let depth = match circle.glass_depth() {
        // The fly passes before it and behind it.
        Some(depth) => {
            fly.w = depth;
            depth
        }
        None => {
            fly_view_depth(eye.translation, &pose, lens.fov, lens.near) * PICTURE_PAST_FLY
                / DEPTH_PAST_FLY
        }
    };
    let (in_front, front_depth) = circle
        .in_front()
        .map_or((default(), None), |(areas, depth)| (areas, Some(depth)));
    let params = |quad: PictureQuad, depth: f32, fly: Vec4| PictureParams {
        area: ndc_area(picture.area),
        fly,
        state: Vec4::new(
            depth,
            lens.aspect_ratio,
            f32::from(quad == PictureQuad::Front),
            0.0,
        ),
        in_front: in_picture(in_front, picture.area, lens.aspect_ratio),
    };
    let back = params(PictureQuad::Back, depth, fly);
    let at = |depth: f32| eye.translation + eye.forward() * depth;
    if quads.is_empty() {
        // Both are laid at once, so the front one is ready before the fly first goes behind it.
        for quad in [PictureQuad::Back, PictureQuad::Front] {
            commands.spawn((
                Name::new("Cloud picture"),
                quad,
                Mesh3d(meshes.add(Rectangle::new(1.0, 1.0))),
                MeshMaterial3d(materials.add(PictureMaterial {
                    params: back,
                    image: image.clone(),
                })),
                Transform::from_translation(at(depth)),
                if quad == PictureQuad::Back {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
                NoFrustumCulling,
                RenderLayers::layer(CLOUD_LAYER),
            ));
        }
        return;
    }
    for (quad, mut transform, mut visibility, material) in &mut quads {
        let (depth, params) = match (quad, front_depth) {
            (PictureQuad::Back, _) => (depth, back),
            (PictureQuad::Front, Some(depth)) => {
                (depth, params(*quad, depth, fly.truncate().extend(depth)))
            }
            (PictureQuad::Front, None) => {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            }
        };
        transform.translation = at(depth);
        visibility.set_if_neq(Visibility::Inherited);
        let stale = |m: &PictureMaterial| m.params != params || m.image != *image;
        if materials.get(&material.0).is_some_and(stale)
            && let Some(mut material) = materials.get_mut(&material.0)
        {
            material.params = params;
            material.image = image.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_area_of_the_view_reads_up_from_its_middle() {
        let whole = Rect::new(0.0, 0.0, 1.0, 1.0);
        assert_eq!(ndc_area(whole), Vec4::new(0.0, 0.0, 2.0, 2.0));
        let top_left = Rect::new(0.0, 0.0, 0.5, 0.25);
        assert_eq!(ndc_area(top_left), Vec4::new(-0.5, 0.75, 1.0, 0.5));
    }

    #[test]
    fn the_quad_shows_with_its_picture_only_where_the_fly_leaves_it() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<CloudMaterial>()
            .init_asset::<PictureMaterial>()
            .init_resource::<CloudPicture>()
            .init_resource::<FlyCircle>()
            .insert_resource(FlyPose {
                translation: Vec3::new(0.0, 0.0, -10.0),
                scale: timefly_core::flight::chase::fly_scale(10.0, std::f64::consts::FRAC_PI_4)
                    as f32,
                ..default()
            });
        let material = app
            .world_mut()
            .resource_mut::<Assets<CloudMaterial>>()
            .add(CloudMaterial { params: default() });
        let entity = app.world_mut().spawn((Cloud, Visibility::Hidden)).id();
        app.insert_resource(CloudScene { entity, material })
            .add_systems(Update, lay_picture);
        app.world_mut().spawn((
            Camera::default(),
            crate::scene::GlobeCamera,
            Transform::IDENTITY,
            Projection::Perspective(PerspectiveProjection::default()),
        ));
        let quad = |app: &mut App| {
            app.update();
            let world = app.world_mut();
            let quads: Vec<_> = world
                .query::<(&PictureQuad, &Visibility, &Transform)>()
                .iter(world)
                .filter(|(quad, ..)| **quad == PictureQuad::Back)
                .map(|(_, visibility, at)| (*visibility, -at.translation.z))
                .collect();
            assert!(quads.len() <= 1, "{quads:?}");
            quads.first().copied()
        };
        assert_eq!(quad(&mut app), None);
        app.insert_resource(CloudPicture {
            image: Some(Handle::default()),
            area: Rect::new(0.4, 0.4, 0.6, 0.6),
            tour: Tour::None,
        });
        for _ in 0..2 {
            let (visibility, depth) = quad(&mut app).expect("a picture");
            assert_ne!(visibility, Visibility::Hidden);
            assert!((depth - 10.0 * PICTURE_PAST_FLY).abs() < 1e-3, "{depth}");
        }
        // With no cloud up, the fly still has its hole in the picture.
        let params = |app: &App| {
            let materials = app.world().resource::<Assets<PictureMaterial>>();
            materials.iter().next().unwrap().1.params
        };
        assert!(params(&app).fly.z > 0.0);
        // In the froth, which covers the fly, it has none.
        app.world_mut()
            .entity_mut(entity)
            .insert(Visibility::Inherited);
        quad(&mut app);
        assert_eq!(params(&app).fly, Vec4::ZERO);
        app.insert_resource(CloudPicture::default());
        assert_eq!(quad(&mut app).unwrap().0, Visibility::Hidden);
    }

    #[test]
    fn an_area_in_front_of_the_fly_reads_across_and_down_the_picture() {
        // A picture a tenth of the view wide and half of it high, in a view twice as wide as high.
        let area = Rect::new(0.4, 0.5, 0.5, 1.0);
        let areas = [Rect::new(0.2, 0.5, 0.4, 1.0), Rect::default()];
        let [first, none] = in_picture(areas, area, 2.0);
        assert!(first.distance(Vec4::new(0.2, 0.2, 0.4, 0.4)) < 1e-6);
        assert_eq!(none, Vec4::ZERO);
    }

    #[test]
    fn the_quad_sorts_between_the_cloud_and_the_fly() {
        let order = [1.0, PICTURE_PAST_FLY, DEPTH_PAST_FLY];
        assert!(order.is_sorted_by(|a, b| a < b));
    }
}
