//! Military aircraft by the years they served: fighters, helicopters and display teams, each
//! flying an oval round near its home base, alone or in formation. The table is
//! `data/aviation/warplanes.json`; its README section gives the sources.
use super::REGION_HALF;
use crate::{
    deep_time::CalendarYear,
    geo::{geo_to_render, latlon_to_geo},
    region::grid::RegionSpec,
};
use bevy_math::{DQuat, DVec2, DVec3};
use std::{f64::consts::PI, sync::OnceLock};

/// A type of military aircraft, as the tally counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Deserialize)]
pub enum Warplane {
    Skyraider,
    Chickasaw,
    Skywarrior,
    Talon,
    Skyhawk,
    Phantom,
    Crusader,
    MiG21,
    Intruder,
    Tracker,
    Tracer,
    Seaguard,
    Huey,
    Cobra,
    Tomcat,
    Falcon,
    Kfir,
    Mb339,
}

/// What drives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Power {
    Jet,
    Propellers,
    Rotor,
}

/// A type's size (m) and what drives it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WarplaneFrame {
    pub class: Warplane,
    pub name: &'static str,
    pub length: f64,
    /// Its wings' span, or its main rotor's width.
    pub span: f64,
    pub power: Power,
}

/// Every type, in the enum's order.
const FRAMES: [WarplaneFrame; 18] = {
    use Power::*;
    use Warplane::*;
    const fn frame(
        class: Warplane,
        name: &'static str,
        length: f64,
        span: f64,
        power: Power,
    ) -> WarplaneFrame {
        WarplaneFrame {
            class,
            name,
            length,
            span,
            power,
        }
    }
    [
        frame(Skyraider, "Douglas Skyraider", 11.8, 15.2, Propellers),
        frame(
            Chickasaw,
            "Sikorsky Chickasaw helicopter",
            12.9,
            16.2,
            Rotor,
        ),
        frame(Skywarrior, "Douglas Skywarrior", 23.3, 22.1, Jet),
        frame(Talon, "Northrop Talon", 14.1, 7.7, Jet),
        frame(Skyhawk, "Douglas Skyhawk", 12.2, 8.4, Jet),
        frame(Phantom, "McDonnell Phantom", 17.8, 11.7, Jet),
        frame(Crusader, "Vought Crusader", 16.5, 10.9, Jet),
        frame(MiG21, "MiG-21", 14.5, 7.2, Jet),
        frame(Intruder, "Grumman Intruder", 16.7, 16.2, Jet),
        frame(Tracker, "Grumman Tracker", 13.3, 22.1, Propellers),
        frame(Tracer, "Grumman Tracer", 13.8, 22.1, Propellers),
        frame(Seaguard, "Sikorsky Seaguard helicopter", 13.6, 16.2, Rotor),
        frame(Huey, "Bell Huey helicopter", 12.8, 13.4, Rotor),
        frame(Cobra, "Bell Cobra helicopter", 13.6, 13.4, Rotor),
        frame(Tomcat, "Grumman Tomcat", 19.1, 19.5, Jet),
        frame(Falcon, "F-16 Fighting Falcon", 15.0, 10.0, Jet),
        frame(Kfir, "IAI Kfir", 15.6, 8.2, Jet),
        frame(Mb339, "Aermacchi MB-339", 11.0, 11.2, Jet),
    ]
};

impl Warplane {
    pub fn all() -> impl Iterator<Item = Warplane> {
        FRAMES.iter().map(|f| f.class)
    }

    pub fn frame(self) -> &'static WarplaneFrame {
        &FRAMES[self as usize]
    }
}

/// One row of the table: a unit's aircraft and the oval they fly.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct Sortie {
    pub id: String,
    /// The unit and its base.
    pub name: String,
    pub class: Warplane,
    /// The first and last calendar years for which it is documented there.
    from: CalendarYear,
    until: CalendarYear,
    /// How many fly together.
    pub count: usize,
    /// The skin's paint, the trim's and the nose's.
    pub paint: [[u8; 3]; 3],
    /// The oval's middle (latitude and longitude, degrees).
    over: [f64; 2],
    /// The compass course (degrees) of the leg on its left side.
    course: f64,
    /// The length of its straight legs, and how far apart they lie (km).
    legs_km: [f64; 2],
    /// How high (m) it flies over the highest ground below the oval.
    pub above_m: f64,
    pub speed_ms: f64,
}

/// The table, checked by its tests.
fn shipped() -> &'static [Sortie] {
    #[derive(serde::Deserialize)]
    struct Table {
        sorties: Vec<Sortie>,
    }
    static DATA: OnceLock<Table> = OnceLock::new();
    &DATA
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../../../data/aviation/warplanes.json"))
                .expect("the military aircraft's table")
        })
        .sorties
}

/// Gravity (m/s²).
const G: f64 = 9.81;
/// How long (s) an aircraft takes to roll into or out of a turn.
const ROLL_S: f64 = 4.;

/// A sortie's oval in a region's frame: two straight legs joined by half circles, flown
/// clockwise as seen from above.
#[derive(Debug, Clone, PartialEq)]
pub struct Circuit {
    pub sortie: &'static Sortie,
    middle: DVec2,
    /// The first leg's angle from `+x` toward `+z` (rad).
    angle: f64,
    leg_m: f64,
    radius_m: f64,
}

/// The sorties whose ovals enter the region, in its year.
pub fn circuits(spec: &RegionSpec) -> Vec<Circuit> {
    let year = spec.snapshot.year();
    let basis = spec.frame().basis();
    let local = |[lat, lon]: [f64; 2]| {
        let (x, z) = basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))?;
        Some(DVec2::new(x, z))
    };
    shipped()
        .iter()
        .filter(|s| s.flies(year))
        .filter_map(|s| Some(Circuit::new(s, local(s.over)?)))
        .filter(|c| c.samples().any(|p| p.abs().max_element() < REGION_HALF))
        .collect()
}

impl Sortie {
    pub fn flies(&self, year: CalendarYear) -> bool {
        year >= self.from && year <= self.until
    }
}

impl Circuit {
    fn new(sortie: &'static Sortie, middle: DVec2) -> Circuit {
        Circuit {
            sortie,
            middle,
            angle: (sortie.course - 90.).to_radians(),
            leg_m: sortie.legs_km[0] * 1000.,
            radius_m: sortie.legs_km[1] * 500.,
        }
    }

    pub fn length_m(&self) -> f64 {
        2. * (self.leg_m + PI * self.radius_m)
    }

    /// Points every couple of hundred metres round the oval.
    fn samples(&self) -> impl Iterator<Item = DVec2> + '_ {
        let n = (self.length_m() / 200.).ceil() as usize;
        (0..n).map(move |i| self.at(i as f64 / n as f64 * self.length_m()).0)
    }

    /// The height (m) the leader flies at, over the highest of `ground` below the oval.
    pub fn height_m(&self, ground: impl Fn(DVec2) -> f64) -> f64 {
        self.samples().map(ground).fold(0., f64::max) + self.sortie.above_m
    }

    /// The point `s` metres round and the way it heads there (rad from `+x` toward `+z`), which
    /// keeps growing lap after lap.
    fn at(&self, s: f64) -> (DVec2, f64) {
        let (leg, r) = (self.leg_m, self.radius_m);
        let half = leg + PI * r;
        let halves = (s / half).floor();
        let along = s - halves * half;
        // In the frame of this half's straight leg, which runs along +x at y = -r.
        let (p, turned) = if along < leg {
            (DVec2::new(along - leg / 2., -r), 0.)
        } else {
            let a = (along - leg) / r;
            (DVec2::new(leg / 2. + r * a.sin(), -r * a.cos()), a)
        };
        let base = self.angle + halves * PI;
        (
            self.middle + DVec2::from_angle(base).rotate(p),
            base + turned,
        )
    }

    /// Where the leader is at `now` (s), the way it points and how far it leans.
    pub fn pose(&self, now: f64) -> WarplanePose {
        // A start of its own, so that two sorties from one base don't fly in step.
        let start = self.sortie.id.bytes().fold(0xcbf29ce484222325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        }) % 1024;
        let v = self.sortie.speed_ms;
        let s = now * v + start as f64 / 1024. * self.length_m();
        let (at, heading) = self.at(s);
        // The turn felt over the time it takes to roll.
        let ahead = v * ROLL_S / 2.;
        let bend = (self.at(s + ahead).1 - self.at(s - ahead).1) / (2. * ahead);
        WarplanePose {
            at,
            yaw: -heading,
            roll: (v * v * bend / G).atan(),
        }
    }

    /// Each aircraft's place in the formation, from the leader's: ahead, up and to the right (m).
    pub fn places(&self) -> Vec<DVec3> {
        let frame = self.sortie.class.frame();
        let (back, side) = (1.15 * frame.length, 0.6 * frame.span + 1.5);
        SLOTS[..self.sortie.count]
            .iter()
            .map(|&[row, across]| DVec3::new(-row * back, -row * 1.2, across * side))
            .collect()
    }
}

/// The formation's places as rows behind the leader and steps across. The first two make a
/// pair, the first four a diamond, the first six a delta, and all nine a big diamond.
const SLOTS: [[f64; 2]; 9] = [
    [0., 0.],
    [1., -1.],
    [1., 1.],
    [2., 0.],
    [2., -2.],
    [2., 2.],
    [3., -1.],
    [3., 1.],
    [4., 0.],
];

/// An aircraft's place over the ground (region-local m) and its turn: `yaw` about the vertical
/// from +X, then `roll` about its own length, right wing down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WarplanePose {
    pub at: DVec2,
    pub yaw: f64,
    pub roll: f64,
}

impl WarplanePose {
    pub fn turn(&self) -> DQuat {
        DQuat::from_rotation_y(self.yaw) * DQuat::from_rotation_x(self.roll)
    }

    /// Where the aircraft at `place` in the formation is, the leader flying at `height_m`.
    pub fn position(&self, height_m: f64, place: DVec3) -> DVec3 {
        DVec3::new(self.at.x, height_m, self.at.y) + self.turn() * place
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::{StopCatalog, YearsBp};
    use bevy_math::Vec3Swizzles;
    use std::collections::HashSet;

    fn over(lat: f64, lon: f64, year: i32) -> Vec<Circuit> {
        circuits(&RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(year),
            7,
        ))
    }
    fn ids(circuits: &[Circuit]) -> Vec<&str> {
        circuits.iter().map(|c| c.sortie.id.as_str()).collect()
    }
    fn all() -> impl Iterator<Item = Circuit> {
        shipped().iter().map(|s| Circuit::new(s, DVec2::ZERO))
    }

    #[test]
    fn frames_stand_in_their_classes_order() {
        for (i, f) in FRAMES.iter().enumerate() {
            assert_eq!(f.class as usize, i, "{}", f.name);
        }
    }

    #[test]
    fn every_sortie_is_seen_at_a_stop_and_every_class_flies() {
        let ids: HashSet<_> = shipped().iter().map(|s| &s.id).collect();
        assert_eq!(ids.len(), shipped().len());
        for s in shipped() {
            let seen = StopCatalog::shipped()
                .stops()
                .iter()
                .any(|stop| s.flies(stop.age.year()));
            assert!(seen, "no stop shows {}", s.id);
            assert!((1..=SLOTS.len()).contains(&s.count), "{}", s.id);
            assert!((0. ..360.).contains(&s.course), "{}", s.id);
        }
        let used: HashSet<_> = shipped().iter().map(|s| s.class).collect();
        assert_eq!(used.len(), Warplane::all().count());
    }

    #[test]
    fn they_fly_only_near_their_bases_in_their_years() {
        assert_eq!(ids(&over(37.8, -122.3, 1950)), ["va-195-alameda"]);
        assert_eq!(ids(&over(36.2, -115.0, 1974)), ["thunderbirds-talon"]);
        assert_eq!(ids(&over(36.2, -115.0, 1991)), ["thunderbirds-falcon"]);
        assert_eq!(ids(&over(36.2, -115.0, 2026)), ["thunderbirds-falcon"]);
        assert_eq!(ids(&over(45.98, 13.05, 1974)), [""; 0]);
        assert_eq!(ids(&over(45.98, 13.05, 2026)), ["frecce-tricolori"]);
        assert_eq!(ids(&over(40.7, -74.0, 1974)), ["coast-guard-brooklyn"]);
        for year in [1900, 1857] {
            assert_eq!(ids(&over(37.8, -122.3, year)), [""; 0]);
        }
    }

    #[test]
    fn an_oval_is_closed_smooth_and_flown_at_an_even_speed() {
        for c in all() {
            let id = &c.sortie.id;
            let length = c.length_m();
            assert!((8e3..90e3).contains(&length), "{id}: {length}");
            let (start, a) = c.at(0.);
            let (end, b) = c.at(length);
            assert!(start.distance(end) < 1e-6, "{id}");
            assert!((b - a - 2. * PI).abs() < 1e-9, "{id}");
            for s in (0..length as usize).step_by(20) {
                let ((p, a), (q, b)) = (c.at(s as f64), c.at(s as f64 + 1.));
                assert!((p.distance(q) - 1.).abs() < 1e-3, "{id} at {s}");
                let way = DVec2::from_angle((a + b) / 2.);
                assert!(way.dot(q - p) > 0.999, "{id} at {s} flies sideways");
            }
        }
    }

    #[test]
    fn it_leans_into_its_turns_no_more_than_such_an_aircraft_does_and_flies_its_legs_level() {
        for c in all() {
            let id = &c.sortie.id;
            let lap = c.length_m() / c.sortie.speed_ms;
            let rolls: Vec<f64> = (0..2000)
                .map(|i| c.pose(lap * f64::from(i) / 2000.).roll.to_degrees())
                .collect();
            let most = rolls.iter().copied().fold(0., f64::max);
            let limit = match c.sortie.class.frame().power {
                Power::Jet => 55.,
                Power::Propellers => 45.,
                Power::Rotor => 30.,
            };
            assert!((8. ..limit).contains(&most), "{id} leans {most}");
            assert!(rolls.iter().any(|r| r.abs() < 0.01), "{id} never levels");
            assert!(rolls.iter().all(|r| *r > -0.01), "{id} leans out");
            let step = lap / 2000.;
            for pair in rolls.windows(2) {
                let rate = (pair[1] - pair[0]).abs() / step;
                assert!(rate < 40., "{id} snaps over at {rate}°/s");
            }
        }
    }

    #[test]
    fn a_right_turn_drops_the_right_wing() {
        let c = all().next().unwrap();
        let lap = c.length_m() / c.sortie.speed_ms;
        let turning = (0..100)
            .map(|i| c.pose(lap * f64::from(i) / 100.))
            .max_by(|a, b| a.roll.total_cmp(&b.roll))
            .unwrap();
        let level = turning.position(0., DVec3::ZERO);
        let right = turning.position(0., DVec3::Z * 5.);
        assert!(right.y < level.y - 0.5);
        // Its right wing lies toward the oval's middle.
        assert!(right.xz().distance(c.middle) < level.xz().distance(c.middle));
    }

    #[test]
    fn aircraft_in_formation_keep_clear_of_each_other() {
        for c in all() {
            let frame = c.sortie.class.frame();
            let places = c.places();
            assert_eq!(places.len(), c.sortie.count);
            for (i, a) in places.iter().enumerate() {
                for b in &places[i + 1..] {
                    let gap = (*a - *b).abs();
                    assert!(
                        gap.x > 1.05 * frame.length || gap.z > 1.05 * frame.span,
                        "{}: {gap}",
                        c.sortie.id
                    );
                }
            }
        }
    }

    #[test]
    fn it_clears_the_highest_ground_below_its_oval() {
        let c = all().next().unwrap();
        let hill = c.at(500.).0;
        let ground = |p: DVec2| 400. + (300. - p.distance(hill)).max(0.);
        let height = c.height_m(ground);
        assert!((height - 700. - c.sortie.above_m).abs() < 110., "{height}");
    }
}
