//! Practice games on the ball fields that are painted on parks and schoolyards (Tony, 2026-12-30:
//! "depict baseball diamonds with players engaged in practice games. The pitchers can pitch
//! strikes every time but the catcher should always throw the ball back to the pitcher").
//!
//! A [`Game`] is worked out once and then goes round for ever, a pure function of the time: six
//! pitches, every one a strike into the catcher's glove, which two batters in turn swing at in
//! vain or let go by, and after each the catcher's throw back to the pitcher. [`roles`] says what
//! each of them does and when, [`script`] how someone gets from the one thing to the next, and
//! [`kit`] draws them, their gloves and bats, and the ball. Behind the plate stands a backstop of
//! chain link ([`backstop`]).
//!
//! In the stadiums, which are landmarks, the shirts have logos on them ([`Diamond::stadium_game`]).
//!
//! **Frame**: home plate is the origin, on the ground; the mound and second base are along `x`, and
//! first base is to the right, toward `z`. Everybody turns to their own right from `x`.

use std::f32::consts::FRAC_1_SQRT_2;

use bevy_math::{DVec2, Isometry3d, Vec2, Vec3};
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::city::civic::{BALL_FULL_SIZE, Ground, Marks};
use timefly_geom::people::motion::{Posed, smooth, throw};
use timefly_geom::people::roll;

use crate::sitters::logos;

pub mod backstop;
pub mod kit;
mod roles;
mod script;

pub use kit::{Role, Shape, Who};
pub use script::Script;

/// From home plate to the pitcher's rubber, and between the bases (m), on a full-size diamond.
pub const RUBBER_M: f32 = 18.44;
pub const BASE_M: f32 = 27.43;
/// A youth field's share of that, and home plate's distance in from both sides of its corner, on
/// a full-size and a youth field: as the terrain's shader paints them (`BALL_YOUTH` and
/// `BALL_HOME_IN_M`).
const YOUTH: f32 = 0.667;
const HOME_IN_M: [f32; 2] = [6.0, 3.5];
/// The share of the fields that are played on, and of the youth ones by children.
const PLAYED: f32 = 0.6;
const CHILDREN: f32 = 0.6;

/// A ball field: where its home plate is in the region, and how it lies.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Diamond {
    pub home: DVec2,
    /// The turn about the vertical of its frame's `x`, from home to the mound.
    pub yaw: f32,
    /// How large it is, of a full-size one.
    pub scale: f32,
    /// How far (m) the field goes on from home along the first- and the third-base line, and how
    /// far it goes back behind home from each.
    pub sides_m: [f32; 2],
    pub behind_m: f32,
}

impl Diamond {
    /// The diamond marked out on a `ground` of the region, if there is one.
    pub fn new(ground: &Ground) -> Option<Diamond> {
        let Some(Marks::Ball(corner)) = ground.marks else {
            return None;
        };
        let full = ground.code() & BALL_FULL_SIZE != 0;
        let inset = ground.verge_m + f64::from(HOME_IN_M[usize::from(!full)]);
        // Along the rect's own axes from the corner into the field.
        let into = [corner.far_end, corner.right].map(|far| if far { -1.0 } else { 1.0 });
        let rect = &ground.rect;
        let axes = [
            DVec2::new(rect.yaw.cos(), -rect.yaw.sin()) * into[0],
            DVec2::new(rect.yaw.sin(), rect.yaw.cos()) * into[1],
        ];
        let centre = DVec2::from(rect.centre);
        let home = centre - axes[0] * (rect.half[0] - inset) - axes[1] * (rect.half[1] - inset);
        let ahead = axes[0] + axes[1];
        let right = DVec2::new(-ahead.y, ahead.x);
        let sides = rect.half.map(|h| (2.0 * h - inset) as f32);
        let first = usize::from(axes[1].dot(right) > 0.0);
        Some(Diamond {
            home,
            yaw: (-ahead.y).atan2(ahead.x) as f32,
            scale: if full { 1.0 } else { YOUTH },
            sides_m: [sides[first], sides[1 - first]],
            behind_m: inset as f32,
        })
    }

    /// The place `first` and `third` along the lines to those bases from home (m).
    pub fn at(first: f32, third: f32) -> Vec2 {
        Vec2::new(first + third, first - third) * FRAC_1_SQRT_2
    }

    /// Where a place on it is in the region.
    pub fn in_region(&self, p: Vec2) -> DVec2 {
        let (s, c) = f64::from(self.yaw).sin_cos();
        let (x, z) = (f64::from(p.x), f64::from(p.y));
        self.home + DVec2::new(x * c + z * s, z * c - x * s)
    }

    /// The game that is played on it in a stadium in `year`, if there is one: as soon as shirts
    /// have the logos of its teams on them.
    pub fn stadium_game(&self, year: YearCe) -> Option<Game> {
        let seed = self.seed();
        let sides = Sides {
            teams: kit::companies(seed),
            children: false,
        };
        (!logos(year).is_empty()).then(|| Game::between(seed, self, sides))
    }

    fn seed(&self) -> u64 {
        // As it was before and after it was carried from tile to tile.
        let at = (self.home * 4.0).round().as_i64vec2();
        (at.x as u64).rotate_left(31) ^ at.y as u64
    }

    /// The game that is played on it, if there is one.
    pub fn game(&self) -> Option<Game> {
        let seed = self.seed();
        (roll(seed, 0) < PLAYED).then(|| Game::new(seed, self))
    }
}

/// How long (s) a pitch flies, and how long after it the catcher throws the ball back.
const PITCH_S: f32 = 0.52;
const THROWS_S: f32 = 1.35;
/// How fast (m/s) the ball goes back.
const RETURNS_MPS: f32 = 16.5;
/// From pitch to pitch (s).
const EVERY_S: [f32; 2] = [7.6, 8.8];
/// How long (s) before a pitch its batter has to stand at the plate.
const READY_S: f32 = 2.3;
/// How many batters take turns, and how many strikes they are out after.
const BATTERS: usize = 2;
const STRIKES: usize = 3;
/// The share of the first two strikes that a batter lets go by.
const TAKES: f32 = 0.4;
/// Behind home (m, for a grown-up): the catcher's spot and the umpire's, and where the catcher's
/// glove takes the ball.
const CATCHER_M: f32 = 1.38;
const UMPIRE_M: f32 = 2.45;
const MITT_M: f32 = 0.84;

/// One pitch, and what comes of it.
#[derive(Clone, Copy, Debug)]
struct Pitch {
    /// When (s) it leaves the pitcher's hand, is caught, is thrown back and is caught again.
    release: f32,
    caught: f32,
    thrown: f32,
    back: f32,
    /// Where the catcher wants it.
    goal: Vec3,
    /// How high (m) the bat goes through, if the batter swings.
    swing: Option<f32>,
    /// Which of the batter's strikes it is, and which batter's.
    strike: usize,
    batter: usize,
    /// The ends of its flight and of the way back.
    flight: [Vec3; 2],
    returns: [Vec3; 2],
}

impl Pitch {
    /// When the pitch after the `k`th is thrown.
    fn next(&self, pitches: &[Pitch], k: usize, period: f32) -> f32 {
        match pitches.get(k + 1) {
            Some(next) => next.release,
            None => pitches[0].release + period,
        }
    }
}

/// Who play a game: the team in the field and the one at bat, and whether they are children.
struct Sides {
    teams: [usize; 2],
    children: bool,
}

/// What is heard of a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Noise {
    /// A pitch in the catcher's glove, and the ball in the pitcher's.
    Pop,
    Catch,
    /// The bat through the air.
    Swish,
}

/// Someone in a game.
#[derive(Clone, Debug)]
pub struct Player {
    pub who: Who,
    pub script: Script,
}

/// Where someone is at a moment, with what they hold.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    pub body: Posed,
    pub glove: Isometry3d,
    pub bat: Isometry3d,
}

/// The pitcher and the catcher are always the first two of the players.
const PITCHER: usize = 0;
const CATCHER: usize = 1;

/// A practice game.
#[derive(Clone, Debug)]
pub struct Game {
    pub players: Vec<Player>,
    /// How large its people are, of grown-ups.
    pub size: f32,
    pitches: Vec<Pitch>,
    period: f32,
    start: f32,
}

/// Where the fielders stand on a full-size diamond: along the first-base line and the third (m).
const INFIELD_M: [[f32; 2]; 4] = [[27.0, 4.5], [29.5, 17.5], [17.5, 29.5], [4.5, 27.0]];
const OUTFIELD_M: [[f32; 2]; 3] = [[24.0, 66.0], [58.0, 58.0], [66.0, 24.0]];
/// The least (m) that an outfielder is out along a line, and how near the field's edge they stand.
const OUT_M: f32 = 44.0;
const EDGE_M: f32 = 3.0;

/// The fielders' spots on a `diamond`, but for the outfielders there is no room for.
fn spots(diamond: &Diamond) -> Vec<Vec2> {
    let place = |[first, third]: [f32; 2], outfield: bool| {
        let [a, b] = [first, third].map(|m| m * diamond.scale);
        let [most_a, most_b] = diamond.sides_m.map(|m| m - EDGE_M);
        let (x, y) = (a.min(most_a), b.min(most_b));
        let far = |on: f32, wants: f32| wants < OUT_M * diamond.scale || on > OUT_M * diamond.scale;
        (!outfield || far(x, a) && far(y, b)).then(|| Diamond::at(x, y))
    };
    let near = INFIELD_M.into_iter().filter_map(|p| place(p, false));
    near.chain(OUTFIELD_M.into_iter().filter_map(|p| place(p, true)))
        .collect()
}

impl Game {
    /// Which of the players the ball goes to and fro between: the pitcher and the catcher.
    pub const BATTERY: [usize; 2] = [PITCHER, CATCHER];

    /// How long (s) it takes to go round.
    pub fn round_s(&self) -> f32 {
        self.period
    }

    /// The practice game of `seed` on a `diamond`.
    pub fn new(seed: u64, diamond: &Diamond) -> Game {
        let sides = Sides {
            teams: kit::teams(seed),
            children: diamond.scale < 1.0 && roll(seed, 1) < CHILDREN,
        };
        Game::between(seed, diamond, sides)
    }

    fn between(seed: u64, diamond: &Diamond, Sides { teams, children }: Sides) -> Game {
        let scale = diamond.scale;
        let size = if children { kit::CHILD } else { 1.0 };
        let who = |role, number| {
            Who::new(
                role,
                teams[usize::from(role == Role::Batter)],
                number,
                children,
            )
        };
        let batters = [0, 1].map(|k| who(Role::Batter, k));
        let rubber = Vec2::X * RUBBER_M * scale;
        // Each batter's box, and where they wait, over the line to the nearer base.
        let boxes: Vec<[Vec2; 2]> = batters
            .iter()
            .enumerate()
            .map(|(k, b)| {
                let left = -b.hand;
                let near = Vec2::new(-0.12, left * roles::BOX_M) * b.size();
                let [back, on] = [[-0.7, 5.5], [-0.35, 10.5]][k];
                let waits = Diamond::at(back * diamond.behind_m, on * size);
                [near, Vec2::new(waits.x, waits.y * -left)]
            })
            .collect();
        let far = boxes
            .iter()
            .map(|[a, b]| a.distance(*b))
            .fold(0.0, f32::max);
        let (mut pitches, period) = pitches(seed, scale, size, roles::change_s(far) + READY_S);
        let mut players = vec![
            (who(Role::Pitcher, 0), rubber),
            (who(Role::Catcher, 1), Vec2::X * -CATCHER_M * size),
        ];
        players.extend(
            spots(diamond)
                .into_iter()
                .enumerate()
                .map(|(k, at)| (who(Role::Fielder, 2 + k), at)),
        );
        players.push((
            Who::umpire(seed),
            Vec2::X * -(CATCHER_M * size + UMPIRE_M - CATCHER_M),
        ));
        let mut players: Vec<Player> = players
            .into_iter()
            .map(|(who, at)| {
                let write = match who.role {
                    Role::Pitcher => roles::pitcher,
                    Role::Catcher => roles::catcher,
                    Role::Umpire => roles::umpire,
                    Role::Fielder | Role::Batter => roles::fielder,
                };
                let script = write(&who, at, &pitches, period);
                Player { who, script }
            })
            .collect();
        players.extend(
            batters
                .into_iter()
                .zip(boxes)
                .enumerate()
                .map(|(k, (who, at))| {
                    let script = roles::batter(&who, k, at, &pitches, period);
                    Player { who, script }
                }),
        );
        // The ball goes from where the one's hand is to where the other's glove is.
        for p in &mut pitches {
            let hand = |who: usize, t| players[who].script.upper(t).fingers;
            let glove = |who: usize, t| players[who].script.pocket(t);
            p.flight = [hand(PITCHER, p.release), glove(CATCHER, p.caught)];
            p.returns = [hand(CATCHER, p.thrown), glove(PITCHER, p.back)];
        }
        Game {
            players,
            size,
            pitches,
            period,
            start: roll(seed, 3) * period,
        }
    }

    fn within(&self, t: f32) -> f32 {
        (t + self.start).rem_euclid(self.period)
    }

    /// The last pitch at `t` within the round, and how long ago (s) it was thrown.
    fn last(&self, t: f32) -> (&Pitch, f32) {
        match self.pitches.iter().rfind(|p| p.release <= t) {
            Some(p) => (p, t - p.release),
            None => {
                let p = &self.pitches[self.pitches.len() - 1];
                (p, t + self.period - p.release)
            }
        }
    }

    /// Where the ball is at `t` (s).
    pub fn ball(&self, t: f32) -> Vec3 {
        let t = self.within(t);
        let (p, ago) = self.last(t);
        let since = |at: f32| ago - (at - p.release);
        if since(p.caught) < 0.0 {
            let [from, to] = p.flight;
            return throw(from, to, p.caught - p.release, ago);
        }
        // Somebody's glove, then their throwing hand.
        let held = |who: usize, takes: f32| {
            let script = &self.players[who].script;
            let into = smooth(since(takes) / 0.1 + 0.5);
            script.pocket(t).lerp(script.upper(t).fingers, into)
        };
        if since(p.thrown) < 0.0 {
            held(CATCHER, p.caught + 0.72)
        } else if since(p.back) < 0.0 {
            let [from, to] = p.returns;
            throw(from, to, p.back - p.thrown, since(p.thrown))
        } else {
            held(PITCHER, p.back + 0.6)
        }
    }

    /// What they all look at, at `t` (s): the ball, but no head could turn as fast as a pitch.
    pub fn sees(&self, t: f32) -> Vec3 {
        let (p, ago) = self.last(self.within(t));
        let [mound, mitt] = p.flight;
        let since = |at: f32| ago - (at - p.release);
        let pitched = |ago: f32| smooth((ago + 0.12) / (PITCH_S + 0.24));
        let rounds = self
            .pitches
            .iter()
            .map(|q| (q.release - p.release).rem_euclid(self.period));
        let next = rounds.filter(|n| *n > 0.0).fold(self.period, f32::min);
        let returned = smooth(since(p.thrown) / (p.back - p.thrown));
        mound.lerp(mitt, pitched(ago) - returned + pitched(ago - next))
    }

    /// How the `k`th player is at `t` (s), who looks at `sees`.
    pub fn pose(&self, k: usize, t: f32, sees: Vec3) -> Held {
        let (body, glove, bat) = self.players[k].script.at(self.within(t), sees);
        Held { body, glove, bat }
    }

    /// The spot on which the `k`th player stands at `t` (s).
    pub fn spot(&self, k: usize, t: f32) -> Vec2 {
        self.players[k].script.spot(self.within(t))
    }

    /// What is heard after `from` up to `to` (s), and where.
    pub fn noise(&self, from: f32, to: f32) -> Option<(Noise, Vec3)> {
        // A frame that long is a hitch: what it skipped is over.
        let step = (to - from).min(0.5);
        let to = self.within(to);
        let heard = |at: f32| step > 0.0 && (to - at).rem_euclid(self.period) < step;
        self.pitches.iter().find_map(|p| {
            if heard(p.caught) {
                Some((Noise::Pop, p.flight[1]))
            } else if heard(p.back) {
                Some((Noise::Catch, p.returns[1]))
            } else if p.swing.is_some() && heard(p.caught - SWISH_S) {
                Some((Noise::Swish, p.goal.with_x(0.0)))
            } else {
                None
            }
        })
    }
}

/// How long (s) before the ball is caught a bat is heard.
const SWISH_S: f32 = 0.1;

/// The round's pitches from a rubber at `scale` to people of `size`, and how long (s) it is; from
/// the last strike of a batter to the first pitch to the next it is at least `change` longer.
fn pitches(seed: u64, scale: f32, size: f32, change: f32) -> (Vec<Pitch>, f32) {
    let between = |k: usize, salt: u64, [a, b]: [f32; 2]| {
        a + (b - a) * roll(seed.wrapping_add(977 * k as u64), salt)
    };
    let away = (RUBBER_M * scale + (MITT_M - roles::STRIDE_M) * size) / RETURNS_MPS;
    // About where a pitch leaves the hand, how long it takes from the plate to the glove, and how far
    // it comes down in that: g/2 and the way down from the hand, over its whole time.
    let from = (RUBBER_M * scale + MITT_M * size - 1.6 * size, 1.5 * size);
    let last = PITCH_S * MITT_M * size / from.0;
    let drops = last * (0.7 * from.1 / PITCH_S + 0.5 * 9.81 * PITCH_S);
    let mut release = 2.4;
    let pitches = (0..BATTERS * STRIKES)
        .map(|k| {
            let strike = k % STRIKES;
            let caught = release + PITCH_S;
            let thrown = caught + THROWS_S;
            // Over the plate; it drops further on its way to the glove.
            let high = between(k, 20, [0.58, 0.98]) * size;
            let miss = between(k, 21, [0.2, 0.28]) * if high > 0.78 * size { -1.0 } else { 1.0 };
            let swings = strike + 1 == STRIKES || between(k, 22, [0.0, 1.0]) > TAKES;
            let pitch = Pitch {
                release,
                caught,
                thrown,
                back: thrown + away,
                goal: Vec3::new(
                    -MITT_M * size,
                    high - drops,
                    between(k, 23, [-0.16, 0.16]) * size,
                ),
                swing: swings.then_some(high + miss),
                strike,
                batter: k / STRIKES,
                flight: [Vec3::ZERO; 2],
                returns: [Vec3::ZERO; 2],
            };
            let next = release + between(k, 24, EVERY_S);
            release = if strike + 1 == STRIKES {
                next.max(caught + change)
            } else {
                next
            };
            pitch
        })
        .collect();
    (pitches, release - 2.4)
}

#[cfg(test)]
mod tests;
