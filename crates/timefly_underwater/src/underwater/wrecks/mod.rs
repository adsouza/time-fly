//! The famous wrecks ([`timefly_core::landmarks::wrecks`]) on the bed: each is built when the nymph
//! comes within reach of it, as it lies at the region's date, and is solid to swim round, along
//! and into.
//!
//! [`hulk`] is what they are built from; [`steel`], [`freighters`], [`warships`], [`timber`] and
//! [`galleons`] the ships; [`towns`] the two towns that sank; and [`stow`] keeps their loose cargo and
//! fallen blocks apart. [`art`] is the sculptures that lie among them in the table.

mod art;
mod freighters;
mod galleons;
mod hulk;
mod steel;
mod stow;
mod timber;
mod towns;
mod warships;

use std::collections::{HashMap, HashSet, VecDeque};

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::light::NotShadowCaster;
use bevy::math::{DVec3, Vec3Swizzles};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use timefly_core::discoveries::kinds::Find;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::landmarks::wrecks::{Ship, State, Wreck, lying, place};
use timefly_core::region::grid::RegionSpec;

use self::hulk::{Hulk, Sea};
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
/// The side (m) of the boxes its solid parts are sorted into.
const CELL_M: f32 = 4.0;

/// How a wreck was put on the bed.
#[derive(Clone, Copy)]
enum Seat {
    /// Laid over as its list says, its lowest part this deep (m) in the bed.
    Listing(f32),
    /// Built as it lies, this deep (m) in the bed.
    AsBuilt(f32),
}

/// The model of `ship`, how it sits and the sea it lies in.
fn build(ship: Ship, state: State) -> (Hulk, Seat, Sea) {
    use Seat::{AsBuilt, Listing};
    match ship {
        Ship::Uluburun => (timber::uluburun(state), AsBuilt(0.05), Sea::TEMPERATE),
        Ship::Antikythera => (timber::antikythera(state), AsBuilt(0.1), Sea::TEMPERATE),
        Ship::NanhaiOne => {
            let deep = if state == State::Whole { 0.8 } else { 2.5 };
            (timber::nanhai(state), AsBuilt(deep), Sea::BRACKISH)
        }
        Ship::MaryRose => (timber::mary_rose(state), Listing(2.4), Sea::COLD),
        Ship::Vasa => (timber::vasa(state), AsBuilt(2.0), Sea::BRACKISH),
        Ship::QueenAnnesRevenge => (
            timber::queen_annes_revenge(state),
            AsBuilt(0.1),
            Sea::TEMPERATE,
        ),
        Ship::Rhone => (steel::rhone(state), AsBuilt(0.2), Sea::CORAL),
        Ship::Yongala => (steel::yongala(state), Listing(1.2), Sea::CORAL),
        Ship::EmpressOfIreland => (steel::empress(state), Listing(2.5), Sea::COLD),
        Ship::Thistlegorm => (steel::thistlegorm(state), AsBuilt(0.4), Sea::CORAL),
        Ship::PresidentCoolidge => (steel::coolidge(state), Listing(1.5), Sea::CORAL),
        Ship::Zenobia => (steel::zenobia(state), Listing(0.8), Sea::TEMPERATE),
        Ship::CedarPride => (steel::cedar_pride(state), AsBuilt(0.0), Sea::CORAL),
        Ship::Atocha => (galleons::atocha(state), AsBuilt(0.1), Sea::CORAL),
        Ship::Batavia => (galleons::batavia(state), AsBuilt(0.1), Sea::CORAL),
        Ship::Carnatic => (freighters::carnatic(state), AsBuilt(0.6), Sea::CORAL),
        Ship::Karlsruhe => (warships::karlsruhe(state), AsBuilt(0.6), Sea::COLD),
        Ship::Arizona => (warships::arizona(state), Listing(7.5), Sea::HARBOUR),
        Ship::FujikawaMaru => (freighters::fujikawa(state), AsBuilt(0.8), Sea::CORAL),
        Ship::Liberty => (freighters::liberty(state), AsBuilt(0.9), Sea::CORAL),
        Ship::SpiegelGrove => (warships::spiegel_grove(state), AsBuilt(0.5), Sea::CORAL),
        Ship::ThonisHeracleion => (towns::thonis(), AsBuilt(0.0), Sea::TEMPERATE),
        Ship::Canopus => (towns::canopus(), AsBuilt(0.0), Sea::TEMPERATE),
        Ship::ChristOfTheAbyss
        | Ship::ChristOfKeyLargo
        | Ship::ChristOfMolinere
        | Ship::OceanAtlas
        | Ship::MusaManchones
        | Ship::MusaNizuc => {
            unreachable!("sculptures are carved ([`art::jobs`])")
        }
    }
}

/// A mesh of a wreck, and everywhere it stands about the wreck's middle.
pub(super) struct Part {
    mesh: Mesh,
    at: Vec<Transform>,
    /// Between which distances (m) it is drawn, if not from everywhere.
    seen_m: Option<[f32; 2]>,
}

impl Part {
    fn whole(mesh: Mesh) -> Part {
        Part {
            mesh,
            at: vec![Transform::IDENTITY],
            seen_m: None,
        }
    }
}

/// A wreck, or some of it, about its middle on the bed, its bow along `+x`: what is drawn, and what
/// is in the nymph's way.
#[derive(Default)]
pub(super) struct Made {
    parts: Vec<Part>,
    solid: Vec<[Vec3; 3]>,
}

/// Builds some of a wreck.
type Job = Box<dyn FnOnce() -> Made + Send>;

/// What there is to do to build `wreck` as it lies `years` after it sank.
fn jobs(wreck: &'static Wreck, state: State, years: f32) -> Vec<Job> {
    let seed = wreck.ship as usize * 10_007;
    let sea = match wreck.ship {
        Ship::ChristOfTheAbyss => Sea::TEMPERATE,
        _ => Sea::CORAL,
    };
    if wreck.ship.is_art() {
        return art::jobs(wreck.ship, sea.after(years), seed);
    }
    vec![Box::new(move || settle(wreck, state, years))]
}

/// The ship or town `wreck` as it lies `years` after it sank.
fn settle(wreck: &Wreck, state: State, years: f32) -> Made {
    let (hulk, seat, sea) = build(wreck.ship, state);
    let pitch = Quat::from_rotation_z((wreck.falls_m / wreck.length_m).asin() as f32);
    let (lay, down) = match seat {
        Seat::AsBuilt(deep) => (Quat::IDENTITY, Vec3::Y * deep),
        Seat::Listing(deep) => {
            let lay = Quat::from_rotation_x(wreck.list_deg.to_radians() as f32);
            let lowest = hulk.points().map(|p| (lay * p).y);
            let down = deep + lowest.fold(f32::INFINITY, f32::min);
            // The hull's middle, not its keel, is over the middle of the bed.
            let (count, beside) = hulk
                .points()
                .fold((0.0, 0.0), |(n, z), p| (n + 1.0, z + (lay * p).z));
            (lay, Vec3::new(0.0, down, beside / count))
        }
    };
    let place = |p: Vec3| pitch * (lay * p - down);
    hulk.painted(place, &sea.after(years), wreck.ship as usize * 10_007)
}

/// A wreck's solid parts, sorted by where they are.
#[derive(Clone, Debug, Default)]
pub(super) struct Plates {
    /// About the wreck's middle, turned as it lies in the region (m).
    corners: Vec<[Vec3; 3]>,
    cells: HashMap<IVec3, Vec<u32>>,
}

fn cell(p: Vec3) -> IVec3 {
    (p / CELL_M).floor().as_ivec3()
}

fn cells([lo, hi]: [Vec3; 2]) -> impl Iterator<Item = IVec3> {
    let (lo, hi) = (cell(lo), cell(hi));
    (lo.x..=hi.x).flat_map(move |x| {
        (lo.y..=hi.y).flat_map(move |y| (lo.z..=hi.z).map(move |z| IVec3::new(x, y, z)))
    })
}

fn bounds([a, b, c]: [Vec3; 3]) -> [Vec3; 2] {
    [a.min(b).min(c), a.max(b).max(c)]
}

impl Plates {
    fn new(corners: Vec<[Vec3; 3]>) -> Plates {
        let mut sorted: HashMap<IVec3, Vec<u32>> = HashMap::new();
        for (k, plate) in corners.iter().enumerate() {
            for cell in cells(bounds(*plate)) {
                sorted.entry(cell).or_default().push(k as u32);
            }
        }
        Plates {
            corners,
            cells: sorted,
        }
    }

    /// Those whose boxes come within `reach` metres of `eye`, once each.
    fn near(&self, eye: Vec3, reach: f32) -> Vec<[Vec3; 3]> {
        let (lo, hi) = (eye - Vec3::splat(reach), eye + Vec3::splat(reach));
        let mut seen = HashSet::new();
        cells([lo, hi])
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
            .filter(|k| seen.insert(**k))
            .map(|k| self.corners[*k as usize])
            .filter(|plate| {
                let [from, to] = bounds(*plate);
                from.cmple(hi).all() && to.cmpge(lo).all()
            })
            .collect()
    }
}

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
