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

pub use timefly_landmarks_art::{guggenheim_pictures, landscapes, park, semuc, terraces};
pub use timefly_landmarks_castles::{castles, walls};
pub use timefly_landmarks_civic::{skydome, stadium};
pub use timefly_landmarks_engineering::{arches, bridges, channel_terminals, oil_rigs, wheels};
#[cfg(test)]
pub(crate) use timefly_landmarks_kit::interiors;
pub use timefly_landmarks_kit::{
    EMBED_M, GroundGrid, Mouth, RIVER_FOOTING_M, Seat, aircraft, beckon, doors, flags, fountains,
    geometry, paintings, parts, power, sculpt, tanks,
};

mod fit;
pub mod models;
pub mod moving;
pub mod surveyed_ground;
mod world;

// Shared by the motorway mesh and the railway beneath it.
pub use timefly_core::deep_time::CalendarYear;

use bevy_math::{DQuat, DVec3};
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::flight::underground::Room;
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::table::Stage;
use timefly_core::landmarks::{GroundKind, Placed};
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::{LodSettings, blended_surface_m, drawn_ground_m};

use models::{Lod, Model};
pub use surveyed_ground::seat_m;

#[cfg(test)]
mod beckon_tests;
#[cfg(test)]
mod doors_tests;

#[cfg(test)]
mod camera_tests;

/// The Bevy names the generators use, as `bevy::prelude` gave them in the shell.
mod prelude {
    pub use bevy_math::prelude::*;
    #[cfg(test)]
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
            let base = match &p.stage.params {
                Params::PowerPlant(plant) => {
                    surveyed_ground::plant_seat_m(grid, settings, p, plant)
                }
                _ => seat_m(grid, settings, p),
            };
            (base, None)
        }
        GroundKind::Fixed | GroundKind::River => {
            let reach = p.half.x - END_INSET_M;
            // Sample the actual road ends, including the northern hook in Maputo.
            // The catalogue datum and the fitted channel share one vertical reference.
            let points = match p.entry.id.as_str() {
                "crossing-maputo" => [[-1536., 6.], [1426., -425.]],
                "crossing-erasmus" => [[-401., 0.], [401., 0.]],
                "crossing-sea-cliff" => [[-224., 0.], [224., 0.]],
                "crossing-montreal-jacques-cartier" => [[-1555., -163.], [1555., -165.]],
                "crossing-montreal-champlain" => [[-1810., 0.], [1810., 10.]],
                "crossing-montreal-mercier" => [[-1235., -93.], [1232., 236.]],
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

/// Whether the site `id` is a mine the fly may enter.
pub fn is_mine(id: &str) -> bool {
    world::is_mine(id)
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

/// The mouths of `p`'s mine, tomb, or subterranean pyramid shafts in region metres.
pub fn mouths(grid: &RegionGrid, settings: &LodSettings, p: &Placed) -> Vec<Mouth> {
    let local: Vec<Mouth> = match &p.stage.params {
        Params::WorldSite(site) => world::mouth(&site.site).into_iter().collect(),
        Params::Pyramid(pyr) if pyr.interior.is_some() => {
            timefly_landmarks_africa::giza_interior::mouths().to_vec()
        }
        _ => return Vec::new(),
    };
    if local.is_empty() {
        return local;
    }
    let (base_m, _) = seat(grid, settings, p);
    let turn = DQuat::from_rotation_y(f64::from(yaw_of(p)));
    let by = DVec3::new(p.centre.x, base_m, p.centre.y);
    local
        .into_iter()
        .map(|m| Mouth {
            ends: m.ends.map(|e| turn * e + by),
            ..m
        })
        .collect()
}

/// The mouth of `p`'s mine or tomb in region metres, if it has one.
pub fn mouth(grid: &RegionGrid, settings: &LodSettings, p: &Placed) -> Option<Mouth> {
    mouths(grid, settings, p).into_iter().next()
}

/// The model of `p` at `lod`, seated on `seat`: an observation wheel's standing frame only
/// (its moving parts are drawn apart, [`wheels`]) and SkyDome without its moving roof
/// ([`skydome`]), else the stage's generator.
pub fn model_of(p: &Placed, lod: Lod, seat: &Seat) -> Option<Model> {
    // Moving meshes are installed separately so the supports stay attached to the bank.
    if let Some(wheel) = wheels::Wheel::of(&p.stage.params) {
        return Some(wheel.frame(lod));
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
        let mid = model_of(&khufu, Lod::Mid, &Seat::default()).unwrap();
        let mid_lowest = obstacles(&khufu, 60.0, &mid.colliders)
            .iter()
            .map(|o| match o {
                Obstacle::OrientedBox {
                    centre_m, half_m, ..
                } => centre_m.y - f64::from(half_m.y),
                _ => unreachable!(),
            })
            .fold(f64::INFINITY, f64::min);
        assert!((mid_lowest - 60.0).abs() < 1e-3);

        let m = model_of(&khufu, Lod::Full, &Seat::default()).unwrap();
        let boxes = obstacles(&khufu, 60.0, &m.colliders);
        let shell_lowest = boxes
            .iter()
            .filter_map(|o| match o {
                Obstacle::OrientedBox {
                    centre_m, half_m, ..
                } if centre_m.y - f64::from(half_m.y) >= 60.0 - 1e-3 => {
                    Some(centre_m.y - f64::from(half_m.y))
                }
                _ => None,
            })
            .fold(f64::INFINITY, f64::min);
        assert!((shell_lowest - 60.0).abs() < 1e-3);
        let lowest = boxes
            .iter()
            .map(|o| match o {
                Obstacle::OrientedBox {
                    centre_m, half_m, ..
                } => centre_m.y - f64::from(half_m.y),
                _ => unreachable!(),
            })
            .fold(f64::INFINITY, f64::min);
        assert!(lowest < 40.0, "subterranean chamber lowest={lowest}");
        // The lower shell (model y = 20, world y = 80) is hollow inside and solid at the faces;
        // the upper pyramid (model y = 60, world y = 120) is solid through its middle.
        let hollow = DVec3::new(khufu.centre.x, 80.0, khufu.centre.y);
        assert!(boxes.iter().all(|o| o.contact(hollow, 0.25).is_none()));
        let shell_s = DVec3::new(khufu.centre.x, 80.0, khufu.centre.y + 93.0);
        assert!(boxes.iter().any(|o| o.contact(shell_s, 0.25).is_some()));
        let upper = DVec3::new(khufu.centre.x, 120.0, khufu.centre.y);
        assert!(boxes.iter().any(|o| o.contact(upper, 0.25).is_some()));
        let outside = DVec3::new(khufu.centre.x + 400.0, 80.0, khufu.centre.y);
        assert!(boxes.iter().all(|o| o.contact(outside, 0.25).is_none()));
    }

    #[test]
    fn terraced_water_seats_on_its_bank_elevation() {
        use timefly_core::geo::{geo_to_render, latlon_to_geo};
        use timefly_core::landmarks::{for_region_in, table::shipped};
        use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};
        use timefly_core::terrain::LodSettings;
        use timefly_core::works::{Work, Works, analytic_pads, grade, texel_wet};
        let table = shipped();
        let e = table
            .entries
            .iter()
            .find(|e| e.stages[0].model() == "terraced_water")
            .expect("a terraced water site");
        let [lat, lon] = e.anchor;
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(1850),
            7,
        );
        let p = for_region_in(table, &spec)
            .into_iter()
            .find(|p| p.entry.id == e.id)
            .unwrap();
        let field = || Field::dry(65, 16384., vec![500.; 65 * 65], vec![[0; 4]; 65 * 65]);
        let mut grid = RegionGrid {
            spec,
            inner: field(),
            apron: field(),
            boulders: vec![],
        };
        let works = Works::of([Work::Landmark(p.clone())]);
        assert!(analytic_pads(&grid.inner, &works, &[], &|_, _| true).is_empty());
        grade(&mut grid, &texel_wet);
        let bank = grid
            .ground_features()
            .iter()
            .find(|g| {
                g.centre == p.centre.as_vec2().to_array()
                    && matches!(
                        g.shape,
                        timefly_core::region::ground_feature::GroundShape::Bank { .. }
                    )
            })
            .expect("bank ground feature");
        let (base, ends) = seat(&grid, &LodSettings::region(), &p);
        assert_eq!(ends, None);
        assert_eq!(base, f64::from(bank.elevation_m) - EMBED_M);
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
mod cross_crate_tests;
#[cfg(test)]
mod engineering_tests;
#[cfg(test)]
mod river_temples_tests;
#[cfg(test)]
mod task28_tests;
