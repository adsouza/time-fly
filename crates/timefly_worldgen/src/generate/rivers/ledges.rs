//! Where a listed falls ([`timefly_core::falls::made`]) breaks the river it lies on, so that the
//! river comes to its lip and leaves from its foot (module docs of [`super`], Ledges).

use bevy_math::DVec3;

use super::{PassPath, arc_distance};
use timefly_core::falls::made::{self, Brink};
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::hydrology::Down;
use timefly_core::region::frame::EARTH_RADIUS_M;

/// How near (m) a falls' brink a course passes that falls over it.
const ON_COURSE_M: f64 = 400.0;
/// How far (m) from a brink a course that passes it starts, at the most.
const NEAR_M: f64 = 60_000.0;
/// How steeply a river runs on from a foot, at the most: its next node may lie in a gorge far
/// under the pool (the Kaveri's, 60 m under Shivanasamudra's).
const RUN_OUT_GRADE: f64 = 0.015;
/// How many of the graph's segments up and down a river a ledge is felt: past them its own bed
/// has long been over the lip or under the foot.
const SEGMENTS: usize = 6;

/// One brink on a river.
#[derive(Clone, Debug)]
struct Ledge {
    river: u32,
    /// Its path length to the river's end (m).
    m: f64,
    lip_m: f64,
    foot_m: f64,
    /// The rivers it runs on into, nearest first.
    below: Vec<u32>,
}

/// The brinks on the rivers near a region.
#[derive(Clone, Debug, Default)]
pub(super) struct Ledges(Vec<Ledge>);

impl Ledges {
    /// The brinks that `courses` pass over, each a river's segment and its points, which lie at
    /// equal steps along it.
    pub(super) fn over(path: &PassPath, courses: &[(u32, &[DVec3])]) -> Self {
        let on = |brink: Brink| {
            let at = geo_to_render(latlon_to_geo(brink.lat, brink.lon)).0;
            let is_near = |(_, line): &(u32, &[DVec3])| {
                (line.first()).is_some_and(|p| p.distance(at) * EARTH_RADIUS_M < NEAR_M)
            };
            if !courses.iter().any(is_near) {
                return None;
            }
            let (_, river, t) = (courses.iter())
                .filter_map(|&(river, line)| {
                    let (off_m, t) = nearest_on(line, at)?;
                    (off_m < ON_COURSE_M).then_some((off_m, river, t))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))?;
            let down = |i: &u32| match path.node(*i).down {
                Down::River(j) => Some(j),
                _ => None,
            };
            Some(Ledge {
                river,
                m: path.m_down(river) + (1.0 - t) * path.len(river),
                lip_m: brink.lip_m,
                foot_m: brink.foot_m,
                below: std::iter::successors(down(&river), down)
                    .take(SEGMENTS)
                    .collect(),
            })
        };
        Self(made::brinks(path.hydro.age).filter_map(on).collect())
    }

    /// `bed` at `m` on `river`, whose water stands `under_m` below its bed, held over the lips
    /// downstream of it and under the feet upstream.
    pub(super) fn hold(&self, path: &PassPath, river: u32, m: f64, bed: f64, under_m: f64) -> f64 {
        self.0.iter().fold(bed, |bed, ledge| {
            if is_above(ledge, path, river, m) {
                bed.max(ledge.lip_m + under_m)
            } else if ledge.river == river || ledge.below.contains(&river) {
                let foot = ledge.foot_m + under_m;
                bed.clamp(foot - RUN_OUT_GRADE * (ledge.m - m).max(0.0), foot)
            } else {
                bed
            }
        })
    }
}

/// Whether the river at `m` on `river` still has the ledge before it.
fn is_above(ledge: &Ledge, path: &PassPath, river: u32, m: f64) -> bool {
    if ledge.river == river {
        return m >= ledge.m;
    }
    let mut at = river;
    for _ in 0..SEGMENTS {
        match path.node(at).down {
            Down::River(j) if j == ledge.river => return true,
            Down::River(j) => at = j,
            _ => return false,
        }
    }
    false
}

/// How far (m) `at` lies from a course, and how far along its steps that is (0 to 1).
fn nearest_on(course: &[DVec3], at: DVec3) -> Option<(f64, f64)> {
    let steps = course.len().checked_sub(1)? as f64;
    let near = course.windows(2).enumerate().map(|(k, w)| {
        let (off_m, t, _) = arc_distance(at, w[0], w[1]);
        (off_m, (k as f64 + t) / steps)
    });
    near.min_by(|a, b| a.0.total_cmp(&b.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_place_on_a_course_counts_its_steps() {
        let at = |east: f64, north: f64| geo_to_render(latlon_to_geo(north, east)).0;
        let line = [at(0.0, 0.0), at(0.1, 0.0), at(0.1, 0.1)];
        let (off_m, t) = nearest_on(&line, at(0.101, 0.05)).expect("a line");
        assert!((off_m - 111.0).abs() < 2.0, "{off_m}");
        assert!((t - 0.75).abs() < 0.01, "{t}");
        assert!(nearest_on(&line[..1], line[0]).is_none());
    }
}
