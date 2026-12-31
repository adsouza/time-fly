//! The famous wrecks ([`timefly_core::landmarks::wrecks`]) on the bed: each is built when the nymph
//! comes within reach of it, as it lies at the region's date, and is solid to swim round, along
//! and into.
//!
//! Their models are [`timefly_underwater_models::wrecks`].

use std::collections::{HashMap, VecDeque};

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec3, Vec3Swizzles};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use timefly_core::discoveries::kinds::Find;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::landmarks::wrecks::{Ship, State, Wreck, lying, place};
use timefly_core::region::grid::RegionSpec;
use timefly_underwater_models::wrecks::plates::Plates;
use timefly_underwater_models::wrecks::{Job, Made, jobs};

use super::submerged::{SubmergedMaterial, growth_material};
use crate::application::dive::DiveState;
use crate::application::flight::FlyEye;
use crate::application::view::DrawnRegion;
use crate::scatter::ScatterAnchor;
use crate::scene::TERRAIN_LAYER;
use crate::spotting::{Sight, Sights};

/// A wreck is built once the nymph is this near its ends (m), far out of sight.
const NEAR_M: f64 = 250.0;
/// Half the thickness (m) of what is in the nymph's way.
const HALF_THICK_M: f32 = 0.05;
/// A wreck on the bed near the nymph.
#[derive(Component, Clone, Debug)]
pub struct SunkenWreck {
    pub ship: Ship,
    /// The region and date it was laid in.
    spec: RegionSpec,
    /// Its middle on the bed (region-local, m).
    at: DVec3,
    plates: Plates,
}

impl SunkenWreck {
    /// What of it is within `reach_m` of the nymph at `eye`.
    pub fn obstacles(&self, eye: DVec3, reach_m: f32) -> impl Iterator<Item = Obstacle> {
        let at = self.at;
        self.plates
            .near((eye - at).as_vec3(), reach_m)
            .into_iter()
            .map(move |plate| Obstacle::Plate {
                corners_m: plate.map(|p| (at + p.as_dvec3()).as_vec3()),
                half_thick_m: HALF_THICK_M,
            })
    }
}

/// How much more light than a stone's shade a hull shows where it faces the nymph.
const HULL_LIGHT: f32 = 4.0;

/// The wrecks' material: a hull has the murk behind it on every side, and in the sea's own light its
/// rust would be as dark as the water.
fn hull_material() -> SubmergedMaterial {
    let mut material = growth_material();
    let look = &mut material.extension.look;
    look.facing.x = HULL_LIGHT * look.light.x;
    material
}

/// A wreck being built for the bed.
pub(super) struct Building {
    spec: RegionSpec,
    waiting: VecDeque<Job>,
    running: Vec<Task<Made>>,
    made: Made,
}

/// The most of a wreck's parts begun in one frame: on the web a task holds up the page's one thread.
const BEGUN: usize = if cfg!(target_arch = "wasm32") { 1 } else { 8 };

impl Building {
    /// Starts to build `wreck` as it lies in the region of `spec`.
    fn new(wreck: &'static Wreck, state: State, spec: RegionSpec) -> Building {
        let years = spec.snapshot.year().0 - wreck.sank().0;
        Building {
            spec,
            waiting: jobs(wreck, state, years as f32).into(),
            running: Vec::new(),
            made: Made::default(),
        }
    }

    /// Takes in what is ready and begins more. True once all of it is there.
    fn goes_on(&mut self) -> bool {
        self.running.retain_mut(|task| {
            let Some(more) = block_on(poll_once(task)) else {
                return true;
            };
            self.made.parts.extend(more.parts);
            self.made.solid.extend(more.solid);
            false
        });
        let begun = self.waiting.len().min(BEGUN);
        let pool = AsyncComputeTaskPool::get();
        let next = self.waiting.drain(..begun);
        self.running
            .extend(next.map(|job| pool.spawn(async move { job() })));
        self.running.is_empty()
    }
}

/// Lays the wrecks near the nymph on the bed, and takes them up when it leaves the water.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn lay_wrecks(
    mut commands: Commands,
    dive: Res<DiveState>,
    fly: FlyEye,
    region: Option<Res<DrawnRegion>>,
    mut material: Local<Option<Handle<SubmergedMaterial>>>,
    mut building: Local<HashMap<Ship, Building>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SubmergedMaterial>>,
    laid: Query<(Entity, &SunkenWreck)>,
) {
    let Some(((_, spot), region)) = dive.view().zip(fly.spot()).zip(region) else {
        for (entity, _) in &laid {
            commands.entity(entity).despawn();
        }
        building.clear();
        return;
    };
    let spec = region.grid.spec;
    let mut near: HashMap<Ship, (&'static Wreck, State, DVec3)> = lying(spec.snapshot)
        .filter_map(|(wreck, state)| {
            let at = place(wreck, &spec)?;
            let away_m = at.distance(spot.pos_m.xz());
            let at = DVec3::new(at.x, wreck.bed_m(0.0), at.y);
            (away_m < NEAR_M + wreck.length_m / 2.0).then_some((wreck.ship, (wreck, state, at)))
        })
        .collect();
    for (entity, there) in &laid {
        if there.spec != spec || near.remove(&there.ship).is_none() {
            commands.entity(entity).despawn();
        }
    }
    building.retain(|ship, b| b.spec == spec && near.contains_key(ship));
    for (ship, (wreck, state, at)) in near {
        let going = building
            .entry(ship)
            .or_insert_with(|| Building::new(wreck, state, spec));
        if !going.goes_on() {
            continue;
        }
        let made = building.remove(&ship).map(|b| b.made).unwrap_or_default();
        let ahead = wreck.ahead();
        let turn = Quat::from_rotation_y(-ahead.y.atan2(ahead.x) as f32);
        let plates = Plates::new(made.solid.iter().map(|t| t.map(|p| turn * p)).collect());
        let material = material
            .get_or_insert_with(|| materials.add(hull_material()))
            .clone();
        commands
            .spawn((
                Name::new(format!("Wreck{ship:?}")),
                SunkenWreck {
                    ship,
                    spec,
                    at,
                    plates,
                },
                ScatterAnchor { local_m: at },
                sights(wreck, at),
                Transform::from_rotation(turn),
                Visibility::default(),
                RenderLayers::layer(TERRAIN_LAYER),
            ))
            .with_children(|wreck| {
                for part in made.parts {
                    let mesh = meshes.add(part.mesh);
                    for at in part.at {
                        let mut stands = wreck.spawn((
                            Mesh3d(mesh.clone()),
                            MeshMaterial3d(material.clone()),
                            at,
                            NotShadowCaster,
                            RenderLayers::layer(TERRAIN_LAYER),
                        ));
                        if let Some([from, to]) = part.seen_m {
                            stands.insert(VisibilityRange::abrupt(from, to));
                        }
                    }
                }
            });
    }
}

/// Where along its hull the nymph may recognise `wreck`, whose middle is at `at`: a ship is far
/// longer than one sees under water.
fn sights(wreck: &Wreck, at: DVec3) -> Sights {
    let count = (wreck.length_m / 8.0).ceil() as i32;
    let ahead = wreck.ahead();
    let along = (0..=count).map(|k| (f64::from(k) / f64::from(count) - 0.5) * wreck.length_m);
    let sights = along.map(|m| Sight {
        find: Find::wreck(wreck.ship),
        at_m: DVec3::new(at.x + ahead.x * m, wreck.bed_m(m) + 2.0, at.z + ahead.y * m),
        size_m: 6.0,
    });
    Sights(sights.collect())
}

#[cfg(test)]
mod tests;
