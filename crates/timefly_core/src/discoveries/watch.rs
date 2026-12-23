//! When something counts as seen: how near it must be, what hides it, and where one encounter
//! ends and the next begins.

use super::journal::Sighting;
use super::kinds::Find;
use crate::deep_time::YearsBp;
use bevy_math::{DVec3, Vec3Swizzles};
use std::collections::HashMap;

/// The least angle (radians) a thing's length must fill to be recognised: about 20 pixels of a
/// 1080-pixel-high window. A lion is known within 125 m, an airliner within 2 km.
pub const RECOGNISED_RAD: f64 = 0.02;
/// Nothing is recognised from farther than this (m), through the haze.
pub const RECOGNISED_MAX_M: f64 = 6_000.0;
/// A kind must be out of view this long (s) before seeing it again is another sighting.
pub const APART_S: f64 = 60.0;
/// A landmark is visited from this near its footprint (m): half its width, within these.
const VISIT_MARGIN_M: [f64; 2] = [100.0, 400.0];

/// How near (m) something `size_m` long must be to be recognised.
pub fn recognised_within_m(size_m: f64) -> f64 {
    (size_m / RECOGNISED_RAD).min(RECOGNISED_MAX_M)
}

/// How far beyond the footprint and above the top (m) a landmark counts as visited, for a
/// footprint `half_width_m` across its short way from the middle.
pub fn visit_margin_m(half_width_m: f64) -> f64 {
    half_width_m.clamp(VISIT_MARGIN_M[0], VISIT_MARGIN_M[1])
}

/// Whether the ground stands between `eye` and `at` (region-local m), the drawn ground at
/// `(x, z)` being `ground(x, z)` high. The last tenth is left out, so a thing's own seat in the
/// ground never hides it.
pub fn hidden_by_ground(eye: DVec3, at: DVec3, ground: impl Fn(f64, f64) -> f64) -> bool {
    const SAMPLES: u32 = 32;
    const CLEAR_M: f64 = 1.5;
    if eye.xz().distance(at.xz()) < 1.0 {
        return false;
    }
    (1..SAMPLES).any(|i| {
        let p = eye.lerp(at, 0.9 * f64::from(i) / f64::from(SAMPLES));
        ground(p.x, p.z) > p.y + CLEAR_M
    })
}

/// When and where a glimpse happens.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    /// The game's running time (s), which ends encounters.
    pub now_s: f64,
    /// The wall clock, RFC 3339 in UTC.
    pub utc: String,
    /// Where the fly is (degrees, and metres above sea level).
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub altitude_m: f64,
    /// The date in the game.
    pub age: YearsBp,
}

/// The encounters under way: what was in view within the last [`APART_S`], at each date in the
/// game. A place seen at two dates is seen twice, even if the fly never leaves it.
#[derive(Debug, Default)]
pub struct Encounters(HashMap<(Find, u64), Encounter>);

#[derive(Debug)]
struct Encounter {
    last_s: f64,
    sighting: Sighting,
}

impl Encounters {
    /// Notes that `find` is in view (or, a landmark, being visited) at `moment`, the fly inside
    /// it if `entered`. Returns the record to save: a new sighting, or the visit under way now
    /// that the fly has gone in.
    pub fn note(&mut self, find: Find, entered: bool, moment: &Moment) -> Option<Sighting> {
        let key = (find, moment.age.0.to_bits());
        if let Some(e) = self.0.get_mut(&key)
            && moment.now_s - e.last_s < APART_S
        {
            e.last_s = moment.now_s;
            if !entered || e.sighting.entered.is_some() {
                return None;
            }
            e.sighting.entered = Some(moment.utc.clone());
            return Some(e.sighting.clone());
        }
        let sighting = Sighting {
            find: find.kind().id.clone(),
            at: moment.utc.clone(),
            lat: rounded(moment.lat_deg, 1e5),
            lon: rounded(moment.lon_deg, 1e5),
            altitude_m: moment.altitude_m.round(),
            age: moment.age,
            entered: entered.then(|| moment.utc.clone()),
            times: 1,
        };
        let encounter = Encounter {
            last_s: moment.now_s,
            sighting: sighting.clone(),
        };
        self.0.insert(key, encounter);
        Some(sighting)
    }
}

/// `v` to one part in `per` (five decimals of a degree is a metre).
fn rounded(v: f64, per: f64) -> f64 {
    (v * per).round() / per
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moment(now_s: f64) -> Moment {
        Moment {
            now_s,
            utc: format!("2026-12-23T01:30:{now_s:06.3}Z"),
            lat_deg: 51.178_882_6,
            lon_deg: -1.826_215,
            altitude_m: 121.4,
            age: YearsBp(0.0),
        }
    }

    fn lion() -> Find {
        Find::by_id("animal/lion").unwrap()
    }

    #[test]
    fn staying_near_a_kind_is_one_sighting_and_a_minute_apart_is_two() {
        let mut seen = Encounters::default();
        let first = seen.note(lion(), false, &moment(0.0)).unwrap();
        assert_eq!((first.lat, first.lon), (51.17888, -1.82622));
        assert_eq!(first.altitude_m, 121.0);
        // In view on and off for longer than a minute: still the one encounter.
        for t in [0.25, 40.0, 99.0, 158.0] {
            assert_eq!(seen.note(lion(), false, &moment(t)), None, "{t} s");
        }
        assert!(seen.note(lion(), false, &moment(158.0 + APART_S)).is_some());
        // Another date is another encounter at once, and going back to the first is not.
        let past = Moment {
            age: YearsBp(500.0),
            ..moment(219.0)
        };
        assert_eq!(seen.note(lion(), false, &past).unwrap().age, YearsBp(500.0));
        assert_eq!(seen.note(lion(), false, &moment(220.0)), None);
    }

    #[test]
    fn going_in_marks_the_visit_under_way_once() {
        let taj = Find::by_id("landmark/taj-mahal").unwrap();
        let mut seen = Encounters::default();
        let visit = seen.note(taj, false, &moment(0.0)).unwrap();
        assert_eq!(visit.entered, None);
        let inside = seen.note(taj, true, &moment(9.0)).unwrap();
        assert_eq!(inside.at, visit.at, "the same visit");
        assert_eq!(inside.entered.as_deref(), Some("2026-12-23T01:30:09.000Z"));
        assert_eq!(seen.note(taj, true, &moment(10.0)), None);
        assert_eq!(seen.note(taj, false, &moment(11.0)), None);
    }

    #[test]
    fn big_things_are_known_from_farther_off() {
        assert_eq!(recognised_within_m(2.5), 125.0);
        assert_eq!(recognised_within_m(300.0), RECOGNISED_MAX_M);
        assert_eq!(visit_margin_m(15.0), 100.0);
        assert_eq!(visit_margin_m(4_000.0), 400.0);
    }

    #[test]
    fn a_ridge_hides_what_is_behind_it_and_not_what_stands_on_it() {
        let ridge = |x: f64, _: f64| {
            if (450.0..550.0).contains(&x) {
                80.0
            } else {
                0.0
            }
        };
        let eye = DVec3::new(0.0, 20.0, 0.0);
        assert!(hidden_by_ground(eye, DVec3::new(1_000.0, 2.0, 0.0), ridge));
        assert!(!hidden_by_ground(eye, DVec3::new(400.0, 2.0, 0.0), ridge));
        assert!(!hidden_by_ground(eye, DVec3::new(451.0, 81.0, 0.0), ridge));
        let high = DVec3::new(0.0, 400.0, 0.0);
        assert!(!hidden_by_ground(
            high,
            DVec3::new(1_000.0, 2.0, 0.0),
            ridge
        ));
        // Straight below the eye, nothing is between.
        assert!(!hidden_by_ground(high, DVec3::new(0.0, 0.0, 0.0), ridge));
    }
}
