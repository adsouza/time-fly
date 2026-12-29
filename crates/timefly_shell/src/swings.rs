//! Playground swings in motion ([`timefly_geom::swings`]): whatever has swings hung in it, a city's
//! playground or a landmark, carries [`Swings`], and each seat is drawn as its child with the
//! child on it. Few designs of seat and child exist, so the swings share their meshes.

use std::collections::HashMap;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::prelude::*;
use timefly_geom::people::{Head, Mind};
use timefly_geom::swings::{Design, Swing};

use crate::people::{daylit, head_on};
use crate::scene::TERRAIN_LAYER;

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

/// One design's meshes: the seat with its child, whose head goes on it, and the lower legs with
/// where the knees are.
struct Drawn {
    hung: Handle<Mesh>,
    head: Option<Head>,
    shins: Option<(Handle<Mesh>, Vec3)>,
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
    mut drawn: Local<HashMap<Design, Drawn>>,
) {
    for (parent, swings) in &new {
        for one in &swings.0 {
            let drawn = drawn.entry(one.design()).or_insert_with_key(|d| {
                let art = d.art();
                let shins = art.shins.map(|(mesh, knee)| (meshes.add(mesh), knee));
                Drawn {
                    hung: meshes.add(art.hung),
                    head: art.head,
                    shins,
                }
            });
            let look = (
                daylit(),
                RenderLayers::layer(TERRAIN_LAYER),
                VisibilityRange::abrupt(0.0, DRAWN_M),
            );
            let (at, turn) = one.pose(0.0);
            let seat = commands
                .spawn((
                    Hung(*one),
                    Mesh3d(drawn.hung.clone()),
                    look.clone(),
                    Transform::from_translation(at).with_rotation(turn),
                    ChildOf(parent),
                ))
                .id();
            if let Some(head) = drawn.head {
                let mind = Mind::new(one.seed, head.mind.rest);
                commands.spawn((head_on(seat, Head { mind, ..head }), look.clone()));
            }
            if let Some((mesh, knee)) = &drawn.shins {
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
    use crate::people::Face;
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
        assert!(app.world().resource::<Assets<Mesh>>().len() < 2 * 25);
        let world = app.world_mut();
        assert_eq!(world.query::<&Face>().iter(world).count(), children);
        app.world_mut().entity_mut(park).despawn();
        assert_eq!(count(&mut app), (0, 0));
    }
}
