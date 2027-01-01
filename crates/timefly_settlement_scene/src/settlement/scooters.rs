//! Kids riding kick scooters on sidewalks near the fly: places them where the core's motion says
//! ([`timefly_core::transport::scooters`]), on top of the drawn sidewalk slabs or footways, and
//! animates their wheels and kicking leg ([`timefly_settlement::scooters`]).
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Arc, Weak};

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::deep_time::YearCe;
use timefly_core::geo::render_to_geo;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::city::street_detail::KERB_M;
use timefly_core::terrain::drawn_ground_m;
use timefly_core::transport::scooters::{
    Heights, Over, Rider, Riders, Sidewalks, Walk, ridden as scooted,
};
use timefly_settlement::buses::Locals;
use timefly_settlement::roads::paved_m;
use timefly_settlement::scooters::{Kid, Posed, SCOOTERS, Shape};

use super::road_surfaces::{RoadSurfaces, ShownSurfaces};
use super::tiles::SettlementTiles;
use crate::application::flight::FlyEye;
use crate::people::{daylit, head_on};
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::terrain::TerrainScene;

/// Kids ride only while the fly is at street level (below this altitude over the ground, m).
const CEILING_M: f64 = 140.0;
/// Visibility cutoff distance (m).
const DRAWN_M: f32 = 130.0;
/// Maximum simultaneous kids on scooters.
const MOST: usize = if cfg!(target_arch = "wasm32") { 12 } else { 24 };
/// Sidewalks are gathered within this radius (m) of the fly, refreshed after moving `GATHER_AGAIN_M`.
const GATHER_M: f64 = 260.0;
const GATHER_AGAIN_M: f64 = 50.0;
/// Tracks ending closer than this (m) to the gather boundary are treated as continuing outside.
const EDGE_M: f64 = 50.0;
/// Distance (m) before recomputing local appearance and garb.
const MOVED_M: f64 = 500.0;
/// Maximum new kid mesh sets built per frame.
const NEW_A_FRAME: usize = 1;
/// Fallback height (m) of a mapped footway over the drawn ground (`PATH_ROAD_RISE`).
const PATH_RISE_M: f64 = 0.19;

/// Kids riding kick scooters around the fly.
#[derive(Resource, Default)]
pub struct Scooters {
    local: Option<Riding>,
    shapes: HashMap<u32, Shape<Handle<Mesh>>>,
}

struct Riding {
    grid: Weak<RegionGrid>,
    riders: Riders,
    surfaces: RoadSurfaces,
    from: Option<(DVec2, u64)>,
    locals: (DVec2, Locals),
    drawn: HashMap<u32, Drawn>,
}

struct Drawn {
    root: Entity,
    body: Entity,
    origin: DVec3,
    who: Kid,
    parts: Vec<(Entity, Part)>,
}

#[derive(Clone, Copy, Debug)]
enum Part {
    Wheel(usize),
    Leg(usize),
    Shoe,
}

impl Part {
    fn place(self, p: &Posed) -> Transform {
        match self {
            Part::Wheel(k) => Transform::from_isometry(p.wheels[k]),
            Part::Leg(half) => {
                let (at, long) = p.legs[half];
                Transform::from_isometry(at).with_scale(Vec3::new(long, 1.0, 1.0))
            }
            Part::Shoe => Transform::from_isometry(p.shoe),
        }
    }
}

struct Ridden<'a> {
    scene: &'a TerrainScene,
    surfaces: ShownSurfaces<'a>,
}

impl Heights for Ridden<'_> {
    fn height_m(&self, at: DVec2, way: DVec2, over: Over, from: Option<f64>) -> Option<f64> {
        let TerrainScene { grid, settings, .. } = self.scene;
        let ground = f64::from(drawn_ground_m(grid, settings, at.x, at.y, 0));
        match over {
            Over::Slab {
                fallback_rise,
                paved,
            } => self
                .surfaces
                .about(at, |s| s.slab_height_m(at, from))
                .or_else(|| {
                    (!self.surfaces.is_spent()).then(|| {
                        if paved {
                            f64::from(paved_m(grid, settings, at)) + KERB_M
                        } else {
                            ground + f64::from(fallback_rise)
                        }
                    })
                }),
            Over::Path => self
                .surfaces
                .about(at, |s| s.height_m(at, way, from))
                .or((!self.surfaces.is_spent()).then_some(ground + PATH_RISE_M)),
        }
    }
}

impl Scooters {
    /// All active scooter riders around the fly.
    pub fn riders(&self) -> impl Iterator<Item = &Rider> + Clone {
        self.local.iter().flat_map(|l| &l.riders.riders)
    }

    fn clear(&mut self, commands: &mut Commands) {
        for drawn in self.local.take().into_iter().flat_map(|l| l.drawn) {
            commands.entity(drawn.1.root).try_despawn();
        }
    }
}

/// Steps and draws kids riding kick scooters on sidewalks near the fly.
pub(super) fn ride(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    tiles: Res<SettlementTiles>,
    fly: FlyEye,
    time: Res<Time<Virtual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut scooters: ResMut<Scooters>,
) {
    let near = scene.as_deref().zip(fly.spot()).and_then(|(scene, fly)| {
        let DVec3 { x, y, z } = fly.pos_m;
        let year: YearCe = scene.grid.spec.snapshot.date();
        let ground_m = f64::from(drawn_ground_m(&scene.grid, &scene.settings, x, z, 0));
        (scooted(year) && y < ground_m + CEILING_M).then_some((scene, fly.pos_m))
    });
    let grid = near.map(|(scene, _)| Arc::downgrade(&scene.grid));
    let stays = |l: &Riding| grid.as_ref().is_some_and(|g| l.grid.ptr_eq(g));
    if scooters.local.as_ref().is_some_and(|l| !stays(l)) {
        scooters.clear(&mut commands);
    }
    let (Some((scene, eye)), Some(grid)) = (near, grid) else {
        return;
    };
    let Scooters { local, shapes } = &mut *scooters;
    let at = eye.xz();
    let look = || {
        let geo = render_to_geo(scene.grid.spec.frame().local_to_dir(at.x, at.y));
        (at, Locals::at(geo, scene.grid.spec.snapshot.year()))
    };
    let local = local.get_or_insert_with(|| {
        shapes.clear();
        Riding {
            grid,
            riders: Riders::new(time.elapsed().as_millis() as u64 ^ 0x5c00, MOST),
            surfaces: RoadSurfaces::default(),
            from: None,
            locals: look(),
            drawn: HashMap::new(),
        }
    });
    if local.locals.0.distance(at) > MOVED_M {
        let before = std::mem::replace(&mut local.locals, look());
        if before.1 != local.locals.1 {
            shapes.clear();
        }
    }
    local.gather(at, &tiles);
    let ridden = Ridden {
        scene,
        surfaces: local.surfaces.shown(&tiles),
    };
    local.riders.step(time.delta_secs_f64(), eye.xz(), &ridden);
    local.draw(&mut commands, shapes, &mut meshes);
}

impl Riding {
    fn gather(&mut self, eye: DVec2, tiles: &SettlementTiles) {
        let now = tiles.shown_revision;
        let stays =
            |(at, revision): (DVec2, u64)| revision == now && at.distance(eye) < GATHER_AGAIN_M;
        if self.from.is_some_and(stays) {
            return;
        }
        let near = |w: &&Walk| w.ends.iter().any(|p| p.distance(eye) < GATHER_M);
        let mut walks: Vec<Walk> = Vec::new();
        for (key, _) in timefly_settlement::tiles::needed_settlement_tiles(eye, GATHER_M) {
            let tile = tiles.shown.get(&key);
            let all = tile
                .into_iter()
                .flat_map(|t| t.layout.survey.sidewalks.iter());
            walks.extend(all.filter(near));
        }
        self.riders
            .follow(Sidewalks::joined(&walks, (eye, GATHER_M - EDGE_M)));
        self.from = Some((eye, now));
    }

    fn draw(
        &mut self,
        commands: &mut Commands,
        shapes: &mut HashMap<u32, Shape<Handle<Mesh>>>,
        meshes: &mut Assets<Mesh>,
    ) {
        let riders = &self.riders.riders;
        self.drawn.retain(|id, drawn| {
            let keep = riders.iter().any(|r| r.id == *id);
            if !keep {
                commands.entity(drawn.root).try_despawn();
            }
            keep
        });
        let mut new = 0;
        for rider in riders {
            let drawn = match self.drawn.entry(rider.id) {
                Entry::Occupied(held) => held.into_mut(),
                Entry::Vacant(free) => {
                    let key = rider.id.wrapping_mul(11) % SCOOTERS;
                    let who = Kid::new(key, &self.locals.1);
                    let shape = match shapes.entry(key) {
                        Entry::Occupied(held) => held.into_mut(),
                        Entry::Vacant(_) if new == NEW_A_FRAME => continue,
                        Entry::Vacant(free) => {
                            new += 1;
                            free.insert(who.shape().map(|mesh| meshes.add(mesh)))
                        }
                    };
                    free.insert(spawn(commands, rider.at, who, shape))
                }
            };
            commands
                .entity(drawn.body)
                .insert(placed(rider, drawn.origin));
            let pose = drawn.who.pose(rider.ridden_m, rider.speed);
            for (entity, part) in &drawn.parts {
                commands.entity(*entity).insert(part.place(&pose));
            }
        }
    }
}

fn placed(rider: &Rider, origin: DVec3) -> Transform {
    let ahead = rider.ahead.as_vec2();
    let turn = Quat::from_rotation_y((-ahead.y).atan2(ahead.x))
        * Quat::from_rotation_z(rider.climb.atan() as f32)
        * Quat::from_rotation_x(rider.lean as f32);
    Transform::from_translation((rider.at - origin).as_vec3()).with_rotation(turn)
}

fn spawn(commands: &mut Commands, origin: DVec3, who: Kid, shape: &Shape<Handle<Mesh>>) -> Drawn {
    let look = (
        daylit(),
        RenderLayers::layer(TERRAIN_LAYER),
        VisibilityRange::abrupt(0.0, DRAWN_M),
    );
    let root = (
        ScatterAnchor { local_m: origin },
        Transform::default(),
        Visibility::Inherited,
    );
    let root = commands.spawn(root).id();
    let part = |mesh: &Handle<Mesh>, on: Entity| {
        let place = (Transform::default(), Visibility::Inherited, ChildOf(on));
        (Mesh3d(mesh.clone()), look.clone(), place)
    };
    let body = commands.spawn(part(&shape.still, root)).id();
    commands.spawn((head_on(body, shape.head), look.clone()));
    let mut parts = Vec::new();
    let mut add = |mesh: &Handle<Mesh>, moves: Part| {
        parts.push((commands.spawn(part(mesh, body)).id(), moves));
    };
    for k in [0, 1] {
        add(&shape.wheels[k], Part::Wheel(k));
        add(&shape.legs[k], Part::Leg(k));
    }
    add(&shape.shoe, Part::Shoe);
    Drawn {
        root,
        body,
        origin,
        who,
        parts,
    }
}

#[cfg(test)]
#[path = "tests/scooters.rs"]
mod tests;
