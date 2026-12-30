//! A caravan on the march: camels one behind another, each in the track of the one ahead. Their
//! leader takes them on a wide round of the dunes, so that they never cross their own track, and
//! now and then they all come to a stand and look about.

use super::gait::{Figure, Ground};
use super::mover::{Build, Mover, Want};
use super::{Dice, Placed, Range, toward, way, wrapped};
use bevy_math::DVec2;
use std::f64::consts::{PI, TAU};

/// Half the side (m) of the ground that a caravan goes round.
pub const MARCH_M: f64 = 72.;
/// How far (m) one keeps its nose behind the tail ahead.
const APART_M: f64 = 1.3;
/// How far apart (m) the points of the leader's track are.
const TRACK_M: f64 = 0.3;
/// How far ahead (m) along the track one looks to where it goes.
const AHEAD_M: f64 = 1.8;
/// How far (m) one falls behind its place before it sets off, and how near to it it stops.
const SETS_OFF_M: f64 = 0.8;
const STOPS_M: f64 = 0.1;
/// The leader gives what stands in its way this much more room (m) than it needs, for those behind.
const BERTH_M: f64 = 0.5;
/// How far (m) one may fall behind the one ahead of it before the leader waits.
const STRAGGLES_M: f64 = 3.5;
/// How long they stand (s), and how often they do at a turn of their way.
const STAND_S: [f64; 2] = [8., 22.];
const STANDS: f64 = 0.25;
/// How near (m) to a turn of its way the leader goes on to the next.
const ROUNDED_M: f64 = 2.5;
/// How long (s) something may bar the leader's way before it takes another.
const BARRED_S: f64 = 1.5;
/// How far out from the middle of their ground they go round, over half its side.
const ROUND: [f64; 2] = [0.5, 0.8];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    Stand { left_s: f64 },
    March { to: DVec2, left_s: f64 },
}

#[derive(Clone, Debug)]
struct Camel {
    kind: usize,
    build: Build,
    mover: Mover,
    /// How far (m) along the track it is, and how far behind the leader its place is.
    gone_m: f64,
    behind_m: f64,
    walks: bool,
    /// Where its head turns to (radians).
    look: f64,
}

/// Where the leader has gone, back to the last of them.
#[derive(Clone, Debug)]
struct Track {
    /// Points [`TRACK_M`] apart, and how far along the track the first of them is.
    points: Vec<DVec2>,
    first_m: f64,
}

impl Track {
    fn from(at: DVec2) -> Self {
        Self {
            points: vec![at],
            first_m: 0.,
        }
    }

    fn last(&self) -> DVec2 {
        self.points[self.points.len() - 1]
    }

    /// How long it is, from where it was begun to `at`, whither it has been laid.
    fn length_m(&self, at: DVec2) -> f64 {
        self.first_m + (self.points.len() - 1) as f64 * TRACK_M + self.last().distance(at)
    }

    /// On to `to`.
    fn lay(&mut self, to: DVec2) {
        while self.last().distance(to) >= TRACK_M {
            let next = self.last() + (to - self.last()).normalize() * TRACK_M;
            self.points.push(next);
        }
    }

    /// The place `gone_m` along it, at its end if it is no longer than that.
    fn at(&self, gone_m: f64) -> DVec2 {
        let i = ((gone_m - self.first_m) / TRACK_M).max(0.) as usize;
        self.points[i.min(self.points.len() - 1)]
    }

    /// Forgets all but the last of what lies before `gone_m`.
    fn forget(&mut self, gone_m: f64) {
        let old = ((gone_m - self.first_m) / TRACK_M).max(0.) as usize;
        // Not at every step.
        if old > 64 {
            self.points.drain(..old);
            self.first_m += old as f64 * TRACK_M;
        }
    }
}

#[derive(Clone, Debug)]
pub struct Caravan {
    /// The leader first.
    string: Vec<Camel>,
    /// The leader as it steers: as wide again as its [`BERTH_M`].
    wide: Build,
    track: Track,
    range: Range,
    doing: Doing,
    /// Which way round they go: 1 or -1.
    round: f64,
    /// How fast (m/s) they march: as fast as the slowest.
    pace: f64,
    barred_s: f64,
    dice: Dice,
}

impl Caravan {
    /// Those of `placed` as they stand on `range`: the foremost leads.
    ///
    /// # Panics
    /// If there are none.
    pub fn new(range: Range, mut placed: Vec<Placed>, seed: u32) -> Self {
        let mut dice = Dice::new(seed);
        let ahead: DVec2 = placed.iter().map(|p| way(p.heading)).sum();
        placed.sort_by(|a, b| b.at.dot(ahead).total_cmp(&a.at.dot(ahead)));
        let last = &placed[placed.len() - 1];
        let mut track = Track::from(last.at - way(last.heading) * TRACK_M);
        let mut string = Vec::new();
        for p in placed.into_iter().rev() {
            track.lay(p.at);
            string.push(Camel {
                kind: p.kind,
                mover: Mover::new(&p.build, p.at, p.heading),
                gone_m: track.length_m(p.at),
                behind_m: 0.,
                walks: false,
                look: 0.,
                build: p.build,
            });
        }
        string.reverse();
        let mut behind_m = 0.;
        for i in 1..string.len() {
            behind_m += APART_M - string[i - 1].build.tail + string[i].build.nose;
            string[i].behind_m = behind_m;
        }
        let pace = string.iter().map(|c| c.build.walk_mps).fold(9., f64::min);
        let mut wide = string[0].build.clone();
        wide.girth += BERTH_M;
        Self {
            string,
            wide,
            track,
            range,
            doing: Doing::Stand {
                left_s: dice.between(0.5, 5.),
            },
            round: dice.sign(),
            pace,
            barred_s: 0.,
            dice,
        }
    }

    pub fn range(&self) -> &Range {
        &self.range
    }

    pub fn range_mut(&mut self) -> &mut Range {
        &mut self.range
    }

    /// The model of each and its size, the leader first.
    pub fn animals(&self) -> impl Iterator<Item = (usize, f32)> + '_ {
        self.string.iter().map(|c| (c.kind, c.build.scale))
    }

    pub(super) fn walkers(&mut self) -> impl Iterator<Item = (&Build, &mut Mover)> {
        self.string.iter_mut().map(|c| (&c.build, &mut c.mover))
    }

    pub fn movers(&self) -> impl Iterator<Item = &Mover> {
        self.string.iter().map(|c| &c.mover)
    }

    /// How each stands on `ground`.
    pub fn figures(&self, ground: &Ground) -> Vec<Figure> {
        let figure = |c: &Camel| {
            let mut figure = c.mover.figure(&c.build, ground);
            // The neck pumps fore and aft twice a stride.
            let (part, moving) = c.mover.beat();
            figure.bow = (0.16 * moving * (1. + (2. * TAU * part).sin())) as f32;
            figure
        };
        self.string.iter().map(figure).collect()
    }

    /// The next turn of their way: a place farther round their ground with a clear way to it.
    fn onward(&mut self) -> Option<DVec2> {
        let lead = &self.string[0];
        let (from, girth) = (lead.mover.at, lead.build.girth);
        let (centre, half) = (self.range.centre(), self.range.half());
        let out = from - centre;
        // From the middle it goes straight on, out to the round.
        let (angle, turn) = if out.length() < 0.25 * half {
            (lead.mover.heading, [-0.5, 0.5])
        } else {
            (out.to_angle(), [0.4 * self.round, 0.95 * self.round])
        };
        let mut best: Option<(usize, DVec2)> = None;
        for _ in 0..24 {
            let far = self.dice.between(ROUND[0], ROUND[1]) * half;
            let to = centre + way(angle + self.dice.between(turn[0], turn[1])) * far;
            let shut = (1..=12)
                .filter(|i| {
                    let p = from.lerp(to, f64::from(*i) / 12.);
                    self.range.gap(p, &[]) < girth + 0.5
                })
                .count();
            if best.is_none_or(|(least, _)| shut < least) {
                best = Some((shut, to));
            }
            if shut == 0 {
                break;
            }
        }
        best.filter(|(shut, _)| *shut < 4).map(|(_, to)| to)
    }

    fn stand(&mut self) {
        self.doing = Doing::Stand {
            left_s: self.dice.between(STAND_S[0], STAND_S[1]),
        };
    }

    /// Off to the next turn, or back the way they came if there is none.
    fn march(&mut self) {
        self.barred_s = 0.;
        match self.onward() {
            Some(to) => {
                let far = to.distance(self.string[0].mover.at);
                let left_s = 2. * far / self.pace + 10.;
                self.doing = Doing::March { to, left_s };
            }
            None => {
                self.round = -self.round;
                self.stand();
            }
        }
    }

    /// Goes on for `dt` seconds.
    pub fn advance(&mut self, dt: f64) {
        self.lead(dt);
        let end_m = self.track.length_m(self.string[0].mover.at);
        self.string[0].gone_m = end_m;
        for i in 1..self.string.len() {
            let place_m = self.place_m(i);
            let camel = &mut self.string[i];
            follow(camel, &self.track, &self.range, place_m, self.pace, dt);
        }
        let last = &self.string[self.string.len() - 1];
        self.track.forget(last.gone_m);
        for camel in &mut self.string {
            if self.dice.chance(0.12 * dt) {
                camel.look = self.dice.between(-0.6, 0.6);
            }
            camel.mover.gaze = toward(camel.mover.gaze, camel.look, 0.4 * dt);
        }
    }

    /// How far along the track the place of the `i`th is: so far behind the one ahead of it.
    fn place_m(&self, i: usize) -> f64 {
        let ahead = &self.string[i - 1];
        ahead.gone_m + ahead.behind_m - self.string[i].behind_m
    }

    fn lead(&mut self, dt: f64) {
        let at = self.string[0].mover.at;
        match &mut self.doing {
            Doing::Stand { left_s } => {
                *left_s -= dt;
                if *left_s <= 0. {
                    self.march();
                }
            }
            Doing::March { to, left_s } => {
                *left_s -= dt;
                if self.barred_s > BARRED_S || *left_s <= 0. {
                    self.round = -self.round;
                    self.march();
                } else if at.distance(*to) < ROUNDED_M {
                    if self.dice.chance(STANDS) {
                        self.stand();
                    } else {
                        self.march();
                    }
                }
            }
        }
        let straggles = |i| self.place_m(i) - self.string[i].gone_m > STRAGGLES_M;
        let waits = (1..self.string.len()).any(straggles);
        let (lead, rest) = self.string.split_at_mut(1);
        let lead = &mut lead[0];
        let others: Vec<_> = rest.iter().flat_map(|c| c.mover.body(&c.build)).collect();
        let want = match self.doing {
            Doing::Stand { .. } => Want {
                heading: lead.mover.heading,
                pace: 0.,
                turn: 0.,
            },
            Doing::March { to, .. } => {
                let straight = (to - at).to_angle();
                Want {
                    heading: (lead.mover).steer(&self.wide, &self.range, &others, straight),
                    pace: if waits { 0.3 * self.pace } else { self.pace },
                    turn: lead.build.turn_rps,
                }
            }
        };
        let free = (lead.mover).advance(&lead.build, &self.range, &others, want, dt);
        self.barred_s = if free { 0. } else { self.barred_s + dt };
        self.track.lay(lead.mover.at);
    }
}

/// `camel` goes on along the `track` toward its place in the string, `place_m` along it.
fn follow(camel: &mut Camel, track: &Track, range: &Range, place_m: f64, pace: f64, dt: f64) {
    let at = camel.mover.at;
    // On along the track for as long as that is nearer.
    while camel.gone_m < place_m
        && track.at(camel.gone_m + TRACK_M).distance(at) <= track.at(camel.gone_m).distance(at)
    {
        camel.gone_m += TRACK_M;
    }
    let short_m = place_m - camel.gone_m;
    camel.walks = short_m > if camel.walks { STOPS_M } else { SETS_OFF_M };
    let heading = camel.mover.heading;
    let want = if camel.walks {
        let to = track.at(camel.gone_m + AHEAD_M) - at;
        let off = wrapped(to.to_angle() - heading).clamp(-0.6 * PI, 0.6 * PI);
        Want {
            heading: heading + off,
            pace: pace * (0.45 + 0.55 * short_m / SETS_OFF_M).min(1.2),
            turn: camel.build.turn_rps,
        }
    } else {
        Want {
            heading,
            pace: 0.,
            turn: 0.,
        }
    };
    camel.mover.advance(&camel.build, range, &[], want, dt);
}

#[cfg(test)]
mod tests {
    use super::super::herds_tests::legs_of;
    use super::super::{Party, STEP_S, Stood, Tread};
    use super::*;
    use crate::desert;
    use bevy_math::DVec3;

    fn slope(p: DVec2) -> f64 {
        40. + 0.05 * p.x - 0.03 * p.y
    }

    /// `count` camels as a survey stands them, the second a calf if there are four, on ground with
    /// `rocks` on it.
    fn camels(count: usize, rocks: &[(DVec2, f64)], seed: u32) -> Party {
        let mut dice = Dice::new(seed);
        let yaw = 0.3 * f64::from(seed);
        let stood: Vec<_> = (0..count)
            .map(|i| Stood {
                kind: desert::BASE + seed as usize % 2,
                at: way(-yaw) * 5.8 * (i as f64 - 0.5 * (count - 1) as f64)
                    + way(-yaw).perp() * dice.between(-3., 3.),
                yaw: (yaw + dice.between(-0.4, 0.4)) as f32,
                scale: if i == 1 && count > 3 { 0.62 } else { 0.95 },
            })
            .collect();
        let range = Range::new(DVec2::ZERO, MARCH_M, rocks.to_vec(), slope, |_| false);
        Party::caravan(range, &legs_of, &stood, seed).unwrap()
    }

    const ROCKS: [(DVec2, f64); 4] = [
        (DVec2::new(40., 8.), 1.5),
        (DVec2::new(-30., 34.), 2.5),
        (DVec2::new(-20., -38.), 1.2),
        (DVec2::new(14., -44.), 3.),
    ];

    #[test]
    fn they_march_far_in_single_file_and_stand_now_and_then() {
        for (count, seed) in [(2, 1), (3, 2), (5, 3), (5, 4), (5, 8), (1, 5)] {
            let mut p = camels(count, &ROCKS, seed);
            assert!(p.is_caravan() && p.beasts().len() == count);
            let (mut gone, mut stood) = (0., 0);
            let (mut in_file, mut looked) = (0, 0);
            for step in 0..(600. / STEP_S) as usize {
                let was = p.movers()[0].at;
                p.advance(STEP_S);
                let at: Vec<_> = p.movers().iter().map(|m| m.at).collect();
                gone += at[0].distance(was);
                stood += usize::from(at[0].distance(was) < 1e-4);
                // None is ever in another.
                for (i, a) in at.iter().enumerate() {
                    let near = at[..i].iter().map(|b| b.distance(*a));
                    assert!(near.fold(9., f64::min) > 1.6, "{seed}: {at:?}");
                }
                if step as f64 * STEP_S > 30. {
                    let apart = at.windows(2).map(|w| w[0].distance(w[1]));
                    looked += count - 1;
                    in_file += apart.filter(|d| (3.2..7.2).contains(d)).count();
                }
            }
            assert!(gone > 250., "{seed}: {gone}");
            assert!((100..9_000).contains(&stood), "{seed}: {stood}");
            assert!(10 * in_file >= 9 * looked, "{seed}: {in_file} of {looked}");
        }
    }

    #[test]
    fn no_foot_slides_and_they_tread_on_soft_pads() {
        for seed in 0..4 {
            let mut p = camels(5, &ROCKS, seed);
            let legs = legs_of(desert::BASE + seed as usize % 2);
            let (mut worst, mut falls) = (0f64, 0);
            for _ in 0..3000 {
                let before: Vec<_> = p.movers().into_iter().map(Mover::gait_planted).collect();
                p.advance(STEP_S);
                for fall in p.take_footfalls() {
                    assert_eq!(fall.tread, Tread::Pad);
                    falls += 1;
                }
                let (sizes, figures) = (p.beasts(), p.figures(&slope));
                for (i, m) in p.movers().into_iter().enumerate() {
                    let feet = before[i].iter().zip(m.gait_planted());
                    for ((was, is), limb) in feet.zip(&legs) {
                        let Some(is) = is else { continue };
                        if let Some(was) = was {
                            assert_eq!(*was, is, "a foot slid");
                        }
                        let want = DVec3::new(is.x, slope(is), is.y);
                        let off = figures[i].sole(limb, sizes[i].scale).distance(want);
                        worst = worst.max(off / f64::from(limb.hip.y * sizes[i].scale));
                    }
                }
            }
            assert!(worst < 0.06, "{seed}: {worst}");
            assert!(falls > 600, "{seed}: {falls}");
        }
    }

    #[test]
    fn where_there_is_no_way_on_they_stay() {
        let range = Range::new(DVec2::ZERO, MARCH_M, Vec::new(), slope, |p| p.length() > 9.);
        let stood = [Stood {
            kind: desert::BASE,
            at: DVec2::ZERO,
            yaw: 0.,
            scale: 1.,
        }];
        let mut p = Party::caravan(range, &legs_of, &stood, 3).unwrap();
        for _ in 0..2000 {
            p.advance(STEP_S);
        }
        assert!(p.movers()[0].at.length() < 9.);
    }
}
