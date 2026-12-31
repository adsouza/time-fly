//! Going under the water and coming back up (nymph mode): when a dive starts and ends, how the
//! nymph swims, and how the water dims and hides what is in it. Pure rules; the shell gathers the
//! water under the fly ([`Column`]) and draws the result.
//!
//! **The change of worlds** ([`Dive`]) is covered, as the globe-to-region dive is: froth closes
//! over the view for [`COVER_S`], the worlds swap in the frame it is opaque, and it clears over
//! [`CLEAR_S`]. A dive starts once the player has asked to descend for [`DIVE_HOLD_S`] while
//! hovering on the water, so skimming a lake never dives by accident. The nymph comes up once it
//! has pushed at the surface for [`SURFACE_HOLD_S`].
//!
//! **Swimming** ([`swim`]) is slow, in strokes: a push, then a glide ([`stroke_push`]). The nymph
//! stays between the bed and the surface of the water it is in. Dry ground, water too shallow to
//! swim in and a sudden change of level (a dam, a waterfall) are walls: it slides along them and
//! can never leave the water sideways. A shore is the way out: a nymph that swims on into a beach
//! or a bank ([`bar_ahead`]) comes up as if it had pushed at the surface.
//! A river carries it along ([`carry`]), a fast one faster than it can swim; along the bed, where
//! the water runs slower, it always makes way against it.
//! The waves on a shore draw its water down and back: the shell offers for swimming only water that
//! stays deep enough at their lowest, so the nymph is never under where the bed lies bare.

use bevy_math::{DVec2, DVec3, Vec3Swizzles};

use super::obstacles::{CONTACT_SLOP_M, Obstacle};

/// The player asks to descend this long (s), hovering on the water, before the fly dives.
pub const DIVE_HOLD_S: f64 = 0.5;
/// The nymph pushes at the surface this long (s) before it comes out.
pub const SURFACE_HOLD_S: f64 = 0.3;
/// The froth closes over the view in this long (s)...
pub const COVER_S: f64 = 0.4;
/// ...and clears in this long.
pub const CLEAR_S: f64 = 0.7;

/// The shallowest water (m) the fly dives into. It was 1.5 m until the owner's shot of
/// 2026-12-24: over a shelf the sea had just flooded, 0.58 m deep, a held descent did nothing and
/// nothing said why.
pub const DIVE_MIN_DEPTH_M: f64 = 0.5;
/// The shallowest the nymph swims in.
pub const SWIM_MIN_DEPTH_M: f64 = 0.35;
/// Water this deep (m) or deeper has room all round the nymph: it is put into such water after a
/// journey through time, if there is any.
pub const ROOMY_DEPTH_M: f64 = 1.5;
/// Water thinner than this (m) is wet ground, which nobody takes for something to dive into.
const WADING_DEPTH_M: f64 = 0.05;
/// The deepest the nymph goes below the surface (m), the light almost gone.
pub const MAX_DEPTH_M: f64 = 50.0;
/// The nymph's height over the bed (m) at its lowest...
pub const BED_CLEARANCE_M: f64 = 0.3;
/// ...and its depth at its highest, both where the water leaves room ([`Column::tightness`]).
pub const SURFACE_CLEARANCE_M: f64 = 0.25;
/// In water shallower than this (m) the nymph and its camera keep nearer the bed and the surface...
const TIGHT_DEPTH_M: f64 = 1.0;
/// ...down to this share of their usual clearances.
pub const TIGHTEST: f64 = 0.4;
/// Its radius (m) against hulls, piers and rocks.
pub const NYMPH_RADIUS_M: f64 = 0.08;
/// A change of water level steeper than this over one substep (m) is a fall or a dam: a wall.
pub const LEVEL_STEP_M: f64 = 0.4;
/// Water that drops this steeply (m per m) pours over a brink: a wall too, however slowly a river
/// carries the nymph up to it.
const POURS: f64 = 0.5;

/// The nymph's speed (m/s) at a control's 1×, averaged over a stroke...
pub const SWIM_MPS: f64 = 1.2;
/// ...and the largest multiple that still swims any faster.
pub const SWIM_MAX_MULTIPLE: f64 = 2.5;
/// A push and its glide take this long (s).
pub const STROKE_S: f64 = 1.1;
/// The share of a stroke that is the push...
const PUSH_SHARE: f64 = 0.18;
/// ...and the speed left at the end of the glide, over the push's peak.
const GLIDE_END: f64 = 0.2;
/// The time constant (s) with which the water takes the nymph's speed to what it swims at.
pub const SWIM_EASE_S: f64 = 0.22;
/// The longest substep (m): short enough that a thin pier or bank is never stepped through.
pub const SWIM_SUBSTEP_M: f64 = 0.1;
/// A river too slow to have a pace of its own told runs at this speed (m/s).
pub const DRIFT_MPS: f64 = 0.25;
/// The share of a river's speed left at the nymph's lowest over the bed, whose stones slow it...
const BED_CARRY: f64 = 0.35;
/// ...and how far (m) over that it is whole, or at the nymph's highest where that is less.
const SHELTER_M: f64 = 1.2;

/// Water is looked for ([`nearest_water`]) in rings this far (m) apart...
const SEEK_STEP_M: f64 = 25.0;
/// ...out to here (m), and farther out in rings apart by this share of the way past it.
const SEEK_FINE_M: f64 = 2_500.0;
const SEEK_COARSER: f64 = 0.04;
/// The nymph is put where it has this much room (m) round it, if there is any such place.
const SEEK_ROOM_M: f64 = 24.0;

/// The water at one point: its bed and its surface (m above sea level).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Column {
    pub bed_m: f64,
    pub level_m: f64,
}

impl Column {
    pub fn depth_m(&self) -> f64 {
        self.level_m - self.bed_m
    }

    /// Whether the fly may dive here.
    pub fn divable(&self) -> bool {
        self.depth_m() >= DIVE_MIN_DEPTH_M
    }

    /// Whether there is enough water here to take for something to dive into.
    pub fn wades(&self) -> bool {
        self.depth_m() >= WADING_DEPTH_M
    }

    /// Whether the nymph has room all round it here.
    pub fn roomy(&self) -> bool {
        self.depth_m() >= ROOMY_DEPTH_M
    }

    /// The share (0 to 1) of its clearances from the bed and the surface that the nymph keeps
    /// here: all of them but in shallow water, where they would leave it no room.
    pub fn tightness(&self) -> f64 {
        (self.depth_m() / TIGHT_DEPTH_M).clamp(TIGHTEST, 1.0)
    }

    /// Whether the nymph can be here at all.
    pub fn swimmable(&self) -> bool {
        self.depth_m() >= SWIM_MIN_DEPTH_M
    }

    /// The lowest the nymph swims here: over the bed, or at [`MAX_DEPTH_M`] in deeper water.
    pub fn floor_m(&self) -> f64 {
        (self.bed_m + BED_CLEARANCE_M * self.tightness()).max(self.level_m - MAX_DEPTH_M)
    }

    /// The highest it swims here: just under the surface.
    pub fn ceiling_m(&self) -> f64 {
        self.level_m - SURFACE_CLEARANCE_M * self.tightness()
    }
}

/// Which side of the surface the fly is on, and the change under way.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Dive {
    /// In the air; the descent has been asked for on the water for `held_s`.
    Dry { held_s: f64 },
    /// The froth closes, the worlds swap at [`COVER_S`], and it clears over the water below.
    GoingUnder { elapsed_s: f64 },
    /// Swimming; the nymph has pushed at the surface for `held_s`.
    Under { held_s: f64 },
    /// As [`Dive::GoingUnder`], the other way.
    ComingUp { elapsed_s: f64 },
}

impl Default for Dive {
    fn default() -> Self {
        Dive::Dry { held_s: 0.0 }
    }
}

/// What a frame knows when the dive steps.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct DiveInputs {
    pub dt_s: f64,
    /// The fly hovers right on water it may dive into and asks to descend.
    pub pressing_down: bool,
    /// The nymph is as high as it swims and asks to climb, or swims on into a shore.
    pub pressing_up: bool,
    /// Something only the air allows was asked for (the globe), or this water has no more room for
    /// the nymph: come up first.
    pub called_up: bool,
}

/// The worlds change this frame, under the opaque froth.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Swap {
    ToWater,
    ToAir,
}

impl Dive {
    /// The dive after a frame, and the swap that falls in it. A frame that would pass
    /// [`COVER_S`] stops there, so the swap is always drawn under opaque froth, however long
    /// the frame.
    pub fn step(self, i: &DiveInputs) -> (Dive, Option<Swap>) {
        let dt = if i.dt_s.is_finite() {
            i.dt_s.max(0.0)
        } else {
            0.0
        };
        // Letting go drains the hold as fast as it filled: a scroll wheel's gaps don't restart it.
        let hold = |held: f64, pressing: bool| {
            if pressing {
                held + dt
            } else {
                (held - dt).max(0.0)
            }
        };
        let cross = |elapsed: f64| {
            let next = elapsed + dt;
            if elapsed < COVER_S && next >= COVER_S {
                (COVER_S, true)
            } else {
                (next, false)
            }
        };
        match self {
            Dive::Dry { held_s } => match hold(held_s, i.pressing_down) {
                h if h >= DIVE_HOLD_S => (Dive::GoingUnder { elapsed_s: 0.0 }, None),
                held_s => (Dive::Dry { held_s }, None),
            },
            Dive::Under { held_s } => match hold(held_s, i.pressing_up) {
                h if h >= SURFACE_HOLD_S || i.called_up => {
                    (Dive::ComingUp { elapsed_s: 0.0 }, None)
                }
                held_s => (Dive::Under { held_s }, None),
            },
            Dive::GoingUnder { elapsed_s } => match cross(elapsed_s) {
                (_, true) => (Dive::GoingUnder { elapsed_s: COVER_S }, Some(Swap::ToWater)),
                (t, _) if t >= COVER_S + CLEAR_S => (Dive::Under { held_s: 0.0 }, None),
                (elapsed_s, _) => (Dive::GoingUnder { elapsed_s }, None),
            },
            Dive::ComingUp { elapsed_s } => match cross(elapsed_s) {
                (_, true) => (Dive::ComingUp { elapsed_s: COVER_S }, Some(Swap::ToAir)),
                (t, _) if t >= COVER_S + CLEAR_S => (Dive::default(), None),
                (elapsed_s, _) => (Dive::ComingUp { elapsed_s }, None),
            },
        }
    }

    /// Whether the world under the water is the one drawn.
    pub fn submerged(self) -> bool {
        match self {
            Dive::Dry { .. } => false,
            Dive::Under { .. } => true,
            Dive::GoingUnder { elapsed_s } => elapsed_s >= COVER_S,
            Dive::ComingUp { elapsed_s } => elapsed_s < COVER_S,
        }
    }

    /// Whether a change is under way.
    pub fn crossing(self) -> bool {
        matches!(self, Dive::GoingUnder { .. } | Dive::ComingUp { .. })
    }

    /// Whether the froth is still closing: the fly waits where it is for the swap.
    pub fn closing(self) -> bool {
        match self {
            Dive::GoingUnder { elapsed_s } | Dive::ComingUp { elapsed_s } => elapsed_s < COVER_S,
            _ => false,
        }
    }

    /// How far the dragonfly's wings are folded away, 0 to 1: they shrink back toward the
    /// nymph's pads as the froth closes, and spread again as it clears over the air.
    pub fn fold(self) -> f32 {
        let share = match self {
            Dive::Dry { .. } => 0.0,
            Dive::Under { .. } => 1.0,
            Dive::GoingUnder { elapsed_s } => elapsed_s / COVER_S,
            Dive::ComingUp { elapsed_s } => 1.0 - (elapsed_s - COVER_S) / CLEAR_S,
        };
        let s = share.clamp(0.0, 1.0);
        (s * s * (3.0 - 2.0 * s)) as f32
    }

    /// How much of the view the froth covers, 0 to 1 (opaque at the swap).
    pub fn froth(self) -> f32 {
        let (Dive::GoingUnder { elapsed_s: t } | Dive::ComingUp { elapsed_s: t }) = self else {
            return 0.0;
        };
        let share = if t <= COVER_S {
            t / COVER_S
        } else {
            1.0 - (t - COVER_S) / CLEAR_S
        };
        let s = share.clamp(0.0, 1.0);
        (s * s * (3.0 - 2.0 * s)) as f32
    }
}

/// The nymph's motion between frames.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Swim {
    /// Its speed through the water (region-local m/s).
    pub velocity_mps: DVec3,
    /// Where it is in its stroke (0 to 1).
    pub stroke: f64,
}

/// The push of a stroke at `phase` (0 to 1), over the stroke's average: a quick kick, then a
/// glide that dies away. It averages 1 and joins up with the next stroke.
pub fn stroke_push(phase: f64) -> f64 {
    let u = phase.rem_euclid(1.0);
    let raw = if u < PUSH_SHARE {
        let t = u / PUSH_SHARE;
        GLIDE_END + (1.0 - GLIDE_END) * t * t * (3.0 - 2.0 * t)
    } else {
        GLIDE_END.powf((u - PUSH_SHARE) / (1.0 - PUSH_SHARE))
    };
    let glide = (GLIDE_END - 1.0) / GLIDE_END.ln();
    let mean = PUSH_SHARE * 0.5 * (1.0 + GLIDE_END) + (1.0 - PUSH_SHARE) * glide;
    raw / mean
}

/// How far the nymph's legs are swept back along its sides at `phase` of a stroke (0 to 1): they
/// snap back with the push, trail through the glide and spread again for the next.
pub fn leg_sweep(phase: f64) -> f64 {
    let u = phase.rem_euclid(1.0);
    let ease = |t: f64| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    ease(u / PUSH_SHARE) * (1.0 - ease((u - 0.55) / 0.45))
}

/// The velocity (m/s) a stroke averages for the controls' multiples `m` (x right, y up, z back)
/// heading `yaw` (radians): as in the air, the level speed is the larger of the two level
/// multiples and the vertical one its own, each no more than [`SWIM_MAX_MULTIPLE`].
pub fn swim_wish(m: DVec3, yaw: f64) -> DVec3 {
    let finite = |v: f64| if v.is_finite() { v } else { 0.0 };
    let m = DVec3::new(finite(m.x), finite(m.y), finite(m.z));
    let (s, c) = yaw.sin_cos();
    let right = DVec2::new(c, -s);
    let back = DVec2::new(s, c);
    let level = (right * m.x + back * m.z).normalize_or_zero()
        * m.x.abs().max(m.z.abs()).min(SWIM_MAX_MULTIPLE);
    let up = m.y.clamp(-SWIM_MAX_MULTIPLE, SWIM_MAX_MULTIPLE);
    DVec3::new(level.x, up, level.y) * SWIM_MPS
}

/// The place nearest `from`, at most `limit_m` away, that `divable` tells the nymph can be in, or
/// one beside it with more water round it; `None` if there is none. Rivers are found within
/// [`SEEK_FINE_M`], only broad water farther out.
pub fn nearest_water(from: DVec2, limit_m: f64, divable: impl Fn(DVec2) -> bool) -> Option<DVec2> {
    let ring = |r: f64, step: f64| {
        let n = (std::f64::consts::TAU * r / step).ceil().max(1.0) as usize;
        (0..n)
            .map(move |k| from + DVec2::from_angle(std::f64::consts::TAU * k as f64 / n as f64) * r)
    };
    let mut r = 0.0;
    let found = loop {
        let step = SEEK_STEP_M.max((r - SEEK_FINE_M) * SEEK_COARSER);
        if let Some(p) = ring(r, step).find(|&p| divable(p)) {
            break p;
        }
        r += step;
        if r > limit_m {
            return None;
        }
    };
    // Off the shore: to where the water reaches farthest on every side.
    let room = |p: DVec2| {
        let mut m = 0.0;
        while m < SEEK_ROOM_M {
            let next = m + SEEK_ROOM_M / 6.0;
            let open = (0..8).all(|k| {
                let way = DVec2::from_angle(std::f64::consts::TAU * f64::from(k) / 8.0);
                divable(p + way * next)
            });
            if !open {
                break;
            }
            m = next;
        }
        m
    };
    let near = (0..=6).flat_map(|k| {
        (0..12).map(move |a| {
            let way = DVec2::from_angle(std::f64::consts::TAU * f64::from(a) / 12.0);
            found + way * (SEEK_ROOM_M / 6.0 * f64::from(k))
        })
    });
    let mut best = (room(found), found);
    for p in near.filter(|&p| divable(p)) {
        let m = room(p);
        if m > best.0 {
            best = (m, p);
        }
    }
    Some(best.1)
}

/// How fast (m/s) a river that runs at `flow` carries the nymph at the height `y_m` in the water
/// `w`: with the water, but slower down by the bed.
pub fn carry(flow: DVec2, y_m: f64, w: &Column) -> DVec2 {
    let (floor_m, ceiling_m) = (w.floor_m(), w.ceiling_m());
    let whole_m = (ceiling_m - floor_m).clamp(1e-3, SHELTER_M);
    let up = ((y_m - floor_m) / whole_m).clamp(0.0, 1.0);
    flow * (BED_CARRY + (1.0 - BED_CARRY) * up)
}

/// One frame of swimming from `pos` for `dt_s`: the stroke and the speed step toward `wish`
/// ([`swim_wish`]), the river adds `drift` (m/s), and the nymph moves in substeps, each kept in
/// the water ([`Column`]s from `water`) and out of `obstacles`.
pub fn swim(
    pos: DVec3,
    motion: Swim,
    wish: DVec3,
    drift: DVec2,
    dt_s: f64,
    water: impl Fn(DVec2) -> Option<Column>,
    obstacles: &[Obstacle],
) -> (DVec3, Swim) {
    let dt = if dt_s.is_finite() { dt_s.max(0.0) } else { 0.0 };
    let swimming = wish != DVec3::ZERO;
    // At rest the next stroke is ready to start with its kick.
    let stroke = if swimming {
        (motion.stroke + dt / STROKE_S).fract()
    } else {
        0.0
    };
    let toward = wish * stroke_push(stroke);
    let ease = 1.0 - (-dt / SWIM_EASE_S).exp();
    let mut velocity = motion.velocity_mps + (toward - motion.velocity_mps) * ease;
    let travel = (velocity + DVec3::new(drift.x, 0.0, drift.y)) * dt;
    let steps = (travel.length() / SWIM_SUBSTEP_M).ceil().clamp(1.0, 256.0) as u32;
    let step = travel / f64::from(steps);
    let mut at = pos;
    for _ in 0..steps {
        let next = substep(at, step, &water, obstacles);
        // What stopped it takes that part of its speed.
        let moved = next - at;
        for axis in 0..3 {
            if step[axis] != 0.0 && moved[axis].abs() < 0.5 * step[axis].abs() {
                velocity[axis] = 0.0;
            }
        }
        at = next;
    }
    (
        at,
        Swim {
            velocity_mps: velocity,
            stroke,
        },
    )
}

/// Whether a waterfall or a dam lies between two places `apart_m` from each other, where the water
/// stands at `from_m` and `to_m`. The nymph may leave falling water by the way up.
fn is_fall(from_m: f64, to_m: f64, apart_m: f64) -> bool {
    (to_m - from_m).abs() > LEVEL_STEP_M || from_m - to_m > POURS * apart_m + 1e-3
}

/// One substep: the whole of it, or the part along either axis, or none, whichever first ends
/// in the water and clear of everything.
fn substep(
    at: DVec3,
    step: DVec3,
    water: &impl Fn(DVec2) -> Option<Column>,
    obstacles: &[Obstacle],
) -> DVec3 {
    let level_here = water(at.xz()).map(|c| c.level_m);
    let settle = |to: DVec3| -> Option<DVec3> {
        let mut next = to;
        for _ in 0..4 {
            let mut touched = false;
            for o in obstacles {
                if let Some(c) = o.contact(next, NYMPH_RADIUS_M) {
                    next += c.normal * (c.depth_m + CONTACT_SLOP_M);
                    touched = true;
                }
            }
            if !touched {
                break;
            }
        }
        let column = water(next.xz()).filter(Column::swimmable)?;
        let apart_m = next.xz().distance(at.xz());
        if level_here.is_some_and(|l| is_fall(l, column.level_m, apart_m)) {
            return None;
        }
        next.y = next.y.clamp(column.floor_m(), column.ceiling_m());
        // Pushed back into something by the bed or the surface: wedged, unless it was already.
        let wedged = |p: DVec3| obstacles.iter().any(|o| o.holds(p, NYMPH_RADIUS_M));
        (!wedged(next) || wedged(at)).then_some(next)
    };
    [
        step,
        DVec3::new(step.x, step.y, 0.0),
        DVec3::new(0.0, step.y, step.z),
        DVec3::new(0.0, step.y, 0.0),
    ]
    .into_iter()
    .find_map(|s| settle(at + s))
    .unwrap_or(at)
}

/// How far ahead of the nymph (m) [`bar_ahead`] looks.
const BAR_LOOK_M: f64 = 0.3;

/// What bars the nymph's way in the water.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Bar {
    /// The water ahead is too shallow to swim in, or ends: a beach or a bank.
    Shore,
    /// The water's level changes ahead: a waterfall or a dam.
    Fall,
}

/// What bars the way of the nymph at `at` that swims along `wish` ([`swim_wish`]); `None` in the
/// clear, when it only brushes past, and when it does not ask to go along.
pub fn bar_ahead(at: DVec2, wish: DVec3, water: impl Fn(DVec2) -> Option<Column>) -> Option<Bar> {
    let way = wish.xz().try_normalize()?;
    let here_m = water(at)?.level_m;
    let look = |way: DVec2| {
        let mut level = here_m;
        let steps = (BAR_LOOK_M / SWIM_SUBSTEP_M).round() as u32;
        for k in 1..=steps {
            let p = at + way * (SWIM_SUBSTEP_M * f64::from(k));
            let Some(next) = water(p).filter(Column::swimmable) else {
                return Some(Bar::Shore);
            };
            if is_fall(level, next.level_m, SWIM_SUBSTEP_M) {
                return Some(Bar::Fall);
            }
            level = next.level_m;
        }
        None
    };
    let bar = look(way)?;
    // Barred on either hand too, so it heads into it and doesn't slide along.
    let aside = DVec2::from_angle(std::f64::consts::FRAC_PI_4);
    (look(aside.rotate(way)).is_some() && look(DVec2::new(aside.x, -aside.y).rotate(way)).is_some())
        .then_some(bar)
}

/// How much of the line from the nymph at `from` out to `to` stays over water at least `depth_m`
/// deep (0 to 1), looked at every [`SWIM_SUBSTEP_M`]: the camera behind it never sits in a bank.
pub fn wet_share(
    from: DVec2,
    to: DVec2,
    depth_m: f64,
    water: impl Fn(DVec2) -> Option<Column>,
) -> f64 {
    let steps = (from.distance(to) / SWIM_SUBSTEP_M)
        .ceil()
        .clamp(1.0, 256.0) as u32;
    for k in 1..=steps {
        let share = f64::from(k) / f64::from(steps);
        let wet = water(from.lerp(to, share)).is_some_and(|c| c.depth_m() >= depth_m);
        if !wet {
            return f64::from(k - 1) / f64::from(steps);
        }
    }
    1.0
}

/// How far round the nymph (m) [`downstream`] reads the river's level.
const DRIFT_REACH_M: f64 = 60.0;
/// A river that falls less than this (m) across that reach has no current to speak of.
const DRIFT_MIN_FALL_M: f64 = 0.004;

/// The way a river runs at `p` (a unit vector), from the fall of its surface: `level` is the
/// river's level at a point in its channel, `None` outside it. `None` in still water.
pub fn downstream(p: DVec2, level: impl Fn(DVec2) -> Option<f64>) -> Option<DVec2> {
    let here = level(p)?;
    // Only straight ways that stay in the channel tell the river's own fall.
    let mut fall = DVec2::ZERO;
    let mut steepest: f64 = 0.0;
    for k in 0..24 {
        let dir = DVec2::from_angle(f64::from(k) / 24.0 * std::f64::consts::TAU);
        let inside =
            (1..=4).all(|j| level(p + dir * (DRIFT_REACH_M * f64::from(j) / 4.0)).is_some());
        if !inside {
            continue;
        }
        let Some(there) = level(p + dir * DRIFT_REACH_M) else {
            continue;
        };
        fall += dir * (here - there);
        steepest = steepest.max((here - there).abs());
    }
    (steepest >= DRIFT_MIN_FALL_M)
        .then(|| fall.try_normalize())
        .flatten()
}

/// The kind of water, for its colour and how far one sees in it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Water {
    Sea,
    Lake,
    /// A river, with half its width (m).
    River {
        half_width_m: f64,
    },
    /// A city's canal.
    Canal,
}

/// How water looks from inside it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Murk {
    /// How far one sees (m).
    pub sight_m: f64,
    /// The water's colour in full daylight, just under the surface (linear RGB).
    pub colour: [f32; 3],
}

/// How far (m) one sees in a pool as clear as a spring's...
const SPRING_SIGHT_M: f64 = 22.0;
/// ...and its colour (linear RGB).
const SPRING_COLOUR: [f32; 3] = [0.05, 0.25, 0.23];

impl Murk {
    /// This water `share` (0 to 1) of the way to a spring's. Water that is clearer already stays
    /// as it is.
    pub fn cleared(self, share: f64) -> Murk {
        if self.sight_m >= SPRING_SIGHT_M {
            return self;
        }
        let share = share.clamp(0.0, 1.0);
        let colour =
            [0, 1, 2].map(|k| self.colour[k] + (SPRING_COLOUR[k] - self.colour[k]) * share as f32);
        Murk {
            sight_m: self.sight_m + (SPRING_SIGHT_M - self.sight_m) * share,
            colour,
        }
    }
}

/// The murk of `water` where it is `depth_m` deep: a silty big river (about 5 m of sight), a
/// clearer brook, a green lake, a sea that clears away from the shore (to 30 m).
pub fn murk(water: Water, depth_m: f64) -> Murk {
    let mix = |a: [f32; 3], b: [f32; 3], t: f64| {
        let t = t.clamp(0.0, 1.0) as f32;
        [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
    };
    match water {
        Water::Sea => {
            let out = ((depth_m - 2.0) / 28.0).clamp(0.0, 1.0);
            Murk {
                sight_m: 12.0 + 18.0 * out,
                colour: mix([0.05, 0.25, 0.26], [0.02, 0.17, 0.30], out),
            }
        }
        Water::Lake => Murk {
            sight_m: 12.0,
            colour: [0.05, 0.17, 0.12],
        },
        Water::Canal => Murk {
            sight_m: 6.0,
            colour: [0.075, 0.15, 0.075],
        },
        Water::River { half_width_m } => {
            let big = ((half_width_m - 10.0) / 140.0).clamp(0.0, 1.0);
            Murk {
                sight_m: 9.0 - 4.0 * big,
                colour: mix([0.08, 0.17, 0.10], [0.17, 0.14, 0.07], big),
            }
        }
    }
}

/// The depth (m) over which daylight falls to a third...
const DAYLIGHT_DEPTH_M: f64 = 16.0;
/// ...but never below this share: the nymph's eyes open to the dim, or it would pass a ship on the
/// deepest beds unseen.
const DIM_SHARE: f64 = 0.35;

/// The daylight the nymph sees `depth_m` below the surface, over that at the surface.
pub fn daylight(depth_m: f64) -> f64 {
    DIM_SHARE + (1.0 - DIM_SHARE) * (-depth_m.max(0.0) / DAYLIGHT_DEPTH_M).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    #[test]
    fn a_river_clears_to_a_spring_and_the_open_sea_stays_as_it_is() {
        let river = murk(Water::River { half_width_m: 80.0 }, 6.0);
        assert_eq!(river.cleared(0.0), river);
        let half = river.cleared(0.5);
        let clear = river.cleared(1.0);
        assert!(river.sight_m < half.sight_m && half.sight_m < clear.sight_m);
        assert_eq!(clear.sight_m, SPRING_SIGHT_M);
        let sea = murk(Water::Sea, 60.0);
        assert_eq!(sea.cleared(1.0), sea);
    }

    fn pond(depth: f64) -> impl Fn(DVec2) -> Option<Column> {
        // A round pond of radius 20 m, its bed rising to the shore, its surface at 100 m.
        move |p: DVec2| {
            let r = p.length();
            let d = depth * (1.0 - (r / 20.0).powi(2));
            (d > 0.0).then_some(Column {
                bed_m: 100.0 - d,
                level_m: 100.0,
            })
        }
    }

    fn run(mut dive: Dive, i: DiveInputs, seconds: f64) -> (Dive, Vec<Swap>) {
        let mut swaps = Vec::new();
        for _ in 0..(seconds / DT).round() as u32 {
            let (next, swap) = dive.step(&DiveInputs { dt_s: DT, ..i });
            dive = next;
            swaps.extend(swap);
        }
        (dive, swaps)
    }

    const DOWN: DiveInputs = DiveInputs {
        dt_s: DT,
        pressing_down: true,
        pressing_up: false,
        called_up: false,
    };
    const REST: DiveInputs = DiveInputs {
        pressing_down: false,
        ..DOWN
    };

    #[test]
    fn a_dive_waits_for_the_hold_then_swaps_once_under_opaque_froth() {
        let (short, swaps) = run(Dive::default(), DOWN, 0.4);
        assert!(matches!(short, Dive::Dry { .. }) && swaps.is_empty());
        let (dive, swaps) = run(Dive::default(), DOWN, 0.55 + COVER_S + CLEAR_S);
        assert_eq!(swaps, [Swap::ToWater]);
        assert!(matches!(dive, Dive::Under { .. }), "{dive:?}");
        // The swap's own frame is opaque, at any frame time.
        for dt in [0.001, DT, 0.3, 0.5, 5.0] {
            for start in [
                Dive::GoingUnder { elapsed_s: 0.0 },
                Dive::ComingUp { elapsed_s: 0.0 },
            ] {
                let mut d = start;
                let before = d.submerged();
                loop {
                    let (next, swap) = d.step(&DiveInputs { dt_s: dt, ..REST });
                    assert_eq!(swap.is_some(), next.submerged() != d.submerged(), "{dt}");
                    d = next;
                    if swap.is_some() {
                        assert_eq!(d.froth(), 1.0, "{dt}");
                        break;
                    }
                }
                assert_ne!(d.submerged(), before);
            }
        }
    }

    #[test]
    fn letting_go_drains_the_hold() {
        let (d, _) = run(Dive::default(), DOWN, 0.3);
        let (d, _) = run(d, REST, 0.35);
        assert_eq!(d, Dive::default());
        // Taps with as long a gap between them never dive.
        let mut d = Dive::default();
        for _ in 0..50 {
            d = run(d, DOWN, 0.1).0;
            d = run(d, REST, 0.1).0;
        }
        assert!(matches!(d, Dive::Dry { .. }));
    }

    #[test]
    fn the_nymph_comes_up_when_it_pushes_at_the_surface_or_is_called() {
        let under = Dive::Under { held_s: 0.0 };
        assert!(matches!(run(under, REST, 10.0).0, Dive::Under { .. }));
        for i in [
            DiveInputs {
                pressing_up: true,
                ..REST
            },
            DiveInputs {
                called_up: true,
                ..REST
            },
        ] {
            let (d, swaps) = run(under, i, 0.32 + COVER_S + 0.1);
            assert_eq!(swaps, [Swap::ToAir]);
            assert!(!d.submerged());
        }
        // Once up it stays up.
        let (d, _) = run(
            under,
            DiveInputs {
                called_up: true,
                ..REST
            },
            5.0,
        );
        assert_eq!(d, Dive::default());
    }

    #[test]
    fn froth_closes_and_clears_without_a_jump() {
        let mut d = Dive::GoingUnder { elapsed_s: 0.0 };
        let mut last = d.froth();
        assert_eq!(last, 0.0);
        while d.crossing() {
            d = d.step(&REST).0;
            assert!((d.froth() - last).abs() < 0.08, "{d:?}");
            last = d.froth();
        }
        assert_eq!(last, 0.0);
    }

    #[test]
    fn a_stroke_averages_one_and_joins_the_next() {
        let n = 10_000;
        let sum: f64 = (0..n)
            .map(|k| stroke_push((f64::from(k) + 0.5) / f64::from(n)))
            .sum();
        assert!((sum / f64::from(n) - 1.0).abs() < 1e-3);
        assert!((stroke_push(0.0) - stroke_push(1.0 - 1e-9)).abs() < 1e-6);
        assert!(stroke_push(PUSH_SHARE) > 3.0 * stroke_push(0.0));
    }

    #[test]
    fn the_nymph_never_leaves_the_water() {
        let water = pond(6.0);
        // Every heading, climbing, level and diving, at up to the longest frame.
        for k in 0..32 {
            for up in [-4.0, 0.0, 4.0] {
                for dt in [DT, 0.1, 0.5] {
                    let yaw = f64::from(k) / 32.0 * std::f64::consts::TAU;
                    let wish = swim_wish(DVec3::new(0.3, up, -4.0), yaw);
                    let mut at = DVec3::new(3.0, 97.0, -2.0);
                    let mut motion = Swim::default();
                    for _ in 0..(40.0 / dt) as u32 {
                        // The fastest of rivers can't push it out.
                        let drift = DVec2::new(7.0, 0.0);
                        (at, motion) = swim(at, motion, wish, drift, dt, &water, &[]);
                        let c = water(at.xz()).expect("in the water");
                        assert!(c.swimmable(), "{at} at yaw {yaw}");
                        assert!(at.y >= c.floor_m() - 1e-9 && at.y <= c.ceiling_m() + 1e-9);
                    }
                }
            }
        }
    }

    #[test]
    fn a_beach_a_bank_and_a_fall_bar_the_way() {
        // A bed that rises 1 m in 10 to a beach at x = 0, a fall of 2 m at x = -100 and a steep
        // bank at z = 50.
        let water = |p: DVec2| {
            let level_m = if p.x < -100.0 { 2.0 } else { 0.0 };
            Some(Column {
                bed_m: 0.1 * p.x,
                level_m,
            })
            .filter(|c| c.depth_m() > 0.0 && p.y < 50.0)
        };
        let bar = |x: f64, z: f64, wish: DVec3| bar_ahead(DVec2::new(x, z), wish, water);
        let ashore = DVec3::new(1.0, 0.0, 0.4);
        assert_eq!(bar(-3.55, 0.0, DVec3::X), Some(Bar::Shore));
        assert_eq!(bar(-3.55, 0.0, ashore), Some(Bar::Shore));
        assert_eq!(bar(-5.0, 0.0, DVec3::X), None, "not there yet");
        // Back out, along the beach, nearly along it, up, or at rest: it isn't going ashore.
        let along = DVec3::new(0.4, 0.0, 1.0);
        for wish in [DVec3::NEG_X, DVec3::Z, along, DVec3::Y, DVec3::ZERO] {
            assert_eq!(bar(-3.55, 0.0, wish), None, "{wish}");
        }
        assert_eq!(bar(-40.0, 49.95, DVec3::Z), Some(Bar::Shore));
        assert_eq!(bar(-99.95, 0.0, DVec3::NEG_X), Some(Bar::Fall));
        assert_eq!(bar(-100.05, 0.0, DVec3::X), Some(Bar::Fall));
    }

    #[test]
    fn a_fall_in_the_level_is_a_wall() {
        // A reservoir at 30 m beside the river below its dam, with no dry ground drawn between.
        let water = |p: DVec2| {
            Some(Column {
                bed_m: 0.0,
                level_m: if p.x > 5.0 { 30.0 } else { 4.0 },
            })
        };
        let mut at = DVec3::new(0.0, 2.0, 0.0);
        let mut motion = Swim::default();
        for _ in 0..2_000 {
            let wish = DVec3::new(3.0, 3.0, 0.5);
            (at, motion) = swim(at, motion, wish, DVec2::ZERO, DT, water, &[]);
        }
        assert!(at.x <= 5.0 && at.y <= 4.0, "{at}");
        // It slid along the fall.
        assert!(at.z > 5.0, "{at}");
    }

    #[test]
    fn hulls_and_piers_stop_the_nymph() {
        let water = |_: DVec2| {
            Some(Column {
                bed_m: 0.0,
                level_m: 10.0,
            })
        };
        let pier = Obstacle::Sphere {
            centre_m: DVec3::new(5.0, 5.0, 0.0),
            radius_m: 1.5,
        };
        let mut at = DVec3::new(0.0, 5.0, 0.0);
        let mut motion = Swim::default();
        for _ in 0..1_000 {
            let wish = DVec3::new(3.0, 0.0, 0.0);
            (at, motion) = swim(at, motion, wish, DVec2::ZERO, DT, water, &[pier]);
            assert!(!pier.holds(at, NYMPH_RADIUS_M), "{at}");
        }
    }

    #[test]
    fn swimming_is_far_slower_than_flight() {
        let water = |_: DVec2| {
            Some(Column {
                bed_m: 0.0,
                level_m: 40.0,
            })
        };
        let cover = |multiple: f64| {
            let wish = swim_wish(DVec3::new(0.0, 0.0, -multiple), 0.0);
            let (mut at, mut motion) = (DVec3::new(0.0, 20.0, 0.0), Swim::default());
            for _ in 0..600 {
                (at, motion) = swim(at, motion, wish, DVec2::ZERO, DT, water, &[]);
            }
            // Yaw 0 looks north (−z), as in the air.
            assert!(at.z < 0.0 && at.x.abs() < 1e-9);
            -at.z / 10.0
        };
        assert!((cover(1.0) - SWIM_MPS).abs() < 0.15, "{}", cover(1.0));
        assert!(cover(4.0) <= SWIM_MPS * SWIM_MAX_MULTIPLE * 1.05);
        // Letting go, it glides to a stop.
        let motion = Swim {
            velocity_mps: DVec3::X,
            stroke: 0.4,
        };
        let (_, after) = swim(
            DVec3::new(0.0, 20.0, 0.0),
            motion,
            DVec3::ZERO,
            DVec2::ZERO,
            0.1,
            water,
            &[],
        );
        assert!(after.velocity_mps.x > 0.5 && after.velocity_mps.x < 1.0);
    }

    #[test]
    fn the_legs_sweep_back_with_the_push_and_are_ready_for_the_next() {
        assert_eq!(leg_sweep(0.0), 0.0);
        assert!(leg_sweep(PUSH_SHARE) > 0.99 && leg_sweep(0.5) > 0.99);
        assert!(leg_sweep(0.999) < 0.01);
        // Back fast, forward slowly.
        assert!(leg_sweep(PUSH_SHARE / 2.0) > 0.4 && leg_sweep(0.9) < 0.2);
    }

    #[test]
    fn the_wings_fold_before_the_swap_and_spread_after_it() {
        assert_eq!(Dive::default().fold(), 0.0);
        assert_eq!(Dive::GoingUnder { elapsed_s: 0.0 }.fold(), 0.0);
        assert_eq!(Dive::GoingUnder { elapsed_s: COVER_S }.fold(), 1.0);
        assert_eq!(Dive::ComingUp { elapsed_s: COVER_S }.fold(), 1.0);
        let done = COVER_S + CLEAR_S;
        assert_eq!(Dive::ComingUp { elapsed_s: done }.fold(), 0.0);
    }

    #[test]
    fn deep_water_ends_at_the_limit() {
        let abyss = Column {
            bed_m: -4_000.0,
            level_m: 0.0,
        };
        assert_eq!(abyss.floor_m(), -MAX_DEPTH_M);
        assert!(daylight(MAX_DEPTH_M) < 0.4 && daylight(0.0) == 1.0);
        // Water it may dive into, it can swim in.
        const { assert!(DIVE_MIN_DEPTH_M > SWIM_MIN_DEPTH_M) };
        const { assert!(ROOMY_DEPTH_M > TIGHT_DEPTH_M) };
    }

    #[test]
    fn shallow_water_leaves_the_nymph_room_between_its_bed_and_its_surface() {
        let water = |depth_m: f64| Column {
            bed_m: 7.0 - depth_m,
            level_m: 7.0,
        };
        for cm in 36..300 {
            let c = water(f64::from(cm) / 100.0);
            assert!(c.swimmable());
            assert!(c.ceiling_m() - c.floor_m() > 0.1, "{cm} cm");
            // Clear of both.
            assert!(c.floor_m() - c.bed_m > NYMPH_RADIUS_M, "{cm} cm");
            assert!(c.level_m - c.ceiling_m() > NYMPH_RADIUS_M, "{cm} cm");
        }
        // The owner's spot of 2026-12-24 can be dived into; a puddle is too shallow, and says so.
        assert!(water(0.58).divable());
        assert!(!water(0.3).divable() && water(0.3).wades());
        assert!(!water(0.01).wades());
        assert!(water(0.58).tightness() < 1.0 && water(1.0).tightness() == 1.0);
    }

    #[test]
    fn the_view_behind_the_nymph_stops_at_the_bank() {
        let water = pond(6.0);
        assert_eq!(wet_share(DVec2::ZERO, DVec2::X * 5.0, 0.6, &water), 1.0);
        let share = wet_share(DVec2::X * 18.0, DVec2::X * 24.0, 0.6, &water);
        let at = 18.0 + 6.0 * share;
        assert!(water(DVec2::X * at).unwrap().depth_m() >= 0.6);
        assert!(share < 0.4);
    }

    #[test]
    fn a_fast_river_carries_the_nymph_and_the_bed_shelters_it() {
        // The fastest there is, 3 m deep.
        let flow = DVec2::new(7.0, 0.0);
        let deep = Column {
            bed_m: 97.0,
            level_m: 100.0,
        };
        let swum = |wish: DVec3, y: f64| {
            let (mut at, mut motion) = (DVec3::new(0.0, y, 0.0), Swim::default());
            for _ in 0..600 {
                let drift = carry(flow, at.y, &deep);
                (at, motion) = swim(at, motion, wish, drift, DT, |_| Some(deep), &[]);
            }
            at
        };
        let rest = swum(DVec3::ZERO, 99.0);
        assert!((rest.x - 70.0).abs() < 1e-6 && rest.y == 99.0, "{rest}");
        // Against it as hard as it can: swept back in the open water, and on along the bed.
        let against = DVec3::new(-SWIM_MAX_MULTIPLE * SWIM_MPS, 0.0, 0.0);
        assert!(swum(against, 99.0).x > 30.0);
        assert!(swum(against, deep.floor_m()).x < -3.0);
        // However shallow, it runs whole at the surface, and still water carries nothing.
        let brook = Column {
            bed_m: 99.6,
            level_m: 100.0,
        };
        assert_eq!(carry(flow, brook.ceiling_m(), &brook), flow);
        assert!(carry(flow, brook.floor_m(), &brook).x < 3.0);
        assert_eq!(carry(DVec2::ZERO, 99.0, &deep), DVec2::ZERO);
    }

    #[test]
    fn a_river_runs_down_its_own_fall() {
        // A channel 40 m wide running east, falling 2 m in 10 km.
        let river = |p: DVec2| (p.y.abs() < 20.0).then_some(50.0 - p.x * 2e-4);
        for z in [-15.0, 0.0, 12.0] {
            let d = downstream(DVec2::new(100.0, z), river).unwrap();
            assert!(d.x > 0.9, "{d}");
        }
        assert_eq!(downstream(DVec2::ZERO, |_| Some(3.0)), None);
        assert_eq!(downstream(DVec2::new(0.0, 40.0), river), None);
    }

    #[test]
    fn sight_runs_from_a_silty_river_to_a_clear_sea() {
        let river = murk(
            Water::River {
                half_width_m: 400.0,
            },
            12.0,
        );
        let sea = murk(Water::Sea, 60.0);
        assert_eq!((river.sight_m, sea.sight_m), (5.0, 30.0));
        assert!(murk(Water::Sea, 2.0).sight_m < sea.sight_m);
        // Silt is brown, the open sea blue.
        assert!(river.colour[0] > river.colour[2] && sea.colour[2] > sea.colour[0]);
    }

    #[test]
    fn the_nearest_water_is_found_off_its_shore() {
        // Where it is already, with room all round.
        assert_eq!(nearest_water(DVec2::ZERO, 1e3, |_| true), Some(DVec2::ZERO));
        // A river 30 m wide, 900 m to the east: near its middle.
        let river = |p: DVec2| (p.x - 900.0).abs() < 15.0;
        let at = nearest_water(DVec2::ZERO, 140e3, river).expect("the river");
        assert!((at.x - 900.0).abs() < 10.0 && at.y.abs() < 200.0, "{at}");
        // A coast 60 km off, found a little out to sea; none nearer than asked.
        let sea = |p: DVec2| p.y > 60_000.0;
        let at = nearest_water(DVec2::ZERO, 140e3, sea).expect("the sea");
        assert!((60_010.0..66_000.0).contains(&at.y), "{at}");
        assert_eq!(nearest_water(DVec2::ZERO, 50e3, sea), None);
    }
}
