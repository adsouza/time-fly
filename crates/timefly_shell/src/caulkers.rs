//! The people at work on a ship hauled out in a yard ([`timefly_people::caulkers`]): whatever has
//! some carries [`Crew`], and each is drawn as one of the game's [`people`](crate::people), their
//! mallet swinging.

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::prelude::*;
use timefly_people::caulkers::{Art, Caulker};

use crate::people::{daylit, spawn_person};
use crate::scene::TERRAIN_LAYER;

/// How far off (m) they are drawn.
const DRAWN_M: f32 = 250.0;

/// The people at work in this entity, in its own space.
#[derive(Component, Default)]
pub struct Crew(pub Vec<Caulker>);

/// A mallet about the hand that swings it.
#[derive(Component)]
struct Mallet(Caulker);

pub struct CaulkersPlugin;

impl Plugin for CaulkersPlugin {
    #[tracing::instrument(name = "CaulkersPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(Update, muster).add_systems(
            PostUpdate,
            strike.before(bevy::transform::TransformSystems::Propagate),
        );
    }
}

/// Draws the crews of what was put up since the last frame.
fn muster(
    mut commands: Commands,
    new: Query<(Entity, &Crew), Added<Crew>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let shared = (
        RenderLayers::layer(TERRAIN_LAYER),
        VisibilityRange::abrupt(0.0, DRAWN_M),
    );
    for (parent, crew) in &new {
        for one in &crew.0 {
            let Art { figure, mallet } = one.art();
            let (at, turn) = one.place();
            let place = Transform::from_translation(at).with_rotation(turn);
            let spot = commands
                .spawn((place, Visibility::Inherited, ChildOf(parent)))
                .id();
            let body = (meshes.add(figure.body), figure.head);
            spawn_person(&mut commands, spot, body, daylit(), shared.clone());
            if let Some((mesh, hand)) = mallet {
                commands.spawn((
                    Mallet(*one),
                    Mesh3d(meshes.add(mesh)),
                    daylit(),
                    Transform::from_translation(hand),
                    shared.clone(),
                    ChildOf(spot),
                ));
            }
        }
    }
}

/// Swings the mallets in view.
fn strike(
    time: Res<Time<Virtual>>,
    mut mallets: Query<(&Mallet, &ViewVisibility, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    for (Mallet(one), seen, mut transform) in &mut mallets {
        if seen.get() {
            transform.rotation = one.mallet(t);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::people::Face;
    use timefly_people::caulkers::{Era, Task};

    /// Everyone in a yard has a head, and only those who caulk a mallet; they go when it does.
    #[test]
    fn a_yards_crew_comes_and_goes_with_it() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Time<Virtual>>()
            .add_plugins(CaulkersPlugin);
        let one = |seed, task| Caulker {
            feet: Vec3::X * seed as f32,
            yaw: 0.0,
            task,
            era: Era::Sail,
            seed,
        };
        let crew = [Task::Caulk, Task::Kneel, Task::Roll, Task::Stir];
        let crew = crew
            .into_iter()
            .zip(1..)
            .map(|(task, seed)| one(seed, task));
        let yard = (Crew(crew.collect()), Transform::default());
        let yard = app.world_mut().spawn((yard, Visibility::default())).id();
        app.update();
        app.update();
        let count = |app: &mut App| {
            let world = app.world_mut();
            let heads = world.query::<&Face>().iter(world).count();
            (heads, world.query::<&Mallet>().iter(world).count())
        };
        assert_eq!(count(&mut app), (4, 2));
        app.world_mut().entity_mut(yard).despawn();
        assert_eq!(count(&mut app), (0, 0));
    }
}
