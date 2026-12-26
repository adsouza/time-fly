//! Landmark models (M6, landmark plan Task 6): the generators that turn a stage resolved by
//! [`timefly_core::landmarks`] into a [`models::Model`] (coloured meshes and colliders, in three
//! tiers by distance), and where a placed landmark stands on the drawn ground ([`seat`],
//! [`seat_of`]). Pure: no ECS. The shell's `landmarks` module spawns and swaps the models.
//!
//! A landmark on a pad is seated on the lowest drawn ground under its footprint's centre,
//! corners and edge midpoints, sunk [`EMBED_M`], so no corner floats; the analytic pad (plan
//! Task 3) flattens its ground. A landmark on fixed ground (a bridge) uses its table datum,
//! and its model is told the drawn ground's height at the two ends of its footprint
//! (`approach_end_m`), so its approaches run down to the streets.

pub mod abbey;
mod abu_simbel;
pub mod aircraft;
pub mod ancient_monuments;
pub mod arches;
pub mod baroque;
pub mod bascules;
pub mod basilica;
mod basilica_interior;
pub mod beckon;
pub mod blocks;
mod blue_mosque;
pub mod bridges;
pub mod buddha;
pub mod cantilevers;
mod carthage;
mod carved;
pub mod carvings;
pub mod castles;
pub mod causeways;
mod ceilings;
pub mod channel_terminals;
mod city_towers;
pub mod colosseum;
mod cultural_sites;
pub mod dams;
mod djenne;
mod dome_of_the_rock;
pub mod domes;
pub mod doors;
pub mod doric;
mod earthworks;
pub mod enclosures;
pub mod engineering;
mod european_castles;
mod fit;
pub mod gaudi;
mod gaudi_interior;
/// How far (m) under the water's level what stands in a river or a strait is founded: past the
/// deepest bed the nymph can swim to, so that nothing ends in open water over it.
pub const RIVER_FOOTING_M: f32 = 60.0;

pub use timefly_geom as geometry;
pub mod gorges;
pub mod guggenheim;
pub mod guggenheim_pictures;
mod guggenheim_rotunda;
pub mod hagia_sophia;
mod historic_sanctuaries;
pub mod imperial;
pub mod inca;
mod interiors;
pub mod khmer;
pub mod kofun;
mod lalibela;
pub mod landscapes;
pub mod lattice;
pub mod lighthouses;
mod lincoln;
pub mod locks;
pub mod london_eye;
mod lujiazui;
pub mod mesoamerica;
mod milecastle;
mod mine;
pub mod moai;
pub mod models;
mod modern_sites;
pub mod modern_spans;
mod monuments;
pub mod moving;
pub mod mughal;
mod mughal_tomb;
mod notre_dame;
pub mod nubian;
mod old_pits;
mod ornament;
pub mod pagan;
pub mod paintings;
pub mod park;
pub mod parts;
mod prayer_hall;
pub mod precincts;
mod presidents;
mod pudong_waterfront;
mod ramesses;
pub mod redeemer;
pub mod river_temples;
pub mod sculpt;
pub mod semuc;
pub mod shells;
pub mod sinhala;
pub mod skydome;
mod st_pauls;
pub mod stadium;
pub mod statues;
mod stone_monuments;
pub mod stones;
mod sultanahmet;
mod supreme_harmony;
pub mod surveyed_ground;
pub mod surveyed_mound;
pub mod temples;
pub mod terraces;
pub mod tibetan;
pub mod towers;
pub mod walls;
mod watercourse;
mod world;

// Shared by the motorway mesh and the railway beneath it.
pub use timefly_core::deep_time::CalendarYear;
use timefly_core::landmarks::oresund_road;

use bevy_math::{DQuat, DVec3};
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::flight::underground::Room;
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::table::Stage;
use timefly_core::landmarks::{GroundKind, Placed};
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{LodSettings, blended_surface_m, drawn_ground_m};

use models::{Lod, Model};
pub use surveyed_ground::{EMBED_M, seat_m};

#[cfg(test)]
mod camera_tests;

/// The Bevy names the generators use, as `bevy::prelude` gave them in the shell.
mod prelude {
    pub use bevy_color::prelude::*;
    pub use bevy_math::prelude::*;
    pub use bevy_mesh::Mesh;
}

/// How far in from each end of a fixed landmark's footprint (m) the street is sampled.
const END_INSET_M: f64 = 2.0;
/// The lowest a fixed landmark's street ends may stand above its base (m), should an end fall
/// on water.
const END_FLOOR_M: f64 = 0.5;

/// The river's drawn level (m) under a bridge on [`GroundKind::River`]: the lowest surface,
/// water or ground, along the deck.
fn river_level_m(grid: &RegionGrid, p: &Placed) -> f64 {
    const SAMPLES: i32 = 32;
    (-SAMPLES..=SAMPLES)
        .map(|i| {
            let q = p.point(p.half.x * f64::from(i) / f64::from(SAMPLES), 0.);
            f64::from(blended_surface_m(grid, q.x, q.y))
        })
        .fold(f64::INFINITY, f64::min)
}

/// Where `p` stands: its base height (m) and, on fixed ground or over a river, the drawn ground's height above
/// that base at its footprint's two ends.
pub fn seat(grid: &RegionGrid, settings: &LodSettings, p: &Placed) -> (f64, Option<[f32; 2]>) {
    let (kind, height_m) = p.ground();
    match kind {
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
        GroundKind::Fixed | GroundKind::River => {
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
            let base = if kind == GroundKind::River {
                river_level_m(grid, p)
            } else {
                height_m.unwrap_or(0.0)
            };
            let ends = banks.map(|ground| ((ground - base - EMBED_M).max(END_FLOOR_M)) as f32);
            (base, Some(ends))
        }
    }
}

/// The turn about `+y` that takes model `+x` onto the footprint's axis.
pub fn yaw_of(p: &Placed) -> f32 {
    -(p.axis.y.atan2(p.axis.x)) as f32
}

/// Model-space colliders as region obstacles for a landmark seated at `base_m`.
pub fn obstacles(p: &Placed, base_m: f64, colliders: &[models::Collider]) -> Vec<Obstacle> {
    let yaw = yaw_of(p);
    colliders
        .iter()
        .map(|c| {
            let at = p.point(f64::from(c.centre.x), f64::from(c.centre.z));
            let centre = DVec3::new(at.x, base_m + f64::from(c.centre.y), at.y);
            c.obstacle(centre, yaw + c.yaw)
        })
        .collect()
}

/// Model-space underground rooms in region metres, for a landmark seated at `base_m`.
pub fn rooms(p: &Placed, base_m: f64, rooms: &[Room]) -> Vec<Room> {
    let turn = DQuat::from_rotation_y(f64::from(yaw_of(p)));
    let by = DVec3::new(p.centre.x, base_m, p.centre.y);
    rooms.iter().map(|r| r.placed(turn, by)).collect()
}

/// Where a mine's tunnel comes out of the hill: the ground is left out within `half_width_m` of
/// the line between `ends`, up to `height_m` over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mouth {
    /// Its floor at the mouth, and where the hill has closed over it (m).
    pub ends: [DVec3; 2],
    pub half_width_m: f32,
    pub height_m: f32,
}

/// Whether the site `id` is a mine the fly may enter.
pub fn is_mine(id: &str) -> bool {
    world::mouth(id).is_some()
}

/// The coal mines built over their shafts, whose works and heaps are what the fly comes to see.
const COLLIERIES: [&str; 2] = ["loos-slag-heaps", "zollverein-shaft-xii"];

/// Whether `stage` is a mine to look at from outside, with no way in: an open pit, or a colliery.
/// An old pit filled in again is none.
pub fn is_open_mine(stage: &Stage) -> bool {
    stage.state.has_footprint()
        && match &stage.params {
            Params::OpenPit(_) => true,
            Params::WorldSite(site) => COLLIERIES.contains(&site.site.as_str()),
            _ => false,
        }
}

/// Whether a landmark takes the place of the mapped railway edge from `a` to `b` (latitude,
/// longitude) in `year`: the Channel Tunnel's terminals and bores, and the mines.
pub fn replaces_track(a: [f64; 2], b: [f64; 2], year: CalendarYear) -> bool {
    channel_terminals::replaces_track(a, b, year) || world::replaces_track(a, b)
}

/// The mouth of `p`'s mine in region metres, if it has one.
pub fn mouth(grid: &RegionGrid, settings: &LodSettings, p: &Placed) -> Option<Mouth> {
    let Params::WorldSite(site) = &p.stage.params else {
        return None;
    };
    let m = world::mouth(&site.site)?;
    let (base_m, _) = seat(grid, settings, p);
    let turn = DQuat::from_rotation_y(f64::from(yaw_of(p)));
    let by = DVec3::new(p.centre.x, base_m, p.centre.y);
    Some(Mouth {
        ends: m.ends.map(|e| turn * e + by),
        ..m
    })
}

/// The model of `p` at `lod`, seated on `seat`: the London Eye's standing frame only (its
/// moving parts are drawn apart, [`london_eye::rim`]) and SkyDome without its moving roof
/// ([`skydome`]), else the stage's generator.
pub fn model_of(p: &Placed, lod: Lod, seat: &Seat) -> Option<Model> {
    // Moving meshes are installed separately so the supports stay attached to the bank.
    if matches!(p.stage.params, Params::LondonEye(_)) {
        return Some(london_eye::frame(lod));
    }
    if let Params::Stadium(s) = &p.stage.params
        && skydome::Roof::of(s).is_some()
    {
        return stadium::open_ground(s, lod);
    }
    models::build(&p.stage.params, seat, lod)
}

/// The full model of `p` as the fly meets it, at every distance: its boxes cut back to what is
/// drawn ([`fit`]). A terraced river's are the floors of its pools, over ground the terrain draws.
pub fn solid_model_of(p: &Placed, seat: &Seat) -> Option<Model> {
    let mut m = model_of(p, Lod::Full, seat)?;
    if !matches!(p.stage.params, Params::TerracedWater(_)) {
        fit::fit_colliders(&mut m);
    }
    Some(m)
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

#[cfg(test)]
mod dated_parts_tests;
#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::flight::obstacles::Obstacle;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::landmarks;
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
