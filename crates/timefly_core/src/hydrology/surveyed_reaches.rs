//! Surveyed river reaches: a river's real channel through a landmark city, in place of the
//! mapped course there (2026-12-09, the owner: the Seine ran south-east of the Eiffel Tower).
//!
//! **Why.** Today's courses are Natural Earth's (simplified to 1 km) and HydroRIVERS' 15″
//! lines; either strays hundreds of metres off the channel, and the region then moves a
//! course line onto the coarse terrain's valley floor, up to
//! [`COURSE_CORRIDOR_M`](super::params::COURSE_CORRIDOR_M) off. Away from landmarks that is
//! out of sight; past the Eiffel Tower the river ran on the wrong side of it.
//!
//! **The rule.** `data/hydrology/surveyed_reaches.json` holds, per reach, a box (`[west,
//! south, east, north]` degrees) and a surveyed centreline across it (`[lat, lon]`, upstream
//! first, from one edge of the box to another). A course of today's tables (both the hybrid
//! and the historical baseline) whose polyline passes within [`SPLICE_REACH_M`] of both of
//! the reach's ends, the first end's nearest point before the second's, takes the reach in
//! place of its stretch between those two points ([`splice`]): the pass burns it, anchors its
//! nodes on it and the regions follow it. Within [`HOLD_M`] of a reach's centreline the
//! region keeps a course line where it lies ([`holds`]): it does not move it onto the
//! terrain's valley floor, and gives it no meanders of its own ([`winding`]).
//!
//! **Dam canyons** (2026-12-23, the owner). The canyons cut at dams
//! ([`super::gorges`]) are surveyed lines too, and the mapped courses missed them by half a
//! kilometre and more: the canyon's river stopped dead and a second one ran beside it. Each
//! line is a reach of its own ([`gorge_reaches`]), and the pass seats its course on the canyon's
//! water ([`super::today_rivers`]).
//!
//! The survey is a separate database (OpenStreetMap, ODbL), joined to the tables only here,
//! as they are read. A reach moves its course by far less than a lattice spacing, so the
//! ridged steps and course floors baked from the table (stamped with its text's hash) still
//! hold.

use std::sync::OnceLock;

use bevy_math::DVec3;
use serde::Deserialize;

use super::gorges::{self, Gorge};
use super::rings::METRES_PER_DEG;
use crate::geo::{RenderDir, geo_to_latlon, render_to_geo};
use crate::table_read::{Fault, ReadError};

/// The shipped reaches' JSON.
pub const SURVEYED_REACHES_JSON: &str =
    include_str!("../../../../data/hydrology/surveyed_reaches.json");

/// A course takes a reach when it passes this close (m) to both of the reach's ends: a
/// Natural Earth course's vertices lie up to a few kilometres apart, and its chords cut the
/// bends by up to about 2 km.
pub const SPLICE_REACH_M: f64 = 2_500.0;

/// [`SPLICE_REACH_M`] for a dam's canyon: some mapped courses end or start at the reservoir,
/// and pass its line a little further off.
const GORGE_SPLICE_REACH_M: f64 = 3_200.0;
/// A canyon's line is cut into reaches of at most this length (m): the Colorado's course is
/// mapped in three pieces along the 100 km of Black Canyon, and no piece passes both its ends.
const GORGE_REACH_M: f64 = 25_000.0;

/// How near (m) a reach's centreline a course point keeps its place ([`holds`]): a spliced
/// course lies on it, so this only has to span the sub-points' rounding and the reach's ends.
pub const HOLD_M: f64 = 200.0;

/// One surveyed reach.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Reach {
    pub id: String,
    pub name: String,
    /// `[west, south, east, north]` degrees.
    pub bbox: [f64; 4],
    pub source: String,
    /// `[lat, lon]` degrees, upstream first.
    pub points: Vec<[f64; 2]>,
    /// How near (m) a course passes both ends to take it: [`SPLICE_REACH_M`] unless the table
    /// says otherwise, for a course mapped only partway to its mouth (the Qinhuai at Nanjing).
    #[serde(default = "splice_reach_m")]
    pub splice_reach_m: f64,
    /// Whether it runs in a canyon whose walls the ground itself holds, from a fine relief box
    /// ([`crate::region::fine_relief`]): the river cuts no valley of its own there ([`in_canyon`]).
    #[serde(default)]
    pub canyon: bool,
    /// The course stops where the reach starts and runs on with it: the Columbia's mapped course
    /// stops at the head of its estuary, 80 km short of the sea.
    #[serde(default)]
    pub extends: bool,
}

fn splice_reach_m() -> f64 {
    SPLICE_REACH_M
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    #[allow(dead_code)]
    comment: String,
    reaches: Vec<Reach>,
}

impl Reach {
    /// Whether `(lat, lon)` lies in the box.
    pub fn contains(&self, lat: f64, lon: f64) -> bool {
        self.contains_with_margin(lat, lon, 0.0)
    }

    fn contains_with_margin(&self, lat: f64, lon: f64, by: f64) -> bool {
        let [w, s, e, n] = self.widened(by);
        (w..=e).contains(&lon) && (s..=n).contains(&lat)
    }

    /// Whether `(lat, lon)` lies within `reach_m` of the centreline.
    pub fn near_line(&self, lat: f64, lon: f64, reach_m: f64) -> bool {
        if !self.contains_with_margin(lat, lon, reach_m / METRES_PER_DEG * 2.0) {
            return false;
        }
        locate(&self.points, (lat, lon)).2 <= reach_m
    }

    fn check(&self) -> Result<(), Fault> {
        let [w, s, e, n] = self.bbox;
        if !(w < e && s < n && (-180.0..=180.0).contains(&w) && (-90.0..=90.0).contains(&s)) {
            return Err(Fault::rule("a bad box"));
        }
        if self.points.len() < 2 || self.source.trim().is_empty() {
            return Err(Fault::rule("needs two points and a source"));
        }
        if !(1.0..=10_000.0).contains(&self.splice_reach_m) {
            return Err(Fault::rule("a bad splice reach"));
        }
        // Every point in the box (a little rounding at its edges allowed).
        if let Some(p) = self
            .points
            .iter()
            .find(|[lat, lon]| !self.contains_with_margin(*lat, *lon, 1e-4))
        {
            return Err(Fault::rule(format!("{p:?} lies outside the box")));
        }
        Ok(())
    }

    fn widened(&self, by: f64) -> [f64; 4] {
        let [w, s, e, n] = self.bbox;
        [w - by, s - by, e + by, n + by]
    }
}

/// Parses `{ "comment", "reaches": [{ "id", "name", "bbox", "source", "splice_reach_m"?, "canyon"?,
/// "points" }] }`.
pub fn parse(json: &str) -> Result<Vec<Reach>, ReadError> {
    let t: Table = serde_json::from_str(json)?;
    for r in &t.reaches {
        r.check().map_err(|f| f.at(&r.id))?;
    }
    Ok(t.reaches)
}

/// The shipped reaches, parsed once. Their tests guarantee they parse.
pub fn shipped() -> &'static [Reach] {
    static REACHES: OnceLock<Vec<Reach>> = OnceLock::new();
    REACHES.get_or_init(|| parse(SURVEYED_REACHES_JSON).expect("the shipped reaches parse"))
}

/// The canyons at dams as reaches, less those a shipped reach already follows.
pub fn gorge_reaches() -> &'static [Reach] {
    static REACHES: OnceLock<Vec<Reach>> = OnceLock::new();
    REACHES.get_or_init(|| {
        let surveyed = |g: &&Gorge| {
            let near = |r: &Reach| {
                g.points
                    .iter()
                    .all(|p| r.near_line(p.lat(), p.lon(), HOLD_M))
            };
            shipped().iter().any(near)
        };
        gorges::shipped()
            .iter()
            .filter(|g| g.at_dam() && !surveyed(g))
            .flat_map(reaches_of)
            .collect()
    })
}

/// Every reach a mapped course may take: the shipped ones, then the dams' canyons.
pub fn all() -> impl Iterator<Item = &'static Reach> {
    shipped().iter().chain(gorge_reaches())
}

/// `gorge`'s line as reaches of at most [`GORGE_REACH_M`], each starting where the last ends.
fn reaches_of(gorge: &Gorge) -> Vec<Reach> {
    let points: Vec<[f64; 2]> = gorge.points.iter().map(|p| [p.lat(), p.lon()]).collect();
    let mut cuts = vec![0];
    let mut run_m = 0.0;
    for (i, w) in points.windows(2).enumerate() {
        let step_m = locate(&[w[0], w[0]], (w[1][0], w[1][1])).2;
        if run_m + step_m > GORGE_REACH_M {
            cuts.push(i);
            run_m = 0.0;
        }
        run_m += step_m;
    }
    cuts.push(points.len() - 1);
    let range = |k: usize, points: &[[f64; 2]]| {
        points
            .iter()
            .map(|p| p[k])
            .fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
    };
    cuts.windows(2)
        .map(|c| {
            let points = points[c[0]..=c[1]].to_vec();
            let ((south, north), (west, east)) = (range(0, &points), range(1, &points));
            Reach {
                id: gorge.id.clone(),
                name: gorge.name.clone(),
                bbox: [west, south, east, north],
                source: gorge.source.clone(),
                points,
                splice_reach_m: GORGE_SPLICE_REACH_M,
                extends: false,
                canyon: false,
            }
        })
        .collect()
}

/// Whether render direction `d` lies within [`HOLD_M`] of a reach's centreline: there
/// the region keeps a course line where it lies. Only near the line, not across its box: the
/// Seine loops back into the Paris box past Boulogne, and a course held there on the mapped
/// line kinked against its moved neighbours (2026-12-09 renders).
pub fn holds(d: DVec3) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(d)));
    all().any(|r| r.near_line(lat, lon, HOLD_M))
}

/// Whether render direction `d` lies within [`HOLD_M`] of a reach marked as a canyon.
pub fn in_canyon(d: DVec3) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(d)));
    let mut canyons = shipped().iter().filter(|r| r.canyon);
    canyons.any(|r| r.near_line(lat, lon, HOLD_M))
}

/// How far (m) past [`HOLD_M`] from a reach a river winds as freely as anywhere.
const WINDS_M: f64 = 3_000.0;

/// How freely a river winds of its own at render direction `d`, from 0 along a reach, whose bends
/// are the survey's, to 1 away from every reach.
pub fn winding(d: DVec3) -> f64 {
    let (lat, lon) = geo_to_latlon(render_to_geo(RenderDir(d)));
    let reach_m = HOLD_M + WINDS_M;
    let near = all().filter(|r| r.contains_with_margin(lat, lon, reach_m / METRES_PER_DEG * 2.0));
    let off_m = near
        .map(|r| locate(&r.points, (lat, lon)).2)
        .fold(reach_m, f64::min);
    let t = ((off_m - HOLD_M) / WINDS_M).max(0.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where `(lat, lon)` falls nearest on `points`: its segment, the fraction along it, and the
/// distance (m), in a plane about the point (a reach is a few tens of kilometres across).
pub fn locate(points: &[impl Copy + Into<[f64; 2]>], (lat, lon): (f64, f64)) -> (usize, f64, f64) {
    let k = lat.to_radians().cos();
    let xy = |[a, b]: [f64; 2]| ((b - lon) * k * METRES_PER_DEG, (a - lat) * METRES_PER_DEG);
    let mut best = (0, 0.0, f64::INFINITY);
    for (i, w) in points.windows(2).enumerate() {
        let (a, b) = (xy(w[0].into()), xy(w[1].into()));
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = dx * dx + dy * dy;
        let t = if len2 > 0.0 {
            (-(a.0 * dx + a.1 * dy) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let d = (a.0 + t * dx).hypot(a.1 + t * dy);
        if d < best.2 {
            best = (i, t, d);
        }
    }
    best
}

/// Splices `reaches` into a course's `points` (`(lat, lon)`, upstream first) where it takes
/// them ([module docs](self)): the course up to the segment where the reach's first end
/// falls, the reach, then the course from the segment after the one where its last end
/// falls. Whether that changed the course: a reach made of the course's own points only holds
/// it in place.
///
/// A course that starts or ends beside the reach (one mapped only below its reservoir) starts
/// or ends with the reach: its own first or last point would send it back past the reach's end.
pub fn splice<'a>(
    points: &mut Vec<(f64, f64)>,
    reaches: impl IntoIterator<Item = &'a Reach>,
) -> bool {
    let mut any = false;
    let mut course = bounds(points);
    for r in reaches {
        // Cheap tests first: the course's vertices near the box at all. Its own box alone turns
        // away nearly every one (each of 15,800 courses is offered over 200).
        let near = r.widened(r.splice_reach_m / METRES_PER_DEG * 2.0);
        if apart(course, near) || points.windows(2).all(|w| apart(bounds(w), near)) {
            continue;
        }
        let first = r.points[0];
        let last = r.points[r.points.len() - 1];
        let a = locate(points, (first[0], first[1]));
        if r.extends {
            if a.2 <= r.splice_reach_m && a.0 + 2 == points.len() && a.1 >= 1.0 {
                points.extend(r.points.iter().map(|&[lat, lon]| (lat, lon)));
                course = bounds(points);
                any = true;
            }
            continue;
        }
        let b = locate(points, (last[0], last[1]));
        if a.2.max(b.2) > r.splice_reach_m || (a.0, a.1) >= (b.0, b.1) {
            continue;
        }
        let starts = a.0 == 0 && a.1 <= 0.0;
        let ends = b.0 + 2 == points.len() && b.1 >= 1.0;
        let before = if starts { 0 } else { a.0 + 1 };
        let after = if ends { points.len() } else { b.0 + 1 };
        let mut out: Vec<(f64, f64)> = points[..before].to_vec();
        out.extend(r.points.iter().map(|&[lat, lon]| (lat, lon)));
        out.extend_from_slice(&points[after..]);
        // A course vertex the reach's first point lands on is not repeated.
        out.dedup();
        // A reach on the course's own points only holds it: nothing is spliced.
        if out != *points {
            *points = out;
            course = bounds(points);
            any = true;
        }
    }
    any
}

/// The box round `points` (`(lat, lon)`): `[west, south, east, north]`.
fn bounds(points: &[(f64, f64)]) -> [f64; 4] {
    let none = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    points.iter().fold(none, |[w, s, e, n], &(lat, lon)| {
        [w.min(lon), s.min(lat), e.max(lon), n.max(lat)]
    })
}

/// Whether two boxes share no point.
fn apart(a: [f64; 4], b: [f64; 4]) -> bool {
    a[3] < b[1] || a[1] > b[3] || a[2] < b[0] || a[0] > b[2]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};

    fn reach() -> Reach {
        Reach {
            id: "t".into(),
            name: "test".into(),
            bbox: [2.0, 48.0, 2.2, 48.2],
            source: "test".into(),
            points: vec![[48.0, 2.1], [48.1, 2.15], [48.2, 2.1]],
            splice_reach_m: SPLICE_REACH_M,
            extends: false,
            canyon: false,
        }
    }

    #[test]
    fn the_shipped_reaches_parse_and_the_seine_passes_north_west_of_the_eiffel_tower() {
        let reaches = shipped();
        let paris = reaches.iter().find(|r| r.id == "paris").expect("Paris");
        // The tower's centre (48.85826 N, 2.29451 E) lies on the left bank: the channel's
        // nearest point lies north-west of it, about 300 m off (Pont d'Iena).
        let pts: Vec<(f64, f64)> = paris.points.iter().map(|&[a, b]| (a, b)).collect();
        let (i, t, d) = locate(&pts, (48.85826, 2.29451));
        assert!((250.0..350.0).contains(&d), "{d} m");
        let (p, q) = (pts[i], pts[i + 1]);
        let foot = (p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1));
        assert!(foot.0 > 48.85826 && foot.1 < 2.29451, "{foot:?}");
        // Held on the channel at Pont d'Iena, not at the tower 300 m off it, nor inside the
        // Boulogne loop, nor in London.
        let held = |lat, lon| holds(geo_to_render(latlon_to_geo(lat, lon)).0);
        assert!(held(foot.0, foot.1));
        assert!(!held(48.85826, 2.29451));
        assert!(!held(48.835, 2.25));
        assert!(!held(51.5, -0.12));
    }

    #[test]
    fn a_river_winds_of_its_own_only_away_from_the_reaches() {
        let winds = |lat, lon| winding(geo_to_render(latlon_to_geo(lat, lon)).0);
        // Under the Gateway Arch, 1.6 km past the end of its reach, and in Memphis.
        assert_eq!(winds(38.6246, -90.1802), 0.0);
        assert!((0.2..0.8).contains(&winds(38.6903, -90.1863)));
        assert_eq!(winds(35.15, -90.07), 1.0);
    }

    /// Bowdoin Canyon under Churchill Falls is marked as one, from the brink down; the river over
    /// the falls, and Paris, are not. Each canyon's ground has its box of fine relief.
    #[test]
    fn a_canyon_is_held_by_the_ground() {
        let at = |lat: f64, lon: f64| geo_to_render(latlon_to_geo(lat, lon)).0;
        assert!(in_canyon(at(53.59271, -64.27310)) || in_canyon(at(53.5591, -64.2736)));
        assert!(!in_canyon(at(53.6224, -64.3535)), "over the falls");
        assert!(!in_canyon(at(48.8590, 2.2925)), "Paris");
        let relief = crate::region::fine_relief::shipped();
        for r in shipped().iter().filter(|r| r.canyon) {
            // The Unknown River's reach starts on the plateau, short of its gorge.
            let held = |&&[lat, lon]: &&[f64; 2]| relief.boxes.iter().any(|b| b.holds(lat, lon));
            let share = r.points.iter().filter(held).count() as f64 / r.points.len() as f64;
            assert!(share > 0.8, "{}: {share}", r.id);
        }
    }

    #[test]
    fn both_course_tables_carry_the_seine_through_paris() {
        // The hybrid table (through 250 years BP) and the historical baseline each have one
        // course that takes the Paris reach whole.
        use crate::hydrology::today_rivers::{parse_today_rivers, today_rivers_json};
        let paris: Vec<(f64, f64)> = shipped()
            .iter()
            .find(|r| r.id == "paris")
            .expect("Paris")
            .points
            .iter()
            .map(|&[a, b]| (a, b))
            .collect();
        for json in [
            today_rivers_json(),
            crate::packed::packed_text!("hydrology/rivers_today.json"),
        ] {
            let rivers = parse_today_rivers(json).expect("the table parses");
            let taking: Vec<_> = rivers
                .iter()
                .filter(|r| r.points.windows(paris.len()).any(|w| w == paris.as_slice()))
                .collect();
            assert_eq!(
                taking.len(),
                1,
                "{:?}",
                taking.iter().map(|r| &r.name).collect::<Vec<_>>()
            );
        }
    }

    /// One straight chord ran under Rome's streets, hundreds of metres off the river's bends (the
    /// pictures of 1776, 2026-12-25).
    #[test]
    fn both_course_tables_carry_the_tiber_round_romes_bends() {
        use crate::hydrology::today_rivers::{parse_today_rivers, today_rivers_json};
        for json in [
            today_rivers_json(),
            crate::packed::packed_text!("hydrology/rivers_today.json"),
        ] {
            let rivers = parse_today_rivers(json).expect("the table parses");
            // The bridge, and the bend round Trastevere, 400 m east of the chord.
            for at in [(41.90183, 12.46646), (41.8907, 12.4750)] {
                let off = rivers.iter().map(|r| locate(&r.points, at).2);
                let off = off.fold(f64::INFINITY, f64::min);
                assert!(off < 60.0, "{off} m from {at:?}");
            }
        }
    }

    #[test]
    fn both_course_tables_carry_the_yamuna_east_of_the_red_fort() {
        use crate::hydrology::today_rivers::{parse_today_rivers, today_rivers_json};
        let delhi = shipped().iter().find(|r| r.id == "delhi").expect("Delhi");
        let pts: Vec<(f64, f64)> = delhi.points.iter().map(|&[a, b]| (a, b)).collect();
        // At Red Fort (28.656, 77.241), the Yamuna centreline lies east (> 77.255 at Red Fort latitude).
        let (i, t, d) = locate(&pts, (28.656, 77.241));
        let (p, q) = (pts[i], pts[i + 1]);
        let foot = (p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1));
        assert!(foot.1 > 77.242 && d > 500.0, "{foot:?} ({d} m)");
        let at_fort_lat = pts
            .iter()
            .min_by(|a, b| (a.0 - 28.656).abs().total_cmp(&(b.0 - 28.656).abs()))
            .unwrap();
        assert!(at_fort_lat.1 > 77.255, "{at_fort_lat:?}");
        for json in [
            today_rivers_json(),
            crate::packed::packed_text!("hydrology/rivers_today.json"),
        ] {
            let rivers = parse_today_rivers(json).expect("the table parses");
            let taking: Vec<_> = rivers
                .iter()
                .filter(|r| r.points.windows(pts.len()).any(|w| w == pts.as_slice()))
                .collect();
            assert_eq!(taking.len(), 1, "expected 1 Yamuna taking Delhi reach");
        }
    }

    #[test]
    fn both_course_tables_carry_the_tigris_past_the_mustansiriya() {
        use crate::hydrology::today_rivers::{parse_today_rivers, today_rivers_json};
        let baghdad = shipped()
            .iter()
            .find(|r| r.id == "baghdad")
            .expect("Baghdad");
        let pts: Vec<(f64, f64)> = baghdad.points.iter().map(|&[a, b]| (a, b)).collect();
        // The Mustansiriya (33.33853, 44.38986) stands on the east bank: the channel runs about
        // 150 m west of it, where the tables' courses ran over 550 m off.
        let (i, t, d) = locate(&pts, (33.33853, 44.38986));
        let (p, q) = (pts[i], pts[i + 1]);
        let foot = (p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1));
        assert!(d < 250.0 && foot.1 < 44.38986, "{foot:?} ({d} m)");
        for json in [
            today_rivers_json(),
            crate::packed::packed_text!("hydrology/rivers_today.json"),
        ] {
            let rivers = parse_today_rivers(json).expect("the table parses");
            let taking = rivers
                .iter()
                .filter(|r| r.points.windows(pts.len()).any(|w| w == pts.as_slice()))
                .count();
            assert_eq!(taking, 1, "expected 1 Tigris taking the Baghdad reach");
        }
    }

    #[test]
    fn the_arda_and_maritsa_take_the_surveyed_bends_in_thrace() {
        use crate::hydrology::today_rivers::{parse_today_rivers, today_rivers_json};
        let rivers = parse_today_rivers(today_rivers_json()).unwrap();
        for id in ["lower-arda", "maritsa-thrace"] {
            let reach = shipped().iter().find(|r| r.id == id).unwrap();
            let points: Vec<_> = reach.points.iter().map(|&[lat, lon]| (lat, lon)).collect();
            let count = rivers
                .iter()
                .filter(|r| r.points.windows(points.len()).any(|w| w == points))
                .count();
            assert_eq!(count, 1, "{id}");
        }
    }

    #[test]
    fn coarse_courses_leave_central_berlin_and_downtown_st_louis_dry() {
        use crate::hydrology::today_rivers::{parse_today_rivers, today_rivers_json};
        let hybrid = today_rivers_json();
        let historical = crate::packed::packed_text!("hydrology/rivers_today.json");
        for (source, id, old, clearance_m) in [
            (hybrid, "berlin-spree", (52.516773, 13.377763), 275.),
            (
                hybrid,
                "st-louis-mississippi",
                (38.630792, -90.201349),
                1900.,
            ),
            (
                historical,
                "st-louis-mississippi",
                (38.630792, -90.201349),
                1900.,
            ),
        ] {
            let reach = shipped().iter().find(|r| r.id == id).unwrap();
            let points: Vec<_> = reach.points.iter().map(|&[lat, lon]| (lat, lon)).collect();
            let rivers = parse_today_rivers(source).unwrap();
            let mut taking = rivers
                .iter()
                .filter(|r| r.points.windows(points.len()).any(|w| w == points));
            let river = taking.next().expect("survey replaces this coarse course");
            assert!(taking.next().is_none(), "{id}");
            assert!(locate(&river.points, old).2 > clearance_m, "{id}");
        }
    }

    #[test]
    fn the_urubamba_loops_round_machu_picchu() {
        // Only the hybrid table carries the Urubamba; its course takes the reach whole, so
        // the river runs round the site's ridge, 400 m or more from its plaza, not past it.
        use crate::hydrology::today_rivers::{parse_today_rivers, today_rivers_json};
        let reach: Vec<(f64, f64)> = shipped()
            .iter()
            .find(|r| r.id == "machu-picchu")
            .expect("Machu Picchu")
            .points
            .iter()
            .map(|&[a, b]| (a, b))
            .collect();
        let rivers = parse_today_rivers(today_rivers_json()).expect("the table parses");
        let taking = rivers
            .iter()
            .filter(|r| r.points.windows(reach.len()).any(|w| w == reach.as_slice()))
            .count();
        assert_eq!(taking, 1);
        let (_, _, d) = locate(&reach, (-13.1634, -72.5450));
        assert!(d > 400.0, "{d} m");
    }

    #[test]
    fn the_yangtze_runs_through_the_three_gorges_dams_spillway() {
        // Both course tables take the reach whole, and it crosses the dam's middle (its
        // spillway), not past the dam's north-east end as the mapped course did.
        use crate::hydrology::today_rivers::{parse_today_rivers, today_rivers_json};
        let reach: Vec<(f64, f64)> = shipped()
            .iter()
            .find(|r| r.id == "three-gorges")
            .expect("Three Gorges")
            .points
            .iter()
            .map(|&[a, b]| (a, b))
            .collect();
        for json in [
            today_rivers_json(),
            include_str!("../../../../data/hydrology/rivers_today.json"),
        ] {
            let rivers = parse_today_rivers(json).expect("the table parses");
            let taking = rivers
                .iter()
                .filter(|r| r.points.windows(reach.len()).any(|w| w == reach.as_slice()))
                .count();
            assert_eq!(taking, 1);
        }
        let (_, _, d) = locate(&reach, (30.8232, 111.0030));
        assert!(d < 50.0, "{d} m");
    }

    #[test]
    fn the_min_runs_under_the_leshan_buddhas_feet() {
        // Both course tables take the Dadu-into-the-Min reach whole, and the hybrid table's
        // upper Min takes its reach down to the same confluence; the upper Min passes
        // the surveyed head of the seated figure just before the confluence.
        use crate::hydrology::today_rivers::{parse_today_rivers, today_rivers_json};
        let reach = |id: &str| -> Vec<(f64, f64)> {
            shipped()
                .iter()
                .find(|r| r.id == id)
                .expect(id)
                .points
                .iter()
                .map(|&[a, b]| (a, b))
                .collect()
        };
        let (lower, upper) = (reach("leshan"), reach("leshan-upper-min"));
        let taking = |json: &str, r: &[(f64, f64)]| {
            parse_today_rivers(json)
                .expect("the table parses")
                .iter()
                .filter(|c| c.points.windows(r.len()).any(|w| w == r))
                .count()
        };
        let baseline = include_str!("../../../../data/hydrology/rivers_today.json");
        assert_eq!(taking(today_rivers_json(), &lower), 1);
        assert_eq!(taking(baseline, &lower), 1);
        assert_eq!(taking(today_rivers_json(), &upper), 1);
        assert!(lower.contains(upper.last().unwrap()));
        let (_, _, d) = locate(&upper, (29.5469169, 103.7693136));
        assert!(d < 60.0, "{d} m");
    }

    #[test]
    fn a_course_through_the_box_takes_the_reach_and_keeps_the_rest() {
        // A straight course south to north, 2 km west of the reach.
        let mut course = vec![(47.8, 2.08), (48.05, 2.08), (48.15, 2.08), (48.4, 2.08)];
        assert!(splice(&mut course, &[reach()]));
        assert_eq!(
            course,
            vec![
                (47.8, 2.08),
                (48.0, 2.1),
                (48.1, 2.15),
                (48.2, 2.1),
                (48.4, 2.08)
            ]
        );
        // Run the other way (downstream is south), the reach's ends fall out of order: no
        // splice.
        let mut back = vec![(48.4, 2.08), (47.8, 2.08)];
        assert!(!splice(&mut back, &[reach()]));
        // A course 10 km away takes nothing.
        let mut far = vec![(47.8, 1.95), (48.4, 1.95)];
        let before = far.clone();
        assert!(!splice(&mut far, &[reach()]));
        assert_eq!(far, before);
        // One passing near only one end takes nothing.
        let mut tributary = vec![(47.9, 2.3), (48.0, 2.11)];
        assert!(!splice(&mut tributary, &[reach()]));
    }

    /// The Qinhuai's mapped course stopped 9 km short of the Yangtze, across walled Nanjing
    /// (the owner's shot of 1950). With the reach one course, and no other, runs round the wall
    /// to the Yangtze and ends there.
    #[test]
    fn the_qinhuai_runs_round_nanjing_to_the_yangtze() {
        let reach = shipped().iter().find(|r| r.id == "nanjing").expect("it");
        let mouth = *reach.points.last().expect("points");
        let table = crate::hydrology::today_rivers::shipped_today_rivers();
        let taking: Vec<_> = table
            .iter()
            .filter(|r| {
                let on = |p: &[f64; 2]| r.points.contains(&(p[0], p[1]));
                on(&reach.points[0]) || on(&mouth)
            })
            .collect();
        let [qinhuai] = taking[..] else {
            panic!("{} courses take it", taking.len());
        };
        assert_eq!(qinhuai.points.last(), Some(&(mouth[0], mouth[1])));
        let from = qinhuai.points.len() - reach.points.len();
        let taken: Vec<[f64; 2]> = qinhuai.points[from..].iter().map(|p| [p.0, p.1]).collect();
        assert_eq!(taken, reach.points, "the reach whole, nothing after it");
        let to_yangtze = table
            .iter()
            .filter(|r| r.name == "Yangtze")
            .map(|r| locate(&r.points, (mouth[0], mouth[1])).2)
            .fold(f64::INFINITY, f64::min);
        assert!(to_yangtze < 300.0, "{to_yangtze} m short of the Yangtze");
    }

    #[test]
    fn a_course_starting_or_ending_beside_the_reach_starts_or_ends_with_it() {
        let line = [(48.0, 2.1), (48.1, 2.15), (48.2, 2.1)];
        // One mapped only from 1 km past the reach's start: its own first point would send the
        // river back upstream.
        let mut starts = vec![(48.01, 2.1), (48.15, 2.12), (48.4, 2.1)];
        assert!(splice(&mut starts, &[reach()]));
        assert_eq!(starts[..3], line);
        assert_eq!(starts[3..], [(48.4, 2.1)]);
        // One mapped only to 1 km before its end.
        let mut ends = vec![(47.8, 2.1), (48.05, 2.12), (48.19, 2.1)];
        assert!(splice(&mut ends, &[reach()]));
        assert_eq!(ends[..1], [(47.8, 2.1)]);
        assert_eq!(ends[1..], line);
    }

    #[test]
    fn a_course_that_stops_where_the_reach_starts_runs_on_with_it() {
        let on = Reach {
            extends: true,
            ..reach()
        };
        let [first, last] = [on.points[0], on.points[on.points.len() - 1]];
        let mut stops = vec![(first[0] - 0.3, first[1] - 0.3), (first[0], first[1])];
        assert!(splice(&mut stops, [&on]));
        assert_eq!(stops.last(), Some(&(last[0], last[1])));
        // Not one that passes it.
        let mut passes = vec![
            (first[0] - 0.3, first[1] - 0.3),
            (first[0], first[1]),
            (first[0] + 0.3, first[1] - 0.3),
        ];
        assert!(!splice(&mut passes, [&on]));
    }

    /// Short of the sea its basin was led out another way, and the Willamette round its falls.
    #[test]
    fn the_columbia_runs_on_to_its_estuary() {
        use crate::hydrology::today_rivers::{TodayRiver, parse_today_rivers, today_rivers_json};
        for json in [
            today_rivers_json(),
            crate::packed::packed_text!("hydrology/rivers_today.json"),
        ] {
            let table = parse_today_rivers(json).unwrap();
            let ends = |r: &&TodayRiver| {
                let (lat, lon) = r.points[r.points.len() - 1];
                r.name == "Columbia" && (46.2..46.3).contains(&lat) && lon < -123.46
            };
            assert_eq!(table.iter().filter(ends).count(), 1);
        }
    }

    #[test]
    fn the_mapped_rivers_run_through_the_dams_canyons() {
        use crate::hydrology::today_rivers::{shipped_today_rivers, small_courses};
        for id in ["gdw-95", "gdw-208", "gdw-163", "gdw-334", "gdw-7209"] {
            let reach = gorge_reaches().iter().find(|r| r.id == id).expect(id);
            let line: Vec<_> = reach.points.iter().map(|&[lat, lon]| (lat, lon)).collect();
            let taking = shipped_today_rivers()
                .iter()
                .chain(small_courses())
                .filter(|r| r.points.windows(line.len()).any(|w| w == line))
                .count();
            assert!(taking > 0, "{id}: no course takes the canyon");
        }
        // A city's banks are no dam's canyon.
        assert!(gorge_reaches().iter().all(|r| r.id != "berlin-spreebogen"));
    }

    /// Before 1776 the Qinhuai ran in a straight line through Nanjing's wall (Tony's question,
    /// 2026-12-25): the past eras' small courses left out every course that takes a surveyed
    /// reach.
    #[test]
    fn the_past_small_courses_take_the_surveyed_reaches() {
        use crate::hydrology::today_rivers::small_courses;
        for (id, at) in [
            ("nanjing", (31.844, 118.915)),
            ("berlin-spree", (51.906, 13.931)),
            ("machu-picchu", (-13.94, -70.977)),
        ] {
            let reach = shipped().iter().find(|r| r.id == id).expect(id);
            let line: Vec<_> = reach.points.iter().map(|&[lat, lon]| (lat, lon)).collect();
            let course = small_courses()
                .iter()
                .find(|r| r.points[0] == at)
                .unwrap_or_else(|| panic!("{id}: no small course"));
            assert!(
                course.points.windows(line.len()).any(|w| w == line),
                "{id}: off the reach"
            );
        }
    }

    #[test]
    fn a_long_canyon_is_cut_into_reaches_that_join() {
        let gorge = gorges::shipped()
            .iter()
            .find(|g| g.id == "black-canyon")
            .unwrap();
        let reaches = reaches_of(gorge);
        assert!(reaches.len() > 2, "{}", reaches.len());
        for w in reaches.windows(2) {
            assert_eq!(w[0].points.last(), w[1].points.first());
        }
        let points: usize = reaches.iter().map(|r| r.points.len() - 1).sum();
        assert_eq!(points + 1, gorge.points.len());
        for r in &reaches {
            assert!(r.check().is_ok());
            let steps = r.points.windows(2);
            let length_m: f64 = steps
                .map(|w| locate(&[w[0], w[0]], (w[1][0], w[1][1])).2)
                .sum();
            assert!(length_m <= GORGE_REACH_M + 1.0, "{length_m} m");
        }
    }

    #[test]
    fn a_reach_on_the_courses_own_points_changes_nothing() {
        let mut own = reach();
        own.points = vec![[48.05, 2.02], [48.1, 2.1], [48.15, 2.15]];
        let course = vec![
            (47.9, 1.9),
            (48.05, 2.02),
            (48.1, 2.1),
            (48.15, 2.15),
            (48.4, 2.4),
        ];
        let mut spliced = course.clone();
        assert!(!splice(&mut spliced, &[own]));
        assert_eq!(spliced, course);
    }

    #[test]
    fn a_reach_must_lie_in_its_box_and_cite_its_source() {
        let mut r = reach();
        r.points.push([48.5, 2.1]);
        assert!(r.check().is_err());
        let mut r = reach();
        r.source = " ".into();
        assert!(r.check().is_err());
        let mut r = reach();
        r.bbox = [2.2, 48.0, 2.0, 48.2];
        assert!(r.check().is_err());
        assert!(reach().check().is_ok());
    }

    #[test]
    fn aswan_reach_parses_and_pins_dam_channel() {
        let aswan = shipped()
            .iter()
            .find(|r| r.id == "aswan")
            .expect("aswan reach present");
        assert!(aswan.check().is_ok());
        assert!(aswan.near_line(24.0361728, 32.8738705, 50.0));
        let dir = crate::geo::geo_to_render(crate::geo::latlon_to_geo(24.0361728, 32.8738705)).0;
        assert!(holds(dir));
    }

    #[test]
    fn cairo_reach_splices_into_nile_past_tahrir() {
        use crate::hydrology::today_rivers::{parse_today_rivers, today_rivers_json};
        let cairo = shipped()
            .iter()
            .find(|r| r.id == "cairo")
            .expect("cairo reach present");
        assert!(cairo.check().is_ok());
        assert!(cairo.near_line(30.044, 31.230, 120.0));
        let dir = crate::geo::geo_to_render(crate::geo::latlon_to_geo(30.044, 31.230)).0;
        assert!(holds(dir));
        let line: Vec<_> = cairo.points.iter().map(|&[lat, lon]| (lat, lon)).collect();
        for json in [
            today_rivers_json(),
            crate::packed::packed_text!("hydrology/rivers_today.json"),
        ] {
            let table = parse_today_rivers(json).unwrap();
            let spliced = table
                .iter()
                .filter(|r| r.name == "Nile")
                .any(|r| r.points.windows(line.len()).any(|w| w == line));
            assert!(spliced, "cairo reach did not splice into Nile");
        }
    }
}
