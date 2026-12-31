//! The game's people as they are drawn ([`timefly_people`]): their one material, with the
//! textures of their skin, hair and clothes, and their heads, which turn toward the fly.
//!
//! Whatever has someone in it draws their body in [`daylit`] or [`lamplit`] paint, and gives the
//! body a child with [`Face`] for the head: this plugin draws that and turns it.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::transform::TransformSystems;
pub use timefly_materials::people::{Glass, PEOPLE_SHADER, PersonExtension, PersonMaterial};
use timefly_people::{Gaze, Head, Headgear, Look};
use timefly_texgen::logos::logo_layers;
use timefly_texgen::people::people_layers;
use timefly_texgen::{linear_mip, mip_chain};

use crate::application::flight::FlyEye;
use crate::render_origin::{RenderOrigin, add_render_origin};
use crate::scene::{FADES, shade_floor_emissive};
use crate::textures::texture_array;

/// The surfaces of skin, hair and cloth ([`people_layers`]).
pub const PEOPLE_TEXTURES: Handle<Image> =
    bevy::asset::uuid_handle!("5d1f3b8a-90c7-4e62-b4a1-7c2e6f0d9b32");
const DAYLIT: Handle<PersonMaterial> =
    bevy::asset::uuid_handle!("5d1f3b8a-90c7-4e62-b4a1-7c2e6f0d9b33");
const LAMPLIT: Handle<PersonMaterial> =
    bevy::asset::uuid_handle!("5d1f3b8a-90c7-4e62-b4a1-7c2e6f0d9b34");

/// What people are drawn in under the sky.
pub fn daylit() -> MeshMaterial3d<PersonMaterial> {
    MeshMaterial3d(DAYLIT)
}

/// What they are drawn in underground, as bright as the lamps leave them.
pub fn lamplit() -> MeshMaterial3d<PersonMaterial> {
    MeshMaterial3d(LAMPLIT)
}

/// What they are drawn in by lamps and windows whose light is of this colour, 1 as bright as
/// underground.
pub fn lit(light: [f32; 3]) -> PersonMaterial {
    material(light)
}

/// Someone's head on their `body`, to spawn with its paint and layers.
pub fn head_on(body: Entity, head: Head) -> impl Bundle {
    let face = Face::new(head);
    (ChildOf(body), face.place(), face)
}

/// Someone seated or standing in what `parent` draws, their head on their `body`: both in `paint`,
/// and with whatever else is `shared`.
pub fn spawn_person(
    commands: &mut Commands,
    parent: Entity,
    (body, head): (Handle<Mesh>, Head),
    paint: MeshMaterial3d<PersonMaterial>,
    shared: impl Bundle + Clone,
) -> Entity {
    let place = (ChildOf(parent), Transform::default(), Visibility::Inherited);
    let body = (place, Mesh3d(body), paint.clone(), shared.clone());
    let body = commands.spawn(body).id();
    commands.spawn((head_on(body, head), paint, shared));
    body
}

/// Heads this near (m) mind the fly.
const NEAR_M: f32 = 20.0;
/// Heads this near (m) are drawn in full, the others more simply.
const FINE_M: f32 = 10.0;
/// Heads modelled in a frame, at most: a crowd that comes into sight at once takes a few.
const NEW_A_FRAME: usize = 12;
/// Heads whose meshes are kept for the next who looks alike.
const KEPT: usize = 256;

/// Someone's head, a child of their body.
#[derive(Component, Clone, Copy, Debug)]
#[require(Transform, Visibility)]
pub struct Face {
    head: Head,
    gaze: Gaze,
    watching: bool,
    /// Whether the mesh it has is the full one, once it has any.
    drawn: Option<bool>,
}

impl Face {
    pub fn new(head: Head) -> Self {
        Face {
            head,
            gaze: head.mind.rest,
            watching: false,
            drawn: None,
        }
    }

    /// Where the head is on its body, turned as it now is.
    pub fn place(&self) -> Transform {
        let turn = Quat::from_rotation_y(self.head.yaw) * self.gaze.turn();
        Transform::from_translation(self.head.neck)
            .with_rotation(turn)
            .with_scale(Vec3::splat(self.head.size))
    }

    /// `dt` seconds on, with the fly at `fly` in the body's space.
    fn mind(&mut self, fly: Option<Vec3>, dt: f32) {
        let head = &self.head;
        let from_neck = |fly: Vec3| {
            let turned = Quat::from_rotation_y(-head.yaw) * (fly - head.neck);
            turned / head.size
        };
        let wants = fly.and_then(|fly| head.mind.wants(from_neck(fly), self.watching));
        self.watching = wants.is_some();
        self.gaze = self.gaze.toward(wants.unwrap_or(head.mind.rest), dt);
    }
}

pub struct PeoplePlugin;

impl Plugin for PeoplePlugin {
    #[tracing::instrument(name = "PeoplePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        add_render_origin(app);
        paint(app);
        app.add_systems(Update, draw)
            .add_systems(PostUpdate, turn_heads.before(TransformSystems::Propagate));
    }
}

/// The people's shader, textures and materials.
fn paint(app: &mut App) {
    timefly_materials::people::register_person_material(app);
    let world = app.world_mut();
    if let Some(mut shaders) = world.get_resource_mut::<Assets<Shader>>() {
        crate::scene::add_daylight_shader(&mut shaders);
        crate::scene::add_shop_glass_shader(&mut shaders);
        let shader = Shader::from_wesl(
            include_str!("../../timefly/assets/shaders/people.wesl"),
            "embedded://timefly/people.wesl",
        );
        let _ = shaders.insert(PEOPLE_SHADER.id(), shader);
    }
    if let Some(mut images) = world.get_resource_mut::<Assets<Image>>() {
        let _ = images.insert(PEOPLE_TEXTURES.id(), people_texture_array());
    }
    if let Some(mut materials) = world.get_resource_mut::<Assets<PersonMaterial>>() {
        for (handle, lamps) in [(DAYLIT, 0.0), (LAMPLIT, 1.0)] {
            let _ = materials.insert(handle.id(), material([lamps; 3]));
        }
    }
}

/// The array of [`people_layers`] and then [`logo_layers`], with their mips.
pub fn people_texture_array() -> Image {
    let (surfaces, logos) = (people_layers(), logo_layers());
    let layers: Vec<_> = (surfaces.iter().chain(&logos))
        .map(|layer| mip_chain(layer, linear_mip))
        .collect();
    texture_array(&layers, TextureFormat::Rgba8Unorm)
}

/// Where no lamp shines the sun does.
fn material([r, g, b]: [f32; 3]) -> PersonMaterial {
    let floor = shade_floor_emissive(Color::WHITE).red;
    PersonMaterial {
        base: StandardMaterial {
            perceptual_roughness: 0.45,
            reflectance: 0.35,
            alpha_mode: FADES,
            ..default()
        },
        extension: PersonExtension {
            light: Vec4::new(floor, r, g, b),
            surfaces: PEOPLE_TEXTURES,
            glass: Glass::default(),
        },
    }
}

/// Gives each head its mesh, fine or simple as it is near the fly or far from it: those who look
/// alike share one.
fn draw(
    mut commands: Commands,
    fly: FlyEye,
    origin: Res<RenderOrigin>,
    mut faces: Query<(Entity, &mut Face, &GlobalTransform)>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    mut known: Local<HashMap<(Look, Headgear, bool), Handle<Mesh>>>,
) {
    let Some(mut meshes) = meshes else {
        return;
    };
    let fly = fly.spot().map(|spot| origin.to_render(spot.pos_m));
    let mut made = 0;
    for (entity, mut face, at) in &mut faces {
        let near = |fly: Vec3| fly.distance_squared(at.translation()) < FINE_M * FINE_M;
        let fine = fly.is_none_or(near);
        if face.drawn == Some(fine) {
            continue;
        }
        let who = (face.head.look, face.head.worn, fine);
        let mesh = match known.get(&who) {
            Some(mesh) => mesh.clone(),
            None if made == NEW_A_FRAME => continue,
            None => {
                made += 1;
                if known.len() >= KEPT {
                    known.clear();
                }
                let head = &face.head;
                let mesh = meshes.add(if fine { head.mesh() } else { head.far_mesh() });
                known.insert(who, mesh.clone());
                mesh
            }
        };
        face.drawn = Some(fine);
        commands.entity(entity).try_insert(Mesh3d(mesh));
    }
}

/// Turns the heads of those near the fly toward it, and the others' back to what they were doing.
fn turn_heads(
    time: Res<Time<Virtual>>,
    fly: FlyEye,
    origin: Res<RenderOrigin>,
    mut faces: Query<(&mut Face, &mut Transform, &GlobalTransform, &ChildOf)>,
    bodies: Query<&GlobalTransform>,
) {
    let dt = time.delta_secs();
    let fly = fly.spot().map(|spot| origin.to_render(spot.pos_m));
    for (mut face, mut transform, at, body) in &mut faces {
        let near = fly.filter(|fly| fly.distance_squared(at.translation()) < NEAR_M * NEAR_M);
        if near.is_none() && !face.watching && face.gaze.near(face.head.mind.rest) {
            continue;
        }
        let Ok(body) = bodies.get(body.parent()) else {
            continue;
        };
        let fly = near.map(|fly| body.affine().inverse().transform_point3(fly));
        face.mind(fly, dt);
        *transform = face.place();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fly_camera::FlyState;
    use bevy::asset::AssetPlugin;
    use bevy::math::DVec3;
    use std::time::Duration;
    use timefly_core::deep_time::CalendarYear;
    use timefly_people::{Folk, Mind};

    fn head(seed: u64) -> Head {
        let look = Look::new(seed, Folk::everyone(CalendarYear::PRESENT));
        Head {
            mind: Mind {
                rest: Gaze::default(),
                notices_m: 8.0,
            },
            ..Head::new(look, Headgear::BARE, Vec3::new(0.1, 1.4, 0.0), seed)
        }
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((AssetPlugin::default(), TransformPlugin, PeoplePlugin))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<FlyState>();
        app
    }

    fn pass(app: &mut App, frames: usize) {
        for _ in 0..frames {
            let mut time = app.world_mut().resource_mut::<Time<Virtual>>();
            time.advance_by(Duration::from_millis(33));
            app.update();
        }
    }

    /// Wherever the body stands and however it is turned, the head points at the fly.
    #[test]
    fn a_head_turns_to_a_fly_that_comes_and_back_when_it_goes() {
        let mut app = app();
        let body = Transform::from_xyz(40.0, 3.0, -20.0)
            .with_rotation(Quat::from_rotation_y(2.0) * Quat::from_rotation_z(0.2));
        let body = app.world_mut().spawn((body, Visibility::default())).id();
        let face = Face::new(head(5));
        let one = app.world_mut().spawn((face, face.place(), ChildOf(body)));
        let one = one.id();
        let looks = |app: &App| {
            let at = app.world().get::<GlobalTransform>(one).unwrap();
            (at.translation(), at.rotation() * Vec3::X)
        };
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(500.0, 50.0, 0.0);
        pass(&mut app, 5);
        assert!(app.world().get::<Mesh3d>(one).is_some());
        let (at, ahead) = looks(&app);
        // Off its right shoulder, a little above.
        let right = ahead.cross(Vec3::Y).normalize();
        let fly = at + 2.0 * ahead + 2.5 * right + Vec3::Y * 0.6;
        app.world_mut().resource_mut::<FlyState>().pos_m = fly.as_dvec3();
        pass(&mut app, 90);
        let (at, now) = looks(&app);
        let to = (fly - at - Vec3::Y * 0.2).normalize();
        assert!(now.dot(to) > 0.995, "{now} {to}");
        app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(500.0, 50.0, 0.0);
        pass(&mut app, 120);
        assert!(looks(&app).1.dot(ahead) > 0.999);
    }

    #[test]
    fn a_head_is_drawn_simply_from_afar() {
        let mut app = app();
        let face = Face::new(head(3));
        let one = app.world_mut().spawn((face, face.place())).id();
        let heavy = |app: &mut App, x: f64| {
            app.world_mut().resource_mut::<FlyState>().pos_m = DVec3::new(x, 1.0, 0.0);
            pass(app, 2);
            let mesh = app.world().get::<Mesh3d>(one).unwrap();
            let meshes = app.world().resource::<Assets<Mesh>>();
            meshes.get(mesh).unwrap().indices().unwrap().len()
        };
        let [far, near] = [30.0, 2.0].map(|x| heavy(&mut app, x));
        assert!(5 * far < 3 * near, "{far} {near}");
        assert_eq!(heavy(&mut app, 30.0), far);
    }

    #[test]
    fn those_who_look_alike_share_a_mesh() {
        let mut app = app();
        for seed in 0..60 {
            let face = Face::new(head(seed % 20));
            app.world_mut().spawn((face, face.place()));
        }
        pass(&mut app, 4);
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 20);
        let mut drawn = app.world_mut().query::<(&Face, &Mesh3d)>();
        assert_eq!(drawn.iter(app.world()).count(), 60);
    }

    /// The shader's layers are the texture's, in the geometry's codes.
    #[test]
    fn every_surface_has_its_layer() {
        use timefly_people::Surface as Worn;
        use timefly_texgen::people::Surface as Drawn;
        let worn = [
            (Worn::Skin, Drawn::Skin),
            (Worn::Strands, Drawn::Strands),
            (Worn::Curls, Drawn::Curls),
            (Worn::Coils, Drawn::Coils),
            (Worn::Weave, Drawn::Weave),
        ];
        assert_eq!(worn.len(), Drawn::ALL.len());
        for (worn, drawn) in worn {
            assert_eq!(Drawn::ALL[worn.code() as usize - 1], drawn);
        }
        assert_eq!(Worn::Plain.code(), 0.0);
    }
}
