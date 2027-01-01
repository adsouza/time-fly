//! Where people ride bicycles along what is drawn ([`Lane`]): each cycle lane, track and path of
//! today near the fly, and by the kerbs of the other streets in the years that people did
//! ([`ridden`]), a line for each way that they go.
use super::*;
use timefly_core::settlement::city::bike_racks::ridden;
use timefly_core::settlement::city::street_detail::Style;
use timefly_core::settlement::city::street_detail::{CYCLE_LANE_M, CYCLE_TRACK_M, Cycle};
use timefly_core::transport::bikes::Lane;
use timefly_core::transport::buses::laid::Way;

/// A track of a street stands this high (m) over the carriageway.
const TRACK_M: f32 = 0.08;
/// How far (m) from the kerb people ride in a lane that they share with traffic.
const SHARED_M: f64 = 1.2;
/// And by the kerb of a street without one.
const KERB_M: f64 = 0.75;
/// The narrowest street (m, half of it) that they ride one way, and both.
const NARROWEST_M: [f64; 2] = [1.5, 2.0];
/// The main streets that no map shows are painted this high (m) over the ground.
const PAINTED_M: f32 = 0.02;

/// The lines by both kerbs of a street of a town that no map shows.
pub(crate) fn along_painted(way: &Way, style: Style) -> [Lane; 2] {
    let [a, b] = way.ends;
    let off = (b - a).normalize_or_zero().perp() * (f64::from(way.half_m) - KERB_M);
    let off = if style.left_hand() { -off } else { off };
    [[a + off, b + off], [b - off, a - off]].map(|ends| Lane {
        ends,
        over: Over::Ground(PAINTED_M),
        busy: style.cycling() as u8,
        street: true,
    })
}

impl Drawn<'_> {
    /// The line that people ride from `from` to `to` (m along the edge), `off` m to its right, or
    /// the other way.
    fn line(&self, span: (f64, f64), off: f64, (over, back): (Over, bool)) -> Lane {
        let at = |t: f64| self.edge.a + self.axis * t + self.axis.perp() * off;
        let (a, b) = (at(span.0), at(span.1));
        Lane {
            ends: if back { [b, a] } else { [a, b] },
            over,
            busy: self.edge.style.cycling() as u8,
            street: false,
        }
    }

    fn ride(&self, survey: &mut Survey, span: (f64, f64), off: f64, how: (Over, bool)) {
        Arc::make_mut(&mut survey.rides).push(self.line(span, off, how));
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
        self.ride_kerbs(survey, span, kerbs);
    }

    /// Notes who rides by the kerbs of a street, on a side without a lane or track.
    fn ride_kerbs(&self, survey: &mut Survey, span: (f64, f64), kerbs: &street_detail::Kerbs) {
        let year = self.source.grid.spec.snapshot.date();
        let (one_way, style) = (self.edge.one_way, self.edge.style);
        if kerbs.cycle_path
            || !survey.detail.street()
            || !ridden(year, style.cycling())
            || self.half < NARROWEST_M[usize::from(one_way.is_none())]
            || (one_way.is_some() && kerbs.cycle != [Cycle::None; 2])
        {
            return;
        }
        for (k, sign) in [(0, -1.0), (1, 1.0)] {
            let forward = (k == 1) != style.left_hand();
            if kerbs.cycle[k] == Cycle::None && one_way.is_none_or(|way| way == forward) {
                let off = (self.half - KERB_M) * sign;
                Arc::make_mut(&mut survey.rides).push(Lane {
                    street: true,
                    ..self.line(span, off, (Over::Road(0.0), !forward))
                });
            }
        }
    }

    /// Notes a sidewalk stretch beside a kerbed street for kids on kick scooters.
    pub(super) fn walk_street(
        &self,
        walks: &mut Vec<timefly_core::transport::scooters::Walk>,
        (from, to): (f64, f64),
        normals: &[DVec2; 2],
        (k, sign): (usize, f64),
        side: &street_detail::Kerbs,
    ) {
        use timefly_core::settlement::city::street_detail::KERB_M;
        use timefly_core::transport::scooters::{
            MIN_WALK_M, Over as WalkOver, Walk, clear_half_sep_m, clear_mid_m, ridden as scooted,
        };
        let year = self.source.grid.spec.snapshot.date();
        let w = side.sidewalk_m[k];
        if !scooted(year) || w < MIN_WALK_M {
            return;
        }
        let track_w = if side.cycle[k] == Cycle::Track {
            CYCLE_TRACK_M
        } else {
            0.0
        };
        let off = self.half + track_w + clear_mid_m(w);
        let at = |t: f64| self.edge.a + self.axis * t;
        let normal = |t: f64| normals[0].lerp(normals[1], t / self.length);
        let ends = [from, to].map(|t| at(t) + normal(t) * (sign * off));
        walks.push(Walk {
            ends,
            out: self.axis.perp() * sign,
            half_sep: clear_half_sep_m(w) as f32,
            over: WalkOver::Slab {
                fallback_rise: ROAD_RISE + KERB_M as f32,
                paved: true,
            },
            left_hand: self.edge.style.left_hand(),
        });
    }

    /// Notes a separately mapped paved sidewalk footway running alongside a street for scooters.
    pub(super) fn walk_footway(&self, survey: &mut Survey, (a, b): (DVec2, DVec2)) {
        use timefly_core::transport::scooters::{Over as WalkOver, Walk, ridden as scooted};
        let year = self.source.grid.spec.snapshot.date();
        if !scooted(year) || a.distance(b) < 0.5 {
            return;
        }
        let mid = (a + b) * 0.5;
        if survey.streets.crosses(mid, self.axis) {
            return;
        }
        let nearest = survey
            .streets
            .beside(mid, 6.0)
            .filter_map(|(sa, sb, half)| {
                if half < 2.5 {
                    return None;
                }
                let d = sb - sa;
                let len_sq = d.length_squared();
                if len_sq < 0.01 {
                    return None;
                }
                let along = (mid - sa).dot(d) / len_sq;
                if !(0.0..=1.0).contains(&along) || d.normalize().perp_dot(self.axis).abs() >= 0.26
                {
                    return None;
                }
                let foot = sa + d * along;
                let gap = foot.distance(mid) - half;
                (0.3..6.0).contains(&gap).then_some((gap, foot))
            })
            .min_by(|p, q| p.0.total_cmp(&q.0));
        let Some((_, foot)) = nearest else {
            return;
        };
        let out = (mid - foot).reject_from(self.axis).normalize_or_zero();
        Arc::make_mut(&mut survey.sidewalks).push(Walk {
            ends: [a, b],
            out,
            half_sep: 0.26,
            over: WalkOver::Path,
            left_hand: self.edge.style.left_hand(),
        });
    }
}
