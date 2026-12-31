//! Tanks that roll, on the training grounds that are known for them. A column of the tanks of the
//! year goes round and round a dirt circuit by the clock, and nobody fires. The table is
//! `data/military/tank_grounds.json`; its README gives the sources.
use crate::{
    deep_time::CalendarYear,
    geo::{geo_to_render, latlon_to_geo},
    region::{REGION_SIZE_M, grid::RegionSpec},
};
use bevy_math::{DMat3, DQuat, DVec2, DVec3};
use std::{
    f64::consts::{PI, TAU},
    sync::OnceLock,
};

/// A type of tank, as the tally counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Deserialize)]
pub enum Tank {
    MarkVIII,
    M1917,
    VickersMedium,
    Centurion,
    Patton46,
    T54,
    Patton60,
    Chieftain,
    T62,
    Leopard1,
    Type61,
    T80,
    Leopard2,
    Abrams,
    Challenger1,
    Type74,
    T90,
    Leopard2A7,
    Challenger2,
    Type10,
}

/// A type's size (m).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TankFrame {
    pub class: Tank,
    pub name: &'static str,
    /// Its hull's length, without the gun.
    pub hull: f64,
    /// Its length with the gun pointing ahead.
    pub length: f64,
    pub width: f64,
    /// To the top of the turret or of its cupola.
    pub height: f64,
    /// How far apart its tracks' middles are, and how much of each lies on the ground.
    pub gauge: f64,
    pub contact: f64,
}

/// Every type, in the enum's order.
const FRAMES: [TankFrame; 20] = {
    use Tank::*;
    const fn frame(
        class: Tank,
        name: &'static str,
        [hull, length, width, height]: [f64; 4],
        [gauge, contact]: [f64; 2],
    ) -> TankFrame {
        TankFrame {
            class,
            name,
            hull,
            length,
            width,
            height,
            gauge,
            contact,
        }
    }
    [
        frame(
            MarkVIII,
            "Mark VIII Liberty tank",
            [10.41, 10.41, 3.56, 3.12],
            [2.1, 3.4],
        ),
        frame(
            M1917,
            "M1917 light tank",
            [5.0, 5.0, 1.79, 2.31],
            [1.42, 2.1],
        ),
        frame(
            VickersMedium,
            "Vickers Medium tank",
            [5.33, 5.33, 2.78, 2.69],
            [2.3, 3.3],
        ),
        frame(
            Centurion,
            "Centurion tank",
            [7.6, 9.85, 3.39, 2.94],
            [2.64, 4.6],
        ),
        frame(
            Patton46,
            "M46 Patton tank",
            [6.36, 8.48, 3.51, 2.95],
            [2.79, 3.9],
        ),
        frame(T54, "T-54 tank", [6.2, 9.0, 3.27, 2.4], [2.64, 3.84]),
        frame(
            Patton60,
            "M60 Patton tank",
            [6.95, 9.31, 3.63, 3.27],
            [2.92, 4.24],
        ),
        frame(
            Chieftain,
            "Chieftain tank",
            [7.52, 10.8, 3.5, 2.9],
            [2.72, 4.8],
        ),
        frame(T62, "T-62 tank", [6.63, 9.34, 3.3, 2.4], [2.64, 4.15]),
        frame(
            Leopard1,
            "Leopard 1 tank",
            [7.09, 9.54, 3.37, 2.61],
            [2.7, 4.24],
        ),
        frame(
            Type61,
            "Type 61 tank",
            [6.03, 8.19, 2.95, 2.49],
            [2.45, 3.7],
        ),
        frame(T80, "T-80 tank", [7.0, 9.65, 3.58, 2.2], [2.8, 4.28]),
        frame(
            Leopard2,
            "Leopard 2 tank",
            [7.69, 9.67, 3.7, 2.64],
            [2.79, 4.95],
        ),
        frame(
            Abrams,
            "M1 Abrams tank",
            [7.92, 9.83, 3.66, 2.7],
            [2.85, 4.65],
        ),
        frame(
            Challenger1,
            "Challenger 1 tank",
            [8.33, 11.56, 3.52, 2.95],
            [2.72, 4.79],
        ),
        frame(Type74, "Type 74 tank", [6.7, 9.41, 3.18, 2.25], [2.7, 4.0]),
        frame(T90, "T-90 tank", [6.86, 9.53, 3.46, 2.23], [2.79, 4.27]),
        frame(
            Leopard2A7,
            "Leopard 2A7 tank",
            [7.72, 10.97, 3.75, 2.64],
            [2.79, 4.95],
        ),
        frame(
            Challenger2,
            "Challenger 2 tank",
            [8.33, 11.55, 3.52, 2.95],
            [2.72, 4.79],
        ),
        frame(Type10, "Type 10 tank", [6.9, 9.42, 3.24, 2.3], [2.6, 4.2]),
    ]
};

impl Tank {
    pub fn all() -> impl Iterator<Item = Tank> {
        FRAMES.iter().map(|f| f.class)
    }

    pub fn frame(self) -> &'static TankFrame {
        &FRAMES[self as usize]
    }
}

/// How a tank's paints lie on it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pattern {
    /// The first paint alone.
    #[default]
    Plain,
    /// The others in soft-edged patches over the first.
    Patches,
    /// Slanting bands of the second over the first.
    Bands,
}

/// The tanks of one type at a ground.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Column {
    pub class: Tank,
    /// The first and last calendar years in which they drive there; no last one if they still do.
    from: CalendarYear,
    until: Option<CalendarYear>,
    /// How many drive together.
    pub count: usize,
    pub speed_ms: f64,
    pub paint: Vec<[u8; 3]>,
    #[serde(default)]
    pub pattern: Pattern,
}

impl Column {
    pub fn drives(&self, year: CalendarYear) -> bool {
        year >= self.from && self.until.is_none_or(|last| year <= last)
    }
}

/// A training ground: a closed course over it, traced off satellite pictures, and its tanks.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    pub id: String,
    pub name: String,
    /// The course's corners in the order they are driven (latitude and longitude, degrees).
    course: Vec<[f64; 2]>,
    tanks: Vec<Column>,
}

/// The table, checked by its tests.
fn shipped() -> &'static [Ground] {
    #[derive(serde::Deserialize)]
    struct Table {
        grounds: Vec<Ground>,
    }
    static DATA: OnceLock<Table> = OnceLock::new();
    &DATA
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../../../data/military/tank_grounds.json"))
                .expect("the training grounds' table")
        })
        .grounds
}

/// How far apart (m) the points of a [`Course`] are, about.
const STEP_M: f64 = 2.;
/// How far (m) to each side a course's corners are rounded off.
const ROUND_M: f64 = 14.;
/// How far apart (m) two tanks of a column follow each other, middle to middle.
const FOLLOW_M: f64 = 42.;

/// A course in a region's frame: a smooth closed line.
#[derive(Debug, Clone, PartialEq)]
pub struct Course {
    /// Evenly spaced points, and the way the line heads at each (rad from `+x` toward `+z`),
    /// which runs on past a full turn.
    line: Vec<(DVec2, f64)>,
    step_m: f64,
}

impl Course {
    fn through(corners: &[DVec2]) -> Course {
        let n = corners.len();
        let curve = (0..n).flat_map(|i| {
            let [a, b, c, d] = std::array::from_fn(|k| corners[(i + n + k - 1) % n]);
            let pieces = (b.distance(c) / STEP_M).ceil().max(1.) as usize;
            (0..pieces).map(move |k| {
                let t = k as f64 / pieces as f64;
                let (p, q) = (c - a, 2. * a - 5. * b + 4. * c - d);
                b + 0.5 * t * (p + t * (q + t * (3. * (b - c) + d - a)))
            })
        });
        let mut line = even(&curve.collect::<Vec<_>>());
        let reach = (ROUND_M / STEP_M) as usize;
        for _ in 0..2 {
            let n = line.len();
            line = (0..n)
                .map(|i| {
                    let near = (0..=2 * reach).map(|k| line[(i + n + k - reach) % n]);
                    near.sum::<DVec2>() / (2 * reach + 1) as f64
                })
                .collect();
        }
        let line = even(&line);
        let n = line.len();
        let mut way: Option<f64> = None;
        let line: Vec<_> = (0..n)
            .map(|i| {
                let to = line[(i + 1) % n] - line[(i + n - 1) % n];
                let heading = to.y.atan2(to.x);
                let heading = way.map_or(heading, |w| w + wrapped(heading - w));
                way = Some(heading);
                (line[i], heading)
            })
            .collect();
        Course {
            step_m: line[0].0.distance(line[1].0),
            line,
        }
    }

    pub fn length_m(&self) -> f64 {
        self.line.len() as f64 * self.step_m
    }

    /// The point `s` metres along and the way the line heads there, which runs on lap after lap.
    fn at(&self, s: f64) -> (DVec2, f64) {
        let n = self.line.len();
        let along = s / self.step_m;
        let (k, t) = (along.floor(), along - along.floor());
        let point = |k: f64| {
            let (p, way) = self.line[k.rem_euclid(n as f64) as usize];
            (p, way + (k / n as f64).floor() * self.turn())
        };
        let ((a, u), (b, v)) = (point(k), point(k + 1.));
        (a.lerp(b, t), u + (v - u) * t)
    }

    /// How far (rad) a lap turns: once round, one way or the other.
    fn turn(&self) -> f64 {
        let (first, last) = (self.line[0].1, self.line[self.line.len() - 1].1);
        ((last + wrapped(first - last) - first) / TAU).round() * TAU
    }

    /// Straight pieces of the line, for its paint: each spans a few steps.
    pub fn pieces(&self) -> impl Iterator<Item = [DVec2; 2]> + '_ {
        const STEPS: usize = 4;
        let n = self.line.len();
        (0..n.div_ceil(STEPS))
            .map(move |i| [i * STEPS, ((i + 1) * STEPS).min(n)].map(|k| self.line[k % n].0))
    }
}

/// An angle (rad) brought to within half a turn of zero.
fn wrapped(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// Points spaced evenly round the closed line through `points`.
fn even(points: &[DVec2]) -> Vec<DVec2> {
    let sides = || points.iter().zip(points.iter().cycle().skip(1));
    let length: f64 = sides().map(|(a, b)| a.distance(*b)).sum();
    let count = (length / STEP_M).round().max(8.);
    let step = length / count;
    let (mut out, mut gone) = (Vec::with_capacity(count as usize), 0.);
    for (&a, &b) in sides() {
        let run = a.distance(b);
        while (out.len() as f64) * step < gone + run && out.len() < count as usize {
            out.push(a.lerp(b, (out.len() as f64 * step - gone) / run));
        }
        gone += run;
    }
    out
}

/// A column at work in a region.
#[derive(Debug, Clone, PartialEq)]
pub struct Drive {
    pub ground: &'static str,
    pub column: &'static Column,
    pub course: Course,
    /// Where on the course (m) its first tank starts.
    start_m: f64,
}

/// The courses of the grounds in the region on which tanks drive in its year, and what drives
/// there.
fn open(
    spec: &RegionSpec,
) -> impl Iterator<Item = (&'static Ground, Vec<&'static Column>, Course)> {
    let year = spec.snapshot.year();
    let basis = spec.frame().basis();
    shipped().iter().filter_map(move |ground| {
        let columns: Vec<_> = ground.tanks.iter().filter(|c| c.drives(year)).collect();
        if columns.is_empty() {
            return None;
        }
        let corners = (ground.course.iter())
            .map(|&[lat, lon]| {
                let at = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
                Some(DVec2::from(at))
            })
            .collect::<Option<Vec<_>>>()?;
        let inside = |p: &DVec2| p.abs().max_element() < REGION_SIZE_M / 2.;
        (corners.iter().all(inside)).then(|| (ground, columns, Course::through(&corners)))
    })
}

/// The courses in the region on which tanks drive in its year.
pub fn courses(spec: &RegionSpec) -> Vec<Course> {
    open(spec).map(|(.., course)| course).collect()
}

/// The columns that drive in the region in its year.
pub fn drives(spec: &RegionSpec) -> Vec<Drive> {
    open(spec)
        .flat_map(|(ground, columns, course)| {
            let share = course.length_m() / columns.len() as f64;
            let drive = move |(k, column)| Drive {
                ground: &ground.id,
                column,
                course: course.clone(),
                start_m: k as f64 * share,
            };
            columns.into_iter().enumerate().map(drive)
        })
        .collect()
}

/// A tank on the ground: the middle of its tracks' tread (region-local m), its turn from facing
/// `+x`, and how far (m) its left and its right track have run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TankPose {
    pub at: DVec3,
    pub turn: DQuat,
    pub run_m: [f64; 2],
}

impl Drive {
    /// Where the column's tank `k` is over the ground at `now` (s).
    pub fn spot(&self, now: f64, k: usize) -> DVec2 {
        self.course.at(self.along(now, k)).0
    }

    fn along(&self, now: f64, k: usize) -> f64 {
        self.start_m + now * self.column.speed_ms - k as f64 * FOLLOW_M
    }

    /// The column's tank `k` at `now` (s), lying on `ground` (m).
    pub fn pose(&self, now: f64, k: usize, ground: impl Fn(DVec2) -> f64) -> TankPose {
        let frame = self.column.class.frame();
        let s = self.along(now, k);
        let (at, way) = self.course.at(s);
        let half = frame.contact / 2.;
        let ahead = (self.course.at(s + half).0 - self.course.at(s - half).0).normalize();
        let right = ahead.perp();
        // The plane that fits the ends of both tracks best, raised until none is under the ground.
        let ends = [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)].map(|(a, r)| {
            (
                a,
                r,
                ground(at + ahead * a * half + right * r * frame.gauge / 2.),
            )
        });
        let mean = |f: fn((f64, f64, f64)) -> f64| ends.iter().map(|&e| f(e)).sum::<f64>() / 4.;
        let (level, climb, lean) = (mean(|e| e.2), mean(|e| e.0 * e.2), mean(|e| e.1 * e.2));
        let sunk = |&(a, r, y): &(f64, f64, f64)| y - (level + a * climb + r * lean);
        let lift = ends.iter().map(sunk).fold(ground(at) - level, f64::max);
        let x = DVec3::new(ahead.x, climb / half, ahead.y).normalize();
        let z = DVec3::new(right.x, lean / (frame.gauge / 2.), right.y);
        let y = z.cross(x).normalize();
        TankPose {
            at: DVec3::new(at.x, level + lift.max(0.), at.y),
            turn: DQuat::from_mat3(&DMat3::from_cols(x, y, x.cross(y))),
            // Turning right (toward +z), the left track has the longer way round.
            run_m: [0.5, -0.5].map(|side| s + side * frame.gauge * way),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::{StopCatalog, YearsBp};
    use std::collections::HashSet;

    fn at(ground: &Ground, year: i32) -> Vec<Drive> {
        let [lat, lon] = ground.course[0];
        drives(&RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(year),
            7,
        ))
    }

    fn stops() -> impl Iterator<Item = CalendarYear> {
        StopCatalog::shipped().stops().iter().map(|s| s.age.year())
    }

    /// Every column at every stop that shows it.
    fn all() -> Vec<Drive> {
        let years: Vec<_> = stops().filter(|y| *y >= CalendarYear(1900)).collect();
        shipped()
            .iter()
            .flat_map(|g| years.iter().flat_map(move |y| at(g, y.0)))
            .collect()
    }

    #[test]
    fn frames_stand_in_their_classes_order() {
        for (i, f) in FRAMES.iter().enumerate() {
            assert_eq!(f.class as usize, i, "{}", f.name);
            assert!(f.contact < f.hull && f.hull <= f.length && f.gauge < f.width);
        }
    }

    /// Tony, 2026-12-28: "tanks can only exist starting at the 1929 stop."
    #[test]
    fn no_tank_drives_at_a_stop_before_1929() {
        for year in stops().filter(|y| *y < CalendarYear(1929)) {
            let early = |c: &&Column| c.drives(year);
            assert!(shipped().iter().all(|g| !g.tanks.iter().any(|c| early(&c))));
        }
        assert!(stops().any(|y| y == CalendarYear(1929)));
    }

    #[test]
    fn every_column_is_seen_at_a_stop_and_every_type_drives() {
        for g in shipped() {
            for c in &g.tanks {
                assert!(stops().any(|y| c.drives(y)), "{}: {:?}", g.id, c.class);
                let paints = if c.pattern == Pattern::Plain {
                    1..=1
                } else {
                    2..=3
                };
                assert!(paints.contains(&c.paint.len()), "{}: {:?}", g.id, c.class);
            }
        }
        let used: HashSet<_> = all().iter().map(|d| d.column.class).collect();
        assert_eq!(used.len(), Tank::all().count());
    }

    #[test]
    fn each_stop_has_the_tanks_of_its_day() {
        let named = |id: &str, year: i32| {
            let ground = shipped().iter().find(|g| g.id == id).unwrap();
            let drives = at(ground, year);
            drives.iter().map(|d| d.column.class).collect::<Vec<_>>()
        };
        assert_eq!(named("bovington", 1929), [Tank::VickersMedium]);
        assert_eq!(named("bovington", 1950), [Tank::Centurion]);
        assert_eq!(named("bovington", 2026), [Tank::Challenger2]);
        assert_eq!(named("fort-meade", 1929), [Tank::M1917, Tank::MarkVIII]);
        assert_eq!(named("fort-meade", 1950), []);
        assert_eq!(named("munster", 1991), [Tank::Leopard2]);
        // The Armor School left Fort Knox in 2011.
        assert_eq!(named("fort-knox", 1991), [Tank::Abrams]);
        assert_eq!(named("fort-knox", 2026), []);
    }

    #[test]
    fn a_course_is_closed_smooth_and_driven_at_an_even_speed() {
        for d in all() {
            let c = &d.course;
            let length = c.length_m();
            assert!((800. ..8_000.).contains(&length), "{}: {length}", d.ground);
            assert!((c.turn().abs() - TAU).abs() < 1e-9, "{}", d.ground);
            let ((start, a), (end, b)) = (c.at(0.), c.at(length));
            assert!(start.distance(end) < 1e-6 && (b - a - c.turn()).abs() < 1e-9);
            for s in 0..length as usize {
                let ((p, a), (q, b)) = (c.at(s as f64), c.at(s as f64 + 1.));
                assert!((0.9..1.01).contains(&p.distance(q)), "{} at {s}", d.ground);
                // No bend is sharper than a tank takes without slowing.
                assert!(
                    (b - a).abs() < 1. / 14.,
                    "{} at {s} {p}: {}",
                    d.ground,
                    b - a
                );
            }
        }
    }

    #[test]
    fn the_tanks_of_a_ground_never_meet() {
        for g in shipped() {
            for year in stops().filter(|y| *y >= CalendarYear(1929)) {
                let drives = at(g, year.0);
                assert!(
                    drives
                        .windows(2)
                        .all(|d| d[0].column.speed_ms == d[1].column.speed_ms)
                );
                let Some(first) = drives.first() else {
                    continue;
                };
                let lap = first.course.length_m() / first.column.speed_ms;
                for i in 0..400 {
                    let now = lap * f64::from(i) / 400.;
                    let at: Vec<_> = (drives.iter())
                        .flat_map(|d| (0..d.column.count).map(move |k| d.spot(now, k)))
                        .collect();
                    for (i, p) in at.iter().enumerate() {
                        let near = at[..i].iter().map(|q| p.distance(*q)).fold(1e9, f64::min);
                        assert!(near > 14., "{} in {}: {near}", g.id, year.0);
                    }
                }
            }
        }
    }

    #[test]
    fn a_tank_lies_on_a_slope_and_faces_where_it_goes() {
        let d = &all()[0];
        let slope = |p: DVec2| 100. + 0.1 * p.x - 0.05 * p.y;
        for i in 0..200 {
            let now = f64::from(i) * 3.;
            let pose = d.pose(now, 0, slope);
            assert!((pose.at.y - slope(DVec2::new(pose.at.x, pose.at.z))).abs() < 1e-6);
            let up = pose.turn * DVec3::Y;
            assert!((up - DVec3::new(-0.1, 1., 0.05).normalize()).length() < 1e-6);
            let on = d.pose(now + 0.1, 0, slope).at - pose.at;
            assert!((pose.turn * DVec3::X).dot(on.normalize()) > 0.99);
        }
    }

    #[test]
    fn no_track_end_is_under_uneven_ground() {
        let d = &all()[0];
        let rough = |p: DVec2| 0.4 * (p.x * 0.3).sin() * (p.y * 0.2).cos();
        let frame = d.column.class.frame();
        for i in 0..200 {
            let pose = d.pose(f64::from(i), 0, rough);
            for (a, r) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
                let end = DVec3::new(a * frame.contact / 2., 0., r * frame.gauge / 2.);
                let end = pose.at + pose.turn * end;
                assert!(end.y > rough(DVec2::new(end.x, end.z)) - 0.03);
            }
        }
    }

    #[test]
    fn the_outer_track_runs_further_by_a_turn_of_the_gauge_each_lap() {
        for d in all() {
            let lap = d.course.length_m() / d.column.speed_ms;
            let run = |now: f64| d.pose(now, 0, |_| 0.).run_m;
            let ([l0, r0], [l1, r1]) = (run(5.), run(5. + lap));
            let more = (l1 - l0) - (r1 - r0);
            let gauge = d.column.class.frame().gauge;
            assert!((more - gauge * d.course.turn()).abs() < 1e-6);
            assert!(l1 > l0 && r1 > r0);
        }
    }
}
