//! The boats of boating places in region worlds (Venice's gondolas and water buses) and harbour
//! ferries (New York's): the shell over [`timefly_core::maritime::rounds`] and
//! [`timefly_core::maritime::ferries`].
//!
//! - **Building** ([`stream_boating`]): once the region's boats are on its grid, each place in it
//!   ([`timefly_core::maritime::BoatingPlace`]) whose canals hold water at that year gets the
//!   traffic of its vessels: their rounds and berths, worked out a slice a frame. A park's lake
//!   ([`timefly_core::maritime::Pond`]) has loops about it and rows of boats for hire.
//! - **Each frame** ([`pose_boating`]): a boat's place on its round is a function of the clock. It
//!   floats at the canal's level, rowed by its own beat; a water bus trails a wake.
//! - **Pools** ([`Pool`]) belong to a landmark: their boats come with it and float at its own level.
//! - **Berths** are [`harbour::Moored`] boats without their rowers. Those under a mapped landing
//!   stage are cast off when its settlement tile shows ([`clear_stages`]).
//! - **Landings** ([`landing`]) stand wherever a ferry shown calls.

use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use bevy::camera::visibility::RenderLayers;
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::discoveries::Find;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::geo::{GeoDir, geo_to_render};
use timefly_core::landmarks::canals::{Piece, for_region, shipped_courses, shoal_m};
use timefly_core::landmarks::{self, Placed, for_region_in, pools, table};
use timefly_core::maritime::ferries::{self, shipped_ferries};
use timefly_core::maritime::harbours::Berth;
use timefly_core::maritime::motion::{slot_seed, sway};
use timefly_core::maritime::rounds::{
    Channel, Fleet, Lake, Pose, Service, Traffic, on_pond, pool_traffic, traffic,
};
use timefly_core::maritime::{
    BoatingPlace, Pond, Pool, Vessel, Water, shipped_table, shipped_vessels,
};
use timefly_core::region::grid::{RegionGrid, RegionSpec};
use timefly_core::settlement::layout::OrientedRect;
use timefly_core::terrain::{LodSettings, blended_water};
use timefly_core::work::Checkpoint;

use super::harbour::Moored;
use super::{
    BoatPose, ShipAssets, ShipStroke, Ships, TRACE_BUDGET, craft, dropped, inside, kit_heights,
    landing, over_water, range_to, spawn_hull, spawn_wake, wake_placement, wake_size,
};
use crate::application::flight::FlyEye;
use crate::render_origin::RenderOrigin;
use crate::scene::RegionCamera;
use crate::scene::TERRAIN_LAYER;
use crate::scene::obstacles::OBSTACLE_REACH_M;
use crate::settlement::SettlementTiles;
use crate::spotting::Spottable;
use crate::work::{SharedBudget, Slice};

/// How much of a boat's motion at sea it has on a canal.
const CALM: f64 = 0.35;
/// How far (radians) a rowed hull turns to and fro with each stroke.
const YAW_RAD: f32 = 0.012;

/// A vessel's traffic in the region.
#[derive(Clone, Debug)]
pub struct Shown {
    /// Index into [`shipped_vessels`].
    pub vessel: usize,
    pub traffic: Traffic,
    /// The level (m) of its pool, or that its canals are held at; `None` where they stand at the water
    /// around them.
    pub level_m: Option<f32>,
    /// The park's lake it is on, whose level the region's ground tells.
    pub pond: Option<&'static Pond>,
}

/// A landing where the region's ferries call.
struct Stage {
    model: landing::Model,
    level_m: f32,
}

type Built = (Vec<Shown>, Vec<Stage>);
type Work = std::pin::Pin<Box<dyn Future<Output = Built> + Send>>;

/// The boating places' boats of the shown region.
#[derive(Resource, Default)]
pub struct Boating {
    grid: Option<Arc<RegionGrid>>,
    built: bool,
    work: Option<Mutex<Work>>,
    shown: Vec<Shown>,
    stages: Vec<Stage>,
    entities: Vec<Entity>,
}

impl Boating {
    /// The traffic of each vessel there.
    pub fn shown(&self) -> &[Shown] {
        &self.shown
    }

    fn clear(&mut self, commands: &mut Commands) {
        for e in self.entities.drain(..) {
            // A berthed one may have been cast off.
            commands.entity(e).try_despawn();
        }
        *self = Boating::default();
    }
}

/// A boat on its round: the vessel's index in [`Boating::shown`], its round and its turn on it.
#[derive(Component, Clone, Debug)]
pub struct OnRound {
    pub shown: usize,
    pub round: usize,
    pub turn: u32,
    pub seed: u64,
    pub wake: Option<Entity>,
}

/// A landing, by its index in [`Boating`]'s stages.
#[derive(Component)]
pub struct FerryLanding(usize);

/// The boats and landings near enough to the fly to run into.
#[derive(Resource, Default)]
pub struct BoatingObstacles(pub Vec<Obstacle>);

/// Where the place's own points are in the region.
fn local(spec: &RegionSpec, at: GeoDir) -> Option<DVec2> {
    let place = spec.frame().basis().dir_to_local(geo_to_render(at));
    place.map(|(x, z)| DVec2::new(x, z))
}

/// The boats drawn up in rows for hire at `pond`.
fn rows(pond: &Pond, spec: &RegionSpec) -> Vec<Pose> {
    let boats = pond.rows.iter().filter_map(|row| {
        let [from, to] = [local(spec, row.ends[0])?, local(spec, row.ends[1])?];
        // North is up the region's `-z`.
        let (east, north) = row.heading_deg.to_radians().sin_cos();
        let last = f64::from(row.boats - 1);
        Some((0..row.boats).map(move |k| Pose {
            at_m: from.lerp(to, f64::from(k) / last),
            heading: DVec2::new(east, -north),
        }))
    });
    boats.flatten().collect()
}

/// The level (m) of the water that the park's model draws at `pond`.
fn pond_level_m(grid: &RegionGrid, pond: &Pond) -> Option<f32> {
    let placed = landmarks::for_region_in(landmarks::table::shipped(), &grid.spec);
    let park = placed.iter().find(|p| p.entry.id == pond.landmark)?;
    let (base_m, _) = timefly_landmarks::seat(grid, &LodSettings::region(), park);
    Some(base_m as f32 + timefly_landmarks::park::WATER_Y)
}

/// The channels of `place` in the region of `spec`: its canals at that year, and the open water they
/// lead into; with the reach each canal is of. A place without canals has its boats on those courses
/// alone (the Takachiho Gorge).
fn channels(place: &BoatingPlace, pieces: &[Piece], spec: &RegionSpec) -> Vec<(String, Channel)> {
    let canals = pieces.iter().filter(|p| place.holds(&p.reach)).map(|p| {
        // Clear of a sloping bank's foot.
        let half_m = (0..p.points.len())
            .map(|i| (p.half_width(i) - shoal_m(p)).max(0.5))
            .collect();
        let canal = Channel {
            points: p.points.clone(),
            half_m,
            open: false,
        };
        (p.reach.to_string(), canal)
    });
    let open = place.open.iter().filter_map(|o| {
        let points: Option<Vec<DVec2>> = o.points.iter().map(|p| local(spec, *p)).collect();
        let points = points?;
        let half_m = vec![o.half_m; points.len()];
        Some((
            o.name.clone(),
            Channel {
                points,
                half_m,
                open: !place.reaches.is_empty(),
            },
        ))
    });
    let mut canals: Vec<_> = canals.collect();
    for n in &place.narrows {
        if let Some(at) = local(spec, n.at).filter(|_| n.stands_at(spec.snapshot)) {
            canals = canals
                .into_iter()
                .flat_map(|(reach, canal)| {
                    let parts = canal.narrowed(at, n.half_m);
                    parts.into_iter().map(move |part| (reach.clone(), part))
                })
                .collect();
        }
    }
    if canals.is_empty() && !place.reaches.is_empty() {
        // Before the canals were dug.
        return Vec::new();
    }
    canals.into_iter().chain(open).collect()
}

/// The landmark that `pool` is part of, if it stands in the region of `spec` at that year.
fn pool_site(pool: &Pool, spec: &RegionSpec) -> Option<Placed> {
    let mut sites = for_region_in(table::shipped(), spec).into_iter();
    sites.find(|p| p.entry.id == pool.landmark)
}

/// The boats of `v` on the pool of `landmark`.
fn pool_boats(pool: &Pool, landmark: &Placed, v: &Vessel) -> Traffic {
    let at = |p: DVec2| landmark.point(p.x, p.y);
    let course: Vec<DVec2> = pool.course.iter().map(|p| at(*p)).collect();
    let berths = pool.moorings.iter().map(|(p, heading)| Pose {
        at_m: at(*p),
        heading: at(*p + *heading) - at(*p),
    });
    pool_traffic(&course, berths.collect(), &service(v, None))
}

/// How high (m) the pool that `v` is on, if it is on one, stands in `grid`.
fn pool_level_m(v: &Vessel, grid: &RegionGrid) -> Option<f32> {
    let Water::Boating { place, .. } = &v.water else {
        return None;
    };
    let pool = place.pool.as_ref()?;
    let landmark = pool_site(pool, &grid.spec)?;
    let (base_m, _) = timefly_landmarks::seat(grid, &LodSettings::region(), &landmark);
    Some((base_m + pool.water_m) as f32)
}

/// The traffic of every boating place in the region of `spec`, a pool's without its level.
pub async fn traffic_in(spec: RegionSpec, checkpoint: &mut impl Checkpoint) -> Vec<Shown> {
    let mut out = Vec::new();
    for place in &shipped_table().places {
        let here = local(&spec, place.at).is_some_and(inside);
        let sailing: Vec<(usize, &Vessel, bool)> = shipped_vessels()
            .iter()
            .enumerate()
            .filter(|(_, v)| here && v.in_era(spec.snapshot) && craft::is_craft(&v.type_id))
            .filter_map(|(k, v)| match &v.water {
                Water::Boating {
                    place: its,
                    on_the_line,
                } if its.id == place.id => Some((k, v, *on_the_line)),
                _ => None,
            })
            .collect();
        if sailing.is_empty() {
            continue;
        }
        out.extend(match (&place.pond, &place.pool) {
            (Some(pond), _) => pond_traffic(&spec, pond, &sailing, checkpoint).await,
            (None, Some(pool)) => landmark_traffic(&spec, pool, &sailing),
            (None, None) => canal_traffic(&spec, place, &sailing, checkpoint).await,
        });
    }
    out
}

/// How a vessel of a boating place goes about, on the line of the channel and stages `line` or not.
fn service<'a>(v: &'a Vessel, line: Option<(usize, &'a [DVec2])>) -> Service<'a> {
    Service {
        name: &v.id,
        hull: v.hull,
        speed_mps: v.speed_mps,
        traffic_per_100km: v.traffic_per_100km,
        line,
    }
}

/// The traffic of the vessels `sailing` on a landmark's pool, without its level.
fn landmark_traffic(
    spec: &RegionSpec,
    pool: &Pool,
    sailing: &[(usize, &Vessel, bool)],
) -> Vec<Shown> {
    let Some(landmark) = pool_site(pool, spec) else {
        return Vec::new();
    };
    let shown = sailing.iter().map(|&(vessel, v, _)| Shown {
        vessel,
        traffic: pool_boats(pool, &landmark, v),
        level_m: None,
        pond: None,
    });
    shown.collect()
}

/// The traffic of the vessels `sailing` on a park's lake.
async fn pond_traffic(
    spec: &RegionSpec,
    pond: &'static Pond,
    sailing: &[(usize, &Vessel, bool)],
    checkpoint: &mut impl Checkpoint,
) -> Vec<Shown> {
    let Some(pool) = pools::of(spec, &pond.landmark, &pond.water) else {
        return Vec::new();
    };
    let services: Vec<Service> = sailing.iter().map(|(_, v, _)| service(v, None)).collect();
    let inside_m = |p| pool.inside_m(p, 0.0).unwrap_or(f64::NEG_INFINITY);
    let lake = Lake {
        bounds: pool.bounds(),
        shore_m: pool.shore_m(),
        inside_m: &inside_m,
    };
    let all = on_pond(lake, &services, &rows(pond, spec), checkpoint).await;
    let vessels = sailing.iter().map(|(k, ..)| *k);
    vessels
        .zip(all)
        .map(|(vessel, traffic)| Shown {
            vessel,
            traffic,
            level_m: None,
            pond: Some(pond),
        })
        .collect()
}

/// The traffic of the vessels `sailing` on the canals of `place`.
async fn canal_traffic(
    spec: &RegionSpec,
    place: &BoatingPlace,
    sailing: &[(usize, &Vessel, bool)],
    checkpoint: &mut impl Checkpoint,
) -> Vec<Shown> {
    let pieces = for_region(shipped_courses(), spec);
    checkpoint.checkpoint().await;
    let level_m = pieces
        .iter()
        .find(|p| place.holds(&p.reach))
        .and_then(|p| p.look.level_m);
    let (names, channels): (Vec<_>, Vec<_>) = channels(place, &pieces, spec).into_iter().unzip();
    let line = place.line.as_ref().and_then(|line| {
        let reach = names.iter().position(|n| *n == line.reach)?;
        let stops: Option<Vec<DVec2>> = line.stops.iter().map(|s| local(spec, *s)).collect();
        Some((reach, stops?))
    });
    let line = line
        .as_ref()
        .map(|(reach, stops)| (*reach, stops.as_slice()));
    let (vessels, services): (Vec<usize>, Vec<Service>) = sailing
        .iter()
        .filter(|(.., on_the_line)| !on_the_line || line.is_some())
        .map(|(k, v, on_the_line)| (*k, service(v, line.filter(|_| *on_the_line))))
        .unzip();
    if channels.is_empty() || services.is_empty() {
        return Vec::new();
    }
    let all = traffic(&channels, &services, checkpoint).await;
    let shown = vessels.into_iter().zip(all).map(|(vessel, traffic)| Shown {
        vessel,
        traffic,
        level_m: level_m.map(|m| m as f32),
        pond: None,
    });
    shown.collect()
}

/// The traffic of every ferry route that lies in the region of `spec`, and the landings its boats
/// call at.
async fn ferries_in(
    grid: &RegionGrid,
    checkpoint: &mut impl Checkpoint,
) -> (Vec<Shown>, Vec<Stage>) {
    let spec = &grid.spec;
    let table = shipped_ferries();
    let mut out = Vec::new();
    let mut called = Vec::new();
    for route in &table.routes {
        let sails = |v: &Vessel| {
            matches!(&v.water, Water::Ferries { network } if *network == route.network)
                && v.in_era(spec.snapshot)
        };
        let Some(vessel) = shipped_vessels().iter().position(sails) else {
            continue;
        };
        let Vessel {
            hull, speed_mps, ..
        } = &shipped_vessels()[vessel];
        let near = |at| local(spec, at).filter(|p| inside(*p));
        let round = ferries::round(table, route, hull, *speed_mps, near, checkpoint).await;
        let Some(round) = round else {
            continue;
        };
        out.push(Shown {
            vessel,
            traffic: Traffic {
                fleet: Fleet {
                    hull: *hull,
                    speed_mps: *speed_mps,
                    headway_s: route.headway_s(),
                },
                rounds: vec![round],
                berths: Vec::new(),
            },
            level_m: None,
            pond: None,
        });
        called.extend(route.calls.iter().map(|c| c.landing.as_str()));
    }
    let mut stages = Vec::new();
    for one in &table.landings {
        if called.contains(&one.id.as_str())
            && let Some(model) = landing::model(one, |at| local(spec, at))
            && !model.parts.is_empty()
        {
            let level_m = blended_water(grid, model.at_m.x, model.at_m.y).level_m;
            stages.push(Stage { model, level_m });
        }
        checkpoint.checkpoint().await;
    }
    (out, stages)
}

/// Builds the region's boating places and clears them as the region's boats change.
pub fn stream_boating(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    ships: Res<Ships>,
    assets: Option<Res<ShipAssets>>,
    mut boating: ResMut<Boating>,
) {
    let same = match (&boating.grid, ships.grid()) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    };
    let boating = &mut *boating;
    if !same {
        boating.clear(&mut commands);
        boating.grid = ships.grid().cloned();
    }
    let (Some(grid), Some(assets), false) = (&boating.grid, assets, boating.built) else {
        return;
    };
    let work = boating.work.get_or_insert_with(|| {
        let grid = grid.clone();
        Mutex::new(Box::pin(async move {
            let mut slice = Slice::new(SharedBudget::new(TRACE_BUDGET));
            let mut shown = traffic_in(grid.spec, &mut slice).await;
            let (ferries, stages) = ferries_in(&grid, &mut slice).await;
            shown.extend(ferries);
            slice.record();
            if !shown.is_empty() {
                info!(
                    slices = slice.count,
                    longest_ms = slice.longest.as_secs_f64() * 1e3,
                    "boating places' rounds worked out"
                );
            }
            (shown, stages)
        }))
    });
    let mut cx = Context::from_waker(Waker::noop());
    let Poll::Ready((mut shown, mut stages)) = work.get_mut().unwrap().as_mut().poll(&mut cx)
    else {
        return;
    };
    for one in &mut shown {
        if let Some(pond) = one.pond {
            one.level_m = pond_level_m(grid, pond);
        }
    }
    boating.work = None;
    boating.built = true;
    for one in &mut shown {
        let pool_m = pool_level_m(&shipped_vessels()[one.vessel], grid);
        one.level_m = one.level_m.or(pool_m);
    }
    for (s, one) in shown.iter().enumerate() {
        let v = &shipped_vessels()[one.vessel];
        let mut out = 0;
        for (r, round) in one.traffic.rounds.iter().enumerate() {
            for turn in 0..round.boats(one.traffic.fleet.headway_s) {
                out += 1;
                let root = spawn_hull(&mut commands, &assets, one.vessel, false);
                let wake = craft::is_motor(&v.type_id)
                    .then(|| spawn_wake(&mut commands, assets.wake.clone(), &assets));
                commands.entity(root).insert((
                    OnRound {
                        shown: s,
                        round: r,
                        turn,
                        seed: slot_seed(&v.id, (r as u32) << 8 | turn),
                        wake,
                    },
                    crate::audio::SoundLoop {
                        voice: voice(v),
                        at_m: DVec3::INFINITY,
                    },
                    crate::audio::Carried,
                ));
                if let Some(find) = Find::boat(&v.type_id) {
                    let spottable = Spottable::new(find, v.hull.length_m as f32);
                    commands.entity(root).insert(spottable);
                }
                boating.entities.push(root);
                boating.entities.extend(wake);
            }
        }
        for (k, berth) in one.traffic.berths.iter().enumerate() {
            let root = spawn_hull(&mut commands, &assets, one.vessel, true);
            commands.entity(root).insert((
                Berthed,
                Moored {
                    vessel: one.vessel,
                    berth: Berth {
                        at_m: berth.at_m,
                        heading: berth.heading,
                    },
                    seed: slot_seed(&format!("{}-berthed", v.id), k as u32),
                    level_m: one.level_m,
                },
            ));
            boating.entities.push(root);
        }
        info!(
            vessel = v.id,
            boats = out,
            berthed = one.traffic.berths.len(),
            rounds = one.traffic.rounds.len(),
            "boats of a boating place"
        );
    }
    for (k, stage) in stages.iter_mut().enumerate() {
        let root = (FerryLanding(k), Transform::default(), Visibility::Hidden);
        let root = commands.spawn(root).id();
        for (finish, mesh) in stage.model.parts.drain(..) {
            let look = craft::Finish::ALL.iter().position(|f| *f == finish);
            commands.spawn((
                ChildOf(root),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(assets.finishes[look.expect("every finish is listed")].clone()),
                RenderLayers::layer(TERRAIN_LAYER),
                range_to(LANDING_RANGE_M),
            ));
        }
        boating.entities.push(root);
    }
    boating.shown = shown;
    boating.stages = stages;
}

/// Landings are drawn to this far off (m).
const LANDING_RANGE_M: f32 = 6_000.0;

fn voice(v: &Vessel) -> crate::audio::Voice {
    use crate::audio::{Cue, Voice};
    Voice::of(if craft::is_motor(&v.type_id) {
        Cue::BoatMotor
    } else {
        Cue::Oars
    })
}

/// A boat at its berth in a boating place.
#[derive(Component)]
pub struct Berthed;

/// Casts off the berthed boats that lie where the shown settlement has a landing stage.
pub fn clear_stages(
    mut commands: Commands,
    tiles: Option<Res<SettlementTiles>>,
    boats: Query<(Entity, &Moored), With<Berthed>>,
    added: Query<(), Added<Berthed>>,
) {
    let Some(tiles) = tiles.filter(|t| t.is_changed() || !added.is_empty()) else {
        return;
    };
    if boats.is_empty() {
        return;
    }
    let decks: Vec<_> = tiles
        .shown()
        .map(|(_, t)| t.layout.pier_decks())
        .filter(|d| !d.is_empty())
        .collect();
    for (entity, m) in &boats {
        let hull = &shipped_vessels()[m.vessel].hull;
        let bounds = OrientedRect {
            centre: m.berth.at_m.to_array(),
            half: [hull.length_m * 0.5, hull.beam_m * 0.5],
            yaw: -m.berth.heading.y.atan2(m.berth.heading.x),
        };
        if decks.iter().any(|deck| deck.overlaps(&bounds)) {
            commands.entity(entity).despawn();
        }
    }
}

/// How far (m) a moored boat's side stays from the middle of a ferry's way.
const FERRY_WAY_M: f64 = 12.0;

type NewInHarbour = Or<(Added<Moored>, Added<FerryLanding>)>;

/// Casts off the harbour's moored boats that lie in a ferry's way.
pub fn clear_ferry_ways(
    mut commands: Commands,
    boating: Res<Boating>,
    boats: Query<(Entity, &Moored), Without<Berthed>>,
    added: Query<(), NewInHarbour>,
) {
    if boating.stages.is_empty() || added.is_empty() {
        return;
    }
    for (entity, m) in &boats {
        let near_m = shipped_vessels()[m.vessel].hull.length_m / 2.0 + FERRY_WAY_M;
        let rounds = boating.shown.iter().flat_map(|s| &s.traffic.rounds);
        if rounds
            .filter(|r| r.is_logged())
            .any(|r| r.passes(m.berth.at_m, near_m))
        {
            commands.entity(entity).despawn();
        }
    }
}

/// Where a boat of `shown` floats at `elapsed_s`, and its speed (m/s).
pub fn round_pose(
    grid: &RegionGrid,
    shown: &Shown,
    boat: &OnRound,
    elapsed_s: f64,
) -> Option<(BoatPose, f64)> {
    let Traffic { fleet, rounds, .. } = &shown.traffic;
    let round = rounds.get(boat.round)?;
    let (along, speed) = round.travel(boat.turn, fleet.headway_s, elapsed_s);
    let at = round.pose(along, fleet.hull.length_m);
    let level_m = shown
        .level_m
        .unwrap_or_else(|| blended_water(grid, at.at_m.x, at.at_m.y).level_m);
    let s = sway(elapsed_s, boat.seed);
    let pose = BoatPose {
        at_m: DVec3::new(at.at_m.x, f64::from(level_m) + CALM * s.heave_m, at.at_m.y),
        level_m,
        heading: at.heading,
        roll: (CALM * s.roll) as f32,
        pitch: (CALM * s.pitch) as f32,
        sail: 0.0,
    };
    Some((pose, speed))
}

/// A wake floats this far above a canal's water (m): higher than one at sea, since where a canal
/// opens into a lagoon the water drawn there stands a few centimetres over the canal's own level
/// and hid the wake just astern (a houseboat's in Kerala).
const CANAL_WAKE_LIFT_M: f32 = 0.15;

type Boats<'w, 's> = Query<
    'w,
    's,
    (
        &'static OnRound,
        &'static Children,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    Without<ShipStroke>,
>;
type Strokes<'w, 's> =
    Query<'w, 's, (&'static ShipStroke, &'static mut Transform), Without<OnRound>>;
type Wakes<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Visibility),
    (Without<OnRound>, Without<ShipStroke>),
>;

/// Stands the ferries' landings on the water for this frame.
pub fn pose_landings(
    boating: Res<Boating>,
    origin: Option<Res<RenderOrigin>>,
    fly: FlyEye,
    cameras: Query<&GlobalTransform, With<RegionCamera>>,
    mut landings: Query<(&FerryLanding, &mut Transform, &mut Visibility)>,
    mut obstacles: ResMut<BoatingObstacles>,
) {
    let origin = origin.map(|o| *o).unwrap_or_default();
    let camera = cameras.iter().next().map(GlobalTransform::translation);
    for (FerryLanding(k), mut transform, mut visibility) in &mut landings {
        let Some(stage) = boating.stages.get(*k) else {
            continue;
        };
        let at = origin.to_render(stage.foot());
        *transform = Transform::from_translation(camera.map_or(at, |c| dropped(at, c)));
        *visibility = Visibility::Inherited;
    }
    let Some(fly) = fly.spot() else {
        return;
    };
    let here = fly.pos_m.xz();
    for stage in &boating.stages {
        if stage.model.at_m.distance(here) > STAGE_REACH_M {
            continue;
        }
        let solid = stage.model.obstacles.iter();
        let solid = solid.map(|o| landing::moved(o, stage.foot()));
        obstacles
            .0
            .extend(solid.filter(|o| o.ground_distance_m(here) <= OBSTACLE_REACH_M));
    }
}

/// No part of a landing lies farther than this (m) from its middle, and what is near it.
const STAGE_REACH_M: f64 = 400.0;

impl Stage {
    /// Its middle on the water.
    fn foot(&self) -> DVec3 {
        let at = self.model.at_m;
        DVec3::new(at.x, f64::from(self.level_m), at.y)
    }
}

/// Nobody sees an oar move from farther off than this (m).
const STROKE_RANGE_M: f32 = 1_200.0;

/// Poses every boat on its round for this frame.
#[allow(clippy::too_many_arguments)]
pub fn pose_boating(
    time: Res<Time<Virtual>>,
    boating: Res<Boating>,
    origin: Option<Res<RenderOrigin>>,
    fly: FlyEye,
    cameras: Query<&GlobalTransform, With<RegionCamera>>,
    mut boats: Boats,
    mut strokes: Strokes,
    mut wakes: Wakes,
    mut obstacles: ResMut<BoatingObstacles>,
) {
    if !obstacles.0.is_empty() {
        obstacles.0.clear();
    }
    let Some(grid) = boating.grid.as_ref() else {
        return;
    };
    let origin = origin.map(|o| *o).unwrap_or_default();
    let camera = cameras.iter().next().map(GlobalTransform::translation);
    let fly = fly.spot();
    let elapsed = time.elapsed_secs_f64();
    for (boat, children, mut transform, mut visibility) in &mut boats {
        let Some(shown) = boating.shown.get(boat.shown) else {
            continue;
        };
        let Some((pose, speed)) = round_pose(grid, shown, boat, elapsed) else {
            continue;
        };
        let v = &shipped_vessels()[shown.vessel];
        // Each to its own beat.
        let beat = elapsed as f32 + (boat.seed % 997) as f32 * 0.01;
        let rowed = !craft::is_motor(&v.type_id);
        let swing = if rowed {
            YAW_RAD * (beat * std::f32::consts::TAU / craft::STROKE_S).sin()
        } else {
            0.0
        };
        let yaw = Quat::from_rotation_y(pose.yaw() + swing);
        let at = origin.to_render(pose.at_m);
        // So low a hull that the water's pull toward the eye would fill it from a little way off. A
        // park's lake is drawn without that.
        let reach_m = v.hull.length_m as f32 / 2.0;
        let (at, scale) = camera.map_or((at, 1.0), |c| match shown.pond {
            Some(_) => (dropped(at, c), 1.0),
            None => over_water(dropped(at, c), c, reach_m),
        });
        *transform = Transform::from_translation(at)
            .with_rotation(
                yaw * Quat::from_rotation_x(pose.roll) * Quat::from_rotation_z(pose.pitch),
            )
            .with_scale(Vec3::splat(scale));
        *visibility = Visibility::Inherited;
        if camera.is_none_or(|c| c.distance(at) < STROKE_RANGE_M) {
            for child in children.iter() {
                if let Ok((stroke, mut t)) = strokes.get_mut(child) {
                    *t = stroke.pose(beat);
                }
            }
        }
        if let Some((mut wake, mut seen)) = boat.wake.and_then(|w| wakes.get_mut(w).ok()) {
            // None while it waits at a stage.
            let size = wake_size(v.hull.length_m) * 0.7 * (speed / v.speed_mps).min(1.0) as f32;
            *seen = if size > 0.05 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            let ahead = DVec3::new(pose.heading.x, 0.0, pose.heading.y);
            let apex = pose.at_m - ahead * (v.hull.length_m / 2.0);
            let at = DVec3::new(apex.x, f64::from(pose.level_m + CANAL_WAKE_LIFT_M), apex.z);
            let at = origin.to_render(at);
            let (at, scale) = camera.map_or((at, 1.0), |c| wake_placement(dropped(at, c), c, size));
            *wake = Transform::from_translation(at)
                .with_rotation(yaw)
                .with_scale(Vec3::splat(scale * size.max(0.01)));
        }
        if let (Some(fly), Some(heights)) = (fly.as_ref(), &kit_heights()[shown.vessel]) {
            let near = pose.obstacles(v, heights);
            obstacles.0.extend(
                near.into_iter()
                    .filter(|o| o.ground_distance_m(fly.pos_m.xz()) <= OBSTACLE_REACH_M),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::geo::latlon_to_geo;
    use timefly_core::maritime::Hull;
    use timefly_landmarks::models::Lod;

    fn venice(year: i32) -> RegionSpec {
        let at = geo_to_render(latlon_to_geo(45.4371, 12.3345));
        RegionSpec::new(at, YearsBp::of_year(year), 7)
    }

    fn sail(year: i32) -> Vec<Shown> {
        bevy::tasks::block_on(traffic_in(venice(year), &mut ()))
    }

    fn type_of(s: &Shown) -> &'static str {
        &shipped_vessels()[s.vessel].type_id
    }

    /// Every boat out at `elapsed_s`, and those at their berths.
    fn afloat(shown: &[Shown], elapsed_s: f64) -> Vec<(Pose, Hull)> {
        let mut out = Vec::new();
        for Traffic {
            fleet,
            rounds,
            berths,
        } in shown.iter().map(|s| &s.traffic)
        {
            for round in rounds {
                for turn in 0..round.boats(fleet.headway_s) {
                    let (along, _) = round.travel(turn, fleet.headway_s, elapsed_s);
                    out.push((round.pose(along, fleet.hull.length_m), fleet.hull));
                }
            }
            out.extend(berths.iter().map(|p| (*p, fleet.hull)));
        }
        out
    }

    /// The hull's outline, sixteen points round it.
    fn marks((p, h): &(Pose, Hull)) -> Vec<DVec2> {
        const N: usize = 8;
        let across = DVec2::new(-p.heading.y, p.heading.x) * h.beam_m * 0.5;
        let along = p.heading * h.length_m * 0.5;
        // Narrowing to both ends, a water bus only close to them.
        let fullness = if h.length_m > 15.0 { 7.0 } else { 2.3 };
        let edge = |k: usize, side: f64| {
            let u = (k as f64 / N as f64 * 2.0 - 1.0) * side;
            p.at_m + along * u + across * side * (1.0 - u.abs().powf(fullness))
        };
        (0..N)
            .map(|k| edge(k, 1.0))
            .chain((0..N).map(|k| edge(k, -1.0)))
            .collect()
    }

    /// How far (m) apart two outlines are, 0 where one is in the other.
    fn between(a: &[DVec2], b: &[DVec2]) -> f64 {
        let outside = |ring: &[DVec2], p: DVec2| {
            let (mut near, mut inside) = (f64::MAX, true);
            for (k, &from) in ring.iter().enumerate() {
                let edge = ring[(k + 1) % ring.len()] - from;
                let t = ((p - from).dot(edge) / edge.length_squared()).clamp(0.0, 1.0);
                near = near.min(p.distance(from + edge * t));
                inside &= edge.perp_dot(p - from) <= 0.0;
            }
            if inside { 0.0 } else { near }
        };
        let one = a.iter().map(|&p| outside(b, p));
        one.chain(b.iter().map(|&p| outside(a, p)))
            .fold(f64::MAX, f64::min)
    }

    /// Each era has its own boats, all of them on the water of its canals and never in one another.
    #[test]
    fn venices_boats_keep_to_their_canals_and_apart() {
        std::thread::scope(|scope| {
            for (year, types, least) in [
                (1200, &["painted-gondola"][..], 30),
                (1526, &["painted-gondola"], 300),
                (1776, &["two-oared-gondola"], 300),
                (1900, &["cabin-gondola", "steam-vaporetto"], 200),
                (2026, &["gondola", "vaporetto"], 200),
            ] {
                scope.spawn(move || check("venice", year, types, least));
            }
        });
    }

    /// So do those of the other canal towns, from the years of their canals on.
    #[test]
    fn canal_towns_boats_keep_to_their_canals_and_apart() {
        std::thread::scope(|scope| {
            for (id, year, types, least) in [
                ("bruges", 1776, &[][..], 0),
                ("bruges", 2026, &["bruges-tour-boat"], 15),
                ("wuzhen", 1350, &["black-awning-boat"], 30),
                ("nanxun", 2026, &["black-awning-boat"], 12),
                ("damnoen-saduak", 2026, &["market-sampan"], 60),
                ("kerala-backwaters", 1929, &["rice-barge"], 15),
                ("kerala-backwaters", 2026, &["kettuvallam"], 20),
                ("tigre", 1929, &["pleasure-skiff"], 25),
                ("tigre", 2026, &["delta-launch"], 15),
                ("takachiho-gorge", 1929, &[], 0),
                ("takachiho-gorge", 2026, &["takachiho-rowing-boat"], 5),
                ("xochimilco", 1776, &[], 0),
                ("xochimilco", 2026, &["trajinera", "chinampa-canoe"], 50),
            ] {
                scope.spawn(move || check(id, year, types, least));
            }
        });
    }

    fn check(id: &str, year: i32, types: &[&str], least: usize) {
        let place = shipped_table().places.iter().find(|p| p.id == id).unwrap();
        let spec = RegionSpec::new(geo_to_render(place.at), YearsBp::of_year(year), 7);
        let mut shown = bevy::tasks::block_on(traffic_in(spec, &mut ()));
        // A neighbour's boats are in the region too: Wuzhen's and Nanxun's are 15 km apart.
        shown.retain(|s| match &shipped_vessels()[s.vessel].water {
            Water::Boating { place, .. } => place.id == id,
            _ => false,
        });
        let found: Vec<&str> = shown.iter().map(type_of).collect();
        assert_eq!(found, types, "{id} {year}");
        let pieces = for_region(shipped_courses(), &spec);
        let water: Vec<Channel> = channels(place, &pieces, &spec)
            .into_iter()
            .map(|(_, c)| c)
            .collect();
        let inside_m = |p: DVec2| {
            let mut best = f64::MIN;
            for c in &water {
                for (w, h) in c.points.windows(2).zip(c.half_m.windows(2)) {
                    let ab = w[1] - w[0];
                    let t = ((p - w[0]).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
                    best = best.max(h[0] + (h[1] - h[0]) * t - p.distance(w[0] + ab * t));
                }
            }
            best
        };
        let out: usize = shown
            .iter()
            .flat_map(|s| {
                let headway_s = s.traffic.fleet.headway_s;
                s.traffic
                    .rounds
                    .iter()
                    .map(move |r| r.boats(headway_s) as usize)
            })
            .sum();
        assert!(out >= least, "{id} {year}: {out} boats out");
        for k in 0..6 {
            let elapsed_s = 47.3 + 1_234.5 * f64::from(k);
            let boats = afloat(&shown, elapsed_s);
            let marks: Vec<Vec<DVec2>> = boats.iter().map(marks).collect();
            for (i, a) in marks.iter().enumerate() {
                for &p in a {
                    let m = inside_m(p);
                    assert!(m > 0.0, "{id} {year}: {m} m ashore at {p}, {elapsed_s} s");
                }
                for (j, b) in marks[..i].iter().enumerate() {
                    let (one, other) = (boats[i], boats[j]);
                    if one.0.at_m.distance(other.0.at_m) > 40.0 {
                        continue;
                    }
                    let near = between(a, b);
                    assert!(near > 0.1, "{id} {year}: two boats {near} m apart");
                }
            }
        }
        for s in shown.iter().filter(|s| type_of(s).ends_with("vaporetto")) {
            let r = &s.traffic.rounds;
            assert_eq!(
                r.len(),
                1,
                "{id} {year}: one line up and down the Grand Canal"
            );
            assert!(s.traffic.berths.is_empty());
            // It waits at every stop.
            let line = place.line.as_ref().unwrap();
            for stop in &line.stops {
                let stop = local(&spec, *stop).unwrap();
                let waits = (0..r[0].lap_s as u32)
                    .filter(|t| {
                        let (along, speed) =
                            r[0].travel(0, s.traffic.fleet.headway_s, f64::from(*t));
                        let at = r[0].pose(along, s.traffic.fleet.hull.length_m).at_m;
                        speed < 0.01 && at.distance(stop) < 3.0
                    })
                    .count();
                assert!(waits > 15, "{id} {year}: {waits} s at {stop}");
            }
        }
    }

    /// Each park's lake has its own rowing boats once people could take one out: in open water, off
    /// each other and off those drawn up for hire.
    #[test]
    fn rowing_boats_keep_to_their_lakes_and_apart() {
        let central_park = (40.7757, -73.9713, "central-park-lake");
        let el_retiro = (40.4174, -3.6838, "el-retiro");
        let hyde_park = (51.5054, -0.1655, "serpentine");
        std::thread::scope(|scope| {
            for (at, year, types) in [
                (central_park, 1857, &[][..]),
                (central_park, 1900, &["pleasure-skiff"]),
                (central_park, 2026, &["central-park-rowing-boat", "gondola"]),
                (el_retiro, 1857, &[]),
                (el_retiro, 1900, &["pleasure-skiff"]),
                (el_retiro, 2026, &["retiro-rowing-boat"]),
                (hyde_park, 1776, &[]),
                (hyde_park, 1857, &["pleasure-skiff"]),
                (hyde_park, 2026, &["serpentine-rowing-boat"]),
            ] {
                scope.spawn(move || check_lake(at, year, types));
            }
        });
    }

    fn check_lake((lat, lon, id): (f64, f64, &str), year: i32, types: &[&str]) {
        let at = geo_to_render(latlon_to_geo(lat, lon));
        let spec = RegionSpec::new(at, YearsBp::of_year(year), 7);
        let shown = bevy::tasks::block_on(traffic_in(spec, &mut ()));
        let found: Vec<&str> = shown.iter().map(type_of).collect();
        assert_eq!(found, types, "{id} {year}");
        if types.is_empty() {
            return;
        }
        let place = shipped_table().places.iter().find(|p| p.id == id).unwrap();
        let pond = place.pond.as_ref().unwrap();
        let pool = pools::of(&spec, &pond.landmark, &pond.water).expect("the lake");
        let rows: u32 = pond.rows.iter().map(|r| r.boats).sum();
        assert_eq!(shown[0].traffic.berths.len() as u32, rows, "{id} {year}");
        for k in 0..12 {
            let elapsed_s = 31.7 + 617.3 * f64::from(k);
            let boats = afloat(&shown, elapsed_s);
            assert!(
                boats.len() as u32 >= rows + 8,
                "{id} {year}: {}",
                boats.len()
            );
            let marks: Vec<Vec<DVec2>> = boats.iter().map(marks).collect();
            for (i, a) in marks.iter().enumerate() {
                for &p in a {
                    let m = pool.inside_m(p, 50.0).unwrap_or(-50.0);
                    assert!(m > 0.2, "{id} {year}: {m} m from the shore");
                }
                for b in &marks[..i] {
                    let near = between(a, b);
                    assert!(near > 0.1, "{id} {year}: two boats {near} m apart");
                }
            }
        }
    }

    /// Each park's lake has its own rowing boats once people could take one out: in open water, off
    /// each other and off those drawn up for hire.
    #[test]
    fn rowing_boats_keep_to_their_lakes_and_apart() {
        let central_park = (40.7757, -73.9713, "central-park-lake");
        let el_retiro = (40.4174, -3.6838, "el-retiro");
        let hyde_park = (51.5054, -0.1655, "serpentine");
        std::thread::scope(|scope| {
            for (at, year, types) in [
                (central_park, 1857, &[][..]),
                (central_park, 1900, &["pleasure-skiff"]),
                (central_park, 2026, &["central-park-rowing-boat", "gondola"]),
                (el_retiro, 1857, &[]),
                (el_retiro, 1900, &["pleasure-skiff"]),
                (el_retiro, 2026, &["retiro-rowing-boat"]),
                (hyde_park, 1776, &[]),
                (hyde_park, 1857, &["pleasure-skiff"]),
                (hyde_park, 2026, &["serpentine-rowing-boat"]),
            ] {
                scope.spawn(move || check_lake(at, year, types));
            }
        });
    }

    fn check_lake((lat, lon, id): (f64, f64, &str), year: i32, types: &[&str]) {
        let at = geo_to_render(latlon_to_geo(lat, lon));
        let spec = RegionSpec::new(at, YearsBp::of_year(year), 7);
        let shown = bevy::tasks::block_on(traffic_in(spec, &mut ()));
        let found: Vec<&str> = shown.iter().map(type_of).collect();
        assert_eq!(found, types, "{id} {year}");
        if types.is_empty() {
            return;
        }
        let place = shipped_table().places.iter().find(|p| p.id == id).unwrap();
        let pond = place.pond.as_ref().unwrap();
        let pool = pools::of(&spec, &pond.landmark, &pond.water).expect("the lake");
        let rows: u32 = pond.rows.iter().map(|r| r.boats).sum();
        assert_eq!(shown[0].traffic.berths.len() as u32, rows, "{id} {year}");
        for k in 0..12 {
            let elapsed_s = 31.7 + 617.3 * f64::from(k);
            let boats = afloat(&shown, elapsed_s);
            assert!(
                boats.len() as u32 >= rows + 8,
                "{id} {year}: {}",
                boats.len()
            );
            let marks: Vec<Vec<DVec2>> = boats.iter().map(marks).collect();
            for (i, a) in marks.iter().enumerate() {
                for &p in a {
                    let m = pool.inside_m(p, 50.0).unwrap_or(-50.0);
                    assert!(m > 0.2, "{id} {year}: {m} m from the shore");
                }
                for b in &marks[..i] {
                    let near = between(a, b);
                    assert!(near > 0.1, "{id} {year}: two boats {near} m apart");
                }
            }
        }
    }

    /// Before the canals and before the boats there are none, and none elsewhere.
    #[test]
    fn no_gondolas_before_their_time_or_away_from_venice() {
        assert!(sail(800).is_empty());
        let paris = geo_to_render(latlon_to_geo(48.86, 2.35));
        let spec = RegionSpec::new(paris, YearsBp::of_year(2026), 7);
        assert!(bevy::tasks::block_on(traffic_in(spec, &mut ())).is_empty());
    }

    fn las_vegas(year: i32) -> RegionSpec {
        let at = geo_to_render(latlon_to_geo(36.1217, -115.1697));
        RegionSpec::new(at, YearsBp::of_year(year), 7)
    }

    fn the_pool() -> &'static Pool {
        let mut pools = shipped_table().places.iter();
        pools.find_map(|p| p.pool.as_ref()).expect("the Venetian's")
    }

    /// The Venetian's gondolas came with it, and keep off its bridge, quays and mooring posts.
    #[test]
    fn the_venetians_gondolas_keep_clear_of_its_walls_and_each_other() {
        let sail = |year| bevy::tasks::block_on(traffic_in(las_vegas(year), &mut ()));
        assert!(sail(1991).is_empty());
        let shown = sail(2026);
        assert_eq!(shown.iter().map(type_of).collect::<Vec<_>>(), ["gondola"]);
        let Traffic {
            fleet,
            rounds,
            berths,
        } = &shown[0].traffic;
        assert_eq!((rounds.len(), rounds[0].boats(fleet.headway_s)), (1, 3));
        assert_eq!(berths.len(), 3);

        let pool = the_pool();
        let site = pool_site(pool, &las_vegas(2026)).unwrap();
        let model =
            timefly_landmarks::model_of(&site, Lod::Full, &Default::default()).expect("a model");
        // From just over the water to over a gondolier's hat: the least boxes round what is there.
        let heights = (pool.water_m as f32 + 0.05, pool.water_m as f32 + 2.6);
        let solid: Vec<[DVec2; 3]> = model
            .triangles()
            .filter(|t| t.iter().any(|p| p.y > heights.0) && t.iter().any(|p| p.y < heights.1))
            .map(|t| t.map(|p| site.point(f64::from(p.x), f64::from(p.z))))
            .collect();
        let far_from = |a: DVec2, b: DVec2, p: DVec2| {
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
            p.distance(a + ab * t)
        };
        for k in 0..60 {
            let boats = afloat(&shown, f64::from(k) * fleet.headway_s / 60.0);
            let outlines: Vec<Vec<DVec2>> = boats.iter().map(marks).collect();
            for (i, hull) in outlines.iter().enumerate() {
                let at = boats[i].0.at_m;
                for other in &outlines[..i] {
                    let near = between(hull, other);
                    assert!(near > 1.0, "two boats {near} m apart at {at}");
                }
                for t in &solid {
                    for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                        if far_from(a, b, at) > 7.0 {
                            continue;
                        }
                        let near = hull.iter().map(|&p| far_from(a, b, p));
                        let near = near.fold(f64::MAX, f64::min);
                        let from = site.centre;
                        assert!(near > 0.2, "{near} m from a wall at {}", at - from);
                    }
                }
            }
        }
    }

    /// They float on its pool, which stands on its own ground.
    #[test]
    fn the_venetians_gondolas_float_at_its_pools_level() {
        let grid = level_grid(las_vegas(2026));
        let vessels = shipped_vessels().iter();
        let levels: Vec<f32> = vessels.filter_map(|v| pool_level_m(v, &grid)).collect();
        let [level_m] = levels[..] else {
            panic!("one vessel on a pool: {levels:?}");
        };
        let above_m = level_m - the_pool().water_m as f32;
        assert!((above_m - 1.0).abs() < 0.5, "its ground at {above_m} m");
    }

    /// Level land 1 m up: the canals' own level is what the boats float at.
    fn level_grid(spec: RegionSpec) -> Arc<RegionGrid> {
        use timefly_core::region::grid::Field;
        use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};
        let field = |res: u32, size_m: f64| {
            let n = (res * res) as usize;
            Field::dry(res, size_m, vec![1.0; n], vec![[0; 4]; n])
        };
        Arc::new(RegionGrid {
            spec,
            inner: field(spec.inner_res, REGION_SIZE_M),
            apron: field(spec.apron_res, APRON_SIZE_M),
            boulders: Vec::new(),
        })
    }

    /// The boats come once the region is up, glide along with rowers at work, and go with it.
    #[test]
    fn boats_row_about_venice_until_the_region_goes() {
        use crate::ships::tests::{app, look_at};
        let mut app = app();
        look_at(&mut app, &level_grid(venice(1900)));
        for _ in 0..200_000 {
            app.update();
            if app.world().resource::<Boating>().built {
                break;
            }
        }
        app.update();
        let shown = app.world().resource::<Boating>().shown.clone();
        assert_eq!(shown.len(), 2);
        let world = app.world_mut();
        let mut afloat = world.query::<(&OnRound, &Transform, &Children)>();
        let boats: Vec<_> = afloat
            .iter(world)
            .map(|(b, t, c)| (b.clone(), t.translation, c.len()))
            .collect();
        let expected: usize = shown
            .iter()
            .map(|s| {
                let headway_s = s.traffic.fleet.headway_s;
                let boats = s.traffic.rounds.iter().map(|r| r.boats(headway_s));
                boats.sum::<u32>() as usize
            })
            .sum();
        assert_eq!(boats.len(), expected);
        for (boat, at, _) in &boats {
            assert!((at.y - 0.0).abs() < 1.5, "floats at {} m", at.y);
            let bus = type_of(&shown[boat.shown]).ends_with("vaporetto");
            assert_eq!(boat.wake.is_some(), bus);
        }
        let berths: usize = shown.iter().map(|s| s.traffic.berths.len()).sum();
        let moored = world.query::<&Berthed>().iter(world).count();
        assert!(berths > 50, "{berths}");
        assert_eq!(moored, berths);
        app.world_mut().remove_resource::<crate::scene::PlantView>();
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query::<&OnRound>().iter(world).count(), 0);
        assert_eq!(world.query::<&Berthed>().iter(world).count(), 0);
        assert_eq!(world.query::<&ShipStroke>().iter(world).count(), 0);
    }

    /// Open sea.
    fn harbour(lat: f64, lon: f64, year: i32) -> Arc<RegionGrid> {
        let at = geo_to_render(latlon_to_geo(lat, lon));
        let mut grid = level_grid(RegionSpec::new(at, YearsBp::of_year(year), 7));
        let sea = &mut Arc::get_mut(&mut grid).unwrap().inner;
        sea.elevation_m_mut().fill(-5.0);
        sea.water_level_m_mut().fill(0.0);
        grid
    }

    fn lines(grid: &RegionGrid) -> (Vec<Shown>, Vec<Stage>) {
        bevy::tasks::block_on(ferries_in(grid, &mut ()))
    }

    /// New York has both operators' boats and a landing wherever they call; before their time and
    /// elsewhere there are neither.
    #[test]
    fn new_yorks_ferries_come_with_their_landings() {
        let (shown, stages) = lines(&harbour(40.7447, -73.9585, 2026));
        assert_eq!(shown.len(), shipped_ferries().routes.len());
        for kind in ["harbour-catamaran", "commuter-ferry"] {
            assert!(shown.iter().any(|s| type_of(s) == kind), "{kind}");
        }
        // One stop is all on its mapped pier.
        assert!(stages.len() >= 30, "{}", stages.len());
        for stage in &stages {
            assert!(!stage.model.parts.is_empty());
            for o in &stage.model.obstacles {
                let near_m = landing::moved(o, stage.foot()).ground_distance_m(stage.model.at_m);
                assert!(near_m < STAGE_REACH_M - OBSTACLE_REACH_M, "{near_m} m off");
            }
        }
        for (lat, lon, year) in [(40.7447, -73.9585, 1900), (45.4371, 12.3345, 2026)] {
            let (shown, stages) = lines(&harbour(lat, lon, year));
            assert!(shown.is_empty() && stages.is_empty(), "{lat} {lon} {year}");
        }
    }

    /// The boats and landings stand on the water, a moored boat in their way is cast off and one
    /// clear of it is not, and all go with the region.
    #[test]
    fn ferries_call_at_new_york_until_the_region_goes() {
        use crate::ships::tests::{app, look_at};
        let mut app = app();
        let grid = harbour(40.7447, -73.9585, 2026);
        look_at(&mut app, &grid);
        for _ in 0..200_000 {
            app.update();
            if app.world().resource::<Boating>().built {
                break;
            }
        }
        // Rowing boats go about Central Park's lake too.
        let shown = &app.world().resource::<Boating>().shown;
        let is_ferry =
            |one: &Shown| matches!(shipped_vessels()[one.vessel].water, Water::Ferries { .. });
        let ferries: Vec<bool> = shown.iter().map(is_ferry).collect();
        let ferry = shown.iter().find(|one| is_ferry(one)).expect("a ferry");
        let way = ferry.traffic.rounds[0].pose(0.0, 26.0);
        let moored = |at_m: DVec2| Moored {
            vessel: 0,
            berth: Berth {
                at_m,
                heading: DVec2::X,
            },
            seed: 0,
            level_m: None,
        };
        let in_the_way = app.world_mut().spawn(moored(way.at_m)).id();
        let clear = app.world_mut().spawn(moored(DVec2::splat(90_000.0))).id();
        app.update();
        app.update();
        let world = app.world_mut();
        assert!(world.get_entity(in_the_way).is_err());
        assert!(world.get_entity(clear).is_ok());
        let mut boats = world.query::<&OnRound>();
        let sailing = boats.iter(world).filter(|boat| ferries[boat.shown]);
        assert_eq!(sailing.count(), 31);
        let mut landings = world.query::<(&FerryLanding, &Transform, &Visibility)>();
        let landings: Vec<_> = landings.iter(world).collect();
        assert!(landings.len() >= 30);
        for (_, at, seen) in landings {
            assert!(at.translation.y.abs() < 0.1, "{at:?}");
            assert_ne!(*seen, Visibility::Hidden);
        }
        app.world_mut().remove_resource::<crate::scene::PlantView>();
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query::<&FerryLanding>().iter(world).count(), 0);
        assert_eq!(world.query::<&OnRound>().iter(world).count(), 0);
    }
}
