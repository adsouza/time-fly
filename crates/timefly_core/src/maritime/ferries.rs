//! Ferries that shuttle about a harbour or across a strait: their landings, and how each route's
//! boats sail. `data/culture/ferries.json` holds New York's small passenger boats of today,
//! `data/culture/double_enders.json` its Staten Island Ferry and the steam ferries of older dates,
//! `data/culture/world_ferries.json` the ferries of the world's other harbours, and
//! `data/culture/river_cruises.json`, written by hand, boats that go out and back to one quay.
//!
//! - **A route** is a round ([`Round`]): out by its landings and back again, one boat every
//!   headway, each boat's place a function of the clock.
//! - **A call.** Boats dock bow first, as these do: a boat comes straight in to its berth, waits,
//!   backs off, turns on the spot and makes for the next landing, on the right of the course.
//!   It slows for bends and landings. What is left of the last headway is spent at the two ends,
//!   `layover_s` of it at the far one.
//! - **Alongside.** A berth along a quay ([`Berth::aside_m`]) is left and reached sideways, as an
//!   excursion boat with a thruster does: a river cruise goes out from one and comes back to it.
//! - **Double-enders** have a bow and a wheelhouse at each end. One comes straight in to its slip and
//!   leaves the other way, straight out, without turning: it sails every other leg astern.
//! - **Large boats** gather way, turn and slow down more gently than small ones ([`Handling`]).
//! - **Apart.** Each route's `start_s` and `layover_s` are chosen so that no two boats ever meet.
//!
//! `tools/bakers/bake_ferries.py`, `bake_double_enders.py` and `bake_world_ferries.py` write the
//! tables; those times come from the test `rewrite_the_ferry_times`.

use bevy_math::DVec2;

use super::rounds::{Pose, Round};
use super::{Hull, Vessel, Water, parse_year, shipped_vessels};
use crate::deep_time::YearsBp;
use crate::geo::{GeoDir, geo_to_latlon, geo_to_render, latlon_to_geo};
use crate::region::grid::RegionSpec;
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

/// What holds a double-ender in its place: racks of piles either side of it, and a hinged bridge
/// from the shore to its bow.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
pub struct Slip {
    /// The water between the racks (m).
    pub clear_m: f64,
    /// How far (m) the racks reach out past the bow.
    pub racks_m: f64,
    pub bridge_m: f64,
}

impl Slip {
    /// How much farther (m) apart the racks stand at their outer end, each.
    const FLARE_M: f64 = 0.9;

    /// The faces of its two racks, from beside the bow outward: how far (m) along the way out and to
    /// the side of it each corner is.
    pub fn racks(&self) -> [[DVec2; 3]; 2] {
        [-1.0, 1.0].map(|side| {
            let half = self.clear_m / 2.0;
            [
                DVec2::new(0.0, side * half),
                DVec2::new(self.racks_m * 0.7, side * half),
                DVec2::new(self.racks_m, side * (half + Self::FLARE_M)),
            ]
        })
    }
}

/// How a ferry house is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HouseLook {
    /// An open shed.
    Shed,
    /// Boarded, with a gable and a bell tower.
    Timber,
    /// Large, clad in sheet metal, with an arch over each slip.
    Terminal,
}

/// The building over the shore end of a landing's slips.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct House {
    #[serde(deserialize_with = "place")]
    pub at: GeoDir,
    /// The way out over the water that it faces (degrees clockwise from north).
    pub heading_deg: f64,
    /// Its width along the shore and its depth (m).
    pub size_m: [f64; 2],
    pub look: HouseLook,
}

/// Where a boat puts its bow.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Berth {
    pub id: String,
    #[serde(deserialize_with = "place")]
    pub bow: GeoDir,
    /// The way it heads there (degrees clockwise from north).
    pub heading_deg: f64,
    #[serde(default)]
    pub slip: Option<Slip>,
    /// How far (m) to starboard a boat moves off before it goes ahead, and comes in from again: it
    /// lies along a quay here. Less than 0 to port.
    #[serde(default)]
    pub aside_m: Option<f64>,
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
    #[serde(default)]
    pub house: Option<House>,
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
    /// The first and last year it runs; `None` for as long as its operator does.
    #[serde(default, deserialize_with = "era")]
    pub era: Option<(YearsBp, YearsBp)>,
    /// Whether its boats sail either end first.
    #[serde(default)]
    pub double_ended: bool,
    /// The time from one of its boats to the next.
    pub headway_s: u32,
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

fn era<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Option<(YearsBp, YearsBp)>, D::Error> {
    let [first, last]: [String; 2] = serde::Deserialize::deserialize(from)?;
    let year = |text: &str| parse_year(text).ok_or_else(|| serde::de::Error::custom("era"));
    Ok(Some((year(&first)?, year(&last)?)))
}

/// The compiled-in ferry tables, parsed once, as one.
pub fn shipped_ferries() -> &'static Ferries {
    static DATA: std::sync::OnceLock<Ferries> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        let parsed = |text| serde_json::from_str::<Ferries>(text).expect("a shipped ferry table");
        let mut all = parsed(crate::packed::packed_text!("culture/ferries.json"));
        for more in [
            parsed(crate::packed::packed_text!("culture/double_enders.json")),
            parsed(crate::packed::packed_text!("culture/world_ferries.json")),
            parsed(crate::packed::packed_text!("culture/river_cruises.json")),
        ] {
            all.landings.extend(more.landings);
            all.routes.extend(more.routes);
        }
        all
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
        f64::from(self.headway_s)
    }

    /// The index into [`shipped_vessels`] of the boat that sails it at `age`; `None` if none does.
    pub fn vessel(&self, age: YearsBp) -> Option<usize> {
        let runs = self
            .era
            .is_none_or(|(first, last)| (last.0..=first.0).contains(&age.0));
        let sails = |v: &Vessel| {
            matches!(&v.water, Water::Ferries { networks } if networks.contains(&self.network))
                && v.in_era(age)
        };
        shipped_vessels().iter().position(sails).filter(|_| runs)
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

/// The ground under the ferry houses of the region of `spec` at its age, each as its centre, the unit
/// vector it faces along and its half sizes along and across that (m, region frame).
pub fn house_grounds(spec: &RegionSpec) -> Vec<[DVec2; 3]> {
    let basis = spec.frame().basis();
    let half_m = crate::region::REGION_SIZE_M / 2.0;
    let local = |at| {
        let (x, z) = basis.dir_to_local(geo_to_render(at))?;
        (x.abs().max(z.abs()) <= half_m).then_some(DVec2::new(x, z))
    };
    let table = shipped_ferries();
    let sailed = table
        .routes
        .iter()
        .filter(|r| r.vessel(spec.snapshot).is_some());
    let called: std::collections::HashSet<&str> = sailed
        .flat_map(|r| &r.calls)
        .map(|c| c.landing.as_str())
        .collect();
    let stands = table
        .landings
        .iter()
        .filter(|l| called.contains(l.id.as_str()));
    let grounds = stands.filter_map(|l| l.house.as_ref()).filter_map(|h| {
        let (at, out) = aligned(&local, h.at, h.heading_deg)?;
        let [width, depth] = h.size_m;
        Some([at, out, DVec2::new(depth, width) / 2.0])
    });
    grounds.collect()
}

/// Each boat waits this long (s) at a landing, at least.
const WAIT_S: f64 = 50.0;
/// It backs off its berth by this share of its length before it turns, clear of the piles beside
/// its slip, or a long ship by this far (m) and a tenth of its length: at this pace (m/s) on the
/// whole, but in no less than so long (s).
const BACK_OFF: f64 = 1.3;
const BACK_OFF_M: f64 = 60.0;
const BACK_OFF_MPS: f64 = 1.3;
const BACK_OFF_S: f64 = 26.0;

/// How far (m) a boat backs off its berth before it turns.
fn back_off_m(hull: &Hull) -> f64 {
    (hull.length_m * BACK_OFF).min(BACK_OFF_M + 0.1 * hull.length_m)
}

/// How a boat goes about its way.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Handling {
    /// The fastest it turns (rad/s), on the spot or on its way.
    turn_rad_s: f64,
    /// How fast it gathers way and loses it (m/s²).
    accel_mps2: f64,
    /// Nearing a berth it goes no faster than the first (m/s) and the second (1/s) times what is
    /// left.
    nearing: [f64; 2],
    /// It comes straight in to a berth from this far (m).
    run_in_m: f64,
    /// How far (m) right of the course it keeps in open water, and how far from its berths that
    /// begins and is whole.
    lane_m: f64,
    lane_from_m: [f64; 2],
    /// Its course is rounded over at most this far (m) each way.
    round_m: f64,
    /// The spacing (m) of its course's points.
    step_m: f64,
}

impl Handling {
    /// How a boat of up to this length (m) goes; a longer one is slower to turn and to stop, in
    /// step with its length.
    const NIMBLE_M: f64 = 26.0;

    fn of(hull: &Hull) -> Handling {
        let length_m = hull.length_m;
        let nimble = (Self::NIMBLE_M / length_m).min(1.0);
        let lane_begins_m = (1.3 * length_m).max(70.0);
        Handling {
            turn_rad_s: 0.11 * nimble,
            accel_mps2: 0.35 * nimble.sqrt(),
            nearing: [0.8, 0.12 * nimble],
            run_in_m: (1.2 * length_m).max(60.0),
            lane_m: (hull.beam_m / 2.0 + 4.0).max(9.0),
            lane_from_m: [lane_begins_m, lane_begins_m + 190.0],
            round_m: (2.2 * length_m).max(70.0),
            step_m: STEP_M * (length_m / 100.0).max(1.0),
        }
    }
}

/// The spacing (m) of the points of a course, for a boat of up to 100 m.
const STEP_M: f64 = 2.0;
/// A course is rounded over at most this share of the way left to its ends, so that it leaves and
/// arrives straight.
const ROUND_SHARE: f64 = 0.45;

/// The points of a course every `step_m` or so, both ends kept.
fn stepped(points: &[DVec2], step_m: f64) -> Vec<DVec2> {
    let length: f64 = points.windows(2).map(|w| w[0].distance(w[1])).sum();
    let steps = (length / step_m).ceil().max(2.0);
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

/// `points` with their bends rounded over up to `most` of them each way.
fn rounded(mut points: Vec<DVec2>, most: f64) -> Vec<DVec2> {
    let last = points.len() - 1;
    for _ in 0..3 {
        let mut sums = vec![DVec2::ZERO];
        for p in &points {
            sums.push(*sums.last().unwrap() + *p);
        }
        // The sum of the points before `t`, a part of the last one with it.
        let before = |t: f64| {
            let k = (t as usize).min(last);
            sums[k].lerp(sums[k + 1], t - k as f64)
        };
        points = (0..=last)
            .map(|k| {
                let left = k.min(last - k) as f64;
                let reach = (left * ROUND_SHARE).min(most / 1.7);
                let k = k as f64;
                (before(k + 1.0 + reach) - before(k - reach)) / (2.0 * reach + 1.0)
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

/// The course from `from` by `then` straight in to a boat's place `to`.
fn course(from: DVec2, then: &[DVec2], to: &Pose, goes: &Handling) -> Vec<DVec2> {
    let mut points = vec![from];
    points.extend(then);
    points.extend([to.at_m - to.heading * goes.run_in_m, to.at_m]);
    let step_m = goes.step_m;
    let middle = rounded(stepped(&points, step_m), goes.round_m / step_m);
    let last = middle.len() - 1;
    let [begins, whole] = goes.lane_from_m;
    // A short way never gets all the way over; it turns back gently halfway.
    let halfway = (last / 2) as f64 * step_m;
    let lane_m = goes.lane_m * ease((halfway - begins) / (whole - begins));
    let whole = whole.min(halfway).max(begins + step_m);
    let in_lane = (0..=last)
        .map(|k| {
            let left_m = k.min(last - k) as f64 * step_m;
            let right = along(&middle, k).perp();
            middle[k] + right * lane_m * ease((left_m - begins) / (whole - begins))
        })
        .collect::<Vec<_>>();
    stepped(&in_lane, step_m)
}

/// The time (s) at each point of `course`, from rest to rest at up to `speed_mps`.
fn timed(course: &[DVec2], speed_mps: f64, goes: &Handling) -> Vec<f64> {
    let last = course.len() - 1;
    let steps: Vec<f64> = course.windows(2).map(|w| w[0].distance(w[1])).collect();
    let mut left_m = 0.0;
    let mut speeds = vec![0.0; last + 1];
    for k in (1..last).rev() {
        left_m += steps[k];
        // Over a few points each way: the course is a broken line.
        let (a, b) = (k.saturating_sub(2), (k + 2).min(last));
        let bend = along(course, a).angle_to(along(course, b)).abs();
        let far = course[a].distance(course[b]).max(goes.step_m);
        speeds[k] = speed_mps
            .min(goes.turn_rad_s * far / bend.max(1e-9))
            .min(goes.nearing[0] + goes.nearing[1] * left_m)
            .min((speeds[k + 1] * speeds[k + 1] + 2.0 * goes.accel_mps2 * steps[k]).sqrt());
    }
    let mut times = vec![0.0];
    for k in 0..last {
        let gathered = (speeds[k] * speeds[k] + 2.0 * goes.accel_mps2 * steps[k]).sqrt();
        speeds[k + 1] = speeds[k + 1].min(gathered);
        let mean = (speeds[k] + speeds[k + 1]) / 2.0;
        times.push(times[k] + steps[k] / mean.max(0.1));
    }
    times
}

/// The pose each second of a boat that sails `course` from rest to rest and ends at `to`.
fn sailed(course: &[DVec2], to: Pose, speed_mps: f64, goes: &Handling) -> Vec<Pose> {
    let times = timed(course, speed_mps, goes);
    let mut k = 0;
    (0..times.last().unwrap().ceil() as usize)
        .map(|s| {
            let t = s as f64;
            while k + 2 < times.len() && times[k + 1] < t {
                k += 1;
            }
            let share = ((t - times[k]) / (times[k + 1] - times[k])).clamp(0.0, 1.0);
            Pose {
                at_m: course[k].lerp(course[k + 1], share),
                heading: along(course, k)
                    .lerp(along(course, k + 1), share)
                    .normalize_or(to.heading),
            }
        })
        .collect()
}

/// A double-ender's way from one slip to the next, each second from casting off: straight out, the
/// end that came in last now leading. Heads the way it goes.
fn crossing(from: Pose, then: &[DVec2], to: Pose, hull: &Hull, speed_mps: f64) -> Vec<Pose> {
    let goes = Handling::of(hull);
    let course = course(from.at_m, then, &to, &goes);
    sailed(&course, to, speed_mps, &goes)
}

/// A boat's way from one berth to the next, each second from casting off: it backs off and turns.
fn passage(from: Pose, then: &[DVec2], to: Pose, hull: &Hull, speed_mps: f64) -> Vec<Pose> {
    let goes = Handling::of(hull);
    let back_m = back_off_m(hull);
    let back_s = (back_m / BACK_OFF_MPS).max(BACK_OFF_S).round();
    let off = from.at_m - from.heading * back_m;
    let course = course(off, then, &to, &goes);
    let swing = from.heading.angle_to(along(&course, 0));
    let turn_s = (1.5 * swing.abs() / goes.turn_rad_s).max(1.0).ceil();
    let backing = (0..back_s as usize).map(|s| Pose {
        at_m: from.at_m - from.heading * back_m * ease(s as f64 / back_s),
        heading: from.heading,
    });
    let turning = (0..turn_s as usize).map(|s| Pose {
        at_m: off,
        heading: DVec2::from_angle(swing * ease(s as f64 / turn_s)).rotate(from.heading),
    });
    let sailing = sailed(&course, to, speed_mps, &goes);
    backing.chain(turning).chain(sailing).collect()
}

/// How fast (m/s) a boat moves sideways off a quay, on the whole.
const ASIDE_MPS: f64 = 0.4;

/// A boat's way from its place along one quay to its place along another, each second from casting
/// off: sideways off the first, by `then`, and sideways in to the second.
fn along_quays(
    [(from, off_m), (to, in_m)]: [(Pose, f64); 2],
    then: &[DVec2],
    hull: &Hull,
    speed_mps: f64,
) -> Vec<Pose> {
    let goes = Handling::of(hull);
    let clear = |at: Pose, aside_m: f64| Pose {
        at_m: at.at_m + at.heading.perp() * aside_m,
        ..at
    };
    let shift = |a: Pose, b: Pose| {
        let long_s = (a.at_m.distance(b.at_m) / ASIDE_MPS).ceil().max(1.0);
        (0..long_s as usize).map(move |s| Pose {
            at_m: a.at_m.lerp(b.at_m, ease(s as f64 / long_s)),
            ..a
        })
    };
    let (off, near) = (clear(from, off_m), clear(to, in_m));
    let course = course(off.at_m, then, &near, &goes);
    let swing = off.heading.angle_to(along(&course, 0));
    let turn_s = (1.5 * swing.abs() / goes.turn_rad_s).max(1.0).ceil();
    let turning = (0..turn_s as usize).map(|s| Pose {
        heading: DVec2::from_angle(swing * ease(s as f64 / turn_s)).rotate(off.heading),
        ..off
    });
    let sailing = sailed(&course, near, speed_mps, &goes);
    let leaving = shift(from, off).chain(turning);
    leaving.chain(sailing).chain(shift(near, to)).collect()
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
    let (berths, asides): (Vec<Pose>, Vec<Option<f64>>) = route
        .calls
        .iter()
        .map(|c| {
            let berth = ferries.berth(c)?;
            let (bow, heading) = aligned(&local, berth.bow, berth.heading_deg)?;
            let place = Pose {
                at_m: bow - heading * hull.length_m / 2.0,
                heading,
            };
            Some((place, berth.aside_m))
        })
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .unzip();
    let mut passages = Vec::new();
    for (k, call) in route.calls.iter().enumerate() {
        let then: Vec<DVec2> = call.then.iter().map(|p| local(*p)).collect::<Option<_>>()?;
        let next = (k + 1) % berths.len();
        let (from, to) = (berths[k], berths[next]);
        passages.push(match (asides[k], asides[next]) {
            (Some(off_m), Some(in_m)) => {
                along_quays([(from, off_m), (to, in_m)], &then, hull, speed_mps)
            }
            _ if route.double_ended => crossing(from, &then, to, hull, speed_mps),
            _ => passage(from, &then, to, hull, speed_mps),
        });
        checkpoint.checkpoint().await;
    }
    let sailing: usize = passages.iter().map(Vec::len).sum();
    let least = sailing as f64 + WAIT_S * berths.len() as f64;
    let headway_s = route.headway_s();
    let spare_s = ((least / headway_s).ceil() * headway_s - least).round();
    let layover_s = f64::from(route.layover_s).min(spare_s);
    let mut log = Vec::new();
    for (k, mut passage) in passages.into_iter().enumerate() {
        let mut berth = berths[k];
        if route.double_ended {
            // The same end leads on every other leg, out and back an even number.
            let turned = |pose: &mut Pose, turned: bool| {
                if turned {
                    pose.heading = -pose.heading;
                }
            };
            turned(&mut berth, k % 2 == 1);
            passage.iter_mut().for_each(|p| turned(p, k % 2 == 0));
        }
        let more = match k {
            0 => spare_s - layover_s,
            _ if k == berths.len() / 2 => layover_s,
            _ => 0.0,
        };
        log.extend(std::iter::repeat_n(berth, (WAIT_S + more) as usize));
        log.extend(passage);
    }
    Some(Round::logged(&log, f64::from(route.start_s)))
}

#[cfg(test)]
mod tests;
