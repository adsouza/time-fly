//! An animal on its own: it feeds or looks about for a while, then walks on, to another plant
//! if it eats them.

use super::gait::{Figure, Ground};
use super::mover::{Build, Mover, Want};
use super::{Dice, Range, paces, toward, way, wrapped};
use crate::theropods;
use bevy_math::DVec2;

/// How long it feeds or looks about (s).
const REST_S: [f64; 2] = [9., 26.];
/// How long it keeps on toward one place (s) before it thinks better of it.
const PATIENCE_S: f64 = 45.;
/// How long something may bar its way (s) before it goes somewhere else.
const BARRED_S: f64 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    Rest { left_s: f64 },
    Walk { to: DVec2, left_s: f64 },
}

#[derive(Clone, Debug)]
pub struct Wander {
    build: Build,
    mover: Mover,
    range: Range,
    /// The plants it feeds at, and how far (m) ahead of its middle its mouth is.
    food: Vec<DVec2>,
    mouth: f64,
    doing: Doing,
    barred_s: f64,
    look: f64,
    /// How long it stays at one place (s), the least and the most.
    rest_s: [f64; 2],
    dice: Dice,
}

impl Wander {
    /// One of `build` standing at `at` with `heading`, at home on `range`, where `food` grows.
    pub fn new(
        build: Build,
        range: Range,
        at: DVec2,
        heading: f64,
        food: Vec<DVec2>,
        seed: u32,
    ) -> Self {
        let mut dice = Dice::new(seed);
        // They don't all set off together.
        let left_s = dice.between(1., REST_S[1]);
        Self {
            mover: Mover::new(&build, at, heading),
            mouth: f64::from(crate::muzzle(build.kind) * build.scale),
            build,
            range,
            food,
            doing: Doing::Rest { left_s },
            barred_s: 0.,
            look: 0.,
            rest_s: REST_S,
            dice,
        }
    }

    /// The same, staying at each place for as long as `rest_s` (the least and the most).
    pub(super) fn resting(self, rest_s: [f64; 2]) -> Self {
        Self { rest_s, ..self }
    }

    pub fn build(&self) -> &Build {
        &self.build
    }

    pub fn range(&self) -> &Range {
        &self.range
    }

    pub fn range_mut(&mut self) -> &mut Range {
        &mut self.range
    }

    pub fn mover(&self) -> &Mover {
        &self.mover
    }

    pub(super) fn walkers(&mut self) -> impl Iterator<Item = (&Build, &mut Mover)> {
        std::iter::once((&self.build, &mut self.mover))
    }

    pub(super) fn mover_mut(&mut self) -> &mut Mover {
        &mut self.mover
    }

    pub fn figure(&self, ground: &Ground) -> Figure {
        self.mover.figure(&self.build, ground)
    }

    /// Whether it is on its way somewhere.
    pub fn walks(&self) -> bool {
        matches!(self.doing, Doing::Walk { .. })
    }

    /// Somewhere to go: the best of a few places, the nearer ahead of it the better. `None` if
    /// there is no room for it at any.
    fn somewhere(&mut self) -> Option<DVec2> {
        let mut best: Option<(f64, DVec2)> = None;
        for _ in 0..10 {
            let eats = !self.food.is_empty() && self.dice.chance(0.8);
            let to = if eats {
                self.food[(self.dice.unit() * (self.food.len() as f64 - 1.)).round() as usize]
            } else {
                let far = self.range.half() * 0.8;
                let aside = DVec2::new(self.dice.between(-far, far), self.dice.between(-far, far));
                self.range.centre() + aside
            };
            let off = to - self.mover.at;
            let on = off.length() - self.mouth;
            if on < 0.4 * self.build.sweep() {
                continue;
            }
            let heading = off.to_angle();
            let there = self.mover.at + way(heading) * on;
            let room = Mover::room(&self.build, &self.range, &[], there, heading);
            if room < 0. {
                continue;
            }
            // What stands between is gone round, at a cost.
            let shut = (1..8)
                .map(|i| self.mover.at + way(heading) * on * f64::from(i) / 8.)
                .filter(|p| self.range.gap(*p, &[]) < self.build.girth)
                .count();
            let turn = wrapped(heading - self.mover.heading).abs();
            let cost = 1.2 * turn + 0.9 * shut as f64 + self.dice.unit();
            if best.is_none_or(|(c, _)| cost < c) {
                best = Some((cost, to));
            }
        }
        best.map(|(_, to)| to)
    }

    fn rest(&mut self) {
        let left_s = self.dice.between(self.rest_s[0], self.rest_s[1]);
        self.doing = Doing::Rest { left_s };
        self.barred_s = 0.;
    }

    /// Goes on for `dt` seconds.
    pub fn advance(&mut self, dt: f64) {
        let stay = Want {
            heading: self.mover.heading,
            pace: 0.,
            turn: 0.,
        };
        let want = match self.doing {
            Doing::Rest { left_s } if left_s > 0. => {
                self.doing = Doing::Rest {
                    left_s: left_s - dt,
                };
                stay
            }
            Doing::Rest { .. } => {
                match self.somewhere() {
                    Some(to) => {
                        let left_s = PATIENCE_S;
                        self.doing = Doing::Walk { to, left_s };
                    }
                    None => self.rest(),
                }
                stay
            }
            Doing::Walk { to, left_s } => {
                let off = to - self.mover.at;
                let on = off.length() - self.mouth;
                if on < 0.15 || left_s < 0. || self.barred_s > BARRED_S {
                    self.rest();
                    stay
                } else {
                    self.doing = Doing::Walk {
                        to,
                        left_s: left_s - dt,
                    };
                    let straight = off.to_angle();
                    let heading = if on < 0.5 * self.build.nose {
                        straight
                    } else {
                        (self.mover).steer(&self.build, &self.range, &[], straight)
                    };
                    let slow = (on / (0.5 * self.build.stride_m)).clamp(0.25, 1.);
                    Want {
                        heading,
                        pace: self.build.walk_mps * slow,
                        turn: self.build.turn_rps,
                    }
                }
            }
        };
        let free = self.mover.advance(&self.build, &self.range, &[], want, dt);
        self.barred_s = if free { 0. } else { self.barred_s + dt };
        // A hunter on its own looks about as it goes.
        if theropods::ALL.contains(&self.build.kind) || paces::eats_meat(self.build.kind) {
            if self.dice.chance(0.25 * dt) {
                self.look = self.dice.between(-0.8, 0.8);
            }
            self.mover.gaze = toward(self.mover.gaze, self.look, 0.7 * dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::STEP_S;
    use super::super::herds_tests::legs_of;
    use super::*;
    use crate::{
        BROWSER, HORNED, PLATED, animal_scale, cenozoic, desert, early, modern, on_foot,
        ornithischians, theropods,
    };

    fn build(kind: usize) -> Build {
        Build::new(kind, legs_of(kind), animal_scale(kind)).unwrap()
    }

    /// The living animals and those of the Ice Ages that walk.
    fn later() -> impl Iterator<Item = usize> {
        let kinds = cenozoic::BASE..modern::BASE + modern::ALL.len();
        let up = on_foot::BASE..on_foot::BASE + on_foot::RESTING.len();
        kinds.chain(up).filter(|k| paces::pace(*k).is_some())
    }

    fn walkers() -> Vec<usize> {
        let early = [
            early::LYSTRO,
            early::PROTERO,
            early::PROCOLOPHONID,
            early::SAIL,
        ];
        [BROWSER, HORNED, PLATED]
            .into_iter()
            .chain(early)
            .chain(theropods::ALL)
            .chain(ornithischians::ALL)
            .chain([desert::BASE, desert::BASE + 1])
            .chain(later())
            .collect()
    }

    fn slope(p: DVec2) -> f64 {
        40. + 0.05 * p.x - 0.03 * p.y
    }

    fn wander(kind: usize, trees: &[(DVec2, f64)], seed: u32) -> Wander {
        let range = Range::new(DVec2::ZERO, 32., trees.to_vec(), slope, |_| false);
        let food = vec![
            DVec2::new(20., 4.),
            DVec2::new(-14., 18.),
            DVec2::new(3., -21.),
        ];
        Wander::new(build(kind), range, DVec2::new(1., 2.), 0.4, food, seed)
    }

    #[test]
    fn each_kind_walks_about_its_tile_and_rests() {
        for kind in walkers() {
            let mut w = wander(kind, &[], 5);
            let (mut gone, mut rested) = (0., 0);
            for _ in 0..(300. / STEP_S) as usize {
                let at = w.mover.at;
                w.advance(STEP_S);
                gone += w.mover.at.distance(at);
                rested += usize::from(!w.walks());
            }
            let size = w.build.sweep();
            assert!(gone > 2. * size, "{kind}: {gone} m of {size}");
            assert!(rested > 1000, "{kind}: {rested}");
        }
    }

    #[test]
    fn it_keeps_off_trunks_and_moves_smoothly() {
        let trees = [
            (DVec2::new(10., 3.), 0.5),
            (DVec2::new(-6., 10.), 0.4),
            (DVec2::new(4., -10.), 0.6),
        ];
        for kind in walkers() {
            let mut w = wander(kind, &trees, 11);
            for _ in 0..4000 {
                let before = w.mover.clone();
                w.advance(STEP_S);
                let m = &w.mover;
                assert!(Mover::room(&w.build, &w.range, &[], m.at, m.heading) > -1e-6);
                let most = 1.01 * w.build.walk_mps * STEP_S;
                assert!(m.at.distance(before.at) <= most);
                let turned = wrapped(m.heading - before.heading).abs();
                assert!(turned <= 1.01 * w.build.turn_rps * STEP_S);
            }
        }
    }

    #[test]
    fn a_foot_on_the_ground_stays_where_it_is_and_the_legs_reach_it() {
        for kind in walkers() {
            let mut w = wander(kind, &[], 3);
            let tall = f64::from(w.build.limbs[0].hip.y * w.build.scale);
            let (mut lifted, mut worst) = (0, 0f64);
            for _ in 0..6000 {
                let before = w.mover.gait_planted();
                w.advance(STEP_S);
                let after = w.mover.gait_planted();
                let figure = w.figure(&slope);
                for ((a, b), limb) in before.iter().zip(&after).zip(&w.build.limbs) {
                    let Some(b) = b else {
                        lifted += 1;
                        continue;
                    };
                    if let Some(a) = a {
                        assert_eq!(a, b, "{kind}: a foot slid");
                    }
                    let sole = figure.sole(limb, w.build.scale);
                    let want = DVec3::new(b.x, slope(*b), b.y);
                    worst = worst.max(sole.distance(want) / tall);
                }
            }
            assert!(lifted > 200, "{kind} {lifted}");
            assert!(worst < 0.04, "{kind}: {worst}");
        }
    }

    use bevy_math::DVec3;
}
