//! Dated landing areas and stateless movement windows. All distances are metres.
use crate::{
    geo::{geo_to_render, latlon_to_geo},
    worldgen::grid::{RegionGrid, RegionSpec},
};
use bevy_math::{DVec2, DVec3};
use std::sync::OnceLock;

#[derive(serde::Deserialize)]
struct Record(i32, String, f64, Vec<[f64; 7]>, #[serde(default)] [f64; 2]);
fn catalog() -> &'static [Record] {
    static DATA: OnceLock<Vec<Record>> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("../../../data/aviation/fields.json"))
            .expect("baked airfields")
    })
}
#[derive(Clone, Debug)]
pub struct Strip {
    pub key: &'static str,
    pub year: i32,
    pub a: DVec2,
    pub dir: DVec2,
    pub length: f64,
    pub width: f64,
    pub height: f64,
    pub surface: u8,
    pub daily: f64,
    pub phase: f64,
    pub primary: bool,
    mail_mix: [f64; 2],
}
pub fn strips(spec: &RegionSpec) -> Vec<Strip> {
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
        let seed = key
            .bytes()
            .fold(spec.seed, |v, b| v.wrapping_mul(16777619) ^ u32::from(b));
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
        for (i, &[lat, lon, endlat, endlon, width, height, surface]) in rows.iter().enumerate() {
            let (Some(a), Some(b)) = (point(lat, lon), point(endlat, endlon)) else {
                continue;
            };
            let length = a.distance(b);
            if a.abs().max_element() > 157000. || length < 400. {
                continue;
            }
            out.push(Strip {
                key,
                year,
                a,
                dir: (b - a) / length,
                length,
                width,
                height,
                surface: surface as u8,
                daily: if i < active {
                    daily / active as f64
                } else {
                    0.
                },
                primary: i == 0,
                mail_mix: *mix,
                phase: (seed as f64 / u32::MAX as f64 + i as f64 / active as f64).fract(),
            });
        }
    }
    out
}
impl Strip {
    pub fn point(&self, x: f64, z: f64) -> DVec2 {
        self.a + self.dir * x + self.dir.perp() * z
    }
    pub fn distance(&self, p: DVec2) -> f64 {
        p.distance(self.a + self.dir * (p - self.a).dot(self.dir).clamp(0., self.length))
    }
    pub fn reserve(&self, p: DVec2) -> bool {
        self.surface != 2 && self.distance(p) < self.clearance()
    }
    fn clearance(&self) -> f64 {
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
                        f.surface_mut()[i][3] |= crate::worldgen::grid::SURFACE_SHORE;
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Model {
    Biplane,
    FordTrimotor,
    RyanM1,
    W10,
    Concorde,
    Float,
    Prop,
    Classic,
    Jumbo,
    Jet,
    Wide,
}
impl Model {
    pub fn size(self) -> (f64, f64) {
        match self {
            Self::W10 => (15.2, 22.9),
            Self::Concorde => (61.66, 25.6),
            Self::RyanM1 => (7.32, 10.97),
            Self::FordTrimotor => (15.2, 23.7),
            Self::Biplane => (10., 14.),
            Self::Float => (11., 16.),
            Self::Prop => (15., 21.),
            Self::Classic => (46.7, 32.9),
            Self::Jumbo => (70.7, 59.6),
            Self::Jet => (37.6, 35.8),
            Self::Wide => (73.9, 64.8),
        }
    }
}
#[derive(Clone, Debug)]
pub struct Flight {
    pub slot: i64,
    pub model: Model,
    pub position: DVec3,
    pub yaw: f64,
    pub pitch: f64,
    pub bank: f64,
    pub gear: f64,
}
impl Strip {
    /// Each slot is a landing or a departure. The visible window includes the
    /// approach, roll, taxi and stand. No state depends on the camera or frame rate.
    pub fn flights(&self, seconds: f64) -> Vec<Flight> {
        if self.daily <= 0. {
            return vec![];
        }
        let period = 64800. / self.daily;
        let now = seconds + period * self.phase;
        let slot = (now / period).floor() as i64;
        (slot - 8..=slot + 8)
            .filter_map(|k| self.pose(k, now - k as f64 * period))
            .collect()
    }
    // A deterministic sample per turnaround keeps arrivals and departures paired.
    pub fn mail_model(&self, cycle: i64) -> Model {
        let [trimotor, ryan] = self.mail_mix;
        let sample = (cycle.rem_euclid(1000) * 617 % 1000) as f64 / 1000.;
        if sample < trimotor {
            Model::FordTrimotor
        } else if sample < trimotor + ryan {
            Model::RyanM1
        } else {
            Model::Biplane
        }
    }
    fn pose(&self, k: i64, t: f64) -> Option<Flight> {
        let arrival = k.rem_euclid(2) == 0;
        let u = if arrival { t } else { -t };
        let cycle = k.div_euclid(2);
        let wide = self.length >= 2900.
            && (cycle.wrapping_mul(37) + (self.phase * 100.) as i64).rem_euclid(10) < 3;
        let model = match self.year {
            _ if self.surface == 2 => Model::Float,
            1929 if matches!(self.key, "CROYDON" | "BOURGET") && cycle.rem_euclid(3) == 0 => {
                Model::W10
            }
            1929 => self.mail_model(cycle),
            1991 if self.primary
                && matches!(self.key, "EGLL" | "LFPG" | "KJFK")
                && self.length >= 3000.
                && cycle.rem_euclid(80) == 0 =>
            {
                Model::Concorde
            }
            _ if self.length < 1750. || self.surface == 1 || self.daily <= 8. => Model::Prop,
            1991 if wide => Model::Jumbo,
            1991 => Model::Classic,
            _ if wide => Model::Wide,
            _ => Model::Jet,
        };
        let speed = match model {
            Model::Float | Model::Biplane | Model::RyanM1 => 27.,
            Model::W10 | Model::FordTrimotor => 32.,
            Model::Concorde => 87.,
            Model::Prop => 43.,
            _ => 72.,
        };
        // Pair an arrival with its next departure. Both use the same stand.
        let period = 64800. / self.daily;
        if u > period / 2. || (!arrival && u == period / 2.) {
            return None;
        }
        let roll = self.length * 0.37;
        let duration = 2. * roll / speed;
        let contact = self.length * 0.13;
        let mut z = 0.;
        let mut turn = 0.;
        let mut bank = 0.;
        let mut y = 0.;
        let mut x;
        let mut pitch = 0.;
        if u < 0. {
            let d = -u * speed;
            if d > 12500. {
                return None;
            }
            x = contact - d;
            y = d * if arrival { 0.055 } else { 0.095 } * (d / 160.).min(1.);
            pitch = if arrival {
                0.07 * (u / 4. + 1.).clamp(0., 1.)
            } else {
                0.12
            };
            if self.key == "KAI" && self.year == 1991 && arrival {
                let bend = ((d - 1100.) / 1800.).clamp(0., 1.);
                z = 0.8 * bend * ((d - 1100.).max(0.) - 900. * bend);
                turn = -(0.8 * bend).atan();
                bank = 0.34 * (bend * std::f64::consts::PI).sin();
            }
        } else if u <= duration {
            let q = u / duration;
            x = contact + roll * (2. * q - q * q);
            pitch = if arrival { 0.07 } else { 0.12 } * (1. - u / 3.).max(0.);
        } else {
            let taxi = (period * 0.5 - duration).clamp(1., 23.);
            let q = ((u - duration) / taxi).min(1.);
            // The plane turns onto the apron and holds until its departure.
            let s = q * q * (3. - 2. * q);
            let angle = s * std::f64::consts::PI;
            let radius = if self.year == 1929 { 22. } else { 43. };
            x = self.length / 2. + radius * angle.sin();
            z = radius * (1. - angle.cos());
            turn = angle;
        }
        if !arrival {
            x = self.length - x;
            turn = -turn;
        }
        let p = self.point(x, z);
        Some(Flight {
            slot: cycle,
            model,
            position: DVec3::new(p.x, self.height + y, p.y),
            yaw: -self.dir.y.atan2(self.dir.x) - turn,
            pitch,
            bank,
            gear: if arrival {
                1.
            } else {
                (1. - y / 180.).clamp(0., 1.)
            },
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;
    fn local(year: i32, lat: f64, lon: f64) -> Vec<Strip> {
        strips(&RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp((2026 - year) as f64),
            7,
        ))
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
    #[test]
    fn us_airmail_network() {
        let field = |lat, lon, key| {
            local(1929, lat, lon)
                .into_iter()
                .find(|r| r.key == key)
                .unwrap()
        };
        for (lat, lon, key, landings) in [
            (41.786, -87.752, "CHICAGO-MUNICIPAL", 45340.),
            (40.702, -74.167, "NEWARK", 28000.),
            (37.73, -122.219, "OAKLAND", 85000.),
        ] {
            let r = field(lat, lon, key);
            assert!((r.daily * 365. - 2. * landings).abs() < 0.01);
        }
        let ford = field(42.30, -83.22, "FORD-DEARBORN");
        for slot in [0, 1] {
            assert_eq!(ford.pose(slot, 0.).unwrap().model, Model::FordTrimotor);
        }
        let chicago = field(41.786, -87.752, "CHICAGO-MUNICIPAL");
        assert_eq!(chicago.pose(2, 0.).unwrap().model, Model::Biplane);
        assert_eq!(field(41.64, -91.55, "IOWA-CITY").daily, 4.);
        assert_eq!(field(37.80, -122.46, "CRISSY").mail_model(0), Model::RyanM1);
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
    fn turnaround_and_replay() {
        for r in local(2026, 51.47, -0.46).iter().filter(|r| r.key == "EGLL") {
            let half = 32400. / r.daily;
            let a = r.pose(0, half).unwrap();
            let b = r.pose(1, -half + 0.0001).unwrap();
            assert_eq!(a.model, b.model);
            assert!(a.position.distance(b.position) < 0.01);
            assert!(r.pose(1, -half).is_none());
            let at = |t| {
                r.flights(t)
                    .into_iter()
                    .map(|f| (f.slot, f.position))
                    .collect::<Vec<_>>()
            };
            let expected = at(401.);
            let _ = at(75000.);
            assert_eq!(expected, at(401.));
        }
    }
    #[test]
    fn representative_fleets_follow_service_windows() {
        for (year, key, expected) in [
            (1929, "CROYDON", Model::W10),
            (1991, "EGLL", Model::Concorde),
            (2026, "EGLL", Model::Jet),
        ] {
            let r = local(year, 51.47, -0.46)
                .into_iter()
                .find(|r| r.key == key && r.primary)
                .unwrap();
            let fleet: Vec<_> = (0..160).map(|k| r.pose(k, 0.).unwrap().model).collect();
            assert!(fleet.contains(&expected));
            assert_eq!(fleet.contains(&Model::Concorde), year == 1991);
        }
    }
    #[test]
    fn ground_is_graded_only_in_the_active_era() {
        use crate::worldgen::grid::Field;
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
            let daily: f64 = local(1991, lat, lon)
                .iter()
                .filter(|r| r.key == key)
                .map(|r| r.daily)
                .sum();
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
        use crate::worldgen::grid::Field;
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
    #[test]
    fn counts_and_contact() {
        for (year, days, count) in [(1991, 365., 362032.), (2026, 365., 477894.)] {
            let s = local(year, 51.47, -0.46);
            let strips: Vec<_> = s.iter().filter(|r| r.key == "EGLL").collect();
            assert!((strips.iter().map(|r| r.daily).sum::<f64>() * days - count).abs() < 1.);
            for r in strips {
                for k in 0..10 {
                    let p = r.pose(k, 0.).unwrap();
                    assert_eq!(p.position.y, r.height);
                    assert!(r.pose(k, -0.001).unwrap().position.distance(p.position) < 0.1);
                    assert!(r.pose(k, 0.001).unwrap().position.distance(p.position) < 0.1);
                    assert!(r.pose(k, 600.).is_none());
                }
            }
        }
    }
}
