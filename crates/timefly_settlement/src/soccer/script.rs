//! What one person does throughout a penalty-kick round: the holds they pass through ([`Hold`])
//! and where they walk, run or step ([`Span`]). Positions are in the player's own frame: ahead
//! along `x`, right along `z`, of the usual size, for a right-footed player; a left-footed player
//! mirrors across `z`.

use std::f32::consts::PI;

use bevy_math::{Isometry3d, Quat, Vec2, Vec3};
use timefly_people::motion::{
    Build, Foot, Posed, Stance, Steps, TALL_M, eased_all, smooth, turned,
};

/// How far (m) hands swing at a walk or run, and how much lower the hips drop.
const SWING_M: f32 = 0.13;
const STROLL_M: f32 = 0.035;

/// How someone holds themselves at a moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hold {
    pub at: f32,
    /// Right hand (or left when mirrored) and the other, in the player's frame without `lift`.
    pub main: Vec3,
    pub other: Vec3,
    /// Trunk twist to the right, forward lean, and side tilt to the right (radians).
    pub turn: f32,
    pub lean: f32,
    pub tilt: f32,
    /// How far (m) the knees drop the hips, how far ahead of the spot the hips sit, and how high
    /// (m) the player jumps off the ground.
    pub drop: f32,
    pub ahead: f32,
    pub lift: f32,
    /// How far apart the knees point, and how far the heels lift (radians).
    pub knees: f32,
    pub heels: f32,
}

const NUMBERS: usize = 14;

/// A single step: foot index (0 left, 1 right when right-footed), `[start, end]`, target in the
/// player's frame, foot turn, and optional Bézier control point.
type OwnFall = (usize, [f32; 2], Vec3, f32, Option<Vec3>);

impl Hold {
    pub fn later(self, at: f32) -> Hold {
        Hold { at, ..self }
    }

    fn numbers(&self) -> [f32; NUMBERS] {
        [
            self.main.x,
            self.main.y,
            self.main.z,
            self.other.x,
            self.other.y,
            self.other.z,
            self.turn,
            self.lean,
            self.tilt,
            self.drop,
            self.ahead,
            self.lift,
            self.knees,
            self.heels,
        ]
    }

    fn of(at: f32, n: [f32; NUMBERS]) -> Hold {
        Hold {
            at,
            main: Vec3::new(n[0], n[1], n[2]),
            other: Vec3::new(n[3], n[4], n[5]),
            turn: n[6],
            lean: n[7],
            tilt: n[8],
            drop: n[9],
            ahead: n[10],
            lift: n[11],
            knees: n[12],
            heels: n[13],
        }
    }

    fn mirrored(self) -> Hold {
        let flip = Vec3::new(1.0, 1.0, -1.0);
        Hold {
            main: self.main * flip,
            other: self.other * flip,
            turn: -self.turn,
            tilt: -self.tilt,
            ..self
        }
    }
}

/// One step of one foot: from where it was to where it lands, optionally via a waypoint.
#[derive(Clone, Copy, Debug)]
struct Fall {
    foot: usize,
    start: f32,
    end: f32,
    to: Vec3,
    turn: f32,
    by: Option<Vec3>,
}

#[derive(Clone, Debug)]
enum Doing {
    Walk(Steps),
    Step {
        spots: [Stance; 2],
        times: [f32; 2],
        falls: Vec<Fall>,
    },
}

#[derive(Clone, Debug)]
struct Span {
    start: f32,
    doing: Doing,
}

fn gone([start, end]: [f32; 2], t: f32) -> f32 {
    ((t - start) / (end - start)).clamp(0.0, 1.0)
}

impl Span {
    fn spot(&self, t: f32) -> (Vec2, f32) {
        let on = match &self.doing {
            Doing::Walk(steps) => steps.stance(t),
            Doing::Step { spots, times, .. } => spots[0].toward(&spots[1], smooth(gone(*times, t))),
        };
        (on.at, on.turn)
    }

    fn foot(&self, side: usize, t: f32) -> Foot {
        let out = [-1.0, 1.0][side];
        let (from, falls) = match &self.doing {
            Doing::Walk(steps) => return steps.foot(out, t),
            Doing::Step { spots, falls, .. } => (&spots[0], falls),
        };
        let mut on = Foot {
            at: from.foot(out),
            turn: from.turn,
            toe: 0.0,
        };
        for fall in falls.iter().filter(|f| f.foot == side && f.start < t) {
            let along = ((t - fall.start) / (fall.end - fall.start)).min(1.0);
            let share = smooth(along);
            let far = on.at.distance(fall.to);
            let up = Vec3::Y * (0.04 + 0.1 * far.min(1.0));
            let by = fall.by.unwrap_or(on.at.midpoint(fall.to) + up);
            let bend = 2.0 * by - on.at.midpoint(fall.to);
            on = Foot {
                at: on
                    .at
                    .lerp(bend, share)
                    .lerp(bend.lerp(fall.to, share), share),
                turn: on.turn + (fall.turn - on.turn) * share,
                toe: 0.8 * far.min(1.0) * 6.75 * along * (1.0 - along).powi(2),
            };
        }
        on
    }
}

#[derive(Clone, Copy, Debug)]
struct Upper {
    hold: Hold,
    face: f32,
    trunk: Isometry3d,
    hands: [Vec3; 2],
}

/// Everything one player does in a round.
#[derive(Clone, Debug)]
pub struct Script {
    hand: f32,
    build: Build,
    holds: Vec<Hold>,
    spans: Vec<Span>,
    period: f32,
}

pub(super) struct Writer {
    script: Script,
    stance: Stance,
}

impl Writer {
    pub fn new(build: Build, hand: f32, at: Vec2, face: f32, wide: f32) -> Writer {
        let stance = Stance {
            at,
            turn: face,
            wide: wide * build.size,
        };
        Writer {
            script: Script {
                hand,
                build,
                holds: Vec::new(),
                spans: Vec::new(),
                period: 0.0,
            },
            stance,
        }
    }

    pub fn hold(&mut self, hold: Hold) {
        let mirror = self.script.hand < 0.0;
        self.script
            .holds
            .push(if mirror { hold.mirrored() } else { hold });
    }

    fn own(&self, p: Vec3) -> Vec3 {
        let p = p * Vec3::new(1.0, 1.0, self.script.hand) * self.script.build.size;
        Vec3::new(self.stance.at.x, 0.0, self.stance.at.y) + turned(self.stance.turn) * p
    }

    fn stance(&self, at: Vec2, face: f32, wide: f32) -> Stance {
        Stance {
            at,
            turn: face,
            wide: wide * self.script.build.size,
        }
    }

    pub fn walk(&mut self, [start, end]: [f32; 2], (at, face): (Vec2, f32), wide: f32) {
        let to = self.stance(at, face, wide);
        let steps = Steps::stroll(self.stance, to, None, [start, end]);
        self.span(start, Doing::Walk(steps), steps.to);
    }

    pub fn run(&mut self, [start, end]: [f32; 2], (at, face): (Vec2, f32), wide: f32) {
        let near = |a: f32, b: f32| a + (b - a + PI).rem_euclid(2.0 * PI) - PI;
        let to = self.stance(at, near(self.stance.turn, face), wide);
        let steps = Steps::new(self.stance, to, start, end);
        self.span(start, Doing::Walk(steps), steps.to);
    }

    pub fn step(&mut self, glides: [f32; 2], ahead: f32, wide: f32, falls: &[OwnFall]) {
        let (face, hand) = (self.stance.turn, self.script.hand);
        let at = self.own(Vec3::X * ahead);
        let to = self.stance(Vec2::new(at.x, at.z), face, wide);
        let mut all: Vec<Fall> = falls
            .iter()
            .map(|&(foot, [from, until], to, turn, by)| Fall {
                foot: if hand < 0.0 { 1 - foot } else { foot },
                start: from,
                end: until,
                to: self.own(to),
                turn: face + turn * hand,
                by: by.map(|by| self.own(by)),
            })
            .collect();
        for (side, out) in [-1.0, 1.0].into_iter().enumerate() {
            if let Some(last) = all.iter_mut().rfind(|f| f.foot == side) {
                last.to = to.foot(out);
                last.turn = to.turn;
            }
        }
        let start = all.iter().map(|f| f.start).fold(glides[0], f32::min);
        let doing = Doing::Step {
            spots: [self.stance, to],
            times: glides,
            falls: all,
        };
        self.span(start, doing, to);
    }

    fn span(&mut self, start: f32, doing: Doing, to: Stance) {
        self.script.spans.push(Span { start, doing });
        self.stance = to;
    }

    pub fn done(self, period: f32) -> Script {
        let mut script = Script {
            period,
            ..self.script
        };
        script.holds.sort_by(|a, b| a.at.total_cmp(&b.at));
        script.spans.sort_by(|a, b| a.start.total_cmp(&b.start));
        let (holds, spans) = (&script.holds, &script.spans);
        debug_assert!(holds[holds.len() - 1].at < holds[0].at + period);
        debug_assert!(spans[spans.len() - 1].start < spans[0].start + period);
        script
    }
}

impl Script {
    fn hold(&self, t: f32) -> Hold {
        let n = self.holds.len() as isize;
        let of = |i: isize| {
            let h = self.holds[i.rem_euclid(n) as usize];
            h.later(h.at + i.div_euclid(n) as f32 * self.period)
        };
        let mut i = self.holds.partition_point(|h| h.at <= t) as isize - 1;
        while of(i).at > t {
            i -= 1;
        }
        while of(i + 1).at <= t {
            i += 1;
        }
        let four = [i - 1, i, i + 1, i + 2].map(of);
        Hold::of(
            t,
            eased_all(four.map(|h| h.at), four.map(|h| h.numbers()), t),
        )
    }

    fn span(&self, t: f32) -> (&Span, f32) {
        let t = if t < self.spans[0].start {
            t + self.period
        } else {
            t
        };
        let k = self.spans.partition_point(|s| s.start <= t).max(1) - 1;
        (&self.spans[k], t)
    }

    pub fn spot(&self, t: f32) -> Vec2 {
        let (span, t) = self.span(t);
        span.spot(t).0
    }

    fn upper(&self, t: f32) -> Upper {
        let size = self.build.size;
        let hold = self.hold(t);
        let (span, since) = self.span(t);
        let (at, face) = span.spot(since);
        let spot = Vec3::new(at.x, 0.0, at.y);
        let facing = turned(face);
        let (mut bob, mut swing) = (0.0, 0.0);
        if let Doing::Walk(steps) = &span.doing {
            let (phase, on) = steps.swing(since);
            bob = steps.bob(since) - STROLL_M * on * size;
            swing = SWING_M * phase.sin() * on;
        }
        let hips = spot
            + facing * Vec3::X * hold.ahead * size
            + Vec3::Y * ((TALL_M - hold.drop + hold.lift) * size + bob);
        let turn = turned(face + hold.turn)
            * Quat::from_rotation_z(-hold.lean)
            * Quat::from_rotation_x(hold.tilt);
        let trunk = Isometry3d::new(hips, turn);
        let main = usize::from(self.hand > 0.0);
        let out = [-1.0, 1.0][main];
        let lift = Vec3::Y * hold.lift * size;
        let grown = |p: Vec3, ahead: f32| spot + lift + facing * (p + Vec3::X * ahead) * size;
        let held = self
            .build
            .within(trunk, main, grown(hold.main, -out * swing), 1.01);
        let free = self
            .build
            .within(trunk, 1 - main, grown(hold.other, out * swing), 1.01);
        let mut hands = [held; 2];
        hands[1 - main] = free;
        Upper {
            hold,
            face,
            trunk,
            hands,
        }
    }

    /// The midpoint between both hands at `t` within the round (where a caught ball sits).
    pub(super) fn cradle(&self, t: f32) -> Vec3 {
        let hands = self.upper(t).hands;
        hands[0].midpoint(hands[1])
    }

    /// How they are posed at `t` within the round, looking at `sees`.
    pub(super) fn at(&self, t: f32, sees: Vec3) -> Posed {
        let u = self.upper(t);
        let size = self.build.size;
        let (span, since) = self.span(t);
        let feet = [0, 1].map(|side| {
            let foot = span.foot(side, since);
            Foot {
                at: foot.at + Vec3::Y * (u.hold.lift * 1.12 * size),
                toe: foot.toe.max(u.hold.heels).max((u.hold.lift * 1.5).min(0.6)),
                ..foot
            }
        });
        let knees = [0, 1].map(|side| {
            let out = [-1.0, 1.0][side] * (0.12 + u.hold.knees);
            let foot = feet[side];
            let way = turned(0.5 * (u.face + u.hold.turn) + 0.5 * foot.turn + out) * Vec3::X;
            way + Vec3::Y * (1.5 * u.hold.drop + foot.at.y)
        });
        self.build.posed(u.trunk, u.hands, feet, knees, sees)
    }
}
