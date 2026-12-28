//! Routes on standing water (M5 plan Task 20): coasts and sea lanes on the era's ocean, and
//! lake loops, continentally and as a region draws them.
//!
//! - **A lane's route** ([`lane_route`]): a coast's or sea lane's waypoints joined by great
//!   circles, a point every [`LANE_STEP_M`]. Every waypoint must be at sea, and the lane between
//!   them may cross land only in runs shorter than [`LAND_RUN_M`] (a cape or an island its chord
//!   clips, which the region steers around); a longer run refuses the lane.
//! - **A lake's route** ([`lake_route`]): its point, twice, when the point is on one of the era's
//!   lakes.
//! - **In a region, a lane** ([`lane_path`]) follows its route's chord where the drawn water is
//!   deep enough, and where it is not, stands off it (up to [`OFFSHORE_REACH_M`] either side):
//!   sampled every [`LANE_SAMPLE_M`] along and across, it takes the cheapest way through deep
//!   points that moves at most one sample across per sample along (at most 45° off the chord),
//!   paying for standing off and for each turn, so it eases out before a headland. Deep means standing water at least the draft plus [`SHOAL_MARGIN_M`] deep, with the same
//!   [`SHORE_CLEAR_M`] away on all four sides, so a hull keeps off the shore. Every unbroken run
//!   inside the region at least [`MIN_LANE_M`] long is a path ([`lane_paths`]), smoothed as a
//!   traced river is, so a port beside a short deep stretch still sees the lane pass.
//! - **In a region, a lake** ([`lake_path`]) is a loop about the deep point nearest the lake's
//!   point: in each of [`LOOP_RAYS`] directions out to [`LOOP_REACH_M`], a share of the way to the
//!   shore, halved until the whole smoothed loop is deep.

use crate::work::Checkpoint;
use bevy_math::{DVec2, DVec3};

use super::Water;
use super::drawn::{
    DrawnPath, DrawnWater, SEED_REACH_M, SEED_STEP_M, drawn_water_at, resample_smoothed,
};
use super::routes::{Route, RouteError, arc_m};
use crate::geo::{RenderDir, geo_to_render};
use crate::region::grid::RegionGrid;
use crate::terrain::blended_water;

/// A lane's route has a point this often (m).
pub const LANE_STEP_M: f64 = 5_000.0;
/// A lane may cross land between its waypoints in runs shorter than this (m).
pub const LAND_RUN_M: f64 = 25_000.0;
/// Standing water must be this much deeper than the draft (m).
pub const SHOAL_MARGIN_M: f64 = 1.0;
/// A deep point keeps this far (m) from shallow water on all four sides.
pub const SHORE_CLEAR_M: f64 = 100.0;
/// A lane is sampled this often (m) along its chord and across it.
pub const LANE_SAMPLE_M: f64 = 100.0;
/// A lane steps at most this far (m) either side of its chord.
pub const OFFSHORE_REACH_M: f64 = 4_000.0;
/// A lane's cost per sample for each sample it stands off its chord, and per step across: it
/// keeps near the chord, and goes straight where it can.
const OFF_CHORD_COST: f64 = 0.02;
const TURN_COST: f64 = 0.5;
/// A lane in a region shorter than this (m) draws no boats.
pub const MIN_LANE_M: f64 = 2_000.0;
/// The deep point nearest a lake's point is searched this far (m) about it, this often (m).
pub const LAKE_SEED_REACH_M: f64 = 15_000.0;
pub const LAKE_SEED_STEP_M: f64 = 150.0;
/// A lake loop's directions, its farthest reach (m) and the share of the way to the shore it
/// goes.
pub const LOOP_RAYS: usize = 48;
pub const LOOP_REACH_M: f64 = 2_500.0;
pub const LOOP_SHARE: f64 = 0.6;
/// A lake loop's rays step this often (m).
const LOOP_STEP_M: f64 = 50.0;
/// A lake loop's mean radius must be at least this (m).
const MIN_LOOP_M: f64 = 150.0;

/// Points along the great circle from `a` to `b` (unit), every `step_m` or less, `a` first and
/// `b` excluded.
fn great_circle(a: DVec3, b: DVec3, step_m: f64) -> impl Iterator<Item = DVec3> {
    let n = (arc_m(a, b) / step_m).ceil().max(1.0) as usize;
    let angle = a.angle_between(b);
    let s = angle.sin();
    (0..n).map(move |k| {
        let t = k as f64 / n as f64;
        if s < 1e-12 {
            a.lerp(b, t).normalize()
        } else {
            (a * ((1.0 - t) * angle).sin() + b * (t * angle).sin()) / s
        }
    })
}

/// A coast's or sea lane's route (module docs); `sea` says whether a direction is at sea.
pub fn lane_route(water: &Water, sea: impl Fn(RenderDir) -> bool) -> Result<Route, RouteError> {
    let (Water::Coast { points, .. } | Water::SeaLane { points, .. }) = water else {
        return Err(RouteError::NotALane);
    };
    if points.len() < 2 {
        return Err(RouteError::Empty);
    }
    let dirs: Vec<DVec3> = points.iter().map(|p| geo_to_render(*p).0).collect();
    let mut line: Vec<DVec3> = dirs
        .windows(2)
        .flat_map(|w| great_circle(w[0], w[1], LANE_STEP_M))
        .collect();
    line.push(*dirs.last().expect("two points"));
    let mut along = 0.0;
    // The distance along at the last point at sea.
    let mut last_sea = 0.0;
    for (k, &p) in line.iter().enumerate() {
        if k > 0 {
            along += arc_m(line[k - 1], p);
        }
        if sea(RenderDir(p)) {
            last_sea = along;
        } else if along - last_sea >= LAND_RUN_M {
            return Err(RouteError::OnLand {
                at_km: last_sea / 1e3,
            });
        }
    }
    if along - last_sea > 0.0 {
        return Err(RouteError::OnLand {
            at_km: last_sea / 1e3,
        });
    }
    Ok(Route::new(line, true))
}

/// A lake's route (module docs); `lake` says whether a direction is on one of the era's lakes.
pub fn lake_route(water: &Water, lake: impl Fn(RenderDir) -> bool) -> Result<Route, RouteError> {
    let Water::Lake { at, .. } = water else {
        return Err(RouteError::NotALake);
    };
    let at = geo_to_render(*at);
    if !lake(at) {
        return Err(RouteError::NoLake);
    }
    Ok(Route::new(vec![at.0, at.0], false))
}

/// The depth (m) of the region's drawn standing water at region-local `p`, `None` off it.
pub fn standing_depth_at(grid: &RegionGrid, p: DVec2) -> Option<f64> {
    match drawn_water_at(grid, p) {
        DrawnWater::Standing => Some(f64::from(blended_water(grid, p.x, p.y).thickness_m)),
        _ => None,
    }
}

/// Tidal water stands within this (m) of the sea's level, 0 m.
const TIDAL_LEVEL_M: f32 = 0.5;

/// Whether region-local `p` is on tidal water: standing at the sea's level, as an estuary does
/// and a lake inland does not.
pub fn is_tidal(grid: &RegionGrid, p: DVec2) -> bool {
    drawn_water_at(grid, p) == DrawnWater::Standing
        && blended_water(grid, p.x, p.y).level_m.abs() <= TIDAL_LEVEL_M
}

/// Whether the tide reaches region-local `port`: tidal water lies as near as a river is sought
/// about a route's first point ([`SEED_REACH_M`]).
pub fn tide_reaches(grid: &RegionGrid, port: DVec2) -> bool {
    let n = (SEED_REACH_M / SEED_STEP_M) as i32;
    (-n..=n).any(|j| {
        (-n..=n).any(|i| {
            let d = DVec2::new(f64::from(i), f64::from(j)) * SEED_STEP_M;
            d.length() <= SEED_REACH_M && is_tidal(grid, port + d)
        })
    })
}

/// Whether `p` is deep enough (`need_m`) and inside.
fn deep(depth: &impl Fn(DVec2) -> Option<f64>, p: DVec2, need_m: f64) -> bool {
    depth(p).is_some_and(|d| d >= need_m)
}

/// Whether `p` and the points [`SHORE_CLEAR_M`] from it on four sides are deep enough.
fn clear(depth: &impl Fn(DVec2) -> Option<f64>, p: DVec2, need_m: f64) -> bool {
    deep(depth, p, need_m)
        && [DVec2::X, DVec2::NEG_X, DVec2::Y, DVec2::NEG_Y]
            .iter()
            .all(|&d| deep(depth, p + d * SHORE_CLEAR_M, need_m))
}

/// `line` (at least two points) resampled every `step_m`, with the unit heading at each.
fn resampled(line: &[DVec2], step_m: f64) -> Vec<(DVec2, DVec2)> {
    let mut out = Vec::new();
    let mut carry = 0.0;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = a.distance(b);
        if len <= 0.0 {
            continue;
        }
        let heading = (b - a) / len;
        let mut s = carry;
        while s < len {
            out.push((a + heading * s, heading));
            s += step_m;
        }
        carry = s - len;
    }
    out
}

/// The path's length (m).
fn length_m(points: &[DVec2]) -> f64 {
    points.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// Smooths `raw` (module docs) and keeps it up to its first point that is not deep enough.
fn smoothed_path(
    depth: &impl Fn(DVec2) -> Option<f64>,
    raw: &[DVec2],
    need_m: f64,
) -> Option<Vec<DVec2>> {
    if raw.len() < 2 {
        return None;
    }
    let (mut points, _) = resample_smoothed(raw, &vec![SHORE_CLEAR_M; raw.len()]);
    if let Some(k) = points.iter().position(|&p| !deep(depth, p, need_m)) {
        points.truncate(k);
    }
    (points.len() >= 2).then_some(points)
}

/// The longest of [`lane_paths`]. `None` when no run of at least [`MIN_LANE_M`] is deep.
pub fn lane_path(
    depth: impl Fn(DVec2) -> Option<f64>,
    route: &[DVec2],
    inside: impl Fn(DVec2) -> bool,
    need_m: f64,
) -> Option<DrawnPath> {
    lane_paths(depth, route, inside, need_m)
        .into_iter()
        .max_by(|a, b| a.length_m().total_cmp(&b.length_m()))
}

/// The lane `route` (region-local) as the region's drawn water carries a hull needing `need_m`
/// of depth (module docs), one path per deep run of at least [`MIN_LANE_M`], in order along the
/// route; `depth` is [`standing_depth_at`] on the shown grid.
pub fn lane_paths(
    depth: impl Fn(DVec2) -> Option<f64>,
    route: &[DVec2],
    inside: impl Fn(DVec2) -> bool,
    need_m: f64,
) -> Vec<DrawnPath> {
    futures_lite::future::block_on(lane_paths_sliced(depth, route, inside, need_m, &mut ()))
}

/// Resumes at the same cross-section, keeping the full lane optimization across frames.
pub async fn lane_paths_sliced(
    depth: impl Fn(DVec2) -> Option<f64>,
    route: &[DVec2],
    inside: impl Fn(DVec2) -> bool,
    need_m: f64,
    checkpoint: &mut impl Checkpoint,
) -> Vec<DrawnPath> {
    if route.len() < 2 {
        return Vec::new();
    }
    let reach = (OFFSHORE_REACH_M / LANE_SAMPLE_M) as i32;
    let offsets: Vec<f64> = (-reach..=reach)
        .map(|j| f64::from(j) * LANE_SAMPLE_M)
        .collect();
    let samples = resampled(route, LANE_SAMPLE_M);
    let point = |k: usize, j: usize| {
        let (q, heading) = samples[k];
        q + heading.perp() * offsets[j]
    };
    // The cost of standing `o` off the chord for a sample, and of a step across.
    let off_cost = |o: f64| OFF_CHORD_COST * o.abs() / LANE_SAMPLE_M;
    // Each run: the cheapest offsets through its samples (a Viterbi pass): each sample moves at
    // most one offset across from the last, onto a clear point.
    let mut runs: Vec<Vec<DVec2>> = Vec::new();
    let mut close = |back: &[Vec<i8>], cost: &[f64], end: usize| {
        let Some(mut j) = (0..cost.len())
            .filter(|&j| cost[j].is_finite())
            .min_by(|&a, &b| cost[a].total_cmp(&cost[b]))
        else {
            return;
        };
        let start = end + 1 - back.len();
        let mut run = Vec::with_capacity(back.len());
        for (k, from) in back.iter().enumerate().rev() {
            run.push(point(start + k, j));
            j = (j as i32 + i32::from(from[j])) as usize;
        }
        run.reverse();
        runs.push(run);
    };
    let m = offsets.len();
    let mut cost = vec![f64::INFINITY; m];
    let mut back: Vec<Vec<i8>> = Vec::new();
    for k in 0..samples.len() {
        checkpoint.checkpoint().await;
        let open: Vec<bool> = (0..m)
            .map(|j| {
                let p = point(k, j);
                inside(p) && clear(&depth, p, need_m)
            })
            .collect();
        let mut next = vec![f64::INFINITY; m];
        let mut from = vec![0i8; m];
        if !back.is_empty() {
            for j in (0..m).filter(|&j| open[j]) {
                for dj in -1i32..=1 {
                    let i = j as i32 + dj;
                    if !(0..m as i32).contains(&i) || !cost[i as usize].is_finite() {
                        continue;
                    }
                    let c = cost[i as usize]
                        + off_cost(offsets[j])
                        + if dj == 0 { 0.0 } else { TURN_COST };
                    if c < next[j] {
                        next[j] = c;
                        from[j] = dj as i8;
                    }
                }
            }
        }
        if next.iter().all(|c| !c.is_finite()) {
            if !back.is_empty() {
                close(&back, &cost, k - 1);
                back.clear();
            }
            for j in (0..m).filter(|&j| open[j]) {
                next[j] = off_cost(offsets[j]);
            }
            if next.iter().all(|c| !c.is_finite()) {
                cost = next;
                continue;
            }
        }
        cost = next;
        back.push(from);
    }
    if !back.is_empty() {
        close(&back, &cost, samples.len() - 1);
    }
    runs.into_iter()
        .filter(|run| length_m(run) >= MIN_LANE_M)
        .filter_map(|run| smoothed_path(&depth, &run, need_m))
        .filter(|points| length_m(points) >= MIN_LANE_M)
        .map(|points| {
            let widths = vec![SHORE_CLEAR_M; points.len()];
            DrawnPath::new(points, widths)
        })
        .collect()
}

/// The lake loop about region-local `at` for a hull needing `need_m` of depth (module docs).
/// `None` when no deep water lies within [`LAKE_SEED_REACH_M`] of it or the loop is too small.
pub fn lake_path(
    depth: impl Fn(DVec2) -> Option<f64>,
    at: DVec2,
    inside: impl Fn(DVec2) -> bool,
    need_m: f64,
) -> Option<DrawnPath> {
    futures_lite::future::block_on(lake_path_sliced(depth, at, inside, need_m, &mut ()))
}

/// Resumes the search for a deep lake seed between rows.
pub async fn lake_path_sliced(
    depth: impl Fn(DVec2) -> Option<f64>,
    at: DVec2,
    inside: impl Fn(DVec2) -> bool,
    need_m: f64,
    checkpoint: &mut impl Checkpoint,
) -> Option<DrawnPath> {
    let n = (LAKE_SEED_REACH_M / LAKE_SEED_STEP_M) as i32;
    let mut seed: Option<(DVec2, f64)> = None;
    for j in -n..=n {
        checkpoint.checkpoint().await;
        for i in -n..=n {
            let d = DVec2::new(f64::from(i), f64::from(j)) * LAKE_SEED_STEP_M;
            let r = d.length();
            if r > LAKE_SEED_REACH_M || seed.is_some_and(|(_, best)| r >= best) {
                continue;
            }
            let p = at + d;
            if inside(p) && clear(&depth, p, need_m) {
                seed = Some((p, r));
            }
        }
    }
    let (centre, _) = seed?;
    let dirs: Vec<DVec2> = (0..LOOP_RAYS)
        .map(|k| DVec2::from_angle(std::f64::consts::TAU * k as f64 / LOOP_RAYS as f64))
        .collect();
    let reach: Vec<f64> = dirs
        .iter()
        .map(|&d| {
            let mut r = 0.0;
            while r + LOOP_STEP_M <= LOOP_REACH_M {
                let p = centre + d * (r + LOOP_STEP_M);
                if !(inside(p) && clear(&depth, p, need_m)) {
                    break;
                }
                r += LOOP_STEP_M;
            }
            r
        })
        .collect();
    let m = reach.len();
    let mut radii: Vec<f64> = (0..m)
        .map(|k| LOOP_SHARE * reach[(k + m - 1) % m].min(reach[k]).min(reach[(k + 1) % m]))
        .collect();
    for _ in 0..4 {
        if radii.iter().sum::<f64>() / m as f64 <= MIN_LOOP_M {
            return None;
        }
        let mut raw: Vec<DVec2> = dirs
            .iter()
            .zip(&radii)
            .map(|(&d, &r)| centre + d * r)
            .collect();
        raw.push(raw[0]);
        let (points, _) = resample_smoothed(&raw, &vec![SHORE_CLEAR_M; raw.len()]);
        if points.iter().all(|&p| deep(&depth, p, need_m)) {
            let widths = vec![SHORE_CLEAR_M; points.len()];
            return Some(DrawnPath::new(points, widths));
        }
        radii.iter_mut().for_each(|r| *r *= 0.5);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;

    fn lane(points: &[(f64, f64)]) -> Water {
        Water::SeaLane {
            name: "test".into(),
            points: points.iter().map(|&(a, b)| latlon_to_geo(a, b)).collect(),
        }
    }

    #[test]
    fn a_lane_route_steps_its_great_circles() {
        let w = lane(&[(0.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
        let r = lane_route(&w, |_| true).unwrap();
        // Two legs of about 111 km.
        assert!(
            (r.length_m() - 222_390.0).abs() < 1_000.0,
            "{}",
            r.length_m()
        );
        assert!(
            r.points()
                .windows(2)
                .all(|w| arc_m(w[0], w[1]) <= LANE_STEP_M + 1.0)
        );
        assert_eq!(
            *r.points().last().unwrap(),
            geo_to_render(latlon_to_geo(1.0, 1.0)).0
        );
    }

    #[test]
    fn a_lane_crosses_short_land_only() {
        let w = lane(&[(0.0, 0.0), (0.0, 2.0)]);
        // Land between 0.5° and 0.6° east: about 11 km.
        let cape = |d: RenderDir| {
            let lon = d.0.x.atan2(d.0.z).to_degrees();
            !(0.5..0.6).contains(&lon)
        };
        assert!(lane_route(&w, cape).is_ok());
        // Land between 0.5° and 1° east: about 55 km.
        let isthmus = |d: RenderDir| {
            let lon = d.0.x.atan2(d.0.z).to_degrees();
            !(0.5..1.0).contains(&lon)
        };
        let Err(RouteError::OnLand { at_km }) = lane_route(&w, isthmus) else {
            panic!("a 55 km isthmus refused")
        };
        assert!((50.0..56.0).contains(&at_km), "{at_km}");
        // The last waypoint on land.
        let shore = |d: RenderDir| d.0.x.atan2(d.0.z).to_degrees() < 1.99;
        assert!(matches!(
            lane_route(&w, shore),
            Err(RouteError::OnLand { .. })
        ));
    }

    #[test]
    fn a_lake_route_is_its_point() {
        let w = Water::Lake {
            lake: "test".into(),
            at: latlon_to_geo(10.0, 20.0),
        };
        let r = lake_route(&w, |_| true).unwrap();
        assert_eq!(r.length_m(), 0.0);
        assert_eq!(lake_route(&w, |_| false), Err(RouteError::NoLake));
        assert_eq!(
            lake_route(&lane(&[(0.0, 0.0), (0.0, 1.0)]), |_| true),
            Err(RouteError::NotALake)
        );
        assert_eq!(lane_route(&w, |_| true), Err(RouteError::NotALane));
    }

    /// A sea south of `z = 0` (10 m deep), with a headland: land where `z > -1500` for
    /// `|x| < 2000`.
    fn coast(p: DVec2) -> Option<f64> {
        let headland = p.x.abs() < 2_000.0 && p.y > -1_500.0;
        (p.y < 0.0 && !headland).then_some(10.0)
    }

    #[test]
    fn a_lane_steps_offshore_round_a_headland() {
        let route = [DVec2::new(-10_000.0, -500.0), DVec2::new(10_000.0, -500.0)];
        let path = lane_path(coast, &route, |_| true, 3.0).expect("a path");
        assert!(path.length_m() > 19_000.0, "{}", path.length_m());
        for &p in path.points() {
            assert!(coast(p).is_some(), "{p} on land");
            if p.x.abs() < 1_500.0 {
                assert!(
                    p.y <= -1_500.0 - SHORE_CLEAR_M + 1.0,
                    "{p} too near the headland"
                );
            }
        }
        // Back near the chord away from the headland.
        assert!((path.points()[0].y + 500.0).abs() < 1.0);
        // Too deep a hull: no path.
        assert!(lane_path(coast, &route, |_| true, 11.0).is_none());
    }

    #[test]
    fn a_lane_keeps_its_longest_run() {
        // The chord crosses a 10 km wide strip of land (out of reach across) at x in [0, 10 km].
        let strait = |p: DVec2| (!(0.0..10_000.0).contains(&p.x)).then_some(20.0);
        let route = [DVec2::new(-5_000.0, 0.0), DVec2::new(30_000.0, 0.0)];
        let path = lane_path(strait, &route, |_| true, 3.0).expect("a path");
        assert!(path.points().iter().all(|p| p.x > 10_000.0));
        assert!(path.length_m() > 19_000.0);
        // Both stretches are paths, the 5 km one before the land too: a port beside it sees
        // the lane pass.
        let paths = lane_paths(strait, &route, |_| true, 3.0);
        assert_eq!(paths.len(), 2);
        assert!(paths[0].points().iter().all(|p| p.x < 0.0));
        assert!(paths[1].points().iter().all(|p| p.x > 10_000.0));
        // A stretch under MIN_LANE_M is no path.
        let short = [DVec2::new(-1_000.0, 0.0), DVec2::new(30_000.0, 0.0)];
        assert_eq!(lane_paths(strait, &short, |_| true, 3.0).len(), 1);
    }

    #[test]
    fn a_lake_loop_keeps_to_the_lake() {
        // A round lake 1.2 km across about (5 km, 0), 8 m deep.
        let centre = DVec2::new(5_000.0, 0.0);
        let lake = |p: DVec2| (p.distance(centre) < 600.0).then_some(8.0);
        let path = lake_path(lake, DVec2::new(4_000.0, 0.0), |_| true, 2.0).expect("a loop");
        assert!(path.points().iter().all(|&p| lake(p).is_some()));
        assert!(path.length_m() > 1_000.0, "{}", path.length_m());
        let first = path.points()[0];
        assert!(first.distance(*path.points().last().unwrap()) < 1.0);
        // A pond too small for a loop.
        let pond = |p: DVec2| (p.distance(centre) < 150.0).then_some(8.0);
        assert!(lake_path(pond, centre, |_| true, 2.0).is_none());
        // No lake near.
        assert!(lake_path(|_| None, centre, |_| true, 2.0).is_none());
    }
}
