//! An animal's body on the move: how its kind is built ([`Build`]), and where it is, which way it
//! faces and how fast it goes and turns ([`Mover`]).

use super::gait::{Figure, Gait, Ground, Neck, Step, Stoop};
use super::tread::{Footfall, loads};
use super::{Range, paces, toward, way, wrapped};
use crate::limbs::Limb;
use crate::{
    BROWSER, HORNED, PLATED, clearance_ends, desert, early, footprint, horses, kangaroo,
    ornithischians, spinosaur, theropods, weight, zebras,
};
use bevy_math::DVec2;

/// How a kind is built for walking, at its size (m, s).
#[derive(Clone, Debug, PartialEq)]
pub struct Build {
    pub kind: usize,
    /// Its size over the model's.
    pub scale: f32,
    pub(super) limbs: Vec<Limb>,
    /// How far its tail's tip lies behind its middle, below 0, and its nose ahead.
    pub tail: f64,
    pub nose: f64,
    /// Half its breadth at the hips and shoulders.
    pub girth: f64,
    /// What it weighs.
    pub weight_kg: f32,
    /// How fast it walks (m/s) and the most it turns (radians/s).
    pub walk_mps: f64,
    pub turn_rps: f64,
    /// How far one step of all its legs takes it.
    pub stride_m: f64,
    pub(super) step: Step,
    /// The joints it lowers its head by, if it grazes.
    pub(super) neck: Option<Neck>,
    /// How it stoops to feed, if it eats meat.
    pub(super) stoop: Option<Stoop>,
}

/// How fast (m/s) `kind` walks and how fast it turns (radians/s) at its model's own size, and
/// `None` for one that stays where it is.
fn pace(kind: usize) -> Option<(f64, f64)> {
    Some(match kind {
        BROWSER => (0.75, 0.22),
        HORNED => (1.15, 0.6),
        PLATED => (0.85, 0.5),
        theropods::TYRANNOSAUR => (1.2, 0.62),
        theropods::ALLOSAUR => (1.35, 0.75),
        theropods::ABELISAUR => (1.35, 0.75),
        theropods::COELOPHYSOID => (1.6, 0.95),
        theropods::TORVOSAUR => (1.15, 0.68),
        spinosaur::SPINOSAUR => (0.8, 0.34),
        early::LYSTRO => (0.45, 0.6),
        early::PROTERO => (0.5, 0.55),
        early::PROCOLOPHONID => (0.16, 1.1),
        early::SAIL => (0.22, 0.8),
        horses::HORSE | zebras::ZEBRA => (1.2, 0.8),
        k if ornithischians::ALL.contains(&k) => return ornithischians::pace(k),
        _ => {
            let (walk, turn, _) = paces::pace(kind)?;
            (walk, turn)
        }
    })
}

impl Build {
    /// How `kind` with these `limbs` walks at `scale`; `None` for one that doesn't.
    pub fn new(kind: usize, limbs: Vec<Limb>, scale: f32) -> Option<Self> {
        let (walk, turn) = pace(kind).filter(|_| !limbs.is_empty())?;
        let size = f64::from(scale);
        // A bigger animal goes faster, but takes longer over each step and turn.
        let slower = size.sqrt();
        let biped = limbs.len() == 2;
        let step = match kind {
            horses::HORSE | zebras::ZEBRA => Step::HORSE,
            _ if kind >= crate::cenozoic::BASE => paces::pace(kind)?.2,
            ornithischians::ANKYLOSAUR | ornithischians::NODOSAUR => Step::PILLARS,
            _ if biped => Step::TWO_LEGS,
            _ => Step::FOUR_LEGS,
        };
        let tall = f64::from(limbs.iter().map(|l| l.hip.y).fold(0., f32::max));
        // A foot that tips over its toes carries the ankle on as well.
        let reach = limbs
            .iter()
            .map(|l| {
                let foot = l.ankle.y - l.ball.y;
                f64::from(
                    l.reach(step.sink * l.hip.y, step.give * l.hip.y)
                        + foot * step.roll.sin() as f32,
                )
            })
            .fold(f64::MAX, f64::min);
        let stride = match step.hop {
            // It springs farther than its legs reach.
            Some(_) => step.span * tall,
            None => (step.span * reach / step.duty).min(step.longest * tall),
        };
        let (tail, nose) = clearance_ends(kind);
        Some(Self {
            kind,
            scale,
            tail: tail / f64::from(crate::animal_scale(kind)) * size,
            nose: nose / f64::from(crate::animal_scale(kind)) * size,
            girth: match kind {
                BROWSER => 0.95,
                HORNED | PLATED => 0.9,
                horses::HORSE | zebras::ZEBRA => 0.32,
                _ => 0.8 * f64::from(footprint(kind).2),
            } * size,
            weight_kg: weight::kg(kind, scale)?,
            walk_mps: walk * slower,
            turn_rps: turn / slower,
            stride_m: stride * size,
            step,
            neck: match kind {
                horses::HORSE | zebras::ZEBRA => Some(horses::NECK),
                k if desert::is_camel(k) => Some(desert::NECK),
                _ => step.hop.map(|_| kangaroo::NECK),
            },
            stoop: stoop(kind, step),
            limbs,
        })
    }

    /// How far (m) ahead of its middle, and how high, its mouth is as it bites, `bow` of the way
    /// down to feed.
    pub(super) fn mouth(&self, bow: f64) -> Option<DVec2> {
        let stoop = self.stoop?;
        let tall = f64::from(self.limbs.iter().map(|l| l.hip.y).fold(0., f32::max));
        let hip = f64::from(self.limbs[0].hip.x) / tall;
        Some(stoop.reach(bow, hip) * tall * f64::from(self.scale))
    }

    /// How many legs it walks on.
    pub(super) fn legs(&self) -> usize {
        self.limbs.len()
    }

    /// Whether it hops.
    pub(super) fn hops(&self) -> bool {
        self.step.hop.is_some()
    }

    /// The circles (m along its body from its middle, radius) that stand for it.
    pub(super) fn circles(&self) -> [(f64, f64); 6] {
        let g = self.girth;
        [
            (0.85 * self.tail, 0.2 * g),
            (0.5 * self.tail, 0.5 * g),
            (0.2 * self.tail, g),
            (0.15 * self.nose, g),
            (0.55 * self.nose, 0.8 * g),
            (0.9 * self.nose, 0.5 * g),
        ]
    }

    /// How far its farthest end is from its middle.
    pub fn sweep(&self) -> f64 {
        self.nose.max(-self.tail)
    }
}

/// How `kind`, which goes in steps like `step`, stoops to feed; `None` if it eats no meat.
fn stoop(kind: usize, step: Step) -> Option<Stoop> {
    let reaching = |stoop: Stoop, x, y| Stoop {
        mouth: DVec2::new(x, y),
        ..stoop
    };
    const POLAR: usize = crate::modern::BASE + crate::modern::Animal::Polar as usize;
    match (kind, step) {
        // Their skulls are longer or shorter than the others'.
        (theropods::TYRANNOSAUR, _) => Some(reaching(Stoop::TWO_LEGS, 1.95, 1.18)),
        (theropods::ABELISAUR, _) => Some(reaching(Stoop::TWO_LEGS, 1.73, 1.22)),
        (theropods::TORVOSAUR, _) => Some(Stoop {
            pivot: DVec2::new(1.02, 1.2),
            ..reaching(Stoop::TWO_LEGS, 2.35, 1.23)
        }),
        (spinosaur::SPINOSAUR, _) => Some(Stoop {
            lean: 0.38,
            dip: 0.36,
            crouch: 0.1,
            pivot: DVec2::new(2.2, 1.53),
            mouth: DVec2::new(3.25, 1.25),
            pitch: 0.6,
            lifts: 0.3,
        }),
        (_, Step::CAT) => Some(Stoop::CAT),
        _ if crate::on_foot::resting(kind) == POLAR => Some(reaching(Stoop::BEAR, 1.88, 0.75)),
        (_, Step::BEAR) if paces::eats_kills(kind) => Some(Stoop::BEAR),
        _ => theropods::ALL.contains(&kind).then_some(Stoop::TWO_LEGS),
    }
}

/// What an animal is about to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Want {
    /// The way to face (radians).
    pub heading: f64,
    /// How fast to go (m/s); below 0 backs up.
    pub pace: f64,
    /// The most to turn (radians/s).
    pub turn: f64,
}

/// An animal at one moment.
#[derive(Clone, Debug)]
pub struct Mover {
    pub at: DVec2,
    /// The way it faces: [`way`] of it.
    pub heading: f64,
    pub speed: f64,
    /// How fast it turns (radians/s).
    pub spin: f64,
    /// Where its head looks, from straight ahead (radians), and how wide its jaw gapes, 0 to 1.
    pub(super) gaze: f64,
    pub(super) gape: f64,
    /// How much of a piece of meat its jaws hold, 0 to 1.
    pub(super) holds: f64,
    /// How far its mouth is down at the grass, 0 to 1.
    bow: f64,
    /// How far (radians) it turns its head down besides.
    nod: f64,
    gait: Gait,
}

/// How it gets up to speed and into a turn: in about this long (s).
const EASE_S: f64 = 0.7;

impl Mover {
    pub fn new(build: &Build, at: DVec2, heading: f64) -> Self {
        Self {
            at,
            heading,
            speed: 0.,
            spin: 0.,
            gaze: 0.,
            gape: 0.,
            holds: 0.,
            bow: 0.,
            nod: 0.,
            gait: Gait::new(build, at, heading),
        }
    }

    /// The circles that others keep clear of.
    pub(super) fn body(&self, build: &Build) -> [(DVec2, f64); 6] {
        let ahead = way(self.heading);
        build.circles().map(|(x, r)| (self.at + ahead * x, r))
    }

    /// The least room (m) round its body standing `at`, facing `heading`.
    pub(super) fn room(
        build: &Build,
        range: &Range,
        others: &[(DVec2, f64)],
        at: DVec2,
        heading: f64,
    ) -> f64 {
        let ahead = way(heading);
        build
            .circles()
            .iter()
            .map(|(x, r)| range.gap(at + ahead * *x, others) - r)
            .fold(f64::MAX, f64::min)
    }

    /// How far (m) all its body together runs into things, standing `at`, facing `heading`: 0
    /// where it has room. Caught in two places at once, it comes out of the one as it turns
    /// against the other.
    fn tight(
        build: &Build,
        range: &Range,
        others: &[(DVec2, f64)],
        at: DVec2,
        heading: f64,
    ) -> f64 {
        let ahead = way(heading);
        (build.circles().iter())
            .map(|(x, r)| (r - range.gap(at + ahead * *x, others)).max(0.))
            .sum()
    }

    /// The heading nearest `wanted` that has room ahead of it.
    pub(super) fn steer(
        &self,
        build: &Build,
        range: &Range,
        others: &[(DVec2, f64)],
        wanted: f64,
    ) -> f64 {
        const FAN: i32 = 7;
        const APART: f64 = 0.2;
        let nose = self.at + way(self.heading) * 0.15 * build.nose;
        let cost = |k: i32| {
            let heading = wanted + APART * f64::from(k);
            let shut: f64 = (1..=4)
                .map(|i| {
                    let far = f64::from(i) * 0.4 * build.nose.max(1.);
                    let room = range.gap(nose + way(heading) * far, others) - build.girth;
                    if room < 0. { 2.4 / f64::from(i) } else { 0. }
                })
                .sum();
            let off = wrapped(heading - self.heading).abs();
            shut + APART * f64::from(k.abs()) + 0.12 * off
        };
        let best = (-FAN..=FAN)
            .min_by(|a, b| cost(*a).total_cmp(&cost(*b)))
            .unwrap_or(0);
        wanted + APART * f64::from(best)
    }

    /// Goes on for `dt` seconds as it `want`s to, on `ground`. False if something bars its way.
    pub(super) fn advance(
        &mut self,
        build: &Build,
        range: &Range,
        others: &[(DVec2, f64)],
        want: Want,
        dt: f64,
    ) -> bool {
        let off = wrapped(want.heading - self.heading);
        // It slows into the heading it wants, and steps round before it goes far the wrong way.
        let spin = (1.6 * off).clamp(-want.turn, want.turn);
        self.spin = toward(self.spin, spin, build.turn_rps / EASE_S * 1.6 * dt);
        let pace = if build.hops() {
            // It never goes backward, and shuffles on slowly with its head at the grass.
            want.pace.max(0.) * (1. - 0.55 * self.bow)
        } else {
            want.pace
        };
        let pace = pace * off.cos().max(0.).powi(2);
        self.speed = toward(self.speed, pace, build.walk_mps / EASE_S * dt);
        let tight = |at, heading| Self::tight(build, range, others, at, heading);
        let now = tight(self.at, self.heading);
        let turned = self.heading + self.spin * dt;
        let gone = |heading: f64| self.at + way(heading) * self.speed * dt;
        // It may always leave a place too tight for it, never go farther in.
        let fits = |at, heading| tight(at, heading) <= now;
        let (at, heading, free) = if fits(gone(turned), turned) {
            (gone(turned), turned, true)
        } else if fits(self.at, turned) {
            (self.at, turned, false)
        } else if fits(gone(self.heading), self.heading) {
            (gone(self.heading), self.heading, false)
        } else {
            (self.at, self.heading, false)
        };
        if at == self.at {
            self.speed *= 1. - 0.5 * f64::from(!free);
        }
        if heading == self.heading {
            self.spin = 0.;
        }
        let moved = (at - self.at) / dt;
        let spin = wrapped(heading - self.heading) / dt;
        (self.at, self.heading) = (at, wrapped(heading));
        self.gait
            .advance(build, self.at, self.heading, moved, spin, dt);
        free
    }

    /// How far its mouth is down at the grass, 0 to 1.
    pub(super) fn bow(&self) -> f64 {
        self.bow
    }

    pub(super) fn bow_to(&mut self, bow: f64) {
        self.bow = bow;
        self.gait.stoop(bow);
    }

    /// It turns its head toward `nod` (radians) farther down than its stoop does, by `most` at
    /// most, and pulls this hard at what its jaws hold, 0 to 1.
    pub(super) fn bite(&mut self, nod: f64, most: f64, pull: f64) {
        self.nod = toward(self.nod, nod, most);
        self.gait.bite(self.nod, pull);
    }

    /// Where it is in its stride, 0 to 1, and how much it is on the move.
    pub(super) fn beat(&self) -> (f64, f64) {
        self.gait.beat()
    }

    /// The steps it has taken since it was last asked, if it is heavy enough for them to be heard.
    pub(super) fn take_footfalls(&mut self, build: &Build) -> Vec<Footfall> {
        loads(build, self.gait.take_landed())
    }

    #[cfg(test)]
    pub(super) fn gait_planted(&self) -> Vec<Option<DVec2>> {
        self.gait.planted()
    }

    /// How it stands on `ground`, to be drawn.
    pub fn figure(&self, build: &Build, ground: &Ground) -> Figure {
        let mut figure = self.gait.figure(build, self.at, self.heading, ground);
        figure.gaze -= self.gaze as f32;
        figure.gape = self.gape as f32;
        figure.holds = self.holds as f32;
        figure
    }
}
