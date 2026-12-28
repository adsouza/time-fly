//! The traffic lights near the buses. A bus decides what it does at a junction, and the lights
//! there change to suit it (Tony, 2026-12-28): green before it reaches them, or red so that it
//! waits. The streets across show the opposite.
use bevy_math::DVec2;

/// What one signal shows.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Light {
    Red,
    /// About to turn green.
    RedAmber,
    Green,
    Amber,
}

/// A change's steps, in seconds from its start: the way that had green shows amber, then every
/// way red, then the other way red and amber until it gets green.
const AMBER_S: f64 = 3.0;
const ALL_RED_S: f64 = AMBER_S + 1.5;
pub const CHANGE_S: f64 = ALL_RED_S + 2.0;
/// The signals within this distance (m) of a set's middle change with it.
pub const REACH_M: f64 = 24.0;
const ONE_SET_M: f64 = REACH_M / 2.0;
/// A signal this nearly along the bus's way (a cosine) shows the bus's light; the others show
/// the light of the streets across.
const ALONG: f64 = 0.7;

/// The signals round one junction or crossing.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Set {
    pub at: DVec2,
    /// The way the first bus came, a unit vector.
    axis: DVec2,
    /// Whether that way has green, or the streets across.
    going: bool,
    /// How long ago (s) a change began.
    changing: Option<f64>,
    asked: bool,
    /// Its latest change's number.
    changed: u64,
}

impl Set {
    fn new(at: DVec2, axis: DVec2, going: bool, changed: u64) -> Set {
        Set {
            at,
            axis,
            going,
            changing: None,
            asked: going,
            changed,
        }
    }

    fn follows(&self, way: DVec2) -> bool {
        self.axis.dot(way).abs() > ALONG
    }

    /// What a signal facing along `way` (either way) shows.
    pub fn light(&self, way: DVec2) -> Light {
        let had_green = self.follows(way) == self.going;
        match (self.changing, had_green) {
            (None, true) => Light::Green,
            (None, false) => Light::Red,
            (Some(t), true) if t < AMBER_S => Light::Amber,
            (Some(t), false) if t >= ALL_RED_S => Light::RedAmber,
            _ => Light::Red,
        }
    }

    fn step(&mut self, dt: f64) {
        match &mut self.changing {
            Some(t) => {
                *t += dt;
                if *t >= CHANGE_S {
                    self.changing = None;
                    self.going = !self.going;
                }
            }
            None if self.asked != self.going => self.changing = Some(0.0),
            None => {}
        }
    }
}

/// Every set of signals a bus has come to and that is still near.
#[derive(Clone, Debug, Default)]
pub struct Lights {
    sets: Vec<Set>,
    /// How many changes there have been.
    pub changes: u64,
}

impl Lights {
    /// The set nearest `at`, if its signals reach there.
    pub fn about(&self, at: DVec2) -> Option<&Set> {
        self.nearest(at, REACH_M).map(|k| &self.sets[k])
    }

    fn nearest(&self, at: DVec2, reach_m: f64) -> Option<usize> {
        let near = |k: &usize| self.sets[*k].at.distance_squared(at);
        (0..self.sets.len())
            .filter(|k| near(k) < reach_m * reach_m)
            .min_by(|a, b| near(a).total_cmp(&near(b)))
    }

    /// The set at each of `lights` (where it is, and the way a bus comes to it), once each: a
    /// bus that turns within a junction goes by the light it came to.
    fn sets_at(&self, lights: &[(DVec2, DVec2)]) -> Vec<(usize, DVec2)> {
        let mut found: Vec<(usize, DVec2)> = Vec::new();
        for &(at, way) in lights {
            // Lights nearer than this belong to one junction.
            let Some(k) = self.nearest(at, ONE_SET_M) else {
                continue;
            };
            if found.iter().all(|f| f.0 != k) {
                found.push((k, way));
            }
        }
        found
    }

    /// A bus that comes to `lights` asks them to let it go, or to stop it.
    pub fn ask(&mut self, lights: &[(DVec2, DVec2)], go: bool) {
        for &(at, way) in lights {
            if self.nearest(at, ONE_SET_M).is_none() {
                // Whatever it showed before, a signal starts on red or green.
                let going = (at.x + at.y).rem_euclid(2.0) < 1.0;
                self.changes += 1;
                self.sets.push(Set::new(at, way, going, self.changes));
            }
        }
        for (k, way) in self.sets_at(lights) {
            let set = &mut self.sets[k];
            set.asked = set.follows(way) == go;
        }
    }

    /// What a bus that comes to `lights` sees there. No bus has come to a set not yet kept.
    pub fn seen(&self, lights: &[(DVec2, DVec2)]) -> impl Iterator<Item = Light> {
        let sets = self.sets_at(lights);
        sets.into_iter().map(|(k, way)| self.sets[k].light(way))
    }

    /// Whether a signal between `low` and `high` changed after the change numbered `since`.
    pub fn changed(&self, since: u64, low: DVec2, high: DVec2) -> bool {
        let near = |at: DVec2| at.clamp(low, high).distance(at) < REACH_M;
        self.sets.iter().any(|s| s.changed > since && near(s.at))
    }

    /// Lets time pass, and forgets the sets farther than `reach_m` from `eye`.
    pub fn step(&mut self, dt: f64, eye: DVec2, reach_m: f64) {
        self.sets.retain(|s| s.at.distance(eye) < reach_m);
        for set in &mut self.sets {
            let ways = [set.axis, set.axis.perp()];
            let before = ways.map(|w| set.light(w));
            set.step(dt);
            if before != ways.map(|w| set.light(w)) {
                self.changes += 1;
                set.changed = self.changes;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(lights: &Lights, way: DVec2) -> Light {
        lights.seen(&[(DVec2::ZERO, way)]).next().unwrap()
    }

    #[test]
    fn a_change_goes_through_amber_red_and_red_with_amber() {
        let mut lights = Lights::default();
        lights.ask(&[(DVec2::ZERO, DVec2::X)], true);
        for _ in 0..20 {
            lights.step(0.5, DVec2::ZERO, 100.0);
        }
        assert_eq!(seen(&lights, DVec2::X), Light::Green);
        assert_eq!(seen(&lights, DVec2::Y), Light::Red);
        lights.ask(&[(DVec2::X, DVec2::Y)], true);
        let mut shown = vec![];
        for _ in 0..30 {
            lights.step(0.25, DVec2::ZERO, 100.0);
            let now = [DVec2::X, -DVec2::Y].map(|w| seen(&lights, w));
            if shown.last() != Some(&now) {
                shown.push(now);
            }
        }
        use Light::*;
        assert_eq!(
            shown,
            [[Amber, Red], [Red, Red], [Red, RedAmber], [Red, Green],]
        );
        assert!(lights.changes >= 4);
        let (low, high) = (DVec2::new(20.0, 0.0), DVec2::splat(400.0));
        assert!(lights.changed(2, low, high));
        assert!(!lights.changed(lights.changes, low, high));
        assert!(!lights.changed(2, DVec2::splat(30.0), high));
    }

    #[test]
    fn signals_belong_to_the_nearest_set_and_far_sets_are_forgotten() {
        let mut lights = Lights::default();
        lights.ask(&[(DVec2::ZERO, DVec2::X)], true);
        lights.ask(&[(DVec2::new(40.0, 0.0), DVec2::X)], false);
        assert_eq!(lights.about(DVec2::new(22.0, 0.0)).unwrap().at.x, 40.0);
        assert!(lights.about(DVec2::new(0.0, 30.0)).is_none());
        // Nothing stands where no bus has been, so nothing holds one up.
        assert_eq!(lights.seen(&[(DVec2::splat(500.0), DVec2::X)]).next(), None);
        lights.step(0.1, DVec2::new(90.0, 0.0), 60.0);
        assert!(lights.about(DVec2::ZERO).is_none());
    }

    #[test]
    fn a_bus_that_turns_within_a_junction_goes_by_the_light_it_came_to() {
        let mut lights = Lights::default();
        let way = [(DVec2::ZERO, DVec2::X), (DVec2::new(5.0, 0.0), DVec2::Y)];
        lights.ask(&way, true);
        for _ in 0..20 {
            lights.step(0.5, DVec2::ZERO, 100.0);
        }
        assert_eq!(lights.seen(&way).collect::<Vec<_>>(), [Light::Green]);
    }
}
