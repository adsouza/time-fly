//! People riding bicycles near the fly, along today's cycle lanes and paths and by the kerbs of
//! other streets, today's and older ones: puts them where the core's motion says
//! ([`timefly_core::transport::bikes`]), on what the settlement tiles draw, and turns their wheels,
//! cranks and legs ([`timefly_settlement::cyclists`]). They and what else drives there mind one
//! another ([`super::buses`]).
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::{Arc, Weak};

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::deep_time::YearCe;
use timefly_core::geo::render_to_geo;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::city::bike_racks::{Cycling, ridden};
use timefly_core::terrain::drawn_ground_m;
use timefly_core::transport::bikes::{Heights, Lane, Lanes, Over, Rider, Riders, Vehicle};
use timefly_settlement::buses::Locals;
use timefly_settlement::cyclists::{CYCLISTS, Cyclist, Posed, Shape, cycling};

use super::road_surfaces::{RoadSurfaces, ShownSurfaces};
use super::tiles::SettlementTiles;
use crate::application::flight::FlyEye;
use crate::people::{daylit, head_on};
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::terrain::TerrainScene;

/// Nobody rides while the fly is higher than this over the ground (m).
const CEILING_M: f64 = 220.0;
/// How far off (m) they are drawn: a dozen pixels tall there.
const DRAWN_M: f32 = 190.0;
/// The most of them at once.
const MOST: usize = if cfg!(target_arch = "wasm32") { 14 } else { 30 };
/// The lanes are put together within this distance (m) of the fly, anew once it has gone so far.
const GATHER_M: f64 = 340.0;
const GATHER_AGAIN_M: f64 = 60.0;
/// This near the edge (m) of what is put together, a lane that ends goes on beyond.
const EDGE_M: f64 = 60.0;
/// Who lives about the fly is looked up anew once it has gone so far (m): that takes long.
const MOVED_M: f64 = 500.0;
/// How many of them may be made in one frame, whose meshes are new.
const NEW_A_FRAME: usize = 1;
/// A road or path is drawn about this high (m) over the ground.
const ROAD_M: f64 = 0.23;

/// The people riding about the fly.
#[derive(Resource, Default)]
pub struct Cyclists {
    local: Option<Riding>,
    /// Those made, of the locals they are among.
    shapes: HashMap<(u32, u8), Shape<Handle<Mesh>>>,
}

struct Riding {
    grid: Weak<RegionGrid>,
    riders: Riders,
    surfaces: RoadSurfaces,
    /// Where the fly was as the lanes were put together, and which tiles were shown.
    from: Option<(DVec2, u64)>,
    /// Who lives about where the fly was.
    locals: (DVec2, Locals),
    drawn: HashMap<u32, Drawn>,
}

/// One cyclist's entities, placed about a point near where they came on, for precision.
struct Drawn {
    root: Entity,
    body: Entity,
    origin: DVec3,
    who: Cyclist,
    parts: Vec<(Entity, Part)>,
}

/// What moves of a cyclist: half a leg on a side.
#[derive(Clone, Copy, Debug)]
enum Part {
    Wheel(usize),
    Cranks,
    Leg(usize, usize),
    Shoe(usize),
}

impl Part {
    fn place(self, p: &Posed) -> Transform {
        match self {
            Part::Wheel(k) => Transform::from_isometry(p.wheels[k]),
            Part::Cranks => Transform::from_isometry(p.cranks),
            Part::Leg(side, half) => {
                let (at, long) = p.legs[side][half];
                Transform::from_isometry(at).with_scale(Vec3::new(long, 1.0, 1.0))
            }
            Part::Shoe(side) => Transform::from_isometry(p.shoes[side]),
        }
    }
}

/// The surfaces that people ride on.
struct Ridden<'a> {
    scene: &'a TerrainScene,
    surfaces: ShownSurfaces<'a>,
}

impl Heights for Ridden<'_> {
    fn height_m(&self, at: DVec2, way: DVec2, over: Over, from: Option<f64>) -> Option<f64> {
        let TerrainScene { grid, settings, .. } = self.scene;
        let ground = f64::from(drawn_ground_m(grid, settings, at.x, at.y, 0));
        let drawn = |from| self.surfaces.about(at, |s| s.height_m(at, way, from));
        match over {
            Over::Ground(rise) => Some(ground + f64::from(rise)),
            // The one on the ground, not a highway's over it.
            Over::Road(rise) => drawn(Some(from.map_or(ground + ROAD_M, |y| y - f64::from(rise))))
                .or((!self.surfaces.is_spent()).then_some(ground + ROAD_M))
                .map(|y| y + f64::from(rise)),
            Over::Deck => drawn(from),
        }
    }
}

impl Cyclists {
    /// Where everyone is, and the way they go.
    pub fn riders(&self) -> impl Iterator<Item = &Rider> + Clone {
        self.local.iter().flat_map(|l| &l.riders.riders)
    }

    /// All of them as something to mind for what else drives, of which `traffic` is what they mind.
    pub(super) fn meet(&mut self, traffic: impl Iterator<Item = Vehicle>) -> Vec<Vehicle> {
        let riders = self.local.as_mut().map(|l| &mut l.riders);
        riders.map_or_else(Vec::new, |riders| {
            riders.traffic.clear();
            riders.traffic.extend(traffic);
            riders.riders.iter().map(Rider::vehicle).collect()
        })
    }

    fn clear(&mut self, commands: &mut Commands) {
        for drawn in self.local.take().into_iter().flat_map(|l| l.drawn) {
            commands.entity(drawn.1.root).try_despawn();
        }
    }
}

/// Has people ride about the fly, near the ground, in the years that people did.
pub(super) fn ride(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    tiles: Res<SettlementTiles>,
    fly: FlyEye,
    time: Res<Time<Virtual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut cyclists: ResMut<Cyclists>,
) {
    let near = scene.as_deref().zip(fly.spot()).and_then(|(scene, fly)| {
        let DVec3 { x, y, z } = fly.pos_m;
        let year: YearCe = scene.grid.spec.snapshot.date();
        let ground_m = f64::from(drawn_ground_m(&scene.grid, &scene.settings, x, z, 0));
        (ridden(year, Cycling::Much) && y < ground_m + CEILING_M).then_some((scene, fly.pos_m))
    });
    let grid = near.map(|(scene, _)| Arc::downgrade(&scene.grid));
    let stays = |l: &Riding| grid.as_ref().is_some_and(|g| l.grid.ptr_eq(g));
    if cyclists.local.as_ref().is_some_and(|l| !stays(l)) {
        cyclists.clear(&mut commands);
    }
    let (Some((scene, eye)), Some(grid)) = (near, grid) else {
        return;
    };
    let Cyclists { local, shapes } = &mut *cyclists;
    let at = eye.xz();
    let look = || {
        let geo = render_to_geo(scene.grid.spec.frame().local_to_dir(at.x, at.y));
        (at, Locals::at(geo, scene.grid.spec.snapshot.year()))
    };
    let local = local.get_or_insert_with(|| {
        shapes.clear();
        Riding {
            grid,
            riders: Riders::new(time.elapsed().as_millis() as u64, MOST),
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
    /// Puts the tiles' lanes about `eye` together anew if the fly or the tiles have changed.
    fn gather(&mut self, eye: DVec2, tiles: &SettlementTiles) {
        let now = tiles.shown_revision;
        let stays =
            |(at, revision): (DVec2, u64)| revision == now && at.distance(eye) < GATHER_AGAIN_M;
        if self.from.is_some_and(stays) {
            return;
        }
        let near = |lane: &&Lane| lane.ends.iter().any(|p| p.distance(eye) < GATHER_M);
        let mut lanes: Vec<Lane> = Vec::new();
        for (key, _) in timefly_settlement::tiles::needed_settlement_tiles(eye, GATHER_M) {
            let tile = tiles.shown.get(&key);
            let all = tile.into_iter().flat_map(|t| t.layout.survey.rides.iter());
            lanes.extend(all.filter(near));
        }
        self.riders
            .follow(Lanes::joined(&lanes, (eye, GATHER_M - EDGE_M)));
        self.from = Some((eye, now));
    }

    /// Puts each rider's entities where they are, and takes away those of the riders gone.
    fn draw(
        &mut self,
        commands: &mut Commands,
        shapes: &mut HashMap<(u32, u8), Shape<Handle<Mesh>>>,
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
                    let key = (rider.id.wrapping_mul(7) % CYCLISTS, rider.busy);
                    let who = Cyclist::new(key.0, cycling(key.1), &self.locals.1);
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
            let pose = drawn.who.pose(rider.ridden_m);
            for (entity, part) in &drawn.parts {
                commands.entity(*entity).insert(part.place(&pose));
            }
        }
    }
}

/// A rider's place about `origin`: along their way, up or down it, and leaning into a turn.
fn placed(rider: &Rider, origin: DVec3) -> Transform {
    let ahead = rider.ahead.as_vec2();
    let turn = Quat::from_rotation_y((-ahead.y).atan2(ahead.x))
        * Quat::from_rotation_z(rider.climb.atan() as f32)
        * Quat::from_rotation_x(rider.lean as f32);
    Transform::from_translation((rider.at - origin).as_vec3()).with_rotation(turn)
}

fn spawn(
    commands: &mut Commands,
    origin: DVec3,
    who: Cyclist,
    shape: &Shape<Handle<Mesh>>,
) -> Drawn {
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
    add(&shape.cranks, Part::Cranks);
    for k in [0, 1] {
        add(&shape.wheels[k], Part::Wheel(k));
        add(&shape.shoe, Part::Shoe(k));
        for (half, leg) in shape.legs.iter().enumerate() {
            add(leg, Part::Leg(k, half));
        }
    }
    Drawn {
        root,
        body,
        origin,
        who,
        parts,
    }
}

#[cfg(test)]
#[path = "tests/cyclists.rs"]
mod tests;
