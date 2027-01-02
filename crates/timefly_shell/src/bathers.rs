//! The people at a swimming pool ([`timefly_people::bathers`]): whatever has a pool with people in
//! it carries [`Bathers`]. Those near the camera are there, each an entity whose children are what
//! moves of them, and the pool is heard from further off.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::terrain::blended_water;
use timefly_core::{geo::render_to_geo, region::grid::RegionGrid, settlement::skins::peoples_at};
use timefly_people::bathers::{Act, Bather, Crowd, Design, Fashion, Posed, Shape, drops, spray};
use timefly_people::figure::BONES;
use timefly_people::{Head, Skins};

use crate::audio::{Carried, Cue, SoundAt, SoundLoop, Voice, play_at};
use crate::people::{daylit, head_on};
use crate::render_origin::RenderOrigin;
use crate::scene::{RegionCamera, TERRAIN_LAYER};
use crate::terrain::TerrainScene;
use crate::water::{Swell, swash_level_at};

/// Within how far (m) of the camera people are there, past how far they are gone, and how far off
/// they draw.
const COME_M: f32 = 190.0;
const GO_M: f32 = 215.0;
const DRAWN_M: f32 = 185.0;
/// How loud a pool is with this many people in the water or more (dB).
const LOUD_DB: f32 = -6.0;
const CROWD: f32 = 35.0;
/// How loud a dive is (dB).
const SPLASH_DB: f32 = -4.0;
/// The most designs whose meshes are kept for whoever comes next.
const MOST_KEPT: usize = 120;
/// The most people who come in a frame.
const NEW_A_FRAME: usize = 6;

/// Marks a [`Bathers`] party standing or swimming in open water (sea or lake) rather than a
/// walled swimming pool, holding its region-local anchor so floating swimmers ride swash and swell.
#[derive(Component, Copy, Clone, Debug, PartialEq)]
pub struct OnOpenWater(pub DVec3);

/// The people at the pools of this entity, in its own space.
#[derive(Component)]
pub struct Bathers {
    crowd: Crowd,
    all: Vec<(Bather, Option<Entity>)>,
}

impl Bathers {
    pub fn new(crowd: Crowd, all: &[Bather]) -> Self {
        Bathers {
            crowd,
            all: (all.iter().filter(|one| one.since <= crowd.fashion))
                .map(|one| (*one, None))
                .collect(),
        }
    }

    /// `all` of them at local `p` of `grid`, as its people are at that place and date.
    pub fn at(grid: &RegionGrid, p: DVec2, all: &[Bather]) -> Self {
        let snapshot = grid.spec.snapshot;
        let place = render_to_geo(grid.spec.frame().local_to_dir(p.x, p.y));
        let crowd = Crowd {
            fashion: Fashion::of(snapshot.year()),
            skins: Skins(peoples_at(place, snapshot)),
        };
        Bathers::new(crowd, all)
    }

    /// The middle of those in the water, and how loud they are (dB): the fewer, the quieter.
    /// Only children at play are heard.
    fn heard_from(&self) -> Option<(Vec3, f32)> {
        let wet = || self.all.iter().map(|b| b.0).filter(|b| b.act.swims());
        let (sum, n) = wet().fold((Vec3::ZERO, 0.0), |(sum, n), b| (sum + b.at, n + 1.0));
        let play = wet().any(|b| matches!(b.act, Act::Splash { .. }));
        play.then(|| (sum / n, LOUD_DB + 10.0 * (n / CROWD).min(1.0).log10()))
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

/// The meshes of those who have been seen, and of the water they throw up.
#[derive(Default)]
struct Kit {
    people: HashMap<Design, Arc<Shape<Handle<Mesh>>>>,
    drops: Option<Handle<Mesh>>,
    spray: Option<Handle<Mesh>>,
}

pub struct BathersPlugin;

impl Plugin for BathersPlugin {
    #[tracing::instrument(name = "BathersPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (open, come_and_go)).add_systems(
            PostUpdate,
            (
                swim.before(bevy::transform::TransformSystems::Propagate),
                plunge,
            ),
        );
    }
}

/// Lets a pool that was put up since the last frame be heard.
fn open(mut commands: Commands, new: Query<(Entity, &Bathers), Added<Bathers>>) {
    for (pool, bathers) in &new {
        let Some((middle, loud)) = bathers.heard_from() else {
            continue;
        };
        commands.spawn((
            SoundLoop {
                voice: Voice::of(Cue::PoolCrowd).at(loud),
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
        let Bathers { crowd, all } = bathers.bypass_change_detection();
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
                        (*one, one.design(*crowd)),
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
    if people.len() > MOST_KEPT {
        // Those who are there hold on to their own.
        people.clear();
    }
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
        let water = if matches!(one.act, Act::Dive { .. }) {
            kit.spray.get_or_insert_with(|| meshes.add(spray()))
        } else {
            kit.drops.get_or_insert_with(|| meshes.add(drops()))
        };
        add(root, Part::Drops, Some(water));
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

/// Whether `act` floats freely on the water surface (rather than standing on the bed or ground).
fn floats(act: Act) -> bool {
    matches!(
        act,
        Act::Round { .. } | Act::Float | Act::Tread | Act::Laps { .. }
    )
}

/// Live vertical wave offset (m) for a floating swimmer at region-local `xz`.
fn wave_lift_m(grid: &RegionGrid, swell: &Swell, xz: DVec2, time_s: f32) -> f32 {
    let depth = blended_water(grid, xz.x, xz.y).thickness_m;
    swash_level_at(grid, xz, time_s) + swell.height_m(xz, depth)
}

/// Moves everyone, and the limbs of those in view.
fn swim(
    time: Res<Time<Virtual>>,
    scene: Option<Res<TerrainScene>>,
    camera: Query<&GlobalTransform, With<RegionCamera>>,
    open: Query<&OnOpenWater>,
    present: Query<(Entity, &Present, &ChildOf)>,
    seen: Query<&ViewVisibility>,
    mut places: Query<&mut Transform>,
) {
    let t = time.elapsed_secs();
    let wrapped_t = time.elapsed_secs_wrapped();
    let eye_y = camera.iter().next().map_or(0.0, |c| c.translation().y);
    let wave = scene
        .as_deref()
        .map(|s| (&s.grid, Swell::new(&s.grid, wrapped_t, eye_y)));
    for (root, there, parent) in &present {
        let Present { one, who, neck, .. } = there;
        let mut at = one.place(t);
        if floats(one.act)
            && let Some((grid, swell)) = &wave
            && let Ok(anchor) = open.get(parent.parent())
        {
            let xz = anchor.0.xz() + at.translation.xz().as_dvec2();
            at.translation.y += wave_lift_m(grid, swell, xz, wrapped_t);
        }
        if let Ok(mut place) = places.get_mut(root) {
            place.set_if_neq(Transform::from_isometry(at));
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

/// Makes the splash of whoever goes into the water, also behind the eye.
fn plunge(
    mut commands: Commands,
    time: Res<Time<Virtual>>,
    origin: Option<Res<RenderOrigin>>,
    present: Query<(&Present, &ChildOf)>,
    pools: Query<(&GlobalTransform, &InheritedVisibility)>,
) {
    let (now, step) = (time.elapsed_secs(), time.delta_secs());
    let origin = origin.as_deref().copied().unwrap_or_default();
    for (there, pool) in &present {
        let Some(at) = there.one.plunges(now - step, now) else {
            continue;
        };
        let Ok((pool, shown)) = pools.get(pool.parent()) else {
            continue;
        };
        if shown.get() {
            let voice = Voice::of(Cue::DiveSplash).at(SPLASH_DB);
            let at_m = origin.to_local(pool.transform_point(at));
            play_at(&mut commands, SoundAt { voice, at_m });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::people::Face;
    use timefly_people::bathers::{Act, Kind};

    fn crowd(fashion: Fashion) -> Crowd {
        Crowd {
            fashion,
            skins: Skins::EVERYONE,
        }
    }

    fn one(x: f32, act: Act, kind: Kind) -> Bather {
        Bather {
            at: Vec3::new(x, 0.0, 0.0),
            yaw: 0.0,
            act,
            kind,
            seed: 7,
            since: Fashion::Fifties,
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
            one(12.0, Act::Splash { deep: 1.0 }, Kind::Child),
            one(30.0, Act::Bask, Kind::Basker),
        ];
        app.world_mut().spawn((
            Bathers::new(crowd(Fashion::Fifties), &all),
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

    /// Some waters had no visitors in an earlier age.
    #[test]
    fn nobody_comes_before_their_time() {
        let mut early = one(0.0, Act::Splash { deep: 1.0 }, Kind::Child);
        early.since = Fashion::Seventies;
        let there = |fashion| Bathers::new(crowd(fashion), &[early]).all.len();
        assert_eq!([there(Fashion::Fifties), there(Fashion::Now)], [0, 1]);
        // A child alone is far quieter than a crowd.
        let (_, loud) = Bathers::new(crowd(Fashion::Now), &[early])
            .heard_from()
            .unwrap();
        assert!((-25.0..-15.0).contains(&loud), "{loud} dB");
        let still = one(0.0, Act::Float, Kind::Adult);
        assert!(
            Bathers::new(crowd(Fashion::Now), &[still])
                .heard_from()
                .is_none()
        );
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
            all.find(|(p, _)| p.one.kind == Kind::Swimmer)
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

    /// Whoever dives is heard as they break the water, once a round, where they do.
    #[test]
    fn dives_are_heard() {
        let board = timefly_people::bathers::Springboard {
            high: 1.85,
            deck: 0.25,
        };
        let mut app = pool(60.0);
        app.add_message::<SoundAt>();
        let act = Act::Dive { board, start: 0.6 };
        let diver = one(4.0, act, Kind::Adult);
        app.world_mut().spawn((
            Bathers::new(crowd(Fashion::Fifties), &[diver]),
            Transform::from_xyz(0.0, 3.0, 0.0),
            // Nothing here works out what is hidden.
            InheritedVisibility::VISIBLE,
            Visibility::default(),
        ));
        let mut heard = Vec::new();
        for _ in 0..(20.0 * board.round_s()) as usize {
            app.update();
            let mut sounds = app.world_mut().resource_mut::<Messages<SoundAt>>();
            heard.extend(sounds.drain());
        }
        assert_eq!(heard.len(), 2, "{heard:?}");
        for sound in heard {
            assert_eq!(sound.voice.cue, Cue::DiveSplash);
            let x = f64::from(4.0 + board.splash_x());
            assert!(sound.at_m.distance(bevy::math::DVec3::new(x, 3.0, 0.0)) < 0.01);
        }
    }
}
