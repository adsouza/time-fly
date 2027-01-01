//! Ground contact shared by landmark structures and the flight floor.
use bevy_math::DVec2;
use std::{cell::RefCell, sync::LazyLock};
use timefly_core::landmarks::params::Params;
use timefly_core::landmarks::params::modern::PowerPlant;
use timefly_core::landmarks::params::phases::ChannelWorks;
use timefly_core::landmarks::park_trees::CENTRAL_PARK_SIGHTS;
use timefly_core::landmarks::{self, Placed, surveyed_mound::surface_for};
use timefly_core::region::grid::{RegionGrid, RegionSpec};
use timefly_core::terrain::drawn::sounding;
use timefly_core::terrain::{LodSettings, drawn_ground_m};
use timefly_core::works::MAX_GRADED_STEP_M;

/// How far (m) a landmark sinks below the lowest drawn ground under it.
pub use timefly_landmarks_kit::EMBED_M;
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
    let points: Vec<(f64, f64)> = if p.entry.group == CENTRAL_PARK_SIGHTS && !graded {
        // Its pad is flat, but the hills round it and the sights beside it go lower.
        vec![(0.0, 0.0)]
    } else if graded {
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

/// How high (m) over the water a power plant's quay stands.
const QUAY_M: f64 = 2.5;

/// [`seat_m`] for a power plant. Many stand at the shore, on ground that the map has and the
/// drawn coast does not: wherever water comes under the works they stand on a quay over it, and
/// never lower than the land in their midst.
pub fn plant_seat_m(
    grid: &RegionGrid,
    settings: &LodSettings,
    p: &Placed,
    plant: &PowerPlant,
) -> f64 {
    let [x, z] = plant.at_m.map(f64::from);
    let [a, w] = plant.works_m.map(|m| f64::from(m) / 2.0);
    let middle = p.point(x, z);
    let land = f64::from(drawn_ground_m(grid, settings, middle.x, middle.y, 0)) - EMBED_M;
    let ways = [-1.0, 0.0, 1.0];
    ways.iter()
        .flat_map(|i| ways.map(|j| p.point(x + i * a, z + j * w)))
        .filter_map(|q| sounding(grid, q).map(|[level, _]| level + QUAY_M))
        .fold(seat_m(grid, settings, p).max(land), f64::max)
}

/// How near (m) the drawn ground at an analytic pad's centre must lie to its surveyed height for
/// the pad to seat at that height ([`seat_m`]).
const SURVEYED_SEAT_M: f64 = 0.25;
type PlacementCache = (RegionSpec, LodSettings, Vec<(Placed, Option<f64>)>);
thread_local! {
    static PLACEMENT: RefCell<Option<PlacementCache>> = const { RefCell::new(None) };
}
fn has_surveyed_ground(stage: &landmarks::Stage) -> bool {
    matches!(stage.params, Params::SurveyedMound(_))
        || matches!(&stage.params, Params::ChannelTerminal(p) if p.phase >= ChannelWorks::Platforms)
}

pub fn floor(grid: &RegionGrid, settings: &LodSettings, point: DVec2) -> Option<f64> {
    PLACEMENT.with_borrow_mut(|cache| {
        if cache.as_ref().is_none_or(|(spec, cached_settings, _)| {
            *spec != grid.spec || cached_settings != settings
        }) {
            // Most scenes need only this once-per-region distance check.
            static SITES: LazyLock<Vec<timefly_core::geo::RenderDir>> = LazyLock::new(|| {
                use timefly_core::geo::{geo_to_render, latlon_to_geo};
                landmarks::table::shipped()
                    .entries
                    .iter()
                    .filter(|e| e.stages.iter().any(has_surveyed_ground))
                    .map(|e| geo_to_render(latlon_to_geo(e.anchor[0], e.anchor[1])))
                    .collect()
            });
            let near = SITES
                .iter()
                .any(|s| grid.spec.center.0.distance_squared(s.0) < 0.04_f64.powi(2));
            let placements = if near {
                landmarks::for_region_in(landmarks::table::shipped(), &grid.spec)
                    .into_iter()
                    .filter(|p| has_surveyed_ground(p.stage))
                    .map(|p| {
                        let seat = matches!(p.stage.params, Params::SurveyedMound(_))
                            .then(|| seat_m(grid, settings, &p));
                        (p, seat)
                    })
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            *cache = Some((grid.spec, *settings, placements));
        }
        cache.as_ref()?.2.iter().find_map(|(p, seat)| {
            let d = point - p.centre;
            let x = d.dot(p.axis) as f32;
            let z = d.dot(p.axis.perp()) as f32;
            match &p.stage.params {
                Params::ChannelTerminal(terminal) => {
                    let portal = timefly_core::landmarks::surveyed_mound::portal(&terminal.site)?;
                    let relief = portal.rise(bevy_math::Vec2::new(x, z))?;
                    let ground = drawn_ground_m(grid, settings, point.x, point.y, 0);
                    Some(f64::from(ground + relief))
                }
                Params::SurveyedMound(mound) => {
                    let h = surface_for(&mound.site, x, z)?;
                    Some(seat.unwrap_or_else(|| seat_m(grid, settings, p)) + f64::from(h))
                }
                _ => None,
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::geo::RenderDir;
    use timefly_core::landmarks::GroundKind;
    use timefly_core::landmarks::power_plants;
    use timefly_core::region::grid::Field;

    fn tilted_grid(base: f32, gx: f32, gz: f32) -> RegionGrid {
        let res = 17u32;
        let size_m = 10_000.0;
        let step = size_m / f64::from(res - 1);
        let mut elev = Vec::with_capacity((res * res) as usize);
        for row in 0..res {
            for col in 0..res {
                let x = -size_m * 0.5 + f64::from(col) * step;
                let z = -size_m * 0.5 + f64::from(row) * step;
                elev.push(base + gx * (x as f32) + gz * (z as f32));
            }
        }
        let inner = Field::dry(res, size_m, elev, vec![[0; 4]; (res * res) as usize]);
        let apron = Field::dry(
            res,
            size_m * 2.0,
            vec![base; (res * res) as usize],
            vec![[0; 4]; (res * res) as usize],
        );
        RegionGrid {
            spec: RegionSpec {
                center: RenderDir(bevy_math::DVec3::Z),
                snapshot: YearsBp(0.0),
                seed: 1,
                inner_res: res,
                apron_res: res,
                sea_level_anomaly_m: 0.0,
            },
            inner,
            apron,
            boulders: Vec::new(),
        }
    }

    proptest! {
        #[test]
        fn seat_m_is_no_higher_than_any_sampled_footprint_point_minus_embed(
            base in -100.0f32..1000.0,
            gx in -0.05f32..0.05,
            gz in -0.05f32..0.05,
            cx in -2_000.0f64..2_000.0,
            cz in -2_000.0f64..2_000.0,
            ha in 5.0f64..150.0,
            hw in 5.0f64..150.0,
            angle in 0.0f64..std::f64::consts::TAU,
        ) {
            let entry = landmarks::table::shipped()
                .entries
                .iter()
                .find(|e| e.ground.kind == GroundKind::Pad && e.ground.height_m.is_none())
                .expect("shipped pad entry without fixed height");
            let stage = &entry.stages[0];
            let grid = tilted_grid(base, gx, gz);
            let settings = LodSettings::region();
            let placed = Placed {
                entry,
                stage,
                centre: DVec2::new(cx, cz),
                axis: DVec2::new(angle.cos(), angle.sin()),
                half: DVec2::new(ha, hw),
                precinct: None,
                ruins: None,
            };
            let seated = seat_m(&grid, &settings, &placed);
            prop_assert!(seated.is_finite());
            for (u, v) in [
                (0.0, 0.0), (ha, hw), (ha, -hw), (-ha, hw), (-ha, -hw),
                (ha, 0.0), (-ha, 0.0), (0.0, hw), (0.0, -hw),
            ] {
                let q = placed.point(u, v);
                let g = f64::from(drawn_ground_m(&grid, &settings, q.x, q.y, 0));
                prop_assert!(seated <= g - EMBED_M + 1e-4, "{seated} > {} at ({u},{v})", g - EMBED_M);
            }
        }
    }

    #[test]
    fn a_sight_of_central_park_is_not_sunk_by_the_one_beside_it() {
        let find = |id: &str| {
            let mut entries = landmarks::table::shipped().entries.iter();
            entries.find(|e| e.id == id).unwrap()
        };
        let [lat, lon] = find("central-park").anchor;
        let centre = timefly_core::geo::geo_to_render(timefly_core::geo::latlon_to_geo(lat, lon));
        let mut grid = tilted_grid(20.0, 0.0, 0.0);
        grid.inner = Field::dry(33, 9_600.0, vec![20.0; 33 * 33], vec![[0; 4]; 33 * 33]);
        grid.spec = RegionSpec::new(centre, YearsBp::of_year(2026), 1);
        timefly_core::works::grade(&mut grid, &|_, _| false);
        let standing = landmarks::for_region_in(landmarks::table::shipped(), &grid.spec);
        let find = |id: &str| standing.iter().find(|l| l.entry.id == id).unwrap();
        // Bethesda Terrace is dug into the end of the Mall.
        let mall = find("central-park-the-mall");
        let end = mall.point(mall.half.x, 0.0);
        let settings = LodSettings::region();
        let ground = |x, z| f64::from(drawn_ground_m(&grid, &settings, x, z, 0));
        let level = ground(mall.centre.x, mall.centre.y);
        assert!(ground(end.x, end.y) < level - 0.05);
        assert!((seat_m(&grid, &settings, mall) - (level - EMBED_M)).abs() < 1e-6);
    }

    /// A plant on dry land stands on it, and one in the sea on a quay over the water.
    #[test]
    fn a_power_plant_in_the_sea_stands_on_a_quay() {
        let entry = power_plants::shipped()
            .entries
            .iter()
            .find(|e| e.name.starts_with("Dungeness B"))
            .expect("Dungeness B");
        let placed = Placed {
            entry,
            stage: &entry.stages[0],
            centre: DVec2::new(300.0, -200.0),
            axis: DVec2::X,
            half: DVec2::from_array(entry.footprint.rect) / 2.0,
            precinct: None,
            ruins: None,
        };
        let settings = LodSettings::region();
        let base = |grid: &RegionGrid| crate::seat(grid, &settings, &placed).0;
        let mut grid = tilted_grid(4.0, 0.0, 0.0);
        assert!((base(&grid) - (4.0 - EMBED_M)).abs() < 1e-3);
        grid = tilted_grid(-6.0, 0.0, 0.0);
        for field in [&mut grid.inner, &mut grid.apron] {
            field.water_level_m_mut().fill(0.0);
        }
        assert!((base(&grid) - QUAY_M).abs() < 1e-3, "{}", base(&grid));
    }
}
