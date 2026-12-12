//! Landmarks in region worlds (M6, landmark plan Task 6): the stages that
//! [`timefly_core::landmarks`] resolves for the region drawn from [`models`], in three tiers by
//! distance, seated on the drawn ground, with colliders for the fly.
//!
//! - **Gather:** the terrain scene's grid and the fly's position.
//! - **Decide:** [`timefly_core::landmarks::for_region`] (which landmarks, in what stage, where)
//!   and [`models::lod_at`] (which tier).
//! - **Apply:** one entity per drawn landmark, anchored at its footprint's centre
//!   ([`ScatterAnchor`]) and lowered by the Earth's curvature as seen from the fly, as airfields
//!   are, with a child per colour of its model ([`Model::meshes`]); the children are swapped as
//!   the tier changes. Each colour's material carries the shade floor
//!   ([`crate::ships::shade_floor_emissive`]), so faces turned from the sun are not black.
//!
//! A landmark on a pad is seated on the lowest drawn ground under its footprint's centre,
//! corners and edge midpoints, sunk [`EMBED_M`], so no corner floats; the analytic pad (plan
//! Task 3) flattens its ground. A landmark on fixed ground (a bridge) stands at its table height,
//! and its model is told the drawn ground's height at the two ends of its footprint
//! (`approach_end_m`), so its approaches run down to the streets.

pub mod abbey;
pub mod ancient_monuments;
pub mod arches;
pub mod baroque;
pub mod bascules;
pub mod basilica;
pub mod blocks;
pub mod bridges;
pub mod buddha;
pub mod cantilevers;
pub mod carvings;
pub mod castles;
pub mod causeways;
mod city_towers;
pub mod colosseum;
pub mod dams;
pub mod domes;
pub mod doric;
mod earthworks;
pub mod enclosures;
pub mod engineering;
pub mod gaudi;
pub mod gorges;
pub mod imperial;
pub mod inca;
pub mod khmer;
pub mod kofun;
pub mod landscapes;
pub mod lattice;
pub mod locks;
mod london_eye;
pub mod mesoamerica;
mod milecastle;
pub mod moai;
pub mod models;
mod modern_sites;
pub mod modern_spans;
mod monuments;
pub mod mughal;
pub mod nubian;
pub mod pagan;
pub mod park;
pub mod parts;
pub mod precincts;
pub mod redeemer;
pub mod river_temples;
pub mod shells;
pub mod sinhala;
pub mod stadium;
pub mod statues;
pub mod stones;
pub mod temples;
pub mod tibetan;
pub mod towers;
pub mod wall_scene;
pub mod walls;

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use bevy::camera::visibility::RenderLayers;
use bevy::math::DVec3;
use bevy::prelude::*;
use serde_json::{Map, Value};
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::landmarks::{self, GroundKind, Placed};
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{LodSettings, curvature_drop_m, drawn_ground_m};
use timefly_core::works::MAX_GRADED_STEP_M;

use crate::application::flight::FlyState;
use crate::scatter::ScatterAnchor;
use crate::terrain::{TERRAIN_LAYER, TerrainScene, TerrainSceneSystems};
use models::{Lod, Model};

/// How far (m) a landmark sinks below the lowest drawn ground under it.
pub const EMBED_M: f64 = 0.3;
/// Colliders are handed to the fly within this distance (m) of a footprint.
pub const COLLIDER_RANGE_M: f64 = 400.0;

/// The landmarks' boxes near the fly, merged into its obstacles each frame.
#[derive(Resource, Default)]
pub struct LandmarkObstacles(pub Vec<Obstacle>);

/// Draws the region's landmarks.
pub struct LandmarksPlugin;

impl Plugin for LandmarksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LandmarkObstacles>()
            .init_asset::<wall_scene::WallAsset>()
            .init_asset_loader::<wall_scene::WallLoader>()
            .add_systems(Startup, wall_scene::load_wall)
            .add_systems(
                Update,
                (sync, london_eye::animate, wall_scene::sync)
                    .chain()
                    .after(TerrainSceneSystems),
            );
    }
}

/// One landmark of the region: where it stands and what is drawn of it.
struct Shown {
    placed: Placed,
    /// The footprint's longest side (m).
    size_m: f64,
    /// The base height (m), seated on the drawn ground.
    base_m: f64,
    /// The params the shell adds to the stage's for a landmark on fixed ground: the drawn
    /// ground's height above the base at its footprint's two ends, and the ground grid where
    /// the stage asks for one ([`injected`]).
    extra: Map<String, Value>,
    drawn: Option<(Lod, Entity)>,
    /// The colliders of its full model, in model space.
    colliders: Arc<Vec<models::Collider>>,
}

/// A model's meshes, one per colour (sRGB).
type ColourMeshes = Vec<([u8; 3], Handle<Mesh>)>;

#[derive(Default)]
struct Scene {
    grid: Weak<RegionGrid>,
    shown: Vec<Shown>,
    meshes: HashMap<(usize, Lod), ColourMeshes>,
    materials: HashMap<[u8; 3], Handle<StandardMaterial>>,
    eye_parts: HashMap<Lod, Vec<(london_eye::Motion, ColourMeshes)>>,
}

/// The lowest drawn ground (m) under `p`'s footprint, less [`EMBED_M`]: its centre, corners
/// and edge midpoints; on a pad graded into the grid, a 5 × 5 lattice over the footprint set in
/// a texel from its edges. The grid's texels (hundreds of metres) blend the flattened pad into
/// its shoulder within a texel of the edge, so the edge's ground drew up to about 1.2 m under the
/// pad's flat middle and the landmark seated there buried every level surface laid on it
/// (Sigiriya's moats and pools, 2026-12-10 probe).
pub fn seat_m(grid: &RegionGrid, settings: &LodSettings, p: &Placed) -> f64 {
    let (a, w) = (p.half.x, p.half.y);
    let step = grid.inner.size_m / f64::from(grid.inner.res() - 1);
    let pad = timefly_core::works::Pad::of(p);
    let graded = step <= MAX_GRADED_STEP_M && pad.is_some_and(|pad| pad.grid_graded(step));
    // An analytic pad at a surveyed height is flat at that height over its footprint, but a
    // terrace below it laid later (Versailles' gardens stepping down from the palace) blends
    // its shoulder into this one's edge: the lowest edge would sink the landmark by the step.
    // It seats at its height wherever the pad stands at its centre (a pad on the water is left
    // out of the ground, and seats as any other).
    if let Some(h) = pad.and_then(|pad| pad.height_m).filter(|_| !graded) {
        let c = p.point(0.0, 0.0);
        let centre = f64::from(drawn_ground_m(grid, settings, c.x, c.y, 0));
        if (centre - h).abs() < SURVEYED_SEAT_M {
            return h - EMBED_M;
        }
    }
    let points: Vec<(f64, f64)> = if graded {
        let (ia, iw) = ((a - step).max(0.0), (w - step).max(0.0));
        (0..5)
            .flat_map(|i| (0..5).map(move |j| (i, j)))
            .map(|(i, j)| {
                (
                    ia * (f64::from(i) / 2.0 - 1.0),
                    iw * (f64::from(j) / 2.0 - 1.0),
                )
            })
            .collect()
    } else {
        vec![
            (0.0, 0.0),
            (a, w),
            (a, -w),
            (-a, w),
            (-a, -w),
            (a, 0.0),
            (-a, 0.0),
            (0.0, w),
            (0.0, -w),
        ]
    };
    points
        .into_iter()
        .map(|(u, v)| {
            let q = p.point(u, v);
            f64::from(drawn_ground_m(grid, settings, q.x, q.y, 0))
        })
        .fold(f64::INFINITY, f64::min)
        - EMBED_M
}

/// How near (m) the drawn ground at an analytic pad's centre must lie to its surveyed height for
/// the pad to seat at that height ([`seat_m`]).
const SURVEYED_SEAT_M: f64 = 0.25;

/// How far in from each end of a fixed landmark's footprint (m) the street is sampled.
const END_INSET_M: f64 = 2.0;
/// The lowest a fixed landmark's street ends may stand above its base (m), should an end fall
/// on water.
const END_FLOOR_M: f64 = 0.5;

/// Where `p` stands: its base height (m) and, on fixed ground, the drawn ground's height above
/// that base at its footprint's two ends.
pub fn seat(grid: &RegionGrid, settings: &LodSettings, p: &Placed) -> (f64, Option<[f32; 2]>) {
    match p.entry.ground.kind {
        GroundKind::Pad => (seat_m(grid, settings, p), None),
        GroundKind::Fixed => {
            let base = p.entry.ground.height_m.unwrap_or(0.0);
            let end = |along: f64| {
                let q = p.point(along, 0.0);
                let ground = f64::from(drawn_ground_m(grid, settings, q.x, q.y, 0));
                ((ground - base - EMBED_M).max(END_FLOOR_M)) as f32
            };
            let reach = p.half.x - END_INSET_M;
            (base, Some([end(-reach), end(reach)]))
        }
    }
}

/// The turn about `+y` that takes model `+x` onto the footprint's axis.
pub fn yaw_of(p: &Placed) -> f32 {
    -(p.axis.y.atan2(p.axis.x)) as f32
}

/// Model-space colliders as region boxes for a landmark seated at `base_m`.
pub fn obstacles(p: &Placed, base_m: f64, colliders: &[models::Collider]) -> Vec<Obstacle> {
    let yaw = yaw_of(p);
    colliders
        .iter()
        .map(|c| {
            let at = p.point(f64::from(c.centre.x), f64::from(c.centre.z));
            Obstacle::OrientedBox {
                centre_m: DVec3::new(at.x, base_m + f64::from(c.centre.y), at.y),
                half_m: c.half,
                yaw,
            }
        })
        .collect()
}

/// The material of one colour (sRGB) of a landmark, with the shade floor.
pub fn material([r, g, b]: [u8; 3]) -> StandardMaterial {
    let colour = Color::srgb_u8(r, g, b);
    StandardMaterial {
        base_color: colour,
        emissive: crate::ships::shade_floor_emissive(colour),
        perceptual_roughness: 0.92,
        reflectance: 0.2,
        ..default()
    }
}

fn model_of(p: &Placed, lod: Lod, extra: &Map<String, Value>) -> Option<Model> {
    // Moving meshes are installed separately so the supports stay attached to the bank.
    if p.stage.model == london_eye::MODEL {
        return Some(london_eye::frame(lod));
    }
    if extra.is_empty() {
        return models::build(&p.stage.model, &p.stage.params, lod);
    }
    let mut params = p.stage.params.clone();
    params.extend(extra.iter().map(|(k, v)| (k.clone(), v.clone())));
    models::build(&p.stage.model, &params, lod)
}

/// The finest lattice (m) a stage's `ground_step_m` may ask for.
const MIN_GROUND_STEP_M: f64 = 10.0;

/// The params the shell adds for a landmark on fixed ground seated at `base_m`: its street ends
/// (`approach_end_m`, [`seat`]) and, where the stage gives a `ground_step_m`, the drawn ground
/// over its whole footprint as `ground_grid_m`: `{origin_m, step_m, cols, rows, heights_m}`,
/// the heights above the base (less [`EMBED_M`]) on a lattice from the footprint's `(-x, -z)`
/// corner (`origin_m`, model space), row by row along `z`. A field of monuments (Bagan's
/// temples) seats each on its own ground.
pub fn injected(
    grid: &RegionGrid,
    settings: &LodSettings,
    p: &Placed,
    base_m: f64,
    ends: Option<[f32; 2]>,
) -> Map<String, Value> {
    let mut out = Map::new();
    let Some([a, b]) = ends else {
        return out;
    };
    out.insert("approach_end_m".into(), serde_json::json!([a, b]));
    let Some(step) = p
        .stage
        .params
        .get("ground_step_m")
        .and_then(Value::as_f64)
        .map(|s| s.max(MIN_GROUND_STEP_M))
    else {
        return out;
    };
    let (cols, rows) = (
        (2.0 * p.half.x / step).ceil() as usize + 1,
        (2.0 * p.half.y / step).ceil() as usize + 1,
    );
    let mut heights = Vec::with_capacity(cols * rows);
    for j in 0..rows {
        for i in 0..cols {
            let q = p.point(-p.half.x + i as f64 * step, -p.half.y + j as f64 * step);
            let ground = f64::from(drawn_ground_m(grid, settings, q.x, q.y, 0));
            heights.push(((ground - base_m - EMBED_M) * 100.0).round() / 100.0);
        }
    }
    out.insert(
        "ground_grid_m".into(),
        serde_json::json!({
            "origin_m": [-p.half.x, -p.half.y],
            "step_m": step,
            "cols": cols,
            "rows": rows,
            "heights_m": heights,
        }),
    );
    out
}

#[allow(clippy::too_many_arguments)]
fn spawn_meshes(
    commands: &mut Commands,
    parent: Entity,
    parts: &ColourMeshes,
    colours: &mut HashMap<[u8; 3], Handle<StandardMaterial>>,
    materials: &mut Assets<StandardMaterial>,
) {
    for (colour, mesh) in parts {
        let look = colours
            .entry(*colour)
            .or_insert_with(|| materials.add(material(*colour)));
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(look.clone()),
            RenderLayers::layer(TERRAIN_LAYER),
            ChildOf(parent),
        ));
    }
}

fn sync(
    mut commands: Commands,
    scene: Option<Res<TerrainScene>>,
    fly: Option<Res<FlyState>>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut state: Local<Scene>,
    mut obstacles_out: ResMut<LandmarkObstacles>,
    time: Res<Time<Virtual>>,
) {
    let s = &mut *state;
    let current = scene.as_ref().map(|v| Arc::downgrade(&v.grid));
    if current.as_ref().is_none_or(|g| !s.grid.ptr_eq(g)) {
        for e in s.shown.drain(..).filter_map(|x| x.drawn.map(|d| d.1)) {
            commands.entity(e).despawn();
        }
        s.meshes.clear();
        s.grid = Weak::new();
        if let Some(v) = scene.as_ref() {
            s.grid = Arc::downgrade(&v.grid);
            for placed in landmarks::for_region(&v.grid.spec) {
                let (base_m, ends) = seat(&v.grid, &v.settings, &placed);
                let extra = injected(&v.grid, &v.settings, &placed, base_m, ends);
                let Some(full) = model_of(&placed, Lod::Full, &extra) else {
                    warn!(id = %placed.entry.id, model = %placed.stage.model, "no generator for this landmark's model");
                    continue;
                };
                s.shown.push(Shown {
                    size_m: 2.0 * placed.half.max_element(),
                    base_m,
                    extra,
                    colliders: Arc::new(full.colliders),
                    placed,
                    drawn: None,
                });
            }
        }
    }
    if !obstacles_out.0.is_empty() {
        obstacles_out.0.clear();
    }
    let Some(fly) = fly else { return };
    let eye = fly.pos_m.xz();
    for (i, shown) in s.shown.iter_mut().enumerate() {
        let p = &shown.placed;
        let d = (p.centre - eye).length() - p.half.length();
        let want = models::lod_at(d.max(0.0), shown.size_m);
        if shown.drawn.map(|x| x.0) != want {
            if let Some((_, e)) = shown.drawn.take() {
                commands.entity(e).despawn();
            }
            if let Some(lod) = want {
                let parts = s.meshes.entry((i, lod)).or_insert_with(|| {
                    model_of(p, lod, &shown.extra)
                        .map(|m| m.meshes())
                        .unwrap_or_default()
                        .into_iter()
                        .map(|(c, m)| (c, meshes.add(m)))
                        .collect()
                });
                let e = commands
                    .spawn((
                        Transform::default(),
                        Visibility::default(),
                        ScatterAnchor::default(),
                        Name::new(format!("landmark {}", p.entry.id)),
                    ))
                    .id();
                if lod == Lod::Full
                    && let Some(surface) =
                        landscapes::PaddySurface::at_site(p, &shown.extra, shown.base_m)
                {
                    commands.entity(e).insert(surface);
                }
                spawn_meshes(&mut commands, e, parts, &mut s.materials, &mut materials);
                if p.stage.model == london_eye::MODEL {
                    let moving = s
                        .eye_parts
                        .entry(lod)
                        .or_insert_with(|| london_eye::moving_parts(lod, &mut meshes));
                    for (motion, parts) in moving.iter() {
                        let piece = commands
                            .spawn((
                                *motion,
                                Transform::default(),
                                Visibility::default(),
                                ChildOf(e),
                            ))
                            .id();
                        spawn_meshes(
                            &mut commands,
                            piece,
                            parts,
                            &mut s.materials,
                            &mut materials,
                        );
                    }
                }
                shown.drawn = Some((lod, e));
            }
        }
        if let Some((_, e)) = shown.drawn {
            // Lowered and tilted by the curvature as the fly sees it, as airfields are.
            let r = timefly_core::region::frame::EARTH_RADIUS_M;
            let off = p.centre - eye;
            let dist = off.length();
            let tilt = off / r;
            commands.entity(e).insert((
                ScatterAnchor {
                    local_m: DVec3::new(
                        p.centre.x,
                        shown.base_m - curvature_drop_m(dist),
                        p.centre.y,
                    ),
                },
                Transform::from_rotation(
                    Quat::from_rotation_z(-tilt.x as f32)
                        * Quat::from_rotation_x(tilt.y as f32)
                        * Quat::from_rotation_y(yaw_of(p)),
                ),
            ));
        }
        if d < COLLIDER_RANGE_M {
            obstacles_out
                .0
                .extend(obstacles(p, shown.base_m, &shown.colliders));
            if p.stage.model == london_eye::MODEL {
                let pods = london_eye::pod_colliders(london_eye::phase(time.elapsed_secs_f64()));
                obstacles_out.0.extend(obstacles(p, shown.base_m, &pods));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::flight::obstacles::Obstacle;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::grid::RegionSpec;

    fn giza(year: i32) -> Vec<Placed> {
        landmarks::for_region(&RegionSpec::new(
            geo_to_render(latlon_to_geo(29.98, 31.13)),
            YearsBp::of_year(year),
            7,
        ))
    }

    #[test]
    fn yaw_turns_model_x_onto_the_axis() {
        for p in giza(2026) {
            let q = Quat::from_rotation_y(yaw_of(&p)) * Vec3::X;
            assert!((f64::from(q.x) - p.axis.x).abs() < 1e-5, "{}", p.entry.id);
            assert!((f64::from(q.z) - p.axis.y).abs() < 1e-5, "{}", p.entry.id);
            let across = Quat::from_rotation_y(yaw_of(&p)) * Vec3::Z;
            let perp = p.axis.perp();
            assert!((f64::from(across.x) - perp.x).abs() < 1e-5);
            assert!((f64::from(across.z) - perp.y).abs() < 1e-5);
        }
    }

    #[test]
    fn colliders_cover_the_pyramid_and_stand_on_its_base() {
        let khufu = giza(2026)
            .into_iter()
            .find(|p| p.entry.id == "giza-khufu")
            .unwrap();
        let m = model_of(&khufu, Lod::Full, &Map::new()).unwrap();
        let boxes = obstacles(&khufu, 60.0, &m.colliders);
        let lowest = boxes
            .iter()
            .map(|o| match o {
                Obstacle::OrientedBox {
                    centre_m, half_m, ..
                } => centre_m.y - f64::from(half_m.y),
                _ => unreachable!(),
            })
            .fold(f64::INFINITY, f64::min);
        assert!((lowest - 60.0).abs() < 1e-3);
        // The fly pushed into the pyramid's middle from any side is pushed out.
        let inside = DVec3::new(khufu.centre.x, 80.0, khufu.centre.y);
        assert!(boxes.iter().any(|o| o.contact(inside, 0.25).is_some()));
        let outside = DVec3::new(khufu.centre.x + 400.0, 80.0, khufu.centre.y);
        assert!(boxes.iter().all(|o| o.contact(outside, 0.25).is_none()));
    }

    #[test]
    fn the_stage_swaps_with_the_era() {
        let casing = |year: i32| {
            giza(year)
                .into_iter()
                .find(|p| p.entry.id == "giza-khufu")
                .map(|p| p.stage.params["casing"].as_str().unwrap().to_owned())
        };
        assert_eq!(casing(1026).as_deref(), Some("smooth"));
        assert_eq!(casing(1526).as_deref(), Some("stripped"));
        assert_eq!(casing(-3000), None);
    }
}

#[cfg(test)]
mod task28_tests;

#[cfg(test)]
mod castles_tests;

#[cfg(test)]
mod ancient_monuments_tests;

#[cfg(test)]
mod river_temples_tests;
