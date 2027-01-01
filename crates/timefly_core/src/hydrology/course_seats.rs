//! Where a mapped course sits on the routing lattice, and the least it carries, for the rivers
//! the lattice alone gets wrong. Compiled in from `data/hydrology/course_seats.json`.
//!
//! A course takes the nodes nearest to it ([`super::today_rivers::RiverNodes`]). A node has one
//! receiver and one place, so two rivers that share one before they meet run together there, and
//! the smaller leaves its valley: the Þjórsá turned into the Tungnaá above Dynkur. A `seats` row
//! gives a stretch of a course its own nodes, each anchored at a stated point of its line, and may
//! say how high the water stands at one: a region cuts a river down to the lowest ground it has
//! passed, and where two meet, the other one comes down to that only if the pass knows it. A
//! `least` row gives a course its real flow where the climate leaves it too little to be a river.

use std::sync::OnceLock;

use serde::Deserialize;

use super::surveyed_reaches::locate;
use super::{CubeLattice, params::HYDRO_RECENT_N};
use crate::deep_time::YearsBp;
use crate::geo::{RenderDir, geo_to_render, latlon_to_geo};

const JSON: &str = include_str!("../../../../data/hydrology/course_seats.json");

/// How near (m) a course's line passes a row's points for the row to be its own: they are points
/// of the line, rounded.
const ON_COURSE_M: f64 = 30.0;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[allow(dead_code)]
    comment: String,
    courses: Vec<Row>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    #[allow(dead_code)]
    id: String,
    #[allow(dead_code)]
    why: String,
    #[serde(default)]
    seats: Vec<SeatRow>,
    least: Option<Least>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SeatRow {
    node: [f64; 2],
    at: [f64; 2],
    /// The water's level (m) there, where the node's own floor stands above it.
    level_m: Option<f32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Least {
    at: [f64; 2],
    m3s: f32,
    to_age_years: f64,
}

fn rows() -> &'static [Row] {
    static ROWS: OnceLock<Vec<Row>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let table: Table = serde_json::from_str(JSON).expect("the shipped course seats parse");
        table.courses
    })
}

/// A seat on a course: how far along it lies (its segment, and how far along that, 0 to 1), its
/// node, and the point of the line the node is anchored at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Seat {
    pub along: (usize, f64),
    pub node: u32,
    pub at: bevy_math::DVec3,
    pub level_m: Option<f32>,
}

/// Where `at` lies along the line `points`, if it is a point of it.
fn on_line(points: &[(f64, f64)], at: [f64; 2]) -> Option<(usize, f64)> {
    // Cheap first: nearly every course is nowhere near.
    let near = |p: &(f64, f64)| (p.0 - at[0]).abs() < 1.0 && (p.1 - at[1]).abs() < 2.0;
    if points.len() < 2 || !points.iter().any(near) {
        return None;
    }
    let (seg, t, off_m) = locate(points, (at[0], at[1]));
    (off_m <= ON_COURSE_M).then_some((seg, t))
}

/// The rows' seats on the course `points`, each row's in order. Only on the game's own lattice:
/// the seats name its nodes.
pub(super) fn seats_on(lattice: &CubeLattice, points: &[(f64, f64)]) -> Vec<Vec<Seat>> {
    if lattice.n != HYDRO_RECENT_N {
        return Vec::new();
    }
    let dir = |[lat, lon]: [f64; 2]| geo_to_render(latlon_to_geo(lat, lon)).0.normalize();
    let seat = |s: &SeatRow| {
        Some(Seat {
            along: on_line(points, s.at)?,
            node: lattice.nearest(RenderDir(dir(s.node))),
            at: dir(s.at),
            level_m: s.level_m,
        })
    };
    rows()
        .iter()
        .filter_map(|r| r.seats.iter().map(seat).collect::<Option<Vec<_>>>())
        .filter(|s| !s.is_empty() && s.is_sorted_by(|a, b| a.along < b.along))
        .collect()
}

/// The least the course `points` carries at `age` (m³/s; 0 where no row says).
pub(super) fn least_m3s(points: &[(f64, f64)], age: YearsBp) -> f32 {
    rows()
        .iter()
        .filter_map(|r| r.least.as_ref())
        .filter(|l| age.0 <= l.to_age_years && on_line(points, l.at).is_some())
        .map(|l| l.m3s)
        .fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hydrology::HydroGraph;
    use crate::hydrology::params::TODAY_RIVER_ANCHOR_MAX_SPACINGS;
    use crate::hydrology::today_rivers::{shipped_today_rivers, today_river_nodes};
    use crate::region::frame::EARTH_RADIUS_M;

    const LATTICE: CubeLattice = CubeLattice { n: HYDRO_RECENT_N };

    /// Each row with seats, and the shipped courses it seats.
    fn seated() -> Vec<(
        &'static str,
        Vec<&'static crate::hydrology::today_rivers::TodayRiver>,
    )> {
        let on = |r: &'static Row| {
            let own = shipped_today_rivers()
                .iter()
                .filter(|c| r.seats.iter().all(|s| on_line(&c.points, s.at).is_some()))
                .collect();
            (r.id.as_str(), own)
        };
        rows()
            .iter()
            .filter(|r| !r.seats.is_empty())
            .map(on)
            .collect()
    }

    #[test]
    fn every_row_finds_its_course() {
        for (id, courses) in seated() {
            assert!(
                !courses.is_empty(),
                "{id}: no course runs through its seats"
            );
        }
        for r in rows() {
            let Some(l) = &r.least else { continue };
            let n = shipped_today_rivers()
                .iter()
                .filter(|c| on_line(&c.points, l.at).is_some())
                .count();
            assert_eq!(n, 1, "{}", r.id);
        }
    }

    #[test]
    fn a_seated_course_runs_through_its_nodes_and_no_others() {
        for (id, courses) in seated() {
            for course in courses {
                let nodes = today_river_nodes(&LATTICE, course);
                for pair in nodes.windows(2) {
                    assert!(
                        LATTICE.neighbours(pair[0]).contains(&Some(pair[1])),
                        "{id}: {pair:?} are not neighbours"
                    );
                }
                for seats in seats_on(&LATTICE, &course.points) {
                    let want: Vec<u32> = seats.iter().map(|s| s.node).collect();
                    assert!(
                        nodes.windows(want.len()).any(|w| w == want),
                        "{id}: {want:?} in {nodes:?}"
                    );
                }
            }
        }
    }

    /// The pass pulls an anchor that lies further from its node toward it, off the course.
    #[test]
    fn a_seat_lies_within_reach_of_its_node() {
        let reach_m = TODAY_RIVER_ANCHOR_MAX_SPACINGS * LATTICE.mean_spacing_m();
        for course in shipped_today_rivers() {
            for s in seats_on(&LATTICE, &course.points).into_iter().flatten() {
                let off_m = LATTICE.dir(s.node).0.angle_between(s.at) * EARTH_RADIUS_M;
                assert!(off_m < reach_m, "{} {s:?}: {off_m} m", course.name);
            }
        }
    }

    /// The Tungnaá comes down to the Þjórsá's own level, and both rows say the same of their node.
    #[test]
    fn two_rivers_meet_at_one_level() {
        let stated: Vec<_> = rows()
            .iter()
            .filter(|r| ["thjorsa", "tungnaa"].contains(&r.id.as_str()))
            .map(|r| r.seats.last().map(|s| (s.node, s.at, s.level_m)))
            .collect();
        assert_eq!(stated.len(), 2);
        assert_eq!(stated[0], stated[1]);
        assert_eq!(stated[0].expect("a seat").2, Some(272.5));
        let h = shipped_today_rivers()
            .iter()
            .filter(|c| on_line(&c.points, [64.18516, -19.49837]).is_some());
        let levels = h.flat_map(|c| {
            let mut nodes = crate::hydrology::today_rivers::RiverNodes::new(&LATTICE, c);
            while !nodes.step(&LATTICE, u32::MAX).0 {}
            nodes.stated_levels(YearsBp(0.0).date()).into_values()
        });
        assert_eq!(levels.collect::<Vec<_>>(), [272.5, 272.5]);
    }

    #[test]
    fn a_flow_holds_only_as_far_back_as_its_falls() {
        let doubs = shipped_today_rivers()
            .iter()
            .find(|c| on_line(&c.points, [47.0874, 6.71391]).is_some())
            .expect("the Doubs");
        assert_eq!(least_m3s(&doubs.points, YearsBp(0.0)), 25.0);
        assert_eq!(least_m3s(&doubs.points, YearsBp(12_001.0)), 0.0);
        assert_eq!(least_m3s(&[(0.0, 0.0), (1.0, 1.0)], YearsBp(0.0)), 0.0);
    }
}
