//! The people at a swimming pool ([`timefly_geom::bathers`]): whatever has a pool with people in
//! it carries [`Bathers`]. Those near the camera are there, each an entity whose children are what
//! moves of them, and the pool is heard from further off.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::prelude::*;
use timefly_geom::bathers::{Bather, Design, Fashion, Posed, Shape, drops};
use timefly_geom::people::figure::BONES;
use timefly_geom::people::{Head, Skins};

use crate::audio::{Carried, Cue, SoundLoop, Voice};
use crate::people::{daylit, head_on};
use crate::scene::{RegionCamera, TERRAIN_LAYER};

/// Within how far (m) of the camera people are there, past how far they are gone, and how far off
/// they draw.
const COME_M: f32 = 190.0;
const GO_M: f32 = 215.0;
const DRAWN_M: f32 = 185.0;
/// The most people who come in a frame.
const NEW_A_FRAME: usize = 6;

/// The people at the pools of this entity, in its own space.
#[derive(Component)]
pub struct Bathers {
    /// What they wear, and how light and dark they are.
    look: (Fashion, Skins),
    all: Vec<(Bather, Option<Entity>)>,
}

impl Bathers {
    pub fn new(look: (Fashion, Skins), all: &[Bather]) -> Self {
        Bathers {
            look,
            all: all.iter().map(|one| (*one, None)).collect(),
        }
    }

    /// The middle of those in the water.
    fn heard_from(&self) -> Option<Vec3> {
        let wet = self.all.iter().map(|b| b.0).filter(|b| b.act.swims());
        let (sum, n) = wet.fold((Vec3::ZERO, 0.0), |(sum, n), b| (sum + b.at, n + 1.0));
        (n > 0.0).then(|| sum / n)
    }
}

/// Someone who is there, and what moves of them.
#[derive(Component)]
struct Present {
    one: Bather,
    who: Design,
    neck: Vec3,
    parts: Vec<(Entity, Part)>,
}

#[derive(Clone, Copy, Debug)]
enum Part {
    Trunk,
    /// The neck, on the trunk: the head is its child.
    Neck,
    /// Half an arm or half a leg on a side.
    Arm(usize, usize),
    Leg(usize, usize),
    Foot(usize),
    Drops,
}

impl Part {
    fn place(self, p: &Posed, neck: Vec3) -> Transform {
        let limb = |(at, long): (Isometry3d, f32)| {
            Transform::from_isometry(at).with_scale(Vec3::new(long, 1.0, 1.0))
        };
        match self {
            Part::Trunk => Transform::from_isometry(p.trunk),
            Part::Neck => Transform::from_translation(neck).with_rotation(p.neck),
            Part::Arm(side, half) => limb(p.arms[side][half]),
            Part::Leg(side, half) => limb(p.legs[side][half]),
            Part::Foot(side) => Transform::from_isometry(p.feet[side]),
            Part::Drops => {
                let (at, size) = p.drops;
                Transform::from_translation(at).with_scale(Vec3::splat(size.max(1e-3)))
            }
        }
    }
}

/// The meshes of those who have been seen, and the drops'.
#[derive(Default)]
struct Kit {
    people: HashMap<Design, Arc<Shape<Handle<Mesh>>>>,
    drops: Option<Handle<Mesh>>,
}

pub struct BathersPlugin;

impl Plugin for BathersPlugin {
    #[tracing::instrument(name = "BathersPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (open, come_and_go)).add_systems(
            PostUpdate,
            swim.before(bevy::transform::TransformSystems::Propagate),
        );
    }
}

/// Lets a pool that was put up since the last frame be heard.
fn open(mut commands: Commands, new: Query<(Entity, &Bathers), Added<Bathers>>) {
    for (pool, bathers) in &new {
        let Some(middle) = bathers.heard_from() else {
            continue;
        };
        commands.spawn((
            SoundLoop {
                voice: Voice::of(Cue::PoolCrowd).at(-6.0),
                at_m: bevy::math::DVec3::INFINITY,
            },
            Carried,
            Transform::from_translation(middle),
            Visibility::Inherited,
            ChildOf(pool),
        ));
    }
}

/// Puts in their places the people the camera comes near, and takes away those it leaves.
fn come_and_go(
    mut commands: Commands,
    camera: Query<&GlobalTransform, With<RegionCamera>>,
    mut pools: Query<(Entity, &mut Bathers, &GlobalTransform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut kit: Local<Kit>,
) {
    let Ok(camera) = camera.single() else {
        return;
    };
    let eye = camera.translation();
    let mut new = 0;
    for (pool, mut bathers, place) in &mut pools {
        let eye = place.affine().inverse().transform_point3(eye);
        // Only what changes is marked as changed.
        let Bathers { look, all } = bathers.bypass_change_detection();
        for (one, there) in all {
            let far = one.at.distance(eye);
            match *there {
                Some(entity) if far > GO_M => {
                    commands.entity(entity).try_despawn();
                    *there = None;
                }
                None if far < COME_M && new < NEW_A_FRAME => {
                    new += 1;
                    *there = Some(arrive(
                        &mut commands,
                        &mut meshes,
                        &mut kit,
                        pool,
                        (*one, one.design(*look)),
                    ));
                }
                _ => {}
            }
        }
    }
}

fn arrive(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    kit: &mut Kit,
    pool: Entity,
    (one, who): (Bather, Design),
) -> Entity {
    let look = (
        daylit(),
        RenderLayers::layer(TERRAIN_LAYER),
        VisibilityRange::abrupt(0.0, DRAWN_M),
    );
    let people = &mut kit.people;
    let shape = people
        .entry(who)
        .or_insert_with(|| Arc::new(who.shape().map(|mesh| meshes.add(mesh))));
    let neck = shape.head.neck;
    let pose = one.pose(who, 0.0);
    let place = Transform::from_isometry(one.place(0.0));
    let root = (place, Visibility::Inherited, ChildOf(pool));
    let root = commands.spawn(root).id();
    let mut parts = Vec::new();
    let mut add = |on: Entity, part: Part, mesh: Option<&Handle<Mesh>>| {
        let place = part.place(&pose, neck);
        let mut one = commands.spawn((place, Visibility::Inherited, ChildOf(on)));
        if let Some(mesh) = mesh {
            one.insert((Mesh3d(mesh.clone()), look.clone()));
        }
        parts.push((one.id(), part));
        one.id()
    };
    let trunk = add(root, Part::Trunk, Some(&shape.trunk));
    let on_trunk = add(trunk, Part::Neck, None);
    for side in [0, 1] {
        for half in 0..BONES.len() {
            add(root, Part::Arm(side, half), Some(&shape.arms[half]));
            add(root, Part::Leg(side, half), Some(&shape.legs[half]));
        }
        add(root, Part::Foot(side), Some(&shape.foot));
    }
    if one.act.splashes() {
        let drops = kit.drops.get_or_insert_with(|| meshes.add(drops()));
        add(root, Part::Drops, Some(drops));
    }
    let head = Head {
        neck: Vec3::ZERO,
        ..shape.head
    };
    commands.spawn((head_on(on_trunk, head), look));
    commands.entity(root).insert(Present {
        one,
        who,
        neck,
        parts,
    });
    root
}

/// Moves everyone, and the limbs of those in view.
fn swim(
    time: Res<Time<Virtual>>,
    present: Query<(Entity, &Present)>,
    seen: Query<&ViewVisibility>,
    mut places: Query<&mut Transform>,
) {
    let t = time.elapsed_secs();
    for (root, there) in &present {
        let Present { one, who, neck, .. } = there;
        if let Ok(mut place) = places.get_mut(root) {
            place.set_if_neq(Transform::from_isometry(one.place(t)));
        }
        let trunk = there.parts[0].0;
        if !seen.get(trunk).is_ok_and(|seen| seen.get()) {
            continue;
        }
        let pose = one.pose(*who, t);
        for (entity, part) in &there.parts {
            if let Ok(mut place) = places.get_mut(*entity) {
                place.set_if_neq(part.place(&pose, *neck));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::people::Face;
    use timefly_geom::bathers::{Act, Kind};

    fn one(x: f32, act: Act, kind: Kind) -> Bather {
        Bather {
            at: Vec3::new(x, 0.0, 0.0),
            yaw: 0.0,
            act,
            kind,
            seed: 7,
        }
    }

    /// A pool with the camera `east` of it (m).
    fn pool(east: f32) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, TransformPlugin))
            .init_resource::<Assets<Mesh>>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(100),
            ))
            .add_plugins(BathersPlugin);
        app.world_mut().spawn((RegionCamera, Transform::default()));
        look_from(&mut app, east);
        let laps = Act::Laps {
            long: 20.0,
            start: 0.0,
        };
        let all = [
            one(0.0, laps, Kind::Swimmer),
            one(12.0, Act::Float, Kind::Adult),
            one(30.0, Act::Bask, Kind::Basker),
        ];
        app.world_mut().spawn((
            Bathers::new((Fashion::Fifties, Skins::EVERYONE), &all),
            Transform::default(),
            Visibility::default(),
        ));
        app
    }

    fn look_from(app: &mut App, east: f32) {
        let world = app.world_mut();
        let mut camera = world.query_filtered::<&mut Transform, With<RegionCamera>>();
        let mut camera = camera.single_mut(world).unwrap();
        camera.translation = Vec3::new(east, 10.0, 0.0);
        // Where it is counts from the next frame.
        app.update();
    }

    fn heads(app: &mut App) -> usize {
        let world = app.world_mut();
        world.query::<&Face>().iter(world).count()
    }

    #[test]
    fn people_are_there_near_the_camera() {
        let mut app = pool(500.0);
        app.update();
        assert_eq!(heads(&mut app), 0);
        look_from(&mut app, 60.0);
        app.update();
        assert_eq!(heads(&mut app), 3);
        look_from(&mut app, 500.0);
        app.update();
        assert_eq!(heads(&mut app), 0);
    }

    /// A lap swimmer gets on, and only those in the water are heard.
    #[test]
    fn they_swim_and_are_heard() {
        let mut app = pool(60.0);
        for _ in 0..5 {
            app.update();
        }
        let world = app.world_mut();
        let mut swimmers = world.query::<(&Present, &Transform)>();
        let at = |world: &World, swimmers: &mut QueryState<(&Present, &Transform)>| {
            let mut all = swimmers.iter(world);
            all.find(|(p, _)| p.one.act.splashes())
                .unwrap()
                .1
                .translation
        };
        let before = at(world, &mut swimmers);
        for _ in 0..10 {
            app.update();
        }
        let gone = at(app.world(), &mut swimmers).distance(before);
        assert!((0.9..1.1).contains(&gone), "{gone} m in a second");
        let world = app.world_mut();
        let loops: Vec<Vec3> = world
            .query_filtered::<&Transform, With<SoundLoop>>()
            .iter(world)
            .map(|t| t.translation)
            .collect();
        assert_eq!(loops, [Vec3::X * 6.0]);
    }
}
