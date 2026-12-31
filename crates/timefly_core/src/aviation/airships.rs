//! Airships by the years they flew: rigid zeppelins, blimps and today's semi-rigids, each
//! flying a round over its home ground. The table is `data/aviation/airships.json`; its
//! README section gives the sources.
use super::REGION_HALF;
use crate::{
    deep_time::CalendarYear,
    geo::{geo_to_render, latlon_to_geo},
    region::grid::RegionSpec,
};
use bevy_math::{DVec2, DVec3};
use std::sync::OnceLock;

/// A type of airship, as the tally counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Deserialize)]
pub enum AirshipClass {
    SantosDumont4,
    Lz1,
    Lz126,
    Lz127,
    ArmyTc,
    GoodyearTz,
    GoodyearL,
    NavyK,
    NavyM,
    Gz19,
    Gz20,
    Gz22,
    Wdl1,
    Wdl1B,
    ZeppelinNt,
    Pathfinder1,
    As700,
}

/// What keeps the hull's shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hull {
    /// Gas pressure alone or over a light keel: a smooth teardrop.
    Smooth,
    /// Fabric over a frame of this many long girders: a faceted body with a parallel middle.
    Framed(u8),
}

/// How the tail fins stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fins {
    /// None but small rudders.
    Rudders,
    /// Upright and level.
    Cross,
    /// Turned halfway between.
    Diagonal,
    /// One up, two drooping.
    Three,
}

/// Where its propellers turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drive {
    /// One, ahead of an open keel.
    Keel,
    /// Four on brackets high on the hull, driven from two gondolas.
    Brackets,
    /// Behind five engine cars slung round the hull.
    Cars,
    /// One each side of the gondola.
    Gondola,
    /// One each side of the hull and one at the tail.
    HullAndTail,
    /// Many small ones along the hull.
    Rows,
}

/// A type's size and build. Lengths in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirshipFrame {
    pub class: AirshipClass,
    pub name: &'static str,
    pub length: f64,
    pub diameter: f64,
    pub hull: Hull,
    pub fins: Fins,
    pub drive: Drive,
    /// The hull's paint.
    pub body: [u8; 3],
}

const DOPED_SILVER: [u8; 3] = [196, 200, 203];
const COTTON: [u8; 3] = [222, 209, 172];
const WHITE: [u8; 3] = [232, 234, 235];

/// Every type, oldest first.
const FRAMES: [AirshipFrame; 17] = {
    use AirshipClass::*;
    use Hull::{Framed, Smooth};
    const fn frame(
        class: AirshipClass,
        name: &'static str,
        (length, diameter): (f64, f64),
        (hull, fins, drive): (Hull, Fins, Drive),
        body: [u8; 3],
    ) -> AirshipFrame {
        AirshipFrame {
            class,
            name,
            length,
            diameter,
            hull,
            fins,
            drive,
            body,
        }
    }
    const BLIMP: (Hull, Fins, Drive) = (Smooth, Fins::Cross, Drive::Gondola);
    const ZEPPELIN: (Hull, Fins, Drive) = (Framed(24), Fins::Cross, Drive::Cars);
    [
        frame(
            SantosDumont4,
            "Santos-Dumont No. 4",
            (29.0, 5.1),
            (Smooth, Fins::Rudders, Drive::Keel),
            COTTON,
        ),
        frame(
            Lz1,
            "Zeppelin LZ 1",
            (128.0, 11.7),
            (Framed(24), Fins::Rudders, Drive::Brackets),
            COTTON,
        ),
        frame(
            Lz126,
            "USS Los Angeles",
            (200.6, 27.6),
            ZEPPELIN,
            DOPED_SILVER,
        ),
        frame(
            Lz127,
            "Graf Zeppelin",
            (236.6, 30.5),
            ZEPPELIN,
            DOPED_SILVER,
        ),
        frame(
            ArmyTc,
            "US Army TC airship",
            (59.7, 13.6),
            BLIMP,
            DOPED_SILVER,
        ),
        frame(
            GoodyearTz,
            "Goodyear TZ blimp",
            (39.0, 11.0),
            BLIMP,
            DOPED_SILVER,
        ),
        frame(
            GoodyearL,
            "Goodyear L blimp",
            (45.1, 12.1),
            BLIMP,
            DOPED_SILVER,
        ),
        frame(NavyK, "US Navy K blimp", (76.7, 17.6), BLIMP, DOPED_SILVER),
        frame(NavyM, "US Navy M blimp", (92.1, 21.2), BLIMP, DOPED_SILVER),
        frame(
            Gz19,
            "Goodyear GZ-19 blimp",
            (47.9, 12.5),
            BLIMP,
            DOPED_SILVER,
        ),
        frame(
            Gz20,
            "Goodyear GZ-20 blimp",
            (58.7, 14.0),
            BLIMP,
            DOPED_SILVER,
        ),
        frame(
            Gz22,
            "Goodyear GZ-22 blimp",
            (62.6, 14.3),
            (Smooth, Fins::Diagonal, Drive::Gondola),
            DOPED_SILVER,
        ),
        frame(Wdl1, "WDL 1 blimp", (55.0, 14.5), BLIMP, WHITE),
        frame(Wdl1B, "WDL 1B blimp", (59.8, 16.4), BLIMP, WHITE),
        frame(
            ZeppelinNt,
            "Zeppelin NT",
            (75.1, 14.2),
            (Smooth, Fins::Three, Drive::HullAndTail),
            WHITE,
        ),
        frame(
            Pathfinder1,
            "Pathfinder 1",
            (121.9, 20.1),
            (Framed(24), Fins::Cross, Drive::Rows),
            WHITE,
        ),
        frame(
            As700,
            "AS700 airship",
            (50.0, 12.0),
            (Smooth, Fins::Diagonal, Drive::Gondola),
            WHITE,
        ),
    ]
};

impl AirshipClass {
    /// Every type, oldest first.
    pub fn all() -> impl Iterator<Item = AirshipClass> {
        FRAMES.iter().map(|f| f.class)
    }

    pub fn frame(self) -> &'static AirshipFrame {
        &FRAMES[self as usize]
    }
}

/// One airship's row of the table.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct Airship {
    pub id: String,
    pub name: String,
    pub class: AirshipClass,
    /// The first and last calendar years it flew.
    from: CalendarYear,
    until: CalendarYear,
    /// How high (m) it flies over the highest ground on its round.
    pub above_m: f64,
    /// Its speed over the ground (m/s).
    pub speed_ms: f64,
    /// Its trim's paint; none for a plain hull.
    #[serde(default)]
    pub accent: Option<[u8; 3]>,
    /// The places (latitude and longitude, degrees) it passes in order, and round again.
    round: Vec<[f64; 2]>,
}

/// The table, checked by its tests.
fn shipped() -> &'static [Airship] {
    #[derive(serde::Deserialize)]
    struct Table {
        airships: Vec<Airship>,
    }
    static DATA: OnceLock<Table> = OnceLock::new();
    &DATA
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../../../data/aviation/airships.json"))
                .expect("the airships' table")
        })
        .airships
}

impl Airship {
    pub fn flies(&self, year: CalendarYear) -> bool {
        year >= self.from && year <= self.until
    }
}

/// How far apart (m) a round's points lie.
const STEP_M: f64 = 50.0;

/// An airship's round in a region's frame: evenly spaced points on a smooth closed curve
/// through the places it passes.
#[derive(Debug, Clone, PartialEq)]
pub struct Round {
    pub ship: &'static Airship,
    points: Vec<DVec2>,
    length_m: f64,
}

/// The airships whose rounds enter the region, in its year.
pub fn rounds(spec: &RegionSpec) -> Vec<Round> {
    let year = spec.snapshot.year();
    let basis = spec.frame().basis();
    shipped()
        .iter()
        .filter(|ship| ship.flies(year))
        .filter_map(|ship| {
            let stops: Option<Vec<DVec2>> = ship
                .round
                .iter()
                .map(|&[lat, lon]| {
                    let dir = geo_to_render(latlon_to_geo(lat, lon));
                    basis.dir_to_local(dir).map(|(x, z)| DVec2::new(x, z))
                })
                .collect();
            let round = Round::new(ship, &stops?);
            round
                .points
                .iter()
                .any(|p| p.abs().max_element() < REGION_HALF)
                .then_some(round)
        })
        .collect()
}

/// The point `t` of the way from `b` to `c` on the Catmull-Rom curve through all four.
fn curve([a, b, c, d]: [DVec2; 4], t: f64) -> DVec2 {
    0.5 * (2. * b
        + (c - a) * t
        + (2. * a - 5. * b + 4. * c - d) * t * t
        + (3. * b - a - 3. * c + d) * t * t * t)
}

impl Round {
    fn new(ship: &'static Airship, stops: &[DVec2]) -> Round {
        // Finely along the curve, then evenly along that.
        const FINE: usize = 64;
        let n = stops.len();
        let fine: Vec<DVec2> = (0..n * FINE)
            .map(|i| {
                let k = i / FINE;
                let near = [n - 1, 0, 1, 2].map(|o| stops[(k + o) % n]);
                curve(near, (i % FINE) as f64 / FINE as f64)
            })
            .collect();
        let legs: Vec<(DVec2, DVec2)> = (0..fine.len())
            .map(|i| (fine[i], fine[(i + 1) % fine.len()]))
            .collect();
        let length_m: f64 = legs.iter().map(|(a, b)| a.distance(*b)).sum();
        let count = (length_m / STEP_M).ceil().max(3.) as usize;
        let mut points = Vec::with_capacity(count);
        let mut gone = 0.;
        for (a, b) in legs {
            let leg = a.distance(b);
            while points.len() < count {
                let along = points.len() as f64 / count as f64 * length_m - gone;
                if along >= leg {
                    break;
                }
                points.push(a.lerp(b, along / leg));
            }
            gone += leg;
        }
        Round {
            ship,
            points,
            length_m,
        }
    }

    pub fn length_m(&self) -> f64 {
        self.length_m
    }

    /// The height (m) it flies at, over the highest of `ground` along the round.
    pub fn height_m(&self, ground: impl Fn(DVec2) -> f64) -> f64 {
        let top = self.points.iter().map(|&p| ground(p)).fold(0., f64::max);
        top + self.ship.above_m
    }

    /// The point `s` metres round, and the unit heading there.
    fn at(&self, s: f64) -> (DVec2, DVec2) {
        let n = self.points.len();
        let p = |i: usize| self.points[i % n];
        let u = s.rem_euclid(self.length_m) / self.length_m * n as f64;
        let (i, t) = (u as usize, u.fract());
        // Each point's heading runs from the one before to the one after, so it turns evenly.
        let heading = |i: usize| (p(i + 1) - p(i + n - 1)).normalize_or(DVec2::X);
        (
            p(i).lerp(p(i + 1), t),
            heading(i).lerp(heading(i + 1), t).normalize_or(DVec2::X),
        )
    }

    /// Where the airship is at `now` (s) and the way it points.
    pub fn pose(&self, now: f64) -> AirshipPose {
        // A start of its own, so two airships over one town don't fly in step.
        let start = self.ship.id.bytes().fold(0xcbf29ce484222325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        }) % 1024;
        let s = now * self.ship.speed_ms + start as f64 / 1024. * self.length_m;
        let (at, heading) = self.at(s);
        AirshipPose {
            at,
            yaw: -heading.y.atan2(heading.x),
            // It noses gently up and down as it rides the air.
            pitch: PITCH_RAD * (now * std::f64::consts::TAU / PITCH_PERIOD_S + start as f64).sin(),
        }
    }
}

/// How far (rad) an airship's nose rises and dips, and how long each rise and dip takes (s).
const PITCH_RAD: f64 = 0.02;
const PITCH_PERIOD_S: f64 = 47.;

/// An airship's place over the ground (region-local m) and its turn: `yaw` about the vertical
/// from +X, then `pitch`, nose up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirshipPose {
    pub at: DVec2,
    pub yaw: f64,
    pub pitch: f64,
}

impl AirshipPose {
    pub fn position(&self, height_m: f64) -> DVec3 {
        DVec3::new(self.at.x, height_m, self.at.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::{StopCatalog, YearsBp};
    use std::collections::HashSet;

    fn at(lat: f64, lon: f64, year: i32) -> Vec<Round> {
        rounds(&RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(year),
            7,
        ))
    }
    fn ids(rounds: &[Round]) -> Vec<&str> {
        rounds.iter().map(|r| r.ship.id.as_str()).collect()
    }

    #[test]
    fn frames_stand_in_their_classes_order() {
        for (i, f) in FRAMES.iter().enumerate() {
            assert_eq!(f.class as usize, i, "{}", f.name);
            assert!(f.length > 2. * f.diameter && f.diameter > 1., "{}", f.name);
        }
    }

    #[test]
    fn every_airship_is_seen_at_a_stop_and_every_class_has_one() {
        let ids: HashSet<_> = shipped().iter().map(|s| &s.id).collect();
        assert_eq!(ids.len(), shipped().len());
        for ship in shipped() {
            assert!(ship.from <= ship.until, "{}", ship.id);
            let seen = StopCatalog::shipped()
                .stops()
                .iter()
                .any(|s| ship.flies(s.age.year()));
            assert!(seen, "no stop shows {}", ship.id);
        }
        let used: HashSet<_> = shipped().iter().map(|s| s.class).collect();
        assert_eq!(used.len(), AirshipClass::all().count());
    }

    #[test]
    fn airships_fly_only_over_their_homes_in_their_years() {
        assert_eq!(ids(&at(47.6, 9.5, 1900)), ["lz-1"]);
        assert_eq!(ids(&at(47.6, 9.5, 1929)), ["graf-zeppelin"]);
        assert_eq!(ids(&at(47.6, 9.5, 2026)), ["zeppelin-bodensee"]);
        assert_eq!(ids(&at(40.7, -74.0, 1929)), ["uss-los-angeles"]);
        assert_eq!(ids(&at(29.76, -95.37, 1974)), ["america"]);
        assert_eq!(ids(&at(41.9, 12.5, 1974)), ["europa"]);
        for (lat, lon, year) in [
            (47.6, 9.5, 1857),
            (40.7, -74.0, 1900),
            (40.7, -74.0, 2026),
            (41.9, 12.5, 1991),
            (-33.9, 151.2, 2026),
        ] {
            assert_eq!(ids(&at(lat, lon, year)), [""; 0], "{lat} {lon} {year}");
        }
    }

    #[test]
    fn rounds_are_smooth_closed_and_flown_at_an_even_speed() {
        for ship in shipped() {
            let [lat, lon] = ship.round[0];
            let year = ship.from.max(ship.until.min(CalendarYear::PRESENT));
            let rounds = at(lat, lon, year.get());
            let r = rounds.iter().find(|r| r.ship.id == ship.id).unwrap();
            let length = r.length_m();
            assert!((4e3..260e3).contains(&length), "{} {length}", ship.id);
            let step = 1.;
            for s in 0..length as usize {
                let ((p, a), (q, b)) = (r.at(s as f64), r.at(s as f64 + step));
                let gone = p.distance(q);
                assert!((0.9..1.1).contains(&gone), "{} at {s}: {gone}", ship.id);
                assert!(
                    a.dot(q - p) > 0.9 * gone,
                    "{} at {s} flies sideways",
                    ship.id
                );
                // No tighter than an airship can turn.
                let radius = step / a.angle_to(b).abs().max(1e-9);
                assert!(radius > 180., "{} at {s} turns in {radius} m", ship.id);
            }
        }
    }

    #[test]
    fn an_airship_clears_the_highest_ground_of_its_round_and_moves_without_jumps() {
        let rounds = at(47.6, 9.5, 1929);
        let r = &rounds[0];
        let hill = r.points[40];
        let ground = |p: DVec2| 400. + (300. - p.distance(hill)).max(0.);
        assert!((r.height_m(ground) - 700. - r.ship.above_m).abs() < 1e-9);
        let lap = r.length_m() / r.ship.speed_ms;
        for i in 0..400 {
            let t = lap * f64::from(i) / 100.;
            let (a, b) = (r.pose(t), r.pose(t + 0.1));
            let moved = a.at.distance(b.at);
            assert!(moved < 0.12 * r.ship.speed_ms, "{moved} at {t}");
            assert!(a.pitch.abs() <= PITCH_RAD);
        }
        assert!(r.pose(0.).at.distance(r.pose(lap).at) < 1.);
    }
}
