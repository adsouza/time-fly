//! Where people ride bicycles along what is drawn ([`Lane`]): each cycle lane, track and path of
//! today near the fly, a line for each way that they go.
use super::*;
use timefly_core::settlement::city::street_detail::{CYCLE_LANE_M, CYCLE_TRACK_M, Cycle};
use timefly_core::transport::bikes::Lane;

/// A track of a street stands this high (m) over the carriageway.
const TRACK_M: f32 = 0.08;
/// How far (m) from the kerb people ride in a lane that they share with traffic.
const SHARED_M: f64 = 1.2;

impl Drawn<'_> {
    /// Notes a line that people ride from `from` to `to` (m along the edge), `off` m to its right,
    /// or the other way.
    fn ride(&self, survey: &mut Survey, span: (f64, f64), off: f64, (over, back): (Over, bool)) {
        let at = |t: f64| self.edge.a + self.axis * t + self.axis.perp() * off;
        let (a, b) = (at(span.0), at(span.1));
        Arc::make_mut(&mut survey.rides).push(Lane {
            ends: if back { [b, a] } else { [a, b] },
            over,
            busy: self.edge.style.cycling() as u8,
        });
    }

    /// Notes who rides a cycleway from `span.0` to `span.1`: both ways, each on its own side, or one
    /// way.
    pub(super) fn ride_path(
        &self,
        survey: &mut Survey,
        span: (f64, f64),
        look: &cycleways::Look,
        over: Over,
    ) {
        if !look.two_way {
            return self.ride(survey, span, 0.0, (over, false));
        }
        let side = if self.edge.style.left_hand() {
            -0.25
        } else {
            0.25
        };
        for (side, back) in [(side, false), (-side, true)] {
            self.ride(survey, span, side * look.width, (over, back));
        }
    }

    /// Notes who rides the lanes and tracks on both sides of a street.
    pub(super) fn ride_street(
        &self,
        survey: &mut Survey,
        span: (f64, f64),
        kerbs: &street_detail::Kerbs,
    ) {
        for (k, sign) in [(0, -1.0), (1, 1.0)] {
            let (off, over) = match kerbs.cycle[k] {
                Cycle::Lane => (self.half - CYCLE_LANE_M * 0.5, Over::Road(0.0)),
                Cycle::SharedLane => (self.half - SHARED_M, Over::Road(0.0)),
                Cycle::Track => (
                    self.half + CYCLE_TRACK_M * 0.5,
                    Over::Ground(ROAD_RISE + TRACK_M),
                ),
                _ => continue,
            };
            // With the traffic: on a one-way street its way, else the way of that side.
            let forward = self
                .edge
                .one_way
                .unwrap_or((k == 1) != self.edge.style.left_hand());
            self.ride(survey, span, off * sign, (over, !forward));
        }
    }
}
