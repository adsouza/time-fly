//! A springboard's divers. Each goes round and round: up the ladder, out along the board, a hop
//! onto its tip, the dive, back under and over the water to the edge, out, and round to the ladder.
//!
//! `x` is the way the board points, from under its tip, and `y` is up from the water.
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy_math::prelude::*;

use super::moves::{Hold, SIDES, both, crawl, ease};
use crate::people::swimwear::{HIPS_M, SOLE_M};

/// A springboard over the water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Springboard {
    /// How high the board is over the water, and the deck (m).
    pub high: f32,
    pub deck: f32,
}

/// How far behind the tip are the edge of the pool, the board's other end, and the foot of the
/// ladder up to it (m).
pub const EDGE_M: f32 = 1.5;
pub const BACK_M: f32 = 4.8;
pub const LADDER_M: f32 = 5.4;
/// How far the ladder's rails stand over the board, and from one to the other (m).
pub const RAIL_M: f32 = 0.8;
pub const RAILS_M: f32 = 0.6;
/// From one rung to the next (m).
pub const RUNG_M: f32 = 0.3;
/// How far to the side the divers come out of the water and go back (m).
pub const ASIDE_M: f32 = 1.3;

/// Where they turn to the ladder, and how far behind that they get (m).
const TURN_X: f32 = -LADDER_M - 0.25;
const TURN_BULGE: f32 = 0.4;
/// Where they hang on the edge, and how far ahead of them it is (m).
const WALL_M: f32 = 0.32;
const HANG_X: f32 = -EDGE_M + WALL_M;
/// How far from the edge they stand once they are out (m).
const OUT_M: f32 = 0.8;
/// Where they wait on the board, and where the hop starts and ends (m).
const WAIT_X: f32 = -BACK_M + 0.35;
const HOP_X: [f32; 2] = [-1.25, -0.14];
/// Where they come up, going forward (m).
const UP_X: f32 = 4.6;

const G: f32 = 9.81;
/// How fast they leave the board, up and forward, walk, climb and swim (m/s).
const LEAP_MPS: f32 = 3.2;
const OVER_MPS: f32 = 1.7;
const WALK_MPS: f32 = 1.15;
const CLIMB_MPS: f32 = 0.6;
const SWIM_MPS: f32 = 1.0;
/// How far they go in a step (m).
const STEP_M: f32 = 0.55;
/// How far under the water they go (m).
const DOWN_M: f32 = 0.75;
/// How long they wait on the edge and on the board, hop, bend for the leap, are under the water,
/// slow down at the wall, and take to climb out (s).
const DRIP_S: f32 = 0.7;
const WAIT_S: f32 = 1.2;
const HOP_S: f32 = 0.55;
const BEND_S: f32 = 0.55;
const UNDER_S: f32 = 1.9;
const SLOW_S: f32 = 0.9;
const OUT_S: f32 = 2.3;
/// How long before their hips the first of them is in the water (s).
const FIRST_S: f32 = 0.13;

/// How they go in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Form {
    /// Their arms over their head.
    Plain,
    /// Their arms out wide until just before the water.
    Swallow,
    /// Hugging their knees.
    Bomb,
}

impl Form {
    fn of(own: f32) -> Form {
        match own {
            ..0.38 => Form::Plain,
            ..0.74 => Form::Swallow,
            _ => Form::Bomb,
        }
    }
}

/// Where someone is: how far they have gone from under the tip, what their feet would stand on, and
/// how far they have turned to the left.
#[derive(Clone, Copy, Debug)]
struct Spot {
    at: Vec3,
    yaw: f32,
}

/// What they are at, and for how long they have been (s).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Drip,
    Walk,
    Climb,
    Wait,
    Board,
    Hop,
    Bend,
    Fly,
    Under,
    Swim,
    Slow,
    Out,
}

const PARTS: [Part; 12] = [
    Part::Drip,
    Part::Walk,
    Part::Climb,
    Part::Wait,
    Part::Board,
    Part::Hop,
    Part::Bend,
    Part::Fly,
    Part::Under,
    Part::Swim,
    Part::Slow,
    Part::Out,
];

/// A cubic from `a` to `b` in `long`, whose speed is `u` at the start and `v` at the end.
fn curve([a, b]: [f32; 2], [u, v]: [f32; 2], long: f32, t: f32) -> f32 {
    let s = (t / long).clamp(0.0, 1.0);
    let (s2, s3) = (s * s, s * s * s);
    (2.0 * s3 - 3.0 * s2 + 1.0) * a
        + (s3 - 2.0 * s2 + s) * long * u
        + (3.0 * s2 - 2.0 * s3) * b
        + (s3 - s2) * long * v
}

/// The way round a corner by half an ellipse that is `ASIDE_M` across: from heading `x` at `z = 0`
/// to heading back, `share` of the way on. The first is from the middle of its flat side.
fn half_turn(bulge: f32, share: f32) -> (Vec2, f32) {
    let (s, c) = (PI * share).sin_cos();
    let r = ASIDE_M / 2.0;
    let yaw = (r * s).atan2(bulge * c);
    (Vec2::new(bulge * s, r - r * c), -yaw)
}

/// About how long that way is.
fn half_turn_m(bulge: f32) -> f32 {
    let r = ASIDE_M / 2.0;
    PI * ((bulge * bulge + r * r) / 2.0).sqrt()
}

impl Springboard {
    /// How long each part takes.
    fn lasts(self, part: Part) -> f32 {
        match part {
            Part::Drip => DRIP_S,
            Part::Walk => self.walk_m() / WALK_MPS,
            Part::Climb => (self.high - self.deck) / CLIMB_MPS + 0.8,
            Part::Wait => WAIT_S,
            Part::Board => (HOP_X[0] - WAIT_X) / WALK_MPS,
            Part::Hop => HOP_S,
            Part::Bend => BEND_S,
            Part::Fly => self.fly_s(),
            Part::Under => UNDER_S,
            Part::Swim => self.swim_m() / SWIM_MPS,
            Part::Slow => SLOW_S,
            Part::Out => OUT_S,
        }
    }

    /// How long someone takes to go once round (s).
    pub fn round_s(self) -> f32 {
        PARTS.iter().map(|part| self.lasts(*part)).sum()
    }

    /// When of a round their hands, or their feet, break the water (s).
    pub fn splash_s(self) -> f32 {
        let before = PARTS.iter().take_while(|part| **part != Part::Under);
        before.map(|part| self.lasts(*part)).sum::<f32>() - FIRST_S
    }

    /// Where they break it, from under the tip (m).
    pub fn splash_x(self) -> f32 {
        HOP_X[1] + OVER_MPS * self.fly_s() + 0.35
    }

    /// From the leap until their hips are in the water.
    fn fly_s(self) -> f32 {
        let fall = self.high + HIPS_M;
        (LEAP_MPS + (LEAP_MPS * LEAP_MPS + 2.0 * G * fall).sqrt()) / G
    }

    fn walk_m(self) -> f32 {
        -EDGE_M - OUT_M - TURN_X + half_turn_m(TURN_BULGE)
    }

    /// From where they come up to where they slow down.
    fn swim_m(self) -> f32 {
        half_turn_m(ASIDE_M / 2.0) + UP_X - HANG_X - 0.5 * SWIM_MPS * SLOW_S
    }

    /// The part of their round that they are at `t`, and since when.
    fn part(self, t: f32) -> (Part, f32) {
        let mut left = t.rem_euclid(self.round_s());
        for part in PARTS {
            let long = self.lasts(part);
            if left < long {
                return (part, left);
            }
            left -= long;
        }
        (Part::Drip, 0.0)
    }

    /// Where they are on the way round the deck, `gone` m from where they came out.
    fn on_deck(self, gone: f32) -> Spot {
        let straight = -EDGE_M - OUT_M - TURN_X;
        let bend = half_turn_m(TURN_BULGE);
        let (at, yaw) = if gone < straight {
            (Vec2::new(-EDGE_M - OUT_M - gone, ASIDE_M), PI)
        } else {
            let (at, yaw) = half_turn(TURN_BULGE, ((gone - straight) / bend).min(1.0));
            (Vec2::new(TURN_X - at.x, ASIDE_M - at.y), PI + yaw)
        };
        Spot {
            at: Vec3::new(at.x, self.deck, at.y),
            yaw: yaw - TAU,
        }
    }

    /// Where they are on the way back to the edge, `gone` m from where they came up.
    fn on_water(self, gone: f32) -> Spot {
        let bend = half_turn_m(ASIDE_M / 2.0);
        let (at, yaw) = if gone < bend {
            let (at, yaw) = half_turn(ASIDE_M / 2.0, gone / bend);
            (Vec2::new(UP_X + at.x, at.y), yaw)
        } else {
            (Vec2::new(UP_X - (gone - bend), ASIDE_M), -PI)
        };
        Spot {
            at: Vec3::new(at.x, 0.0, at.y),
            yaw,
        }
    }

    /// Where the ladder is at the height `y` over the water.
    fn ladder_x(self, y: f32) -> f32 {
        let share = (y - self.deck) / (self.high - self.deck + RAIL_M);
        -LADDER_M + (LADDER_M - BACK_M) * share
    }

    /// Where they stand at `t` (s), and which way they face, turned to the left.
    pub(super) fn path(self, t: f32) -> (Vec3, f32) {
        let spot = self.spot(t);
        (spot.at, spot.yaw)
    }

    fn spot(self, t: f32) -> Spot {
        let (part, s) = self.part(t);
        let ahead = |x: f32, y: f32| Spot {
            at: Vec3::new(x, y, 0.0),
            yaw: 0.0,
        };
        match part {
            Part::Drip => self.on_deck(0.0),
            Part::Walk => self.on_deck(self.walked(part, s)),
            Part::Climb => {
                let share = s / self.lasts(part);
                let y = self.deck + (self.high - self.deck) * ease(0.0, 0.9, share);
                // Close to the ladder, then over its top.
                let climbing = TURN_X.lerp(self.ladder_x(y) - 0.2, ease(0.0, 0.15, share));
                let x = climbing.lerp(WAIT_X, ease(0.72, 1.0, share));
                ahead(x, y)
            }
            Part::Wait => ahead(WAIT_X, self.high),
            Part::Board => ahead(WAIT_X + self.walked(part, s), self.high),
            Part::Hop => {
                let u = s / HOP_S;
                let [a, b] = HOP_X;
                let x = curve([a, b], [WALK_MPS, 0.0], HOP_S, s);
                ahead(x, self.high + 1.1 * u * (1.0 - u))
            }
            Part::Bend => {
                // They lean into the leap.
                let x = curve([HOP_X[1]; 2], [0.0, OVER_MPS], BEND_S, s);
                ahead(x, self.high)
            }
            Part::Fly => ahead(
                HOP_X[1] + OVER_MPS * s,
                self.high + LEAP_MPS * s - 0.5 * G * s * s,
            ),
            Part::Under => {
                let fell = LEAP_MPS - G * self.fly_s();
                let stop = 3.0 * DOWN_M / -fell;
                let y = if s < stop {
                    curve([-HIPS_M, -HIPS_M - DOWN_M], [fell, 0.0], stop, s)
                } else {
                    -(HIPS_M + DOWN_M) * (1.0 - ease(stop, UNDER_S, s))
                };
                let from = HOP_X[1] + OVER_MPS * self.fly_s();
                let x = curve([from, UP_X], [OVER_MPS, SWIM_MPS], UNDER_S, s);
                ahead(x, y)
            }
            Part::Swim => self.on_water(SWIM_MPS * s),
            Part::Slow => {
                let gone = self.swim_m() + SWIM_MPS * (s - 0.5 * s * s / SLOW_S);
                self.on_water(gone)
            }
            Part::Out => Spot {
                at: Vec3::new(HANG_X, 0.0, ASIDE_M),
                yaw: -PI,
            },
        }
    }

    /// How far (m) someone has walked who sets off and stops gently.
    fn walked(self, part: Part, s: f32) -> f32 {
        let long = self.lasts(part);
        let far = long * WALK_MPS;
        if part == Part::Board {
            // They run on into the hop.
            return curve([0.0, far], [0.0, WALK_MPS], long, s);
        }
        let share = s / long;
        far * share.lerp(ease(0.0, 1.0, share), 0.4)
    }

    /// How someone holds themselves at `t` (s) who goes in as `own` says, and is `size` of the
    /// usual.
    pub(super) fn hold(self, own: f32, size: f32, t: f32) -> Hold {
        let form = Form::of(own);
        let (part, s) = self.part(t);
        let share = s / self.lasts(part);
        let stroke = crawl(t);
        match part {
            Part::Drip => stand(0.0),
            Part::Walk => {
                let gone = self.walked(part, s);
                let here = self.on_deck(gone);
                let back = Quat::from_rotation_y(-here.yaw);
                // A foot stays where it is set down, also round the corner.
                walk(gone, self.walk_m(), size, |ahead, aside| {
                    let there = self.on_deck(gone + ahead);
                    let out = Quat::from_rotation_y(there.yaw) * Vec3::Z * aside;
                    back * (there.at + out - here.at)
                })
            }
            Part::Climb => self.climb(share, size, self.spot(t).at),
            Part::Wait => stand((PI * share).sin().powi(2)),
            Part::Board => {
                let far = HOP_X[0] - WAIT_X;
                let gone = self.walked(part, s);
                let end = ease(far - 0.4, far, gone);
                let on = |ahead, aside| Vec3::new(ahead, 0.0, aside);
                walk(gone, far + 0.3, size, on).mix(hop(0.0), end)
            }
            Part::Hop => hop(share),
            Part::Bend => bend(share, (HOP_X[1] - self.spot(t).at.x) / size),
            Part::Fly => Hold {
                drops: self.splash(form, size, s - self.lasts(part), self.spot(t).at),
                ..fly(form, share)
            },
            Part::Under => {
                let under = fly(form, 1.0).mix(glide(), ease(0.0, 0.28, share));
                let begun = ease(0.4, 1.0, share);
                let mut hold = under.mix(stroke, begun);
                // The arm that is to be behind gets there under them, not through the shoulder.
                for hand in &mut hold.hands {
                    hand.y -= 1.4 * begun * (1.0 - begun);
                }
                hold.drops = self.splash(form, size, s, self.spot(t).at);
                hold
            }
            Part::Swim => stroke,
            Part::Slow => stroke.mix(self.hang(size), ease(0.1, 1.0, share)),
            Part::Out => self.get_out(share, size),
        }
    }

    /// The water they throw up as they go in, about someone who is at `at` `s` seconds after their
    /// hips are in it.
    fn splash(self, form: Form, size: f32, s: f32, at: Vec3) -> (Vec3, f32) {
        let (up, large) = match form {
            Form::Bomb => (3.6, 5.0),
            _ => (2.9, 3.6),
        };
        let s = s + FIRST_S;
        let y = up * s - 0.5 * G * s * s;
        let from = Vec3::new(self.splash_x(), y.max(-0.4), 0.0);
        let wet = ease(-0.02, 0.1, s) * ease(-0.35, 0.05, y);
        (
            (from - at) / size,
            large * wet * (0.45 + 0.55 * ease(0.0, 0.5, s)),
        )
    }

    /// Up the ladder, a rung at a time, their hands on its rails.
    fn climb(self, share: f32, size: f32, at: Vec3) -> Hold {
        let rise = self.high - self.deck;
        let up = at.y - self.deck;
        let own = |p: Vec3| (p - at) / size;
        let top = ease(0.8, 1.0, share);
        let foot = |k: usize| {
            // Each foot takes every other rung.
            let c = up / (2.0 * RUNG_M) + 0.5 * k as f32;
            let rung = 2.0 * RUNG_M * (c.floor() + ease(0.35, 0.95, c.fract()) - 0.5 * k as f32);
            let y = self.deck + rung.clamp(0.0, rise);
            let lift = SOLE_M * size;
            let on = own(Vec3::new(
                self.ladder_x(y) - 0.03,
                y + lift,
                SIDES[k] * 0.11,
            ));
            let begun = Vec3::new(0.0, SOLE_M, 0.1 * SIDES[k]);
            let on = begun.lerp(on, ease(0.0, 0.12, share));
            on.lerp(begun, top)
        };
        let hand = |k: usize| {
            let y = (at.y + 1.15 * size).min(self.high + RAIL_M);
            own(Vec3::new(self.ladder_x(y), y, 0.5 * RAILS_M * SIDES[k]))
        };
        let rest = stand(0.0);
        let grip = ease(0.0, 0.12, share) * (1.0 - ease(0.72, 0.95, share));
        let hands = [0, 1].map(|k| rest.hands[k].lerp(hand(k), grip));
        Hold {
            hips: rest.hips + Vec3::new(-0.05, -0.06, 0.0) * grip,
            turn: Quat::from_rotation_z(-0.12 * grip),
            hands,
            ankles: [foot(0), foot(1)],
            ..rest
        }
    }

    /// At the edge, their hands on it.
    fn hang(self, size: f32) -> Hold {
        let hips = Vec3::new(-0.06, -0.62, 0.0);
        let hand = Vec3::new(WALL_M + 0.1, self.deck + 0.11, 0.26) / size;
        Hold {
            hips,
            turn: Quat::from_rotation_z(-0.12),
            neck: Quat::from_rotation_z(0.15),
            hands: both(hand),
            elbows: both(Vec3::new(-0.5, -0.8, 0.7)),
            ankles: both(hips + Vec3::new(-0.12, -0.76, 0.1)),
            feet: [Quat::from_rotation_z(-0.9); 2],
            ..Hold::default()
        }
    }

    /// Pushing up out of the water, a foot onto the deck, and up.
    fn get_out(self, share: f32, size: f32) -> Hold {
        let own = |x: f32, y: f32, z: f32| Vec3::new(x, self.deck + y, z) / size;
        let hand = own(WALL_M + 0.12, 0.11, 0.28);
        let hips = own(WALL_M - 0.2, 0.12, 0.0);
        let pushed = Hold {
            hips,
            turn: Quat::from_rotation_z(-0.4),
            hands: both(hand),
            elbows: both(Vec3::new(-0.8, 0.0, 0.7)),
            ankles: both(hips + Vec3::new(-0.14, -0.78, 0.1)),
            feet: [Quat::from_rotation_z(-0.9); 2],
            ..Hold::default()
        };
        let hips = own(WALL_M - 0.12, 0.34, 0.0);
        let mut kneeling = Hold {
            hips,
            turn: Quat::from_rotation_z(-0.85),
            neck: Quat::from_rotation_z(0.4),
            hands: both(own(WALL_M + 0.36, 0.11, 0.27)),
            ankles: both(hips + Vec3::new(-0.24, -0.7, 0.1)),
            ..pushed
        };
        // One foot over the kerb.
        kneeling.ankles[1] = own(WALL_M + 0.02, 0.08 + 1.6 * SOLE_M, 0.16);
        kneeling.feet[1] = Quat::from_rotation_z(-0.3);
        let hips = own(WALL_M + 0.24, 0.62, 0.0);
        let mut rising = Hold {
            hips,
            turn: Quat::from_rotation_z(-0.7),
            hands: both(hips + Vec3::new(0.36, -0.02, 0.24)),
            elbows: both(Vec3::new(-0.6, -0.8, 0.7)),
            ..kneeling
        };
        rising.ankles[1] = own(WALL_M + OUT_M, SOLE_M * size, 0.1 * size);
        rising.feet[1] = Quat::IDENTITY;
        rising.ankles[0] = own(WALL_M - 0.02, 0.2, -0.13);
        rising.feet[0] = Quat::from_rotation_z(-0.8);
        let up = stand(0.0).moved(own(WALL_M + OUT_M, 0.0, 0.0));
        (self.hang(size))
            .mix(pushed, ease(0.0, 0.3, share))
            .mix(kneeling, ease(0.25, 0.55, share))
            .mix(rising, ease(0.5, 0.8, share))
            .mix(up, ease(0.72, 1.0, share))
    }
}

/// On their feet, their hands at their sides or, as far as `ready` says, held out ahead.
fn stand(ready: f32) -> Hold {
    let hips = Vec3::new(0.0, HIPS_M - 0.005, 0.0);
    let hang = hips + Vec3::new(0.07, -0.05, 0.29);
    let out = hips + Vec3::new(0.52, 0.44, 0.16);
    Hold {
        hips,
        hands: both(hang.lerp(out, ready)),
        elbows: both(Vec3::new(-0.6, -0.6, 0.8)),
        ankles: both(Vec3::new(0.0, SOLE_M, 0.1)),
        ..Hold::default()
    }
}

/// `gone` m into a walk of `far` m. `on` says where a foot is that is set down this far ahead and
/// aside (m).
fn walk(gone: f32, far: f32, size: f32, on: impl Fn(f32, f32) -> Vec3) -> Hold {
    let rest = stand(0.0);
    // The first and the last step are short.
    let stride = ease(0.0, STEP_M, gone) * ease(0.0, STEP_M, far - gone);
    let leg = |k: usize| {
        let c = gone / (2.0 * STEP_M) + 0.5 * k as f32 + 0.25;
        let u = c.fract();
        // Half of the time it is on the ground, and falls behind.
        let (at, lift) = if u < 0.5 {
            (0.5 - 2.0 * u, 0.0)
        } else {
            let v = 2.0 * u - 1.0;
            (ease(0.0, 1.0, v) - 0.5, (PI * v).sin())
        };
        let down = on(stride * STEP_M * at, 0.09 * size * SIDES[k]) / size;
        let ankle = down + Vec3::Y * (SOLE_M + stride * 0.09 * lift);
        (ankle, at * stride, lift * stride)
    };
    let legs = [leg(0), leg(1)];
    let hand = |k: usize| rest.hands[k] + Vec3::new(-0.34 * legs[k].1, 0.04 * legs[k].1.abs(), 0.0);
    Hold {
        hips: rest.hips - Vec3::Y * 0.035 * stride,
        turn: Quat::from_rotation_z(-0.05 * stride),
        hands: [hand(0), hand(1)],
        ankles: [legs[0].0, legs[1].0],
        feet: legs.map(|(_, _, lift)| Quat::from_rotation_z(-0.45 * lift)),
        ..rest
    }
}

/// The hop onto the tip of the board, a knee up.
fn hop(share: f32) -> Hold {
    let rest = stand(0.0);
    let up = (PI * share).sin().powi(2);
    let mut hold = Hold {
        turn: Quat::from_rotation_z(-0.06),
        hands: both(rest.hips + Vec3::new(0.2 * up + 0.05, 0.55 * up - 0.02, 0.32)),
        elbows: both(Vec3::new(-0.4, -0.7, 1.0)),
        ..rest
    };
    hold.ankles[1] += Vec3::new(0.12, 0.42, 0.0) * up;
    hold.feet = [Quat::from_rotation_z(-0.7 * up); 2];
    hold
}

/// How they are as they leave the board, on their toes.
const LEAVE: f32 = 0.07;

/// Bending their knees on the tip, `tip` ahead of them, and up again into the leap.
fn bend(share: f32, tip: f32) -> Hold {
    let from = hop(1.0);
    let low = 0.24;
    let t = share * BEND_S;
    let down = 0.5 * BEND_S;
    // They leave as fast as they fly.
    let y = if t < down {
        curve([0.0, -low], [-2.0, 0.0], down, t)
    } else {
        curve([-low, LEAVE], [0.0, LEAP_MPS], down, t - down)
    };
    let sunk = ease(0.0, 0.5, share) * (1.0 - ease(0.5, 1.0, share));
    let back = Vec3::new(-0.3, 0.0, 0.3);
    let up = ease(0.4, 1.0, share);
    let toes = ease(0.75, 1.0, share);
    let hips = from.hips + Vec3::new(-0.1 * sunk, y, 0.0);
    let hand = back.lerp(Vec3::new(0.36, 0.95, 0.2), up);
    let hand = Vec3::new(0.05, -0.02, 0.32).lerp(hand, ease(0.0, 0.45, share));
    Hold {
        hips,
        turn: Quat::from_rotation_z(-0.06 - 0.38 * sunk - 0.12 * up),
        hands: both(hips + hand),
        ankles: both(Vec3::new(tip - 0.05 * toes, SOLE_M + LEAVE * toes, 0.1)),
        feet: [Quat::from_rotation_z(-0.9 * toes); 2],
        ..from
    }
}

/// Straight, turned by `turn` about the hips, the arms along the way of the head or, as far as
/// `wide` says, out to the sides.
fn straight(hips: Vec3, turn: f32, wide: f32) -> Hold {
    let turn = Quat::from_rotation_z(turn);
    let at = |p: Vec3| hips + turn * p;
    let ahead = Vec3::new(0.05, 0.99, 0.08);
    let out = Vec3::new(0.12, 0.6, 0.7);
    Hold {
        hips,
        turn,
        neck: Quat::from_rotation_z(0.15 * wide),
        hands: both(ahead.lerp(out, wide)).map(at),
        elbows: both(Vec3::new(0.2, 0.0, 1.0)).map(|way| turn * way),
        ankles: both(Vec3::new(-0.03, -0.8, 0.07)).map(at),
        knees: [turn * Vec3::X; 2],
        feet: [turn * Quat::from_rotation_z(-1.2); 2],
        ..Hold::default()
    }
}

/// `share` of the way from the board to the water.
fn fly(form: Form, share: f32) -> Hold {
    let hips = Vec3::new(
        0.0,
        HIPS_M - 0.005 + LEAVE * (1.0 - ease(0.0, 0.6, share)),
        0.0,
    );
    let away = |hold: Hold| bend(1.0, 0.0).mix(hold, ease(0.0, 0.28, share));
    if form == Form::Bomb {
        let tuck = ease(0.1, 0.45, share);
        let lean = -0.18 - 0.3 * tuck;
        let turn = Quat::from_rotation_z(lean);
        let at = |p: Vec3| hips + turn * p;
        let shin = Vec3::new(0.02, -0.8, 0.09).lerp(Vec3::new(0.2, -0.26, 0.1), tuck);
        let hug = Vec3::new(0.2, 0.75, 0.3).lerp(Vec3::new(0.4, 0.0, 0.17), tuck);
        return away(Hold {
            hips,
            turn,
            neck: Quat::from_rotation_z(-0.2 * tuck),
            hands: both(hug).map(at),
            elbows: both(Vec3::new(-0.3, -0.4, 1.0)),
            ankles: both(shin).map(at),
            knees: [Vec3::new(1.0, 0.6, 0.0); 2],
            feet: [Quat::from_rotation_z(-0.7); 2],
            ..Hold::default()
        });
    }
    // Up, over and down, ever faster.
    let over = share.lerp(ease(0.0, 1.0, share), 0.5);
    let turn = -0.18 - (STEEP - 0.18) * over;
    let wide = if form == Form::Swallow {
        ease(0.05, 0.35, share) * (1.0 - ease(0.62, 0.92, share))
    } else {
        0.0
    };
    away(straight(hips, turn, wide))
}

/// How far over they are as they go in: head down, a little short of upright.
const STEEP: f32 = FRAC_PI_2 + 1.05;

/// Flat under the water, their arms ahead.
fn glide() -> Hold {
    straight(Vec3::new(0.0, HIPS_M - 0.005, 0.0), -FRAC_PI_2 + 0.1, 0.0)
}

impl Hold {
    /// The same, `share` of the way to being `other`.
    fn mix(self, other: Hold, share: f32) -> Hold {
        let pair = |a: [Vec3; 2], b: [Vec3; 2]| [0, 1].map(|k| a[k].lerp(b[k], share));
        // By how much each throws up water, not where.
        let (at, size) = if share < 0.5 { self.drops } else { other.drops };
        Hold {
            hips: self.hips.lerp(other.hips, share),
            turn: self.turn.slerp(other.turn, share),
            neck: self.neck.slerp(other.neck, share),
            hands: pair(self.hands, other.hands),
            elbows: pair(self.elbows, other.elbows),
            ankles: pair(self.ankles, other.ankles),
            knees: pair(self.knees, other.knees),
            feet: [0, 1].map(|k| self.feet[k].slerp(other.feet[k], share)),
            drops: (at, size * (2.0 * share - 1.0).abs()),
        }
    }

    /// The same, `by` further.
    fn moved(self, by: Vec3) -> Hold {
        Hold {
            hips: self.hips + by,
            hands: self.hands.map(|p| p + by),
            ankles: self.ankles.map(|p| p + by),
            ..self
        }
    }
}
