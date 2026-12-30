//! What one person does all through a game's round: the holds they go through ([`Hold`]), and
//! where they walk and step ([`Span`]). They stand on a spot and face a way, and their holds are
//! from there, ahead `x` and to the right `z`, of the usual size, for a right-hander; a left-
//! hander does the same the other way about.

use bevy_math::{Isometry3d, Mat3, Quat, Vec2, Vec3};
use timefly_geom::people::motion::{
    Build, Foot, Posed, Stance, Steps, TALL_M, eased_all, smooth, turned,
};

/// How far from the hand that holds a bat up its handle the other holds it (m).
const GRIPS_M: f32 = 0.1;
/// From a hand to the middle of a ball in its fingers, and in the glove on it (m).
const FINGERS_M: f32 = 0.065;
const POCKET_M: Vec3 = Vec3::new(0.1, 0.0, 0.055);
/// How far (m) hands swing at a walk, and how much lower the hips are.
const SWING_M: f32 = 0.13;
const STROLL_M: f32 = 0.035;

/// How someone holds themselves at a moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hold {
    pub at: f32,
    /// The hand they throw with, and the other, which has the glove.
    pub main: Vec3,
    pub other: Vec3,
    /// The ways that the glove's fingers point and its pocket faces.
    pub fingers: Vec3,
    pub pocket: Vec3,
    /// The way that a bat in the main hand points, and how much of the other hand is on it.
    pub bat: Vec3,
    pub grip: f32,
    /// How the trunk is turned to the right, and leans ahead and to the right (radians).
    pub turn: f32,
    pub lean: f32,
    pub tilt: f32,
    /// How far (m) the knees let the hips down, and how far those are ahead of the spot.
    pub drop: f32,
    pub ahead: f32,
    /// How far apart the knees point, and how far the heels are up (radians).
    pub knees: f32,
    pub heels: f32,
}

const NUMBERS: usize = 23;

/// A step as a player takes it: the foot (the first is a right-hander's left one), when it leaves
/// the ground and comes down, where to in their own frame, how it is turned then, and by way of
/// where.
type OwnFall = (usize, [f32; 2], Vec3, f32, Option<Vec3>);

impl Hold {
    pub fn later(self, at: f32) -> Hold {
        Hold { at, ..self }
    }

    fn numbers(&self) -> [f32; NUMBERS] {
        let mut n = [0.0; NUMBERS];
        let ways = [
            self.main,
            self.other,
            self.fingers.normalize_or(Vec3::X),
            self.pocket.normalize_or(Vec3::Z),
            self.bat.normalize_or(Vec3::X),
        ];
        for (three, way) in n.as_chunks_mut::<3>().0.iter_mut().zip(ways) {
            *three = way.to_array();
        }
        n[15..].copy_from_slice(&[
            self.grip, self.turn, self.lean, self.tilt, self.drop, self.ahead, self.knees,
            self.heels,
        ]);
        n
    }

    fn of(at: f32, n: [f32; NUMBERS]) -> Hold {
        let three = |k: usize| Vec3::new(n[k], n[k + 1], n[k + 2]);
        Hold {
            at,
            main: three(0),
            other: three(3),
            fingers: three(6),
            pocket: three(9),
            bat: three(12),
            grip: n[15],
            turn: n[16],
            lean: n[17],
            tilt: n[18],
            drop: n[19],
            ahead: n[20],
            knees: n[21],
            heels: n[22],
        }
    }

    fn mirrored(self) -> Hold {
        let flip = Vec3::new(1.0, 1.0, -1.0);
        Hold {
            main: self.main * flip,
            other: self.other * flip,
            fingers: self.fingers * flip,
            pocket: self.pocket * flip,
            bat: self.bat * flip,
            turn: -self.turn,
            tilt: -self.tilt,
            ..self
        }
    }
}

/// One step of one foot: from where it was to where it goes, which may be by way of a place.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fall {
    /// 0 for the left foot, 1 for the right.
    pub foot: usize,
    pub start: f32,
    pub end: f32,
    pub to: Vec3,
    pub turn: f32,
    pub by: Option<Vec3>,
}

/// Something they do with their feet for a while.
#[derive(Clone, Debug)]
enum Doing {
    Walk(Steps),
    /// Single steps, as the spot they stand on goes from one place to another between two times.
    Step {
        spots: [Stance; 2],
        times: [f32; 2],
        falls: Vec<Fall>,
    },
}

#[derive(Clone, Debug)]
struct Span {
    start: f32,
    end: f32,
    doing: Doing,
    /// How much further right the feet are turned than they face, at the start and the end.
    open: [f32; 2],
}

/// How much of the time from `start` to `end` is over at `t`.
fn gone([start, end]: [f32; 2], t: f32) -> f32 {
    ((t - start) / (end - start)).clamp(0.0, 1.0)
}

impl Span {
    /// Where the spot is, and the way they face.
    fn spot(&self, t: f32) -> (Vec2, f32) {
        let share = smooth(gone([self.start, self.end], t));
        let on = match &self.doing {
            Doing::Walk(steps) => steps.stance(t),
            Doing::Step { spots, times, .. } => spots[0].toward(&spots[1], smooth(gone(*times, t))),
        };
        let [a, b] = self.open;
        (on.at, on.turn - a - (b - a) * share)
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
            // The curve through all three.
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

/// How somebody is at a moment, but for their legs.
#[derive(Clone, Copy, Debug)]
pub(super) struct Upper {
    hold: Hold,
    face: f32,
    trunk: Isometry3d,
    /// The hands, the left first.
    hands: [Vec3; 2],
    pub glove: Isometry3d,
    /// Where a ball is in the fingers of the main hand.
    pub fingers: Vec3,
    bat: Isometry3d,
}

/// Everything someone does in a round.
#[derive(Clone, Debug)]
pub struct Script {
    /// 1 for a right-hander, -1 for a left-hander.
    hand: f32,
    build: Build,
    holds: Vec<Hold>,
    spans: Vec<Span>,
    period: f32,
}

/// The same while it is being written.
pub(super) struct Writer {
    script: Script,
    stance: Stance,
    open: f32,
}

impl Writer {
    /// Someone who begins on the spot `at`, facing `face` (to the right of `x`), with their feet
    /// `wide` apart from the spot (m, of the usual size) and turned `open` further.
    pub fn new(build: Build, hand: f32, at: Vec2, face: f32, [wide, open]: [f32; 2]) -> Writer {
        let stance = Stance {
            at,
            turn: face + open * hand,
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
            open: open * hand,
        }
    }

    pub fn hold(&mut self, hold: Hold) {
        let mirror = self.script.hand < 0.0;
        self.script
            .holds
            .push(if mirror { hold.mirrored() } else { hold });
    }

    fn face(&self) -> f32 {
        self.stance.turn - self.open
    }

    /// Where `p` of their own frame (of the usual size) is, from the spot they stand on now.
    pub fn own(&self, p: Vec3) -> Vec3 {
        let p = p * Vec3::new(1.0, 1.0, self.script.hand) * self.script.build.size;
        Vec3::new(self.stance.at.x, 0.0, self.stance.at.y) + turned(self.face()) * p
    }

    fn stance(&self, at: Vec2, face: f32, [wide, open]: [f32; 2]) -> Stance {
        Stance {
            at,
            turn: face + open * self.script.hand,
            wide: wide * self.script.build.size,
        }
    }

    /// They walk to the spot `at` to stand there facing `face`, turned the way they go if
    /// `turning`.
    pub fn walk(
        &mut self,
        [start, end]: [f32; 2],
        (at, face): (Vec2, f32),
        feet: [f32; 2],
        turning: bool,
    ) {
        let to = self.stance(at, face, feet);
        let line = to.at - self.stance.at;
        let way = turning.then(|| line.y.atan2(line.x));
        let steps = Steps::stroll(self.stance, to, way, [start, end]);
        let open = feet[1] * self.script.hand;
        self.span(start, end, Doing::Walk(steps), open, steps.to);
    }

    /// They step to a spot `ahead` of where they are (m, of the usual size) without turning. Their
    /// body goes there between the times `glides`.
    pub fn step(&mut self, glides: [f32; 2], ahead: f32, feet: [f32; 2], falls: &[OwnFall]) {
        let (face, hand) = (self.face(), self.script.hand);
        let at = self.own(Vec3::X * ahead);
        let to = self.stance(Vec2::new(at.x, at.z), face, feet);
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
        // Each foot's last step is to where it stands afterwards.
        for (side, out) in [-1.0, 1.0].into_iter().enumerate() {
            if let Some(last) = all.iter_mut().rfind(|f| f.foot == side) {
                last.to = to.foot(out);
                last.turn = to.turn;
            }
        }
        let start = all.iter().map(|f| f.start).fold(glides[0], f32::min);
        let end = all.iter().map(|f| f.end).fold(glides[1], f32::max);
        let doing = Doing::Step {
            spots: [self.stance, to],
            times: glides,
            falls: all,
        };
        self.span(start, end, doing, feet[1] * hand, to);
    }

    fn span(&mut self, start: f32, end: f32, doing: Doing, open: f32, to: Stance) {
        self.script.spans.push(Span {
            start,
            end,
            doing,
            open: [self.open, open],
        });
        (self.stance, self.open) = (to, open);
    }

    pub fn done(self, period: f32) -> Script {
        let mut script = Script {
            period,
            ..self.script
        };
        script.holds.sort_by(|a, b| a.at.total_cmp(&b.at));
        script.spans.sort_by(|a, b| a.start.total_cmp(&b.start));
        let ends = |first: f32, last: f32| last < first + period;
        let (holds, spans) = (&script.holds, &script.spans);
        debug_assert!(
            ends(holds[0].at, holds[holds.len() - 1].at),
            "a hold of the next round"
        );
        debug_assert!(
            ends(spans[0].start, spans[spans.len() - 1].start),
            "a walk of the next round"
        );
        script
    }
}

impl Script {
    pub fn size(&self) -> f32 {
        self.build.size
    }

    pub fn neck(&self) -> Vec3 {
        self.build.neck
    }

    fn hold(&self, t: f32) -> Hold {
        let n = self.holds.len() as isize;
        // It may be a round before or after the one that is written down.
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

    /// The span they are in or were in last, and the time in its round.
    fn span(&self, t: f32) -> (&Span, f32) {
        let t = if t < self.spans[0].start {
            t + self.period
        } else {
            t
        };
        let k = self.spans.partition_point(|s| s.start <= t).max(1) - 1;
        (&self.spans[k], t)
    }

    /// Where they stand at `t`.
    pub fn spot(&self, t: f32) -> Vec2 {
        let (span, t) = self.span(t);
        span.spot(t).0
    }

    pub(super) fn upper(&self, t: f32) -> Upper {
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
            + Vec3::Y * ((TALL_M - hold.drop) * size + bob);
        let turn = turned(face + hold.turn)
            * Quat::from_rotation_z(-hold.lean)
            * Quat::from_rotation_x(hold.tilt);
        let trunk = Isometry3d::new(hips, turn);
        let main = usize::from(self.hand > 0.0);
        let out = [-1.0, 1.0][main];
        let grown = |p: Vec3, ahead: f32| spot + facing * (p + Vec3::X * ahead) * size;
        let held = grown(hold.main, -out * swing);
        let held = self.build.within(trunk, main, held, 1.01);
        let bat = facing * hold.bat.normalize_or(Vec3::X);
        let free = grown(hold.other, out * swing * (1.0 - hold.grip));
        let free = free.lerp(held - bat * GRIPS_M * size, hold.grip);
        let free = self.build.within(trunk, 1 - main, free, 1.01);
        let mut hands = [held; 2];
        hands[1 - main] = free;
        let fingers = facing * hold.fingers.normalize_or(Vec3::X);
        let pocket = facing * hold.pocket;
        let pocket = pocket
            .reject_from_normalized(fingers)
            .normalize_or(fingers.any_orthonormal_vector());
        let glove = Mat3::from_cols(fingers, pocket.cross(fingers), pocket);
        let from = trunk * self.build.shoulders[main];
        Upper {
            hold,
            face,
            trunk,
            hands,
            glove: Isometry3d::new(free, Quat::from_mat3(&glove)),
            fingers: held + (held - from).normalize_or(Vec3::X) * FINGERS_M * size,
            bat: Isometry3d::new(held, Quat::from_rotation_arc(Vec3::X, bat)),
        }
    }

    /// How they are at `t` within the round, looking at `sees`; and their glove, and their bat.
    pub(super) fn at(&self, t: f32, sees: Vec3) -> (Posed, Isometry3d, Isometry3d) {
        let u = self.upper(t);
        let (span, since) = self.span(t);
        let feet = [0, 1].map(|side| {
            let foot = span.foot(side, since);
            Foot {
                toe: foot.toe.max(u.hold.heels),
                ..foot
            }
        });
        let knees = [0, 1].map(|side| {
            let out = [-1.0, 1.0][side] * (0.12 + u.hold.knees);
            let foot = feet[side];
            let way = turned(0.5 * (u.face + u.hold.turn) + 0.5 * foot.turn + out) * Vec3::X;
            way + Vec3::Y * (1.5 * u.hold.drop + foot.at.y)
        });
        (
            self.build.posed(u.trunk, u.hands, feet, knees, sees),
            u.glove,
            u.bat,
        )
    }

    /// Where a ball in the glove is at `t`.
    pub(super) fn pocket(&self, t: f32) -> Vec3 {
        self.upper(t).glove * (POCKET_M * self.build.size)
    }
}
