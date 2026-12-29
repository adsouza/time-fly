//! How an animal's feet go: each is set down in one place and stays there while the body passes
//! over it, then is lifted and put down ahead, where the body is going. One that turns on the
//! spot steps round, and one that stops first brings its feet back under it.

use super::mover::Build;
use super::{toward, way, wrapped};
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
}

impl Step {
    pub const TWO_LEGS: Step = Step {
        duty: 0.64,
        sink: 0.03,
        lift: 0.11,
        heel: 0.5,
        span: 1.8,
    };
    pub const FOUR_LEGS: Step = Step {
        duty: 0.72,
        sink: 0.03,
        lift: 0.11,
        heel: 0.22,
        span: 1.8,
    };
    /// A long, swinging stride that rolls over the hoof.
    pub const HORSE: Step = Step {
        duty: 0.62,
        sink: 0.06,
        lift: 0.1,
        heel: 0.55,
        span: 1.68,
    };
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
}

/// How an animal is drawn at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figure {
    /// Where its middle stands, on the ground (region-local m).
    pub at: DVec3,
    pub turn: Quat,
    legs: [Option<(Limb, [Swing; 3])>; 4],
    /// How far its tail is swung (radians about +y).
    pub tail: f32,
    /// Where its head looks (radians about +y) and how wide its jaw gapes, 0 to 1.
    pub gaze: f32,
    pub gape: f32,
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
        let bow = smooth(f64::from(bow)) as f32;
        let about = |joint: Vec3, turn: Quat| Swing {
            turn,
            shift: joint - turn * joint,
        };
        let neck = about(self.root, Quat::from_rotation_z(-self.down[0] * bow));
        let head = about(self.poll, Quat::from_rotation_z(-self.down[1] * bow));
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
            tail: 0.,
            gaze: 0.,
            gape: 0.,
            bow: 0.,
            neck: None,
        }
    }

    /// How its neck and head are bent, `alert` (0 to 1) bringing them back up; `None` for a kind
    /// whose neck doesn't bend.
    pub fn nod(&self, alert: f32) -> Option<[Swing; 2]> {
        Some(self.neck?.bent(self.bow * (1. - alert)))
    }

    /// How the piece `bone` of `limb` is moved from its place at rest (model m).
    pub fn swing(&self, limb: &Limb, bone: Bone) -> Swing {
        let legs = self.legs.iter().flatten();
        legs.into_iter()
            .find(|(l, _)| l == limb)
            .map_or(Swing::REST, |(_, bones)| bones[bone as usize])
    }
}

fn smooth(t: f64) -> f64 {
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
/// a hind foot and then the fore foot on the same side.
fn turn_of(i: usize, count: usize) -> f64 {
    match (count, i) {
        (2, i) => 0.5 * i as f64,
        (_, 0) => 0.,
        (_, 1) => 0.5,
        (_, 2) => 0.75,
        _ => 0.25,
    }
}

impl Gait {
    pub(super) fn new(build: &Build, at: DVec2, heading: f64) -> Self {
        let feet = build.limbs.iter().enumerate().map(|(i, limb)| {
            // It stands with one foot a little before the other.
            let step = way(heading) * 0.07 * build.stride_m;
            Foot {
                at: rests(limb, build.scale, at, heading) + if i % 2 == 0 { step } else { -step },
                points: heading,
                lifted: None,
                part: 0.5,
            }
        });
        Self {
            feet: feet.collect(),
            steps: 0.,
            moving: 0.,
            tail: 0.,
            clock: 0.,
        }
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
        let astray = |foot: &Foot, limb: &Limb| {
            foot.at.distance(rests(limb, build.scale, at, heading)) > 0.2 * build.stride_m
                || wrapped(foot.points - heading).abs() > 0.5
        };
        let unsettled = (self.feet.iter().zip(&build.limbs))
            .any(|(foot, limb)| foot.lifted.is_some() || astray(foot, limb));
        if goes && !unsettled && self.moving <= 0. {
            // Setting off: the foot whose turn is next goes at once.
            let quarter = if self.feet.len() == 2 { 0.5 } else { 0.25 };
            self.steps = (self.steps / quarter).ceil() * quarter;
        }
        let mut rate = pace / build.stride_m;
        if goes || unsettled {
            rate = rate.max(0.55 * build.walk_mps / build.stride_m);
        }
        rate = rate.max(self.hurry(build, at, heading, moved));
        self.steps += rate * dt;
        let count = self.feet.len();
        for (i, (foot, limb)) in self.feet.iter_mut().zip(&build.limbs).enumerate() {
            let part = (self.steps + 1. - turn_of(i, count)).fract();
            let aloft = part < 1. - duty;
            if !aloft {
                foot.lifted = None;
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
            }
        }
        let moving = f64::from(goes);
        self.moving = toward(self.moving, moving, 1.8 * dt);
        self.clock += dt;
        let idle = 0.05 * (0.6 * self.clock).sin();
        let beat = 0.09 * self.moving * (TAU * self.steps).sin();
        self.tail = toward(self.tail, 0.7 * spin + idle + beat, 0.6 * dt);
    }

    /// How fast (steps/s) it must step for no foot on the ground to be left too far behind by a
    /// body that has just set off or sped up.
    fn hurry(&self, build: &Build, at: DVec2, heading: f64, moved: DVec2) -> f64 {
        let most = (0.5 * build.step.duty + 0.03) * build.stride_m;
        let on = moved.normalize_or_zero();
        let need = |(foot, limb): (&Foot, &Limb)| {
            let behind = (rests(limb, build.scale, at, heading) - foot.at).dot(on);
            let left = (most - behind).max(0.04 * build.stride_m);
            (1. - foot.part) * moved.length() / left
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
        let down = self.moving * tall * (f64::from(build.step.sink) + bob);
        let rock = self.moving * 0.02 * beat.sin();
        let turn = Quat::from_rotation_y(-heading as f32)
            * Quat::from_rotation_z(pitch as f32)
            * Quat::from_rotation_x((rock - roll) as f32);
        let stand = DVec3::new(at.x, middle - down, at.y);
        let back = turn.inverse();
        let duty = build.step.duty;
        let heel = build.step.heel;
        let mut legs = [None; 4];
        for ((leg, foot), limb) in legs.iter_mut().zip(&self.feet).zip(&build.limbs) {
            let (up, tip) = if foot.lifted.is_some() {
                let done = foot.part / (1. - duty);
                (
                    (PI * done).sin(),
                    heel * (1. - done).powi(2) - 0.12 * (PI * done).sin(),
                )
            } else {
                (0., heel * smooth((foot.part - 1. + HEEL) / HEEL))
            };
            let height = ground(foot.at) + build.step.lift * tall * up;
            let ball = DVec3::new(foot.at.x, height, foot.at.y) - stand;
            let footing = Footing {
                ball: back * ball.as_vec3() / build.scale,
                turn: wrapped(heading - foot.points) as f32,
                tip: (self.moving * tip) as f32,
            };
            *leg = Some((*limb, limb.bones(footing)));
        }
        Figure {
            at: stand,
            turn,
            legs,
            tail: self.tail as f32,
            gaze: 0.,
            gape: 0.,
            bow: 0.,
            neck: build.neck,
        }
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
