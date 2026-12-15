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
//! Task 3) flattens its ground. A landmark on fixed ground (a bridge) uses its table datum,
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
mod carthage;
pub mod carvings;
pub mod castles;
pub mod causeways;
pub(crate) mod channel_terminals;
mod city_towers;
pub mod colosseum;
mod cultural_sites;
pub mod dams;
pub mod domes;
pub mod doric;
mod earthworks;
pub mod enclosures;
pub mod engineering;
mod european_castles;
pub mod gaudi;
pub mod gorges;
mod guggenheim;
mod historic_sanctuaries;
pub mod imperial;
pub mod inca;
pub mod khmer;
pub mod kofun;
pub mod landscapes;
pub mod lattice;
pub mod locks;
mod london_eye;
mod lujiazui;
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
mod pudong_waterfront;
pub mod redeemer;
pub mod river_temples;
mod semuc;
pub mod shells;
pub mod sinhala;
pub mod stadium;
pub mod statues;
mod stone_monuments;
pub mod stones;
mod sultanahmet;
mod surveyed_mound;
pub mod temples;
mod terraces;
pub mod tibetan;
pub mod towers;
pub mod wall_scene;
pub mod walls;
mod watercourse;
mod world;

// Shared by the motorway mesh and the railway beneath it.
pub(crate) fn oresund_road(x: f32) -> Vec3 {
    let d = (x.abs() - 546.).max(0.);
    let bend = if x > 0. { -0.000022 } else { -0.000025 };
    let run = if x > 0. { 3724. } else { 2994. };
    Vec3::new(x, 67. - 54. * d / run, x * x * bend)
}

use std::collections::HashMap;
use std::sync::{Arc, Weak};

pub use crate::region::surveyed_ground::{EMBED_M, seat_m};
use bevy::camera::visibility::RenderLayers;
use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::{self, GroundKind, Placed};
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{LodSettings, curvature_drop_m, drawn_ground_m};

use crate::application::flight::FlyState;
use crate::scatter::ScatterAnchor;
use crate::terrain::{TERRAIN_LAYER, TerrainScene, TerrainSceneSystems};
use models::{Lod, Model};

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
    /// What the model is told of the drawn ground under a landmark on fixed ground
    /// ([`seat_of`]).
    seat: Seat,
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

/// How far in from each end of a fixed landmark's footprint (m) the street is sampled.
const END_INSET_M: f64 = 2.0;
/// The lowest a fixed landmark's street ends may stand above its base (m), should an end fall
/// on water.
const END_FLOOR_M: f64 = 0.5;

/// Where `p` stands: its base height (m) and, on fixed ground, the drawn ground's height above
/// that base at its footprint's two ends.
pub fn seat(grid: &RegionGrid, settings: &LodSettings, p: &Placed) -> (f64, Option<[f32; 2]>) {
    match p.entry.ground.kind {
        GroundKind::Pad => {
            // The lowest corner of a sloping valley can be well below its
            // pools. Use the datum that the terrain was built around.
            if matches!(p.stage.params, Params::TerracedWater(_))
                && let Some(base) = grid.ground_features().iter().find(|g| {
                    g.centre == p.centre.as_vec2().to_array()
                        && matches!(
                            g.shape,
                            timefly_core::region::ground_feature::GroundShape::Bank { .. }
                        )
                })
            {
                return (f64::from(base.elevation_m) - EMBED_M, None);
            }
            (seat_m(grid, settings, p), None)
        }
        GroundKind::Fixed => {
            let reach = p.half.x - END_INSET_M;
            // Sample the actual road ends, including the northern hook in Maputo.
            // The catalogue datum and the fitted channel share one vertical reference.
            let points = match p.entry.id.as_str() {
                "crossing-maputo" => [[-1536., 6.], [1426., -425.]],
                "crossing-erasmus" => [[-401., 0.], [401., 0.]],
                "crossing-sea-cliff" => [[-224., 0.], [224., 0.]],
                "crossing-jk" => [[-600., 0.], [600., 0.]],
                _ => [[-reach, 0.], [reach, 0.]],
            };
            let banks = points.map(|[along, across]| {
                let q = p.point(along, across);
                f64::from(drawn_ground_m(grid, settings, q.x, q.y, 0))
            });
            let base = p.entry.ground.height_m.unwrap_or(0.0);
            let ends = banks.map(|ground| ((ground - base - EMBED_M).max(END_FLOOR_M)) as f32);
            (base, Some(ends))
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
                yaw: yaw + c.yaw,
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

fn model_of(p: &Placed, lod: Lod, seat: &Seat) -> Option<Model> {
    // Moving meshes are installed separately so the supports stay attached to the bank.
    if matches!(p.stage.params, Params::LondonEye(_)) {
        return Some(london_eye::frame(lod));
    }
    models::build(&p.stage.params, seat, lod)
}

/// What the shell tells a landmark's model of the drawn ground it stands on, beside the
/// stage's own params: for a landmark on fixed ground, the street ends and, where the stage
/// gives a `ground_step_m`, the ground over its whole footprint. Empty on a pad.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seat {
    /// The drawn ground's height above the base at the footprint's two ends (m, [`seat`]).
    pub approach_end_m: Option<[f32; 2]>,
    /// The drawn ground over the footprint.
    pub ground: Option<GroundGrid>,
}

/// The drawn ground over a fixed landmark's footprint, as heights above its base (less
/// [`EMBED_M`]) on a lattice from the footprint's `(-x, -z)` corner (`origin_m`, model space),
/// row by row along `z`. A field of monuments (Bagan's temples) seats each on its own ground.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroundGrid {
    pub origin_m: [f32; 2],
    pub step_m: f32,
    pub cols: usize,
    pub rows: usize,
    pub heights_m: Vec<f32>,
}

impl GroundGrid {
    /// The drawn ground (m over the base) at `(x, z)`, bilinear, clamped to the grid.
    pub fn at(&self, x: f32, z: f32) -> f32 {
        if self.cols < 2 || self.rows < 2 || self.heights_m.len() < self.cols * self.rows {
            return 0.0;
        }
        let fx = ((x - self.origin_m[0]) / self.step_m).clamp(0.0, (self.cols - 1) as f32 - 1e-4);
        let fz = ((z - self.origin_m[1]) / self.step_m).clamp(0.0, (self.rows - 1) as f32 - 1e-4);
        let (i, j) = (fx as usize, fz as usize);
        let (u, v) = (fx - i as f32, fz - j as f32);
        let h = |a: usize, b: usize| self.heights_m[(j + b) * self.cols + i + a];
        (h(0, 0) * (1.0 - u) + h(1, 0) * u) * (1.0 - v) + (h(0, 1) * (1.0 - u) + h(1, 1) * u) * v
    }
}

/// The finest lattice (m) a stage's `ground_step_m` may ask for.
const MIN_GROUND_STEP_M: f64 = 10.0;

/// The seat the shell gives the model of a landmark seated at `base_m` with street ends `ends`
/// ([`seat`]): on fixed ground the ends and, where the stage gives a `ground_step_m`, the drawn
/// ground over its whole footprint ([`GroundGrid`]).
pub fn seat_of(
    grid: &RegionGrid,
    settings: &LodSettings,
    p: &Placed,
    base_m: f64,
    ends: Option<[f32; 2]>,
) -> Seat {
    let Some(ends) = ends else {
        return Seat::default();
    };
    let mut out = Seat {
        approach_end_m: Some(ends),
        ground: None,
    };
    let Some(step) = p
        .stage
        .params
        .ground_step_m()
        .map(|s| f64::from(s).max(MIN_GROUND_STEP_M))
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
            heights.push((((ground - base_m - EMBED_M) * 100.0).round() / 100.0) as f32);
        }
    }
    out.ground = Some(GroundGrid {
        origin_m: [-p.half.x as f32, -p.half.y as f32],
        step_m: step as f32,
        cols,
        rows,
        heights_m: heights,
    });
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
                let seat = seat_of(&v.grid, &v.settings, &placed, base_m, ends);
                let Some(full) = model_of(&placed, Lod::Full, &seat) else {
                    warn!(id = %placed.entry.id, model = %placed.stage.model(), "no generator for this landmark's model");
                    continue;
                };
                s.shown.push(Shown {
                    size_m: 2.0 * placed.half.max_element(),
                    base_m,
                    seat,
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
                    model_of(p, lod, &shown.seat)
                        .map(|m| {
                            let mut parts = m.meshes();
                            match &p.stage.params {
                                Params::SemucChampey(_) => semuc::blend_water(&mut parts),
                                Params::TerracedWater(t) => {
                                    terraces::blend_water(&t.site, &mut parts)
                                }
                                _ => {}
                            }
                            parts
                        })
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
                        landscapes::PaddySurface::at_site(p, &shown.seat, shown.base_m)
                {
                    commands.entity(e).insert(surface);
                }
                spawn_meshes(&mut commands, e, parts, &mut s.materials, &mut materials);
                if matches!(p.stage.params, Params::LondonEye(_)) {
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
            if matches!(p.stage.params, Params::LondonEye(_)) {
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
    use timefly_core::landmarks::params::monuments::Casing;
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
    fn rotated_custom_wings_leave_the_diagonal_passage_open() {
        let p = &giza(2026)[0];
        let mut wings = models::Model::default();
        for z in [-3., 3.] {
            wings.collide(Vec3::new(0., 2., z), Vec3::new(40., 4., 2.));
        }
        let mut court = models::Model::default();
        court.extend_turned(wings, Vec2::ZERO, 0.6);
        let mut model = models::Model::default();
        model.extend_turned(court, Vec2::ZERO, 0.2);
        let boxes = obstacles(p, 50., &model.colliders);
        let at = |x, z| {
            let q = Quat::from_rotation_y(-0.8) * Vec3::new(x, 0., z);
            let pos = p.point(q.x.into(), q.z.into());
            DVec3::new(pos.x, 52., pos.y)
        };
        assert_eq!(
            timefly_core::flight::obstacles::sweep_share(at(-22., 0.), at(22., 0.), 0.3, &boxes),
            1.
        );
        for z in [-3., 3.] {
            assert!(boxes.iter().any(|o| o.holds(at(18., z), 0.1)));
        }
    }

    #[test]
    fn colliders_cover_the_pyramid_and_stand_on_its_base() {
        let khufu = giza(2026)
            .into_iter()
            .find(|p| p.entry.id == "giza-khufu")
            .unwrap();
        let m = model_of(&khufu, Lod::Full, &Seat::default()).unwrap();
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
                .map(|p| match &p.stage.params {
                    Params::Pyramid(p) => p.casing,
                    other => panic!("{other:?}"),
                })
        };
        assert_eq!(casing(1026), Some(Casing::Smooth));
        assert_eq!(casing(1526), Some(Casing::Stripped));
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
