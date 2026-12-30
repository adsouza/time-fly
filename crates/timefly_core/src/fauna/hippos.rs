//! The hippos of Africa's rivers and lakes: which kind lives where and when, where a pod of them
//! keeps, how they lie in the water, and how they dance once the fly is under it. Pure rules; the
//! shell draws them.
//!
//! Where each kind lives is in `data/ecology/animals.json`; the sources are in
//! `data/ecology/README.md`. Hippos cannot swim: under the water they bound along the bed, a foot
//! at a time and most of the while off it. The dance grows from that. Each dances freestyle, by
//! itself on a patch of the bed of its own: the next move ([`Move`]) is whatever comes to it, for
//! as long as it likes, whatever the others do. How high it rears and springs is worked out once
//! for the water it has ([`Member`]), so none ever breaks the surface. Where one is depends on
//! nothing but the clock.

use std::f64::consts::{PI, TAU};

use bevy_math::{DQuat, DVec2, DVec3, IVec2};
use serde::Deserialize;

use super::ranges::{RANGES, Spot};
use crate::flight::dive::Water;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum Hippo {
    Common,
    /// The small ones of Madagascar, gone for a thousand years.
    Malagasy,
}

impl Hippo {
    pub const ALL: [Hippo; 2] = [Hippo::Common, Hippo::Malagasy];

    /// From the muzzle to the rump (m).
    pub fn length_m(self) -> f32 {
        match self {
            Hippo::Common => 3.6,
            Hippo::Malagasy => 2.0,
        }
    }
}

/// The kinds that live at `spot`.
pub fn kinds_at(spot: Spot) -> Vec<Hippo> {
    let rows = RANGES.hippos.iter().filter(|r| r.holds(spot));
    rows.flat_map(|r| r.animals.iter().copied()).collect()
}

/// How a hippo is put together, in its lengths, from the middle of its barrel: `+x` ahead.
pub mod frame {
    use bevy_math::DVec3;

    /// The barrel's middle and its half length, height and breadth.
    pub const BARREL: DVec3 = DVec3::new(-0.03, 0.0, 0.0);
    pub const BARREL_HALF: DVec3 = DVec3::new(0.36, 0.148, 0.155);
    /// Where the head turns, and the middle of the head from there.
    pub const NECK: DVec3 = DVec3::new(0.285, 0.035, 0.0);
    pub const HEAD: DVec3 = DVec3::new(0.17, 0.0, 0.0);
    pub const HEAD_HALF: f64 = 0.115;
    /// Where the legs turn: the left and the right fore leg, then the hind ones.
    pub const HIPS: [DVec3; 4] = [
        DVec3::new(0.205, -0.05, -0.085),
        DVec3::new(0.205, -0.05, 0.085),
        DVec3::new(-0.245, -0.05, -0.085),
        DVec3::new(-0.245, -0.05, 0.085),
    ];
    /// The upper and the lower part of a leg, to the sole.
    pub const LEG: [f64; 2] = [0.095, 0.105];
    /// How high the barrel's middle is over the ground as it stands.
    pub const STANDS: f64 = 0.25;
}

/// The water at a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wet {
    pub water: Water,
    pub level_m: f64,
    pub depth_m: f64,
}

/// What a pod looks at to find its pool.
pub struct Land<'a> {
    pub spot: &'a dyn Fn(DVec2) -> Spot,
    pub water: &'a dyn Fn(DVec2) -> Option<Wet>,
}

/// One pod at most keeps in each tile of this side (m).
pub const TILE_M: f64 = 240.0;
/// The share of the tiles with a pod where there is a pool for it.
const SHARE: f64 = 0.6;
/// Places in its tile a pod tries for a pool.
const TRIES: u32 = 24;
/// The shallowest and the deepest pool, in a hippo's lengths, and what it likes best: deep enough
/// to rear up in.
const DEEP: [f64; 2] = [0.56, 2.4];
const BEST: [f64; 2] = [1.15, 1.7];
/// In a pool too shallow for a full-grown pod lives one of small cows, down to this share of its
/// length.
const SMALL: f64 = 0.78;
/// The narrowest river (m, half its width) a pod lives in.
const RIVER_M: f64 = 7.0;
/// They keep within the last of these (m) of the shore: they go up it at dusk to graze. A lake's
/// bed falls off so gently that its pools lie far out.
const SHORES_M: [f64; 4] = [30.0, 60.0, 120.0, 200.0];
/// The water falls less than this (m) across a pool.
const FALL_M: f64 = 0.06;
/// They stay this far (m) under the surface as they dance.
const UNDER_M: f64 = 0.12;
/// How long a calf is beside its mother, and from how many on a pod has one.
const CALF: f64 = 0.52;
const WITH_CALF: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member {
    /// From its muzzle to its rump (m).
    pub long_m: f64,
    /// A number (0 to 1) of its own.
    pub own: f64,
    /// How far (radians) it can rear up on its hind legs, and how high (m) it can spring, in the
    /// water its pool has.
    rears: f64,
    springs_m: f64,
    /// Where its own patch of the bed is, from the middle of the pool (m).
    patch: DVec2,
}

/// Hippos that keep together.
#[derive(Clone, Debug, PartialEq)]
pub struct Pod {
    pub kind: Hippo,
    /// The middle of the pool, at its surface.
    pub home: DVec3,
    /// The least water (m) in the pool.
    pub depth_m: f64,
    seed: u32,
    pub members: Vec<Member>,
}

fn unit(seed: u32, k: u32) -> f64 {
    let mut h = seed.wrapping_add(k.wrapping_add(1).wrapping_mul(0x9e37_79b9));
    h = (h ^ (h >> 16)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    f64::from(h ^ (h >> 16)) / f64::from(u32::MAX)
}

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Up over the first `edge` of a stretch, and down over its last.
fn swell(u: f64, edge: f64) -> f64 {
    ease(u / edge) * ease((1.0 - u) / edge)
}

/// How far (m) from the middle of the pool the patches of so many grown ones lie at most.
fn room_m(grown: usize, long_m: f64) -> f64 {
    let least = if grown + 1 >= WITH_CALF { 1.344 } else { 1.024 };
    long_m * (0.275 * grown as f64).max(least)
}

/// Patches for hippos `longs_m` long within `room_m` of the middle, strewn anyhow and then pushed
/// apart until each has [`APART`] of its length to itself. A calf's is beside its mother's.
fn patches(longs_m: &[f64], room_m: f64, seed: u32) -> Vec<DVec2> {
    let mut at: Vec<DVec2> = (0..longs_m.len() as u32)
        .map(|k| {
            let far = room_m * unit(seed, 80 + 2 * k).sqrt();
            far * DVec2::from_angle(TAU * unit(seed, 81 + 2 * k))
        })
        .collect();
    let calf = longs_m.len() - 1;
    for _ in 0..400 {
        if longs_m.len() >= WITH_CALF {
            let to = at[0] - at[calf];
            at[calf] += 0.1 * to;
        }
        for i in 1..at.len() {
            for j in 0..i {
                let short = APART * 0.5 * (longs_m[i] + longs_m[j]) - at[i].distance(at[j]);
                if short > 0.0 {
                    let away = (at[i] - at[j]).normalize_or(DVec2::X) * 0.5 * short;
                    at[i] += away;
                    at[j] -= away;
                }
            }
        }
        for p in &mut at {
            *p = p.clamp_length_max(room_m);
        }
    }
    at
}

/// The pod that keeps in `tile` of [`TILE_M`], if one does: the same each time.
pub fn pod(tile: IVec2, land: &Land) -> Option<Pod> {
    let mixed = (tile.x as u32).wrapping_mul(0x85eb_ca6b) ^ (tile.y as u32).rotate_left(16);
    let seed = (unit(mixed, 11) * f64::from(u32::MAX)) as u32;
    if unit(seed, 0) >= SHARE {
        return None;
    }
    let kinds = kinds_at((land.spot)((tile.as_dvec2() + 0.5) * TILE_M));
    let kind = *kinds.get((unit(seed, 1) * kinds.len() as f64) as usize)?;
    let long_m = f64::from(kind.length_m());
    // How far (in lengths) a pool's depth is from the best.
    let off = |deep: f64| (BEST[0] - deep).max(deep - BEST[1]).max(0.0);
    let pools = (0..TRIES).filter_map(|k| {
        let in_tile = DVec2::new(unit(seed, 30 + 2 * k), unit(seed, 31 + 2 * k));
        settle(kind, (tile.as_dvec2() + in_tile) * TILE_M, seed, land)
    });
    pools.min_by(|a, b| off(a.depth_m / long_m).total_cmp(&off(b.depth_m / long_m)))
}

/// The pod `seed` in a pool round `home`, if it is one.
fn settle(kind: Hippo, home: DVec2, seed: u32, land: &Land) -> Option<Pod> {
    let long_m = f64::from(kind.length_m());
    let here = (land.water)(home)?;
    match here.water {
        Water::Lake => {}
        Water::River { half_width_m } if half_width_m >= RIVER_M => {}
        _ => return None,
    }
    let deep = |w: &Wet| (SMALL * DEEP[0]..=DEEP[1]).contains(&(w.depth_m / long_m));
    if !deep(&here) {
        return None;
    }
    let round = |r: f64, ways: u32| {
        let turn = TAU / f64::from(ways);
        (0..ways).map(move |k| home + r * DVec2::from_angle(turn * f64::from(k)))
    };
    let ashore = |r: f64| round(r, 8).any(|p| (land.water)(p).is_none());
    if !SHORES_M.into_iter().any(ashore) {
        return None;
    }
    // The least water over a round pool, if it is one.
    let least = |reach: f64| {
        let looks = round(reach, 12).chain(round(0.6 * reach, 8));
        looks.map(land.water).try_fold(here.depth_m, |least, wet| {
            let wet = wet.filter(|w| (w.level_m - here.level_m).abs() < FALL_M && deep(w))?;
            Some(least.min(wet.depth_m))
        })
    };
    let wanted = 4 + (unit(seed, 2) * 5.0) as usize;
    let (count, room_m, depth_m) = (3..=wanted).rev().find_map(|count| {
        let grown = count - usize::from(count >= WITH_CALF);
        let room_m = room_m(grown, long_m);
        let depth_m = least(room_m + ROUND * long_m)?;
        Some((count, room_m, depth_m))
    })?;
    let long_m = long_m * (depth_m / (DEEP[0] * long_m)).min(1.0);
    let members = (0..count).map(|k| {
        let own = unit(seed, 40 + k as u32);
        let calf = k + 1 == count && count >= WITH_CALF;
        let size = if calf { CALF } else { 0.92 + 0.08 * own };
        Member::new(size * long_m, own, depth_m)
    });
    let mut members: Vec<Member> = members.collect();
    let longs_m: Vec<f64> = members.iter().map(|me| me.long_m).collect();
    for (me, patch) in members.iter_mut().zip(patches(&longs_m, room_m, seed)) {
        me.patch = patch;
    }
    Some(Pod {
        kind,
        home: DVec3::new(home.x, here.level_m, home.y),
        depth_m,
        seed,
        members,
    })
}

/// How a leg is bent (radians): the thigh forward from straight down, the knee from the thigh, and
/// the whole out from the body.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Leg {
    pub swing: f64,
    pub bend: f64,
    pub out: f64,
}

impl Leg {
    /// The turn of the thigh and of the shank of leg `k` on the body.
    pub fn turns(self, k: usize) -> [DQuat; 2] {
        let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
        let out = DQuat::from_rotation_x(side * self.out);
        [0.0, self.bend].map(|bend| out * DQuat::from_rotation_z(self.swing + bend))
    }

    /// The knee and the sole of leg `k` on the body, in its lengths.
    pub fn reaches(self, k: usize) -> [DVec3; 2] {
        let [thigh, shank] = self.turns(k);
        let knee = frame::HIPS[k] + thigh * DVec3::NEG_Y * frame::LEG[0];
        [knee, knee + shank * DVec3::NEG_Y * frame::LEG[1]]
    }
}

/// How a hippo is at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// The middle of its barrel (region-local m).
    pub at: DVec3,
    pub turn: DQuat,
    pub legs: [Leg; 4],
    /// The head's turn on the neck: to its left, and up (radians).
    pub head: [f64; 2],
    /// How far (radians) its mouth is open.
    pub gape: f64,
}

impl Pose {
    /// `k` (0 to 1) of the way from this to `to`.
    pub fn toward(self, to: Pose, k: f64) -> Pose {
        let mix = |a: f64, b: f64| a + (b - a) * k;
        Pose {
            at: self.at.lerp(to.at, k),
            turn: self.turn.slerp(to.turn, k),
            legs: std::array::from_fn(|i| {
                let [a, b] = [self.legs[i], to.legs[i]];
                Leg {
                    swing: mix(a.swing, b.swing),
                    bend: mix(a.bend, b.bend),
                    out: mix(a.out, b.out),
                }
            }),
            head: std::array::from_fn(|i| mix(self.head[i], to.head[i])),
            gape: mix(self.gape, to.gape),
        }
    }
}

/// How a body is held, wherever it is.
#[derive(Clone, Copy, Debug, Default)]
struct Hold {
    /// Turned to its left, leaning to its right, nose up, and rolled about its own length
    /// (radians).
    spin: f64,
    lean: f64,
    pitch: f64,
    roll: f64,
    /// How far (m) it is off the bed.
    lift_m: f64,
    legs: [Leg; 4],
    head: [f64; 2],
    gape: f64,
    /// How much (0 to 1) it stands on its hind legs, which then stay where they are.
    on_hind: f64,
}

impl Hold {
    /// The body's turn on a heading of nothing.
    fn turn(&self) -> DQuat {
        DQuat::from_rotation_y(self.spin)
            * DQuat::from_rotation_x(self.lean)
            * DQuat::from_rotation_z(self.pitch)
            * DQuat::from_rotation_x(self.roll)
    }

    /// The same the other way about: its left for its right.
    fn mirrored(self) -> Self {
        let [a, b, c, d] = self.legs;
        Self {
            spin: -self.spin,
            lean: -self.lean,
            roll: -self.roll,
            legs: [b, a, d, c],
            head: [-self.head[0], self.head[1]],
            ..self
        }
    }

    fn head_turn(&self) -> DQuat {
        DQuat::from_rotation_y(self.head[0]) * DQuat::from_rotation_z(self.head[1])
    }

    /// How far below and above the middle of its barrel it reaches, in its lengths.
    fn reach(&self) -> [f64; 2] {
        let turn = self.turn();
        let up = turn.inverse() * DVec3::Y;
        let barrel = (turn * frame::BARREL).y;
        let half = (up * frame::BARREL_HALF).length();
        let head = (turn * (frame::NECK + self.head_turn() * frame::HEAD)).y;
        let ends = [
            [barrel - half, barrel + half],
            [head - frame::HEAD_HALF, head + frame::HEAD_HALF],
        ];
        let legs = (0..4).map(|k| (turn * self.legs[k].reaches(k)[1]).y);
        let ends = ends.into_iter().chain(legs.map(|y| [y, y]));
        ends.fold([f64::MAX, f64::MIN], |[lo, hi], [a, b]| {
            [lo.min(a), hi.max(b)]
        })
    }

    /// The middle of its hind soles from the middle of its barrel, in its lengths.
    fn hind(&self) -> DVec3 {
        let of = |k: usize| self.legs[k].reaches(k)[1];
        // The lower of the two bears it.
        let [a, b] = [2, 3].map(|k| self.turn() * of(k));
        let share = ease(0.5 + (b.y - a.y) / 0.06);
        b.lerp(a, share)
    }
}

/// What one hippo does for a while.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Move {
    /// Once round a loop of its own in slow bounds, legs flung out.
    Bounds,
    /// Up on one hind leg, and round and round on it.
    Pirouette,
    /// Off the bed and right over, to one side and then to the other.
    Rolls,
    /// Up on its hind legs, it sways and waves.
    Sway,
    /// One leg flung up behind, the fore legs held out, and slowly round.
    Arabesque,
    /// It stretches its fore legs out and goes down on them.
    Bow,
    /// It bounces from foot to foot, its rump going one way and its head the other.
    Shimmy,
    /// It springs up and turns right round in the water.
    Twirl,
}

const MOVES: [Move; 8] = [
    Move::Bounds,
    Move::Pirouette,
    Move::Rolls,
    Move::Sway,
    Move::Arabesque,
    Move::Bow,
    Move::Shimmy,
    Move::Twirl,
];

/// How long (s) a move takes on average, and how much of that its beginning may be late by.
const MOVE_S: f64 = 12.0;
const LATE: f64 = 0.45;
/// The first part of a move, in which the hippo turns to face the way it will.
const TURNS: f64 = 0.15;
/// How far (radians) either way of its usual heading it faces.
const FACES: f64 = 1.0;
/// How often a hippo does the move it likes best rather than any.
const FAVOURITE: f64 = 0.25;
/// How far (in lengths) apart the hippos' patches are, and how far round the middle of its patch
/// one reaches.
const APART: f64 = 1.5;
const ROUND: f64 = 0.65;
/// How wide (in lengths, its radius) the loop is that it bounds round.
const LOOP: f64 = 0.3;
/// How long (s) a bound takes, as Coughlin and Fish (2009) saw.
const BOUND_S: f64 = 2.8;

/// What a hippo does at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Doing {
    what: Move,
    /// How far through it is (0 to 1), once it has turned the way it will face.
    u: f64,
    /// How long (s) that takes.
    long_s: f64,
    /// How much (0 to 1) it has turned, and the yaws (radians) it turns from and to.
    turned: f64,
    faces: [f64; 2],
    /// Whether it does it the other way about.
    mirrored: bool,
}

impl Doing {
    /// How often something that takes about `every_s` is done in this move.
    fn times(&self, every_s: f64) -> f64 {
        (self.long_s / every_s).round().max(1.0)
    }
}

/// How high (radians) a hippo rears that has all the water it wants.
const UPRIGHT: f64 = 1.25;
/// How high (in lengths) it springs with room to.
const SPRING: f64 = 0.3;

fn bounds(now: &Doing, me: &Member) -> Hold {
    let full = swell(now.u, 0.08);
    let beat = TAU * now.times(BOUND_S) * now.u;
    let hop = full * 0.5 * (1.0 - beat.cos());
    let leg = |swing: f64, out: f64| Leg {
        swing: swing * hop,
        bend: -0.35 * hop,
        out: out * hop,
    };
    Hold {
        pitch: 0.3 * full * beat.sin() * (me.springs_m / (SPRING * me.long_m)),
        lift_m: 0.7 * me.springs_m * hop,
        legs: [
            leg(1.35, 0.35),
            leg(1.05, 0.5),
            leg(-1.15, 0.3),
            leg(-1.4, 0.45),
        ],
        head: [0.0, 0.25 * hop],
        ..Hold::default()
    }
}

/// How far (0 to 1) round its loop a hippo is: each bound goes fastest in mid-spring.
fn round_loop(now: &Doing) -> f64 {
    let bounds = now.times(BOUND_S);
    let b = bounds * now.u;
    (b - 0.13 * (TAU * b).sin()) / bounds
}

/// Reared up `up` of the way (0 to 1), its hind legs under it.
fn reared(up: f64, me: &Member) -> Hold {
    let pitch = up * me.rears;
    let hind = Leg {
        swing: -pitch,
        ..Leg::default()
    };
    Hold {
        pitch,
        legs: [Leg::default(), Leg::default(), hind, hind],
        // It looks about it, not at the sky.
        head: [0.0, -0.6 * pitch],
        on_hind: 1.0,
        ..Hold::default()
    }
}

fn pirouette(now: &Doing, me: &Member) -> Hold {
    let u = now.u;
    let up = swell(u, 0.2);
    let mut hold = reared(up, me);
    hold.spin = now.times(4.2) * TAU * ease((u - 0.08) / 0.84);
    // The fore legs over its head, one hind foot drawn up to the other knee.
    let arm = |more: f64| Leg {
        swing: (1.15 + more) * up,
        bend: 0.35 * up,
        out: 0.35 * up,
    };
    hold.legs[0] = arm(0.15);
    hold.legs[1] = arm(-0.1);
    hold.legs[3].swing += 1.15 * up;
    hold.legs[3].bend = -1.7 * up;
    hold.legs[3].out = 0.35 * up;
    hold
}

fn rolls(now: &Doing, me: &Member) -> Hold {
    let over = now.times(4.6) * now.u;
    let v = (over.fract() / 0.85).min(1.0);
    let way = if over % 2.0 < 1.0 { 1.0 } else { -1.0 };
    let up = (PI * v).sin().powi(2);
    let leg = |swing: f64| Leg {
        swing: swing * up,
        bend: -0.2 * up,
        out: 0.75 * up,
    };
    Hold {
        roll: way * TAU * ease(v),
        lift_m: me.springs_m * up,
        legs: [leg(0.7), leg(0.7), leg(-0.7), leg(-0.7)],
        head: [0.0, 0.2 * up],
        ..Hold::default()
    }
}

fn sway(now: &Doing, me: &Member) -> Hold {
    let up = swell(now.u, 0.2);
    let part = TAU * now.times(2.4 + 1.6 * me.own) * now.u;
    let beat = part.sin();
    let mut hold = reared(up, me);
    hold.lean = 0.2 * up * beat;
    hold.roll = 0.2 * up * (part + 0.8).sin();
    let arm = |side: f64| Leg {
        swing: (1.0 + 0.45 * side * beat) * up,
        bend: (0.2 + 0.25 * side * beat) * up,
        out: (0.5 - 0.3 * side * beat) * up,
    };
    hold.legs[0] = arm(1.0);
    hold.legs[1] = arm(-1.0);
    hold.head[0] = 0.25 * up * beat;
    hold
}

fn arabesque(now: &Doing, me: &Member) -> Hold {
    let u = now.u;
    let up = swell(u, 0.22);
    // A little of the rearing it could do, so it clears the bed.
    let pitch = up * me.rears.min(0.35);
    let leg = |swing: f64, bend: f64, out: f64| Leg {
        swing: swing * up,
        bend: bend * up,
        out: out * up,
    };
    let mut legs = [
        leg(1.5, 0.15, 0.1),
        leg(1.0, 0.2, 0.75),
        Leg::default(),
        leg(-1.95, 0.25, 0.05),
    ];
    legs[2].swing = -pitch;
    Hold {
        spin: TAU * ease((u - 0.12) / 0.76),
        pitch,
        legs,
        head: [0.0, 0.3 * up],
        on_hind: 1.0,
        ..Hold::default()
    }
}

fn bow(now: &Doing) -> Hold {
    let down = (PI * now.times(4.5) * now.u).sin().powi(2);
    let fore = Leg {
        swing: 0.95 * down,
        bend: 0.1 * down,
        out: 0.15 * down,
    };
    let hind = Leg {
        swing: 0.18 * down,
        ..Leg::default()
    };
    Hold {
        pitch: -0.18 * down,
        legs: [fore, fore, hind, hind],
        head: [0.0, -0.15 * down],
        gape: 0.9 * (PI * now.u).sin().powi(8),
        ..Hold::default()
    }
}

fn shimmy(now: &Doing, me: &Member) -> Hold {
    let up = swell(now.u, 0.12);
    let beat = TAU * now.times(1.7 + 0.8 * me.own) * now.u;
    let side = up * beat.sin();
    // Off its feet as it swings across, the ones on the far side first.
    let hop = up * beat.cos().powi(2);
    let leg = |side: f64, fore: f64| Leg {
        swing: 0.3 * fore * hop + 0.25 * side,
        bend: -0.5 * hop,
        out: 0.2 * hop,
    };
    Hold {
        spin: 0.16 * side,
        roll: 0.16 * side,
        lift_m: (0.05 * me.long_m).min(me.springs_m) * hop,
        legs: [
            leg(side, 1.0),
            leg(-side, 1.0),
            leg(-side, -1.0),
            leg(side, -1.0),
        ],
        head: [-0.55 * side, 0.15 * up + 0.1 * hop],
        ..Hold::default()
    }
}

fn twirl(now: &Doing, me: &Member) -> Hold {
    let spring = now.times(3.8) * now.u;
    let v = ((spring.fract() - 0.08) / 0.84).clamp(0.0, 1.0);
    let up = (PI * v).sin().powi(2);
    let leg = |swing: f64, out: f64| Leg {
        swing: swing * up,
        bend: -0.3 * up,
        out: out * up,
    };
    Hold {
        spin: TAU * ease(v),
        lean: 0.18 * up,
        pitch: 0.25 * up * (me.springs_m / (SPRING * me.long_m)),
        lift_m: 0.75 * me.springs_m * up,
        legs: [leg(1.2, 0.7), leg(0.8, 0.8), leg(-0.7, 0.7), leg(-1.1, 0.6)],
        head: [0.4 * up, 0.2 * up],
        ..Hold::default()
    }
}

/// On its toes for a moment, `turned` of the way (0 to 1) to where it will face.
fn turning(turned: f64, me: &Member) -> Hold {
    let up = (PI * turned).sin();
    let leg = |swing: f64| Leg {
        swing: swing * up,
        bend: -0.35 * up,
        out: 0.1 * up,
    };
    Hold {
        lift_m: (0.05 * me.long_m).min(me.springs_m) * up,
        legs: [leg(0.35), leg(0.1), leg(-0.1), leg(0.2)],
        ..Hold::default()
    }
}

impl Member {
    fn new(long_m: f64, own: f64, depth_m: f64) -> Self {
        let mut me = Self {
            long_m,
            own,
            rears: UPRIGHT,
            springs_m: 0.0,
            patch: DVec2::ZERO,
        };
        let has = (depth_m - UNDER_M) / long_m;
        let tall = |rears: f64| {
            let me = Self { rears, ..me };
            let at = |what: Move| Doing {
                what,
                u: 0.5,
                long_s: MOVE_S,
                turned: 1.0,
                faces: [0.0; 2],
                mirrored: false,
            };
            [Move::Pirouette, Move::Sway, Move::Arabesque]
                .map(|what| me.held(&at(what)))
                .iter()
                .map(|hold| hold.reach())
                .fold(0.0, |most: f64, [low, high]| most.max(high - low))
        };
        if tall(UPRIGHT) > has {
            let (mut low, mut high) = (0.0, UPRIGHT);
            for _ in 0..16 {
                let middle = 0.5 * (low + high);
                if tall(middle) > has {
                    high = middle;
                } else {
                    low = middle;
                }
            }
            me.rears = low;
        }
        // One that rolls or bounds takes up a little over half its length.
        me.springs_m = ((has - 0.52) * long_m).clamp(0.0, SPRING * long_m);
        me
    }

    /// How it holds itself.
    fn held(&self, now: &Doing) -> Hold {
        if now.turned < 1.0 {
            return turning(now.turned, self);
        }
        let hold = match now.what {
            Move::Bounds => bounds(now, self),
            Move::Pirouette => pirouette(now, self),
            Move::Rolls => rolls(now, self),
            Move::Sway => sway(now, self),
            Move::Arabesque => arabesque(now, self),
            Move::Bow => bow(now),
            Move::Shimmy => shimmy(now, self),
            Move::Twirl => twirl(now, self),
        };
        if now.mirrored { hold.mirrored() } else { hold }
    }
}

/// How long (s) a hippo takes from one dip to the next, and how long it stays under.
const DIP_S: f64 = 47.0;
const UNDER_S: f64 = 9.0;
/// And from one yawn to the next.
const YAWN_S: f64 = 61.0;
/// How far (in lengths) the middle of its barrel is under the surface as it lies there, its back
/// just out, and how much farther as it dips.
const LIES: f64 = 0.112;
const DIPS: f64 = 0.17;

impl Pod {
    /// How far (m) from its home the pod reaches.
    pub fn reach_m(&self) -> f64 {
        let long_m = f64::from(self.kind.length_m());
        let grown = self.members.len() - usize::from(self.members.len() >= WITH_CALF);
        room_m(grown, long_m) + ROUND * long_m
    }

    /// What the hippo `i` does at `t` (s): moves of its own choosing, one after another.
    fn doing(&self, i: usize, t: f64) -> Doing {
        let mine = self.seed ^ (i as u32 + 1).wrapping_mul(0x9e37_79b1);
        let part = t / MOVE_S + 100.0 * unit(mine, 0);
        let chance = |n: i64, k: u32| unit(mine ^ (n as u32).wrapping_mul(0x85eb_ca6b), k);
        let begins = |n: i64| n as f64 + LATE * chance(n, 1);
        let mut n = part.floor() as i64;
        if part < begins(n) {
            n -= 1;
        }
        let any = |chance: f64| MOVES[(chance * 0.999 * MOVES.len() as f64) as usize];
        let what = if chance(n, 2) < FAVOURITE {
            any(unit(mine, 3))
        } else {
            any(chance(n, 4))
        };
        let faces = |n: i64| TAU * unit(mine, 5) + FACES * (2.0 * chance(n, 6) - 1.0);
        let lasts = begins(n + 1) - begins(n);
        let gone = (part - begins(n)) / lasts;
        Doing {
            what,
            u: ((gone - TURNS) / (1.0 - TURNS)).clamp(0.0, 1.0),
            long_s: lasts * (1.0 - TURNS) * MOVE_S,
            turned: ease(gone / TURNS),
            faces: [faces(n - 1), faces(n)],
            mirrored: chance(n, 7) < 0.5,
        }
    }

    /// How the hippo `i` lies in the water at `t` (s), for one who looks from above.
    pub fn rests(&self, i: usize, t: f64) -> Pose {
        let me = &self.members[i];
        let long_m = f64::from(self.kind.length_m());
        let (a, b) = (unit(self.seed, 7), me.own * TAU);
        // Side by side, their heads much the same way: seeds in a sunflower, drawn out.
        let spot = DVec2::from_angle(2.399_963 * i as f64 + 1.0) * (i as f64 + 0.3).sqrt();
        let drift = DVec2::new((0.09 * t + b).sin(), (0.07 * t + 2.0 * b).cos()) * 0.03;
        let along = DVec2::from_angle(TAU * a);
        let place = along * (spot.x * 0.95 + drift.x) + along.perp() * (spot.y * 0.42 + drift.y);
        let part = |every: f64, k: u32| (t / every + unit(self.seed ^ i as u32, k)).rem_euclid(1.0);
        let dip = part(DIP_S, 60) * DIP_S;
        let down = ease(dip / 1.6) * (1.0 - ease((dip - UNDER_S) / 1.6));
        let yawn = (part(YAWN_S, 61) * YAWN_S / 5.0).min(1.0);
        let yawn = (PI * yawn).sin().powi(2) * (1.0 - down);
        let bob = 0.004 * (1.1 * t + b).sin();
        let under = (LIES + DIPS * down + bob - 0.02 * yawn) * me.long_m;
        let paddle = 0.2 * (0.7 * t + b).sin();
        let leg = |s: f64| Leg {
            swing: s * paddle,
            bend: -0.4,
            out: 0.1,
        };
        Pose {
            at: self.home + DVec3::new(place.x * long_m, -under, place.y * long_m),
            turn: DQuat::from_rotation_y(-TAU * a + 0.5 * (me.own - 0.5))
                * DQuat::from_rotation_x(0.02 * (0.9 * t + b).sin()),
            legs: [leg(1.0), leg(-1.0), leg(-1.0), leg(1.0)],
            head: [
                0.35 * (0.21 * t + b).sin().powi(3) * (1.0 - yawn),
                0.13 + 0.5 * yawn - 0.1 * down,
            ],
            gape: 1.25 * yawn,
        }
    }

    /// How the hippo `i` dances at `t` (s) on the `bed`, whose height (m) that tells.
    pub fn dances(&self, i: usize, t: f64, bed: impl Fn(DVec2) -> Option<f64>) -> Pose {
        let me = &self.members[i];
        let now = self.doing(i, t);
        let hold = me.held(&now);
        let [from, to] = now.faces;
        let mut yaw = from + (to - from) * now.turned;
        let mut stand = me.patch;
        if now.what == Move::Bounds {
            // Round by the side that the middle of the pool is on.
            let left = DVec2::new(-to.sin(), -to.cos());
            let way = if left.dot(me.patch) < 0.0 { 1.0 } else { -1.0 };
            let start = yaw;
            yaw += way * TAU * round_loop(&now);
            let gone = DVec2::new(yaw.sin() - start.sin(), yaw.cos() - start.cos());
            stand += way * LOOP * me.long_m * gone;
        }
        let heading = DQuat::from_rotation_y(yaw);
        let turn = heading * hold.turn();
        // Its hind feet stay where they were before it reared.
        let feet = Hold::default().hind();
        let kept = (heading * feet - heading * hold.hind()) * hold.on_hind * me.long_m;
        let at = DVec2::new(
            self.home.x + stand.x + kept.x,
            self.home.z + stand.y + kept.z,
        );
        let bed_m = bed(at).unwrap_or(self.home.y - self.depth_m);
        let [low, _] = hold.reach();
        Pose {
            at: DVec3::new(at.x, bed_m - low * me.long_m + hold.lift_m, at.y),
            turn,
            legs: hold.legs,
            head: hold.head,
            gape: hold.gape,
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy_math::Vec3Swizzles;

    use super::*;
    use crate::deep_time::YearsBp;
    use crate::region::biome::BiomeClass;
    use crate::vegetation::continent::continent_of_present;

    fn spot(lat: f64, lon: f64, age: YearsBp) -> Spot {
        Spot {
            age,
            continent: continent_of_present(lat, lon),
            lat,
            lon,
            biome: BiomeClass::MonsoonSavanna,
            elevation: 600.0,
        }
    }

    const LUANGWA: [f64; 2] = [-13.1, 31.8];
    const LEVEL_M: f64 = 500.0;

    /// The pods along a river `deep_m` deep and `half_m` wide either way, that runs along x.
    fn on_river(deep_m: f64, half_m: f64, at: [f64; 2]) -> Vec<Pod> {
        let wet = |p: DVec2| {
            (p.y.rem_euclid(TILE_M) - 100.0)
                .abs()
                .le(&half_m)
                .then_some(Wet {
                    water: Water::River {
                        half_width_m: half_m,
                    },
                    level_m: LEVEL_M,
                    depth_m: deep_m,
                })
        };
        let land = Land {
            spot: &|_| spot(at[0], at[1], YearsBp(0.0)),
            water: &wet,
        };
        let tiles = (-6..6).flat_map(|x| (-6..6).map(move |y| IVec2::new(x, y)));
        tiles.filter_map(|tile| super::pod(tile, &land)).collect()
    }

    /// How far below and above the middle of its barrel `pose` reaches (m).
    fn reach(pose: &Pose, long_m: f64) -> [f64; 2] {
        // All of its turn is in its spin, whatever that is.
        let up = pose.turn.inverse() * DVec3::Y;
        let head = DQuat::from_rotation_y(pose.head[0]) * DQuat::from_rotation_z(pose.head[1]);
        let barrel = (pose.turn * frame::BARREL).y;
        let half = (up * frame::BARREL_HALF).length();
        let head = (pose.turn * (frame::NECK + head * frame::HEAD)).y;
        let soles = (0..4).map(|k| (pose.turn * pose.legs[k].reaches(k)[1]).y);
        let low = soles.clone().fold(barrel - half, f64::min);
        let high = soles.fold(barrel + half, f64::max);
        [
            low.min(head - frame::HEAD_HALF) * long_m,
            high.max(head + frame::HEAD_HALF) * long_m,
        ]
    }

    /// Long enough for each to do every move.
    const WHILE_S: f64 = 40.0 * MOVE_S;

    #[test]
    fn they_live_in_africas_rivers_and_lakes_and_lived_farther_out() {
        let at = |lat, lon, age: YearsBp| kinds_at(spot(lat, lon, age));
        let year = YearsBp::of_year;
        let lives = |lat, lon, age| at(lat, lon, age) == [Hippo::Common];
        // The Luangwa, Lake Edward, the Niger, the Okavango, the Kruger's rivers, St Lucia.
        for (lat, lon) in [
            (-13.1, 31.8),
            (-0.3, 29.6),
            (11.9, 3.0),
            (-19.0, 23.0),
            (-24.9, 31.7),
            (-28.2, 32.4),
        ] {
            assert!(lives(lat, lon, year(2025)), "{lat} {lon}");
            assert!(lives(lat, lon, YearsBp(1e5)), "{lat} {lon}");
        }
        // Egypt until 1816, the Berg River until 1869, the Sharon until the Iron Age.
        assert!(lives(30.0, 31.2, year(1776)) && !lives(30.0, 31.2, year(1820)));
        assert!(lives(-32.9, 18.2, year(1857)) && !lives(-32.9, 18.2, year(1900)));
        assert!(lives(32.3, 34.9, YearsBp(3_000.0)) && !lives(32.3, 34.9, YearsBp(2_000.0)));
        // The green Sahara's lakes, and the Magdalena since a zoo let four go.
        assert!(lives(20.0, 5.0, YearsBp(8_000.0)) && !lives(20.0, 5.0, YearsBp(1_000.0)));
        assert!(!lives(6.0, -74.6, year(1974)) && lives(6.0, -74.6, year(2025)));
        // Madagascar's own.
        assert_eq!(at(-20.0, 45.0, YearsBp(2_000.0)), [Hippo::Malagasy]);
        assert!(at(-20.0, 45.0, YearsBp(500.0)).is_empty());
        for (lat, lon) in [(51.5, 0.0), (40.7, -74.0), (-3.0, -60.0), (24.0, 80.0)] {
            assert!(at(lat, lon, YearsBp(0.0)).is_empty(), "{lat} {lon}");
        }
    }

    #[test]
    fn a_pod_keeps_to_a_pool_with_room_for_it() {
        let pods = on_river(4.5, 25.0, LUANGWA);
        assert!((25..100).contains(&pods.len()), "{}", pods.len());
        for pod in &pods {
            let across = pod.home.z.rem_euclid(TILE_M) - 100.0;
            assert!(across.abs() + pod.reach_m() <= 25.0 + 1e-6);
            assert!((3..=8).contains(&pod.members.len()));
            let calves = pod.members.iter().filter(|m| m.long_m < 2.5).count();
            assert_eq!(calves, usize::from(pod.members.len() >= WITH_CALF));
        }
        // Small cows in the shallows.
        let small = on_river(1.65, 25.0, LUANGWA);
        assert!(small.len() > 20, "{}", small.len());
        let grown = small
            .iter()
            .flat_map(|pod| &pod.members[..pod.members.len().min(WITH_CALF - 1)]);
        assert!(grown.into_iter().all(|m| (2.5..3.1).contains(&m.long_m)));
        // A brook, a puddle, an abyss, and a river of France.
        assert!(on_river(4.5, 5.0, LUANGWA).is_empty());
        assert!(on_river(1.0, 25.0, LUANGWA).is_empty());
        assert!(on_river(12.0, 25.0, LUANGWA).is_empty());
        assert!(on_river(4.5, 25.0, [47.0, 2.0]).is_empty());
    }

    #[test]
    fn a_lake_that_falls_off_gently_has_pods_along_its_shore() {
        // The shore at z = 0, and a metre more water every 40 m out.
        let wet = |p: DVec2| {
            (p.y > 0.0).then_some(Wet {
                water: Water::Lake,
                level_m: LEVEL_M,
                depth_m: p.y / 40.0,
            })
        };
        let land = Land {
            spot: &|_| spot(LUANGWA[0], LUANGWA[1], YearsBp(0.0)),
            water: &wet,
        };
        let tiles = (0..40).flat_map(|x| (0..6).map(move |y| IVec2::new(x, y)));
        let pods: Vec<Pod> = tiles.filter_map(|tile| super::pod(tile, &land)).collect();
        assert!(pods.len() > 15, "{}", pods.len());
        assert!(pods.iter().all(|pod| pod.home.z <= 200.0));
    }

    #[test]
    fn at_rest_their_backs_and_eyes_are_out_of_the_water_and_none_lies_on_another() {
        for pod in on_river(2.4, 30.0, LUANGWA).iter().take(12) {
            let (mut out, mut under, mut yawns) = (0, 0, 0);
            for t in (0..400).map(|k| f64::from(k) * 0.7) {
                let poses: Vec<Pose> = (0..pod.members.len()).map(|i| pod.rests(i, t)).collect();
                for (i, (me, pose)) in pod.members.iter().zip(&poses).enumerate() {
                    let [low, high] = reach(pose, me.long_m);
                    let top = pose.at.y + high - LEVEL_M;
                    assert!(top < 0.75, "{top} m of it is out");
                    assert!(pose.at.y + low > LEVEL_M - 2.4, "it stands in the bed");
                    out += u32::from(top > 0.06);
                    under += u32::from(top < -0.05);
                    yawns += u32::from(pose.gape > 1.0);
                    for other in &poses[..i] {
                        let off = pose.turn.inverse() * (other.at - pose.at) / 3.6;
                        assert!(off.x.abs() > 0.6 || off.z.abs() > 0.25, "{off}");
                    }
                }
            }
            assert!(
                out > 2 * under && under > 0 && yawns > 0,
                "{out} {under} {yawns}"
            );
        }
    }

    #[test]
    fn a_dancers_feet_are_on_the_bed_and_it_never_breaks_the_surface() {
        for deep_m in [1.65, 2.1, 2.8, 3.6, 5.5] {
            let bed = |p: DVec2| Some(LEVEL_M - deep_m - 0.2 * (0.1 * p.x).sin().powi(2));
            for pod in on_river(deep_m, 30.0, LUANGWA).iter().take(4) {
                for (i, me) in pod.members.iter().enumerate() {
                    let mut stood = 0;
                    for k in 0..3_000 {
                        let t = WHILE_S * f64::from(k) / 3_000.0;
                        let pose = pod.dances(i, t, bed);
                        let [low, high] = reach(&pose, me.long_m);
                        let floor = bed(DVec2::new(pose.at.x, pose.at.z)).unwrap();
                        let off = pose.at.y + low - floor;
                        assert!(off > -1e-6, "{off} m into the bed at {t} s");
                        stood += u32::from(off < 0.02);
                        let under = LEVEL_M - pose.at.y - high;
                        assert!(
                            under > 0.05,
                            "{:?}: {under} m under, {deep_m} m deep",
                            pod.doing(i, t)
                        );
                    }
                    assert!(stood > 1_000, "{stood}");
                }
            }
        }
    }

    #[test]
    fn in_deep_water_they_rear_up_spring_and_roll_over() {
        let pod = on_river(5.5, 30.0, LUANGWA).remove(0);
        let bed = |_: DVec2| Some(LEVEL_M - 5.5);
        let (mut upright, mut upside, mut highest) = (0.0_f64, 1.0_f64, 0.0_f64);
        let still = LEVEL_M - 5.5 + frame::STANDS * pod.members[0].long_m;
        for k in 0..8_000 {
            let pose = pod.dances(0, WHILE_S * f64::from(k) / 8_000.0, bed);
            upright = upright.max((pose.turn * DVec3::X).y);
            upside = upside.min((pose.turn * DVec3::Y).y);
            highest = highest.max(pose.at.y - still);
        }
        assert!(
            upright > 0.75 && upside < -0.95 && highest > 0.7,
            "{upright} {upside} {highest}"
        );
        // In the shallows they do what they can.
        assert!(pod.members[0].rears > Member::new(3.6, 0.5, 2.6).rears);
    }

    #[test]
    fn the_dance_has_no_jumps_and_nobody_treads_on_anybody() {
        let mut pods = on_river(4.5, 30.0, LUANGWA);
        pods.sort_by_key(|pod| pod.members.len());
        for pod in [&pods[0], &pods[pods.len() - 1]] {
            let bed = |_: DVec2| Some(LEVEL_M - 4.5);
            let step = 1.0 / 60.0;
            let all = |t: f64| -> Vec<Pose> {
                (0..pod.members.len())
                    .map(|i| pod.dances(i, t, bed))
                    .collect()
            };
            let mut last = all(0.0);
            for k in 1..=(WHILE_S / step) as u32 {
                let t = f64::from(k) * step;
                let now = all(t);
                for (i, (a, b)) in last.iter().zip(&now).enumerate() {
                    let what = pod.doing(i, t);
                    let mps = a.at.distance(b.at) / step;
                    assert!(mps < 3.0, "{what:?}: {mps} m/s");
                    let turned = a.turn.angle_between(b.turn) / step;
                    assert!(turned < 4.5, "{what:?}: {turned} rad/s");
                    for (x, y) in a.legs.iter().zip(&b.legs) {
                        let bent = (x.swing - y.swing).abs().max((x.bend - y.bend).abs());
                        assert!(bent < 5.0 * step, "{what:?}: {bent}");
                    }
                    for (j, other) in now[..i].iter().enumerate() {
                        let mine = pod.members[i].long_m;
                        let apart = (other.at - b.at).with_y(0.0).length();
                        assert!(
                            apart > 0.5 * mine,
                            "{what:?}: {i} and {j} are {apart} m apart"
                        );
                    }
                }
                last = now;
            }
        }
    }

    #[test]
    fn each_dances_by_itself_and_makes_it_up_as_it_goes() {
        for pod in on_river(4.5, 30.0, LUANGWA).iter().take(12) {
            let count = pod.members.len();
            let (mut alike, mut pairs) = (0, 0);
            for k in 0..4_000 {
                let t = WHILE_S * f64::from(k) / 4_000.0;
                let now: Vec<Doing> = (0..count).map(|i| pod.doing(i, t)).collect();
                for (i, a) in now.iter().enumerate() {
                    for b in &now[..i] {
                        pairs += 1;
                        alike += u32::from(a.what == b.what && (a.u - b.u).abs() < 0.1);
                    }
                }
            }
            assert!(alike * 12 < pairs, "{alike} of {pairs}");
            for i in 0..count {
                let moves: Vec<Doing> = (0..100)
                    .map(|k| pod.doing(i, f64::from(k) * MOVE_S))
                    .collect();
                for what in MOVES {
                    assert!(moves.iter().any(|m| m.what == what), "{i} never {what:?}");
                }
                let longs = moves.iter().map(|m| m.long_s);
                let short = longs.clone().fold(f64::MAX, f64::min);
                let long = longs.fold(0.0, f64::max);
                assert!(short < 9.0 && long > 12.0, "{short} {long}");
            }
        }
    }

    #[test]
    fn they_bound_the_way_they_face_and_come_back_to_their_own_patch() {
        let pod = on_river(4.5, 30.0, LUANGWA).remove(0);
        let bed = |_: DVec2| Some(LEVEL_M - 4.5);
        let mut bounded = 0;
        for k in 0..4_000 {
            let t = WHILE_S * f64::from(k) / 4_000.0;
            let pose = pod.dances(0, t, bed);
            let off = pose.at.xz() - pod.home.xz() - pod.members[0].patch;
            assert!(off.length() < 0.75 * 3.6, "{off} from its patch");
            let now = pod.doing(0, t);
            if now.what == Move::Bounds && (0.1..0.85).contains(&now.u) {
                bounded += 1;
                let ahead = (pose.turn * DVec3::X).xz().normalize();
                let went = pod.dances(0, t + 0.1, bed).at.xz() - pose.at.xz();
                assert!(went.normalize().dot(ahead) > 0.8, "{now:?}");
            }
        }
        assert!(bounded > 50, "{bounded}");
    }
}
