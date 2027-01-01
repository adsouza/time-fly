//! Penalty-kick practice on mapped and school soccer fields (Tony, 2027-01-01: "depict futbol
//! (soccer) practice on some of those fields. Instead of a full game we can depict penalty kicks
//! with a row of players trying to block the goal while a player tries to kick the ball into the
//! goal. To simplify implementation we can have the goalie always catch the ball and toss it back
//! to the kicker to retry").
//!
//! Every soccer field gets two 3D goals ([`goal`]). On qualifying fields (non-futsal, `scale >=
//! 0.65`), a share run a seamless periodic [`Practice`]: a kicker runs up and strikes driven
//! curving shots around a jumping defensive wall or lofted shots over it, the goalkeeper catches
//! every shot and tosses it high over the wall back to the kicker, who places it back on the
//! painted penalty spot and retries.
//!
//! **Frame**: origin at the centre of the practiced goal line, on the ground; `+x` points into the
//! field toward the penalty spot and the opposite goal, and `+z` is to the right when facing `+x`.

use std::f32::consts::{PI, TAU};

use bevy_math::{DVec2, Quat, Vec2, Vec3};
use timefly_core::settlement::city::civic::{Ground, Marks};
use timefly_people::motion::{Posed, smooth, throw};
use timefly_people::roll;

pub mod goal;
pub mod kit;
mod roles;
mod script;

pub use kit::{Role, Shape, Who};
pub use script::Script;

/// How far (m) in from the field edge the painted touch and goal lines lie (`terrain.wesl`).
const FIELD_LINE_IN_M: f64 = 0.3;
/// The smallest share of a full-size pitch that gets a penalty-kick practice.
const LEAST_SCALE: f32 = 0.65;
/// The share of qualifying fields that are played on, and of youth ones by children.
const PLAYED: f32 = 0.6;
const CHILDREN: f32 = 0.6;
/// Number of kicks in one repeating round.
const KICKS: usize = 4;
/// The goalkeeper and kicker are always the first two players.
pub const KEEPER: usize = 0;
pub const KICKER: usize = 1;
/// The tallest a player in the wall can jump above their standing pose (m, of their own size).
const MAX_WALL_JUMP: f32 = 0.32;
/// Standing head height of a grown-up player (m, of `Look::tall()`).
const STAND_HEAD_M: f32 = 1.72;
/// How long (s) after catching the ball the keeper tosses it back, and how long after receiving
/// it the kicker places it back on the penalty spot.
const THROWS_S: f32 = 1.45;
const SET_S: f32 = 0.95;
const EVERY_S: [f32; 2] = [8.6, 9.6];

/// A soccer field: where the practiced goal line's centre lies in the region, and its dimensions.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Pitch {
    pub goal: DVec2,
    /// Turn about the vertical of the frame's `+x` axis, into the field.
    pub yaw: f32,
    pub length_m: f32,
    pub width_m: f32,
    /// Scale of the markings relative to a full-size pitch (matches `terrain.wesl`).
    pub scale: f32,
    /// True for small futsal-sized courts (`terrain.wesl`).
    pub small: bool,
}

impl Pitch {
    /// The pitch marked out on `ground`, if it is a soccer field large enough for goals.
    pub fn new(ground: &Ground) -> Option<Pitch> {
        if !matches!(ground.marks, Some(Marks::Soccer)) {
            return None;
        }
        let rect = &ground.rect;
        let half = [rect.half[0] - ground.verge_m, rect.half[1] - ground.verge_m];
        if half[0] < 8.0 || half[1] < 4.0 {
            return None;
        }
        let whole = [2.0 * half[0], 2.0 * half[1]];
        let small = whole[0] < 45.0 || whole[1] < 27.0;
        let full = whole[0] >= 90.0 && whole[1] >= 45.0;
        let scale = if full {
            1.0
        } else {
            let [nom_x, nom_y] = if small { [40.0, 20.0] } else { [100.0, 64.0] };
            (whole[0] / nom_x).min(whole[1] / nom_y).min(1.0) as f32
        };
        let goal_line_m = (half[0] - FIELD_LINE_IN_M).max(4.0);
        let width_m = (2.0 * (half[1] - FIELD_LINE_IN_M)).max(4.0) as f32;
        let centre = DVec2::from(rect.centre);
        let at = (centre * 4.0).round().as_i64vec2();
        let seed = (at.x as u64).rotate_left(31) ^ at.y as u64;
        let flip = roll(seed, 9) < 0.5;
        let yaw = (rect.yaw + if flip { std::f64::consts::PI } else { 0.0 }) as f32;
        let (s, c) = f64::from(yaw).sin_cos();
        let axis = DVec2::new(c, -s);
        Some(Pitch {
            goal: centre - axis * goal_line_m,
            yaw,
            length_m: (2.0 * goal_line_m) as f32,
            width_m,
            scale,
            small,
        })
    }

    /// The middle of the field in the region.
    pub fn centre(&self) -> DVec2 {
        self.in_region(Vec2::new(0.5 * self.length_m, 0.0))
    }

    /// Where a point in the pitch frame lies in the region.
    pub fn in_region(&self, p: Vec2) -> DVec2 {
        let (s, c) = f64::from(self.yaw).sin_cos();
        let (x, z) = (f64::from(p.x), f64::from(p.y));
        self.goal + DVec2::new(x * c + z * s, z * c - x * s)
    }

    /// `(half_width, height, depth)` of each goal (m).
    pub fn goal_size(&self) -> (f32, f32, f32) {
        if self.small {
            let s = self.scale;
            (1.5 * s, 2.0 * (0.65 + 0.35 * s), 1.1 * (0.65 + 0.35 * s))
        } else {
            let s = self.scale;
            (3.66 * s, 2.44 * (0.55 + 0.45 * s), 2.0 * (0.5 + 0.5 * s))
        }
    }

    /// Distance (m) from the goal line to the painted penalty spot.
    pub fn spot_m(&self) -> f32 {
        (if self.small { 6.0 } else { 11.0 }) * self.scale
    }

    fn seed(&self) -> u64 {
        let at = (self.centre() * 4.0).round().as_i64vec2();
        (at.x as u64).rotate_left(31) ^ at.y as u64
    }

    /// The penalty-kick practice on this pitch, if one is played on it.
    pub fn practice(&self) -> Option<Practice> {
        if self.small || self.scale < LEAST_SCALE {
            return None;
        }
        let seed = self.seed();
        (roll(seed, 0) < PLAYED).then(|| Practice::new(seed, self))
    }
}

/// One penalty kick and its return toss.
#[derive(Clone, Copy, Debug)]
struct Kick {
    kick: f32,
    caught: f32,
    thrown: f32,
    back: f32,
    set: f32,
    goal: Vec3,
    bend_z: f32,
    flight: [Vec3; 2],
    returns: [Vec3; 2],
}

impl Kick {
    fn next(&self, kicks: &[Kick], i: usize, period: f32) -> f32 {
        match kicks.get(i + 1) {
            Some(next) => next.kick,
            None => kicks[0].kick + period,
        }
    }
}

/// What is heard during a practice drill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Noise {
    Kick,
    Catch,
    Receive,
}

/// Someone in a practice drill.
#[derive(Clone, Debug)]
pub struct Player {
    pub who: Who,
    pub script: Script,
}

/// A deterministic, repeating penalty-kick practice drill.
#[derive(Clone, Debug)]
pub struct Practice {
    pub players: Vec<Player>,
    /// How large its base players are, of grown-ups (`CHILD` or `1.0`).
    pub size: f32,
    pub spot_x: f32,
    pub wall_x: f32,
    kicks: Vec<Kick>,
    period: f32,
    start: f32,
}

impl Practice {
    /// The penalty-kick practice of `seed` on `pitch`.
    pub fn new(seed: u64, pitch: &Pitch) -> Practice {
        let children = pitch.scale < 1.0 && roll(seed, 1) < CHILDREN;
        let size = if children { kit::CHILD } else { 1.0 };
        let field_teams = kit::teams(seed);
        let gk_team = kit::keeper_kit(seed, field_teams);
        let spot_x = pitch.spot_m();
        let wall_x = 0.5 * spot_x;
        let (goal_hw, goal_h, _) = pitch.goal_size();
        let n_wall = if pitch.scale < 0.82 {
            3
        } else {
            4 + usize::from(roll(seed, 2) < 0.5)
        };
        let wall_side = if roll(seed, 4) < 0.5 { -1.0 } else { 1.0 };
        let keeper_who = Who::new(Role::Keeper, gk_team, 0, children);
        let kicker_who = Who::new(Role::Kicker, field_teams[1], 1, children);
        let wall_whos: Vec<Who> = (0..n_wall)
            .map(|j| Who::new(Role::Wall, field_teams[0], 2 + j, children))
            .collect();
        let max_wall_size = wall_whos.iter().map(Who::size).fold(size, f32::max);
        let x_gk = 0.95 * keeper_who.size();
        let ready_z = -wall_side * (0.30 * goal_hw);
        let wall_clear_y =
            (STAND_HEAD_M - 0.02 + MAX_WALL_JUMP) * max_wall_size + kit::BALL_M + 0.22;
        let (mut kicks, period) = build_kicks(
            seed,
            pitch.scale,
            size,
            spot_x,
            wall_x,
            x_gk + 0.38 * keeper_who.size(),
            goal_hw,
            goal_h,
            wall_side,
            wall_clear_y,
        );
        let runup_m = 2.6 * size;
        let mut players = vec![
            Player {
                script: roles::keeper(&keeper_who, x_gk, ready_z, &kicks, period),
                who: keeper_who,
            },
            Player {
                script: roles::kicker(&kicker_who, spot_x, runup_m, &kicks, period),
                who: kicker_who,
            },
        ];
        for (j, who) in wall_whos.into_iter().enumerate() {
            let at = Vec2::new(wall_x, wall_side * (0.10 + j as f32 * 0.62) * size);
            players.push(Player {
                script: roles::wall(&who, at, &kicks, period),
                who,
            });
        }
        for k in &mut kicks {
            k.flight = [
                Vec3::new(spot_x, kit::BALL_M, 0.0),
                players[KEEPER].script.cradle(k.caught),
            ];
            k.returns = [
                players[KEEPER].script.cradle(k.thrown),
                players[KICKER].script.cradle(k.back),
            ];
        }
        Practice {
            players,
            size,
            spot_x,
            wall_x,
            kicks,
            period,
            start: roll(seed, 3) * period,
        }
    }

    pub fn round_s(&self) -> f32 {
        self.period
    }

    fn within(&self, t: f32) -> f32 {
        (t + self.start).rem_euclid(self.period)
    }

    fn last(&self, t: f32) -> (&Kick, f32) {
        match self.kicks.iter().rfind(|k| k.kick <= t) {
            Some(k) => (k, t - k.kick),
            None => {
                let k = &self.kicks[self.kicks.len() - 1];
                (k, t + self.period - k.kick)
            }
        }
    }

    /// Where the ball is at `t` (s).
    pub fn ball(&self, t: f32) -> Vec3 {
        let t = self.within(t);
        let (k, ago) = self.last(t);
        let since = |at: f32| ago - (at - k.kick);
        let spot = Vec3::new(self.spot_x, kit::BALL_M, 0.0);
        if since(k.caught) < 0.0 {
            let long = k.caught - k.kick;
            return throw(k.flight[0], k.flight[1], long, ago)
                + Vec3::Z * k.bend_z * (PI * ago / long).sin();
        }
        if since(k.thrown) < 0.0 {
            return self.players[KEEPER].script.cradle(t);
        }
        if since(k.back) < 0.0 {
            return throw(
                k.returns[0],
                k.returns[1],
                k.back - k.thrown,
                since(k.thrown),
            );
        }
        if since(k.set) < 0.0 {
            let hand = self.players[KICKER].script.cradle(t);
            let into = smooth((since(k.set - 0.12)) / 0.12);
            return hand.lerp(spot, into);
        }
        spot
    }

    /// Continuous rotation of the ball during flight and return tosses.
    pub fn ball_spin(&self, t: f32) -> Quat {
        let t = self.within(t);
        let (k, ago) = self.last(t);
        let since = |at: f32| ago - (at - k.kick);
        if since(k.caught) < 0.0 {
            let u = (ago / (k.caught - k.kick)).clamp(0.0, 1.0);
            let curl = if k.bend_z >= 0.0 { 1.0 } else { -1.0 };
            return Quat::from_rotation_y(curl * 2.0 * TAU * u)
                * Quat::from_rotation_z(2.0 * TAU * u);
        }
        if since(k.thrown) < 0.0 {
            return Quat::IDENTITY;
        }
        if since(k.back) < 0.0 {
            let u = (since(k.thrown) / (k.back - k.thrown)).clamp(0.0, 1.0);
            return Quat::from_rotation_z(-TAU * u);
        }
        Quat::IDENTITY
    }

    /// What players track at `t`: smoothly moving between the spot and the keeper's hands.
    pub fn sees(&self, t: f32) -> Vec3 {
        let (k, ago) = self.last(self.within(t));
        let [spot, gloves] = k.flight;
        let since = |at: f32| ago - (at - k.kick);
        let shot = smooth(ago / (k.caught - k.kick));
        let returned = smooth(since(k.thrown) / (k.back - k.thrown));
        spot.lerp(gloves, shot - returned)
    }

    /// How the `idx`th player is posed at `t` (s), with role-safe gaze clamping so heads never flip.
    pub fn pose(&self, idx: usize, t: f32, sees: Vec3) -> Posed {
        let safe_sees = match self.players[idx].who.role {
            Role::Wall => Vec3::new(
                sees.x.max(self.wall_x + 2.5),
                sees.y.min(2.2 * self.size),
                sees.z,
            ),
            Role::Kicker => Vec3::new(sees.x.min(self.spot_x - 1.5), sees.y, sees.z),
            Role::Keeper => Vec3::new(sees.x.max(2.5 * self.size), sees.y, sees.z),
        };
        self.players[idx].script.at(self.within(t), safe_sees)
    }

    /// The spot on which the `idx`th player stands at `t` (s).
    pub fn spot(&self, idx: usize, t: f32) -> Vec2 {
        self.players[idx].script.spot(self.within(t))
    }

    /// What is heard after `from` up to `to` (s), and where in the pitch frame.
    pub fn noise(&self, from: f32, to: f32) -> Option<(Noise, Vec3)> {
        let step = (to - from).min(0.5);
        let to = self.within(to);
        let heard = |at: f32| step > 0.0 && (to - at).rem_euclid(self.period) < step;
        self.kicks.iter().find_map(|k| {
            if heard(k.kick) {
                Some((Noise::Kick, k.flight[0]))
            } else if heard(k.caught) {
                Some((Noise::Catch, k.flight[1]))
            } else if heard(k.back) {
                Some((Noise::Receive, k.returns[1]))
            } else {
                None
            }
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn build_kicks(
    seed: u64,
    scale: f32,
    size: f32,
    spot_x: f32,
    wall_x: f32,
    catch_x: f32,
    goal_hw: f32,
    goal_h: f32,
    wall_side: f32,
    wall_clear_y: f32,
) -> (Vec<Kick>, f32) {
    let between = |i: usize, salt: u64, [a, b]: [f32; 2]| {
        a + (b - a) * roll(seed.wrapping_add(977 * i as u64), salt)
    };
    let s = ((spot_x - wall_x) / (spot_x - catch_x).max(0.5)).clamp(0.2, 0.8);
    let mut kick_t = 3.0;
    let first = kick_t;
    let mut kicks = Vec::with_capacity(KICKS);
    for i in 0..KICKS {
        let over = i % 2 == 1;
        let max_z = (goal_hw - 0.55 * size).max(0.95 * size);
        let (z_catch, y_catch, flight_s, bend_z) = if over {
            let z = wall_side * (between(i, 20, [0.28, 0.66]) * goal_hw).min(max_z);
            let y = (between(i, 21, [1.48, 1.90]) * size).min(goal_h - 0.38);
            let line_y = kit::BALL_M * (1.0 - s) + y * s;
            let needed = (wall_clear_y - line_y).max(0.5);
            let long = (needed / (0.5 * 9.81 * s * (1.0 - s)))
                .sqrt()
                .clamp(0.92, 1.45);
            (z, y, long, wall_side * 0.14 * scale)
        } else {
            let z = -wall_side * (between(i, 20, [0.46, 0.76]) * goal_hw).clamp(0.95 * size, max_z);
            let y = (between(i, 21, [0.75, 1.75]) * size).min(goal_h - 0.38);
            let long = between(i, 22, [0.58, 0.68]) * (0.75 + 0.25 * scale);
            (z, y, long, -wall_side * 0.32 * scale)
        };
        let caught = kick_t + flight_s;
        let thrown = caught + THROWS_S;
        let return_s = between(i, 23, [1.24, 1.38]);
        let back = thrown + return_s;
        let set = back + SET_S;
        kicks.push(Kick {
            kick: kick_t,
            caught,
            thrown,
            back,
            set,
            goal: Vec3::new(catch_x, y_catch, z_catch),
            bend_z,
            flight: [Vec3::ZERO; 2],
            returns: [Vec3::ZERO; 2],
        });
        kick_t += between(i, 24, EVERY_S).max((set - kick_t) + 3.8);
    }
    (kicks, kick_t - first)
}

#[cfg(test)]
mod tests;
