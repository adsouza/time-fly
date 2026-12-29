//! A snake on the move. Its head winds from side to side toward where it is going, and every
//! part of the body passes where the head went, as a snake's does. Between crossings it lies
//! still, tasting the air, or winds itself into a coil. Where the body crosses itself, the part
//! nearer the head lies on top.

use super::gait::{Figure, Ground};
use super::{Dice, Range, toward, way, wrapped};
use crate::snakes::{JOINTS, Snake};
use bevy_math::{DVec2, DVec3, Mat3, Quat, Vec3};
use std::collections::VecDeque;
use std::f64::consts::{PI, TAU};

// Lengths below are over the snake's own.

/// How far apart the places the head passed are kept.
const STEP: f64 = 0.008;
/// The way the head goes from one bend to the next but one, and how far it swings to either
/// side of its course (radians).
const WAVE: f64 = 0.42;
const SWING: f64 = 0.85;
/// The tightest it turns on its way, where it has little room, and with its nose against
/// something (radians per length).
const BEND: f64 = 16.;
const TIGHT: f64 = 27.;
const SHARP: f64 = 55.;
/// How near a trunk its middle passes, and how near with its nose against one, over its girth.
const ROOM: f64 = 1.05;
const SQUEEZE: f64 = 0.55;
/// How far it goes in a second, and how long it takes to get up to that (s).
const PACE_PS: f64 = 0.075;
const START_S: f64 = 1.4;
/// How far ahead it looks for a way through, and how often it looks.
const AHEAD: f64 = 0.42;
const LOOK_EVERY: usize = 5;
/// How far (radians) from the way to its goal the courses it tries lie apart, and how many it
/// tries to either side.
const FAN: f64 = 0.3;
const COURSES: i32 = 10;
/// The outermost and innermost loops of a coil.
const COIL: [f64; 2] = [0.122, 0.03];
/// How high it holds its head coiled, lying out and crawling, and how much of the body rises to
/// it.
const COILED_UP: f64 = 0.06;
const LYING_UP: f64 = 0.022;
const CRAWLING_UP: f64 = 0.008;
const NECK: f64 = 0.16;

/// How long it lies in a coil, and lies out (s).
const COILED_S: [f64; 2] = [10., 32.];
const LIES_S: [f64; 2] = [4., 13.];
/// How often it coils up where it comes to.
const COILS: f64 = 0.35;
/// How long it keeps on toward one place (s).
const PATIENCE_S: f64 = 60.;
/// The longest it has already been on its way when it is first seen (s).
const BEFORE_S: f64 = 70.;
/// How long it takes to put its tongue out and in (s), and how long until the next time.
const FLICK_S: f64 = 0.55;
const FLICKS_S: [f64; 2] = [1.4, 5.];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    Lie {
        left_s: f64,
        coiled: bool,
    },
    Crawl {
        to: DVec2,
        left_s: f64,
    },
    /// Winding itself up toward one side, so much of the coil (m) done.
    Coil {
        side: f64,
        done_m: f64,
    },
}

/// How the head goes on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Way {
    course: f64,
    /// The share of [`SWING`] it swings by.
    swing: f64,
    bend: f64,
}

#[derive(Clone, Debug)]
pub struct Slither {
    kind: usize,
    snake: Snake,
    scale: f32,
    /// Its length (m).
    long: f64,
    range: Range,
    /// Where the head has passed, a [`STEP`] apart, the latest first. The neck is on its way to
    /// the first, `on_m` past the second.
    trail: VecDeque<DVec2>,
    on_m: f64,
    heading: f64,
    /// Where in its swing from side to side the head is (radians).
    phase: f64,
    going: Way,
    swing: f64,
    /// It has come up against something, and turns sharply away.
    held: bool,
    steps: usize,
    mps: f64,
    doing: Doing,
    /// How high the head is held (m), and where it looks (radians about +y).
    up: f64,
    gaze: f64,
    look: f64,
    /// Until it next puts its tongue out (s); below 0 while it does.
    flick_s: f64,
    dice: Dice,
}

/// The radius (m) of the loop `done` of the way into the coil of a snake `long` (m).
fn loop_m(long: f64, done: f64) -> f64 {
    let [outer, inner] = COIL;
    let squared = outer * outer + (inner * inner - outer * outer) * done.clamp(0., 1.);
    long * squared.sqrt()
}

impl Slither {
    /// The `snake` of the model `kind`, `scale` times its size, round `at` on `range`: coiled
    /// there, or already on its way.
    pub fn new(kind: usize, snake: Snake, scale: f32, range: Range, at: DVec2, seed: u32) -> Self {
        let mut dice = Dice::new(seed);
        let long = f64::from(snake.length_m * scale);
        let heading = dice.between(-PI, PI);
        let side = dice.sign();
        let going = Way {
            course: heading,
            swing: 1.,
            bend: BEND / long,
        };
        let left_s = dice.between(0., COILED_S[0]);
        let mut it = Self {
            kind,
            snake,
            scale,
            long,
            range,
            trail: VecDeque::from([at]),
            on_m: 0.,
            heading,
            phase: 0.,
            going,
            swing: 0.,
            held: false,
            steps: 0,
            mps: 0.,
            doing: Doing::Lie {
                left_s,
                coiled: true,
            },
            up: COILED_UP * long,
            gaze: 0.,
            look: 0.,
            flick_s: dice.between(0., FLICKS_S[1]),
            dice,
        };
        let mut wound = 0.;
        while wound < 1. + 2. * STEP {
            it.wind(side, wound);
            it.pass();
            wound += STEP;
        }
        let shift = at - it.eye_of_coil(side, 1.);
        it.trail.iter_mut().for_each(|p| *p += shift);
        if it.dice.chance(0.6) {
            for _ in 0..(it.dice.between(0., BEFORE_S) / super::STEP_S) as usize {
                it.advance(super::STEP_S);
            }
        }
        it
    }

    pub fn kind(&self) -> usize {
        self.kind
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    pub fn range(&self) -> &Range {
        &self.range
    }

    pub fn range_mut(&mut self) -> &mut Range {
        &mut self.range
    }

    fn step_m(&self) -> f64 {
        STEP * self.long
    }

    fn girth_m(&self) -> f64 {
        f64::from(self.snake.girth_m * self.scale)
    }

    fn radius_m(&self, joint: usize) -> f64 {
        let along = joint as f32 * self.snake.spacing_m();
        f64::from(self.snake.radius_m(along) * self.scale)
    }

    fn front(&self) -> DVec2 {
        self.trail[0]
    }

    /// Where the body is `along_m` behind the neck.
    fn place(&self, along_m: f64) -> DVec2 {
        let step = self.step_m();
        let back = ((step - self.on_m + along_m) / step).clamp(0., (self.trail.len() - 1) as f64);
        let i = (back as usize).min(self.trail.len() - 2);
        self.trail[i].lerp(self.trail[i + 1], back - i as f64)
    }

    /// Turns the head for a step round a coil, `done` of the way in.
    fn wind(&mut self, side: f64, done: f64) {
        self.heading += side * self.step_m() / loop_m(self.long, done);
    }

    /// The middle of the loop the head is on.
    fn eye_of_coil(&self, side: f64, done: f64) -> DVec2 {
        self.front() + way(self.heading).perp() * side * loop_m(self.long, done)
    }

    /// The head goes a step on.
    fn pass(&mut self) {
        let next = self.front() + way(self.heading) * self.step_m();
        self.trail.push_front(next);
        self.trail.truncate((1. / STEP) as usize + 4);
    }

    /// The heading that is `on_m` past `heading` when it goes by `go`.
    fn turned(&self, go: Way, swing: f64, phase: f64, heading: f64, on_m: f64) -> f64 {
        let want = go.course + swing * SWING * phase.sin();
        heading + wrapped(want - heading).clamp(-go.bend * on_m, go.bend * on_m)
    }

    /// How far (m) it can go by `go`, and how much of that is over its own body.
    fn clear(&self, go: Way) -> (f64, f64) {
        let step = self.step_m();
        let full = AHEAD * self.long;
        let room = if self.held { SQUEEZE } else { ROOM + 0.35 } * self.girth_m();
        // From a place without room it may go to any that has no less.
        let room = room.min(self.range.gap(self.front(), &[]));
        let (mut at, mut heading, mut phase) = (self.front(), self.heading, self.phase);
        let (mut on, mut crossed, mut swing) = (0., 0., self.swing);
        // The body behind the neck, and a little less of its tail, which will have gone by.
        let body = self.trail.iter().skip((0.12 / STEP) as usize).step_by(4);
        let body: Vec<_> = body.take((0.8 / STEP) as usize / 4).collect();
        let near = (2.2 * self.girth_m()).powi(2);
        let mut looked = false;
        while on < full {
            // Just as it will go.
            swing = toward(swing, go.swing, 4. * STEP);
            heading = self.turned(go, swing, phase, heading, step);
            phase += TAU * step / (WAVE * self.long);
            at += way(heading) * step;
            on += step;
            // Every other step will do.
            looked = !looked;
            if !looked {
                continue;
            }
            if self.range.gap(at, &[]) < room {
                on -= step;
                break;
            }
            let over = body.iter().any(|p| p.distance_squared(at) < near);
            crossed += f64::from(u8::from(over)) * 2. * step;
        }
        (on.min(full), crossed)
    }

    /// The best way on toward `to`: the straightest clear one, winding as widely as there is
    /// room for.
    fn seek(&self, to: f64) -> Way {
        let full = AHEAD * self.long;
        let go = |k: i32, swing, bend| Way {
            course: to + FAN * f64::from(k),
            swing,
            bend: bend / self.long,
        };
        let straight = go(0, 1., BEND);
        let (on, crossed) = self.clear(straight);
        if on >= full && crossed == 0. {
            return straight;
        }
        let mut best = (f64::MAX, straight);
        for bend in [BEND, TIGHT, SHARP] {
            if bend == SHARP && !self.held {
                break;
            }
            // The nearest courses first, so that most of the rest needn't be tried.
            for k in (0..=COURSES).flat_map(|k| [k, -k]) {
                for swing in [1., 0.5, 0.15] {
                    let way = go(k, swing, bend);
                    let kept = wrapped(way.course - self.going.course).abs();
                    let turns = 0.6 * f64::from(k.abs()) * FAN + 0.12 * kept;
                    let least = turns + 0.5 * (1. - swing) + if bend > BEND { 0.4 } else { 0. };
                    if least >= best.0 {
                        continue;
                    }
                    let (on, crossed) = self.clear(way);
                    let cost = least + 8. * (1. - on / full) + 1.5 * crossed / full;
                    if cost < best.0 {
                        best = (cost, way);
                    }
                }
            }
        }
        best.1
    }

    /// The head goes a step on its way. False if it can't.
    fn step(&mut self) -> bool {
        if let Doing::Coil { side, done_m } = self.doing {
            let done = done_m / self.long;
            let heading = self.heading;
            self.wind(side, done);
            if done >= 1. || !self.may_pass() {
                self.heading = heading;
                self.lie(done > 0.6);
                return false;
            }
            self.pass();
            let done_m = done_m + self.step_m();
            self.doing = Doing::Coil { side, done_m };
            return true;
        }
        if let Doing::Crawl { to, .. } = self.doing
            && self.steps.is_multiple_of(LOOK_EVERY)
        {
            self.going = self.seek((to - self.front()).to_angle());
        }
        self.steps += 1;
        self.swing = toward(self.swing, self.going.swing, 4. * STEP);
        let step = self.step_m();
        let heading = self.heading;
        self.heading = self.turned(self.going, self.swing, self.phase, heading, step);
        if !self.may_pass() {
            self.heading = heading;
            self.steps = 0;
            self.held = true;
            return false;
        }
        self.held &= self.steps < 4 * LOOK_EVERY;
        self.phase += TAU * step / (WAVE * self.long);
        self.pass();
        true
    }

    /// Whether there is room for the head a step on.
    fn may_pass(&self) -> bool {
        let next = self.front() + way(self.heading) * self.step_m();
        let here = self.range.gap(self.front(), &[]);
        let room = if self.held { SQUEEZE } else { ROOM } * self.girth_m();
        self.range.gap(next, &[]) >= room.min(here)
    }

    fn lie(&mut self, coiled: bool) {
        let [short, long] = if coiled { COILED_S } else { LIES_S };
        let left_s = self.dice.between(short, long);
        self.doing = Doing::Lie { left_s, coiled };
    }

    /// Somewhere to go: the best of a few places with room, the nearer ahead of it the better.
    fn somewhere(&mut self) -> Option<DVec2> {
        let far = 0.85 * self.range.half();
        let mut best: Option<(f64, DVec2)> = None;
        for _ in 0..10 {
            let aside = DVec2::new(self.dice.between(-far, far), self.dice.between(-far, far));
            let to = self.range.centre() + aside;
            let off = to - self.front();
            if off.length() < 1.2 * self.long || self.range.gap(to, &[]) < 3. * self.girth_m() {
                continue;
            }
            let turn = wrapped(off.to_angle() - self.heading).abs();
            let cost = turn + off.length() / far + self.dice.unit();
            if best.is_none_or(|(c, _)| cost < c) {
                best = Some((cost, to));
            }
        }
        best.map(|(_, to)| to)
    }

    /// The side it has room to coil up on.
    fn coils(&mut self) -> Option<f64> {
        let first = self.dice.sign();
        let need = COIL[0] * self.long + 1.5 * self.girth_m();
        [first, -first]
            .into_iter()
            .find(|&side| self.range.gap(self.eye_of_coil(side, 0.), &[]) >= need)
    }

    /// It has come to where it was going.
    fn arrive(&mut self) {
        let coils = self.dice.chance(COILS);
        match coils.then(|| self.coils()).flatten() {
            Some(side) => self.doing = Doing::Coil { side, done_m: 0. },
            None => self.lie(false),
        }
    }

    /// Goes on for `dt` seconds.
    pub fn advance(&mut self, dt: f64) {
        match &mut self.doing {
            Doing::Lie { left_s, .. } if *left_s > 0. => *left_s -= dt,
            Doing::Lie { .. } => match self.somewhere() {
                Some(to) => {
                    let left_s = PATIENCE_S;
                    self.doing = Doing::Crawl { to, left_s };
                    self.steps = 0;
                }
                None => self.lie(false),
            },
            Doing::Crawl { to, left_s } => {
                *left_s -= dt;
                let (to, tired) = (*to, *left_s < 0.);
                if tired || to.distance(self.front()) < 0.2 * self.long {
                    self.arrive();
                }
            }
            Doing::Coil { .. } => {}
        }
        let (pace, up) = match self.doing {
            Doing::Lie { coiled, .. } => (0., if coiled { COILED_UP } else { LYING_UP }),
            Doing::Crawl { .. } => (1., CRAWLING_UP),
            Doing::Coil { .. } => (0.75, CRAWLING_UP),
        };
        let fast = PACE_PS * self.long;
        self.mps = toward(self.mps, pace * fast, fast / START_S * dt);
        self.on_m += self.mps * dt;
        while self.on_m >= self.step_m() {
            if !self.step() {
                self.on_m = self.step_m();
                self.mps = 0.;
                if let Doing::Crawl { .. } = self.doing {
                    // Nowhere on from here: it lies a while and tries for somewhere else.
                    self.lie(false);
                }
                break;
            }
            self.on_m -= self.step_m();
        }
        self.up = toward(self.up, up * self.long, 0.03 * self.long * dt);
        self.mind(dt);
    }

    /// Where it looks, and its tongue.
    fn mind(&mut self, dt: f64) {
        if self.dice.chance(0.3 * dt) {
            self.look = self.dice.between(-0.75, 0.75);
        }
        // As the neck winds, the head keeps nearer to its course.
        let look = match self.doing {
            Doing::Lie { .. } => self.look,
            Doing::Crawl { .. } => {
                (0.6 * wrapped(self.heading - self.going.course)).clamp(-0.6, 0.6)
            }
            Doing::Coil { .. } => 0.,
        };
        self.gaze = toward(self.gaze, look, 0.9 * dt);
        self.flick_s -= dt;
        if self.flick_s < -FLICK_S {
            self.flick_s = self.dice.between(FLICKS_S[0], FLICKS_S[1]);
        }
    }

    /// Where the middle of the body is at each joint from the neck to the tail on `ground`, and
    /// how it is turned there: +X toward the head.
    pub fn spine(&self, ground: &Ground) -> Vec<(DVec3, Quat)> {
        let middle = self.middle(JOINTS, ground);
        let bent = |(i, &at): (usize, &DVec3)| {
            let ahead = middle[i.saturating_sub(1)] - middle[(i + 1).min(JOINTS - 1)];
            let x = ahead.as_vec3().normalize_or(Vec3::X);
            let z = x.cross(Vec3::Y).normalize_or(Vec3::Z);
            (at, Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)))
        };
        middle.iter().enumerate().map(bent).collect()
    }

    /// Where the middle of the body is at the first `count` joints on `ground`.
    fn middle(&self, count: usize, ground: &Ground) -> Vec<DVec3> {
        let apart = self.long / (JOINTS - 1) as f64;
        let flat: Vec<DVec2> = (0..JOINTS).map(|i| self.place(i as f64 * apart)).collect();
        let lifts = self.lifts(&flat);
        let neck = NECK * self.long;
        (flat.iter().zip(&lifts).enumerate().take(count))
            .map(|(i, (p, lift))| {
                let along = i as f64 * apart;
                let lies = f64::from(self.snake.lies_m(i as f32 * self.snake.spacing_m()));
                let t = (1. - along / neck).max(0.);
                let up = self.up * t * t * (3. - 2. * t);
                let y = ground(*p) + lies * f64::from(self.scale) + lift + up;
                DVec3::new(p.x, y, p.y)
            })
            .collect()
    }

    /// How far (m) each joint is raised to lie over the parts nearer the tail that it crosses.
    fn lifts(&self, flat: &[DVec2]) -> Vec<f64> {
        let apart = self.long / (JOINTS - 1) as f64;
        // Nearer along the body than this it only bends.
        let next = (7. * self.girth_m() / apart).ceil() as usize;
        let mut lifts = vec![0f64; JOINTS];
        for i in (0..JOINTS).rev() {
            for k in i + next..JOINTS - 1 {
                let (a, b) = (flat[k], flat[k + 1]);
                let t = ((flat[i] - a).dot(b - a) / a.distance_squared(b)).clamp(0., 1.);
                let both = self.radius_m(i) + self.radius_m(k);
                let off = flat[i].distance(a.lerp(b, t)) / (1.3 * both);
                if off < 1. {
                    let under = lifts[k] + t * (lifts[k + 1] - lifts[k]);
                    let over = 1. - off * off;
                    let climb = 0.92 * both * over * over * (3. - 2. * over);
                    lifts[i] = lifts[i].max(under * over + climb);
                }
            }
        }
        // It goes up and down over them gently.
        let most = 0.7 * apart;
        for i in 1..JOINTS {
            lifts[i] = lifts[i].max(lifts[i - 1] - most);
        }
        for i in (0..JOINTS - 1).rev() {
            lifts[i] = lifts[i].max(lifts[i + 1] - most);
        }
        lifts
    }

    /// How it holds its head, on `ground`.
    pub fn figure(&self, ground: &Ground) -> Figure {
        let ends = self.middle(2, ground);
        let (neck, off) = (ends[0], ends[0] - ends[1]);
        let heading = DVec2::new(off.x, off.z).to_angle();
        let reach = 0.06 * self.long;
        let here = DVec2::new(neck.x, neck.z);
        let rise = ground(here + way(heading) * reach) - ground(here);
        let turn = Quat::from_rotation_y(-heading as f32)
            * Quat::from_rotation_z((rise / reach).atan() as f32);
        let at = neck - (turn * self.snake.pivot() * self.scale).as_dvec3();
        let out = (-self.flick_s / FLICK_S).clamp(0., 1.);
        let mut figure = Figure::lying(at, turn);
        figure.gaze = self.gaze as f32;
        figure.gape = (TAU * out).sin().powi(2) as f32;
        figure
    }
}

#[cfg(test)]
#[path = "slither_tests.rs"]
mod tests;
