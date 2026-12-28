//! Playground swings in motion ([`timefly_geom::swings`]): whatever has swings hung in it, a city's
//! playground or a landmark, carries [`Swings`], and each seat is drawn as its child with the
//! child on it. Few designs of seat and child exist, so the swings share their meshes.

use std::collections::HashMap;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::prelude::*;
use timefly_geom::swings::{Design, Swing};

use crate::scene::{TERRAIN_LAYER, shade_floor_emissive};

/// How far off (m) the seats are drawn: a child is a few pixels tall there.
const DRAWN_M: f32 = 250.0;

/// The seats hung in this entity, in its own space.
#[derive(Component, Default)]
pub struct Swings(pub Vec<Swing>);

/// A seat with its chains and the child on it.
#[derive(Component)]
struct Hung(Swing);

/// The child's lower legs, which bend at the knees.
#[derive(Component)]
struct Shins(Swing);

/// One design's meshes: the seat with its child, and the lower legs with where the knees are.
type Meshes = (Handle<Mesh>, Option<(Handle<Mesh>, Vec3)>);

/// The meshes of the designs seen so far, and the one material.
#[derive(Default)]
struct Drawn {
    designs: HashMap<Design, Meshes>,
    paint: Option<Handle<StandardMaterial>>,
}

pub struct SwingsPlugin;

impl Plugin for SwingsPlugin {
    #[tracing::instrument(name = "SwingsPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(Update, hang).add_systems(
            PostUpdate,
            swing.before(bevy::transform::TransformSystems::Propagate),
        );
    }
}

/// Draws the seats of what was put up since the last frame.
fn hang(
    mut commands: Commands,
    new: Query<(Entity, &Swings), Added<Swings>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut drawn: Local<Drawn>,
) {
    for (parent, swings) in &new {
        let paint = drawn.paint.get_or_insert_with(|| {
            // Painted by the vertices; the shade's floor is a middling grey's.
            materials.add(StandardMaterial {
                emissive: shade_floor_emissive(Color::srgb(0.45, 0.42, 0.4)),
                perceptual_roughness: 0.9,
                reflectance: 0.2,
                ..default()
            })
        });
        let paint = paint.clone();
        for one in &swings.0 {
            let (hung, shins) = drawn.designs.entry(one.design()).or_insert_with_key(|d| {
                let art = d.art();
                let shins = art.shins.map(|(mesh, knee)| (meshes.add(mesh), knee));
                (meshes.add(art.hung), shins)
            });
            let look = (
                MeshMaterial3d(paint.clone()),
                RenderLayers::layer(TERRAIN_LAYER),
                VisibilityRange::abrupt(0.0, DRAWN_M),
            );
            let (at, turn) = one.pose(0.0);
            let seat = commands
                .spawn((
                    Hung(*one),
                    Mesh3d(hung.clone()),
                    look.clone(),
                    Transform::from_translation(at).with_rotation(turn),
                    ChildOf(parent),
                ))
                .id();
            if let Some((mesh, knee)) = shins {
                commands.spawn((
                    Shins(*one),
                    Mesh3d(mesh.clone()),
                    look,
                    Transform::from_translation(*knee),
                    ChildOf(seat),
                ));
            }
        }
    }
}

/// Swings the seats in view and works the children's legs.
fn swing(
    time: Res<Time<Virtual>>,
    mut seats: Query<(&Hung, &ViewVisibility, &mut Transform), Without<Shins>>,
    mut legs: Query<(&Shins, &ViewVisibility, &mut Transform), Without<Hung>>,
) {
    let t = time.elapsed_secs();
    for (Hung(one), seen, mut transform) in &mut seats {
        if seen.get() {
            transform.rotation = one.pose(t).1;
        }
    }
    for (Shins(one), seen, mut transform) in &mut legs {
        if seen.get() {
            transform.rotation = one.knees(t);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_geom::swings::{Seat, Wardrobe};

    fn one(seed: u64) -> Swing {
        Swing {
            pivot: Vec3::new(seed as f32, 2.5, 0.0),
            yaw: 0.0,
            drop_m: 2.0,
            seat: Seat::Belt,
            wardrobe: Wardrobe::New,
            seed,
        }
    }

    /// Every seat is drawn once, with legs where there is a child, and goes when its playground
    /// does; seats of a design share a mesh.
    #[test]
    fn a_playgrounds_swings_come_and_go_with_it() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Time<Virtual>>()
            .add_plugins(SwingsPlugin);
        let swings: Vec<Swing> = (0..40).map(one).collect();
        let children = swings.iter().filter(|s| s.taken()).count();
        let park = app
            .world_mut()
            .spawn((Swings(swings), Transform::default(), Visibility::default()))
            .id();
        app.update();
        app.update();
        let count = |app: &mut App| {
            let world = app.world_mut();
            let seats = world.query::<&Hung>().iter(world).count();
            (seats, world.query::<&Shins>().iter(world).count())
        };
        assert_eq!(count(&mut app), (40, children));
        assert!(app.world().resource::<Assets<Mesh>>().len() < 2 * 9);
        app.world_mut().entity_mut(park).despawn();
        assert_eq!(count(&mut app), (0, 0));
    }
}
