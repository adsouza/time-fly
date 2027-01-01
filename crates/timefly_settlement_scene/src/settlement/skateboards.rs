//! Adults skateboarding along sidewalks near the fly: bridges collinear sidewalks across streets,
//! yields at intersections only when motor vehicles are crossing their path
//! ([`timefly_core::transport::skateboards`]), and animates wheel axles and pushing/cruising poses
//! ([`timefly_settlement::skateboards`]).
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
use timefly_core::settlement::sites::drawn_water;
use timefly_core::terrain::drawn_ground_m;
use timefly_core::transport::bikes::Vehicle;
use timefly_core::transport::scooters::{Over as WalkOver, Walk};
use timefly_core::transport::skateboards::{
    Heights, Rider, Riders, Sidewalks, Surface, ridden as skated,
};
use timefly_settlement::buses::Locals;
use timefly_settlement::roads::paved_m;
use timefly_settlement::skateboards::{Posed, SKATEBOARDS, Shape, Skater};

use super::buses::Buses;
use super::road_surfaces::{RoadSurfaces, ShownSurfaces};
use super::tiles::{SettlementTileKey, SettlementTiles};
use crate::application::flight::FlyEye;
use crate::people::{daylit, head_on};
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::terrain::TerrainScene;

/// Adults skateboard only while the fly is near street level (m above ground).
const CEILING_M: f64 = 160.0;
/// Visibility cutoff distance (m).
const DRAWN_M: f32 = 150.0;
/// Maximum simultaneous adult skateboarders.
const MOST: usize = if cfg!(target_arch = "wasm32") { 8 } else { 16 };
/// Sidewalks are gathered within this radius (m) of the fly, refreshed after moving `GATHER_AGAIN_M`.
const GATHER_M: f64 = 280.0;
const GATHER_AGAIN_M: f64 = 55.0;
/// Tracks ending closer than this (m) to the gather boundary are treated as continuing outside.
const EDGE_M: f64 = 55.0;
/// Distance (m) before recomputing local appearance and garb.
const MOVED_M: f64 = 500.0;
/// Maximum new skateboarder mesh sets built per frame.
const NEW_A_FRAME: usize = 1;
/// Fallback heights (m) above drawn ground for footways and carriageway crossings.
const PATH_RISE_M: f64 = 0.19;
const ROAD_RISE_M: f64 = 0.23;

/// Adults skateboarding along sidewalks around the fly.
#[derive(Resource, Default)]
pub struct Skateboards {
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
    who: Skater,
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
    fn height_m(&self, at: DVec2, way: DVec2, surface: Surface, from: Option<f64>) -> Option<f64> {
        let TerrainScene { grid, settings, .. } = self.scene;
        let ground = f64::from(drawn_ground_m(grid, settings, at.x, at.y, 0));
        match surface {
            Surface::Sidewalk(WalkOver::Slab {
                fallback_rise,
                paved,
            }) => self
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
            Surface::Sidewalk(WalkOver::Path) => self
                .surfaces
                .about(at, |s| s.height_m(at, way, from))
                .or((!self.surfaces.is_spent()).then_some(ground + PATH_RISE_M)),
            Surface::Crossing => self
                .surfaces
                .about(at, |s| s.height_m(at, way.perp(), from))
                .or_else(|| self.surfaces.about(at, |s| s.height_m(at, way, from)))
                .or((!self.surfaces.is_spent()).then_some(ground + ROAD_RISE_M)),
        }
    }
}

impl Skateboards {
    /// All active skateboarders around the fly.
    pub fn riders(&self) -> impl Iterator<Item = &Rider> + Clone {
        self.local.iter().flat_map(|l| &l.riders.riders)
    }

    /// Returns only mid-crossing skaters so street vehicles yield without stopping for skaters
    /// waiting on the sidewalk.
    pub(super) fn crossing_vehicles(&self) -> impl Iterator<Item = Vehicle> + '_ {
        self.local
            .iter()
            .flat_map(|l| &l.riders.riders)
            .filter(|r| r.crossing)
            .map(Rider::vehicle)
    }

    #[cfg(test)]
    pub(super) fn set_traffic(&mut self, traffic: impl Iterator<Item = Vehicle>) {
        if let Some(local) = self.local.as_mut() {
            local.riders.traffic.clear();
            local.riders.traffic.extend(traffic);
        }
    }

    fn clear(&mut self, commands: &mut Commands) {
        for drawn in self.local.take().into_iter().flat_map(|l| l.drawn) {
            commands.entity(drawn.1.root).try_despawn();
        }
    }
}

/// Steps and draws adults skateboarding on sidewalks near the fly.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn ride(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    tiles: Res<SettlementTiles>,
    fly: FlyEye,
    time: Res<Time<Virtual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    buses: Option<Res<Buses>>,
    mut skateboards: ResMut<Skateboards>,
) {
    let near = scene.as_deref().zip(fly.spot()).and_then(|(scene, fly)| {
        let DVec3 { x, y, z } = fly.pos_m;
        let year: YearCe = scene.grid.spec.snapshot.date();
        let ground_m = f64::from(drawn_ground_m(&scene.grid, &scene.settings, x, z, 0));
        (skated(year) && y < ground_m + CEILING_M).then_some((scene, fly.pos_m))
    });
    let grid = near.map(|(scene, _)| Arc::downgrade(&scene.grid));
    let stays = |l: &Riding| grid.as_ref().is_some_and(|g| l.grid.ptr_eq(g));
    if skateboards.local.as_ref().is_some_and(|l| !stays(l)) {
        skateboards.clear(&mut commands);
    }
    let (Some((scene, eye)), Some(grid)) = (near, grid) else {
        return;
    };
    let Skateboards { local, shapes } = &mut *skateboards;
    let at = eye.xz();
    let look = || {
        let geo = render_to_geo(scene.grid.spec.frame().local_to_dir(at.x, at.y));
        (at, Locals::at(geo, scene.grid.spec.snapshot.year()))
    };
    let local = local.get_or_insert_with(|| {
        shapes.clear();
        Riding {
            grid,
            riders: Riders::new(time.elapsed().as_millis() as u64 ^ 0x5ca7, MOST),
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
    local.gather(at, &tiles, scene);
    if let Some(buses) = buses.as_deref() {
        local.riders.traffic.clear();
        local.riders.traffic.extend(buses.motor_vehicles());
    }
    let ridden = Ridden {
        scene,
        surfaces: local.surfaces.shown(&tiles),
    };
    local.riders.step(time.delta_secs_f64(), eye.xz(), &ridden);
    local.draw(&mut commands, shapes, &mut meshes);
}

fn crosses_street(
    scene: &TerrainScene,
    tiles: &SettlementTiles,
    surfaces: &ShownSurfaces<'_>,
    mid: DVec2,
    way: DVec2,
    over: WalkOver,
) -> bool {
    let tile = tiles.shown.get(&SettlementTileKey::containing(mid));
    if matches!(over, WalkOver::Slab { paved: false, .. }) {
        return drawn_water(&scene.grid, mid.x, mid.y).is_none()
            && surfaces
                .about(mid, |s| s.slab_height_m(mid, None))
                .is_none()
            && tile.is_none_or(|t| !t.layout.survey.blocks.contains(mid));
    }
    surfaces
        .about(mid, |s| s.height_m(mid, way.perp(), None))
        .is_some()
        || tile.is_some_and(|t| t.layout.survey.streets.crosses(mid, way))
}

impl Riding {
    fn gather(&mut self, eye: DVec2, tiles: &SettlementTiles, scene: &TerrainScene) {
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
        let surfaces = self.surfaces.shown(tiles);
        let joined = Sidewalks::joined(&walks, (eye, GATHER_M - EDGE_M), |mid, way, over| {
            crosses_street(scene, tiles, &surfaces, mid, way, over)
        });
        self.riders.follow(joined);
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
                    let key = rider.id.wrapping_mul(13) % SKATEBOARDS;
                    let who = Skater::new(key, &self.locals.1);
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
            let pose = drawn.who.pose(rider.ridden_m, rider.speed, rider.waiting);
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

fn spawn(
    commands: &mut Commands,
    origin: DVec3,
    who: Skater,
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
#[path = "tests/skateboards.rs"]
mod tests;
