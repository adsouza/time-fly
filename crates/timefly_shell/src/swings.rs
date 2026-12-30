//! Playground swings in motion ([`timefly_geom::swings`]): whatever has swings hung in it, a city's
//! playground or a landmark, carries [`Swings`], and each seat is drawn as its child with the
//! child on it. Few designs of seat and child exist, so the swings share their meshes.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::prelude::*;
use timefly_geom::people::figure::{BONES, Bone};
use timefly_geom::people::{Head, Mind};
use timefly_geom::swings::{Design, Rider, Swing};

use crate::people::{daylit, head_on};
use crate::scene::TERRAIN_LAYER;

/// How far off (m) the seats are drawn: a child is a few pixels tall there.
const DRAWN_M: f32 = 250.0;

/// The seats hung in this entity, in its own space.
#[derive(Component, Default)]
pub struct Swings(pub Vec<Swing>);

/// A seat with its chains and the lap of the child on it.
#[derive(Component)]
struct Hung(Swing);

type Child = Rider<Handle<Mesh>>;

/// What moves of the child on a `seat`.
#[derive(Component)]
struct Rides {
    seat: Entity,
    child: Arc<Child>,
    part: Part,
}

#[derive(Clone, Copy)]
enum Part {
    Trunk,
    /// The neck, on the trunk: the head is its child.
    Neck,
    Shins,
    /// Half an arm on a side.
    Arm(usize, Bone),
}

impl Rides {
    /// Where it is on what it hangs from, `t` seconds in.
    fn place(&self, one: &Swing, t: f32) -> Transform {
        let child = &self.child;
        let (at, turn) = match self.part {
            Part::Trunk => (child.hips, one.lean(t)),
            Part::Neck => (child.head.neck, one.nod(t)),
            Part::Shins => (child.knee, one.knees(t)),
            Part::Arm(side, bone) => {
                let (at, long) = one.arm(t, child, side, bone);
                return Transform::from_isometry(at).with_scale(Vec3::new(long, 1.0, 1.0));
            }
        };
        Transform::from_translation(at).with_rotation(turn)
    }
}

/// One design's meshes: the seat, and the child on it.
struct Drawn {
    hung: Handle<Mesh>,
    child: Option<Arc<Child>>,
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
                let child = art.rider.map(|r| Arc::new(r.map(|mesh| meshes.add(mesh))));
                let hung = meshes.add(art.hung);
                Drawn { hung, child }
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
            let Some(child) = &drawn.child else {
                continue;
            };
            let mut add = |on: Entity, part: Part| {
                let child = child.clone();
                let rides = Rides { seat, child, part };
                let place = rides.place(one, 0.0);
                commands
                    .spawn((rides, place, Visibility::Inherited, ChildOf(on)))
                    .id()
            };
            let trunk = add(seat, Part::Trunk);
            let neck = add(trunk, Part::Neck);
            let mut drawn = vec![
                (trunk, &child.trunk),
                (add(seat, Part::Shins), &child.shins),
            ];
            for side in [0, 1] {
                for (bone, mesh) in BONES.into_iter().zip(&child.bones) {
                    drawn.push((add(seat, Part::Arm(side, bone)), mesh));
                }
            }
            for (part, mesh) in drawn {
                let shape = (Mesh3d(mesh.clone()), look.clone());
                commands.entity(part).insert(shape);
            }
            let head = Head {
                neck: Vec3::ZERO,
                mind: Mind::new(one.seed, child.head.mind.rest),
                ..child.head
            };
            commands.spawn((head_on(neck, head), look));
        }
    }
}

fn swing(
    time: Res<Time<Virtual>>,
    mut seats: Query<(&Hung, &ViewVisibility, &mut Transform), Without<Rides>>,
    mut children: Query<(&Rides, &mut Transform), Without<Hung>>,
) {
    let t = time.elapsed_secs();
    for (Hung(one), seen, mut transform) in &mut seats {
        if seen.get() {
            transform.rotation = one.pose(t).1;
        }
    }
    for (rides, mut transform) in &mut children {
        match seats.get(rides.seat) {
            Ok((Hung(one), seen, _)) if seen.get() => *transform = rides.place(one, t),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::people::Face;
    use timefly_geom::people::Skins;
    use timefly_geom::swings::{Seat, Wardrobe};

    fn one(seed: u64) -> Swing {
        Swing {
            pivot: Vec3::new(seed as f32, 2.5, 0.0),
            yaw: 0.0,
            drop_m: 2.0,
            seat: Seat::Belt,
            wardrobe: Wardrobe::New,
            skins: Skins::EVERYONE,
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
            (seats, world.query::<&Rides>().iter(world).count())
        };
        // A trunk, a neck, the shins and two halves of two arms.
        assert_eq!(count(&mut app), (40, 7 * children));
        assert!(app.world().resource::<Assets<Mesh>>().len() < 5 * 25);
        let world = app.world_mut();
        assert_eq!(world.query::<&Face>().iter(world).count(), children);
        app.world_mut().entity_mut(park).despawn();
        assert_eq!(count(&mut app), (0, 0));
    }
}
