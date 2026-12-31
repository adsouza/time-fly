//! Stationary hazards sampled from the same cells as the flight renderer.
//! The lane planner can look beyond the camera and rejoin the original track.
use std::{collections::HashMap, sync::Mutex};

use bevy_math::{DVec2, IVec2};
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::maritime::Hull;
use timefly_core::maritime::drawn::DrawnPath;
use timefly_core::maritime::sea_ice::{STEP, historical_cell};
use timefly_core::region::grid::RegionGrid;

pub const PASS_M: f64 = 42.;
const DENSE: f64 = 0.80;
#[derive(Clone, Copy)]
struct Hazard {
    centre: DVec2,
    radius: f64,
}
pub struct Chart<'a> {
    grid: &'a RegionGrid,
    active: bool,
    cells: Mutex<HashMap<IVec2, Option<Hazard>>>,
}

impl<'a> Chart<'a> {
    pub fn new(grid: &'a RegionGrid) -> Self {
        Self {
            grid,
            active: geo_to_latlon(render_to_geo(grid.spec.center)).0.abs() > 55.,
            cells: Mutex::default(),
        }
    }

    fn hazard(&self, key: IVec2) -> Option<Hazard> {
        let floe = historical_cell(self.grid, key.x, key.y)?;
        // An occupied cell of dense pack closes the entire cell. Isolated
        // low floes remain navigable. Berg outlines fit inside their scale.
        if floe.pack >= DENSE {
            Some(Hazard {
                centre: (key.as_dvec2() + DVec2::splat(0.5)) * STEP,
                radius: STEP * std::f64::consts::FRAC_1_SQRT_2,
            })
        } else if floe.variant >= 4 {
            // As drawn: the scatter instance holds the position and scale in f32.
            Some(Hazard {
                centre: floe.at.as_vec2().as_dvec2(),
                radius: f64::from(floe.radius as f32),
            })
        } else {
            None
        }
    }

    pub fn clear(&self, p: DVec2, hull: Hull, extra: f64) -> bool {
        if !self.active {
            return true;
        }
        // Any orientation, including the instant of turning back at a route end.
        let reach = 0.5 * hull.length_m.hypot(hull.beam_m) + 10. + extra;
        let span = DVec2::splat(reach + STEP * (std::f64::consts::FRAC_1_SQRT_2 - 0.5));
        let lo = ((p - span) / STEP).floor().as_ivec2();
        let hi = ((p + span) / STEP).floor().as_ivec2();
        let mut cells = self.cells.lock().unwrap();
        for x in lo.x..=hi.x {
            for y in lo.y..=hi.y {
                let key = IVec2::new(x, y);
                if let Some(h) = cells.entry(key).or_insert_with(|| self.hazard(key))
                    && h.centre.distance_squared(p) < (reach + h.radius).powi(2)
                {
                    return false;
                }
            }
        }
        true
    }

    // Enclose each complete segment, including starboard running room. This
    // also covers smoothed corners and every possible starting phase.
    pub fn safe(&self, path: &DrawnPath, hull: Hull, side: f64) -> bool {
        !self.active
            || path
                .points()
                .windows(2)
                .all(|w| self.clear(w[0].midpoint(w[1]), hull, side + 0.5 * w[0].distance(w[1])))
    }
}
