//! Balloons by the years they flew: the gas balloons of showmen, clubs and races, and the hot-air
//! balloons of fairs and sightseeing flights since the modern burner of the 1960s. The table is `data/aviation/balloons.json`; its README section gives the
//! sources.
//!
//! A balloon goes only where the wind does, and pilots steer by height: the wind low down often
//! blows one way and the wind above it another, so a balloon drifts out low, climbs, and drifts
//! back (Albuquerque's "box"). Here every balloon flies such a box for ever, as a function of the
//! clock.
use super::REGION_HALF;
use crate::{
    deep_time::CalendarYear,
    geo::{geo_to_render, latlon_to_geo},
    region::{grid::RegionSpec, noise::hash2},
};
use bevy_math::{DVec2, DVec3};
use std::{f64::consts::TAU, sync::OnceLock};

/// What lifts a balloon, and how big it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize)]
pub enum BalloonClass {
    /// A showman's or a club's, of varnished silk or cotton filled from the town's gasworks
    /// (1,200 m³).
    Coal,
    /// A gas balloon of the long-distance races, of rubbered cotton (the 80,000 ft³ class).
    Race,
    /// A club's or a fair's balloon, for three or four.
    Sport,
    /// A sightseeing company's, for twenty.
    Ride,
}

impl BalloonClass {
    pub const ALL: [BalloonClass; 4] = [
        BalloonClass::Coal,
        BalloonClass::Race,
        BalloonClass::Sport,
        BalloonClass::Ride,
    ];

    /// Whether gas lifts it: it has no burner.
    pub fn is_gas(self) -> bool {
        matches!(self, BalloonClass::Coal | BalloonClass::Race)
    }

    /// The envelope's radius (m) at its widest.
    pub fn radius_m(self) -> f64 {
        match self {
            BalloonClass::Coal => 6.6,
            BalloonClass::Race => 8.1,
            BalloonClass::Sport => 8.8,
            BalloonClass::Ride => 13.2,
        }
    }
}

/// Where balloons flew, and in which years.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct Site {
    pub id: String,
    pub class: BalloonClass,
    /// The first and last calendar years they flew.
    from: CalendarYear,
    until: CalendarYear,
    /// How many are up at once.
    count: u32,
    /// The middle of the ground they fly over (latitude and longitude, degrees).
    home: [f64; 2],
    /// How far (m) from there the middles of their boxes lie.
    spread_m: f64,
    /// Half a box's length (m).
    loop_m: f64,
    /// The way the low wind blows, in degrees clockwise from north; the wind above blows back.
    drift_deg: f64,
    /// The lowest and highest (m) they fly over the highest ground below their box.
    low_m: f64,
    high_m: f64,
}

/// The table, checked by its tests.
fn shipped() -> &'static [Site] {
    #[derive(serde::Deserialize)]
    struct Table {
        sites: Vec<Site>,
    }
    static DATA: OnceLock<Table> = OnceLock::new();
    &DATA
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../../../data/aviation/balloons.json"))
                .expect("the balloons' table")
        })
        .sites
}

impl Site {
    pub fn flies(&self, year: CalendarYear) -> bool {
        year >= self.from && year <= self.until
    }

    /// A share (0 to 1) of its own for balloon `n`'s trait `k`, the same at every visit.
    fn share(&self, n: u32, k: u32) -> f64 {
        let seed = self.id.bytes().fold(0x811c_9dc5_u32, |h, b| {
            (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
        });
        f64::from(hash2([n as i32, k as i32], seed)) / f64::from(u32::MAX)
    }
}

/// How fast (m/s) the wind carries a balloon along its box.
const DRIFT_MPS: f64 = 2.6;
/// A box's width, as a share of its length.
const BOX_WIDTH: f64 = 0.28;
/// The least distance (m) between the middles of two boxes at one site.
const SPACING_M: f64 = 170.;
/// How far (m) apart along their boxes two balloons of a site may get out of step, each way.
const OUT_OF_STEP_M: f64 = 30.;

/// One balloon and the box it flies, in a region's frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Balloon {
    pub site: &'static Site,
    /// Which of its site's balloons it is.
    pub index: u32,
    /// A number of its own, to pick its colours by.
    pub look: u32,
    middle: DVec2,
    /// The way the wind above blows.
    along: DVec2,
    /// Its lead (rad) over its site's other balloons.
    lead: f64,
    low_m: f64,
    high_m: f64,
}

/// The balloons up in the region in its year.
pub fn balloons(spec: &RegionSpec) -> Vec<Balloon> {
    let year = spec.snapshot.year();
    let basis = spec.frame().basis();
    let local = |lat: f64, lon: f64| {
        let dir = geo_to_render(latlon_to_geo(lat, lon));
        basis.dir_to_local(dir).map(|(x, z)| DVec2::new(x, z))
    };
    shipped()
        .iter()
        .filter(|site| site.flies(year))
        .filter_map(|site| {
            let [lat, lon] = site.home;
            let home = local(lat, lon)?;
            let north = (local(lat + 0.01, lon)? - home).normalize();
            (home.abs().max_element() < REGION_HALF).then(|| site.fleet(home, north))
        })
        .flatten()
        .collect()
}

impl Site {
    fn fleet(&'static self, home: DVec2, north: DVec2) -> Vec<Balloon> {
        // The frame's axes are east and south, so a clockwise turn is a positive one.
        let drift = DVec2::from_angle(self.drift_deg.to_radians()).rotate(north);
        let mut middles: Vec<DVec2> = Vec::new();
        (0..self.count)
            .map(|index| {
                let middle = self.free_middle(index, home, &middles);
                middles.push(middle);
                let share = |k| self.share(index, k);
                let depth = self.high_m - self.low_m;
                Balloon {
                    site: self,
                    index,
                    look: (share(0) * 65_536.) as u32,
                    middle,
                    along: -drift,
                    lead: (share(1) * 2. - 1.) * OUT_OF_STEP_M / self.loop_m,
                    low_m: self.low_m + 0.45 * depth * share(2),
                    high_m: self.high_m - 0.35 * depth * share(3),
                }
            })
            .collect()
    }

    /// A place for balloon `n`'s box clear of those `taken`.
    fn free_middle(&self, n: u32, home: DVec2, taken: &[DVec2]) -> DVec2 {
        let nearest = |p: DVec2| {
            taken
                .iter()
                .map(|q| p.distance(*q))
                .fold(f64::INFINITY, f64::min)
        };
        let tries = (0..400).map(|t| {
            let (turn, out) = (self.share(n, 10 + 2 * t), self.share(n, 11 + 2 * t));
            home + DVec2::from_angle(turn * TAU) * out.sqrt() * self.spread_m
        });
        let mut best = (f64::NEG_INFINITY, home);
        for p in tries {
            let room = nearest(p);
            if room >= SPACING_M {
                return p;
            }
            if room > best.0 {
                best = (room, p);
            }
        }
        best.1
    }
}

/// How long (s) one burn and the wait for the next take together, and the burn's share of it on
/// the level.
const BURN_EVERY_S: f64 = 17.;
const BURN_SHARE: f64 = 0.16;

impl Balloon {
    /// How far (rad) round its box it is at `now` (s): 0 at the end the high wind blows to.
    fn turn(&self, now: f64) -> f64 {
        now * DRIFT_MPS / self.site.loop_m + self.lead
    }

    /// Where over the ground it is at `now` (s).
    pub fn at(&self, now: f64) -> DVec2 {
        let (s, c) = self.turn(now).sin_cos();
        self.middle + (self.along * c + self.along.perp() * s * BOX_WIDTH) * self.site.loop_m
    }

    /// The highest of `ground` (m) under its box.
    pub fn top_ground_m(&self, ground: impl Fn(DVec2) -> f64) -> f64 {
        const STEPS: usize = 48;
        let lap = TAU * self.site.loop_m / DRIFT_MPS;
        (0..STEPS)
            .map(|i| ground(self.at(lap * i as f64 / STEPS as f64)))
            .fold(0., f64::max)
    }

    /// Where the floor of its basket is at `now` (s), over ground whose top is `top_m`.
    pub fn position(&self, now: f64, top_m: f64) -> DVec3 {
        let at = self.at(now);
        // Low on the way out, high on the way back.
        let up = 0.5 - 0.5 * self.turn(now).sin();
        let height = self.low_m + (self.high_m - self.low_m) * up;
        DVec3::new(at.x, top_m + height, at.y)
    }

    /// How far (rad) it has turned about its own axis: slowly, one way or the other.
    pub fn yaw(&self, now: f64) -> f64 {
        let own = self.site.share(self.index, 4);
        (own * TAU + now * 0.03 * (own - 0.5)).rem_euclid(TAU)
    }

    /// Whether its burner, if it has one, is lit at `now` (s): in bursts, longer ones to climb.
    pub fn burning(&self, now: f64) -> bool {
        if self.site.class.is_gas() {
            return false;
        }
        let climb = -self.turn(now).cos();
        let share = BURN_SHARE * (1. + 0.7 * climb);
        (now / BURN_EVERY_S + self.site.share(self.index, 5)).rem_euclid(1.) < share
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::{StopCatalog, YearsBp};
    use std::collections::{BTreeMap, HashSet};

    fn at(lat: f64, lon: f64, year: i32) -> Vec<Balloon> {
        balloons(&RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(year),
            7,
        ))
    }
    fn counts(found: &[Balloon]) -> BTreeMap<&str, usize> {
        found.iter().fold(BTreeMap::new(), |mut n, b| {
            *n.entry(b.site.id.as_str()).or_default() += 1;
            n
        })
    }

    #[test]
    fn every_site_is_seen_at_a_stop_and_no_burner_before_the_modern_one() {
        let ids: HashSet<_> = shipped().iter().map(|s| &s.id).collect();
        assert_eq!(ids.len(), shipped().len());
        for site in shipped() {
            let first = CalendarYear(if site.class.is_gas() { 1845 } else { 1960 });
            assert!((first..=site.until).contains(&site.from), "{}", site.id);
            assert!(site.low_m >= 40. && site.high_m >= site.low_m + 150.);
            let seen = StopCatalog::shipped()
                .stops()
                .iter()
                .any(|s| site.flies(s.age.year()));
            assert!(seen, "no stop shows {}", site.id);
        }
    }

    #[test]
    fn balloons_fly_only_over_their_homes_in_their_years() {
        for (lat, lon, year, want) in [
            (35.1, -106.6, 1950, None),
            (35.1, -106.6, 1974, Some(("albuquerque-fairgrounds", 40))),
            (35.1, -106.6, 1991, Some(("albuquerque", 80))),
            (38.6, 34.8, 1974, None),
            (38.6, 34.8, 1991, Some(("cappadocia-early", 2))),
            (38.6, 34.8, 2026, Some(("cappadocia", 80))),
            (21.2, 94.9, 1991, None),
            (21.2, 94.9, 2026, Some(("bagan", 10))),
            (51.48, -0.18, 1820, None),
            (51.48, -0.18, 1857, Some(("cremorne", 1))),
            (52.5, 13.4, 1900, Some(("berlin", 2))),
            (40.4, -80., 1929, Some(("pittsburgh-race", 12))),
            (40.4, -80., 1950, None),
            (48.9, 2.3, 2026, None),
        ] {
            let found = at(lat, lon, year);
            let want: BTreeMap<&str, usize> = want.into_iter().collect();
            assert_eq!(counts(&found), want, "{lat} {lon} {year}");
        }
    }

    #[test]
    fn balloons_of_a_site_never_touch() {
        for site in shipped() {
            let [lat, lon] = site.home;
            let year = site.from.max(site.until.min(CalendarYear::PRESENT));
            let fleet = at(lat, lon, year.get());
            let mine: Vec<_> = fleet.iter().filter(|b| b.site.id == site.id).collect();
            assert_eq!(mine.len(), site.count as usize);
            let lap = TAU * site.loop_m / DRIFT_MPS;
            for t in 0..24 {
                let now = lap * f64::from(t) / 24.;
                for (i, a) in mine.iter().enumerate() {
                    for b in &mine[..i] {
                        let apart = a.at(now).distance(b.at(now));
                        assert!(apart > 3. * site.class.radius_m(), "{} {apart}", site.id);
                    }
                }
            }
        }
    }

    #[test]
    fn a_balloon_drifts_with_the_low_wind_and_back_on_the_high_one() {
        let fleet = at(35.195, -106.6, 2026);
        let lap = TAU * fleet[0].site.loop_m / DRIFT_MPS;
        for b in &fleet {
            let (mut low, mut high) = (f64::MAX, f64::MIN);
            for i in 0..200 {
                let now = lap * f64::from(i) / 200.;
                let (p, q) = (b.position(now, 1_500.), b.position(now + 1., 1_500.));
                let gone = q - p;
                assert!(gone.length() < 1.05 * DRIFT_MPS, "{gone}");
                // Albuquerque's low wind blows south, the frame's +z.
                let middle = 1_500. + (b.low_m + b.high_m) / 2.;
                if (p.y - middle).abs() > 0.3 * (b.high_m - b.low_m) {
                    assert_eq!(gone.z > 0., p.y < middle, "{p} {gone}");
                }
                (low, high) = (low.min(p.y), high.max(p.y));
            }
            assert!(low >= 1_500. + b.site.low_m && high <= 1_500. + b.site.high_m);
        }
    }

    #[test]
    fn a_balloon_clears_the_hill_under_its_box() {
        let b = &at(46.473, 7.13, 2026)[0];
        let hill = b.at(300.);
        let top = b.top_ground_m(|p| 900. + (300. - p.distance(hill)).max(0.));
        assert!((1_140. ..=1_200.).contains(&top), "{top}");
        assert_eq!(b.top_ground_m(|_| -400.), 0.);
    }

    #[test]
    fn burners_burn_in_bursts_and_longer_to_climb_and_gas_needs_none() {
        let gas = &at(48.83, 2.415, 1900)[0];
        assert!((0..600).all(|now| !gas.burning(f64::from(now))));
        let b = &at(38.655, 34.845, 2026)[0];
        let quarter = TAU * b.site.loop_m / DRIFT_MPS / 4.;
        let share = |from: f64| {
            let lit = (0..6_800).filter(|i| b.burning(from + f64::from(*i) * 0.05));
            lit.count() as f64 / 6_800.
        };
        // It sinks through the high end of its box and climbs through the far one.
        let (sinking, climbing) = (share(-b.lead / DRIFT_MPS), share(2. * quarter - 170.));
        assert!(sinking > 0.02 && climbing < 0.35, "{sinking} {climbing}");
        assert!(climbing > 2. * sinking, "{sinking} {climbing}");
    }
}
