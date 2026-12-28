//! The container docks about the fly ([`timefly_core::transport::docks`]): lays out the berths
//! near it, and puts the cranes, the trucks and the containers they carry where the core's
//! motion says.

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use bevy::camera::visibility::RenderLayers;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::deep_time::{CalendarYear, YearCe};
use timefly_core::discoveries::Find;
use timefly_core::geo::render_to_geo;
use timefly_core::region::grid::RegionGrid;
use timefly_core::transport::docks::cycle::{JOBS, Spot, Work};
use timefly_core::transport::docks::{self, Berth, DECK_M, TALL_M, mix};
use timefly_core::transport::trucks::Tractor;
use timefly_core::transport::trucks::liveries::LIVERIES;
use timefly_settlement::docks::{
    FRAME_M, frame, ropes, solids, stacks, standing, trolley, trolley_m,
};
use timefly_settlement::trucks::{BLACK, manners};

use super::trucks::look::{Look, Looks, Painted};
use super::trucks::{SMALL_PARTS_M, drawn_to};
use crate::application::flight::FlyEye;
use crate::audio::{Cue, SoundLoop, Voice};
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::mobile::{Body, Bounds, TrackOrigin};
use crate::spotting::Spottable;
use crate::terrain::TerrainScene;

/// Berths are drawn within this distance (m) of the fly, and taken away this much farther.
const SHOWN_M: f64 = if cfg!(target_arch = "wasm32") {
    3_500.0
} else {
    6_000.0
};
const KEPT_M: f64 = 500.0;
/// The most berths drawn at once, the nearest.
const MOST: usize = if cfg!(target_arch = "wasm32") { 6 } else { 24 };
/// Within this distance (m) cranes and trucks move, and are heard.
const WORKING_M: f64 = 3_000.0;
const HEARD_M: f64 = 500.0;
/// The parts that move are drawn this far (m).
const MOVING_M: f32 = 3_500.0;

/// The container docks of the region shown.
#[derive(Resource, Default)]
pub struct Docks {
    land: Option<Land>,
    gear: Option<Gear>,
}

struct Land {
    grid: Weak<RegionGrid>,
    year: CalendarYear,
    tractor: Tractor,
    berths: Vec<Berth>,
    shown: HashMap<u32, Shown>,
}

/// A berth's entities.
struct Shown {
    root: Entity,
    cranes: Vec<Crane>,
}

/// The entities of the work at one crane.
struct Crane {
    /// The quay crane's and the yard crane's.
    lifts: [Lift; 2],
    /// Each truck's tractor and trailer.
    trucks: [[Entity; 2]; 2],
    containers: Vec<Entity>,
}

struct Lift {
    trolley: Entity,
    frame: Entity,
    ropes: Entity,
}

/// What the cranes' moving parts are drawn with, and every company's container by itself.
struct Gear {
    materials: HashMap<[u8; 3], Handle<StandardMaterial>>,
    trolleys: [Vec<Painted>; 2],
    frame: Vec<Painted>,
    ropes: Vec<Painted>,
    containers: Vec<Handle<Mesh>>,
}

type Meshes<'a> = &'a mut Assets<Mesh>;
type Materials<'a> = &'a mut Assets<StandardMaterial>;

impl Gear {
    fn new(meshes: Meshes, materials: Materials) -> Gear {
        let mut gear = Gear {
            materials: HashMap::new(),
            trolleys: default(),
            frame: Vec::new(),
            ropes: Vec::new(),
            containers: Vec::new(),
        };
        gear.trolleys = [true, false].map(|cabin| gear.paint(trolley(cabin), meshes, materials));
        gear.frame = gear.paint(frame(), meshes, materials);
        gear.ropes = gear.paint(vec![(BLACK, ropes())], meshes, materials);
        gear.containers = (0..LIVERIES.len())
            .map(|k| meshes.add(stacks::single(k)))
            .collect();
        gear
    }

    /// Meshes with their colours' materials.
    fn paint(
        &mut self,
        parts: Vec<([u8; 3], Mesh)>,
        meshes: Meshes,
        materials: Materials,
    ) -> Vec<Painted> {
        let mut painted = Vec::new();
        for (colour, mesh) in parts {
            let material = self.materials.entry(colour).or_insert_with(|| {
                materials.add(StandardMaterial {
                    perceptual_roughness: 0.7,
                    alpha_mode: crate::scene::FADES,
                    ..crate::landmarks::material(colour)
                })
            });
            painted.push((meshes.add(mesh), material.clone(), false));
        }
        painted
    }
}

impl Docks {
    /// The berths of the region, for pictures.
    pub fn berths(&self) -> impl Iterator<Item = &Berth> {
        self.land.iter().flat_map(|l| &l.berths)
    }

    fn clear(&mut self, commands: &mut Commands) {
        for shown in self.land.take().into_iter().flat_map(|l| l.shown) {
            commands.entity(shown.1.root).try_despawn();
        }
    }
}

/// How far from `eye` the nearest part of a berth is (m).
fn away(berth: &Berth, eye: DVec2) -> f64 {
    let at = berth.local(eye);
    let half = f64::from(berth.length_m) / 2.0;
    let near = DVec2::new(
        at.x.clamp(-half, half),
        at.y.clamp(-f64::from(berth.depth_m), 50.0),
    );
    near.distance(at)
}

fn placed(spot: Spot) -> Transform {
    Transform::from_translation(spot.at).with_rotation(Quat::from_rotation_y(spot.yaw))
}

/// Shows the docks about the fly, and lets their cranes work.
pub(super) fn work(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: FlyEye,
    time: Res<Time<Virtual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    (mut materials, mut images): (ResMut<Assets<StandardMaterial>>, ResMut<Assets<Image>>),
    (mut docks, mut looks): (ResMut<Docks>, ResMut<Looks>),
) {
    let Some((scene, fly)) = scene.zip(fly.spot()) else {
        if docks.land.is_some() {
            docks.clear(&mut commands);
        }
        return;
    };
    let grid = Arc::downgrade(&scene.grid);
    if docks.land.as_ref().is_some_and(|l| !l.grid.ptr_eq(&grid)) {
        docks.clear(&mut commands);
    }
    let Docks { land, gear } = &mut *docks;
    let land = land.get_or_insert_with(|| Land::new(grid, &scene.grid));
    if land.berths.is_empty() {
        return;
    }
    let eye = fly.pos_m.xz();
    land.forget(&mut commands, eye);
    if let Some(berth) = land.next(eye) {
        let look = looks.get(&mut meshes, &mut materials, &mut images);
        let gear = gear.get_or_insert_with(|| Gear::new(&mut meshes, &mut materials));
        let still = gear.paint(standing(&berth), &mut meshes, &mut materials);
        let stacks = meshes.add(stacks::mesh(&berth, land.year));
        let shown = Yard {
            commands: &mut commands,
            berth: &berth,
            look,
            gear,
            land,
        }
        .lay(still, stacks);
        land.shown.insert(berth.id, shown);
    }
    land.step(&mut commands, eye, time.elapsed_secs_f64());
}

impl Land {
    fn new(grid: Weak<RegionGrid>, region: &RegionGrid) -> Land {
        let spec = &region.spec;
        let year = spec.snapshot.year();
        let middle = render_to_geo(spec.frame().local_to_dir(0.0, 0.0));
        Land {
            grid,
            year,
            tractor: manners(middle, YearCe(f64::from(year.get()))).tractor,
            berths: docks::for_region(spec)
                .iter()
                .flat_map(|dock| dock.berths().collect::<Vec<_>>())
                .collect(),
            shown: HashMap::new(),
        }
    }

    /// Takes away the berths that are far off now.
    fn forget(&mut self, commands: &mut Commands, eye: DVec2) {
        let berths = &self.berths;
        self.shown.retain(|id, shown| {
            let berth = berths.iter().find(|b| b.id == *id);
            let keep = berth.is_some_and(|b| away(b, eye) < SHOWN_M + KEPT_M);
            if !keep {
                commands.entity(shown.root).try_despawn();
            }
            keep
        });
    }

    /// The nearest berth that isn't shown yet: one a frame.
    fn next(&self, eye: DVec2) -> Option<Berth> {
        if self.shown.len() >= MOST {
            return None;
        }
        let new = self
            .berths
            .iter()
            .filter(|b| !self.shown.contains_key(&b.id));
        new.map(|b| (b, away(b, eye)))
            .filter(|(_, far)| *far < SHOWN_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(b, _)| *b)
    }

    /// Puts everything that moves near `eye` where it is `t` seconds after the start.
    fn step(&self, commands: &mut Commands, eye: DVec2, t: f64) {
        for berth in &self.berths {
            let Some(shown) = self.shown.get(&berth.id) else {
                continue;
            };
            let far = away(berth, eye);
            if far > WORKING_M {
                continue;
            }
            for (k, crane) in shown.cranes.iter().enumerate() {
                let work = Work::at(berth, k, t);
                crane.pose(commands, &work, self.tractor);
                crane.sound(commands, &work, far < HEARD_M, self.tractor);
            }
        }
    }
}

impl Crane {
    fn pose(&self, commands: &mut Commands, work: &Work, tractor: Tractor) {
        let mut put = |entity: Entity, at: Transform| {
            commands.entity(entity).insert(at);
        };
        let heights = trolley_m(work.berth);
        for ((lift, at), high) in self
            .lifts
            .iter()
            .zip([work.crane(), work.yard_crane()])
            .zip(heights)
        {
            put(lift.trolley, Transform::from_translation(at.with_y(high)));
            put(lift.frame, Transform::from_translation(at));
            let foot = at + Vec3::Y * (TALL_M + FRAME_M - 0.4);
            let long = (high - foot.y).max(0.1);
            let ropes = Transform::from_translation(foot).with_scale(Vec3::new(1.0, long, 1.0));
            put(lift.ropes, ropes);
        }
        for (k, truck) in self.trucks.iter().enumerate() {
            let rig = work.truck(k, tractor);
            put(truck[0], placed(rig.tractor));
            put(truck[1], placed(rig.trailer));
        }
        for (i, container) in self.containers.iter().enumerate() {
            put(*container, placed(work.container(i as u32)));
        }
    }

    /// The hum of the crane, and the engine of the truck nearer to the quay.
    fn sound(&self, commands: &mut Commands, work: &Work, near: bool, tractor: Tractor) {
        let sounds = [
            (
                self.lifts[0].trolley,
                work.crane(),
                Voice::pitched(Cue::ElectricTrain, 0.55).at(-12.0),
            ),
            (
                self.trucks[0][0],
                work.truck(0, tractor).tractor.at,
                Voice::pitched(Cue::DieselTrain, 0.95).at(-9.0),
            ),
        ];
        for (entity, at, voice) in sounds {
            let mut entity = commands.entity(entity);
            if near {
                let at_m = region(work.berth, at);
                entity.insert(SoundLoop { voice, at_m });
            } else {
                entity.remove::<SoundLoop>();
            }
        }
    }
}

/// A point of a berth's axes in the region.
fn region(berth: &Berth, at: Vec3) -> DVec3 {
    let flat = berth.origin + berth.along * f64::from(at.x) + berth.out * f64::from(at.z);
    DVec3::new(flat.x, f64::from(at.y), flat.y)
}

/// Lays out a berth.
struct Yard<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    berth: &'a Berth,
    look: &'a Look,
    gear: &'a Gear,
    land: &'a Land,
}

impl Yard<'_, '_, '_> {
    fn lay(mut self, still: Vec<Painted>, stacks: Handle<Mesh>) -> Shown {
        let berth = self.berth;
        let origin = DVec3::new(berth.origin.x, 0.0, berth.origin.y);
        let root = self
            .commands
            .spawn((
                ScatterAnchor { local_m: origin },
                Transform::default(),
                Visibility::Inherited,
            ))
            .id();
        let axis = |d: DVec2| Vec3::new(d.x as f32, 0.0, d.y as f32);
        let turn = Mat3::from_cols(axis(berth.along), Vec3::Y, axis(berth.out));
        let bounds = solids(berth).into_iter();
        let body = Body {
            parts: bounds
                .map(|(centre, half)| Bounds { centre, half })
                .collect(),
            occupant: None,
            previous: None,
        };
        let yard = self
            .commands
            .spawn((
                ChildOf(root),
                Transform::from_rotation(Quat::from_mat3(&turn).normalize()),
                Visibility::Inherited,
                TrackOrigin(berth.origin),
                body,
            ))
            .id();
        for part in still {
            self.draw(yard, &part, SHOWN_M as f32);
        }
        let lettered = (stacks, self.look.lettered.clone(), false);
        self.draw(yard, &lettered, SHOWN_M as f32);
        let cranes = if berth.empty { 0 } else { berth.class.cranes };
        let cranes = (0..cranes as usize)
            .map(|k| {
                let crane = self.crane(yard, k as u32);
                crane.pose(self.commands, &Work::at(berth, k, 0.0), self.land.tractor);
                crane
            })
            .collect();
        for x in berth.cranes() {
            let middle = Transform::from_xyz(x, DECK_M + berth.class.boom / 2.0, -8.0);
            self.commands.spawn((
                ChildOf(yard),
                middle,
                Visibility::Inherited,
                Spottable::new(Find::container_crane(), berth.class.boom),
            ));
        }
        Shown { root, cranes }
    }

    fn draw(&mut self, parent: Entity, (mesh, material, small): &Painted, range: f32) {
        let range = if *small { SMALL_PARTS_M } else { range };
        self.commands.spawn((
            ChildOf(parent),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
            drawn_to(range),
        ));
    }

    /// Something that moves by itself, made of `parts`.
    fn mover(&mut self, yard: Entity, parts: &[Painted]) -> Entity {
        let entity = self
            .commands
            .spawn((ChildOf(yard), Transform::default(), Visibility::Inherited))
            .id();
        for part in parts {
            self.draw(entity, part, MOVING_M);
        }
        entity
    }

    fn crane(&mut self, yard: Entity, k: u32) -> Crane {
        let gear = self.gear;
        let lifts = [0, 1].map(|which| Lift {
            trolley: self.mover(yard, &gear.trolleys[which]),
            frame: self.mover(yard, &gear.frame),
            ropes: self.mover(yard, &gear.ropes),
        });
        let seed = mix(self.berth.seed ^ k);
        let kind = self.look.kind(self.land.tractor);
        let trucks = [0, 1].map(|n| {
            let paint = &self.look.paints[(seed as usize + n) % self.look.paints.len()];
            let cab: Painted = (kind.paint.clone(), paint.clone(), false);
            let tractor: Vec<Painted> = kind.tractor.iter().cloned().chain([cab]).collect();
            [self.mover(yard, &tractor), self.mover(yard, &kind.trailer)]
        });
        let containers = (0..JOBS)
            .map(|i| {
                let livery = stacks::livery(seed.wrapping_add(i), self.land.year);
                let mesh = gear.containers[livery].clone();
                self.mover(yard, &[(mesh, self.look.lettered.clone(), false)])
            })
            .collect();
        Crane {
            lifts,
            trucks,
            containers,
        }
    }
}

#[cfg(test)]
#[path = "tests/docks.rs"]
mod tests;
