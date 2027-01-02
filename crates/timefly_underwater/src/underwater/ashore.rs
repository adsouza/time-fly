//! The animals that walk out of the water and back into it: the turtles that nest on a shore
//! ([`Walker`]) and the crabs of a sandy beach, which this brings in round the camera
//! ([`scuttle`]). They have the bodies that swim under the water ([`super::animals`]), so one
//! that goes in is the same one the nymph meets there. The crocodiles, alligators and
//! water monitors walk with the sea animals ([`crate::wildlife::aquatic`]).

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::{Arc, Weak};
use timefly_core::deep_time::YearsBp;

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::math::{DVec2, DVec3, IVec2, Mat3};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use timefly_core::discoveries::Find;
use timefly_core::fauna::swimmers::Swimmer;
use timefly_core::region::grid::RegionGrid;
use timefly_core::shore_walk::{CRAB, ShoreWalk, WalkPose, drawn_spot, seek, stroll};
use timefly_core::spatial::seed_unit;
use timefly_core::vegetation::place::beach_sand;
use timefly_underwater_models::animal_models::coats;
use timefly_underwater_models::parts::Limb;

use super::animals::{Menagerie, coat_material};
use super::submerged::SubmergedMaterial;
use crate::plants::PlantTiles;
use crate::plants::solids;
use crate::render_origin::{RenderOrigin, RenderOriginSystems};
use crate::scene::obstacles::mobile::Body;
use crate::scene::{PlantTileSystems, PlantView, TERRAIN_LAYER};
use crate::spotting::Spottable;
use crate::wildlife_bridge::Walker;

/// The side (m) of the cells of beach that each have a crab or none, and the share that do.
const CRAB_CELL_M: f64 = 4.0;
const CRAB_SHARE: f64 = 0.4;
/// How far off (m) crabs are brought in, and how high over the beach they are looked for from.
const CRAB_REACH_M: f64 = 28.0;
const CRAB_CEILING_M: f64 = 40.0;
/// Cells looked at in a frame at most.
const CELLS_PER_FRAME: usize = 6;
/// How far a crab strolls that lives too far up the beach to go in (m), and the share that do.
const STROLL_M: f64 = 1.5;
const STROLLERS: f64 = 0.5;
/// There were crabs from this long ago on (years).
const CRABS_FROM: YearsBp = YearsBp(150e6);

pub(super) fn add_systems(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (
            scuttle.after(PlantTileSystems),
            embody,
            walk.after(RenderOriginSystems),
        )
            .chain()
            .before(TransformSystems::Propagate),
    );
}

/// How far off (m) an animal is drawn: it grows to its size over the last of it.
fn seen_m(kind: Swimmer) -> [f32; 2] {
    match kind {
        Swimmer::Crab => [22.0, 27.0],
        Swimmer::PondTurtle => [60.0, 70.0],
        _ => [150.0, 170.0],
    }
}

/// How high (m) its middle is over its feet as it stands, for its length.
fn stands(kind: Swimmer) -> f32 {
    kind.long_m()
        * match kind {
            Swimmer::Crab => 0.155,
            Swimmer::PondTurtle => 0.11,
            _ => 0.065,
        }
}

/// How far (radians) its legs swing either way, and how far on (m) one step to and fro takes it.
fn stride(kind: Swimmer) -> (f32, f64) {
    match kind {
        Swimmer::Crab => (0.0, 0.11),
        Swimmer::PondTurtle => (0.55, 0.10),
        _ => (0.5, 0.46),
    }
}

/// A limb of a walker.
#[derive(Component)]
pub(super) struct Leg(Limb);

/// The cells of beach looked at so far, with the crab each has.
#[derive(Default)]
pub(super) struct Beach {
    grid: Weak<RegionGrid>,
    cells: HashMap<IVec2, Option<Entity>>,
}

fn cell_seed(c: IVec2) -> u32 {
    timefly_wildlife::herds::mix(
        (c.x as u32).wrapping_mul(0x9e37_79b9) ^ (c.y as u32).wrapping_mul(0x85eb_ca6b),
    )
}

/// The crab of the cell `c`, if it has one: by the water it goes in and out of it, and higher up
/// the sand some stroll.
fn crab_in(
    view: &PlantView,
    c: IVec2,
    solids: impl Fn(DVec2) -> Vec<(DVec2, f64)>,
) -> Option<Walker> {
    let seed = cell_seed(c);
    let unit = |stream| seed_unit(seed, stream);
    let at = (c.as_dvec2() + DVec2::new(unit(0), unit(1))) * CRAB_CELL_M;
    if unit(2) > CRAB_SHARE || !beach_sand(&view.grid, at.x, at.y) {
        return None;
    }
    let rocks = solids(at);
    let spot = |p: DVec2| {
        let clear = rocks.iter().all(|(s, r)| p.distance(*s) > r + 0.12);
        clear.then(|| drawn_spot(&view.grid, &view.settings, p))
    };
    // A crab out in the water comes from the beach's own.
    if spot(at)?.level_m.is_some() {
        return None;
    }
    let walk = seek(at, &CRAB, spot).or_else(|| {
        let way = DVec2::from_angle(std::f64::consts::TAU * unit(3));
        let strolls = unit(4) < STROLLERS;
        strolls.then(|| stroll(at, way, STROLL_M, &CRAB, spot))?
    })?;
    Some(Walker {
        kind: Swimmer::Crab,
        walk,
        seed,
        scale: 0.65 + 0.55 * unit(5) as f32,
    })
}

/// Brings in the crabs of the beach round the camera, and lets go of those left behind.
pub(super) fn scuttle(
    mut commands: Commands,
    view: Option<Res<PlantView>>,
    tiles: Option<Res<PlantTiles>>,
    mut beach: Local<Beach>,
) {
    let near = view.as_deref().filter(|v| {
        v.camera_local_m.y.abs() < CRAB_CEILING_M && v.grid.spec.snapshot <= CRABS_FROM
    });
    let same = near.is_some_and(|v| beach.grid.ptr_eq(&Arc::downgrade(&v.grid)));
    let here = near.map(|v| v.camera_local_m.xz());
    let away = |c: &IVec2, eye: DVec2| ((c.as_dvec2() + 0.5) * CRAB_CELL_M).distance(eye);
    beach.cells.retain(|c, crab| {
        let kept = same && here.is_some_and(|eye| away(c, eye) < CRAB_REACH_M + 2.0 * CRAB_CELL_M);
        if !kept && let Some(crab) = crab {
            commands.entity(*crab).despawn();
        }
        kept
    });
    let Some((view, eye)) = near.zip(here) else {
        beach.grid = Weak::new();
        return;
    };
    beach.grid = Arc::downgrade(&view.grid);
    let reach = (CRAB_REACH_M / CRAB_CELL_M).ceil() as i32;
    let middle = (eye / CRAB_CELL_M).floor().as_ivec2();
    let mut due: Vec<IVec2> = (-reach..=reach)
        .flat_map(|z| (-reach..=reach).map(move |x| middle + IVec2::new(x, z)))
        .filter(|c| away(c, eye) < CRAB_REACH_M && !beach.cells.contains_key(c))
        .collect();
    due.sort_unstable_by(|a, b| away(a, eye).total_cmp(&away(b, eye)));
    let rocks = |at| {
        let tiles = tiles.as_deref();
        tiles.map_or_else(Vec::new, |t| solids(t, at, CRAB.reach_m))
    };
    for c in due.into_iter().take(CELLS_PER_FRAME) {
        let crab = crab_in(view, c, rocks).map(|crab| commands.spawn(crab).id());
        beach.cells.insert(c, crab);
    }
}

/// Gives the animals that have just come in their bodies.
pub(super) fn embody(
    mut commands: Commands,
    walkers: Query<(Entity, &Walker), Added<Walker>>,
    mut menagerie: Local<Menagerie>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SubmergedMaterial>>,
) {
    for (entity, walker) in &walkers {
        let kind = walker.kind;
        let coat = walker.seed as usize % coats(kind);
        let (body, limbs) = menagerie.parts(kind, coat, &mut meshes).clone();
        let material = menagerie
            .materials
            .entry(kind)
            .or_insert_with(|| materials.add(coat_material(kind)))
            .clone();
        let drawn = |mesh: &Handle<Mesh>| {
            (
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                RenderLayers::layer(TERRAIN_LAYER),
                NotShadowCaster,
            )
        };
        let long = kind.long_m() * walker.scale;
        let mut animal = commands.entity(entity);
        animal.insert((
            Name::new(format!("{kind:?} ashore")),
            Spottable::new(Find::swimmer(kind), long),
            drawn(&body),
            Transform::from_scale(Vec3::ZERO),
            Visibility::Hidden,
        ));
        if kind != Swimmer::Crab {
            let half = Vec3::new(0.42, 0.12, 0.34) * kind.long_m();
            animal.insert(Body::boxes([half]));
        }
        for (mesh, limb) in &limbs {
            commands.spawn((Leg(*limb), drawn(mesh), limb.at(0.0), ChildOf(entity)));
        }
    }
}

/// How an animal that faces `heading` stands on ground square to `up`.
fn stance(heading: DVec2, up: DVec3) -> Quat {
    let ahead = DVec3::new(heading.x, 0.0, heading.y);
    let x = (ahead - up * ahead.dot(up)).normalize();
    Quat::from_mat3(&Mat3::from_cols(
        x.as_vec3(),
        up.as_vec3(),
        x.cross(up).as_vec3(),
    ))
}

/// How `limb` of a `kind` is turned at the pose `w`, `t` seconds on: it walks on the ground, and
/// beats as it does under the water where the animal floats.
fn step(kind: Swimmer, limb: &Limb, w: &WalkPose, t: f64) -> Transform {
    let (swing, step_m) = stride(kind);
    let walked = std::f64::consts::TAU * (w.walked_m / step_m).rem_euclid(1.0);
    let moving = w.moving as f32;
    if kind == Swimmer::Crab {
        let gait = Limb {
            reach: limb.reach * (0.08 + 0.92 * moving) * 1.5,
            ..*limb
        };
        return gait.at(walked);
    }
    let side = limb.joint.z.signum();
    // A sea turtle heaves itself on with both its flippers at once; the feet of one that walks
    // go by turns.
    let lag = if kind == Swimmer::SeaTurtle && limb.joint.x > 0.0 {
        0.0
    } else {
        limb.lag
    };
    let (sin, cos) = (walked as f32 - lag).sin_cos();
    // The tips are on the ground as they go back, and lifted as they come forward.
    let down = 0.14 - 0.34 * moving * cos.max(0.0);
    let on_land =
        Quat::from_rotation_x(side * down) * Quat::from_rotation_y(side * swing * moving * sin);
    let swims = limb.at(t * f64::from(TAU) / 2.4);
    swims.with_rotation(on_land.slerp(swims.rotation, w.afloat as f32))
}

/// How big an animal `away_m` off is drawn, over its size.
fn shown(kind: Swimmer, away_m: f32) -> f32 {
    let [full, none] = seen_m(kind);
    ((none - away_m) / (none - full)).clamp(0.0, 1.0)
}

/// When (s) an animal is on its round at `t`, each at its own time.
fn hour(walk: &ShoreWalk, seed: u32, t: f64) -> f64 {
    t + walk.round_s() * seed_unit(seed, 6)
}

/// Walks every animal on.
pub(super) fn walk(
    time: Res<Time<Virtual>>,
    view: Option<Res<PlantView>>,
    origin: Option<Res<RenderOrigin>>,
    mut walkers: Query<(&Walker, &mut Transform, &mut Visibility, &Children), Without<Leg>>,
    mut legs: Query<(&Leg, &mut Transform)>,
) {
    let origin = origin.as_deref().copied().unwrap_or_default();
    let t = time.elapsed_secs_f64();
    for (walker, mut transform, mut visibility, limbs) in &mut walkers {
        let w = walker.walk.pose(hour(&walker.walk, walker.seed, t));
        let at = DVec3::new(w.at.x, w.feet_m, w.at.y);
        let away_m = view
            .as_deref()
            .map_or(f64::INFINITY, |v| v.camera_local_m.distance(at));
        let size = shown(walker.kind, away_m as f32);
        visibility.set_if_neq(if size > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if size == 0.0 {
            continue;
        }
        let scale = size * walker.scale;
        let up = w.up.as_vec3() * stands(walker.kind) * scale;
        *transform = Transform::from_translation(origin.to_render(at) + up)
            .with_rotation(stance(w.heading, w.up))
            .with_scale(Vec3::splat(scale));
        for limb in limbs {
            if let Ok((leg, mut turned)) = legs.get_mut(*limb) {
                *turned = step(walker.kind, &leg.0, &w, t);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetPlugin;
    use timefly_core::region::grid::{ECOLOGY_CONTINENT, SURFACE_SHORE, encode_continent_shore};
    use timefly_core::region::shore::ShoreLevels;
    use timefly_wildlife::test_support::bank;

    /// A sandy beach that falls to a sea whose edge is along x = 0, seen from over `x`.
    fn beach(x: f64) -> PlantView {
        let mut bank = bank(0.0, 0.08, false);
        let grid = Arc::get_mut(&mut bank.grid).unwrap();
        for field in [&mut grid.inner, &mut grid.apron] {
            for s in field.surface_mut() {
                s[3] = SURFACE_SHORE;
            }
            for e in field.ecology_mut() {
                e[ECOLOGY_CONTINENT] = encode_continent_shore(0, ShoreLevels::default());
            }
        }
        PlantView {
            grid: bank.grid,
            settings: bank.settings,
            camera_local_m: DVec3::new(x, 4.0, 0.0),
            heading: DVec2::X,
        }
    }

    fn app(view: PlantView) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<SubmergedMaterial>()
            .insert_resource(view);
        add_systems(&mut app);
        app
    }

    fn crabs(app: &mut App) -> Vec<(Walker, Transform)> {
        let world = app.world_mut();
        let mut crabs = world.query::<(&Walker, &Transform)>();
        crabs.iter(world).map(|(w, t)| (w.clone(), *t)).collect()
    }

    #[test]
    fn crabs_live_on_the_beach_round_the_fly_and_go_in_and_out() {
        let mut app = app(beach(-6.0));
        for _ in 0..60 {
            app.update();
        }
        let here = crabs(&mut app);
        assert!((8..=80).contains(&here.len()), "{}", here.len());
        let wades = |w: &Walker| {
            let end = w.walk.ashore().xz() + w.walk.out() * w.walk.long_m();
            w.walk.ashore().x < 0.0 && end.x > 0.0
        };
        assert!(here.iter().filter(|(w, _)| wades(w)).count() >= 3);
        for (w, t) in &here {
            // On the sand, whether it is dry or under water.
            let ground = -0.08 * f64::from(t.translation.x);
            let over = f64::from(t.translation.y) - ground;
            let near = t.translation.distance(Vec3::new(-6.0, 4.0, 0.0)) < 20.0;
            assert!(!near || (0.0..0.05).contains(&over), "{w:?} {over}");
        }
        // Each has its legs.
        let world = app.world_mut();
        let legs = world.query::<&Leg>().iter(world).count();
        assert_eq!(legs % here.len(), 0);
        assert!(legs >= 8 * here.len());
        // They are gone with the beach, and never seen from high up.
        app.world_mut().resource_mut::<PlantView>().camera_local_m.y = 200.0;
        app.update();
        assert!(crabs(&mut app).is_empty());
        let world = app.world_mut();
        assert_eq!(world.query::<&Leg>().iter(world).count(), 0);
    }

    #[test]
    fn a_walker_stands_square_to_the_slope_it_faces_along() {
        let up = DVec3::new(-0.3, 1.0, 0.1).normalize();
        for k in 0..8 {
            let heading = DVec2::from_angle(f64::from(k) * 0.8);
            let turn = stance(heading, up);
            assert!((turn * Vec3::Y).distance(up.as_vec3()) < 1e-5);
            let ahead = (turn * Vec3::X).as_dvec3();
            assert!(ahead.xz().normalize().dot(heading) > 0.95);
        }
    }

    #[test]
    fn legs_step_on_the_ground_rest_with_the_animal_and_beat_afloat() {
        let mut meshes = Assets::<Mesh>::default();
        let mut menagerie = Menagerie::default();
        let pose = |walked_m, moving, afloat| WalkPose {
            at: DVec2::ZERO,
            feet_m: 0.0,
            heading: DVec2::X,
            up: DVec3::Y,
            afloat,
            walked_m,
            moving,
        };
        for kind in [Swimmer::Crab, Swimmer::PondTurtle, Swimmer::SeaTurtle] {
            let (_, limbs) = menagerie.parts(kind, 0, &mut meshes).clone();
            assert!(limbs.len() >= 4);
            let stride_m = stride(kind).1;
            for (_, limb) in &limbs {
                let turned =
                    |walked, moving, wet, t| step(kind, limb, &pose(walked, moving, wet), t);
                let at_rest = turned(0.0, 0.0, 0.0, 0.0).rotation;
                assert_eq!(at_rest, turned(0.0, 0.0, 0.0, 9.0).rotation);
                let swing = (0..8)
                    .map(|k| turned(stride_m * f64::from(k) / 8.0, 1.0, 0.0, 0.0).rotation)
                    .map(|r| r.angle_between(at_rest))
                    .fold(0.0, f32::max);
                assert!(swing > 0.2, "{kind:?} {swing}");
                // A crab's legs carry it under water too.
                let beats = (0..8)
                    .map(|k| turned(0.0, 0.0, 1.0, 0.3 * f64::from(k)).rotation)
                    .map(|r| r.angle_between(at_rest))
                    .fold(0.0, f32::max);
                assert_eq!(beats > 0.1, kind != Swimmer::Crab, "{kind:?} {beats}");
            }
        }
    }

    #[test]
    fn walkers_shrink_away_with_distance() {
        for kind in [Swimmer::Crab, Swimmer::PondTurtle, Swimmer::SeaTurtle] {
            let [full, none] = seen_m(kind);
            assert_eq!((shown(kind, full), shown(kind, none)), (1.0, 0.0));
            assert_eq!(shown(kind, f32::INFINITY), 0.0);
        }
        // Crabs are brought in before they show.
        assert!(CRAB_REACH_M > f64::from(seen_m(Swimmer::Crab)[1]));
    }
}
