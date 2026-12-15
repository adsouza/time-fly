//! Course lines: the era's mapped courses between two of their anchors, for the regions' rivers.
//!
//! **Why.** A river node on one of today's burnt courses relaxes to its *anchor*, the nearest
//! point on its course ([`super::EraHydrology::anchor`]). Between two such nodes, 10 km apart,
//! the region drew the river across a corridor around the great circle between the anchors
//! ([`crate::worldgen::generate::rivers`]). A meandering valley strays further than that from
//! the chord, so the river left it and ran over the hills beside it: the Ohio below Portsmouth
//! (38.67 N, 83.56 W) stood 80 m over its own level once the pass seated it on the valley floor
//! ([`super::course_floor`]).
//!
//! **The rule.** Two points lie on a course when each is within [`ON_LINE_M`] of one of its
//! polyline's segments. The course line between them is the polyline from the first to the
//! second, the second downstream (later in the polyline). Of several such lines (a course that
//! passes twice, two courses that share a stretch), the shortest wins, ties to the earlier
//! course in the table. A line longer than [`MAX_SINUOSITY`] times the great circle between the
//! points is refused: that is a course looping back past itself, not one valley.
//!
//! **The era's courses.** The lines are the courses the pass burns at the region's age
//! ([`era_courses`]): today's, each with the era's detour, then the era's whole past courses
//! (2026-12-04: the old Ravi by Harappa and the Hakra by Ganweriwala, on no line of today's,
//! were drawn through the ±C corridor around each 10 km chord, as straight runs meeting in
//! sharp bends).

use std::collections::HashMap;
use std::sync::OnceLock;

use bevy_math::DVec3;

use super::today_rivers::{TodayRiver, era_courses, shipped_past_rivers, shipped_today_rivers};
use crate::deep_time::YearsBp;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::frame::EARTH_RADIUS_M;

/// A point this close (m) to a course's polyline lies on it: anchors are computed on it, so
/// only rounding separates them.
pub const ON_LINE_M: f64 = 5.0;
/// The longest course line accepted, as a multiple of the great circle between its ends.
pub const MAX_SINUOSITY: f64 = 3.0;
/// The bins' side (degrees of latitude and longitude).
const BIN_DEG: f64 = 0.25;
/// How far (degrees) a segment's bins reach past its ends' box: a great circle bows poleward
/// of the box between its ends, by about 0.002° over the table's longest segment (80 km).
const BIN_MARGIN_DEG: f64 = 0.01;

/// Today's courses as unit directions, binned by segment for lookups near a point.
pub struct CourseLines {
    lines: Vec<Vec<DVec3>>,
    /// `(lat bin, lon bin)` → `(course, segment)` pairs whose segment may pass through it.
    bins: HashMap<(i32, i32), Vec<(u32, u32)>>,
}

/// Where a point lies on a course: its segment and the arc (m) along it from its first point.
#[derive(Clone, Copy, Debug, PartialEq)]
struct OnLine {
    course: u32,
    seg: u32,
    along_m: f64,
}

fn bin_of(lat: f64, lon: f64) -> (i32, i32) {
    (
        (lat / BIN_DEG).floor() as i32,
        (lon / BIN_DEG).floor() as i32,
    )
}

/// The foot of `c` on the arc `a`–`b`, and the arc (radians) from `a` to it.
fn foot_on_arc(c: DVec3, a: DVec3, b: DVec3) -> (DVec3, f64) {
    let n = a.cross(b);
    let len = n.length();
    if len > 1e-15 {
        let n = n / len;
        let foot = c - n * c.dot(n);
        let fl = foot.length();
        if fl > 1e-15 {
            let f = foot / fl;
            if a.cross(f).dot(n) >= 0.0 && f.cross(b).dot(n) >= 0.0 {
                return (f, a.angle_between(f));
            }
        }
    }
    if c.angle_between(a) <= c.angle_between(b) {
        (a, 0.0)
    } else {
        (b, a.angle_between(b))
    }
}

impl CourseLines {
    /// The lines of `rivers`.
    pub fn new(rivers: &[TodayRiver]) -> CourseLines {
        let mut bins: HashMap<(i32, i32), Vec<(u32, u32)>> = HashMap::new();
        let mut lines = Vec::with_capacity(rivers.len());
        for (r, river) in rivers.iter().enumerate() {
            for (s, w) in river.points.windows(2).enumerate() {
                let ((la, oa), (lb, ob)) = (w[0], w[1]);
                let boxes: Vec<[f64; 4]> = if (oa - ob).abs() > 180.0 {
                    // Across the antimeridian: each end's own box.
                    vec![[la, la, oa, oa], [lb, lb, ob, ob]]
                } else {
                    vec![[la.min(lb), la.max(lb), oa.min(ob), oa.max(ob)]]
                };
                for [lat0, lat1, lon0, lon1] in boxes {
                    let (i0, j0) = bin_of(lat0 - BIN_MARGIN_DEG, lon0 - BIN_MARGIN_DEG);
                    let (i1, j1) = bin_of(lat1 + BIN_MARGIN_DEG, lon1 + BIN_MARGIN_DEG);
                    for i in i0..=i1 {
                        for j in j0..=j1 {
                            bins.entry((i, j)).or_default().push((r as u32, s as u32));
                        }
                    }
                }
            }
            lines.push(
                river
                    .points
                    .iter()
                    .map(|&(lat, lon)| geo_to_render(latlon_to_geo(lat, lon)).0.normalize())
                    .collect(),
            );
        }
        CourseLines { lines, bins }
    }

    /// Every place `p` lies on a course, ascending by course and segment.
    fn on_lines(&self, p: DVec3) -> Vec<OnLine> {
        let (lat, lon) =
            crate::geo::geo_to_latlon(crate::geo::render_to_geo(crate::geo::RenderDir(p)));
        let Some(cands) = self.bins.get(&bin_of(lat, lon)) else {
            return Vec::new();
        };
        let tol = ON_LINE_M / EARTH_RADIUS_M;
        let mut out: Vec<OnLine> = cands
            .iter()
            .filter_map(|&(course, seg)| {
                let line = &self.lines[course as usize];
                let (a, b) = (line[seg as usize], line[seg as usize + 1]);
                let (f, along) = foot_on_arc(p, a, b);
                (f.angle_between(p) <= tol).then_some(OnLine {
                    course,
                    seg,
                    along_m: along * EARTH_RADIUS_M,
                })
            })
            .collect();
        out.sort_by_key(|o| (o.course, o.seg));
        out.dedup_by_key(|o| (o.course, o.seg));
        out
    }

    /// The course line from `a` to `b` ([module docs](self)): `a`, the polyline's points
    /// between, `b`. `None` where they share no course, `b` is not downstream of `a`, or the
    /// line winds too far.
    pub fn between(&self, a: DVec3, b: DVec3) -> Option<Vec<DVec3>> {
        let chord_m = a.angle_between(b) * EARTH_RADIUS_M;
        if chord_m < 1.0 {
            return None;
        }
        let (on_a, on_b) = (self.on_lines(a), self.on_lines(b));
        let mut best: Option<(f64, u32, Vec<DVec3>)> = None;
        for x in &on_a {
            for y in on_b.iter().filter(|y| y.course == x.course) {
                if (y.seg, y.along_m) <= (x.seg, x.along_m) {
                    continue;
                }
                let line = &self.lines[x.course as usize];
                let mut pts = vec![a];
                for &q in line[x.seg as usize + 1..=y.seg as usize].iter().chain([&b]) {
                    // A point at a vertex lies on both its segments: no zero-length step.
                    if pts.last().is_some_and(|&l| l.angle_between(q) > 1e-12) {
                        pts.push(q);
                    }
                }
                let len: f64 = pts
                    .windows(2)
                    .map(|w| w[0].angle_between(w[1]) * EARTH_RADIUS_M)
                    .sum();
                if len > MAX_SINUOSITY * chord_m {
                    continue;
                }
                if best
                    .as_ref()
                    .is_none_or(|(l, c, _)| (len, x.course) < (*l, *c))
                {
                    best = Some((len, x.course, pts));
                }
            }
        }
        best.map(|(_, _, pts)| pts)
    }
}

/// The shipped courses' lines, built once.
pub fn shipped_course_lines() -> &'static CourseLines {
    static LINES: OnceLock<CourseLines> = OnceLock::new();
    LINES.get_or_init(|| CourseLines::new(shipped_today_rivers()))
}

/// The lines of the courses burnt at `age` ([module docs](self)): the hybrid's through 250
/// years BP and the curated baseline's before, each where no past course runs; else built once
/// per table and set of running past courses.
pub fn course_lines_at(age: YearsBp) -> &'static CourseLines {
    let hybrid = super::today_rivers::uses_hybrid(age);
    let running = running_at(age);
    if hybrid && running.is_empty() {
        return shipped_course_lines();
    }
    let eras = era_lines();
    let (_, _, lines) = eras
        .iter()
        .find(|(h, k, _)| *h == hybrid && *k == running)
        .expect("every set of running past courses has its slot");
    lines.get_or_init(|| CourseLines::new(&era_courses(age)))
}

/// The past courses running at `age`, by index in the shipped table.
fn running_at(age: YearsBp) -> Vec<usize> {
    shipped_past_rivers()
        .iter()
        .enumerate()
        .filter(|(_, p)| p.runs_at(age))
        .map(|(k, _)| k)
        .collect()
}

/// One slot per table (the hybrid's or not) and distinct set of running past courses, each
/// built on first use. The sets are fixed by the shipped spans (a handful), so the table is
/// bounded and needs no lock: a pure memo over compiled-in data, like [`shipped_course_lines`].
fn era_lines() -> &'static [(bool, Vec<usize>, OnceLock<CourseLines>)] {
    type Slot = (bool, Vec<usize>, OnceLock<CourseLines>);
    static ERAS: OnceLock<Vec<Slot>> = OnceLock::new();
    ERAS.get_or_init(|| {
        let hybrid_ends = super::today_rivers::HYBRID_UNTIL_BP;
        let mut edges: Vec<f64> = shipped_past_rivers()
            .iter()
            .flat_map(|p| [p.span.0.0, p.span.1.0])
            .chain([hybrid_ends])
            .collect();
        edges.sort_by(f64::total_cmp);
        // Each span's ends, the gaps between them and both sides, and the hybrid's last year
        // and just past it: every set an age can see, with its table.
        let mut probes = edges.clone();
        probes.extend(edges.windows(2).map(|w| 0.5 * (w[0] + w[1])));
        if let (Some(&lo), Some(&hi)) = (edges.first(), edges.last()) {
            probes.extend([lo - 1.0, hi + 1.0, hybrid_ends + 1e-6]);
        }
        let mut eras: Vec<Slot> = Vec::new();
        for age in probes {
            let age = YearsBp(age);
            let key = (super::today_rivers::uses_hybrid(age), running_at(age));
            if !eras.iter().any(|(h, k, _)| (*h, k) == (key.0, &key.1)) {
                eras.push((key.0, key.1, OnceLock::new()));
            }
        }
        eras
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(lat: f64, lon: f64) -> DVec3 {
        geo_to_render(latlon_to_geo(lat, lon)).0.normalize()
    }

    fn river(points: &[(f64, f64)]) -> TodayRiver {
        TodayRiver {
            name: "test".into(),
            scalerank: 1,
            points: points.to_vec(),
        }
    }

    #[test]
    fn the_line_between_two_points_on_a_course_follows_its_bends() {
        // A bend: east, north, east.
        let lines = CourseLines::new(&[river(&[
            (10.0, 20.0),
            (10.0, 20.1),
            (10.1, 20.1),
            (10.1, 20.2),
        ])]);
        let (a, b) = (dir(10.0, 20.05), dir(10.1, 20.15));
        let line = lines.between(a, b).expect("both on the course");
        assert_eq!(line.len(), 4);
        assert_eq!(line[0], a);
        assert_eq!(line[3], b);
        assert!(line[1].angle_between(dir(10.0, 20.1)) < 1e-12);
        assert!(line[2].angle_between(dir(10.1, 20.1)) < 1e-12);
        // Upstream of the start, off the course, or on one segment.
        assert!(lines.between(b, a).is_none());
        assert!(lines.between(a, dir(10.05, 20.15)).is_none());
        assert_eq!(
            lines
                .between(dir(10.0, 20.02), dir(10.0, 20.08))
                .map(|l| l.len()),
            Some(2)
        );
    }

    #[test]
    fn a_course_winding_back_past_itself_is_refused() {
        // Out 0.3° east and back: the ends lie 0.02° apart along the course's start.
        let lines = CourseLines::new(&[river(&[
            (10.0, 20.0),
            (10.0, 20.3),
            (10.02, 20.3),
            (10.02, 20.0),
        ])]);
        assert!(lines.between(dir(10.0, 20.01), dir(10.02, 20.01)).is_none());
    }

    /// At Harappa's age the lines follow the era's courses: the old Ravi's bed by Harappa, the
    /// Hakra, the Nile's Pelusiac and Canopic branches, the Tigris's Gharraf branch and the
    /// Mississippi's Teche course; today's lines and the present day's have none of them.
    #[test]
    fn the_eras_lines_follow_its_past_courses() {
        use crate::hydrology::today_rivers::past_rivers_at;
        let age = YearsBp(4285.0);
        let lines = course_lines_at(age);
        assert!(std::ptr::eq(course_lines_at(age), lines), "built once");
        assert!(std::ptr::eq(
            course_lines_at(YearsBp(0.0)),
            shipped_course_lines()
        ));
        let mut past: Vec<_> = past_rivers_at(age).collect();
        assert_eq!(past.len(), 9);
        for p in past.drain(..) {
            let pts = &p.river.points;
            let (a, b) = (pts[2], pts[pts.len() - 3]);
            let (a, b) = (dir(a.0, a.1), dir(b.0, b.1));
            let line = lines
                .between(a, b)
                .unwrap_or_else(|| panic!("{}", p.river.name));
            assert_eq!(line.len(), pts.len() - 4, "{}", p.river.name);
            assert!(
                shipped_course_lines().between(a, b).is_none(),
                "{}",
                p.river.name
            );
        }
    }

    /// In 1776 the modern hybrid's lines follow the Yellow River's course to the Yellow Sea
    /// past Xuzhou; from 1857 they are today's.
    #[test]
    fn the_hybrids_lines_follow_its_past_courses() {
        let lines = course_lines_at(YearsBp(250.0));
        assert!(!std::ptr::eq(lines, shipped_course_lines()));
        assert!(std::ptr::eq(
            course_lines_at(YearsBp(169.0)),
            shipped_course_lines()
        ));
        // Two points of the bed, above and below Xuzhou.
        let (a, b) = (dir(34.361, 116.964), dir(34.2, 117.316));
        assert!(lines.between(a, b).is_some());
        assert!(shipped_course_lines().between(a, b).is_none());
    }

    #[test]
    fn the_shipped_ohio_runs_past_manchester() {
        // Two points on the shipped Ohio below Portsmouth, a bend between them.
        let lines = shipped_course_lines();
        let (a, b) = (dir(38.672, -83.447), dir(38.683, -83.616));
        let line = lines.between(a, b).expect("the Ohio");
        assert!(
            line.iter()
                .any(|p| p.angle_between(dir(38.707, -83.534)) < 1e-9)
        );
    }
}
