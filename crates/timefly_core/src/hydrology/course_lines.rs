//! Course lines: the era's mapped courses between two of their anchors, for the regions' rivers.
//!
//! **Why.** A river node on one of today's burnt courses relaxes to its *anchor*, the nearest
//! point on its course ([`super::EraHydrology::anchor`]). Between two such nodes, 10 km apart,
//! the region drew the river across a corridor around the great circle between the anchors
//! (`timefly_worldgen::generate::rivers`). A meandering valley strays further than that from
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
//! **Pulled anchors.** The pass pulls an anchor off its course where that runs far from the node
//! ([`super::params::TODAY_RIVER_ANCHOR_MAX_SPACINGS`]). Such a point lies on each course within
//! [`PULLED_M`], at its nearest segment ([`CourseLines::between_within`]). The Niger's below Jebba
//! Dam lay 531 m off, on no course, and the river ran down the corridor beside the dam's canyon
//! (2026-12-24).
//!
//! **The era's courses.** The lines are the courses the pass burns at the region's age
//! ([`era_courses`]): today's, each with the era's detour, then the era's whole past courses
//! (2026-12-04: the old Ravi by Harappa and the Hakra by Ganweriwala, on no line of today's,
//! were drawn through the ±C corridor around each 10 km chord, as straight runs meeting in
//! sharp bends).

use std::sync::{Arc, Mutex, OnceLock};

use bevy_math::DVec3;

use super::today_rivers::{TodayRiver, era_courses, shipped_past_rivers, shipped_today_rivers};
use crate::deep_time::YearsBp;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::region::frame::EARTH_RADIUS_M;

/// A point this close (m) to a course's polyline lies on it: anchors are computed on it, so
/// only rounding separates them.
pub const ON_LINE_M: f64 = 5.0;
/// How far (m) off its course the pass pulls an anchor, at most: up to 2.1 km at present.
pub const PULLED_M: f64 = 2_200.0;
/// The longest course line accepted, as a multiple of the great circle between its ends.
pub const MAX_SINUOSITY: f64 = 3.0;
/// The bins' side (degrees of latitude and longitude).
const BIN_DEG: f64 = 0.25;
/// How far (degrees) a segment's bins reach past its ends' box: a great circle bows poleward
/// of the box between its ends, by about 0.002° over the table's longest segment (80 km), and a
/// point may lie [`PULLED_M`] off it. (Longitudes are divided by the latitude's cosine.)
const BIN_MARGIN_DEG: f64 = 0.022;

/// Today's courses as unit directions, binned by segment for lookups near a point.
pub struct CourseLines {
    lines: Vec<Vec<DVec3>>,
    /// The bins that hold a segment, `(lat bin, lon bin)`, ascending.
    bin_keys: Vec<(i32, i32)>,
    /// Bin `k`'s pairs are `entries[starts[k]..starts[k + 1]]`.
    starts: Vec<u32>,
    /// `(course, segment)` pairs whose segment may pass through their bin, bin by bin, in the
    /// order the courses were binned. One flat table, not a map of vectors: ~7 MB against 12.
    entries: Vec<(u32, u32)>,
}

/// How many era's lines [`course_lines_at`] keeps besides today's: the era being drawn and the
/// one before it (a neighbour still generating while a time step starts the next). Each is
/// ~20 MB, and a journey through history meets dozens of sets of running past courses.
const KEEP_ERA_LINES: usize = 2;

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
        let mut binned: Vec<((i32, i32), (u32, u32))> = Vec::new();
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
                    let across =
                        BIN_MARGIN_DEG / lat0.abs().max(lat1.abs()).to_radians().cos().max(0.05);
                    let (i0, j0) = bin_of(lat0 - BIN_MARGIN_DEG, lon0 - across);
                    let (i1, j1) = bin_of(lat1 + BIN_MARGIN_DEG, lon1 + across);
                    for i in i0..=i1 {
                        for j in j0..=j1 {
                            binned.push(((i, j), (r as u32, s as u32)));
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
        // By bin, and in it by course and segment, the order they were binned in.
        binned.sort_unstable();
        let mut bin_keys: Vec<(i32, i32)> = Vec::new();
        let mut starts = Vec::new();
        for (k, (key, _)) in binned.iter().enumerate() {
            if bin_keys.last() != Some(key) {
                bin_keys.push(*key);
                starts.push(k as u32);
            }
        }
        starts.push(binned.len() as u32);
        let entries = binned.into_iter().map(|(_, on)| on).collect();
        CourseLines {
            lines,
            bin_keys,
            starts,
            entries,
        }
    }

    /// The `(course, segment)` pairs binned at `(lat, lon)`.
    fn binned(&self, lat: f64, lon: f64) -> &[(u32, u32)] {
        match self.bin_keys.binary_search(&bin_of(lat, lon)) {
            Ok(k) => &self.entries[self.starts[k] as usize..self.starts[k + 1] as usize],
            Err(_) => &[],
        }
    }

    /// Every place `p` lies on a course, ascending by course and segment: within [`ON_LINE_M`], or
    /// else at the nearest segment of each course within `reach_m`.
    fn on_lines(&self, p: DVec3, reach_m: f64) -> Vec<OnLine> {
        let (lat, lon) =
            crate::geo::geo_to_latlon(crate::geo::render_to_geo(crate::geo::RenderDir(p)));
        let mut near: Vec<(f64, OnLine)> = self
            .binned(lat, lon)
            .iter()
            .filter_map(|&(course, seg)| {
                let line = &self.lines[course as usize];
                let (a, b) = (line[seg as usize], line[seg as usize + 1]);
                let (f, along) = foot_on_arc(p, a, b);
                let off_m = f.angle_between(p) * EARTH_RADIUS_M;
                let on = OnLine {
                    course,
                    seg,
                    along_m: along * EARTH_RADIUS_M,
                };
                (off_m <= reach_m.max(ON_LINE_M)).then_some((off_m, on))
            })
            .collect();
        if near.iter().any(|n| n.0 <= ON_LINE_M) {
            near.retain(|n| n.0 <= ON_LINE_M);
        } else {
            near.sort_by(|m, n| m.1.course.cmp(&n.1.course).then(m.0.total_cmp(&n.0)));
            near.dedup_by_key(|n| n.1.course);
        }
        let mut out: Vec<OnLine> = near.into_iter().map(|n| n.1).collect();
        out.sort_by_key(|o| (o.course, o.seg));
        out.dedup_by_key(|o| (o.course, o.seg));
        out
    }

    /// The course line from `a` to `b` ([module docs](self)): `a`, the polyline's points
    /// between, `b`. `None` where they share no course, `b` is not downstream of `a`, or the
    /// line winds too far.
    pub fn between(&self, a: DVec3, b: DVec3) -> Option<Vec<DVec3>> {
        self.between_within(a, b, [ON_LINE_M; 2])
    }

    /// [`between`](Self::between), where `a` and `b` lie up to `reach_m` off their course.
    pub fn between_within(&self, a: DVec3, b: DVec3, reach_m: [f64; 2]) -> Option<Vec<DVec3>> {
        let chord_m = a.angle_between(b) * EARTH_RADIUS_M;
        if chord_m < 1.0 {
            return None;
        }
        let (on_a, on_b) = (self.on_lines(a, reach_m[0]), self.on_lines(b, reach_m[1]));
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

    /// The rest of the course that `a` lies on (up to `reach_m` off it): `a` and the polyline's
    /// points after it. The earliest course in the table where `a` lies on several.
    pub fn onward(&self, a: DVec3, reach_m: f64) -> Option<Vec<DVec3>> {
        let on = *self.on_lines(a, reach_m).first()?;
        let rest = &self.lines[on.course as usize][on.seg as usize + 1..];
        let mut pts = vec![a];
        pts.extend(rest.iter().filter(|q| q.angle_between(a) > 1e-12));
        (pts.len() > 1).then_some(pts)
    }
}

/// The shipped courses' lines, built once.
pub fn shipped_course_lines() -> &'static CourseLines {
    shipped_lines()
}

fn shipped_lines() -> &'static Arc<CourseLines> {
    static LINES: OnceLock<Arc<CourseLines>> = OnceLock::new();
    LINES.get_or_init(|| Arc::new(CourseLines::new(shipped_today_rivers())))
}

/// The lines of the courses burnt at `age` ([module docs](self)): the hybrid's through 250
/// years BP and the curated baseline's before, each where no past course runs (built once);
/// else those of the table and set of running past courses, built when first asked for and
/// kept while among the last [`KEEP_ERA_LINES`] sets asked for.
pub fn course_lines_at(age: YearsBp) -> Arc<CourseLines> {
    let hybrid = super::today_rivers::uses_hybrid(age);
    let running = running_at(age);
    if hybrid && running.is_empty() {
        return Arc::clone(shipped_lines());
    }
    type Recent = Vec<((bool, Vec<usize>), Arc<CourseLines>)>;
    static RECENT: Mutex<Recent> = Mutex::new(Vec::new());
    let key = (hybrid, running);
    // Built under the lock: a second caller for the same era waits for it, not builds it too.
    let mut recent = RECENT.lock().unwrap_or_else(|e| e.into_inner());
    recent_or_build(&mut recent, key, KEEP_ERA_LINES, || {
        Arc::new(CourseLines::new(&era_courses(age)))
    })
}

/// `key`'s value from `recent` (oldest first), else `build`'s; either way moved to the end as
/// the newest, with the oldest dropped past `keep`.
fn recent_or_build<K: PartialEq, V: Clone>(
    recent: &mut Vec<(K, V)>,
    key: K,
    keep: usize,
    build: impl FnOnce() -> V,
) -> V {
    let value = match recent.iter().position(|(k, _)| *k == key) {
        Some(i) => recent.remove(i).1,
        None => build(),
    };
    recent.push((key, value.clone()));
    if recent.len() > keep {
        recent.remove(0);
    }
    value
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

    /// The rest of a course from a point on it, to its mouth.
    #[test]
    fn a_course_runs_on_from_a_point_to_its_end() {
        let lines = CourseLines::new(&[river(&[(10.0, 20.0), (10.0, 20.1), (10.1, 20.1)])]);
        let a = dir(10.0, 20.05);
        let line = lines.onward(a, ON_LINE_M).expect("on the course");
        assert_eq!(line.len(), 3);
        assert_eq!(line[0], a);
        assert!(line[2].angle_between(dir(10.1, 20.1)) < 1e-12);
        assert!(lines.onward(dir(10.05, 20.05), ON_LINE_M).is_none());
        // Nothing lies past the mouth.
        assert!(lines.onward(dir(10.1, 20.1), ON_LINE_M).is_none());
    }

    /// An anchor the pass pulled off its course still finds it, from its own point.
    #[test]
    fn a_point_pulled_off_its_course_keeps_the_courses_line() {
        // Two courses 0.03° apart.
        let near = [(0.0, 0.0), (0.0, 0.1), (0.05, 0.1), (0.05, 0.2)];
        let lines = CourseLines::new(&[river(&near), river(&[(0.08, 0.0), (0.08, 0.3)])]);
        let (a, b) = (dir(0.0, 0.02), dir(0.05, 0.18));
        // 1.1 km south of the start, and 1.6 km north of the end.
        let (pulled_a, pulled_b) = (dir(-0.01, 0.02), dir(0.0645, 0.18));
        let bend = [dir(0.0, 0.1), dir(0.05, 0.1)];
        let pulled = |from, to| lines.between_within(from, to, [PULLED_M; 2]);
        for (from, to) in [(a, b), (pulled_a, b), (a, pulled_b), (pulled_a, pulled_b)] {
            let line = pulled(from, to).expect("a line");
            assert_eq!(line, [from, bend[0], bend[1], to]);
        }
        assert!(lines.between(a, pulled_b).is_none(), "not pulled: on none");
        // Further off than the pass pulls an anchor.
        assert!(pulled(a, dir(-0.03, 0.18)).is_none());
        // A point on one course is not on the other as well.
        assert!(pulled(b, dir(0.08, 0.25)).is_none());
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
    /// Hakra, the Nile's Pelusiac and Canopic branches, the Tigris's Gharraf branch, the
    /// Mississippi's Teche course and the Churchill over its falls; today's lines and the present day's have none of them.
    #[test]
    fn the_eras_lines_follow_its_past_courses() {
        use crate::hydrology::today_rivers::past_rivers_at;
        let age = YearsBp(4285.0);
        let lines = course_lines_at(age);
        assert!(Arc::ptr_eq(&course_lines_at(age), &lines), "built once");
        assert!(std::ptr::eq(
            &*course_lines_at(YearsBp(0.0)),
            shipped_course_lines()
        ));
        let mut past: Vec<_> = past_rivers_at(age).collect();
        assert_eq!(past.len(), 10);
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
    /// past Xuzhou; from 1857 they are today's there, and from 1971 everywhere.
    #[test]
    fn the_hybrids_lines_follow_its_past_courses() {
        let lines = course_lines_at(YearsBp(250.0));
        assert!(!std::ptr::eq(&*lines, shipped_course_lines()));
        assert!(std::ptr::eq(
            &*course_lines_at(YearsBp::of_year(1971)),
            shipped_course_lines()
        ));
        // Two points of the bed, above and below Xuzhou.
        let (a, b) = (dir(34.361, 116.964), dir(34.2, 117.316));
        assert!(lines.between(a, b).is_some());
        for later in [
            course_lines_at(YearsBp(169.0)),
            course_lines_at(YearsBp(0.0)),
        ] {
            assert!(later.between(a, b).is_none());
        }
    }

    /// The era lines kept are the last two asked for: one asked for again is kept, not built,
    /// and the oldest goes when a third is built.
    #[test]
    fn only_the_latest_eras_lines_are_kept() {
        let mut recent: Vec<(u32, u32)> = Vec::new();
        let mut built = 0;
        let mut ask = |recent: &mut Vec<(u32, u32)>, key: u32| {
            recent_or_build(recent, key, 2, || {
                built += 1;
                key * 10
            })
        };
        assert_eq!(ask(&mut recent, 1), 10);
        assert_eq!(ask(&mut recent, 2), 20);
        assert_eq!(ask(&mut recent, 1), 10);
        assert_eq!(recent, [(2, 20), (1, 10)]);
        assert_eq!(ask(&mut recent, 3), 30);
        assert_eq!(recent, [(1, 10), (3, 30)]);
        assert_eq!(ask(&mut recent, 2), 20);
        drop(ask);
        assert_eq!(built, 4, "1, 2, 3 and 2 again once dropped");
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
