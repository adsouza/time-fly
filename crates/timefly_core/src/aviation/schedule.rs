//! The field-wide scheduler. Each service day picks one flow direction for
//! the whole field, gives every turnaround a type and a runway that suits it,
//! then reserves arrival, rollout, turn-off, taxi-out and departure time on
//! the runway. Crossing runways never hold two aircraft at once, and close
//! parallels never hold two arrivals or two departures at once. Movements
//! that cannot fit in the operating day are dropped and counted. Everything
//! is keyed by world seed, site, stop, service day and sequence, so camera
//! motion and frame rate never change it.
use super::{Airport, Fleet, Model, Strip, Tier, Wake};
use crate::deep_time::CalendarYear;
use bevy_math::{DVec2, DVec3};
use std::{collections::BTreeMap, f64::consts::PI};

/// Virtual seconds in one service day: a representative 18-hour operating day.
pub const DAY: f64 = 64800.;
/// Quiet time at each end of a day, so the flow can turn round between days.
const MARGIN: f64 = 300.;
/// Distance before the threshold, and past the far end, that a movement holds the runway.
const BUFFER: f64 = 1000.;
/// Seconds between one reservation's end and the next one's start.
const SEPARATION: f64 = 5.;
/// Shortest stay on the stand.
const HOLD: f64 = 30.;
/// Lateral spacing below which parallel runways are dependent.
const DEPENDENT_PARALLEL: f64 = 760.;
/// How far past its ends a runway's path counts when testing for a crossing.
const CROSSING_REACH: f64 = 600.;
/// Climb or descent distance kept in the scene.
const VISIBLE: f64 = 12500.;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Relation {
    /// Wide parallels or separate paths: no constraint.
    Independent,
    /// Close parallels: never two arrivals, or two departures, at once.
    SameKind,
    /// Paths that cross, at these distances from each strip's `a` end. Only
    /// one aircraft at a time passes the intersection.
    Crossing { here: f64, there: f64 },
    /// The same runway: one movement at a time.
    All,
}
/// Where traffic on a strip turns off and parks, in the strip's operating frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stand {
    /// Distance from the operating threshold to the turn-off.
    pub turnoff: f64,
    /// +1 parks on the strip's +Z side, -1 on its -Z side.
    pub side: f64,
    pub radius: f64,
}
/// One aircraft's visit: it lands, parks beside the runway and leaves.
#[derive(Debug, Clone, PartialEq)]
pub struct Turnaround {
    pub id: i64,
    /// Index into the airport's strips.
    pub strip: usize,
    pub model: Model,
    /// Whether the strip is used from its far end.
    pub reversed: bool,
    /// Touchdown time.
    pub land: f64,
    /// Liftoff time.
    pub depart: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DaySchedule {
    pub day: i64,
    pub turnarounds: Vec<Turnaround>,
    /// Movements the day's count asks for.
    pub requested: u32,
    /// Movements dropped because the runways had no room in the day.
    pub shortfall: u32,
    /// Movements dropped because no active runway suits the drawn type, by type.
    pub suppressed: BTreeMap<Model, u32>,
    /// Movements dropped because the field has no fleet table.
    pub untyped: u32,
}
impl DaySchedule {
    pub fn movements(&self) -> u32 {
        2 * self.turnarounds.len() as u32
    }
}
#[derive(Clone, Debug)]
pub struct Flight {
    pub slot: i64,
    pub strip: usize,
    pub model: Model,
    pub position: DVec3,
    pub yaw: f64,
    pub pitch: f64,
    pub bank: f64,
    pub gear: f64,
    /// On its stand, engines off.
    pub parked: bool,
}

fn mix(mut h: u64, v: u64) -> u64 {
    h ^= v
        .wrapping_add(0x9e3779b97f4a7c15)
        .wrapping_add(h << 6)
        .wrapping_add(h >> 2);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d049bb133111eb);
    h ^ (h >> 31)
}
fn unit(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}
/// Where two strips' paths, each extended past its ends, cross: distances along each from its `a`.
fn intersection(a: &Strip, b: &Strip) -> Option<(f64, f64)> {
    let denom = a.dir.perp_dot(b.dir);
    if denom.abs() < 1e-6 {
        return None;
    }
    let w = b.a - a.a;
    let (u, v) = (w.perp_dot(b.dir) / denom, w.perp_dot(a.dir) / denom);
    let within = |x: f64, s: &Strip| x > -CROSSING_REACH && x < s.length + CROSSING_REACH;
    (within(u, a) && within(v, b)).then_some((u, v))
}

/// Timings of one movement on its runway, relative to touchdown or liftoff.
struct Timing {
    contact: f64,
    speed: f64,
    /// Rollout from touchdown to the turn-off, or take-off roll from the turn-off.
    roll: f64,
    taxi: f64,
}
/// Half the length of path around an intersection that a movement holds.
const CROSSING_HOLD: f64 = 110.;
impl Timing {
    /// When an arrival (relative to touchdown) or a departure (relative to
    /// liftoff) passes `x` metres from the operating threshold, if it does.
    fn passes(&self, arrival: bool, turnoff: f64, lift: f64, x: f64) -> Option<f64> {
        let c = self.contact;
        if arrival {
            if x <= c {
                Some(-(c - x) / self.speed)
            } else if x < turnoff {
                let f = ((x - c) / (turnoff - c)).min(1.);
                Some((1. - (1. - f).sqrt()) * self.roll)
            } else {
                None
            }
        } else if x <= turnoff {
            None
        } else if x <= lift {
            Some(-self.roll * (1. - ((x - turnoff) / (lift - turnoff)).sqrt()))
        } else {
            Some((x - lift) / self.speed)
        }
    }
    /// The time around passing `x` that a movement holds an intersection there.
    fn window(&self, arrival: bool, turnoff: f64, lift: f64, x: f64) -> Option<(f64, f64)> {
        let (lo, hi) = (x - CROSSING_HOLD, x + CROSSING_HOLD);
        let at = |p| self.passes(arrival, turnoff, lift, p);
        if arrival {
            // It turns off before reaching the intersection, or holds it until clear.
            if lo >= turnoff {
                return None;
            }
            Some((at(lo)?, at(hi).unwrap_or(self.roll + self.taxi / 2.)))
        } else {
            if hi <= turnoff {
                return None;
            }
            Some((at(lo).unwrap_or(-self.roll), at(hi)?))
        }
    }
    fn arrival(&self) -> (f64, f64) {
        (
            -(self.contact + BUFFER) / self.speed,
            self.roll + self.taxi / 2.,
        )
    }
    fn departure(&self) -> (f64, f64) {
        (
            -(self.roll + self.taxi / 2.),
            (self.contact + BUFFER) / self.speed,
        )
    }
}

#[derive(Clone)]
struct Landing {
    land: f64,
    at_stand: f64,
    /// The runway's release before this arrival, restored if its departure is dropped.
    release: f64,
    crossings: Vec<usize>,
}

/// The day's runway reservations as [`Airport::schedule`] books them. `held` is each runway's
/// whole occupancy by kind; `passing[r][q]` is when runway r's traffic holds its intersection
/// with runway q.
struct Bookings<'a> {
    airport: &'a Airport,
    day: i64,
    end: f64,
    reversed: Vec<bool>,
    per: Vec<Vec<(i64, Model)>>,
    held: Vec<[Vec<(f64, f64)>; 2]>,
    passing: Vec<Vec<Vec<(f64, f64)>>>,
    release: Vec<f64>,
    landed: Vec<Vec<Option<Landing>>>,
    out: DaySchedule,
}

/// The end of the reservation in `list` (sorted) that `a..b` would overlap within the
/// separation, plus the separation: when `a..b` may start instead.
fn clash(list: &[(f64, f64)], a: f64, b: f64) -> Option<f64> {
    let p = list.partition_point(|iv| iv.0 < b + SEPARATION);
    (p > 0 && list[p - 1].1 + SEPARATION > a).then(|| list[p - 1].1 + SEPARATION)
}

impl Bookings<'_> {
    /// Books one movement of runway `r`'s visit `v` at or after `nominal`.
    fn reserve(&mut self, nominal: f64, r: usize, v: usize, arrival: bool) {
        let a = self.airport;
        let (k, model) = self.per[r][v];
        let strip = a.runways[r];
        let rev = self.reversed[r];
        let timing = a.timing(strip, rev, model, arrival);
        let (s0, s1) = if arrival {
            timing.arrival()
        } else {
            timing.departure()
        };
        let windows = self.windows(r, &timing, arrival);
        let mut t = nominal.max(self.release[r] - s0);
        if !arrival {
            let Some(l) = &self.landed[r][v] else {
                return;
            };
            t = t.max(l.at_stand + HOLD + timing.roll + timing.taxi);
        }
        let kind = usize::from(!arrival);
        let t = self.earliest(t, r, kind, (s0, s1), &windows);
        // The last movements may run into half the quiet margin.
        if t + s1 > self.end + MARGIN / 2. {
            self.drop_visit(r, v, arrival);
            return;
        }
        self.held[r][kind].push((t + s0, t + s1));
        for &(q, (w0, w1)) in &windows {
            self.passing[r][q].push((t + w0, t + w1));
        }
        if arrival {
            self.landed[r][v] = Some(Landing {
                land: t,
                at_stand: t + timing.roll + timing.taxi,
                release: self.release[r],
                crossings: windows.iter().map(|w| w.0).collect(),
            });
        } else if let Some(l) = &self.landed[r][v] {
            self.out.turnarounds.push(Turnaround {
                id: self.day * 100_000 + k,
                strip,
                model,
                reversed: rev,
                land: l.land,
                depart: t,
            });
        }
        self.release[r] = t + s1 + SEPARATION;
    }

    /// When runway `r`'s traffic holds each runway it crosses, relative to the movement.
    fn windows(&self, r: usize, timing: &Timing, arrival: bool) -> Vec<(usize, (f64, f64))> {
        let a = self.airport;
        let rev = self.reversed[r];
        let s = &a.strips[a.runways[r]];
        let turnoff = a.stands[r][usize::from(rev)].turnoff;
        let lift = s.length - timing.contact;
        (0..a.runways.len())
            .filter_map(|q| match a.relation[r][q] {
                Relation::Crossing { here, .. } => {
                    let x = if rev { s.length - here } else { here };
                    timing.window(arrival, turnoff, lift, x).map(|w| (q, w))
                }
                _ => None,
            })
            .collect()
    }

    /// The earliest start from `t` at which the movement's `span` on runway `r` and its
    /// crossing `windows` clash with no booking.
    fn earliest(
        &self,
        mut t: f64,
        r: usize,
        kind: usize,
        (s0, s1): (f64, f64),
        windows: &[(usize, (f64, f64))],
    ) -> f64 {
        let relation = &self.airport.relation;
        loop {
            let mut bump = t;
            for q in 0..self.airport.runways.len() {
                let kinds: &[usize] = match relation[r][q] {
                    Relation::SameKind => std::slice::from_ref(&kind),
                    Relation::All => &[0, 1],
                    _ => &[],
                };
                for &kd in kinds {
                    if let Some(e) = clash(&self.held[q][kd], t + s0, t + s1) {
                        bump = bump.max(e - s0);
                    }
                }
            }
            for &(q, (w0, w1)) in windows {
                if let Some(e) = clash(&self.passing[q][r], t + w0, t + w1) {
                    bump = bump.max(e - w0);
                }
            }
            if bump <= t {
                return t;
            }
            t = bump;
        }
    }

    /// A movement past the day's end: counted short, and a departure frees the arrival it
    /// would have followed.
    fn drop_visit(&mut self, r: usize, v: usize, arrival: bool) {
        self.out.shortfall += 2;
        if let Some(l) = self.landed[r][v].take().filter(|_| !arrival) {
            self.held[r][0].pop();
            for q in l.crossings {
                self.passing[r][q].pop();
            }
            self.release[r] = l.release;
        }
    }
}

impl Airport {
    pub(super) fn new(
        key: &'static str,
        year: CalendarYear,
        daily: f64,
        tier: Tier,
        fleet: Fleet,
        strips: Vec<Strip>,
        seed: u64,
    ) -> Airport {
        let runways: Vec<usize> = (0..strips.len()).filter(|&i| strips[i].active).collect();
        let relation = runways
            .iter()
            .map(|&i| {
                runways
                    .iter()
                    .map(|&j| Self::relate(&strips[i], &strips[j], i == j))
                    .collect()
            })
            .collect();
        let radius = if year < CalendarYear(1950) { 22. } else { 43. };
        let stands = runways
            .iter()
            .map(|&i| [false, true].map(|rev| Self::place_stand(&strips, i, rev, radius)))
            .collect();
        Airport {
            key,
            year,
            daily,
            tier,
            fleet,
            strips,
            seed,
            runways,
            relation,
            stands,
        }
    }
    fn relate(a: &Strip, b: &Strip, same: bool) -> Relation {
        if same {
            return Relation::All;
        }
        if let Some((here, there)) = intersection(a, b) {
            return Relation::Crossing { here, there };
        }
        if a.dir.dot(b.dir).abs() > 15f64.to_radians().cos() {
            let lateral = (b.point(b.length / 2., 0.) - a.a).dot(a.dir.perp()).abs();
            let along = |p: DVec2| (p - a.a).dot(a.dir);
            let (u, v) = (along(b.a), along(b.point(b.length, 0.)));
            let overlap = u.min(v) < a.length + BUFFER && u.max(v) > -BUFFER;
            if lateral < DEPENDENT_PARALLEL && overlap {
                return Relation::SameKind;
            }
        }
        Relation::Independent
    }
    /// The turn-off and parking side nearest mid-runway whose taxi loop stays
    /// clear of every other strip.
    fn place_stand(strips: &[Strip], i: usize, reversed: bool, radius: f64) -> Stand {
        let s = &strips[i];
        let mut first = None;
        for fraction in [0.5, 0.42, 0.58, 0.35, 0.65] {
            for side in [1., -1.] {
                let stand = Stand {
                    turnoff: s.length * fraction,
                    side,
                    radius,
                };
                first.get_or_insert(stand);
                let x = if reversed {
                    s.length - stand.turnoff
                } else {
                    stand.turnoff
                };
                let centre = s.point(x, side * radius);
                let clear = strips
                    .iter()
                    .enumerate()
                    .all(|(j, o)| j == i || o.distance(centre) > radius + o.width / 2. + 40.);
                if clear {
                    return stand;
                }
            }
        }
        first.expect("stand candidates")
    }
    pub fn runways(&self) -> &[usize] {
        &self.runways
    }
    /// How the active strips at positions `i` and `j` of `runways()` constrain each other.
    pub fn relation(&self, i: usize, j: usize) -> Relation {
        self.relation[i][j]
    }
    fn position(&self, strip: usize) -> usize {
        self.runways
            .iter()
            .position(|&s| s == strip)
            .expect("an active strip")
    }
    pub fn stand(&self, strip: usize, reversed: bool) -> Stand {
        self.stands[self.position(strip)][usize::from(reversed)]
    }
    fn timing(&self, strip: usize, reversed: bool, model: Model, arrival: bool) -> Timing {
        let s = &self.strips[strip];
        let stand = self.stand(strip, reversed);
        let contact = s.length * 0.13;
        let speed = model.airframe().approach;
        let distance = if arrival {
            stand.turnoff - contact
        } else {
            s.length - contact - stand.turnoff
        };
        Timing {
            contact,
            speed,
            roll: 2. * distance / speed,
            taxi: PI * stand.radius
                / if self.year < CalendarYear(1950) {
                    5.
                } else {
                    8.
                },
        }
    }
    /// The runway time a turnaround holds: its arrival and its departure.
    pub fn occupancy(&self, t: &Turnaround) -> [(f64, f64); 2] {
        let (a0, a1) = self.timing(t.strip, t.reversed, t.model, true).arrival();
        let (d0, d1) = self.timing(t.strip, t.reversed, t.model, false).departure();
        [(t.land + a0, t.land + a1), (t.depart + d0, t.depart + d1)]
    }
    /// When a turnaround's arrival or departure holds the intersection with
    /// the active strip at position `q`, if their paths cross and it passes there.
    pub fn crossing_window(&self, t: &Turnaround, arrival: bool, q: usize) -> Option<(f64, f64)> {
        let r = self.position(t.strip);
        let Relation::Crossing { here, .. } = self.relation[r][q] else {
            return None;
        };
        let s = &self.strips[t.strip];
        let timing = self.timing(t.strip, t.reversed, t.model, arrival);
        let x = if t.reversed { s.length - here } else { here };
        let turnoff = self.stand(t.strip, t.reversed).turnoff;
        let (w0, w1) = timing.window(arrival, turnoff, s.length - timing.contact, x)?;
        let at = if arrival { t.land } else { t.depart };
        Some((at + w0, at + w1))
    }
    fn hash(&self, day: i64, salt: u64, index: u64) -> u64 {
        mix(mix(mix(self.seed, day as u64), salt), index)
    }
    fn turnarounds_before(&self, day: i64) -> i64 {
        (day as f64 * self.daily / 2.).floor() as i64
    }
    /// Whether the field flows from the far end of its primary strip that day.
    pub fn flow_reversed(&self, day: i64) -> bool {
        unit(self.hash(day, 1, 0)) < 0.5
    }
    pub fn schedule(&self, day: i64) -> DaySchedule {
        let count = self.turnarounds_before(day + 1) - self.turnarounds_before(day);
        let mut out = DaySchedule {
            day,
            requested: 2 * count.max(0) as u32,
            ..Default::default()
        };
        if self.runways.is_empty() || count <= 0 {
            return out;
        }
        let n = self.runways.len();
        let lead =
            self.strips[self.runways[0]].dir * if self.flow_reversed(day) { -1. } else { 1. };
        let per = self.assign(day, count, &mut out);
        let queue = self.queue(day, &per);
        let mut book = Bookings {
            airport: self,
            day,
            end: (day + 1) as f64 * DAY - MARGIN,
            reversed: self
                .runways
                .iter()
                .map(|&i| self.strips[i].dir.dot(lead) < -1e-9)
                .collect(),
            held: vec![[vec![], vec![]]; n],
            passing: vec![vec![vec![]; n]; n],
            release: vec![f64::MIN; n],
            landed: per.iter().map(|v| vec![None; v.len()]).collect(),
            per,
            out,
        };
        // Greedy reservations in nominal order, the same order every time.
        for (nominal, r, v, arrival) in queue {
            book.reserve(nominal, r, v, arrival);
        }
        let mut out = book.out;
        out.turnarounds.sort_by_key(|t| t.id);
        out
    }

    /// Draws each turnaround's type, then gives it the least used runway that suits it: each
    /// runway's turnarounds (index and type). Untyped and unsuited ones are counted in `out`.
    fn assign(&self, day: i64, count: i64, out: &mut DaySchedule) -> Vec<Vec<(i64, Model)>> {
        let n = self.runways.len();
        let mut per: Vec<Vec<(i64, Model)>> = vec![vec![]; n];
        for k in 0..count {
            let Some(model) = self.fleet.sample(unit(self.hash(day, 2, k as u64))) else {
                out.untyped += 2;
                continue;
            };
            let best = (0..n)
                .filter(|&r| {
                    let s = &self.strips[self.runways[r]];
                    model.in_service(self.year) && model.fits(s.length, s.surface)
                })
                .min_by_key(|&r| (per[r].len(), r));
            match best {
                Some(r) => per[r].push((k, model)),
                None => *out.suppressed.entry(model).or_default() += 2,
            }
        }
        per
    }

    /// Each runway's movements spread evenly over the day, arrival then departure: (nominal
    /// time, runway, visit, arrival) in nominal order.
    fn queue(&self, day: i64, per: &[Vec<(i64, Model)>]) -> Vec<(f64, usize, usize, bool)> {
        let start = day as f64 * DAY + MARGIN;
        let end = (day + 1) as f64 * DAY - MARGIN;
        let mut queue = vec![];
        for (r, visits) in per.iter().enumerate() {
            let spacing = (end - start) / (2 * visits.len()).max(1) as f64;
            let phase = unit(self.hash(day, 3, r as u64));
            for v in 0..visits.len() {
                for leg in 0..2 {
                    let j = 2 * v + leg;
                    queue.push((start + (j as f64 + phase) * spacing, r, v, leg == 0));
                }
            }
        }
        queue.sort_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then((a.1, a.2, !a.3).cmp(&(b.1, b.2, !b.3)))
        });
        queue
    }
    /// A deterministic type for a parked aircraft. Wide stands take heavy types where the fleet has them.
    pub fn parked(&self, index: u64, wide: bool) -> Option<Model> {
        let primary = self.strips.iter().find(|s| s.primary)?;
        let fits = |m: Model| m.in_service(self.year) && m.fits(primary.length, primary.surface);
        let pool = |want: Option<bool>| -> Vec<(Model, f64)> {
            self.fleet
                .weights
                .iter()
                .copied()
                .filter(|&(m, _)| {
                    fits(m) && want.is_none_or(|w| (m.airframe().wake >= Wake::Heavy) == w)
                })
                .collect()
        };
        let mut options = pool(Some(wide));
        if options.is_empty() {
            options = pool(None);
        }
        let total: f64 = options.iter().map(|o| o.1).sum();
        let u = unit(mix(self.seed, index ^ 0x5eed)) * total;
        let mut acc = 0.;
        for (m, w) in &options {
            acc += w;
            if u < acc {
                return Some(*m);
            }
        }
        options.last().map(|o| o.0)
    }
    /// Every aircraft in the air or on the ground at `seconds`, from the given days' schedules.
    pub fn flights(&self, days: &[&DaySchedule], seconds: f64) -> Vec<Flight> {
        days.iter()
            .flat_map(|d| d.turnarounds.iter())
            .filter_map(|t| self.pose(t, seconds))
            .collect()
    }
    /// Where a turnaround's aircraft is at `now`. No state depends on the camera.
    pub fn pose(&self, t: &Turnaround, now: f64) -> Option<Flight> {
        let s = &self.strips[t.strip];
        let stand = self.stand(t.strip, t.reversed);
        let arrive = self.timing(t.strip, t.reversed, t.model, true);
        let leave = self.timing(t.strip, t.reversed, t.model, false);
        let (v, c, r) = (arrive.speed, arrive.contact, stand.radius);
        let lift = s.length - c;
        let x;
        let (mut z, mut y) = (0., 0.);
        let (mut heading, mut pitch, mut bank, mut gear) = (0., 0., 0., 1.);
        let smooth = |q: f64| q * q * (3. - 2. * q);
        let parked_from = t.land + arrive.roll + arrive.taxi;
        let parked_to = t.depart - leave.roll - leave.taxi;
        if now < t.land {
            let d = (t.land - now) * v;
            if d > VISIBLE {
                return None;
            }
            x = c - d;
            y = d * 0.055 * (d / 160.).min(1.);
            pitch = 0.07 * ((now - t.land) / 4. + 1.).clamp(0., 1.);
            // Kai Tak's runway 13 approach curved in over Kowloon.
            if self.key == "KAI" && self.strips[t.strip].layout == CalendarYear(1991) && !t.reversed
            {
                let bend = ((d - 1100.) / 1800.).clamp(0., 1.);
                z = 0.8 * bend * ((d - 1100.).max(0.) - 900. * bend) * stand.side;
                heading = -(0.8 * bend).atan() * stand.side;
                bank = 0.34 * (bend * PI).sin();
            }
        } else if now <= t.land + arrive.roll {
            let q = (now - t.land) / arrive.roll;
            x = c + (stand.turnoff - c) * (2. * q - q * q);
            pitch = 0.07 * (1. - (now - t.land) / 3.).max(0.);
        } else if now < parked_from {
            // Turn off onto the stand beside the runway.
            heading = smooth((now - t.land - arrive.roll) / arrive.taxi) * PI;
            x = stand.turnoff + r * heading.sin();
            z = r * (1. - heading.cos());
        } else if now <= parked_to {
            x = stand.turnoff;
            z = 2. * r;
            heading = PI;
        } else if now < t.depart - leave.roll {
            // Loop back onto the runway, facing the direction of use.
            let theta = PI * (1. - smooth((now - parked_to) / leave.taxi));
            x = stand.turnoff - r * theta.sin();
            z = r * (1. - theta.cos());
            heading = -theta;
        } else if now <= t.depart {
            let q = (now - (t.depart - leave.roll)) / leave.roll;
            x = stand.turnoff + (lift - stand.turnoff) * q * q;
            pitch = 0.12 * (1. - (t.depart - now) / 3.).max(0.);
        } else {
            let d = (now - t.depart) * v;
            if d > VISIBLE {
                return None;
            }
            x = lift + d;
            y = d * 0.095 * (d / 160.).min(1.);
            pitch = 0.12;
            gear = (1. - y / 180.).clamp(0., 1.);
        }
        let along = if t.reversed { -1. } else { 1. };
        let p = s.point(if t.reversed { s.length - x } else { x }, stand.side * z);
        let h = s.dir * (along * heading.cos()) + s.dir.perp() * (stand.side * heading.sin());
        Some(Flight {
            parked: (parked_from..=parked_to).contains(&now),
            slot: t.id,
            strip: t.strip,
            model: t.model,
            position: DVec3::new(p.x, s.height + y, p.y),
            yaw: -h.y.atan2(h.x),
            pitch,
            bank,
            gear,
        })
    }
}
