//! Wind turbines, windmills and wind pumps ([`timefly_settlement::wind`]) of the settlement
//! tiles shown, their rotors turning in the wind.
//!
//! Each is drawn as far as its size lets it be made out, a turbine for kilometres; where a great
//! wind farm has more of them than [`MOST`] within that, all of them are drawn a shorter way.

use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;

use bevy::camera::visibility::{RenderLayers, VisibilityRange};
use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::deep_time::YearCe;
use timefly_core::discoveries::Find;
use timefly_core::settlement::sites::seed_unit_at;
use timefly_core::settlement::wind::{Engine, Mill};
use timefly_settlement::wind::Placed;
use timefly_settlement::wind_models::{self as models, SEA_FOOT_M};

use super::tiles::SettlementTiles;
use crate::audio::{Cue, SoundLoop, Voice};
use crate::scene::obstacles::mobile::{Body, Bounds};
use crate::scene::{PlantView, TERRAIN_LAYER};
use crate::spotting::Spottable;

/// At most this many are drawn...
const MOST: usize = 600;
/// ...and this many built in a frame.
const BUILT: usize = 20;
/// They are looked through again once the fly has gone this far (m).
const LOOK_AGAIN_M: f64 = 60.0;
/// How far (m) a turbine is drawn for each metre of its rotor, and the least and the most.
const TURBINE_REACH: f64 = 110.0;
const TURBINE_REACH_M: [f64; 2] = [1_500.0, 11_000.0];
const MILL_REACH_M: f64 = 4_500.0;
const PUMP_REACH_M: f64 = 1_800.0;
/// They fade out over this last share of the way, and are kept a little past it.
const FADE: f32 = 0.08;
const KEPT: f64 = 1.05;
/// The reach is shortened by steps of this share of it.
const STEP: f64 = 0.05;
/// How many are heard at once.
const HEARD: usize = 3;
/// Half how thick (m) the smallest box about a turning part is.
const LEAST_HALF_M: f32 = 0.12;
const STREAM_PHASE: u32 = 0x4d31;

/// What stands in the wind about the fly.
#[derive(Resource, Default)]
pub struct WindDrawn {
    look: Option<Look>,
    drawn: HashMap<Id, Drawn>,
    /// Where the fly was, and which tiles were shown, when they were last looked through.
    looked: Option<(DVec2, usize)>,
    waiting: Vec<(Id, Placed)>,
    /// The share of their whole way that they are drawn.
    reach: f64,
}

/// A tile's entity, and the place in its list.
type Id = (Entity, usize);

struct Drawn {
    placed: Placed,
    root: Entity,
    /// What is drawn, for how far.
    parts: Vec<Entity>,
    /// What sounds, if it turns.
    turning: Option<Entity>,
    heard: bool,
}

/// Something that the wind turns.
#[derive(Component, Clone, Copy, Debug)]
pub struct Turns {
    /// How it lies before it is turned about its own +X, or +Y for a mill with upright vanes.
    lies: Quat,
    axis: Vec3,
    /// Radians a second, and where it was when the clock started.
    speed: f64,
    phase: f64,
}

impl Turns {
    fn at(&self, now: f64) -> Quat {
        let angle = (self.phase + self.speed * now).rem_euclid(TAU);
        self.lies * Quat::from_axis_angle(self.axis, angle as f32)
    }
}

/// What everything is drawn with.
struct Look {
    white: Handle<StandardMaterial>,
    tower: Handle<Mesh>,
    lattice: Handle<Mesh>,
    sea_foot: Handle<Mesh>,
    nacelle: Handle<Mesh>,
    rotors: [Handle<Mesh>; 2],
    blades: Body,
    mills: HashMap<(Mill, usize), MillLook>,
}

struct MillLook {
    body: (Handle<Mesh>, Handle<StandardMaterial>),
    rotor: (Handle<Mesh>, Handle<StandardMaterial>),
    rotors: Vec<models::Rotor>,
    solid: Body,
    height: f32,
}

/// How far (m) one is drawn at most.
fn reach_m(placed: &Placed) -> f64 {
    match placed.engine {
        Engine::Mill(mill) if mill.pumps() => PUMP_REACH_M,
        Engine::Mill(_) => MILL_REACH_M,
        _ => {
            let [least, most] = TURBINE_REACH_M;
            (TURBINE_REACH * f64::from(placed.rotor_m)).clamp(least, most)
        }
    }
}

fn find(engine: Engine) -> Find {
    match engine {
        Engine::Turbine | Engine::Lattice => Find::wind_turbine(),
        Engine::Mill(mill) => Find::windmill(mill),
    }
}

fn drawn_to(metres: f64) -> VisibilityRange {
    let range = metres as f32;
    VisibilityRange {
        start_margin: 0.0..0.0,
        end_margin: range * (1. - FADE)..range,
        use_aabb: false,
    }
}

/// Boxes about what turns, each along `arms` of its reach of 1, `half` m thick and wide.
fn arm_boxes(arms: usize, cuts: usize, [from, to]: [f32; 2], half: impl Fn(f32) -> Vec3) -> Body {
    let boxes = (0..arms).flat_map(|k| {
        let turn = Quat::from_rotation_x(std::f32::consts::TAU * k as f32 / arms as f32);
        let half = &half;
        (0..cuts).map(move |c| {
            let step = (to - from) / cuts as f32;
            let out = from + step * (c as f32 + 0.5);
            let own = half(out).with_y(step / 2.);
            let axes = Mat3::from_quat(turn);
            Bounds {
                centre: turn * Vec3::Y * out,
                half: axes.y_axis.abs() * own.y + axes.z_axis.abs() * own.z + Vec3::X * own.x,
            }
        })
    });
    Body {
        parts: boxes.collect(),
        occupant: None,
        previous: None,
    }
}

impl Look {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Look {
        let parts = models::turbine_parts();
        Look {
            white: materials.add(StandardMaterial {
                perceptual_roughness: 0.55,
                emissive: crate::scene::shade_floor_emissive(Color::srgb(0.8, 0.8, 0.8)),
                alpha_mode: crate::scene::FADES,
                ..default()
            }),
            tower: meshes.add(parts.tower),
            lattice: meshes.add(parts.lattice),
            sea_foot: meshes.add(parts.sea_foot),
            nacelle: meshes.add(parts.nacelle),
            rotors: [parts.rotor, parts.banded].map(|m| meshes.add(m)),
            blades: arm_boxes(3, 9, [0.03, 1.], |out| {
                Vec3::new(0.012, 0., 0.034 - 0.024 * out)
            }),
            mills: HashMap::new(),
        }
    }

    fn mill(
        &mut self,
        (meshes, materials): (&mut Assets<Mesh>, &mut Assets<StandardMaterial>),
        mill: Mill,
        look: usize,
    ) -> &MillLook {
        self.mills.entry((mill, look)).or_insert_with(|| {
            let model = models::windmill(mill, look);
            // The shade's light takes no notice of the vertices' colours.
            let paint = |mesh: &Mesh| {
                let [r, g, b] = models::mean_colour(mesh).to_array();
                StandardMaterial {
                    perceptual_roughness: 0.85,
                    reflectance: 0.2,
                    emissive: crate::scene::shade_floor_emissive(Color::linear_rgb(r, g, b)),
                    alpha_mode: crate::scene::FADES,
                    ..default()
                }
            };
            let body = materials.add(paint(&model.body));
            let sails = materials.add(StandardMaterial {
                double_sided: true,
                cull_mode: None,
                // The sun shines through the cloth.
                diffuse_transmission: 0.35,
                alpha_mode: crate::scene::FADES,
                ..paint(&model.rotor)
            });
            MillLook {
                body: (meshes.add(model.body), body),
                rotor: (meshes.add(model.rotor), sails),
                solid: mill_sweep(mill, model.rotors[0].reach),
                rotors: model.rotors,
                height: model.height,
            }
        })
    }
}

/// The boxes about the sails of a `mill` that reach so far (m), or its wheel.
fn mill_sweep(mill: Mill, reach: f32) -> Body {
    let (arms, half): (usize, fn(f32) -> Vec3) = match mill {
        // The walls about the upright vanes keep the fly out.
        Mill::Panemone => return Body::boxes([]),
        // A close wheel is a disc, whichever way it is turned.
        Mill::FarmPump | Mill::WoodPump => {
            return arm_boxes(8, 3, [0.1 * reach, reach], |out| {
                Vec3::new(LEAST_HALF_M, 0., (0.4 * out).max(LEAST_HALF_M))
            });
        }
        Mill::Cloth | Mill::SailPump => (8, |out| Vec3::new(0.2, 0., 0.2 * out)),
        _ => (4, |out| {
            Vec3::new(0.25, 0., if out < 2. { 0.2 } else { 1. })
        }),
    };
    arm_boxes(arms, 6, [0., reach], half)
}

type Stores<'w> = (
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
);

/// Builds what stands near enough to be seen, nearest first, and takes away the rest.
pub(super) fn draw(
    mut commands: Commands,
    tiles: Res<SettlementTiles>,
    view: Option<Res<PlantView>>,
    (mut meshes, mut materials): Stores,
    mut wind: ResMut<WindDrawn>,
) {
    let wind = &mut *wind;
    let Some(view) = view else {
        // Their tiles take them along.
        wind.drawn.clear();
        wind.waiting.clear();
        wind.looked = None;
        return;
    };
    let eye = DVec2::new(view.camera_local_m.x, view.camera_local_m.z);
    let shown: HashSet<Entity> = tiles.shown().map(|(_, t)| t.entity).collect();
    let known = wind.drawn.len() + wind.waiting.len();
    wind.drawn.retain(|(tile, _), _| shown.contains(tile));
    wind.waiting.retain(|((tile, _), _)| shown.contains(tile));
    let changed = known != wind.drawn.len() + wind.waiting.len();
    let moved = wind
        .looked
        .is_none_or(|(at, count)| at.distance(eye) > LOOK_AGAIN_M || count != shown.len());
    if moved || changed {
        wind.looked = Some((eye, shown.len()));
        wind.look_through(&mut commands, &tiles, eye);
    }
    let today = YearCe::PRESENT == view.grid.spec.snapshot.year();
    let count = wind.waiting.len().min(BUILT);
    if count > 0 {
        let mut look = wind
            .look
            .take()
            .unwrap_or_else(|| Look::new(&mut meshes, &mut materials));
        let origins: HashMap<Entity, DVec2> = tiles
            .shown()
            .map(|(key, t)| (t.entity, DVec2::from(key.rect().min_m)))
            .collect();
        for (id, placed) in wind.waiting.drain(..count) {
            let origin = DVec3::new(origins[&id.0].x, 0., origins[&id.0].y);
            let mut site = Building {
                commands: &mut commands,
                stores: (&mut meshes, &mut materials),
                look: &mut look,
                placed,
                today,
                range: drawn_to(reach_m(&placed) * wind.reach),
                parts: Vec::new(),
            };
            wind.drawn.insert(id, site.build(id.0, origin));
        }
        wind.look = Some(look);
    }
    wind.sound(&mut commands, view.camera_local_m);
}

fn near_wind(tiles: &SettlementTiles, eye: DVec2) -> Vec<(f64, Id, Placed)> {
    let mut near: Vec<(f64, Id, Placed)> = Vec::new();
    for (key, tile) in tiles.shown() {
        let away = key.distance_m(eye);
        for (k, placed) in tile.layout.survey.wind.iter().enumerate() {
            let whole = reach_m(placed) * KEPT;
            if away > whole {
                continue;
            }
            let at = DVec2::new(placed.at.x.into(), placed.at.z.into());
            let share = at.distance(eye) / whole;
            if share < 1. {
                near.push((share, (tile.entity, k), *placed));
            }
        }
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near
}

impl WindDrawn {
    /// Everything that is drawn.
    pub fn standing(&self) -> impl Iterator<Item = &Placed> {
        self.drawn.values().map(|d| &d.placed)
    }

    /// Whether some are still to be built.
    pub fn building(&self) -> bool {
        !self.waiting.is_empty()
    }

    fn apply_reach(&mut self, commands: &mut Commands, reach: f64) {
        if reach == self.reach {
            return;
        }
        self.reach = reach;
        for d in self.drawn.values() {
            let range = drawn_to(reach_m(&d.placed) * reach);
            for part in &d.parts {
                commands.entity(*part).try_insert(range.clone());
            }
        }
    }

    fn look_through(&mut self, commands: &mut Commands, tiles: &SettlementTiles, eye: DVec2) {
        let mut near = near_wind(tiles, eye);
        let reach = match near.get(MOST) {
            Some((share, ..)) => ((share / STEP).floor() * STEP).max(STEP),
            None => 1.,
        };
        near.retain(|(share, ..)| *share < reach);
        self.apply_reach(commands, reach);
        let wanted: HashSet<Id> = near.iter().map(|(_, id, _)| *id).collect();
        self.drawn.retain(|id, d| {
            let keep = wanted.contains(id);
            if !keep {
                commands.entity(d.root).try_despawn();
            }
            keep
        });
        let new = near.into_iter().map(|(_, id, placed)| (id, placed));
        self.waiting = new.filter(|(id, _)| !self.drawn.contains_key(id)).collect();
    }

    /// Lets the nearest ones that turn be heard.
    fn sound(&mut self, commands: &mut Commands, eye: DVec3) {
        let mut near: Vec<(f64, Id)> = self
            .drawn
            .iter()
            .filter(|(_, d)| d.turning.is_some())
            .map(|(id, d)| (hub_m(&d.placed).distance(eye), *id))
            .filter(|(far, id)| *far < f64::from(voice(&self.drawn[id].placed).reach_m()))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(HEARD);
        for (id, d) in &mut self.drawn {
            let heard = near.iter().any(|(_, n)| n == id);
            let Some(turning) = d.turning.filter(|_| heard != d.heard) else {
                continue;
            };
            d.heard = heard;
            if heard {
                commands.entity(turning).try_insert(SoundLoop {
                    voice: voice(&d.placed),
                    at_m: hub_m(&d.placed),
                });
            } else {
                commands.entity(turning).try_remove::<SoundLoop>();
            }
        }
    }
}

/// About where it sounds from (region-local).
fn hub_m(placed: &Placed) -> DVec3 {
    let up = match placed.engine {
        Engine::Mill(Mill::FarmPump | Mill::WoodPump | Mill::SailPump) => 8.,
        Engine::Mill(_) => 9.,
        _ => placed.hub_m,
    };
    placed.at.as_dvec3() + DVec3::Y * f64::from(up)
}

fn voice(placed: &Placed) -> Voice {
    match placed.engine {
        Engine::Mill(mill) if mill.pumps() => Voice::pitched(Cue::WindPump, placed.pace()),
        Engine::Mill(_) => Voice::pitched(Cue::Windmill, placed.pace()),
        // A small rotor goes round faster.
        _ => {
            let pitch = (placed.pace() / 1.2).powf(0.35).clamp(0.8, 1.5);
            Voice::pitched(Cue::WindTurbine, pitch)
        }
    }
}

/// One that is being built.
struct Building<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    stores: (&'a mut Assets<Mesh>, &'a mut Assets<StandardMaterial>),
    look: &'a mut Look,
    placed: Placed,
    today: bool,
    range: VisibilityRange,
    parts: Vec<Entity>,
}

impl Building<'_, '_, '_> {
    fn build(&mut self, tile: Entity, origin: DVec3) -> Drawn {
        let p = self.placed;
        let height = match p.engine {
            Engine::Mill(mill) => {
                let (meshes, materials) = &mut self.stores;
                self.look.mill((meshes, materials), mill, p.look).height
            }
            _ => p.hub_m + p.rotor_m / 2.,
        };
        let root = self
            .commands
            .spawn((
                ChildOf(tile),
                Transform::from_translation((p.at.as_dvec3() - origin).as_vec3())
                    .with_rotation(Quat::from_rotation_y(p.yaw)),
                Visibility::Inherited,
                Spottable::new(find(p.engine), height),
            ))
            .id();
        let turning = match p.engine {
            Engine::Mill(mill) => self.mill(root, mill),
            _ => self.turbine(root),
        };
        Drawn {
            placed: p,
            root,
            parts: std::mem::take(&mut self.parts),
            turning: p.turns(self.today).then_some(turning),
            heard: false,
        }
    }

    fn part(
        &mut self,
        root: Entity,
        mesh: Handle<Mesh>,
        material: Handle<StandardMaterial>,
        at: Transform,
    ) -> Entity {
        let part = self
            .commands
            .spawn((
                ChildOf(root),
                Mesh3d(mesh),
                MeshMaterial3d(material),
                at,
                Visibility::Inherited,
                RenderLayers::layer(TERRAIN_LAYER),
                self.range.clone(),
            ))
            .id();
        self.parts.push(part);
        part
    }

    /// Its rotor's turning: `whole` radians a second, if it turns.
    fn turns(&self, lies: Quat, axis: Vec3, whole: f32, k: usize) -> Turns {
        let turns = self.placed.turns(self.today);
        Turns {
            lies,
            axis,
            speed: if turns { whole.into() } else { 0. },
            phase: TAU * seed_unit_at(self.placed.seed, STREAM_PHASE, k as u64),
        }
    }

    fn turbine(&mut self, root: Entity) -> Entity {
        let p = self.placed;
        let white = self.look.white.clone();
        let from = p.tower_from_m();
        let tower = Transform::from_xyz(0., from, 0.);
        let half = p.tower_m();
        if p.engine == Engine::Lattice {
            let size = Vec3::new(2. * half, p.hub_m - from, 2. * half);
            let mesh = self.look.lattice.clone();
            self.part(root, mesh, white.clone(), tower.with_scale(size));
        } else {
            let size = Vec3::new(half, p.hub_m - from, half);
            let mesh = self.look.tower.clone();
            self.part(root, mesh, white.clone(), tower.with_scale(size));
        }
        if p.at_sea {
            let wide = (half / 3.).clamp(0.5, 1.4);
            let size = Vec3::new(wide, from / SEA_FOOT_M, wide);
            let mesh = self.look.sea_foot.clone();
            let foot = Transform::from_scale(size);
            self.part(root, mesh, white.clone(), foot);
        }
        let hub = Transform::from_translation(p.hub()).with_scale(Vec3::splat(p.rotor_m / 2.));
        let nacelle = self.look.nacelle.clone();
        self.part(root, nacelle, white.clone(), hub);
        let rotor = self.look.rotors[usize::from(p.banded)].clone();
        // With the clock, as seen from ahead.
        let turns = self.turns(Quat::IDENTITY, Vec3::X, -p.pace(), 0);
        let blades = self.look.blades.clone();
        let rotor = self.part(root, rotor, white, hub);
        self.commands.entity(rotor).insert((turns, blades));
        rotor
    }

    fn mill(&mut self, root: Entity, mill: Mill) -> Entity {
        let p = self.placed;
        let model = &self.look.mills[&(mill, p.look)];
        let (body, paint) = model.body.clone();
        // A tail or a vane is a sheet, and is seen from both sides.
        let (sails, cloth) = model.rotor.clone();
        let solid = model.solid.clone();
        let rotors: Vec<(Vec3, Vec3, f32)> = model
            .rotors
            .iter()
            .map(|r| (r.at, r.axis, r.speed))
            .collect();
        self.part(root, body, paint, Transform::IDENTITY);
        let mut first = None;
        for (k, (at, shaft, speed)) in rotors.into_iter().enumerate() {
            let (lies, axis) = if mill == Mill::Panemone {
                (Quat::IDENTITY, Vec3::Y)
            } else {
                (Quat::from_rotation_arc(Vec3::X, shaft), Vec3::X)
            };
            let turns = self.turns(lies, axis, speed * p.pace(), k);
            let place = Transform::from_translation(at).with_rotation(turns.at(0.));
            let rotor = self.part(root, sails.clone(), cloth.clone(), place);
            self.commands.entity(rotor).insert(turns);
            if !solid.parts.is_empty() {
                self.commands.entity(rotor).insert(solid.clone());
            }
            first.get_or_insert(rotor);
        }
        first.unwrap_or(root)
    }
}

/// Turns the rotors by the clock.
pub(super) fn turn(time: Res<Time<Virtual>>, mut rotors: Query<(&Turns, &mut Transform)>) {
    let now = time.elapsed_secs_f64();
    for (turns, mut place) in &mut rotors {
        let rotation = turns.at(now);
        if place.rotation != rotation {
            place.rotation = rotation;
        }
    }
}

#[cfg(test)]
#[path = "tests/wind.rs"]
mod tests;
