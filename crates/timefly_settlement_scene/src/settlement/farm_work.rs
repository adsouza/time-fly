//! Tractors and combine harvesters at work on the fields about the fly, and the bales, stooks
//! and haycocks lying on others ([`timefly_core::settlement::farm_work`]).
//!
//! The fields are looked through as the fly moves: the parcels of the painted country and the
//! strips of the farms that the terrain draws. Each that has something on it is measured once,
//! nearest first and a few a frame, for the part that is level, dry and clear. A machine's place
//! follows from the clock alone, so a field left behind goes on where it would have been.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Weak};

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::deep_time::YearsBp;
use timefly_core::discoveries::Find;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::landuse::crops::{Crop, SEED_CROP, choose, choose_sown};
use timefly_core::landuse::parcels::unit_hash;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::farm_work::fields::{Field, parcels_near, strips};
use timefly_core::settlement::farm_work::practice;
use timefly_core::settlement::farm_work::rounds::{Rounds, Spot};
use timefly_core::settlement::farm_work::{Combine, Holding, Left, Practice, Tractor, Work, bales};
use timefly_core::spatial::TileRect;
use timefly_core::terrain::swash::swash_crest_m;
use timefly_core::terrain::{blended_water, drawn_ground_m};
use timefly_core::vegetation::place::{cropland, keeps_fields_off, meadow};
use timefly_core::works::RailClearance;
use timefly_settlement::farm_machines::{
    self as models, Driver, Model, Spinning, TRACTOR_PAINTS, bales::pile, bales::windrows,
};

use super::tiles::SettlementTiles;
use crate::audio::{Cue, SoundLoop, Voice};
use crate::people::{daylit, spawn_person};
use crate::scatter::ScatterAnchor;
use crate::scene::obstacles::mobile::{Body, Bounds, TrackOrigin};
use crate::scene::{PlantView, TERRAIN_LAYER};
use crate::spotting::Spottable;
use crate::terrain::clearings::{TerrainClearings, parcel_meets_landmark};

/// Fields whose middle is within this distance (m) of the fly are drawn, and kept a little
/// further out.
const REACH_M: f64 = 900.0;
const KEEP_M: f64 = 1_050.0;
/// They fade out over the last of the way (m).
const FADE_M: f32 = 150.0;
/// The fields are looked through again once the fly has gone this far (m), or this often (s)
/// while the farms about it are still turning up.
const LOOK_AGAIN_M: f64 = 90.0;
const LOOK_EVERY_S: f32 = 1.0;
/// How many fields are measured in a frame.
const MEASURED: usize = 3;
/// The steepest ground (a slope) that a machine or a bale takes, and the shortest field (m).
const STEEPEST: f64 = 0.13;
const LEAST_M: f64 = 40.0;
/// A machine's speed (m/s) in the field.
const TRACTOR_MS: f64 = 2.1;
const COMBINE_MS: f64 = 1.5;
/// How many machines are heard at once, and how near (m) the straw behind one is laid.
const HEARD: usize = 2;
const STRAW_M: f64 = 600.0;
/// The straw behind a combine: a point every so far (m), and half its width.
const STRAW_STEP_M: f64 = 3.0;
const STRAW_HALF_M: f32 = 0.75;
/// Bales within a square of this side (m) are one body to run into.
const SOLID_M: f64 = 40.0;

const SEED_START: u32 = 0xfa_9401;
const SEED_PAINT: u32 = 0xfa_9402;
const SEED_DRIVER: u32 = 0xfa_9403;

/// The fields at work about the fly.
#[derive(Resource, Default)]
pub struct FarmWork {
    land: Option<Land>,
    look: Option<Look>,
}

/// A field with something on it, for finding one to look at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    pub work: Work,
    /// The machine's place, or the middle of the field, and the way it faces.
    pub at: DVec3,
    pub ahead: DVec3,
}

/// Which field: its holding and its middle, to a decimetre.
type Id = (Holding, [i64; 2]);

/// The region's fields.
struct Land {
    grid: Weak<RegionGrid>,
    practice: Practice,
    age: YearsBp,
    lat: f64,
    lon: f64,
    /// Where the fly was when the fields were last looked through, and how long ago (s).
    looked: Option<DVec2>,
    wait: f32,
    farms: usize,
    waiting: VecDeque<Job>,
    fields: HashMap<Id, Worked>,
}

/// A field to be measured.
#[derive(Clone, Copy, Debug)]
struct Job {
    id: Id,
    field: Field,
    work: Work,
    /// The crop on it, or none on a meadow.
    crop: Option<Crop>,
}

/// A field that has been measured.
enum Worked {
    /// Nothing fits on it.
    Bare,
    Lying(Entity, Sight),
    Machine(Box<Machine>),
}

/// A machine at work.
struct Machine {
    job: Job,
    /// The part of the field it goes over.
    field: Field,
    rounds: Rounds,
    /// How far (m) it had gone when the clock started, and its speed (m/s).
    start: f64,
    speed: f64,
    /// A combine's knife's distance ahead of it (m), and the straw's behind it.
    knife: f64,
    straw: Option<f64>,
    root: Entity,
    body: Entity,
    tool: Entity,
    /// What turns, and how far (m) the machine goes by a radian of it; the last on the tool.
    wheels: Vec<(Entity, Vec3, f32)>,
    reel: Option<(Entity, Vec3, f32)>,
    lift: f32,
    raised: f32,
    base: f32,
    track: f32,
    /// Each line's straw, and how far (m) along the last one it reaches.
    rows: Vec<Entity>,
    laid: f64,
    sight: Sight,
}

/// What everything is drawn with.
struct Look {
    paint: Handle<StandardMaterial>,
    straw: Handle<StandardMaterial>,
    plastic: Handle<StandardMaterial>,
}

impl Look {
    fn new(materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) -> Look {
        let glow = |grey: f32| crate::scene::shade_floor_emissive(Color::srgb(grey, grey, grey));
        Look {
            paint: materials.add(StandardMaterial {
                perceptual_roughness: 0.55,
                emissive: glow(0.35),
                alpha_mode: crate::scene::FADES,
                ..default()
            }),
            straw: materials.add(StandardMaterial {
                base_color_texture: Some(images.add(straw_image())),
                perceptual_roughness: 0.95,
                reflectance: 0.15,
                emissive: crate::scene::shade_floor_emissive(Color::srgb(0.55, 0.47, 0.3)),
                alpha_mode: crate::scene::FADES,
                ..default()
            }),
            plastic: materials.add(StandardMaterial {
                perceptual_roughness: 0.35,
                emissive: glow(0.45),
                alpha_mode: crate::scene::FADES,
                ..default()
            }),
        }
    }
}

fn straw_image() -> Image {
    use crate::textures::{colour_mip, linear_to_srgb, mip_chain, rgba_layer, texture_array};
    use timefly_settlement::farm_machines::bales::straw_texel;
    let side = crate::textures::TEXTURE_PX as f32;
    let layer = rgba_layer(|x, y| {
        let texel = straw_texel((x as f32 + 0.5) / side, (y as f32 + 0.5) / side);
        let [r, g, b] = texel.shade.map(linear_to_srgb);
        [r, g, b, 255]
    });
    let levels = vec![mip_chain(&layer, colour_mip)];
    let format = bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb;
    texture_array(&levels, format)
}

/// What a field's ground is checked against.
struct Ground<'a> {
    view: &'a PlantView,
    tiles: &'a SettlementTiles,
    clearings: Option<&'a TerrainClearings>,
    rail: &'a RailClearance,
}

impl Ground<'_> {
    /// The drawn ground's height (m).
    fn height(&self, p: DVec2) -> f32 {
        drawn_ground_m(&self.view.grid, &self.view.settings, p.x, p.y, 0)
    }

    fn place(&self, p: DVec2) -> DVec3 {
        DVec3::new(p.x, f64::from(self.height(p)), p.y)
    }

    /// The part of the job's field that takes a machine or bales. `None` while a settlement
    /// tile that reaches the field is not placed.
    fn measure(&self, job: &Job) -> Option<Option<Field>> {
        let grid = &self.view.grid;
        let field = &job.field;
        let reach = field.half.length();
        let rect = TileRect {
            min_m: (field.centre - reach).to_array(),
            size_m: reach * 2.,
        };
        let town = self.tiles.field_for(rect, grid)?;
        if job.id.0 == Holding::Parcel && self.meets_landmark(field.centre) {
            return Some(None);
        }
        let clear = |p: DVec2| {
            let (x, z) = (p.x, p.y);
            let off_town = town.as_ref().is_none_or(|t| {
                !t.cleared(x, z)
                    && !t.reserved(x, z)
                    && (job.id.0 == Holding::Farm
                        || !t.cultivated(x, z) && !t.urban(x, z) && !t.grazes_parcel(x, z))
            });
            off_town
                && grid.surveyed_land().at(x, z).is_none()
                && !self.tiles.mapped_block_excludes_farming(grid, p)
                && self.grows(job, p)
        };
        Some(field.level(STEEPEST, LEAST_M, |p| {
            let y = clear(p).then(|| self.height(p))?;
            (!self.wet_or_railed(p, y)).then_some(f64::from(y))
        }))
    }

    /// Whether the paint lays the job's crop or grass at `p`.
    fn grows(&self, job: &Job, p: DVec2) -> bool {
        let grid = &self.view.grid;
        match (job.id.0, job.crop) {
            (Holding::Farm, _) => !keeps_fields_off(&blended_water(grid, p.x, p.y)),
            (Holding::Parcel, Some(_)) => cropland(grid, p.x, p.y),
            (Holding::Parcel, None) => meadow(grid, p.x, p.y),
        }
    }

    fn meets_landmark(&self, p: DVec2) -> bool {
        self.clearings.is_some_and(|c| {
            let reach = f64::from(timefly_core::landuse::parcels::MAX_PARCEL_DIAGONAL_M);
            let near = c.rects.iter().take(c.wandering);
            let near: Vec<_> = near
                .filter(|r| r.contains(p.x, p.y, reach))
                .copied()
                .collect();
            !near.is_empty() && parcel_meets_landmark(p.as_vec2().to_array(), &near)
        })
    }

    fn wet_or_railed(&self, p: DVec2, y: f32) -> bool {
        let grid = &self.view.grid;
        let w = blended_water(grid, p.x, p.y);
        w.ribbon_m >= 0. && (w.level_m >= y || swash_crest_m(grid, p.x, p.y) > 0.)
            || !self.rail.allows(DVec3::new(p.x, y.into(), p.y), 8.)
    }
}

impl FarmWork {
    fn clear(&mut self, commands: &mut Commands) {
        for (_, worked) in self.land.take().into_iter().flat_map(|l| l.fields) {
            worked.remove(commands);
        }
    }

    /// Everything on the fields now.
    pub fn sights(&self) -> impl Iterator<Item = Sight> + '_ {
        let fields = self.land.iter().flat_map(|l| l.fields.values());
        fields.filter_map(|worked| match worked {
            Worked::Bare => None,
            Worked::Lying(_, sight) => Some(*sight),
            Worked::Machine(machine) => Some(machine.sight),
        })
    }

    /// Whether a combine is at work within `reach` metres of region-local `p`.
    pub fn harvesting_near(&self, p: DVec2, reach: f64) -> bool {
        self.combines().any(|m| {
            let out = m.field.within(p).abs() - m.field.half;
            out.max_element() < reach
        })
    }

    /// Whether a combine at work has cut the crop at region-local `p`.
    pub fn harvested(&self, p: DVec2, now: f64) -> bool {
        self.combines().any(|m| {
            // The whole field, with the part that it can't reach: that was cut before.
            m.job
                .field
                .within(p)
                .abs()
                .cmple(m.job.field.half + 4.)
                .all()
                && m.rounds.done(m.field.within(p), m.gone(now), m.knife)
        })
    }

    fn combines(&self) -> impl Iterator<Item = &Machine> {
        let fields = self.land.iter().flat_map(|l| l.fields.values());
        fields.filter_map(|worked| match worked {
            Worked::Machine(m) if m.knife > 0. => Some(m.as_ref()),
            _ => None,
        })
    }
}

impl Worked {
    fn remove(self, commands: &mut Commands) {
        match self {
            Worked::Bare => {}
            Worked::Lying(entity, _) => commands.entity(entity).try_despawn(),
            Worked::Machine(m) => commands.entity(m.root).try_despawn(),
        }
    }
}

type Stores<'w> = (
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
    ResMut<'w, Assets<Image>>,
);

/// Works the fields about the fly.
pub(super) fn drive(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Res<SettlementTiles>,
    (clearings, rails): (
        Option<Res<TerrainClearings>>,
        Option<Res<crate::railways::RailReservations>>,
    ),
    time: Res<Time<Virtual>>,
    (mut meshes, mut materials, mut images): Stores,
    mut work: ResMut<FarmWork>,
) {
    let Some(view) = view else {
        if work.land.is_some() {
            work.clear(&mut commands);
        }
        return;
    };
    let grid = Arc::downgrade(&view.grid);
    if work.land.as_ref().is_some_and(|l| !l.grid.ptr_eq(&grid)) {
        work.clear(&mut commands);
    }
    let FarmWork { land, look } = &mut *work;
    let land = land.get_or_insert_with(|| Land::new(&view));
    let no_rails = Arc::default();
    let rail = match rails.as_ref().map(|r| r.for_grid(&view.grid)) {
        None => &no_rails,
        Some(Some(ref rail)) => &rail.clone(),
        Some(None) => return,
    };
    let ground = Ground {
        view: &view,
        tiles: &tiles,
        clearings: clearings.as_deref(),
        rail,
    };
    land.look(time.delta_secs(), &ground);
    land.forget(&mut commands, view.camera_local_m.xz());
    if land.waiting.is_empty() && land.fields.is_empty() {
        return;
    }
    let look = look.get_or_insert_with(|| Look::new(&mut materials, &mut images));
    let now = time.elapsed_secs_f64();
    land.settle(&mut commands, look, &mut meshes, &ground, now);
    let mut machines = land.machines();
    let eye = view.camera_local_m;
    machines.sort_by(|a, b| {
        let far = |m: &Machine| m.sight.at.distance_squared(eye);
        far(a).total_cmp(&far(b))
    });
    for (rank, machine) in machines.into_iter().enumerate() {
        machine.step(&mut commands, &ground, now, time.delta_secs(), rank < HEARD);
        if machine.sight.at.distance(eye) < STRAW_M {
            machine.lay_straw(&mut commands, look, &mut meshes, &ground, now);
        }
    }
}

impl Land {
    fn new(view: &PlantView) -> Land {
        let spec = &view.grid.spec;
        let eye = view.camera_local_m;
        let dir = spec.frame().local_to_dir(eye.x, eye.z);
        let (lat, lon) = geo_to_latlon(render_to_geo(dir));
        Land {
            grid: Arc::downgrade(&view.grid),
            practice: practice(spec.snapshot, lat, lon).unwrap_or_default(),
            age: spec.snapshot,
            lat,
            lon,
            looked: None,
            wait: 0.,
            farms: 0,
            waiting: VecDeque::new(),
            fields: HashMap::new(),
        }
    }

    /// Looks through the fields about the fly if it has moved on, or if farms have turned up.
    fn look(&mut self, dt: f32, ground: &Ground) {
        self.wait -= dt;
        let farms = ground.clearings.map_or(&[][..], |c| &c.farms);
        let eye = ground.view.camera_local_m.xz();
        let moved = self.looked.is_none_or(|at| at.distance(eye) > LOOK_AGAIN_M);
        if !moved && (self.wait > 0. || farms.len() == self.farms) {
            return;
        }
        self.wait = LOOK_EVERY_S;
        self.looked = Some(eye);
        self.farms = farms.len();
        let grid = &ground.view.grid;
        let dir = grid.spec.frame().local_to_dir(eye.x, eye.y);
        (self.lat, self.lon) = geo_to_latlon(render_to_geo(dir));
        self.practice = practice(self.age, self.lat, self.lon).unwrap_or_default();
        let mut found = Vec::new();
        for patch in farms {
            let near = |f: &Field| f.centre.distance(eye) < REACH_M;
            found.extend(
                strips(patch)
                    .into_iter()
                    .filter(near)
                    .filter_map(|f| self.on_crop(f)),
            );
        }
        let on_parcel = |field: &Field| {
            let (x, z) = (field.centre.x, field.centre.y);
            let crop = self.on_crop(*field).filter(|_| cropland(grid, x, z));
            crop.or_else(|| self.on_pasture(*field).filter(|_| meadow(grid, x, z)))
        };
        let parcels = parcels_near(eye, REACH_M, |_, field| on_parcel(field).is_some());
        found.extend(parcels.iter().filter_map(|(_, field)| on_parcel(field)));
        found.retain(|job| !self.fields.contains_key(&job.id));
        found.sort_by(|a, b| {
            let far = |j: &Job| j.field.centre.distance_squared(eye);
            far(a).total_cmp(&far(b))
        });
        self.waiting = found.into();
    }

    fn on_crop(&self, field: Field) -> Option<Job> {
        let choose = match field.holding {
            Holding::Farm => choose_sown,
            Holding::Parcel => choose,
        };
        let roll = unit_hash(field.key, SEED_CROP);
        let crop = choose(self.age, self.lat, self.lon, roll)?;
        let work = self.practice.on_crop(field.key, crop, field.holding);
        job(field, work, Some(crop))
    }

    fn on_pasture(&self, field: Field) -> Option<Job> {
        job(field, self.practice.on_pasture(field.key), None)
    }

    /// Takes away the fields left behind.
    fn forget(&mut self, commands: &mut Commands, eye: DVec2) {
        let gone = self.fields.extract_if(|(_, at), _| {
            let at = DVec2::new(at[0] as f64, at[1] as f64) / 10.;
            at.distance(eye) > KEEP_M
        });
        for (_, worked) in gone {
            worked.remove(commands);
        }
    }

    /// Measures the next few fields, and puts on them what belongs there.
    fn settle(
        &mut self,
        commands: &mut Commands,
        look: &Look,
        meshes: &mut Assets<Mesh>,
        ground: &Ground,
        now: f64,
    ) {
        for _ in 0..MEASURED {
            let Some(job) = self.waiting.pop_front() else {
                return;
            };
            let Some(part) = ground.measure(&job) else {
                // Until the settlement's tile is there.
                self.waiting.push_back(job);
                continue;
            };
            let worked = part.and_then(|field| match job.work {
                Work::None => None,
                Work::Cut(left) => Some(lie(commands, look, meshes, ground, &job, field, left)),
                Work::Tillage(kind) => {
                    let reach = models::tractor_reach(kind);
                    let rounds = Rounds::new(field.half, reach, true)?;
                    let model = self.tractor(kind, job.field.key);
                    let find = Find::tractor();
                    let speed = (TRACTOR_MS, 0., None);
                    let way = (field, rounds);
                    Some(start(
                        commands, look, meshes, ground, job, way, model, find, speed, now,
                    ))
                }
                Work::Harvest(kind, straw) => {
                    let reach = models::combine_reach(kind);
                    let rounds = Rounds::new(field.half, reach, false)?;
                    let model = self.combine(kind, job.crop.unwrap_or(Crop::Wheat), job.field.key);
                    let find = Find::combine_harvester();
                    let straw = straw.then(|| models::tail_m(kind));
                    let speed = (COMBINE_MS, models::knife_m(kind), straw);
                    let way = (field, rounds);
                    Some(start(
                        commands, look, meshes, ground, job, way, model, find, speed, now,
                    ))
                }
            });
            self.fields.insert(job.id, worked.unwrap_or(Worked::Bare));
        }
    }

    fn driver(&self, key: [i32; 2]) -> Driver {
        let year = self.age.year();
        Driver::at(self.lat, self.lon, year, unit_hash(key, SEED_DRIVER))
    }

    fn tractor(&self, kind: Tractor, key: [i32; 2]) -> Model {
        let roll = unit_hash(key, SEED_PAINT);
        // The first tractors were mostly grey, and later ones hardly ever.
        let paint = match kind {
            Tractor::Steel => TRACTOR_PAINTS[if roll < 0.7 { 5 } else { 4 }],
            _ => TRACTOR_PAINTS[(roll * 5.) as usize],
        };
        models::tractor(kind, paint, self.driver(key))
    }

    fn combine(&self, kind: Combine, crop: Crop, key: [i32; 2]) -> Model {
        models::combine(kind, crop, unit_hash(key, SEED_PAINT), self.driver(key))
    }

    fn machines(&mut self) -> Vec<&mut Machine> {
        let fields = self.fields.values_mut();
        fields
            .filter_map(|worked| match worked {
                Worked::Machine(machine) => Some(machine.as_mut()),
                _ => None,
            })
            .collect()
    }
}

/// The job of putting `work` on `field`, if there is any.
fn job(field: Field, work: Work, crop: Option<Crop>) -> Option<Job> {
    let at = (field.centre * 10.).round();
    (work != Work::None).then_some(Job {
        id: (field.holding, [at.x as i64, at.y as i64]),
        field,
        work,
        crop,
    })
}

/// Drawn out to `range` metres.
fn drawn_to(range: f32) -> VisibilityRange {
    VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: range - FADE_M..range,
        use_aabb: false,
    }
}

/// Bales, stooks or cocks lying on `field`.
fn lie(
    commands: &mut Commands,
    look: &Look,
    meshes: &mut Assets<Mesh>,
    ground: &Ground,
    job: &Job,
    field: Field,
    left: Left,
) -> Worked {
    let origin = ground.place(field.centre);
    let size = left.size();
    let mut places = Vec::new();
    let mut solid: HashMap<IVec2, Vec<(DVec2, Bounds)>> = HashMap::new();
    let turn = field.axis.to_angle() as f32;
    for bale in bales::lying(left, job.field.key, field.half, field.holding) {
        let at = field.place(bale.at);
        let rotation = Quat::from_rotation_y(-(turn + bale.turn));
        let along = (rotation * Vec3::X).xz().as_dvec2() * f64::from(size.x) * 0.4;
        let across = along.perp().normalize() * f64::from(size.z) * 0.4;
        let high = |p: DVec2| ground.height(p);
        let [ahead, behind] = [high(at + along), high(at - along)];
        let [right, other] = [high(at + across), high(at - across)];
        let slope = |a: f32, b: f32, m: f32| ((a - b) / (0.8 * m)).clamp(-0.3, 0.3).atan();
        let tilt = Quat::from_rotation_z(slope(ahead, behind, size.x))
            * Quat::from_rotation_x(-slope(right, other, size.z));
        let foot = (ahead + behind + right + other) / 4. + bale.up;
        let local = DVec3::new(at.x, f64::from(foot), at.y) - origin;
        let place = Transform::from_translation(local.as_vec3()).with_rotation(rotation * tilt);
        places.push((place, bale.seed));
        let cell = (at / SOLID_M).floor().as_ivec2();
        let middle = local.as_vec3() + Vec3::Y * size.y / 2.;
        let bounds = Bounds {
            centre: middle,
            half: turned_half(size, rotation),
        };
        solid.entry(cell).or_default().push((at, bounds));
    }
    let mesh = pile(left, job.crop.is_none(), &places, job.field.key[0] as u32);
    let material = match left {
        Left::Wrapped => &look.plastic,
        _ => &look.straw,
    };
    let root = commands
        .spawn((
            ScatterAnchor { local_m: origin },
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material.clone()),
            Transform::default(),
            Visibility::Inherited,
            RenderLayers::layer(TERRAIN_LAYER),
            drawn_to(REACH_M as f32),
        ))
        .id();
    for bales in solid.into_values() {
        // The body stands among its own bales: it counts only near the fly.
        let middle = bales.iter().map(|(at, _)| *at).sum::<DVec2>() / bales.len() as f64;
        let shift = (middle - origin.xz()).as_vec2();
        let shift = Vec3::new(shift.x, 0., shift.y);
        let parts = bales.into_iter().map(|(_, b)| Bounds {
            centre: b.centre - shift,
            ..b
        });
        commands.spawn((
            ChildOf(root),
            Transform::from_translation(shift),
            Visibility::Inherited,
            Body {
                parts: parts.collect(),
                occupant: None,
                previous: None,
            },
        ));
    }
    let ahead = DVec3::new(field.axis.x, 0., field.axis.y);
    let sight = Sight {
        work: job.work,
        at: origin,
        ahead,
    };
    Worked::Lying(root, sight)
}

/// Half the size of the level box along the axes that holds a bale of `size`, turned.
fn turned_half(size: Vec3, rotation: Quat) -> Vec3 {
    let axes = Mat3::from_quat(rotation);
    let half = size / 2. * 0.94;
    axes.x_axis.abs() * half.x + axes.y_axis.abs() * half.y + axes.z_axis.abs() * half.z
}

/// A machine that starts on `field`, going round it by `rounds`: at a `speed`, with its knife
/// so far ahead and the straw so far behind.
#[expect(clippy::too_many_arguments, reason = "a machine's whole description")]
fn start(
    commands: &mut Commands,
    look: &Look,
    meshes: &mut Assets<Mesh>,
    ground: &Ground,
    job: Job,
    (field, rounds): (Field, Rounds),
    model: Model,
    find: Find,
    (speed, knife, straw): (f64, f64, Option<f64>),
    now: f64,
) -> Worked {
    // Placed about a point on its field, for precision. It has the ground's true height, as the
    // moving boxes ask.
    let origin = DVec3::new(field.centre.x, 0., field.centre.y);
    let root = commands
        .spawn((
            ScatterAnchor { local_m: origin },
            Transform::default(),
            Visibility::Inherited,
        ))
        .id();
    let bounds = |(centre, half): &(Vec3, Vec3)| Bounds {
        centre: *centre,
        half: *half,
    };
    let body = commands
        .spawn((
            ChildOf(root),
            Transform::default(),
            Visibility::Inherited,
            TrackOrigin(origin.xz()),
            Body {
                parts: model.solid.iter().map(bounds).collect(),
                occupant: None,
                previous: None,
            },
            Spottable::new(find, model.length),
        ))
        .id();
    let mut part = |parent: Entity, mesh: Mesh, at: Vec3| {
        commands
            .spawn((
                ChildOf(parent),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(look.paint.clone()),
                Transform::from_translation(at),
                Visibility::Inherited,
                RenderLayers::layer(TERRAIN_LAYER),
                drawn_to(REACH_M as f32),
            ))
            .id()
    };
    part(body, model.body, Vec3::ZERO);
    let tool = part(body, model.tool, Vec3::ZERO);
    let mut spin = |parent: Entity, s: Spinning| (part(parent, s.mesh, s.at), s.at, s.radius);
    let wheels = model.wheels.into_iter().map(|s| spin(body, s)).collect();
    let reel = model.reel.map(|s| spin(tool, s));
    if let Some(driver) = model.driver {
        let driver = (meshes.add(driver.body), driver.head);
        let shared = (RenderLayers::layer(TERRAIN_LAYER), drawn_to(REACH_M as f32));
        spawn_person(commands, body, driver, daylit(), shared);
    }
    let share = f64::from(unit_hash(job.field.key, SEED_START));
    let mut machine = Machine {
        // A combine has always some way still to go.
        start: rounds.length_m() * share * if knife > 0. { 0.6 } else { 2. },
        job,
        field,
        rounds,
        speed,
        knife,
        straw,
        root,
        body,
        tool,
        wheels,
        reel,
        lift: model.lift,
        raised: 0.,
        base: model.base,
        track: model.track,
        rows: Vec::new(),
        laid: 0.,
        sight: Sight {
            work: job.work,
            at: origin,
            ahead: DVec3::X,
        },
    };
    machine.step(commands, ground, now, 0., false);
    Worked::Machine(Box::new(machine))
}

impl Machine {
    /// How far (m) it has gone at `now` (s): a combine that is done stands still.
    fn gone(&self, now: f64) -> f64 {
        let gone = self.start + self.speed * now;
        if self.knife > 0. {
            gone.min(self.rounds.length_m())
        } else {
            gone
        }
    }

    fn stands(&self, now: f64) -> bool {
        self.knife > 0. && self.gone(now) >= self.rounds.length_m()
    }

    /// Its region-local pose at a `spot` of its round, on the ground under its wheels.
    fn pose(&self, ground: &Ground, spot: Spot) -> (DVec3, [Vec3; 2]) {
        let at = self.field.place(spot.at);
        let axis = self.field.axis;
        let ahead = axis * spot.ahead.x + axis.perp() * spot.ahead.y;
        let under = |along: f32, side: f32| {
            let p = at + ahead * f64::from(along) + ahead.perp() * f64::from(side * self.track);
            f64::from(ground.height(p))
        };
        let own = [under(0., -1.), under(0., 1.)];
        let other = [under(self.base, -1.), under(self.base, 1.)];
        let mean = |h: [f64; 2]| (h[0] + h[1]) / 2.;
        let rise = (mean(other) - mean(own)) / f64::from(self.base);
        let lean = (own[1] - own[0] + other[1] - other[0]) / (4. * f64::from(self.track));
        let nose = DVec3::new(ahead.x, rise, ahead.y).normalize();
        let side = ahead.perp();
        let right = DVec3::new(side.x, lean, side.y);
        let right = right.reject_from_normalized(nose).normalize();
        (
            DVec3::new(at.x, mean(own), at.y),
            [nose.as_vec3(), right.as_vec3()],
        )
    }

    /// Puts it where it is at `now`, `dt` seconds after the last time.
    fn step(&mut self, commands: &mut Commands, ground: &Ground, now: f64, dt: f32, heard: bool) {
        let (gone, stands) = (self.gone(now), self.stands(now));
        let spot = self.rounds.at(gone);
        let (at, [ahead, right]) = self.pose(ground, spot);
        let origin = DVec3::new(self.field.centre.x, 0., self.field.centre.y);
        let turn = Quat::from_mat3(&Mat3::from_cols(ahead, right.cross(ahead), right)).normalize();
        commands
            .entity(self.body)
            .insert(Transform::from_translation((at - origin).as_vec3()).with_rotation(turn));
        self.sight.at = at;
        self.sight.ahead = ahead.as_dvec3();
        // The tool comes up at the end of a line and goes down on the next.
        let want = if spot.working && !stands { 0. } else { 1. };
        self.raised += (want - self.raised).clamp(-dt * 0.7, dt * 0.7);
        commands
            .entity(self.tool)
            .insert(Transform::from_xyz(0., self.raised * self.lift, 0.));
        for (entity, axle, radius) in self.wheels.iter().chain(&self.reel) {
            let angle = (gone / f64::from(*radius)).rem_euclid(std::f64::consts::TAU);
            commands.entity(*entity).insert(
                Transform::from_translation(*axle)
                    .with_rotation(Quat::from_rotation_z(-angle as f32)),
            );
        }
        let mut root = commands.entity(self.root);
        if heard && !stands {
            // A combine roars deeper than a tractor.
            let pitch = if self.knife > 0. { 0.78 } else { 0.98 };
            root.insert(SoundLoop {
                voice: Voice::pitched(Cue::DieselTrain, pitch).at(-7.0),
                at_m: at + DVec3::Y * 1.5,
            });
        } else {
            root.remove::<SoundLoop>();
        }
    }

    /// Lays the straw behind a combine as far as it has got.
    fn lay_straw(
        &mut self,
        commands: &mut Commands,
        look: &Look,
        meshes: &mut Assets<Mesh>,
        ground: &Ground,
        now: f64,
    ) {
        let Some(tail) = self.straw else {
            return;
        };
        let gone = self.gone(now) - tail;
        if !self.rows.is_empty() && gone - self.laid < STRAW_STEP_M {
            return;
        }
        let origin = DVec3::new(self.field.centre.x, 0., self.field.centre.y);
        // The last row grew, and new ones may have started.
        let kept = self.rows.len().saturating_sub(1);
        if let Some(last) = self.rows.get(kept) {
            commands.entity(*last).try_despawn();
        }
        self.rows.truncate(kept);
        for [from, to] in self.rounds.finished(gone).skip(kept) {
            let steps = (from.distance(to) / STRAW_STEP_M).floor() as usize;
            let line: Vec<Vec3> = (0..=steps)
                .map(|k| {
                    let along = from.move_towards(to, k as f64 * STRAW_STEP_M);
                    (ground.place(self.field.place(along)) - origin).as_vec3()
                })
                .collect();
            let mut row = commands.spawn((
                ChildOf(self.root),
                Transform::default(),
                Visibility::Inherited,
            ));
            if line.len() > 1 {
                row.insert((
                    Mesh3d(meshes.add(windrows(&[line], STRAW_HALF_M))),
                    MeshMaterial3d(look.straw.clone()),
                    RenderLayers::layer(TERRAIN_LAYER),
                    bevy::light::NotShadowCaster,
                    drawn_to(STRAW_M as f32),
                ));
            }
            self.rows.push(row.id());
        }
        self.laid = gone.max(0.);
    }
}

#[cfg(test)]
#[path = "tests/farm_work.rs"]
mod tests;
