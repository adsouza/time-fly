//! The ducks of ponds, lakes, slow rivers and canals. The core says which kinds live at a place
//! and year, where a party of them keeps and how each swims ([`timefly_core::fauna::ducks`]); this
//! looks for the parties of the tiles near the camera, draws the ones that are near, and moves
//! them aside for a boat. A duck that sees the fly turns to it, and one of the party quacks.
use super::aquatic::unseen_tiles;
use super::attention::{Response, Style};
use super::street_animals::{
    Drawn, Look, Reach, drawn_part, fur_or_feathers, head_on, point_at_swatches, put,
};
use super::*;
use crate::application::dive::{DiveState, WaterHere, Waters};
use crate::application::view::Canals;
use crate::audio::SoundAt;
use crate::ships::boating::{Boating, OnRound};
use crate::ships::{dropped, over_water};
use crate::sky::RegionSky;
use crate::terrain::TerrainScene;
use bevy::math::Vec3Swizzles;
use std::collections::HashMap;
use std::sync::{Arc, Weak};
use timefly_core::fauna::ducks::{Land as Shores, Party, Pose, TILE_M, Wet, gives_way, party};
use timefly_core::fauna::ranges::Spot;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::landmarks::pools::{self, Pool, SURFACE_M};
use timefly_core::landmarks::{for_region_in, table};
use timefly_core::maritime::shipped_vessels;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{LodSettings, blended_height_m, curvature_drop_m};
use timefly_core::vegetation::continent::continent_of_present;
use timefly_core::water::Water;
use timefly_landmarks::park::WATER_Y;
use timefly_wildlife::ducks::{Plumage, Stroke, model, paddling, tucked};

const REACH: Reach = Reach {
    spawn_m: 190.0,
    keep_m: 205.0,
};
/// Their feet are drawn this near (m), and fade out over the last of it.
const FEET_M: f64 = 24.0;
const FEET_FADE_M: std::ops::Range<f32> = 18.0..23.0;
/// They fade out over this distance (m).
const FADE_M: std::ops::Range<f32> = 155.0..185.0;
/// How many tiles are looked at in a frame: those round the camera within half a second.
const TILES_PER_FRAME: usize = 6;
/// The parties are told once those within this distance (m) are all found.
const SOUGHT_M: f64 = 120.0;
/// How far (m) a duck keeps from a boat's side and from the fly, and how fast it gives way.
const CLEAR_OF_BOAT_M: f64 = 0.9;
const CLEAR_OF_FLY_M: f64 = 0.8;
const GIVES_WAY_PER_S: f64 = 1.6;
/// How far over (radians) one that dabbles tips up.
const TIP_RAD: f32 = 1.25;

pub(super) fn install(app: &mut App) {
    app.add_message::<SoundAt>()
        .init_resource::<Ducks>()
        .add_systems(Startup, setup)
        .add_systems(
            PostUpdate,
            (seek, draw)
                .chain()
                .after(PlantTileSystems)
                .after(RenderOriginSystems)
                .before(TransformSystems::Propagate),
        );
}

/// The parties of the tiles near the camera, in the shown region.
#[derive(Resource, Default)]
pub struct Ducks {
    grid: Option<Weak<RegionGrid>>,
    /// The ponds of each park, by the park's id.
    ponds: HashMap<&'static str, Ponds>,
    /// Those with banks of earth, which stand over the lawn.
    banked: Vec<Pool>,
    tiles: HashMap<IVec2, Option<Party>>,
    /// Whether every tile within [`SOUGHT_M`] of the camera has been looked at.
    sought: bool,
}

impl Ducks {
    /// The parties, once all those near the camera are found.
    pub fn parties(&self) -> impl Iterator<Item = &Party> {
        self.tiles.values().flatten().filter(|_| self.sought)
    }
}

/// Holds every duck where it is at this time (s), for region_tour's pictures.
#[derive(Resource, Clone, Copy)]
pub struct HoldDucks(pub f64);

/// How a park draws its ponds: flat on a plane that touches the Earth at the park's middle, at
/// this height (m).
#[derive(Clone, Copy)]
struct Ponds {
    middle: DVec2,
    level_m: f64,
}

impl Ponds {
    /// The height (m) of the water at `p`. The plane leaves the round Earth toward the park's
    /// ends: Harlem Meer, 1.8 km from Central Park's middle, lies a quarter of a metre higher.
    fn level_m(&self, p: DVec2) -> f64 {
        self.level_m + curvature_drop_m(p.distance(self.middle))
    }
}

/// The ponds that the region's parks draw.
fn park_ponds(grid: &RegionGrid) -> HashMap<&'static str, Ponds> {
    let placed = for_region_in(table::shipped(), &grid.spec);
    let parks = placed.iter().filter(|p| {
        let params = &p.stage.params;
        matches!(params, timefly_core::landmarks::params::Params::Park(_))
    });
    let ponds = |p: &timefly_core::landmarks::Placed| Ponds {
        middle: p.centre,
        level_m: timefly_landmarks::seat(grid, &LodSettings::region(), p).0 + f64::from(WATER_Y),
    };
    parks.map(|p| (p.entry.id.as_str(), ponds(p))).collect()
}

/// How high (m) the bank of earth or stone at `p` is that a park draws round one of its `banked`
/// waters; `None` where there is only the ground.
fn bank_m(ponds: &HashMap<&'static str, Ponds>, banked: &[Pool], p: DVec2) -> Option<f64> {
    banked.iter().find_map(|pool| {
        let (over_lawn_m, _) = pool.ground_and_water(p, 0.0);
        let pond = ponds.get(pool.landmark())?;
        (over_lawn_m != 0.0).then(|| pond.level_m(p) - SURFACE_M + over_lawn_m)
    })
}

/// Looks for the parties of the tiles near the camera not yet looked at, nearest first, and
/// forgets the tiles left behind.
fn seek(
    view: Option<Res<PlantView>>,
    sky: Option<Res<RegionSky>>,
    canals: Option<Res<Canals>>,
    terrain: Option<Res<TerrainScene>>,
    mut ducks: ResMut<Ducks>,
) {
    let scene = view.zip(sky).filter(|(v, s)| Arc::ptr_eq(&v.grid, &s.grid));
    let Some((view, sky)) = scene else {
        if ducks.grid.is_some() {
            *ducks = default();
        }
        return;
    };
    let grid = Arc::downgrade(&view.grid);
    // The canals and ponds of another year hold other water.
    let changed = canals.as_ref().is_some_and(|c| c.is_changed());
    if changed || ducks.grid.as_ref().is_none_or(|g| !g.ptr_eq(&grid)) {
        *ducks = Ducks {
            grid: Some(grid),
            ponds: park_ponds(&view.grid),
            banked: (pools::for_region(&view.grid.spec).into_iter())
                .filter(|pool| pool.has_earth_banks() || pool.has_quay())
                .collect(),
            ..default()
        };
    }
    let eye = view.camera_local_m.xz();
    let ground_m = |p: DVec2| f64::from(blended_height_m(&view.grid, p.x, p.y));
    if view.camera_local_m.y - ground_m(eye) > REACH.keep_m {
        return;
    }
    let spec = view.grid.spec;
    let frame = spec.frame();
    let waters = Waters::new(&view.grid, None, eye).with_canals(canals.as_deref());
    let brisk = |p: DVec2| {
        let terrain = terrain.as_ref();
        terrain.is_some_and(|t| t.brisk.at(&t.grid.inner, p.x, p.y))
    };
    let Ducks {
        ponds,
        banked,
        tiles,
        sought,
        ..
    } = &mut *ducks;
    let spot = |p: DVec2| {
        let (lat, lon) = geo_to_latlon(render_to_geo(frame.local_to_dir(p.x, p.y)));
        Spot {
            age: spec.snapshot,
            continent: continent_of_present(lat, lon),
            lat,
            lon,
            biome: sky.biome,
            elevation: ground_m(p),
        }
    };
    let water = |p: DVec2| wet_at(&waters, canals.as_deref(), ponds, p, &brisk);
    let land = Shores {
        spot: &spot,
        water: &water,
        ground_m: &|p| {
            let ground_m = || f64::from(drawn_ground_m(&view.grid, &view.settings, p.x, p.y, 0));
            bank_m(ponds, banked, p).unwrap_or_else(ground_m)
        },
    };
    let todo = unseen_tiles(tiles, eye, REACH.keep_m, TILE_M);
    let next_m = todo
        .first()
        .map(|t| ((t.as_dvec2() + 0.5) * TILE_M).distance(eye));
    *sought = next_m.is_none_or(|away_m| away_m > SOUGHT_M);
    for tile in todo.into_iter().take(TILES_PER_FRAME) {
        tiles.insert(tile, party(tile, &land));
    }
}

/// One plumage's meshes, afloat and ashore.
struct Plumed {
    looks: [Look; 2],
    necks: [Vec3; 2],
    paddles: [Handle<Mesh>; 2],
    hips: [Vec3; 2],
    size: f32,
    length_m: f32,
}

impl Plumed {
    fn new(plumage: Plumage, meshes: &mut Assets<Mesh>) -> Self {
        let duck = model(plumage);
        Self {
            looks: [duck.afloat, duck.ashore]
                .map(|body| Look::new([body, duck.head.clone()], meshes)),
            necks: duck.necks,
            paddles: duck.paddles.map(|mut mesh| {
                point_at_swatches(&mut mesh);
                meshes.add(mesh)
            }),
            hips: duck.hips,
            size: duck.size,
            length_m: plumage.length_m(),
        }
    }
}

#[derive(Resource)]
struct Looks {
    /// Those met so far.
    of: HashMap<Plumage, Plumed>,
    paint: Handle<StandardMaterial>,
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Looks {
        of: HashMap::new(),
        paint: materials.add(fur_or_feathers(&mut images)),
    });
}

/// A duck's body, its head, or a part of a leg.
#[derive(Component, Clone, Copy)]
struct DuckPart;

/// A duck, by its party's tile and its place in the party.
type DuckId = (IVec2, usize);

struct Swimming {
    drawn: Drawn,
    /// How far (m) it has moved out of a boat's way, or the fly's.
    aside: DVec2,
    /// The shank and the foot of its left leg and its right one, while the fly is near.
    legs: Option<[[Entity; 2]; 2]>,
    /// How many strokes it has made with each.
    strokes: f32,
}

impl Swimming {
    fn despawn(&self, commands: &mut Commands) {
        self.drawn.despawn(commands);
        self.drop_legs(commands);
    }

    fn drop_legs(&self, commands: &mut Commands) {
        for part in self.legs.iter().flatten().flatten() {
            commands.entity(*part).try_despawn();
        }
    }

    /// Its legs' places under `body` as it goes on paddling for `dt` seconds at `speed_mps`.
    fn paddle(
        &mut self,
        plumed: &Plumed,
        body: Transform,
        pose: &Pose,
        speed_mps: f32,
        dt: f32,
    ) -> Vec<(Entity, Transform)> {
        // It kicks to stay tipped up, and hardly stirs asleep.
        let speed = speed_mps.max(0.25 * pose.tip as f32);
        let awake = 1.0 - 0.8 * pose.tucked as f32;
        let (rate, hard) = paddling(plumed.length_m, speed);
        self.strokes = (self.strokes + rate * awake * dt).fract();
        let legs = self.legs.iter().flatten().zip(plumed.hips).zip([0.0, 0.5]);
        legs.flat_map(|((parts, hip), behind)| {
            let stroke = Stroke::at(self.strokes + behind, hard * awake);
            parts
                .iter()
                .copied()
                .zip(stroke.place(body, hip, plumed.size))
        })
        .collect()
    }

    /// Draws its legs, or takes them away, as the fly is `near` or not.
    fn show_legs(
        &mut self,
        near: bool,
        commands: &mut Commands,
        plumed: &Plumed,
        paint: &Handle<StandardMaterial>,
    ) {
        if near && self.legs.is_none() {
            self.legs = Some([(); 2].map(|()| {
                plumed.paddles.each_ref().map(|mesh| {
                    let drawn = drawn_part(mesh.clone(), paint, FEET_FADE_M);
                    commands.spawn((DuckPart, drawn)).id()
                })
            }));
        } else if !near {
            self.drop_legs(commands);
            self.legs = None;
        }
    }
}

/// Where a duck's body and head are, `at` being its waterline or its feet in render space, and
/// whether it has just noticed the fly.
fn stand(
    pose: &Pose,
    (neck, afloat): (Vec3, bool),
    (at, fly): (Vec3, Vec3),
    (clock, dt): (f32, f32),
    response: &mut Response,
) -> ([Transform; 2], bool) {
    let facing = Quat::from_rotation_y(pose.yaw as f32);
    let to_fly = facing.inverse() * (fly - at) - neck;
    let noticed = response.step(Style::Duck, to_fly, dt);
    let calm = 1.0 - response.weight;
    let own = (pose.at.x + pose.at.z) as f32;
    let tip = pose.tip as f32 * calm;
    let mut body = Transform::from_translation(at).with_rotation(facing);
    if afloat {
        // It rocks a little, and paddles to stay tipped up.
        let rock = 0.03 * (1.7 * clock + own).sin();
        let paddles = 0.05 * (9.0 * clock).sin() * tip;
        body.translation.y += 0.004 * (1.3 * clock + own).sin();
        body.rotation *=
            Quat::from_rotation_x(rock + paddles) * Quat::from_rotation_z(-TIP_RAD * tip);
    }
    let looks = Quat::from_rotation_y(0.5 * (0.37 * clock + own).sin().powi(3))
        * Quat::from_rotation_z(0.06 * (0.8 * clock + own).sin());
    // Its neck reaches on down from the body.
    let idle = looks.slerp(Quat::from_rotation_z(-1.2), tip);
    let idle = idle.slerp(tucked(), pose.tucked as f32);
    let turn = response.turn(Style::Duck) * idle.slerp(Quat::IDENTITY, response.weight);
    ([body, head_on(body, neck, turn)], noticed)
}

/// How high (m) a duck floats that swims at `y_m` on `wet`: at the surface over the nymph once it
/// is `under` a park's pond, whose water from below lies on the ground that the park draws it over.
fn floats_at_m(wet: &Wet, y_m: f64, under: Option<WaterHere>) -> f64 {
    under
        .filter(|_| wet.park)
        .map_or(y_m, |water| water.level_m)
}

/// The boats near `eye` in region-local metres: the ends of each hull, and half its beam.
fn hulls(
    boats: &Query<(&OnRound, &Transform), Without<DuckPart>>,
    boating: Option<&Boating>,
    origin: &RenderOrigin,
    eye: DVec2,
) -> Vec<([DVec2; 2], f64)> {
    let Some(boating) = boating else {
        return Vec::new();
    };
    let near = boats.iter().filter_map(|(boat, at)| {
        let hull = &shipped_vessels()[boating.shown().get(boat.shown)?.vessel].hull;
        let middle = origin.to_local(at.translation).xz();
        if middle.distance(eye) > REACH.keep_m {
            return None;
        }
        let along = (at.rotation * Vec3::X).as_dvec3().xz().normalize_or_zero();
        let half = 0.5 * hull.length_m * along;
        Some(([middle - half, middle + half], 0.5 * hull.beam_m))
    });
    near.collect()
}

fn wet_at(
    waters: &Waters<'_>,
    canals: Option<&Canals>,
    ponds: &HashMap<&'static str, Ponds>,
    p: DVec2,
    brisk: &impl Fn(DVec2) -> bool,
) -> Option<Wet> {
    let column = waters.living(p)?;
    let water = waters.kind(p);
    if matches!(water, Water::River { .. }) && brisk(p) {
        return None;
    }
    let pool = canals.and_then(|c| c.channels.pool(p));
    let pond = pool.and_then(|pool| ponds.get(pool.landmark()));
    Some(Wet {
        water,
        level_m: pond.map_or(column.level_m, |pond| pond.level_m(p)),
        depth_m: column.depth_m(),
        park: pond.is_some(),
        quay: pool.is_some_and(Pool::has_quay),
    })
}

fn scale_over_water(poses: &mut [Transform; 2], at: Vec3, camera: Vec3, length_m: f32) {
    let (_, k) = over_water(at, camera, length_m);
    for part in poses {
        part.translation = camera + (part.translation - camera) * k;
        part.scale = Vec3::splat(k);
    }
}

fn sync_swimming(
    commands: &mut Commands,
    ducks: &Ducks,
    looks: &mut Looks,
    meshes: &mut Assets<Mesh>,
    swimming: &mut HashMap<DuckId, Swimming>,
    eye: DVec3,
    t: f64,
) {
    let away = |party: &Party| party.home.distance(eye);
    swimming.retain(|(tile, i), duck| {
        let party = ducks.tiles.get(tile).and_then(Option::as_ref);
        let keep = party.is_some_and(|p| *i < p.members.len() && away(p) <= REACH.keep_m);
        if !keep {
            duck.despawn(commands);
        }
        keep
    });
    for (tile, party) in &ducks.tiles {
        let Some(party) = party.as_ref().filter(|p| away(p) <= REACH.spawn_m) else {
            continue;
        };
        for (i, member) in party.members.iter().enumerate() {
            swimming.entry((*tile, i)).or_insert_with(|| {
                let Looks { of, paint } = &mut *looks;
                let plumage = Plumage::of(party.kind, member.role);
                let plumed = of
                    .entry(plumage)
                    .or_insert_with(|| Plumed::new(plumage, meshes));
                let look = &plumed.looks[usize::from(member.rests.is_some())];
                let sight = Spottable::new(Find::duck(party.kind), plumed.length_m);
                let at = party.pose(i, t).at;
                let drawn = look.spawn(commands, DuckPart, paint, at, FADE_M, sight);
                let place = if member.rests.is_some() {
                    "ashore"
                } else {
                    "afloat"
                };
                let name = Name::new(format!("{:?} {place}", party.kind));
                commands.entity(drawn.parts[0]).insert(name);
                Swimming {
                    drawn,
                    aside: DVec2::ZERO,
                    legs: None,
                    // No two in time.
                    strokes: 7.0 * member.own as f32,
                }
            });
        }
    }
}

impl Swimming {
    fn dodge(
        &mut self,
        pose: &mut Pose,
        wet: &Wet,
        eye: DVec3,
        hulls: &[([DVec2; 2], f64)],
        under: Option<WaterHere>,
        gives: f64,
    ) {
        pose.at.y = floats_at_m(wet, pose.at.y, under);
        let here = pose.at.xz();
        let mut wants: DVec2 = (hulls.iter())
            .map(|(hull, half)| gives_way(here, *hull, half + CLEAR_OF_BOAT_M))
            .sum();
        if (eye.y - pose.at.y).abs() < 1.0 {
            wants += gives_way(here, [eye.xz(); 2], CLEAR_OF_FLY_M);
        }
        self.aside += (wants - self.aside) * gives;
        pose.at += DVec3::new(self.aside.x, 0.0, self.aside.y);
    }
}

type DuckAvoidance<'a> = (&'a [([DVec2; 2], f64)], Option<WaterHere>, f64);

#[expect(clippy::too_many_arguments, reason = "helper for a Bevy system")]
fn update_duck(
    commands: &mut Commands,
    parts: &mut Query<&mut Transform, With<DuckPart>>,
    duck: &mut Swimming,
    party: &Party,
    i: usize,
    looks: &Looks,
    (t, now): (f64, (f32, f32)),
    (eye, camera, origin): (DVec3, Vec3, &RenderOrigin),
    (hulls, under, gives): DuckAvoidance<'_>,
) -> Option<SoundAt> {
    let member = &party.members[i];
    let afloat = member.rests.is_none();
    let mut pose = party.pose(i, t);
    let was_aside = duck.aside;
    if afloat {
        duck.dodge(&mut pose, &party.wet, eye, hulls, under, gives);
    }
    let plumed = &looks.of[&Plumage::of(party.kind, member.role)];
    let neck = plumed.necks[usize::from(!afloat)];
    let at = dropped(origin.to_render(pose.at), camera);
    let (mut poses, noticed) = stand(
        &pose,
        (neck, afloat),
        (at, camera),
        now,
        &mut duck.drawn.response,
    );
    // Other water than a park's is drawn nearer to the eye than it is.
    if afloat && !party.wet.park {
        scale_over_water(&mut poses, at, camera, plumed.length_m);
    }
    for (part, to) in duck.drawn.parts.into_iter().zip(poses) {
        put(commands, parts, part, to);
    }
    let near = afloat && pose.at.distance(eye) < FEET_M;
    duck.show_legs(near, commands, plumed, &looks.paint);
    if near {
        // Over the next moment, so that one that is held still for a picture paddles too.
        const SOON_S: f64 = 0.1;
        let swims = party.pose(i, t + SOON_S).at.distance(party.pose(i, t).at) / SOON_S;
        let dodges = duck.aside.distance(was_aside) / f64::from(now.1).max(1e-3);
        let speed = (swims + dodges) as f32;
        for (part, to) in duck.paddle(plumed, poses[0], &pose, speed, now.1) {
            put(commands, parts, part, to);
        }
    }
    // One quacks for them all.
    (noticed && i == 0).then_some(()).and_then(|()| {
        Some(SoundAt {
            voice: voices::of_duck(party.kind)?,
            at_m: pose.at,
        })
    })
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn draw(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    looks: Option<ResMut<Looks>>,
    ducks: Res<Ducks>,
    origin: Res<RenderOrigin>,
    time: Res<Time<Virtual>>,
    held: Option<Res<HoldDucks>>,
    dive: Option<Res<DiveState>>,
    boating: Option<Res<Boating>>,
    boats: Query<(&OnRound, &Transform), Without<DuckPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut calls: MessageWriter<SoundAt>,
    mut swimming: Local<HashMap<DuckId, Swimming>>,
    mut parts: Query<&mut Transform, With<DuckPart>>,
) {
    let (Some(view), Some(mut looks)) = (view, looks) else {
        for (_, duck) in swimming.drain() {
            duck.despawn(&mut commands);
        }
        return;
    };
    let eye = view.camera_local_m;
    let t = held.map_or(time.elapsed_secs_f64(), |held| held.0);
    sync_swimming(
        &mut commands,
        &ducks,
        &mut looks,
        &mut meshes,
        &mut swimming,
        eye,
        t,
    );
    if swimming.is_empty() {
        return;
    }
    let camera = origin.to_render(eye);
    let now = (time.elapsed_secs_wrapped(), time.delta_secs());
    let under = dive.and_then(|dive| dive.view());
    let hulls = hulls(&boats, boating.as_deref(), &origin, eye.xz());
    let gives = 1.0 - (-GIVES_WAY_PER_S * f64::from(now.1)).exp();
    for ((tile, i), duck) in swimming.iter_mut() {
        let Some(party) = ducks.tiles.get(tile).and_then(Option::as_ref) else {
            continue;
        };
        if let Some(call) = update_duck(
            &mut commands,
            &mut parts,
            duck,
            party,
            *i,
            &looks,
            (t, now),
            (eye, camera, &origin),
            (&hulls, under, gives),
        ) {
            calls.write(call);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AFLOAT: Pose = Pose {
        at: DVec3::ZERO,
        yaw: 0.0,
        tip: 0.0,
        tucked: 0.0,
    };
    const FAR: Vec3 = Vec3::new(400.0, 60.0, 0.0);

    /// The bill's tip after some seconds of `pose`, with the fly at `fly`.
    fn bill(pose: Pose, fly: Vec3) -> (Vec3, u32) {
        let duck = model(Plumage::Plain(timefly_core::fauna::ducks::Duck::Mallard));
        let mut response = Response::default();
        let (mut noticed, mut tip) = (0, Vec3::ZERO);
        for k in 0..60 {
            let now = (0.05 * k as f32, 0.05);
            let about = (duck.necks[0], true);
            let ([_, head], called) = stand(&pose, about, (Vec3::ZERO, fly), now, &mut response);
            noticed += u32::from(called);
            tip = head.transform_point(Vec3::new(0.28, 0.176, 0.0));
        }
        (tip, noticed)
    }

    #[test]
    fn one_that_dabbles_has_its_head_under_the_water() {
        let (up, _) = bill(AFLOAT, FAR);
        assert!(up.y > 0.1 && up.x > 0.2, "{up}");
        let (down, _) = bill(Pose { tip: 1.0, ..AFLOAT }, FAR);
        assert!(down.y < -0.25, "{down}");
        // It comes up when the fly is near.
        let near = Vec3::new(2.0, 0.5, 0.5);
        let (looks, noticed) = bill(Pose { tip: 1.0, ..AFLOAT }, near);
        assert!(looks.y > 0.1 && noticed == 1, "{looks}");
    }

    #[test]
    fn its_feet_go_under_the_water_with_it_and_faster_when_it_hurries() {
        let mut meshes = Assets::<Mesh>::default();
        let plumed = Plumed::new(Plumage::Duckling, &mut meshes);
        let legs = [[1, 2], [3, 4]].map(|leg| leg.map(|k| Entity::from_raw_u32(k).unwrap()));
        let mut duck = Swimming {
            drawn: Drawn {
                parts: legs[0],
                response: Response::default(),
            },
            aside: DVec2::ZERO,
            legs: Some(legs),
            strokes: 0.0,
        };
        let body = Transform::from_xyz(5.0, 2.0, 1.0);
        let mut strokes = |speed: f32| {
            let mut made = 0.0;
            for _ in 0..100 {
                let before = duck.strokes;
                let placed = duck.paddle(&plumed, body, &AFLOAT, speed, 0.01);
                assert_eq!(placed.len(), 4);
                assert!(placed.iter().all(|(_, to)| to.translation.y < 2.0));
                made += (duck.strokes - before).rem_euclid(1.0);
            }
            made
        };
        let (still, hurried) = (strokes(0.0), strokes(0.6));
        assert!(still > 0.5 && hurried > 3.0 * still, "{still} {hurried}");
    }

    #[test]
    fn on_a_bank_of_earth_it_rests_on_top() {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::latlon_to_geo;
        let bangkok = timefly_core::geo::geo_to_render(latlon_to_geo(13.7309, 100.5414));
        let spec = timefly_core::region::grid::RegionSpec::new(bangkok, YearsBp(0.0), 0);
        let banked = pools::for_region(&spec);
        let lake = banked.iter().find(|p| p.has_earth_banks()).unwrap();
        let ponds = Ponds {
            middle: DVec2::ZERO,
            level_m: 2.0,
        };
        let ponds = HashMap::from([(lake.landmark(), ponds)]);
        let mut crowns = 0;
        for (at, onto) in lake.shore(5.0) {
            // But where another shore is as near.
            let out = at + onto;
            if lake.inside_m(out, 8.0).is_some_and(|m| m < -0.95) {
                let bank_m = bank_m(&ponds, &banked, out).unwrap();
                assert!((bank_m - 2.1).abs() < 0.05, "{bank_m}");
                crowns += 1;
            }
        }
        assert!(crowns > 20, "{crowns}");
        assert_eq!(bank_m(&ponds, &banked, DVec2::splat(9_000.0)), None);
    }

    #[test]
    fn on_a_parks_pond_it_floats_at_the_surface_that_the_fly_sees_from_below() {
        let pond = Wet {
            water: Water::Lake,
            level_m: 16.6,
            depth_m: 1.5,
            park: true,
            quay: false,
        };
        let bed = timefly_core::water::Column {
            bed_m: 14.4,
            level_m: 15.9,
        };
        let under = Some(WaterHere::new(bed, Water::Lake, 15.5));
        assert_eq!(floats_at_m(&pond, 16.6, None), 16.6);
        assert_eq!(floats_at_m(&pond, 16.6, under), 15.9);
        let lake = Wet {
            park: false,
            ..pond
        };
        assert_eq!(floats_at_m(&lake, 16.6, under), 16.6);
    }

    #[test]
    fn one_asleep_has_its_bill_in_its_back_until_the_fly_comes() {
        let sleeps = Pose {
            tucked: 1.0,
            ..AFLOAT
        };
        let (asleep, _) = bill(sleeps, FAR);
        assert!(
            asleep.x < 0.05 && (0.03..0.16).contains(&asleep.y),
            "{asleep}"
        );
        let (awake, _) = bill(sleeps, Vec3::new(3.0, 0.8, 0.0));
        assert!(awake.x > 0.2, "{awake}");
    }

    fn sky_for(
        grid: &Arc<RegionGrid>,
        biome: timefly_core::region::biome::BiomeClass,
    ) -> RegionSky {
        RegionSky {
            grid: grid.clone(),
            night: 0.0,
            dome: Entity::PLACEHOLDER,
            material: Handle::default(),
            era: timefly_core::region::biome::VegetationEra::Modern,
            biome,
        }
    }

    #[test]
    fn wet_at_skips_brisk_rivers_and_seek_discovers_and_resets() {
        let view = super::super::bank(10.0, 0.08, true);
        let waters = Waters::new(&view.grid, None, DVec2::new(10.0, 0.0));
        let ponds = HashMap::new();
        // Brisk river -> None; calm river -> Some(Wet).
        let brisk_pt = DVec2::new(10.0, 0.0);
        if matches!(waters.kind(brisk_pt), Water::River { .. }) {
            assert!(wet_at(&waters, None, &ponds, brisk_pt, &|_| true).is_none());
            assert!(wet_at(&waters, None, &ponds, brisk_pt, &|_| false).is_some());
        }

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Ducks>()
            .add_systems(Update, seek);
        app.insert_resource(PlantView {
            camera_local_m: DVec3::new(10.0, 20.0, 0.0),
            ..view.clone()
        });
        app.insert_resource(sky_for(
            &view.grid,
            timefly_core::region::biome::BiomeClass::TemperateBroadleaf,
        ));
        for _ in 0..20 {
            app.update();
            if app.world().resource::<Ducks>().sought {
                break;
            }
        }
        assert!(app.world().resource::<Ducks>().grid.is_some());

        // High altitude returns early without dropping tiles.
        app.insert_resource(PlantView {
            camera_local_m: DVec3::new(10.0, REACH.keep_m + 500.0, 0.0),
            ..view.clone()
        });
        app.update();

        // Removing RegionSky resets Ducks.
        app.world_mut().remove_resource::<RegionSky>();
        app.update();
        assert!(app.world().resource::<Ducks>().grid.is_none());
    }

    #[test]
    fn draw_spawns_poses_paddles_quacks_and_despawns_ducks() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        let spot = Spot {
            age: timefly_core::deep_time::YearsBp(0.0),
            continent: timefly_core::vegetation::continent::Continent::Eurasia,
            lat: 51.5,
            lon: -0.1,
            biome: timefly_core::region::biome::BiomeClass::TemperateBroadleaf,
            elevation: 10.0,
        };
        let wet = Wet {
            water: Water::Lake,
            level_m: 10.0,
            depth_m: 2.0,
            park: true,
            quay: false,
        };
        let land = Shores {
            spot: &|_| spot,
            water: &|_| Some(wet),
            ground_m: &|_| 10.5,
        };
        let found = (-5..=5)
            .flat_map(|z| (-5..=5).map(move |x| IVec2::new(x, z)))
            .find_map(|tile| party(tile, &land).map(|p| (tile, p)))
            .expect("a duck party");
        let (tile, mut party) = found;
        let eye = party.pose(0, 0.0).at;
        let mut ducks = Ducks::default();
        if party.members.len() > 1 {
            party.members[1].rests = Some(timefly_core::fauna::ducks::Rest {
                at: DVec3::new(eye.x + 1.0, 10.6, eye.z),
                yaw: 0.0,
                asleep: false,
            });
        }
        ducks.tiles.insert(tile, Some(party));

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<RenderOrigin>()
            .insert_resource(ducks)
            .add_message::<SoundAt>()
            .add_systems(Startup, setup)
            .add_systems(Update, draw);

        let count_parts =
            |w: &mut World| w.query_filtered::<Entity, With<DuckPart>>().iter(w).count();
        // Missing PlantView -> early return.
        app.update();
        assert_eq!(count_parts(app.world_mut()), 0);

        let view = super::super::bank(10.0, 0.08, true);
        app.insert_resource(PlantView {
            camera_local_m: eye + DVec3::new(1.5, 0.5, 0.0),
            ..view.clone()
        });
        for _ in 0..15 {
            app.update();
        }
        assert!(count_parts(app.world_mut()) > 0);

        // Move past REACH.keep_m -> retain despawns.
        app.insert_resource(PlantView {
            camera_local_m: eye + DVec3::new(REACH.keep_m + 50.0, 0.0, 0.0),
            ..view.clone()
        });
        app.update();
        assert_eq!(count_parts(app.world_mut()), 0);

        // Respawn then remove PlantView -> drain despawns.
        app.insert_resource(PlantView {
            camera_local_m: eye + DVec3::new(1.5, 0.5, 0.0),
            ..view
        });
        app.update();
        assert!(count_parts(app.world_mut()) > 0);
        app.world_mut().remove_resource::<PlantView>();
        app.update();
        assert_eq!(count_parts(app.world_mut()), 0);
    }
}
