//! Small passenger ferries that shuttle about a harbour (New York's), from
//! `data/culture/ferries.json`: their landings, and how each route's boats sail.
//!
//! - **A route** is a round ([`Round`]): out by its landings and back again, one boat every
//!   headway, each boat's place a function of the clock.
//! - **A call.** Boats dock bow first, as these do: a boat comes straight in to its berth, waits,
//!   backs off, turns on the spot and makes for the next landing, on the right of the course.
//!   It slows for bends and landings. What is left of the last headway is spent at the two ends,
//!   `layover_s` of it at the far one.
//! - **Apart.** Each route's `start_s` and `layover_s` are chosen so that no two boats ever meet.
//!
//! `tools/bakers/bake_ferries.py` writes the table; those times come from the test
//! `rewrite_the_ferry_times`.

use bevy_math::DVec2;

use super::Hull;
use super::rounds::{Pose, Round};
use crate::geo::{GeoDir, geo_to_latlon, latlon_to_geo};
use crate::work::Checkpoint;

/// A landing's roof.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Roof {
    /// Low white arches side by side.
    Arched,
    /// White sails over three bays.
    Tented,
}

/// A floating stage, held by piles.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Barge {
    #[serde(deserialize_with = "place")]
    pub at: GeoDir,
    /// The way its length runs (degrees clockwise from north).
    pub heading_deg: f64,
    /// Its length and width (m).
    pub size_m: [f64; 2],
    pub roof: Option<Roof>,
}

/// A walkway from a barge to the shore or a pier.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Gangway {
    #[serde(deserialize_with = "place")]
    pub from: GeoDir,
    #[serde(deserialize_with = "place")]
    pub to: GeoDir,
    pub width_m: f64,
}

/// Where a boat puts its bow.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Berth {
    pub id: String,
    #[serde(deserialize_with = "place")]
    pub bow: GeoDir,
    /// The way it heads there (degrees clockwise from north).
    pub heading_deg: f64,
}

/// A ferry stop.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Landing {
    pub id: String,
    pub name: String,
    pub barges: Vec<Barge>,
    pub gangways: Vec<Gangway>,
    #[serde(deserialize_with = "places")]
    pub piles: Vec<GeoDir>,
    pub berths: Vec<Berth>,
}

/// A stop on a route's way round.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Call {
    pub landing: String,
    pub berth: String,
    /// The course on to the next call, in open water.
    #[serde(deserialize_with = "places")]
    pub then: Vec<GeoDir>,
}

/// A line of ferries, out and back.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Route {
    pub id: String,
    /// The operator, whose boats are a vessel of the maritime table.
    pub network: String,
    pub name: String,
    pub per_hour: u32,
    /// How far on its boats are at the clock's zero (s).
    pub start_s: u32,
    /// How much longer (s) than at a stop on the way a boat waits at the far end.
    pub layover_s: u32,
    pub calls: Vec<Call>,
}

/// The ferry table.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Ferries {
    pub landings: Vec<Landing>,
    pub routes: Vec<Route>,
}

fn place<'de, D: serde::Deserializer<'de>>(from: D) -> Result<GeoDir, D::Error> {
    let [lat, lon] = serde::Deserialize::deserialize(from)?;
    Ok(latlon_to_geo(lat, lon))
}

fn places<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Vec<GeoDir>, D::Error> {
    let all: Vec<[f64; 2]> = serde::Deserialize::deserialize(from)?;
    Ok(all.iter().map(|[a, b]| latlon_to_geo(*a, *b)).collect())
}

/// The compiled-in ferry table, parsed once.
pub fn shipped_ferries() -> &'static Ferries {
    static DATA: std::sync::OnceLock<Ferries> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(crate::packed::packed_text!("culture/ferries.json"))
            .expect("the shipped ferry table")
    })
}

impl Ferries {
    pub fn landing(&self, id: &str) -> Option<&Landing> {
        self.landings.iter().find(|l| l.id == id)
    }

    fn berth(&self, call: &Call) -> Option<&Berth> {
        let landing = self.landing(&call.landing)?;
        landing.berths.iter().find(|b| b.id == call.berth)
    }
}

impl Route {
    /// The time (s) from one of its boats to the next.
    pub fn headway_s(&self) -> f64 {
        3600.0 / f64::from(self.per_hour)
    }
}

/// `at` and the unit vector along `heading_deg` there, on the plane of `local`.
pub fn aligned(
    local: &impl Fn(GeoDir) -> Option<DVec2>,
    at: GeoDir,
    heading_deg: f64,
) -> Option<(DVec2, DVec2)> {
    const STEP_DEG: f64 = 1e-3;
    let (lat, lon) = geo_to_latlon(at);
    let (east, north) = heading_deg.to_radians().sin_cos();
    let ahead = latlon_to_geo(
        lat + north * STEP_DEG,
        lon + east * STEP_DEG / lat.to_radians().cos(),
    );
    let here = local(at)?;
    Some((here, (local(ahead)? - here).normalize_or_zero()))
}

/// Each boat waits this long (s) at a landing, at least.
const WAIT_S: f64 = 50.0;
/// It backs off its berth by this share of its length before it turns, clear of the piles beside
/// its slip, in this time (s).
const BACK_OFF: f64 = 1.3;
const BACK_OFF_S: f64 = 26.0;
/// The fastest it turns (rad/s), on the spot or on its way.
const TURN_RAD_S: f64 = 0.11;
/// How fast it gathers way and loses it (m/s²).
const ACCEL_MPS2: f64 = 0.35;
/// It comes straight in to a berth from this far (m).
const RUN_IN_M: f64 = 60.0;
/// How far (m) right of the course it keeps in open water, and how far from its berths that begins
/// and is whole.
const LANE_M: f64 = 9.0;
const LANE_FROM_M: [f64; 2] = [70.0, 260.0];
/// Nearing a berth it goes no faster than the first (m/s) and the second (1/s) times what is left.
const NEARING: [f64; 2] = [0.8, 0.12];
/// The spacing (m) of a course's points.
const STEP_M: f64 = 2.0;
/// A course is rounded over at most this far (m) each way, and at most this share of the way left
/// to its ends, so that it leaves and arrives straight.
const ROUND_M: f64 = 70.0;
const ROUND_SHARE: f64 = 0.45;

/// The points of a course every [`STEP_M`] or so, both ends kept.
fn stepped(points: &[DVec2]) -> Vec<DVec2> {
    let length: f64 = points.windows(2).map(|w| w[0].distance(w[1])).sum();
    let steps = (length / STEP_M).ceil().max(2.0);
    let each = length / steps;
    let (mut out, mut left) = (vec![points[0]], each);
    for w in points.windows(2) {
        let far = w[0].distance(w[1]);
        while left < far {
            out.push(w[0].lerp(w[1], left / far));
            left += each;
        }
        left -= far;
    }
    out.truncate(steps as usize);
    out.push(*points.last().unwrap());
    out
}

/// `points` with their bends rounded.
fn rounded(mut points: Vec<DVec2>) -> Vec<DVec2> {
    let last = points.len() - 1;
    for _ in 0..3 {
        let mut sums = vec![DVec2::ZERO];
        for p in &points {
            sums.push(*sums.last().unwrap() + *p);
        }
        points = (0..=last)
            .map(|k| {
                let left = k.min(last - k);
                let reach = (left as f64 * ROUND_SHARE).min(ROUND_M / STEP_M / 1.7) as usize;
                (sums[k + reach + 1] - sums[k - reach]) / (2 * reach + 1) as f64
            })
            .collect();
    }
    points
}

/// The way along `points` at the `k`th.
fn along(points: &[DVec2], k: usize) -> DVec2 {
    let (a, b) = (k.saturating_sub(1), (k + 1).min(points.len() - 1));
    (points[b] - points[a]).normalize_or(DVec2::X)
}

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The course from `from` by `then` straight in to a boat's place `to`, heading `heading`.
fn course(from: DVec2, then: &[DVec2], to: DVec2, heading: DVec2) -> Vec<DVec2> {
    let mut points = vec![from];
    points.extend(then);
    points.extend([to - heading * RUN_IN_M, to]);
    let middle = rounded(stepped(&points));
    let last = middle.len() - 1;
    let [begins, whole] = LANE_FROM_M;
    let in_lane = (0..=last)
        .map(|k| {
            let left_m = k.min(last - k) as f64 * STEP_M;
            let right = along(&middle, k).perp();
            middle[k] + right * LANE_M * ease((left_m - begins) / (whole - begins))
        })
        .collect::<Vec<_>>();
    stepped(&in_lane)
}

/// The time (s) at each point of `course`, from rest to rest at up to `speed_mps`.
fn timed(course: &[DVec2], speed_mps: f64) -> Vec<f64> {
    let last = course.len() - 1;
    let steps: Vec<f64> = course.windows(2).map(|w| w[0].distance(w[1])).collect();
    let mut left_m = 0.0;
    let mut speeds = vec![0.0; last + 1];
    for k in (1..last).rev() {
        left_m += steps[k];
        // Over a few points each way: the course is a broken line.
        let (a, b) = (k.saturating_sub(2), (k + 2).min(last));
        let bend = along(course, a).angle_to(along(course, b)).abs();
        let far = course[a].distance(course[b]).max(STEP_M);
        speeds[k] = speed_mps
            .min(TURN_RAD_S * far / bend.max(1e-9))
            .min(NEARING[0] + NEARING[1] * left_m)
            .min((speeds[k + 1] * speeds[k + 1] + 2.0 * ACCEL_MPS2 * steps[k]).sqrt());
    }
    let mut times = vec![0.0];
    for k in 0..last {
        let gathered = (speeds[k] * speeds[k] + 2.0 * ACCEL_MPS2 * steps[k]).sqrt();
        speeds[k + 1] = speeds[k + 1].min(gathered);
        let mean = (speeds[k] + speeds[k + 1]) / 2.0;
        times.push(times[k] + steps[k] / mean.max(0.1));
    }
    times
}

/// A boat's way from one berth to the next, each second from casting off.
fn passage(from: Pose, then: &[DVec2], to: Pose, hull: &Hull, speed_mps: f64) -> Vec<Pose> {
    let back_m = hull.length_m * BACK_OFF;
    let off = from.at_m - from.heading * back_m;
    let course = course(off, then, to.at_m, to.heading);
    let times = timed(&course, speed_mps);
    let sail_s = *times.last().unwrap();
    let swing = from.heading.angle_to(along(&course, 0));
    let turn_s = (1.5 * swing.abs() / TURN_RAD_S).max(1.0);
    let whole = (BACK_OFF_S + turn_s + sail_s).ceil();
    let mut k = 0;
    (0..whole as usize)
        .map(|s| {
            let t = s as f64;
            if t < BACK_OFF_S {
                let back = from.heading * back_m * ease(t / BACK_OFF_S);
                return Pose {
                    at_m: from.at_m - back,
                    heading: from.heading,
                };
            }
            let t = t - BACK_OFF_S;
            if t < turn_s {
                return Pose {
                    at_m: off,
                    heading: DVec2::from_angle(swing * ease(t / turn_s)).rotate(from.heading),
                };
            }
            let t = t - turn_s;
            while k + 2 < times.len() && times[k + 1] < t {
                k += 1;
            }
            let share = ((t - times[k]) / (times[k + 1] - times[k])).clamp(0.0, 1.0);
            Pose {
                at_m: course[k].lerp(course[k + 1], share),
                heading: along(&course, k)
                    .lerp(along(&course, k + 1), share)
                    .normalize_or(to.heading),
            }
        })
        .collect()
}

/// `route`'s round for `hull` on the plane of `local`; `None` where a part of it is off the plane.
pub async fn round(
    ferries: &Ferries,
    route: &Route,
    hull: &Hull,
    speed_mps: f64,
    local: impl Fn(GeoDir) -> Option<DVec2>,
    checkpoint: &mut impl Checkpoint,
) -> Option<Round> {
    let berths: Vec<Pose> = route
        .calls
        .iter()
        .map(|c| {
            let berth = ferries.berth(c)?;
            let (bow, heading) = aligned(&local, berth.bow, berth.heading_deg)?;
            Some(Pose {
                at_m: bow - heading * hull.length_m / 2.0,
                heading,
            })
        })
        .collect::<Option<_>>()?;
    let mut passages = Vec::new();
    for (k, call) in route.calls.iter().enumerate() {
        let then: Vec<DVec2> = call.then.iter().map(|p| local(*p)).collect::<Option<_>>()?;
        let to = berths[(k + 1) % berths.len()];
        passages.push(passage(berths[k], &then, to, hull, speed_mps));
        checkpoint.checkpoint().await;
    }
    let sailing: usize = passages.iter().map(Vec::len).sum();
    let least = sailing as f64 + WAIT_S * berths.len() as f64;
    let headway_s = route.headway_s();
    let spare_s = ((least / headway_s).ceil() * headway_s - least).round();
    let layover_s = f64::from(route.layover_s).min(spare_s);
    let mut log = Vec::new();
    for (k, passage) in passages.into_iter().enumerate() {
        let more = match k {
            0 => spare_s - layover_s,
            _ if k == berths.len() / 2 => layover_s,
            _ => 0.0,
        };
        log.extend(std::iter::repeat_n(berths[k], (WAIT_S + more) as usize));
        log.extend(passage);
    }
    Some(Round::logged(&log, f64::from(route.start_s)))
}

#[cfg(test)]
mod tests;
