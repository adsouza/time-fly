//! How an animal's feet go: each is set down in one place and stays there while the body passes
//! over it, then is lifted and put down ahead, where the body is going. One that turns on the
//! spot steps round, and one that stops first brings its feet back under it.

use super::mover::Build;
use super::tread::Tread;
use super::{toward, way, wrapped};
use crate::bitten::SITES;
use crate::limbs::{Bone, Footing, Limb, Swing};
use bevy_math::{DVec2, DVec3, Quat, Vec3};
use std::f64::consts::{PI, TAU};

/// The height (m) of the ground at a place.
pub type Ground<'a> = dyn Fn(DVec2) -> f64 + 'a;

/// How a kind steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Step {
    /// The share of a step a foot is on the ground.
    pub duty: f64,
    /// How far the hips sink as it walks, over their height.
    pub sink: f32,
    /// How high a foot is lifted, over the hips' height.
    pub lift: f64,
    /// How far the heel is up as the foot leaves the ground (radians).
    pub heel: f64,
    /// How much of its legs' reach, both ways, a stride takes.
    pub span: f64,
    /// How far a foot tips over its toes, from heel to toe, as the body passes over it: to either
    /// side of how it stands at rest (radians).
    pub roll: f64,
    /// How far a foot folds back under the leg (radians) while it is carried forward.
    pub fold: f64,
    /// How long after a hind foot the fore foot on its side leaves the ground, over a step.
    pub lag: f64,
    /// How far out a fore foot swings on its way, over the hips' height.
    pub fling: f64,
    /// How far the body rolls from side to side (radians).
    pub rock: f64,
    /// How far a leg's top slides to let it reach, over the hips' height.
    pub give: f32,
    /// How far the body turns from side to side with its steps (radians), each shoulder going
    /// ahead with its foot.
    pub sway: f64,
    /// The longest stride it takes, over the hips' height.
    pub longest: f64,
    /// How it hops, for a kind whose legs all go together.
    pub hop: Option<Hop>,
    /// What it sets on the ground, which its steps sound like.
    pub tread: Tread,
}

/// How a kangaroo carries itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hop {
    /// How far (radians) its body leans on from how it stands, as it hops and as it grazes.
    pub lean: f64,
    pub stoop: f64,
    /// How far its hips rise as it hops and sink as it grazes, over their height.
    pub rise: f64,
    pub crouch: f64,
    /// How far (radians) its heels are up all the while it hops.
    pub tread: f64,
    /// How far (radians) its tail pumps up and down, and its body against it.
    pub pump: f64,
    pub nod: f64,
}

/// How a hunter gets its mouth down to what it feeds on: it leans on about its hips, its forelegs
/// folding if it has any, and turns its head down. Lengths are over the height of its hips.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stoop {
    /// How far (radians) it leans on and turns its head down, and how far its hips sink.
    pub lean: f64,
    pub dip: f64,
    pub crouch: f64,
    /// Where its head turns and where its front teeth meet on what they hold
    /// ([`crate::bitten::grip`]), ahead of its middle and up.
    pub pivot: DVec2,
    pub mouth: DVec2,
    /// How far (radians) its snout points down as it bites, and how far it lifts its head between
    /// bites.
    pub pitch: f64,
    pub lifts: f64,
}

impl Stoop {
    /// A cat's: down on its elbows, nearly.
    pub const CAT: Stoop = Stoop {
        lean: 0.4,
        dip: 0.75,
        crouch: 0.14,
        pivot: DVec2::new(1.01, 1.23),
        mouth: DVec2::new(1.48, 0.92),
        pitch: 0.75,
        lifts: 0.2,
    };
    pub const BEAR: Stoop = Stoop {
        lean: 0.36,
        dip: 0.7,
        crouch: 0.08,
        pivot: DVec2::new(1., 1.06),
        mouth: DVec2::new(1.71, 0.73),
        pitch: 0.75,
        lifts: 0.22,
    };
    /// A big hunting dinosaur's: it tips up over its hips, tail in the air.
    pub const TWO_LEGS: Stoop = Stoop {
        lean: 0.72,
        dip: 0.5,
        crouch: 0.12,
        pivot: DVec2::new(0.88, 1.17),
        mouth: DVec2::new(1.87, 1.23),
        pitch: 0.6,
        lifts: 0.52,
    };

    /// How far (radians) it turns its head down, besides its stoop, to bite when it is `bow` of the
    /// way down.
    pub fn nod(&self, bow: f64) -> f64 {
        self.pitch - smooth(bow) * (self.lean + self.dip)
    }

    /// How far ahead of its middle, and how high, its mouth is as it bites, `bow` of the way down,
    /// for one whose hips are `hip` behind its middle.
    pub fn reach(&self, bow: f64, hip: f64) -> DVec2 {
        let nod = self.nod(bow);
        let bow = smooth(bow);
        let hips = DVec2::new(hip, 1.);
        let turned = |v: DVec2, down: f64| DVec2::from_angle(-down).rotate(v);
        let lean = bow * self.lean;
        hips - DVec2::Y * bow * self.crouch
            + turned(self.pivot - hips, lean)
            + turned(self.mouth - self.pivot, lean + bow * self.dip + nod)
    }
}

impl Step {
    pub const TWO_LEGS: Step = Step {
        duty: 0.64,
        sink: 0.03,
        lift: 0.11,
        heel: 0.5,
        span: 1.8,
        roll: 0.,
        fold: -0.12,
        lag: 0.25,
        fling: 0.,
        rock: 0.02,
        give: 0.,
        sway: 0.,
        longest: 1.5,
        hop: None,
        tread: Tread::Claw,
    };
    /// A kangaroo's: both feet at once, off its toes, its back level and its tail pumping. With
    /// its head at the grass it shuffles on between its forepaws and its tail.
    pub const HOP: Step = Step {
        duty: 0.35,
        lift: 0.36,
        heel: 0.25,
        span: 2.2,
        roll: 0.3,
        fold: 0.1,
        rock: 0.,
        hop: Some(Hop {
            lean: 0.62,
            stoop: 1.02,
            rise: 0.25,
            crouch: 0.2,
            tread: 0.6,
            pump: 0.16,
            nod: 0.06,
        }),
        tread: Tread::Pad,
        ..Step::TWO_LEGS
    };
    pub const FOUR_LEGS: Step = Step {
        duty: 0.72,
        heel: 0.22,
        longest: 1.1,
        tread: Tread::Pillar,
        ..Step::TWO_LEGS
    };
    /// A long, swinging stride that rolls over the hoof.
    pub const HORSE: Step = Step {
        duty: 0.62,
        sink: 0.06,
        lift: 0.1,
        heel: 0.55,
        span: 1.68,
        tread: Tread::Hoof,
        ..Step::FOUR_LEGS
    };
    /// A cat's: long and low, its paws folding under as they come forward.
    pub const CAT: Step = Step {
        duty: 0.66,
        sink: 0.04,
        lift: 0.09,
        heel: 0.3,
        roll: 0.22,
        fold: 0.45,
        lag: 0.22,
        give: 0.06,
        tread: Tread::Pad,
        ..Step::FOUR_LEGS
    };
    /// A bear's: heavy and rolling, the legs of a side nearly together.
    pub const BEAR: Step = Step {
        duty: 0.67,
        sink: 0.03,
        lift: 0.1,
        heel: 0.5,
        fold: 0.3,
        lag: 0.15,
        rock: 0.045,
        give: 0.06,
        tread: Tread::Pad,
        ..Step::FOUR_LEGS
    };
    /// A deer's or an ox's: the hoof stays flat while the pastern rolls over it.
    pub const HOOVED: Step = Step {
        duty: 0.65,
        sink: 0.025,
        lift: 0.1,
        heel: 0.35,
        roll: 0.3,
        fold: 0.7,
        lag: 0.22,
        give: 0.045,
        tread: Tread::Hoof,
        ..Step::FOUR_LEGS
    };
    /// A giraffe's: both legs of a side swing nearly as one.
    pub const GIRAFFE: Step = Step {
        lag: 0.09,
        lift: 0.08,
        rock: 0.025,
        sink: 0.015,
        give: 0.03,
        ..Step::HOOVED
    };
    /// A camel's: it paces, the legs of a side together, on soft pads that spread flat on the
    /// sand, and rolls from side to side like a ship.
    pub const CAMEL: Step = Step {
        duty: 0.66,
        lag: 0.05,
        lift: 0.09,
        roll: 0.2,
        fold: 0.55,
        rock: 0.04,
        sink: 0.02,
        give: 0.05,
        tread: Tread::Pad,
        ..Step::HOOVED
    };
    /// An elephant's: long, stiff and level.
    pub const PILLARS: Step = Step {
        duty: 0.7,
        sink: 0.015,
        lift: 0.07,
        heel: 0.35,
        roll: 0.1,
        fold: 0.35,
        lag: 0.2,
        rock: 0.03,
        give: 0.06,
        ..Step::FOUR_LEGS
    };
    /// A gorilla's, on its soles and its knuckles. Its long arms swing round and reach ahead
    /// one at a time, each soon after the leg on the other side, and it rolls over them.
    pub const KNUCKLES: Step = Step {
        duty: 0.64,
        sink: 0.04,
        lift: 0.08,
        heel: 0.35,
        roll: 0.25,
        fold: 0.35,
        lag: 0.62,
        fling: 0.05,
        rock: 0.06,
        give: 0.03,
        tread: Tread::Pad,
        ..Step::FOUR_LEGS
    };
    /// An orangutan's, on its fists: slower, wider in the arm and more of a sway.
    pub const FISTS: Step = Step {
        duty: 0.7,
        lag: 0.65,
        fling: 0.1,
        rock: 0.09,
        ..Step::KNUCKLES
    };
    /// A big lizard's, its legs out to the sides: the body winds from side to side, a fore foot
    /// swings out and round with the hind foot across from it, and the head stays level and still.
    pub const LIZARD: Step = Step {
        duty: 0.68,
        sink: 0.02,
        lift: 0.2,
        heel: 0.45,
        span: 1.4,
        roll: 0.15,
        fold: 0.4,
        lag: 0.44,
        fling: 0.2,
        rock: 0.03,
        give: 0.1,
        sway: 0.13,
        longest: 2.6,
        tread: Tread::Pad,
        ..Step::FOUR_LEGS
    };
    /// A big running bird's: its long shank swings over flat toes.
    pub const BIRD: Step = Step {
        duty: 0.6,
        sink: 0.04,
        lift: 0.13,
        heel: 0.35,
        span: 1.7,
        roll: 0.38,
        fold: 0.6,
        ..Step::TWO_LEGS
    };
}

impl Step {
    /// How high `foot` is on its way, 0 to 1, and how far (radians) its heel is up and its toes
    /// are bent down.
    fn tilt(&self, foot: &Foot) -> (f64, f64, f64) {
        let aloft = 1. - self.duty;
        if foot.lifted.is_some() {
            let done = foot.part / aloft;
            let up = (PI * done).sin();
            let off = foot.tip * (1. - done).powi(2);
            let tip = off - self.roll * foot.comes * done * done + self.fold * up;
            // The toes hang after the foot, and are level again as it comes down.
            (up, tip, tip.max(0.) * (1. - done) * done * 4. * 0.8)
        } else {
            (0., foot.tip, 0.)
        }
    }
}

/// The share of a step the heel comes up over before the foot leaves the ground.
const HEEL: f64 = 0.24;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Foot {
    at: DVec2,
    /// The way it points (radians).
    points: f64,
    /// Where it was lifted from, and pointed, while it is off the ground.
    lifted: Option<(DVec2, f64)>,
    /// Which part of the step it is in, from 0, where it leaves the ground, to 1.
    part: f64,
    /// How far (radians) its heel is up on the ground, or was as it left it.
    tip: f64,
    /// How far ahead of where it rests it comes down, over how far it does at a steady walk.
    comes: f64,
    /// It has come down since [`Gait::take_landed`] last asked.
    landed: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Gait {
    feet: Vec<Foot>,
    /// Steps taken, by all its legs.
    steps: f64,
    /// How much it is on the move, 0 to 1.
    moving: f64,
    /// How far its tail is swung aside (radians), and its clock (s).
    tail: f64,
    clock: f64,
    /// How high (m) it hops now, and how much of that its head at the grass leaves, 0 to 1.
    leap: f64,
    bow: f64,
    /// How far (radians) its head is turned down besides, and how hard it pulls at what its jaws
    /// hold, 0 to 1.
    nod: f64,
    pull: f64,
}

/// How an animal is drawn at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figure {
    /// Where its middle stands, on the ground (region-local m).
    pub at: DVec3,
    pub turn: Quat,
    legs: [Option<(Limb, [Swing; 4])>; 4],
    /// How much it is on the move, 0 to 1.
    pub going: f32,
    /// How far its tail is swung (radians about +y) and raised.
    pub tail: f32,
    pub tail_up: f32,
    /// How far its arms are raised (radians), and its head held up against a body that leans on.
    pub arms: f32,
    pub level: f32,
    /// Where its head looks (radians about +y) and how wide its jaw gapes, 0 to 1.
    pub gaze: f32,
    pub gape: f32,
    /// How much of a piece of meat its jaws hold, 0 to 1.
    pub holds: f32,
    /// How many bites are gone from each site of a carcass ([`crate::bitten`]).
    pub eaten: [u8; SITES],
    /// How far (radians) it turns its head down to what it feeds on.
    pub dip: f32,
    /// How far its mouth is down at the grass, 0 to 1, for a kind with a [`Neck`].
    pub bow: f32,
    pub neck: Option<Neck>,
}

/// The two joints a grazer lowers its head by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Neck {
    /// Where the neck leaves the shoulders, and the head the neck (model m).
    pub root: Vec3,
    pub poll: Vec3,
    /// How far (radians) the neck turns down about its root with the mouth on the ground, and the
    /// head about the poll from where the neck then holds it.
    pub down: [f32; 2],
}

impl Neck {
    /// How the neck and the head move from their places at rest, `bow` of the way down.
    pub fn bent(&self, bow: f32) -> [Swing; 2] {
        self.held(bow, 0.)
    }

    /// The same, the head held `up` (radians) by them both.
    fn held(&self, bow: f32, up: f32) -> [Swing; 2] {
        let bow = smooth(f64::from(bow)) as f32;
        let about = |joint: Vec3, turn: Quat| Swing {
            turn,
            shift: joint - turn * joint,
        };
        let neck = about(
            self.root,
            Quat::from_rotation_z(0.4 * up - self.down[0] * bow),
        );
        let head = about(
            self.poll,
            Quat::from_rotation_z(0.6 * up - self.down[1] * bow),
        );
        let together = Swing {
            turn: neck.turn * head.turn,
            shift: neck.apply(head.shift),
        };
        [neck, together]
    }
}

impl Figure {
    /// An animal at `at` on which nothing moves.
    pub fn lying(at: DVec3, turn: Quat) -> Self {
        Self {
            at,
            turn,
            legs: [None; 4],
            going: 0.,
            tail: 0.,
            tail_up: 0.,
            arms: 0.,
            level: 0.,
            gaze: 0.,
            gape: 0.,
            holds: 0.,
            eaten: [0; SITES],
            dip: 0.,
            bow: 0.,
            neck: None,
        }
    }

    /// How its neck and head are bent, `alert` (0 to 1) bringing them back up; `None` for a kind
    /// whose neck doesn't bend.
    pub fn nod(&self, alert: f32) -> Option<[Swing; 2]> {
        Some(self.neck?.held(self.bow * (1. - alert), self.level))
    }

    /// How the piece `bone` of `limb` is moved from its place at rest (model m).
    pub fn swing(&self, limb: &Limb, bone: Bone) -> Swing {
        let legs = self.legs.iter().flatten();
        legs.into_iter()
            .find(|(l, _)| l == limb)
            .map_or(Swing::REST, |(_, bones)| bones[bone as usize])
    }
}

pub(super) fn smooth(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Where the foot of `limb` rests under a body at `at` that faces `heading`.
fn rests(limb: &Limb, scale: f32, at: DVec2, heading: f64) -> DVec2 {
    let ball = (limb.ball * scale).as_dvec3();
    let ahead = way(heading);
    at + ahead * ball.x + ahead.perp() * ball.z
}

/// When in the step of all its legs the `i`th of `count` leaves the ground: one after the other,
/// a hind foot and then, `lag` of a step later, the fore foot on the same side.
fn turn_of(i: usize, lag: f64) -> f64 {
    // Hind before fore, and of each the same side first ([`crate::limbs::limbs`]).
    let side = 0.5 * (i % 2) as f64;
    if i < 2 { side } else { (side + lag).fract() }
}

/// The pull of the earth (m/s²).
const G: f64 = 9.81;
/// How fast (m/s) a hop grows higher or lower from one to the next.
const LEAP_MPS: f64 = 0.5;

/// How the body of one that hops is carried from how it stands.
#[derive(Clone, Copy, Debug, Default)]
struct Carriage {
    /// How far its hips are up, over their height, and (m) by its leap.
    up: f64,
    leap: f64,
    /// How far (radians) it leans on, and its heels are up.
    lean: f64,
    tread: f64,
    /// How much of its lift a foot gets.
    lift: f64,
    /// How far (radians) its tail, its arms and its head are raised.
    tail_up: f64,
    arms: f64,
    level: f64,
    /// How far (radians) its head is turned down.
    dip: f64,
}

impl Gait {
    pub(super) fn new(build: &Build, at: DVec2, heading: f64) -> Self {
        let feet = build.limbs.iter().enumerate().map(|(i, limb)| {
            // It stands with one foot a little before the other.
            let apart = if build.hops() { 0. } else { 0.07 };
            let step = way(heading) * apart * build.stride_m;
            Foot {
                at: rests(limb, build.scale, at, heading) + if i % 2 == 0 { step } else { -step },
                points: heading,
                lifted: None,
                part: 0.5,
                tip: 0.,
                comes: 0.,
                landed: false,
            }
        });
        Self {
            feet: feet.collect(),
            steps: 0.,
            moving: 0.,
            tail: 0.,
            clock: 0.,
            leap: 0.,
            bow: 0.,
            nod: 0.,
            pull: 0.,
        }
    }

    /// Its head is `bow` of the way down to the grass, 0 to 1.
    pub(super) fn stoop(&mut self, bow: f64) {
        self.bow = smooth(bow);
    }

    /// It turns its head down by `nod` (radians) besides, and pulls this hard at what its jaws
    /// hold, 0 to 1.
    pub(super) fn bite(&mut self, nod: f64, pull: f64) {
        (self.nod, self.pull) = (nod, pull);
    }

    /// Which part of its step the `i`th leg is in.
    fn part(&self, build: &Build, i: usize) -> f64 {
        let turn = if build.hops() {
            0.
        } else {
            turn_of(i, build.step.lag)
        };
        (self.steps + 1. - turn).fract()
    }

    /// The body has come to `at`, facing `heading`, at `moved` (m/s) and turning at `spin`
    /// (radians/s).
    pub(super) fn advance(
        &mut self,
        build: &Build,
        at: DVec2,
        heading: f64,
        moved: DVec2,
        spin: f64,
        dt: f64,
    ) {
        let duty = build.step.duty;
        let round = 0.5 * (build.sweep().min(3. * build.girth) + build.girth);
        let pace = moved.length() + spin.abs() * round;
        let goes = pace > 0.04 * build.walk_mps;
        let hops = build.hops();
        let near = if hops { 0.07 } else { 0.2 };
        let astray = |foot: &Foot, limb: &Limb| {
            foot.at.distance(rests(limb, build.scale, at, heading)) > near * build.stride_m
                || wrapped(foot.points - heading).abs() > 0.5
        };
        let unsettled = (self.feet.iter().zip(&build.limbs))
            .any(|(foot, limb)| foot.lifted.is_some() || astray(foot, limb));
        if goes && !unsettled && self.moving <= 0. {
            // Setting off: the foot whose turn is next goes at once.
            if hops {
                // It crouches first.
                self.steps = self.steps.floor() + 1. - 0.6 * duty;
            } else {
                let quarter = if self.feet.len() == 2 { 0.5 } else { 0.25 };
                self.steps = (self.steps / quarter).ceil() * quarter;
            }
        }
        let mut rate = pace / build.stride_m;
        if goes || unsettled {
            // Hops come at much the same beat, however short.
            let least = if hops { 0.95 - 0.4 * self.bow } else { 0.55 };
            rate = rate.max(least * build.walk_mps / build.stride_m);
        }
        rate = rate.max(self.hurry(build, at, heading, moved, spin));
        self.steps += rate * dt;
        let parts: [f64; 4] = std::array::from_fn(|i| self.part(build, i));
        for (i, (foot, limb)) in self.feet.iter_mut().zip(&build.limbs).enumerate() {
            let part = parts[i];
            let aloft = part < 1. - duty;
            if !aloft {
                foot.landed |= foot.lifted.take().is_some();
            } else if foot.lifted.is_none()
                && (foot.part >= 1. - duty || part < foot.part)
                && (goes || astray(foot, limb))
            {
                foot.lifted = Some((foot.at, foot.points));
            }
            foot.part = part;
            if let Some((from, pointed)) = foot.lifted {
                let done = part / (1. - duty);
                // It comes down where the body will be over it halfway through its time on the
                // ground.
                let ahead_s = ((1. - duty - part) + 0.5 * duty) / rate;
                let then = heading + spin * ahead_s;
                let aim = rests(limb, build.scale, at + moved * ahead_s, then);
                foot.at = from.lerp(aim, smooth(done));
                foot.points = pointed + wrapped(then - pointed) * smooth(done);
                foot.comes = (moved.length() / (rate * build.stride_m)).min(1.);
            } else {
                // It tips over its toes by as far as the body has passed over it.
                let over = rests(limb, build.scale, at, heading) - foot.at;
                let passed = over.dot(way(foot.points)) / (0.5 * duty * build.stride_m);
                let passed = passed.clamp(-1., 1.);
                let late = smooth((part - 1. + HEEL) / HEEL);
                foot.tip = build.step.heel * late * passed.max(0.) + build.step.roll * passed;
            }
        }
        let aloft = self.feet.iter().any(|f| f.lifted.is_some());
        if hops {
            self.moving = toward(self.moving, f64::from(goes || aloft), 3.5 * dt);
            // As high as its time in the air makes it.
            let leap = if rate > 0. {
                G * ((1. - duty) / rate).powi(2) / 8. * (1. - self.bow)
            } else {
                0.
            };
            self.leap = toward(self.leap, leap, LEAP_MPS * dt);
        } else {
            self.moving = toward(self.moving, f64::from(goes), 1.8 * dt);
        }
        self.clock += dt;
        let idle = 0.05 * (0.6 * self.clock).sin();
        let (follow, wag) = if hops { (0.2, 0.) } else { (0.7, 0.09) };
        let beat = wag * self.moving * (TAU * self.steps).sin();
        self.tail = toward(self.tail, follow * spin + idle + beat, 0.6 * dt);
    }

    /// How fast (steps/s) it must step for no foot on the ground to be left too far behind by a
    /// body that has just set off or sped up, or that turns about.
    fn hurry(&self, build: &Build, at: DVec2, heading: f64, moved: DVec2, spin: f64) -> f64 {
        let most = (0.5 * build.step.duty + 0.03) * build.stride_m;
        let need = |(foot, limb): (&Foot, &Limb)| {
            let rest = rests(limb, build.scale, at, heading);
            // The way the leg's top goes: with the body, and round its middle.
            let goes = moved + spin * (rest - at).perp();
            let behind = (rest - foot.at).dot(goes.normalize_or_zero());
            let left = (most - behind).max(0.04 * build.stride_m);
            (1. - foot.part) * goes.length() / left
        };
        let planted = self.feet.iter().zip(&build.limbs);
        planted
            .filter(|(foot, _)| foot.lifted.is_none())
            .map(need)
            .fold(0., f64::max)
            .min(2. * build.walk_mps / build.stride_m)
    }

    pub(super) fn figure(&self, build: &Build, at: DVec2, heading: f64, ground: &Ground) -> Figure {
        let size = f64::from(build.scale);
        let biped = build.limbs.len() == 2;
        let tall = size * f64::from(build.limbs.iter().map(|l| l.hip.y).fold(0., f32::max));
        let (ahead, side) = (way(heading), way(heading).perp());
        // The ground under its fore and hind feet, or a stride's length of it for two legs.
        let ends = |f: fn(f32, f32) -> f32| {
            f64::from(build.limbs.iter().map(|l| l.ball.x).fold(0., f)) * size
        };
        let (hind, fore) = if biped {
            (-0.3 * build.stride_m, 0.3 * build.stride_m)
        } else {
            (ends(f32::min), ends(f32::max))
        };
        let (back, front) = (ground(at + ahead * hind), ground(at + ahead * fore));
        let half = build.girth;
        let (left, right) = (ground(at - side * half), ground(at + side * half));
        let slope = (front - back) / (fore - hind);
        let lean = (right - left) / (2. * half);
        // Two legs carry the back nearly level whatever the ground does.
        let (pitch, roll) = if biped {
            (0.3 * slope.atan(), 0.)
        } else {
            (slope.atan(), 0.7 * lean.atan())
        };
        let middle = back - slope * hind;
        let beat = TAU * self.steps;
        let bob = if biped {
            0.014 * (2. * beat).cos()
        } else {
            0.006 * (2. * beat).cos()
        };
        let step = build.step;
        let carried = self.carriage(build);
        let down = match step.hop {
            None => self.moving * tall * (f64::from(step.sink) + bob) - carried.up * tall,
            Some(_) => -carried.up * tall - carried.leap,
        };
        let rock = self.moving * step.rock * beat.sin();
        let sway = self.sway(&step);
        let turn = Quat::from_rotation_y((sway - heading) as f32)
            * Quat::from_rotation_z(pitch as f32)
            * Quat::from_rotation_x((rock - roll) as f32);
        let mut stand = DVec3::new(at.x, middle - down, at.y);
        // The body leans on about its hips.
        let lean = Quat::from_rotation_z(-carried.lean as f32);
        let hips = build.limbs[0].hip * Vec3::new(1., 1., 0.) * build.scale;
        stand += (turn * (hips - lean * hips)).as_dvec3();
        let turn = turn * lean;
        let back = turn.inverse();
        let mut legs = [None; 4];
        for ((leg, foot), limb) in legs.iter_mut().zip(&self.feet).zip(&build.limbs) {
            let (up, tip, curl) = step.tilt(foot);
            // A fore foot may swing out round on its way.
            let out = f64::from(limb.ball.z).signum() * step.fling * tall * up;
            let out = if limb.hip.x > 0. {
                side * out
            } else {
                DVec2::ZERO
            };
            let on = foot.at + out;
            let lift = step.lift * carried.lift;
            let height = ground(foot.at) + lift * tall * up;
            let ball = DVec3::new(on.x, height, on.y) - stand;
            let footing = Footing {
                ball: back * ball.as_vec3() / build.scale,
                turn: wrapped(heading - foot.points - sway) as f32,
                // A foot lies on the ground however far the body leans.
                tip: (self.moving * tip + carried.tread - carried.lean) as f32,
                curl: (self.moving * curl - carried.lean) as f32,
                give: step.give * limb.hip.y,
            };
            *leg = Some((*limb, limb.bones(footing)));
        }
        Figure {
            at: stand,
            turn,
            legs,
            // The tail winds the other way, and the head holds still.
            tail: (self.tail - 1.8 * sway) as f32,
            tail_up: carried.tail_up as f32,
            arms: carried.arms as f32,
            level: carried.level as f32,
            gaze: -sway as f32,
            gape: 0.,
            holds: 0.,
            eaten: [0; SITES],
            dip: carried.dip as f32,
            bow: 0.,
            going: self.moving as f32,
            neck: build.neck,
        }
    }

    /// How far (radians about +y) its body is turned from the way it goes: the most as a fore foot
    /// comes down, that shoulder ahead.
    fn sway(&self, step: &Step) -> f64 {
        let down = step.lag + 1. - step.duty;
        -self.moving * step.sway * (TAU * (self.steps - down)).cos()
    }

    /// How it carries its body over its legs.
    fn carriage(&self, build: &Build) -> Carriage {
        let upright = Carriage {
            lift: 1.,
            ..Carriage::default()
        };
        let Some(hop) = build.step.hop else {
            return build.stoop.map_or(upright, |stoop| {
                let lean = self.bow * stoop.lean - 0.09 * self.pull;
                Carriage {
                    up: -self.bow * stoop.crouch,
                    lean,
                    dip: self.bow * stoop.dip + self.nod - 0.1 * self.pull,
                    // A cat's tail lies as it did; a dinosaur's goes up with its back.
                    tail_up: if build.limbs.len() == 2 { -0.35 } else { -0.9 } * lean,
                    ..upright
                }
            });
        };
        let (part, aloft) = (self.part(build, 0), 1. - build.step.duty);
        // Off the ground it rises and falls as a ball thrown up, and lands and springs off again
        // as fast as it fell. The tail comes up as the legs swing forward under it, and goes down
        // as they thrust back.
        let (rise, swing) = if part < aloft {
            let u = part / aloft;
            (4. * u * (1. - u), -(PI * u).cos())
        } else {
            let u = (part - aloft) / build.step.duty;
            let deep = build.step.duty / aloft;
            (-4. * u * (1. - u) * deep, (PI * u).cos())
        };
        let hopping = smooth(self.moving) * (1. - self.bow);
        let lean = hopping * (hop.lean - hop.nod * swing);
        let stooped = self.bow * hop.stoop;
        Carriage {
            up: hopping * hop.rise - self.bow * hop.crouch,
            leap: self.moving * self.leap * rise,
            lean: lean + stooped,
            tread: hopping * hop.tread,
            lift: 1. - 0.6 * self.bow,
            // As it stoops the tail stays where it lay.
            tail_up: hopping * hop.pump * swing - 0.93 * stooped,
            arms: 0.55 * self.bow + 0.25 * hopping,
            level: 0.85 * lean,
            dip: 0.,
        }
    }

    /// The feet that have come down since it was last asked: where each did, and how far it was
    /// carried, over how far it is at a steady walk.
    pub(super) fn take_landed(&mut self) -> Vec<(DVec2, f64)> {
        let landed = self.feet.iter_mut().filter(|f| f.landed);
        landed
            .map(|f| {
                f.landed = false;
                (f.at, f.comes)
            })
            .collect()
    }

    /// Where it is in its stride: 1 as all its legs have stepped, and how much it is on the move.
    pub(super) fn beat(&self) -> (f64, f64) {
        (self.steps.fract(), self.moving)
    }

    /// Where each foot is on the ground, and `None` for one in the air.
    #[cfg(test)]
    pub(super) fn planted(&self) -> Vec<Option<DVec2>> {
        let foot = |f: &Foot| f.lifted.is_none().then_some(f.at);
        self.feet.iter().map(foot).collect()
    }
}

impl Figure {
    /// Where the ball of `limb`'s foot is (region-local m) for an animal of `scale`.
    pub fn sole(&self, limb: &Limb, scale: f32) -> DVec3 {
        let ball: Vec3 = self.swing(limb, Bone::Foot).apply(limb.ball);
        self.at + (self.turn * (ball * scale)).as_dvec3()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_fore_foot_follows_the_hind_foot_of_its_side() {
        for lag in [0.09, 0.25, 0.62] {
            // The legs come hind before fore, and of each the same side first.
            for side in 0..2 {
                let after = turn_of(side + 2, lag) - turn_of(side, lag);
                assert!((after.rem_euclid(1.) - lag).abs() < 1e-9);
            }
            assert_eq!((turn_of(1, lag) - turn_of(0, lag)).abs(), 0.5);
        }
    }
}
