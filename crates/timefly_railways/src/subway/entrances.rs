//! Where a sign stands over each street stair the fly may go down (owner's request, 2026-12-30):
//! a train on a plate, and an arrow that bounces beneath it, pointing down the stair. They show
//! while the fly is near, and are gone once it is at the top step.

use bevy_math::{DVec3, Vec3Swizzles};

use super::street::{LAMPS_M, ROOF_M, ROOF_THICK_M};
use super::{City, Plan, Run, city_hall, paris, seoul};

/// The sign comes up as the fly comes from the farther to the nearer of these distances (m).
const COMES_M: [f64; 2] = [250.0, 180.0];
/// It goes as the fly comes from the farther to the nearer of these distances (m).
const GOES_M: [f64; 2] = [9.0, 4.0];
/// How far (m) over the lamps, or over the roof, the arrow's tip is at its lowest.
const CLEAR_M: f32 = 0.3;

/// A stair down from the street, in region metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entrance {
    /// The middle of its top step.
    pub top: DVec3,
    /// Over the middle of its opening, clear of all that stands round it.
    pub over: DVec3,
}

/// 0 at `from`, 1 at `to` and beyond.
fn ease([from, to]: [f64; 2], x: f64) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    (t * t * (3.0 - 2.0 * t)) as f32
}

impl Entrance {
    /// How strongly its sign shows to a fly at `fly`, 0 to 1.
    pub fn beckons(&self, fly: DVec3) -> f32 {
        let away_m = self.top.distance(fly);
        ease(COMES_M, away_m) * (1.0 - ease(GOES_M, away_m))
    }
}

impl Plan {
    /// Its stairs down from the street, in an order that does not change.
    pub fn entrances(&self) -> impl Iterator<Item = Entrance> + '_ {
        let high = |run: &Run| match self.city {
            _ if run.roofed => ROOF_M + ROOF_THICK_M,
            _ if self.has_kiosks() => city_hall::RIDGE_M,
            City::Paris => paris::HIGH_M,
            City::Seoul => seoul::HIGH_M,
            _ => LAMPS_M,
        };
        let street = self.runs.iter().filter(|r| r.street.is_some());
        street.map(move |run| {
            let over = run.at(run.open / 2.0, 0.0, run.top.y + high(run) + CLEAR_M);
            Entrance {
                top: self.world(run.top.xz(), run.top.y),
                over: self.world(over.xz(), over.y),
            }
        })
    }
}
