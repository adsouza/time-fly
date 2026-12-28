//! A route as a region draws it (M5 plan D8, "In a region"): the region's drawn river traced
//! from where the continental route enters the region, so a boat stays on drawn water and clear
//! of the banks.
//!
//! The continental route runs between lattice nodes about 10 km apart, while the region relaxes
//! the river onto its valley floor and meanders it, so the drawn river can lie kilometres off the
//! route's chords. The shown grid keeps no flow directions (they are freed after upload), only
//! each river texel's distance inside its channel, the ribbon (`w/2 − |offset|`, largest on the
//! centreline). So [`trace`]:
//!
//! - **Seeds** at the route's first point inside the region: the river point with the widest
//!   ribbon within [`SEED_REACH_M`] (searched every [`SEED_STEP_M`]), the main stem there. Only
//!   a river's own readings count, here and when re-centring: not the strip the blend reads
//!   where a river meets wet ground that is no river ([`genuine`]).
//! - **Steps** along its heading by half the channel's half-width (within [`MIN_STEP_M`] and
//!   [`MAX_STEP_M`]), then re-centres across the heading on the ribbon's peak, searching
//!   1.5 half-widths either side, and turns its heading halfway toward the step it took.
//! - **Stops** where the channel narrows below `min_half_width_m` (so a hull's corners stay
//!   clear of the banks), where the water turns to standing water (the sea or a lake: the mouth),
//!   at the region's edge, more than [`MAX_DRIFT_M`] from the route (another river), or past the
//!   route's last point.
//! - **Smooths** the trace: resampled every [`RESAMPLE_M`] and averaged `[1, 2, 1] / 4`
//!   [`SMOOTH_PASSES`] times, ends held, so a hull turns smoothly.

use crate::work::Checkpoint;
use bevy_math::DVec2;

use crate::hydrology::params::RIBBON_NONE_M;
use crate::region::grid::RegionGrid;
use crate::terrain::blended_water;

/// The seed search's reach (m) about the route's first point in the region, and its step (m).
pub const SEED_REACH_M: f64 = 15_000.0;
pub const SEED_STEP_M: f64 = 150.0;
/// A river reading is checked this far (m, at most half its ribbon) to each side ([`genuine`]).
pub const GENUINE_REACH_M: f64 = 150.0;
/// [`trace_longest`] tries at most this many starts.
pub const TRACE_STARTS: usize = 8;
/// A trace step's bounds (m).
pub const MIN_STEP_M: f64 = 10.0;
pub const MAX_STEP_M: f64 = 150.0;
/// The trace stops more than this far (m) from the route's polyline.
pub const MAX_DRIFT_M: f64 = 25_000.0;
/// The smoothed path's spacing (m) and its smoothing passes.
pub const RESAMPLE_M: f64 = 20.0;
pub const SMOOTH_PASSES: usize = 4;
/// Samples either side of the heading when re-centring.
const ACROSS_SAMPLES: i32 = 12;
/// A trace never takes more steps than this.
const MAX_STEPS: usize = 40_000;

/// The drawn water at a point, as the trace reads it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum DrawnWater {
    /// Inside a river's channel: its ribbon (m, positive inside).
    River {
        ribbon_m: f32,
    },
    /// The sea or a lake.
    Standing,
    Dry,
}

/// The drawn water at region-local `p` ([`blended_water`]): a river where the ribbon is
/// non-negative and below half of [`RIBBON_NONE_M`] (which standing water and cells with no
/// river read), standing water where the water stands over the ground otherwise.
pub fn drawn_water_at(grid: &RegionGrid, p: DVec2) -> DrawnWater {
    let w = blended_water(grid, p.x, p.y);
    let none = (RIBBON_NONE_M / 2.0) as f32;
    if (0.0..none).contains(&w.ribbon_m) {
        DrawnWater::River {
            ribbon_m: w.ribbon_m,
        }
    } else if w.ribbon_m >= none && w.thickness_m > 0.0 {
        DrawnWater::Standing
    } else {
        DrawnWater::Dry
    }
}

/// The course is checked for a river this often (m) along it and across it ([`beside_river`]):
/// finer than a region's texels, so a river of any width is met.
const BESIDE_STEP_M: f64 = 100.0;

/// Whether the region draws a river within `reach_m` either side of `course` (region-local), even
/// one too narrow for a hull. A tidal reach has none: the Thames at London is standing water all
/// the way to the sea.
pub fn beside_river(grid: &RegionGrid, course: &[DVec2], reach_m: f64) -> bool {
    let across = (reach_m / BESIDE_STEP_M).ceil() as i32;
    course.windows(2).any(|w| {
        let leg = w[1] - w[0];
        let side = leg.normalize_or(DVec2::X).perp() * BESIDE_STEP_M;
        let n = (leg.length() / BESIDE_STEP_M).ceil().max(1.0) as usize;
        (0..=n).any(|k| {
            let at = w[0].lerp(w[1], k as f64 / n as f64);
            (-across..=across).any(|j| {
                let p = at + side * f64::from(j);
                f64::from(blended_water(grid, p.x, p.y).ribbon_m) < RIBBON_NONE_M / 2.0
            })
        })
    })
}

fn ribbon(w: DrawnWater) -> Option<f64> {
    match w {
        DrawnWater::River { ribbon_m } => Some(f64::from(ribbon_m)),
        _ => None,
    }
}

/// A traced path: region-local points every [`RESAMPLE_M`] or so, upstream first, with the
/// distance along at each and the channel's half-width there (its ribbon on the path).
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnPath {
    points: Vec<DVec2>,
    along_m: Vec<f64>,
    half_width_m: Vec<f64>,
}

impl DrawnPath {
    /// A path through `points` (at least two) with the channel's half-width at each.
    pub fn new(points: Vec<DVec2>, half_width_m: Vec<f64>) -> DrawnPath {
        assert!(points.len() >= 2 && half_width_m.len() == points.len());
        let mut along_m = vec![0.0];
        for w in points.windows(2) {
            along_m.push(along_m.last().unwrap() + (w[1] - w[0]).length());
        }
        DrawnPath {
            points,
            along_m,
            half_width_m,
        }
    }

    pub fn points(&self) -> &[DVec2] {
        &self.points
    }

    /// The channel's half-width at each point (m).
    pub fn half_width_m(&self) -> &[f64] {
        &self.half_width_m
    }

    pub fn length_m(&self) -> f64 {
        *self.along_m.last().expect("two points")
    }

    /// The point `s_m` along it (clamped) and its unit heading downstream.
    pub fn at(&self, s_m: f64) -> (DVec2, DVec2) {
        let s = s_m.clamp(0.0, self.length_m());
        let k = self
            .along_m
            .partition_point(|&a| a <= s)
            .clamp(1, self.points.len() - 1);
        let (a, b) = (self.along_m[k - 1], self.along_m[k]);
        let t = if b > a { (s - a) / (b - a) } else { 0.0 };
        let (p, q) = (self.points[k - 1], self.points[k]);
        (p.lerp(q, t), (q - p).normalize_or(DVec2::X))
    }
}

/// The ribbon at `p` when it is a river's own: half the ribbon (at most [`GENUINE_REACH_M`])
/// away on each of four sides the water is still a river, its ribbon at most that distance and
/// a half more. Where a river texel meets a wet texel that is no river (a lake, an oxbow, a
/// flooded floodplain), the blend carries the half-width toward [`RIBBON_NONE_M`] and reads a
/// "river" climbing to just under half of it in a strip along the join, wider than any channel
/// near it; the trace seeded there and climbed along it onto a side channel (the boat renders
/// of 2026-12-04: Nile, Mississippi). A channel's ribbon falls one metre per metre toward its
/// banks, which lie `r` from a reading of `r`; the strip's climbs several times faster, and
/// half a ribbon on reads standing water or dry ground.
fn genuine(sample: &impl Fn(DVec2) -> DrawnWater, p: DVec2) -> Option<f64> {
    let r = ribbon(sample(p))?;
    let d = (0.5 * r).min(GENUINE_REACH_M);
    [DVec2::X, DVec2::NEG_X, DVec2::Y, DVec2::NEG_Y]
        .iter()
        .all(|&u| ribbon(sample(p + u * d)).is_some_and(|q| q <= r + 1.5 * d))
        .then_some(r)
}

/// The ribbon's peak across `heading` at `at`, searching `half_m` either side: the best sample,
/// refined by a parabola through it and its neighbours. `None` with no river sample.
fn centre_across(
    sample: &impl Fn(DVec2) -> DrawnWater,
    at: DVec2,
    heading: DVec2,
    half_m: f64,
) -> Option<(DVec2, f64)> {
    let across = heading.perp();
    let h = half_m / f64::from(ACROSS_SAMPLES);
    let read: Vec<Option<f64>> = (-ACROSS_SAMPLES..=ACROSS_SAMPLES)
        .map(|k| genuine(sample, at + across * (h * f64::from(k))))
        .collect();
    let (best, r) = read
        .iter()
        .enumerate()
        .filter_map(|(i, r)| r.map(|r| (i, r)))
        // The nearest of equal peaks to the heading's line.
        .max_by(|a, b| {
            a.1.total_cmp(&b.1).then(
                (b.0 as i32 - ACROSS_SAMPLES)
                    .abs()
                    .cmp(&(a.0 as i32 - ACROSS_SAMPLES).abs()),
            )
        })?;
    let mut offset = best as f64 - f64::from(ACROSS_SAMPLES);
    if let (Some(Some(l)), Some(Some(rr))) = (
        best.checked_sub(1).map(|i| read[i]),
        read.get(best + 1).copied(),
    ) {
        let curve = l - 2.0 * r + rr;
        if curve < 0.0 {
            offset += (0.5 * (l - rr) / curve).clamp(-0.5, 0.5);
        }
    }
    let p = at + across * (h * offset);
    Some((p, genuine(sample, p).unwrap_or(r)))
}

/// The distance (m) from `p` to the polyline `line` and how far along it its nearest point is.
fn project(line: &[DVec2], p: DVec2) -> (f64, f64) {
    let mut best = (f64::INFINITY, 0.0);
    let mut along = 0.0;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let ab = b - a;
        let len = ab.length();
        let t = if len > 0.0 {
            ((p - a).dot(ab) / (len * len)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let d = (p - (a + ab * t)).length();
        if d < best.0 {
            best = (d, along + t * len);
        }
        along += len;
    }
    best
}

/// Traces the drawn river along `route` (region-local, upstream first, from its first point in
/// the region; at least two points) through `sample`, inside `inside`, keeping to channels at
/// least `min_half_width_m` wide on either side of the path (module docs). `None` when no river
/// lies near the route's first point or the trace is shorter than two steps.
pub fn trace(
    sample: impl Fn(DVec2) -> DrawnWater,
    route: &[DVec2],
    inside: impl Fn(DVec2) -> bool,
    min_half_width_m: f64,
) -> Option<DrawnPath> {
    futures_lite::future::block_on(trace_sliced(
        sample,
        route,
        inside,
        min_half_width_m,
        &mut (),
    ))
}

/// One river seed row or tracing step between frame-budget checks.
async fn trace_sliced(
    sample: impl Fn(DVec2) -> DrawnWater,
    route: &[DVec2],
    inside: impl Fn(DVec2) -> bool,
    min_half_width_m: f64,
    checkpoint: &mut impl Checkpoint,
) -> Option<DrawnPath> {
    assert!(route.len() >= 2, "a route needs two points");
    let route_len: f64 = route.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    // Seed: the widest river point near the route's first point.
    let n = (SEED_REACH_M / SEED_STEP_M) as i32;
    let mut seed: Option<(DVec2, f64)> = None;
    for j in -n..=n {
        checkpoint.checkpoint().await;
        for i in -n..=n {
            let d = DVec2::new(f64::from(i), f64::from(j)) * SEED_STEP_M;
            if d.length() > SEED_REACH_M {
                continue;
            }
            let p = route[0] + d;
            if ribbon(sample(p)).is_some_and(|r| seed.is_none_or(|(_, best)| r > best))
                && inside(p)
                && let Some(r) = genuine(&sample, p)
            {
                seed = Some((p, r));
            }
        }
    }
    let (p0, r0) = seed?;
    let mut heading = (route[1] - route[0]).normalize_or(DVec2::X);
    let (mut p, mut hw) = centre_across(&sample, p0, heading, (2.0 * r0).max(SEED_STEP_M))?;
    if hw < min_half_width_m {
        return None;
    }
    let mut raw = vec![p];
    let mut widths = vec![hw];
    let (mut furthest, mut walked) = (0.0f64, 0.0f64);
    for _ in 0..MAX_STEPS {
        checkpoint.checkpoint().await;
        let step = (0.5 * hw).clamp(MIN_STEP_M, MAX_STEP_M);
        let q = p + heading * step;
        let Some((c, w)) = centre_across(&sample, q, heading, (1.5 * hw).max(2.0 * MIN_STEP_M))
        else {
            break;
        };
        let (drift, along) = project(route, c);
        if w < min_half_width_m
            || !inside(c)
            || drift > MAX_DRIFT_M
            || along >= route_len
            || along < furthest - MAX_BACKTRACK_M
            || walked > MAX_WANDER * (c - raw[0]).length() + MAX_BACKTRACK_M
            || (c - p).length() < 0.25 * step
        {
            break;
        }
        furthest = furthest.max(along);
        walked += (c - p).length();
        heading = (heading + (c - p).normalize()).normalize_or(heading);
        p = c;
        hw = w;
        raw.push(p);
        widths.push(hw);
    }
    if raw.len() < 3 {
        return None;
    }
    let (points, widths) = resample_smoothed(&raw, &widths);
    let half_width_m = points
        .iter()
        .zip(&widths)
        .map(|(&p, &w)| ribbon(sample(p)).unwrap_or(0.0).min(w))
        .collect();
    Some(DrawnPath::new(points, half_width_m))
}

/// The longest of [`trace`]s started at up to [`TRACE_STARTS`] of `route`'s points inside the
/// region, spread evenly along it, each tracing the route from there on. A single trace from the
/// route's first point in the region could end within kilometres (a side channel, a stretch where
/// the drawn river lies more than [`SEED_REACH_M`] off the route's chords) and leave the river
/// through the middle of the region bare: the boat renders of 2026-12-05 found the Nile at Luxor,
/// the Yangtze at Anqing and the Mississippi at Memphis traced only near the region's edge.
pub fn trace_longest(
    sample: impl Fn(DVec2) -> DrawnWater,
    route: &[DVec2],
    inside: impl Fn(DVec2) -> bool,
    min_half_width_m: f64,
) -> Option<DrawnPath> {
    let starts: Vec<usize> = (0..route.len().saturating_sub(1))
        .filter(|&k| inside(route[k]))
        .collect();
    let stride = starts.len().div_ceil(TRACE_STARTS).max(1);
    starts
        .iter()
        .step_by(stride)
        .filter_map(|&k| trace(&sample, &route[k..], &inside, min_half_width_m))
        .max_by(|a, b| a.length_m().total_cmp(&b.length_m()))
}

/// A trace ends where it falls back this far (m) along its route from the furthest it reached:
/// it is circling (the Tigris quffa's trace ran 1,300 km through the marshes' channels in a
/// 300 km region, the sweep of 2026-12-05).
pub const MAX_BACKTRACK_M: f64 = 5_000.0;

/// A trace ends once it has walked this many times as far as it lies from its seed (plus
/// [`MAX_BACKTRACK_M`]): it is wandering back and forth across a marsh or braid. A meandering
/// river's sinuosity stays under it.
pub const MAX_WANDER: f64 = 3.0;

/// A traced stretch of river shorter than this (m) is no path ([`trace_all`]).
pub const MIN_RIVER_PATH_M: f64 = 2_000.0;

/// Every stretch of the drawn river along `route` (region-local, upstream first; at least two
/// points): a [`trace`] from each of `route`'s points inside the region that no path so far
/// covers, kept where it is at least [`MIN_RIVER_PATH_M`] long and mostly beside the stretches
/// already kept. A river's drawn channel breaks where it narrows under the hull or runs more
/// than [`SEED_REACH_M`] off the route's chords, and the longest trace alone ([`trace_longest`])
/// left the rest of the river bare: the region sweep of 2026-12-05 found the Thames drawn along
/// 6.5 of its 47 km by London, the Delaware 2.7 of 32 and the Indus 66 of 252.
pub fn trace_all(
    sample: impl Fn(DVec2) -> DrawnWater,
    route: &[DVec2],
    inside: impl Fn(DVec2) -> bool,
    min_half_width_m: f64,
) -> Vec<DrawnPath> {
    futures_lite::future::block_on(trace_all_sliced(
        sample,
        route,
        inside,
        min_half_width_m,
        &mut (),
    ))
}

/// The same river traces with cooperative checkpoints during the search.
pub async fn trace_all_sliced(
    sample: impl Fn(DVec2) -> DrawnWater,
    route: &[DVec2],
    inside: impl Fn(DVec2) -> bool,
    min_half_width_m: f64,
    checkpoint: &mut impl Checkpoint,
) -> Vec<DrawnPath> {
    let mut along = vec![0.0];
    for w in route.windows(2) {
        along.push(along.last().copied().unwrap_or(0.0) + (w[1] - w[0]).length());
    }
    let mut covered: Vec<(f64, f64)> = Vec::new();
    let mut paths = Vec::new();
    let is_covered =
        |covered: &[(f64, f64)], a: f64| covered.iter().any(|&(lo, hi)| (lo..=hi).contains(&a));
    for k in 0..route.len().saturating_sub(1) {
        if !inside(route[k]) || is_covered(&covered, along[k]) {
            continue;
        }
        let Some(path) =
            trace_sliced(&sample, &route[k..], &inside, min_half_width_m, checkpoint).await
        else {
            continue;
        };
        if path.length_m() < MIN_RIVER_PATH_M {
            continue;
        }
        let pts = path.points();
        let span: Vec<f64> = pts.iter().map(|&p| project(route, p).1).collect();
        let lo = span.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = span.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        // Mostly over a kept stretch: its seed found the same channel again.
        let over = span.iter().filter(|&&a| is_covered(&covered, a)).count();
        covered.push((lo.min(along[k]), hi.max(along[k])));
        if over * 2 > span.len() {
            continue;
        }
        paths.push(path);
    }
    paths
}

/// Its people are read every this often (m) along a path, and this far (m) either side of it.
pub const PEOPLE_STEP_M: f64 = 2_000.0;
pub const PEOPLE_REACH_M: f64 = 5_000.0;

/// The mean population density (people per km²) along `path`: `density` read every
/// [`PEOPLE_STEP_M`] along it, on it and [`PEOPLE_REACH_M`] and half that to either side, over the
/// readings it knows (`None` on water and where the land-use data says nothing). `None` when it
/// knows none. Feeds [`super::Vessel::count_among`].
pub fn people_along(path: &DrawnPath, density: impl Fn(DVec2) -> Option<f32>) -> Option<f32> {
    let n = (path.length_m() / PEOPLE_STEP_M).ceil().max(1.0) as usize;
    let (mut sum, mut count) = (0.0f64, 0u32);
    for k in 0..=n {
        let (p, heading) = path.at(path.length_m() * k as f64 / n as f64);
        for f in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            if let Some(d) = density(p + heading.perp() * (f * PEOPLE_REACH_M)) {
                sum += f64::from(d.max(0.0));
                count += 1;
            }
        }
    }
    (count > 0).then(|| (sum / f64::from(count)) as f32)
}

/// `raw` (at least two points) resampled every [`RESAMPLE_M`] or so along it and averaged
/// `[1, 2, 1] / 4` [`SMOOTH_PASSES`] times with the ends held, with `widths` (one per raw
/// point) interpolated at the resampled points before smoothing.
pub fn resample_smoothed(raw: &[DVec2], widths: &[f64]) -> (Vec<DVec2>, Vec<f64>) {
    assert!(raw.len() >= 2 && widths.len() == raw.len());
    let mut along = vec![0.0];
    for w in raw.windows(2) {
        along.push(along.last().unwrap() + (w[1] - w[0]).length());
    }
    let total = *along.last().unwrap();
    let count = ((total / RESAMPLE_M).ceil() as usize).max(2);
    let at = |s: f64| {
        let k = along.partition_point(|&a| a <= s).clamp(1, raw.len() - 1);
        let (a, b) = (along[k - 1], along[k]);
        let t = if b > a { (s - a) / (b - a) } else { 0.0 };
        (
            raw[k - 1].lerp(raw[k], t),
            widths[k - 1] + (widths[k] - widths[k - 1]) * t,
        )
    };
    let (mut points, widths): (Vec<DVec2>, Vec<f64>) = (0..=count)
        .map(|k| at(total * k as f64 / count as f64))
        .unzip();
    for _ in 0..SMOOTH_PASSES {
        let prev = points.clone();
        for k in 1..points.len() - 1 {
            points[k] = (prev[k - 1] + prev[k] * 2.0 + prev[k + 1]) * 0.25;
        }
    }
    (points, widths)
}
