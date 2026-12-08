//! Dated landing areas, the aircraft that use them and their schedules. All
//! distances are metres.
mod fleet;
mod schedule;
pub use fleet::{Airframe, Engines, Fleet, Gear, Model, Region, Tail, Tier, Wake, Wing};
pub use schedule::{DAY, DaySchedule, Flight, Relation, Stand, Turnaround};

use crate::{
    geo::{geo_to_render, latlon_to_geo},
    region::grid::{RegionGrid, RegionSpec},
};
use bevy_math::DVec2;
use std::sync::OnceLock;

#[derive(serde::Deserialize)]
struct Record(i32, String, f64, Vec<[f64; 7]>, #[serde(default)] [f64; 2]);
fn catalog() -> &'static [Record] {
    static DATA: OnceLock<Vec<Record>> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../data/aviation/fields.json"))
            .expect("baked airfields")
    })
}
/// Half the region's width, beyond which a strip is not drawn or graded.
const REGION_HALF: f64 = 157000.;
#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub key: &'static str,
    pub year: i32,
    pub a: DVec2,
    pub dir: DVec2,
    pub length: f64,
    pub width: f64,
    pub height: f64,
    pub surface: u8,
    pub primary: bool,
    /// Whether the strip carries scheduled traffic.
    pub active: bool,
}
/// One field at one stop: its strips, its fleet and what its scheduler needs.
#[derive(Clone, Debug)]
pub struct Airport {
    pub key: &'static str,
    pub year: i32,
    pub daily: f64,
    pub tier: Tier,
    pub fleet: Fleet,
    /// Every strip the region's frame can place, including any past its edge.
    pub strips: Vec<Strip>,
    seed: u64,
    /// Indices of the active strips, primary first.
    runways: Vec<usize>,
    /// How each pair of active strips constrains the other.
    relation: Vec<Vec<Relation>>,
    /// The stand beside each active strip, for each direction of use.
    stands: Vec<[Stand; 2]>,
}
pub fn airports(spec: &RegionSpec) -> Vec<Airport> {
    let year = 2026 - spec.snapshot.0.round() as i32;
    if !matches!(year, 1929 | 1991 | 2026) {
        return Vec::new();
    }
    let basis = spec.frame().basis();
    let center_lat = crate::geo::geo_to_latlon(crate::geo::render_to_geo(spec.center)).0;
    let mut out = vec![];
    for Record(date, key, daily, rows, mix) in catalog() {
        if year != *date || (rows[0][0] - center_lat).abs() > 2.4 {
            continue;
        }
        let first = geo_to_render(latlon_to_geo(rows[0][0], rows[0][1]));
        if first.0.distance_squared(spec.center.0) > 0.0016 {
            continue;
        }
        let point = |x, y| {
            basis
                .dir_to_local(geo_to_render(latlon_to_geo(x, y)))
                .map(|(x, z)| DVec2::new(x, z))
        };
        let active = rows
            .iter()
            .take_while(|r| {
                (r[0] - r[2]).hypot((r[1] - r[3]) * r[0].to_radians().cos()) * 111195. > 1800.
            })
            .count()
            .max(1);
        let mut strips = vec![];
        for (i, &[lat, lon, endlat, endlon, width, height, surface]) in rows.iter().enumerate() {
            let (Some(a), Some(b)) = (point(lat, lon), point(endlat, endlon)) else {
                continue;
            };
            let length = a.distance(b);
            if length < 400. {
                continue;
            }
            strips.push(Strip {
                key,
                year,
                a,
                dir: (b - a) / length,
                length,
                width,
                height,
                surface: surface as u8,
                primary: i == 0,
                active: i < active,
            });
        }
        if !strips.iter().any(Strip::inside) {
            continue;
        }
        let seed = key
            .bytes()
            .fold(u64::from(spec.seed) ^ (year as u64) << 32, |v, b| {
                (v ^ u64::from(b)).wrapping_mul(0x100000001b3)
            });
        let longest = strips
            .iter()
            .filter(|s| s.active)
            .map(|s| s.length)
            .fold(0., f64::max);
        let surface = rows[0][6] as u8;
        let tier = fleet::tier(year, *daily, longest, surface);
        let region = fleet::region(key, rows[0][0], rows[0][1], year);
        out.push(Airport::new(
            key,
            year,
            *daily,
            tier,
            Fleet::of(key, year, region, tier, *mix),
            strips,
            seed,
        ));
    }
    out
}
/// The strips inside the region, for grading and clearances.
pub fn strips(spec: &RegionSpec) -> Vec<Strip> {
    airports(spec)
        .into_iter()
        .flat_map(|a| a.strips)
        .filter(Strip::inside)
        .collect()
}
impl Strip {
    /// Whether the strip lies inside the region, where it is drawn and graded.
    pub fn inside(&self) -> bool {
        self.a.abs().max_element() <= REGION_HALF
    }
    pub fn point(&self, x: f64, z: f64) -> DVec2 {
        self.a + self.dir * x + self.dir.perp() * z
    }
    pub fn distance(&self, p: DVec2) -> f64 {
        p.distance(self.a + self.dir * (p - self.a).dot(self.dir).clamp(0., self.length))
    }
    pub fn reserve(&self, p: DVec2) -> bool {
        self.surface != 2 && self.distance(p) < self.clearance()
    }
    /// The half-width (m) of the ground the strip reserves round its centre line.
    pub fn clearance(&self) -> f64 {
        if self.key == "EGLL" {
            800.
        } else {
            self.width.max(175.)
        }
    }
}
/// Bake the grade into the same field read by CPU collision and GPU terrain.
/// Preserve rivers and open water except for the two dated harbour runways.
pub fn grade(grid: &mut RegionGrid) {
    let f = &mut grid.inner;
    let n = f.res() as usize;
    let step = f.size_m / (n - 1) as f64;
    if step > 320. {
        return;
    }
    for r in strips(&grid.spec) {
        if r.surface == 2 {
            continue;
        }
        let end = r.point(r.length, 0.);
        let size = f.size_m;
        let idx = |v: f64| ((v + size / 2.) / step).clamp(0., (n - 1) as f64) as usize;
        let extra = r.clearance() - 175.;
        let lo = r.a.min(end) - DVec2::splat(900. + extra);
        let hi = r.a.max(end) + DVec2::splat(900. + extra);
        for row in idx(lo.y)..=idx(hi.y) {
            for col in idx(lo.x)..=idx(hi.x) {
                let i = row * n + col;
                let (x, z) = f.local_of(row as u32, col as u32);
                let d = (r.distance(DVec2::new(x, z)) - extra).max(0.);
                if d > 850. || f.is_river(i) {
                    continue;
                }
                // The historic Kai Tak runway projected into Kowloon Bay.
                // The region DEM cannot resolve the water on both sides of
                // its narrow embankment. Keep a graded strip plus a shoulder
                // of one texel, then restore the harbour along its outer end.
                if r.key == "KAI" && r.year == 1991 {
                    let local = DVec2::new(x, z) - r.a;
                    let along = local.dot(r.dir);
                    let across = local.dot(r.dir.perp());
                    let outer = if across > 0. { 835. } else { 690. };
                    if along > 800. && d > 360. && d < outer {
                        f.elevation_m_mut()[i] = -6.;
                        f.water_level_m_mut()[i] = 0.;
                        f.ecology_mut()[i][3] = 0;
                        f.landuse_mut()[i] = [0; 4];
                        f.surface_mut()[i][3] |= crate::region::grid::SURFACE_SHORE;
                        continue;
                    }
                }
                let h = f.elevation_m()[i];
                let wet = h <= f.water_level_m()[i];
                if wet && (!matches!(r.key, "VHHH" | "KAI") || d > 360.) {
                    continue;
                }
                let w = ((850. - d) / 320.).min(1.) as f32;
                f.elevation_m_mut()[i] = h + (r.height as f32 - h) * w;
                if d < 530. {
                    f.ecology_mut()[i][3] = 0;
                }
                if d < 220. {
                    f.landuse_mut()[i] = [0, 0, 0, 255];
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;
    fn spec(year: i32, lat: f64, lon: f64) -> RegionSpec {
        RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp((2026 - year) as f64),
            7,
        )
    }
    fn local(year: i32, lat: f64, lon: f64) -> Vec<Strip> {
        strips(&spec(year, lat, lon))
    }
    fn field(year: i32, lat: f64, lon: f64, key: &str) -> Airport {
        airports(&spec(year, lat, lon))
            .into_iter()
            .find(|a| a.key == key)
            .unwrap_or_else(|| panic!("{key}"))
    }
    #[test]
    fn eras() {
        assert!(local(1776, 51., 0.).is_empty());
        for (year, yes, no) in [
            (1929, "CROYDON", "EGLL"),
            (1991, "EGLL", "CROYDON"),
            (2026, "EGLL", "CROYDON"),
        ] {
            let s = local(year, 51.47, -0.46);
            assert!(s.iter().any(|r| r.key == yes));
            assert!(s.iter().all(|r| r.key != no));
        }
        for (year, key) in [(1929, "KAI"), (1991, "KAI"), (2026, "VHHH")] {
            assert!(local(year, 22.3, 114.).iter().any(|r| r.key == key));
        }
    }
    fn types(a: &Airport, days: std::ops::Range<i64>) -> Vec<Model> {
        days.flat_map(|d| a.schedule(d).turnarounds)
            .map(|t| t.model)
            .collect()
    }
    #[test]
    fn us_airmail_network() {
        for (lat, lon, key, landings) in [
            (41.786, -87.752, "CHICAGO-MUNICIPAL", 45340.),
            (40.702, -74.167, "NEWARK", 28000.),
            (37.73, -122.219, "OAKLAND", 85000.),
        ] {
            let a = field(1929, lat, lon, key);
            assert!((a.daily * 365. - 2. * landings).abs() < 0.01);
            let year: u32 = (0..365).map(|d| a.schedule(d).movements()).sum();
            assert!(
                (f64::from(year) / (2. * landings) - 1.).abs() < 0.01,
                "{key} {year}"
            );
        }
        let ford = types(&field(1929, 42.30, -83.22, "FORD-DEARBORN"), 0..20);
        assert!(!ford.is_empty() && ford.iter().all(|&m| m == Model::FordTrimotor));
        let chicago = types(&field(1929, 41.786, -87.752, "CHICAGO-MUNICIPAL"), 0..2);
        assert!(chicago.contains(&Model::Boeing40) && chicago.contains(&Model::FordTrimotor));
        let crissy = types(&field(1929, 37.80, -122.46, "CRISSY"), 0..40);
        assert!(crissy.contains(&Model::RyanM1) && crissy.contains(&Model::Boeing40));
        assert_eq!(field(1929, 41.64, -91.55, "IOWA-CITY").daily, 4.);
        assert!(
            local(1929, 41.86, -87.84)
                .iter()
                .all(|r| !matches!(r.key, "MAYWOOD" | "KORD"))
        );
        assert!(
            local(1929, 40.7, -74.)
                .iter()
                .all(|r| !matches!(r.key, "KLGA" | "KJFK"))
        );
    }
    #[test]
    fn replay_does_not_depend_on_what_was_asked_before() {
        let a = field(2026, 51.47, -0.46, "EGLL");
        let days = [a.schedule(-1), a.schedule(0), a.schedule(1)];
        let refs: Vec<_> = days.iter().collect();
        let at = |t| {
            a.flights(&refs, t)
                .into_iter()
                .map(|f| (f.slot, f.position))
                .collect::<Vec<_>>()
        };
        let expected = at(401.);
        assert!(!expected.is_empty());
        let _ = at(75000.);
        assert_eq!(expected, at(401.));
        assert_eq!(a.schedule(0), days[1]);
        // The same field seen from a neighbouring region keeps its events.
        let b = field(2026, 51.2, -0.1, "EGLL");
        let ids = |s: DaySchedule| {
            s.turnarounds
                .iter()
                .map(|t| (t.id, t.model))
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(a.schedule(3)), ids(b.schedule(3)));
    }
    #[test]
    fn turnarounds_land_park_and_leave_continuously() {
        for (year, lat, lon, key) in [
            (2026, 51.47, -0.46, "EGLL"),
            (1991, 22.31, 114.2, "KAI"),
            (1929, 51.356, -0.13, "CROYDON"),
        ] {
            let a = field(year, lat, lon, key);
            let day = a.schedule(0);
            for t in day.turnarounds.iter().take(40) {
                let s = &a.strips[t.strip];
                let mut last = a.pose(t, t.land - 60.).unwrap().position;
                let mut now = t.land - 60.;
                while now < t.depart + 60. {
                    now += 0.25;
                    let p = a.pose(t, now).unwrap();
                    let step = p.position.distance(last);
                    assert!(step < 0.25 * 90., "{key} jumped {step} at {now}");
                    last = p.position;
                }
                let touch = a.pose(t, t.land).unwrap();
                assert_eq!(touch.position.y, s.height);
                // Touchdown is near the threshold the day's flow uses.
                let threshold = if t.reversed {
                    s.point(s.length, 0.)
                } else {
                    s.a
                };
                assert!(
                    DVec2::new(touch.position.x, touch.position.z).distance(threshold)
                        < s.length * 0.2
                );
                assert!(a.pose(t, t.depart + 600.).is_none());
            }
        }
    }
    fn overlaps(a: (f64, f64), b: (f64, f64)) -> bool {
        a.0 < b.1 && b.0 < a.1
    }
    /// No two movements share a runway, an intersection or a close-parallel lane.
    fn assert_separated(a: &Airport, day: &DaySchedule) {
        let pos = |strip| a.runways().iter().position(|&s| s == strip).unwrap();
        for (i, x) in day.turnarounds.iter().enumerate() {
            for y in &day.turnarounds[i + 1..] {
                let (r, q) = (pos(x.strip), pos(y.strip));
                for (k, xi) in a.occupancy(x).iter().enumerate() {
                    for (l, yi) in a.occupancy(y).iter().enumerate() {
                        let clash = match a.relation(r, q) {
                            Relation::All => true,
                            Relation::SameKind => k == l,
                            Relation::Independent => false,
                            Relation::Crossing { .. } => {
                                let w = a.crossing_window(x, k == 0, q);
                                let v = a.crossing_window(y, l == 0, r);
                                if let (Some(w), Some(v)) = (w, v) {
                                    assert!(!overlaps(w, v), "{} crossing {r} {q}", a.key);
                                }
                                false
                            }
                        };
                        assert!(!(clash && overlaps(*xi, *yi)), "{} {r} {q}", a.key);
                    }
                }
            }
        }
    }
    #[test]
    fn crossing_and_parallel_runways_keep_aircraft_apart() {
        let sfo = field(2026, 37.62, -122.38, "KSFO");
        let n = sfo.runways().len();
        let relations: Vec<_> = (0..n)
            .flat_map(|i| (0..n).filter(move |&j| j != i).map(move |j| (i, j)))
            .map(|(i, j)| sfo.relation(i, j))
            .collect();
        assert!(
            relations
                .iter()
                .any(|r| matches!(r, Relation::Crossing { .. })),
            "SFO's runways cross"
        );
        assert!(
            relations.contains(&Relation::SameKind),
            "SFO's 28L/28R are close"
        );
        let heathrow = field(2026, 51.47, -0.46, "EGLL");
        assert_eq!(heathrow.relation(0, 1), Relation::Independent);
        for (year, lat, lon, key) in [
            (2026, 37.62, -122.38, "KSFO"),
            (2026, 42.36, -71.01, "KBOS"),
            (2026, 41.98, -87.9, "KORD"),
            (1991, 41.98, -87.9, "KORD"),
            (2026, 52.31, 4.76, "EHAM"),
            (2026, 51.47, -0.46, "EGLL"),
            (2026, 36.08, -115.15, "KLAS"),
        ] {
            let a = field(year, lat, lon, key);
            for d in 0..3 {
                let day = a.schedule(d);
                assert_separated(&a, &day);
                assert!(day.movements() > 0, "{key}");
            }
        }
    }
    #[test]
    fn the_whole_field_turns_with_the_wind() {
        let a = field(2026, 51.47, -0.46, "EGLL");
        let mut seen = [false; 2];
        for d in 0..20 {
            let day = a.schedule(d);
            let flow = a.flow_reversed(d);
            seen[usize::from(flow)] = true;
            assert!(day.turnarounds.iter().all(|t| t.reversed == flow));
        }
        assert_eq!(seen, [true, true]);
    }
    #[test]
    fn heathrow_full_years_match_the_counts() {
        for (year, count) in [(1991, 362032.), (2026, 477894.)] {
            let a = field(year, 51.47, -0.46, "EGLL");
            let mut total = 0;
            let mut concorde = 0;
            for d in 0..365 {
                let day = a.schedule(d);
                assert_eq!(day.shortfall, 0, "{year} day {d}");
                assert!(day.suppressed.is_empty());
                total += day.movements();
                concorde += day
                    .turnarounds
                    .iter()
                    .filter(|t| t.model == Model::Concorde)
                    .count();
            }
            assert!(
                (f64::from(total) - count).abs() <= (count * 0.01).max(1.),
                "{year} {total}"
            );
            // About six Concorde movements a day in 1991, none today.
            let per_day = 2. * concorde as f64 / 365.;
            assert_eq!(per_day > 0., year == 1991);
            assert!(per_day < 10., "{per_day}");
        }
    }
    #[test]
    fn fleets_follow_service_windows_and_runways_worldwide() {
        let mut requested = 0;
        let mut dropped = 0;
        let mut short = vec![];
        for Record(year, key, _, rows, _) in catalog() {
            let a = field(*year, rows[0][0], rows[0][1], key);
            let day = a.schedule(0);
            for t in &day.turnarounds {
                let s = &a.strips[t.strip];
                assert!(t.model.in_service(*year), "{key} {:?}", t.model);
                assert!(t.model.fits(s.length, s.surface), "{key} {:?}", t.model);
            }
            requested += day.requested;

            dropped += day.suppressed.values().sum::<u32>() + day.untyped;
            if day.shortfall > 0 {
                short.push((key.as_str(), day.shortfall));
            }
        }
        // About 1% (4,004 of 388,366 on day 0): types drawn at fields whose
        // runways are too short for them. They are dropped and counted, not swapped.
        assert!(
            f64::from(dropped) < 0.015 * f64::from(requested),
            "{dropped} of {requested}"
        );
        assert!(short.len() < 10, "{short:?}");
        for key in ["EGLL", "KAI", "VHHH", "CROYDON", "KORD"] {
            assert!(short.iter().all(|s| s.0 != key), "{key}");
        }
    }
    #[test]
    fn representative_fleets() {
        let at = |year, lat, lon, key| types(&field(year, lat, lon, key), 0..3);
        let croydon = at(1929, 51.356, -0.13, "CROYDON");
        assert!(croydon.contains(&Model::HandleyPageW10));
        let dinner = at(1929, 25.72, -80.23, "DINNER");
        assert!(dinner.iter().all(|&m| m == Model::SikorskyS38));
        let kai = at(1991, 22.31, 114.2, "KAI");
        assert!(kai.contains(&Model::B747));
        let heathrow = at(2026, 51.47, -0.46, "EGLL");
        for m in [Model::A320neo, Model::B777, Model::A350, Model::A380] {
            assert!(heathrow.contains(&m), "{m:?}");
        }
        let moscow = at(1991, 55.97, 37.41, "UUEE");
        assert!(moscow.contains(&Model::Tu154) && !moscow.contains(&Model::B727));
        let a = field(2026, 51.47, -0.46, "EGLL");
        let wide = a.parked(3, true).unwrap();
        assert!(wide.airframe().wake >= Wake::Heavy);
    }
    #[test]
    fn ground_is_graded_only_in_the_active_era() {
        use crate::region::grid::Field;
        for (age, expected) in [(0., 25.), (250., 38.)] {
            let field = || Field::dry(65, 16384., vec![38.; 65 * 65], vec![[0; 4]; 65 * 65]);
            let mut g = RegionGrid {
                spec: RegionSpec::new(
                    geo_to_render(latlon_to_geo(51.4775, -0.46)),
                    YearsBp(age),
                    7,
                ),
                inner: field(),
                apron: field(),
                boulders: vec![],
            };
            grade(&mut g);
            assert_eq!(g.inner.elevation_m()[32 * 65 + 32], expected);
            assert_eq!(g.inner.elevation_m()[0], 38.);
        }
    }
    #[test]
    fn historical_coverage() {
        let sites: std::collections::HashSet<_> = catalog()
            .iter()
            .filter(|r| r.0 == 1991)
            .map(|r| r.1.as_str())
            .collect();
        assert!(sites.len() >= 1500);
        for (lat, lon, key, movements) in [
            (41.97, -87.91, "KORD", 658000.),
            (22.31, 114.2, "KAI", 109718.),
        ] {
            let daily = field(1991, lat, lon, key).daily;
            assert!((daily * 365. - movements).abs() < 1.);
        }
        for key in [
            "KAI",
            "TEGEL",
            "WSSS",
            "STAPLETON",
            "RIEM",
            "EGLC",
            "EGLL",
            "RJTT",
            "SBGL",
            "FAOR",
            "YSSY",
            "KJFK",
        ] {
            assert!(sites.contains(key), "{key}");
        }
        for key in ["VHHH", "KDEN", "WSAP", "EDDM", "RJGG", "LTFM"] {
            assert!(!sites.contains(key), "{key}");
        }
    }
    #[test]
    fn kai_tak_harbour_flanks_the_1991_runway() {
        use crate::region::grid::Field;
        let field = || Field::dry(129, 16384., vec![16.; 129 * 129], vec![[0; 4]; 129 * 129]);
        let mut g = RegionGrid {
            spec: RegionSpec::new(
                geo_to_render(latlon_to_geo(22.31355, 114.2055)),
                YearsBp(35.),
                7,
            ),
            inner: field(),
            apron: field(),
            boulders: vec![],
        };
        grade(&mut g);
        let r = strips(&g.spec)
            .into_iter()
            .find(|r| r.key == "KAI")
            .unwrap();
        for offset in [-520., 0., 520.] {
            let p = r.point(1600., offset);
            let index = |x: f64| (64. + x / 128.).round() as usize;
            let i = index(p.y) * 129 + index(p.x);
            assert_eq!(
                g.inner.elevation_m()[i] > g.inner.water_level_m()[i],
                offset == 0.
            );
        }
    }
}
