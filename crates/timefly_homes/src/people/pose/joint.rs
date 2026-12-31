//! The joints a butcher dices. The left hand pushes one along under the cleaver between the blows,
//! turns it a quarter round to be sliced across, puts what is left of it on a tray, and takes the
//! next from the pile.

use std::f32::consts::FRAC_PI_2;

use bevy_math::{Isometry3d, Quat, Vec3};
use bevy_mesh::Mesh;
use timefly_geom::Builder;
use timefly_people::shape::ball;
use timefly_people::{Layers, Surface, roll};

use super::{BLOW_S, Person, STEEL, STRUCK, smooth_f32};

/// How many blows it takes to slice a side.
pub(super) const BLOWS: f32 = 7.0;
/// How long the rest after each side is, in blows: to turn the joint, and to take the next.
const RESTS: [f32; 2] = [2.0, 4.0];
/// When in the second rest the joint is on the tray, and the hand is at the pile.
const TRAYED: f32 = 1.4;
const TAKEN: f32 = 2.2;
/// Half of how broad (along the blade at first), high and long a joint is (m).
const HALF: Vec3 = Vec3::new(0.074, 0.024, 0.118);
/// How far (m) it goes along from blow to blow: along its length, and across it.
const SLICE_M: [f32; 2] = [0.03, 0.018];
/// How wide (m) a cut gapes.
const CUT_M: f32 = 0.0035;
/// How far (m) from the hand with the cleaver its middle passes, along the blade.
const REACH_M: f32 = 0.19;
/// From what is struck to the tray, and to the top of the pile.
const TRAY: Vec3 = Vec3::new(0.18, 0.012, 0.135);
const PILE: Vec3 = Vec3::new(0.18, 2.0 * HALF.y, -0.125);
/// How many cuts are drawn: those across it, and then those along it.
pub const CUTS: usize = 2 * BLOWS as usize;

const RED: [u8; 3] = [178, 58, 62];
const FAT: [u8; 3] = [238, 214, 196];

/// Which side of a joint is under the blade at a time of the butcher's own, and since when, in
/// blows.
fn side(own: f32) -> (usize, f32) {
    let first = BLOWS + RESTS[0];
    let beat = (own / BLOW_S).rem_euclid(first + BLOWS + RESTS[1]);
    if beat < first {
        (0, beat)
    } else {
        (1, beat - first)
    }
}

/// How long ago the first blow after a rest was begun, in blows.
pub(super) fn beat(own: f32) -> f32 {
    side(own).1
}

/// How far (0 to 1) they lean over to the tray and the pile.
pub(super) fn leans(own: f32) -> f32 {
    let (side, beat) = side(own);
    let rests = beat - BLOWS;
    if side == 0 || rests < 0.0 {
        return 0.0;
    }
    smooth_f32(rests / 0.9) * smooth_f32((RESTS[1] - 0.6 - rests) / 0.9)
}

/// Where the `k`th cut of a side goes through it, to the right of its middle (m).
fn cut_m(side: usize, k: f32) -> f32 {
    SLICE_M[side] * ((BLOWS - 1.0) / 2.0 - k)
}

/// The left hand on the near end of a side, from its middle: along the blade, up, to the right.
fn grip(side: usize) -> Vec3 {
    Vec3::new(-0.01, 0.045, -0.03 - [HALF.z, HALF.x][side])
}

fn quarter(turns: f32) -> Quat {
    Quat::from_rotation_y(FRAC_PI_2 * turns)
}

/// Up and down again on the way from 0 to 1.
fn arch(way: f32) -> Vec3 {
    Vec3::Y * 4.0 * way * (1.0 - way)
}

/// A joint, and the hand that moves it.
struct Moved {
    at: Vec3,
    turn: Quat,
    /// How large it is of what it was: it sinks into the heap on the tray.
    size: f32,
    hand: Vec3,
}

impl Person {
    /// The middle of what lies `along` to the right of the blade, on the block.
    fn under_blade(&self, along: f32) -> Vec3 {
        let near = self.rest[1].with_y(self.work.y);
        near + self.toward_work() * Vec3::new(REACH_M, 0.0, along)
    }

    fn joint(&self, own: f32) -> Moved {
        let (side, beat) = side(own);
        let blade = self.toward_work();
        let rests = beat - BLOWS;
        let under = |side: usize, k: f32| self.under_blade(-cut_m(side, k));
        let whole = |at: Vec3, turn: Quat, hand: Vec3| Moved {
            at,
            turn,
            size: 1.0,
            hand,
        };
        if rests < 0.0 {
            // On to the next while the blade is up.
            let k = beat.floor();
            let k = (k - 1.0 + smooth_f32((beat - k - 0.2) / 0.35)).max(0.0);
            let (at, turn) = (under(side, k), blade * quarter(side as f32));
            return whole(at, turn, at + blade * grip(side));
        }
        if side == 0 {
            let part = rests / RESTS[0];
            let round = smooth_f32((part - 0.15) / 0.5);
            let at = under(0, BLOWS - 1.0).lerp(under(1, 0.0), round);
            // It goes a quarter round with the joint, lets go, and takes the new near end.
            let back = smooth_f32((part - 0.68) / 0.32);
            let held = quarter(round * (1.0 - back)) * grip(0).lerp(grip(1), back);
            let hand = at + blade * held + 0.05 * arch(back);
            return whole(at, blade * quarter(round), hand);
        }
        let (tray, pile) = (self.work + TRAY, self.work + PILE);
        let lying = quarter(1.0);
        let over = Vec3::new(-0.04, 0.055, -0.02);
        if rests < TRAYED {
            let way = smooth_f32((rests - 0.25) / (TRAYED - 0.25));
            let at = under(1, BLOWS - 1.0).lerp(tray, way) + 0.05 * arch(way);
            let held = (blade * grip(1)).lerp(over, smooth_f32(rests / 0.3));
            return Moved {
                at,
                turn: (blade * lying).slerp(lying, way),
                size: 1.0 - 0.5 * smooth_f32((way - 0.6) / 0.4),
                hand: at + held,
            };
        }
        if rests < TAKEN {
            let way = smooth_f32((rests - TRAYED) / (TAKEN - TRAYED));
            let hand = (tray + over).lerp(pile + lying * grip(0), way) + 0.06 * arch(way);
            return whole(pile, lying, hand);
        }
        let way = smooth_f32((rests - TAKEN) / 1.3);
        let at = pile.lerp(under(0, 0.0), way) + 0.04 * arch(way);
        let turn = lying.slerp(blade, way);
        whole(at, turn, at + turn * grip(0))
    }

    /// Where the joint before a butcher is, and how large it is.
    pub fn joint_at(&self, t: f32) -> (Isometry3d, f32) {
        let joint = self.joint(self.own(t));
        (Isometry3d::new(joint.at, joint.turn), joint.size)
    }

    /// Where the `k`th of the [`CUTS`] is, and how large, if it has been made.
    pub fn cut_at(&self, t: f32, k: usize) -> Option<(Isometry3d, f32)> {
        let own = self.own(t);
        let (now, beat) = side(own);
        let (of, nth) = (k / BLOWS as usize, k as f32 % BLOWS);
        let made = now > of || now == of && beat >= nth + STRUCK;
        let new = now == 1 && beat - BLOWS >= TRAYED;
        (made && !new).then(|| {
            let joint = self.joint(own);
            let turn = joint.turn * quarter(-(of as f32));
            let at = joint.at + turn * Vec3::Z * cut_m(of, nth) * joint.size;
            (Isometry3d::new(at, turn), joint.size)
        })
    }

    /// The left hand of a butcher at a time of their own.
    pub(super) fn at_joint(&self, own: f32) -> Vec3 {
        self.joint(own).hand
    }
}

/// Something with corners as round as a joint's, about its middle at the foot.
fn slab(half: Vec3) -> Builder {
    let (mut round, mut b) = (Builder::default(), Builder::default());
    ball(&mut round, Vec3::ZERO, Vec3::ONE, [8, 20]);
    b.append_with(&round, |p| {
        let fourth = |v: f32| v * v * v * v;
        let far = (fourth(p.x) + fourth(p.y) + fourth(p.z)).powf(0.25);
        (p / far.max(1e-3) + Vec3::Y) * half
    });
    b
}

/// A joint with fat down one side.
fn whole(l: &mut Layers, place: impl Fn(Vec3) -> Vec3) {
    l.on(Surface::Plain, RED).append_with(&slab(HALF), &place);
    let rim = HALF * Vec3::new(0.2, 1.03, 0.97);
    let fat = l.on(Surface::Plain, FAT);
    fat.append_with(&slab(rim), |p| place(p + Vec3::X * HALF.x * 0.84));
}

/// A joint, one cut across it, and one along it.
pub(super) fn drawn() -> [Mesh; 3] {
    let mut joint = Layers::default();
    whole(&mut joint, |p| p);
    let cut = |long: f32| {
        let mut cut = Layers::default();
        let gash = Vec3::new(long * 1.01, HALF.y * 1.05, CUT_M / 2.0);
        let dark = cut.on(Surface::Plain, [84, 16, 24]);
        dark.append_with(&slab(gash), |p| p);
        cut.mesh()
    };
    [joint.mesh(), cut(HALF.x), cut(HALF.z)]
}

/// The pile of joints still to be cut, and the tray of what is, on the block about `work`.
pub(super) fn heaps(l: &mut Layers, work: Vec3) {
    // The one on top is where the next is taken from, and the lower one lies a little askew.
    for (k, askew) in [(0.0, 0.14), (1.0, 0.0)] {
        let turn = quarter(1.0 + askew);
        let at = (work + PILE).with_y(work.y + k * 2.0 * HALF.y);
        whole(l, |p| at + turn * p);
    }
    let tray = work + TRAY.with_y(0.0);
    l.on(Surface::Plain, STEEL).cuboid(
        tray + Vec3::Y * 0.005,
        Vec3::new(0.2, 0.01, 0.17),
        Quat::IDENTITY,
    );
    let die = Vec3::new(0.034, 0.03, 0.03);
    let mut n = 0;
    for (up, half) in [(0, [2, 2]), (1, [2, 1]), (2, [1, 0])] {
        for x in -half[0]..=half[0] {
            for z in -half[1]..=half[1] {
                n += 1;
                let off = |k: u64| roll(n, k) - 0.5;
                let at = Vec3::new(x as f32 + 0.5 * off(1), up as f32, z as f32 + 0.5 * off(2));
                let at = tray + Vec3::Y * 0.024 + at * Vec3::new(0.036, 0.026, 0.032);
                let turn = Quat::from_rotation_y(3.0 * off(3)) * Quat::from_rotation_x(off(4));
                let paint = if n % 7 == 0 { FAT } else { RED };
                l.on(Surface::Plain, paint).cuboid(at, die, turn);
            }
        }
    }
}
