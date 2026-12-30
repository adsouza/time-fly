//! Hunters going round prey that keeps turning to face them.
//!
//! Each hunter keeps its own time: it goes round one way for a while, nearer in or farther out,
//! stops to watch, turns back the other way, or darts in at the prey and sheers off. The prey
//! watches the one that worries it most and shuffles round to face it, a moment late and never
//! quite exactly, and now and then makes a short rush of its own. Nobody is caught.

use super::gait::{Figure, Ground};
use super::mover::{Build, Mover, Want};
use super::{Dice, Range, toward, way, wrapped};
use bevy_math::DVec2;
use std::f64::consts::{FRAC_PI_2, TAU};

/// The most hunters in one hunt.
const MOST_HUNTERS: usize = 4;
/// How near (m) the bodies of a hunt come to each other.
const APART_M: f64 = 0.35;

/// Who takes part: how the prey and the hunters are built, and how many hunters there are.
#[derive(Clone, Debug)]
pub struct Cast {
    pub prey: Build,
    pub hunter: Build,
    pub hunters: usize,
}

impl Cast {
    /// How far (m) from the middle of the prey the hunters go round it.
    pub fn round_m(&self) -> f64 {
        // One can turn about there without its tail reaching the prey.
        let clear = self.prey.sweep() - 0.75 * self.hunter.tail + 0.8;
        // Room on the round for each to follow the next.
        let long = self.hunter.nose - self.hunter.tail;
        clear.max(1.8 * long * self.hunters as f64 / TAU)
    }
}

/// How much of the round about `at` has room for a hunter, 0 to 1; 0 too if the prey can't turn
/// about there.
pub fn room_for(cast: &Cast, range: &Range, at: DVec2) -> f64 {
    const ROUND: u32 = 24;
    let turn = |k: u32, n: u32| TAU * f64::from(k) / f64::from(n);
    let turns = (0..8).all(|k| Mover::room(&cast.prey, range, &[], at, turn(k, 8)) > 0.);
    if !turns {
        return 0.;
    }
    let free = (0..ROUND)
        .filter(|&k| {
            let angle = turn(k, ROUND);
            let spot = at + way(angle) * cast.round_m();
            Mover::room(&cast.hunter, range, &[], spot, angle + FRAC_PI_2) > 0.
        })
        .count();
    free as f64 / f64::from(ROUND)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    /// Goes round the prey, `out` times the usual distance from it.
    Circle { out: f64, brisk: f64 },
    /// Stands and watches it.
    Watch,
    /// Darts in at it.
    Dart,
    /// Backs off from it, still facing it.
    Withdraw,
}

#[derive(Clone, Debug)]
struct Hunter {
    mover: Mover,
    /// Which way round it goes: 1 or -1.
    sense: f64,
    doing: Doing,
    left_s: f64,
    barred_s: f64,
    /// How long it goes on roaring (s).
    roar_s: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stand {
    /// Keeps the one that worries it before it.
    Face,
    /// Rushes at it.
    Rush,
    /// Backs to where it stood.
    Back,
}

#[derive(Clone, Debug)]
struct Prey {
    mover: Mover,
    home: DVec2,
    stand: Stand,
    left_s: f64,
    /// Which hunter it minds, and when it looks again for the worst of them (s).
    minds: usize,
    look_s: f64,
    /// How far off it lets that one get before it turns after it (radians), and whether it is
    /// turning.
    slack: f64,
    turning: bool,
    /// How far to one side it turns too far or too little (radians), and how hard.
    amiss: f64,
    haste: f64,
}

#[derive(Clone, Debug)]
pub struct Hunt {
    cast: Cast,
    range: Range,
    prey: Prey,
    hunters: Vec<Hunter>,
    dice: Dice,
}

impl Hunt {
    /// The hunt of `cast` round `at`, on `range`.
    pub fn new(cast: Cast, range: Range, at: DVec2, seed: u32) -> Self {
        let mut dice = Dice::new(seed);
        let count = cast.hunters.clamp(1, MOST_HUNTERS);
        let start = dice.between(0., TAU);
        let mut hunters: Vec<Hunter> = Vec::new();
        for i in 0..count {
            let sense = dice.sign();
            let share = TAU / count as f64;
            let first = start + share * i as f64 + dice.between(-0.3, 0.3) * share;
            // The clearest place near its share of the round.
            let spot = (0..12)
                .map(|k| {
                    let step = if k % 2 == 0 { 1. } else { -1. } * f64::from(k + 1).div_euclid(2.);
                    let angle = first + 0.25 * step;
                    let spot = at + way(angle) * cast.round_m();
                    (spot, angle + sense * FRAC_PI_2)
                })
                .max_by(|a, b| {
                    let others: Vec<_> = (hunters.iter())
                        .flat_map(|h: &Hunter| h.mover.body(&cast.hunter))
                        .collect();
                    let room = |(p, h): &(DVec2, f64)| {
                        Mover::room(&cast.hunter, &range, &others, *p, *h).min(0.5)
                    };
                    // Ties go to the nearest, which comes first.
                    room(a)
                        .total_cmp(&room(b))
                        .then(std::cmp::Ordering::Greater)
                })
                .expect("a dozen places");
            hunters.push(Hunter {
                mover: Mover::new(&cast.hunter, spot.0, spot.1),
                sense,
                doing: Doing::Circle {
                    out: 1.,
                    brisk: dice.between(0.8, 1.1),
                },
                left_s: dice.between(3., 10.),
                barred_s: 0.,
                roar_s: 0.,
            });
        }
        let facing = (hunters[0].mover.at - at).to_angle() + dice.between(-0.8, 0.8);
        let prey = Prey {
            mover: Mover::new(&cast.prey, at, facing),
            home: at,
            stand: Stand::Face,
            left_s: 0.,
            minds: 0,
            look_s: 0.,
            slack: 0.3,
            turning: false,
            amiss: 0.,
            haste: 0.6,
        };
        Self {
            cast,
            range,
            prey,
            hunters,
            dice,
        }
    }

    pub fn cast(&self) -> &Cast {
        &self.cast
    }

    pub fn range(&self) -> &Range {
        &self.range
    }

    pub fn range_mut(&mut self) -> &mut Range {
        &mut self.range
    }

    pub fn prey(&self) -> &Mover {
        &self.prey.mover
    }

    pub(super) fn walkers(&mut self) -> impl Iterator<Item = (&Build, &mut Mover)> {
        let hunters = self.hunters.iter_mut();
        std::iter::once((&self.cast.prey, &mut self.prey.mover))
            .chain(hunters.map(|h| (&self.cast.hunter, &mut h.mover)))
    }

    pub fn hunters(&self) -> impl Iterator<Item = &Mover> {
        self.hunters.iter().map(|h| &h.mover)
    }

    /// How each stands on `ground`: the prey, then the hunters.
    pub fn figures(&self, ground: &Ground) -> Vec<Figure> {
        let prey = self.prey.mover.figure(&self.cast.prey, ground);
        let hunters = self.hunters().map(|h| h.figure(&self.cast.hunter, ground));
        std::iter::once(prey).chain(hunters).collect()
    }

    /// Goes on for `dt` seconds. The hunters that have just begun to roar, by number.
    pub fn advance(&mut self, dt: f64) -> Vec<usize> {
        let roars = (0..self.hunters.len())
            .filter(|&i| self.advance_hunter(i, dt))
            .collect();
        self.advance_prey(dt);
        roars
    }

    /// The bodies the `i`th hunter keeps off: the prey's and the other hunters'.
    fn round_hunter(&self, i: usize) -> Vec<(DVec2, f64)> {
        let prey = self.prey.mover.body(&self.cast.prey);
        let others = (self.hunters.iter().enumerate())
            .filter(|(j, _)| *j != i)
            .flat_map(|(_, h)| h.mover.body(&self.cast.hunter));
        prey.into_iter()
            .chain(others)
            .map(|(p, r)| (p, r + APART_M))
            .collect()
    }

    /// How the `i`th hunter goes on when it has done what it was doing.
    fn decide(&mut self, i: usize) {
        let behind = self.next_on(i, -1.);
        let dice = &mut self.dice;
        let h = &mut self.hunters[i];
        let was = h.doing;
        let roll = dice.unit();
        (h.doing, h.left_s) = match was {
            Doing::Dart => (Doing::Withdraw, dice.between(2., 4.5)),
            Doing::Circle { .. } if roll < 0.25 => (Doing::Watch, dice.between(1.2, 4.5)),
            Doing::Circle { .. } | Doing::Watch if roll < 0.5 => {
                (Doing::Dart, dice.between(2.5, 4.5))
            }
            _ => {
                // It turns back the other way if none comes up behind it.
                if dice.chance(0.3) && behind.is_none_or(|(far, _)| far > 1.) {
                    h.sense = -h.sense;
                }
                let circle = Doing::Circle {
                    out: dice.between(0.92, 1.25),
                    brisk: dice.between(0.7, 1.15),
                };
                (circle, dice.between(4., 13.))
            }
        };
    }

    /// How far (radians) on round the prey from the `i`th hunter the next one is, looking the
    /// way it goes (`look` 1) or behind it (-1), and that one's sense.
    fn next_on(&self, i: usize, look: f64) -> Option<(f64, f64)> {
        let prey = self.prey.mover.at;
        let angle = |h: &Hunter| (h.mover.at - prey).to_angle();
        let me = &self.hunters[i];
        (self.hunters.iter().enumerate())
            .filter(|(j, _)| *j != i)
            .map(|(_, h)| {
                let on = (look * me.sense * (angle(h) - angle(me))).rem_euclid(TAU);
                (on, h.sense)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Keeps the `i`th hunter from running into the next one on its round: it turns back from
    /// one that comes the other way and hangs back from one that goes its own. How much of its
    /// pace it keeps.
    fn give_way(&mut self, i: usize) -> f64 {
        let long = (self.cast.hunter.nose - self.cast.hunter.tail) / self.cast.round_m();
        match self.next_on(i, 1.) {
            Some((far, sense)) if far < 1.7 * long => {
                let me = &mut self.hunters[i];
                if sense != me.sense {
                    me.sense = sense;
                    1.
                } else {
                    ((far - 0.95 * long) / (0.5 * long)).clamp(0., 1.)
                }
            }
            _ => 1.,
        }
    }

    /// Moves the `i`th hunter on; whether it has just begun to roar.
    fn advance_hunter(&mut self, i: usize, dt: f64) -> bool {
        self.hunters[i].left_s -= dt;
        if self.hunters[i].left_s < 0. {
            self.decide(i);
        }
        let free_way = self.give_way(i);
        let others = self.round_hunter(i);
        let round_m = self.cast.round_m();
        let build = &self.cast.hunter;
        let prey = self.prey.mover.at;
        let h = &mut self.hunters[i];
        let off = h.mover.at - prey;
        let (far, out_way) = (off.length(), off.normalize_or(DVec2::X));
        let mut roars = false;
        let want = match h.doing {
            Doing::Watch => Want {
                heading: (-off).to_angle(),
                pace: 0.,
                turn: 0.5 * build.turn_rps,
            },
            Doing::Dart => {
                // It breaks off once its jaws are nearly there.
                let near = self.cast.prey.girth + 1.05 * build.nose + 1.4;
                if far < near {
                    h.left_s = 0.;
                    if h.roar_s <= 0. && self.dice.chance(0.6) {
                        h.roar_s = 1.8;
                        roars = true;
                    }
                }
                Want {
                    heading: (-off).to_angle(),
                    pace: 1.7 * build.walk_mps,
                    turn: 1.4 * build.turn_rps,
                }
            }
            Doing::Withdraw => {
                if far > 1.05 * round_m {
                    h.left_s = 0.;
                }
                Want {
                    heading: (-off).to_angle(),
                    pace: -0.75 * build.walk_mps,
                    turn: 0.6 * build.turn_rps,
                }
            }
            Doing::Circle { out, brisk } => {
                let stray = ((far - out * round_m) / (0.35 * round_m)).clamp(-1., 1.);
                let round = out_way.perp() * h.sense - out_way * stray;
                Want {
                    heading: h.mover.steer(build, &self.range, &others, round.to_angle()),
                    pace: brisk * free_way * build.walk_mps,
                    turn: build.turn_rps,
                }
            }
        };
        let free = (h.mover).advance(build, &self.range, &others, want, dt);
        h.barred_s = if free { 0. } else { h.barred_s + dt };
        if h.barred_s > 1.2 {
            // Something is in the way: back round the other way.
            h.barred_s = 0.;
            h.sense = -h.sense;
            h.doing = Doing::Circle {
                out: self.dice.between(0.95, 1.2),
                brisk: 0.9,
            };
            h.left_s = self.dice.between(4., 9.);
        }
        h.roar_s = (h.roar_s - dt).max(0.);
        let gape = f64::from(u8::from(h.roar_s > 0.));
        h.mover.gape = toward(h.mover.gape, gape, 3. * dt);
        // It never takes its eyes off the prey.
        let gaze = wrapped((prey - h.mover.at).to_angle() - h.mover.heading).clamp(-0.95, 0.95);
        h.mover.gaze = toward(h.mover.gaze, gaze, 1.8 * dt);
        roars
    }

    /// The hunter that worries the prey most: a near one, and above all one that comes at it.
    fn worst(&self) -> usize {
        let worry = |h: &Hunter| {
            let far = h.mover.at.distance(self.prey.mover.at) / self.cast.round_m();
            let darts = if h.doing == Doing::Dart { 0.8 } else { 0. };
            darts - far
        };
        let held = |i: usize| if i == self.prey.minds { 0.12 } else { 0. };
        (0..self.hunters.len())
            .max_by(|&a, &b| {
                let of = |i: usize| worry(&self.hunters[i]) + held(i);
                of(a).total_cmp(&of(b))
            })
            .unwrap_or(0)
    }

    fn advance_prey(&mut self, dt: f64) {
        self.prey.look_s -= dt;
        if self.prey.look_s < 0. {
            self.prey.minds = self.worst();
            self.prey.look_s = self.dice.between(0.35, 1.3);
        }
        let others: Vec<_> = (self.hunters.iter())
            .flat_map(|h| h.mover.body(&self.cast.hunter))
            .map(|(p, r)| (p, r + APART_M))
            .collect();
        let build = &self.cast.prey;
        let minded = &self.hunters[self.prey.minds];
        let to = minded.mover.at - self.prey.mover.at;
        let darts = minded.doing == Doing::Dart;
        let p = &mut self.prey;
        let off = wrapped(to.to_angle() - p.mover.heading);
        // It lets the hunter get a little way round before it shuffles after it.
        if p.turning {
            if wrapped(off + p.amiss).abs() < 0.05 {
                p.turning = false;
                p.slack = self.dice.between(0.12, 0.5);
            }
        } else if off.abs() > p.slack || darts && off.abs() > 0.15 {
            p.turning = true;
            p.amiss = self.dice.between(-0.14, 0.14);
            p.haste = self.dice.between(0.5, 0.95);
        }
        let haste = if darts || off.abs() > 1.2 {
            1.25
        } else {
            p.haste
        };
        let faced = off.abs() < 0.35;
        p.left_s -= dt;
        match p.stand {
            Stand::Face if darts && faced && to.length() < 0.95 * self.cast.round_m() => {
                // Once a dart at most.
                if p.left_s < 0. {
                    p.left_s = 3.;
                    if self.dice.chance(0.6) {
                        p.stand = Stand::Rush;
                        p.left_s = self.dice.between(0.9, 1.7);
                    }
                }
            }
            Stand::Rush if p.left_s < 0. => {
                p.stand = Stand::Back;
                p.left_s = 7.;
            }
            Stand::Back if p.left_s < 0. || p.mover.at.distance(p.home) < 0.3 => {
                p.stand = Stand::Face;
                p.left_s = 1.5;
            }
            _ => {}
        }
        let pace = match p.stand {
            Stand::Face => 0.,
            Stand::Rush => 1.5 * build.walk_mps,
            Stand::Back => {
                let back = (p.home - p.mover.at).dot(way(p.mover.heading));
                back.clamp(-0.45, 0.45) * build.walk_mps
            }
        };
        let want = Want {
            heading: if p.turning {
                p.mover.heading + off + p.amiss
            } else {
                p.mover.heading
            },
            pace,
            turn: haste * build.turn_rps,
        };
        p.mover.advance(build, &self.range, &others, want, dt);
        p.mover.gaze = toward(p.mover.gaze, off.clamp(-0.5, 0.5), 1.1 * dt);
    }
}

#[cfg(test)]
mod tests {
    use super::super::STEP_S;
    use super::*;
    use crate::limbs::limbs;
    use crate::{BROWSER, HORNED, PLATED, animal_scale, grazers, theropods};

    fn cast(prey: usize, size: f32, hunter: usize, hunters: usize) -> Cast {
        let of = |model: crate::Model| limbs(model.iter().map(|(_, m)| *m));
        let legs = of(match prey {
            BROWSER => crate::browser(),
            HORNED => grazers::horned(),
            _ => grazers::plated(),
        });
        Cast {
            prey: Build::new(prey, legs, size * animal_scale(prey)).unwrap(),
            hunter: Build::new(hunter, of(theropods::model(hunter)), animal_scale(hunter)).unwrap(),
            hunters,
        }
    }

    fn casts() -> [Cast; 5] {
        [
            cast(HORNED, 1., theropods::TYRANNOSAUR, 2),
            cast(BROWSER, 0.55, theropods::TYRANNOSAUR, 1),
            cast(PLATED, 1., theropods::ALLOSAUR, 3),
            cast(BROWSER, 0.5, theropods::ABELISAUR, 3),
            cast(BROWSER, 0.35, theropods::COELOPHYSOID, 4),
        ]
    }

    fn open(trees: &[(DVec2, f64)]) -> Range {
        Range::new(DVec2::ZERO, 32., trees.to_vec(), |_| 10., |_| false)
    }

    /// What five minutes of a hunt come to.
    struct Seen {
        /// How far round the prey each hunter went, both ways added up (radians).
        rounds: Vec<f64>,
        /// The share of the time the prey faced within 60° of some hunter.
        faced: f64,
        /// How far the prey turned (radians).
        turned: f64,
    }

    fn watch(hunt: &mut Hunt) -> Seen {
        let steps = (300. / STEP_S) as usize;
        let mut seen = Seen {
            rounds: vec![0.; hunt.hunters.len()],
            faced: 0.,
            turned: 0.,
        };
        for _ in 0..steps {
            let before = hunt.clone();
            hunt.advance(STEP_S);
            let prey = hunt.prey().clone();
            seen.turned += wrapped(prey.heading - before.prey().heading).abs();
            let mut faced = false;
            for (i, (a, b)) in before.hunters().zip(hunt.hunters()).enumerate() {
                let angle = |h: &Mover| (h.at - prey.at).to_angle();
                seen.rounds[i] += wrapped(angle(b) - angle(a)).abs();
                faced |= wrapped(angle(b) - prey.heading).abs() < 1.05;
                assert!(a.at.distance(b.at) <= 1.8 * hunt.cast.hunter.walk_mps * STEP_S);
            }
            seen.faced += f64::from(u8::from(faced)) / steps as f64;
        }
        seen
    }

    #[test]
    fn hunters_go_round_and_the_prey_keeps_turning_to_face_them() {
        for (n, cast) in casts().into_iter().enumerate() {
            let mut hunt = Hunt::new(cast, open(&[]), DVec2::new(1., -2.), 40 + n as u32);
            let seen = watch(&mut hunt);
            for round in &seen.rounds {
                assert!(*round > 2. * TAU, "{n}: {:?}", seen.rounds);
            }
            assert!(seen.faced > 0.9, "{n}: faced {}", seen.faced);
            assert!(seen.turned > 2. * TAU, "{n}: turned {}", seen.turned);
        }
    }

    #[test]
    fn bodies_never_run_into_each_other_or_the_trees() {
        let trees = [
            (DVec2::new(9., 6.), 0.4),
            (DVec2::new(-11., 2.), 0.5),
            (DVec2::new(2., -12.), 0.5),
        ];
        for (n, cast) in casts().into_iter().enumerate() {
            let mut hunt = Hunt::new(cast, open(&trees), DVec2::ZERO, 90 + n as u32);
            for step in 0..6000 {
                hunt.advance(STEP_S);
                let prey = hunt.prey().body(&hunt.cast.prey);
                for h in hunt.hunters() {
                    let room = Mover::room(&hunt.cast.hunter, &hunt.range, &prey, h.at, h.heading);
                    assert!(room > -0.02, "{n} at {step}: {room}");
                }
            }
        }
    }

    #[test]
    fn no_two_hunts_are_alike_and_a_seed_repeats() {
        let run = |seed| {
            let [cast, ..] = casts();
            let mut hunt = Hunt::new(cast, open(&[]), DVec2::ZERO, seed);
            for _ in 0..2000 {
                hunt.advance(STEP_S);
            }
            (hunt.prey().heading, hunt.hunters().next().unwrap().at)
        };
        assert_eq!(run(7), run(7));
        assert!(run(7).1.distance(run(8).1) > 0.5);
    }

    #[test]
    fn a_hunt_needs_room_for_the_prey_to_turn_and_the_hunters_to_go_round() {
        let [cast, ..] = casts();
        assert_eq!(room_for(&cast, &open(&[]), DVec2::ZERO), 1.);
        assert_eq!(
            room_for(&cast, &open(&[(DVec2::new(2., 0.), 0.4)]), DVec2::ZERO),
            0.
        );
        let part = room_for(&cast, &open(&[]), DVec2::new(26., 0.));
        assert!(part < 0.85, "{part}");
        let trunk = way(1.) * cast.round_m();
        let most = room_for(&cast, &open(&[(trunk, 0.5)]), DVec2::ZERO);
        assert!((0.6..1.).contains(&most), "{most}");
    }
}
