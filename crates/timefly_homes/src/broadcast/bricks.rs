//! A game of bricks: a ball knocks them out of a wall, and a bat below sends it back up.

use std::sync::OnceLock;

use bevy_math::{Vec2, vec2};
use timefly_texgen::{hash3, unit};

use super::canvas::{Canvas, frame};

const COLUMNS: usize = 12;
const ROWS: usize = 6;
/// A brick with the joint after it (dots), and where the first is.
const BRICK: Vec2 = Vec2::new(9.0, 5.0);
const WALL: Vec2 = Vec2::new(10.0, 22.0);
const FIELD: [f32; 2] = [10.0, 118.0];
const CEILING: f32 = 14.0;
const BAT_Y: f32 = 86.0;
const BAT: f32 = 9.0;
/// Dots a picture.
const SPEED: f32 = 1.9;
const LONGEST: u32 = 5400;
const COLOURS: [u32; ROWS] = [0xe84848, 0xf09038, 0xf0d040, 0x58c850, 0x48b8e8, 0x9868e0];

/// The game at one moment.
#[derive(Clone, Debug)]
pub struct Moment {
    left: u128,
    ball: Vec2,
    way: Vec2,
    bat: f32,
    /// Where on the bat it will meet the ball, from its middle.
    meets: f32,
    hits: u32,
    score: u32,
    lives: u32,
    /// Pictures until the ball is served.
    serve: u32,
}

impl Moment {
    fn new() -> Self {
        Self {
            left: (1 << (COLUMNS * ROWS)) - 1,
            ball: Vec2::ZERO,
            way: Vec2::ZERO,
            bat: 64.0,
            meets: 0.0,
            hits: 0,
            score: 0,
            lives: 3,
            serve: 40,
        }
    }

    /// The brick at `p`, if one is left there.
    fn brick(&self, p: Vec2) -> Option<usize> {
        let q = ((p - WALL) / BRICK).floor();
        let on = q.x >= 0.0 && q.x < COLUMNS as f32 && q.y >= 0.0 && q.y < ROWS as f32;
        let k = q.y.max(0.0) as usize * COLUMNS + q.x.max(0.0) as usize;
        (on && self.left >> k & 1 == 1).then_some(k)
    }

    /// Where the bat should take the ball next, to send it at a brick; now and then it misses.
    fn plan(&mut self) {
        self.hits += 1;
        let roll = |k: u32| unit(hash3(self.hits, k, 1976));
        let left: Vec<usize> = (0..COLUMNS * ROWS)
            .filter(|k| self.left >> k & 1 == 1)
            .collect();
        let Some(k) = left.get((roll(0) * left.len() as f32) as usize) else {
            return;
        };
        let brick = WALL + BRICK * vec2((k % COLUMNS) as f32 + 0.5, (k / COLUMNS) as f32 + 0.5);
        let to = brick - vec2(self.bat, BAT_Y);
        let off = (to.x / to.length()).clamp(-0.8, 0.8) * BAT;
        self.meets = if roll(1) < 0.03 { 2.2 * BAT } else { off };
    }

    fn fly(&mut self) {
        const PARTS: u32 = 4;
        for _ in 0..PARTS {
            let step = self.way * SPEED / PARTS as f32;
            for axis in [Vec2::X, Vec2::Y] {
                let to = self.ball + step * axis;
                let out = to.x < FIELD[0] + 1.0 || to.x > FIELD[1] - 1.0 || to.y < CEILING + 1.0;
                let brick = self.brick(to);
                if let Some(k) = brick {
                    self.left &= !(1 << k);
                    self.score += 10 * (ROWS - k / COLUMNS) as u32;
                }
                if out || brick.is_some() {
                    self.way -= 2.0 * self.way * axis;
                } else {
                    self.ball = to;
                }
            }
            let off = self.ball.x - self.bat;
            let level = (BAT_Y - 1.0..BAT_Y + 1.0).contains(&self.ball.y);
            if self.way.y > 0.0 && level && off.abs() <= BAT + 1.0 {
                let x = (off / BAT).clamp(-0.85, 0.85);
                self.way = vec2(x, -(1.0 - x * x).sqrt());
                self.plan();
            }
        }
    }

    /// The next picture; `false` once the game is over.
    fn go_on(&mut self) -> bool {
        if self.serve > 0 {
            self.serve -= 1;
            self.ball = vec2(self.bat, BAT_Y - 2.0);
            self.way = vec2(0.5, -0.866);
            if self.serve == 0 {
                self.plan();
            }
            return true;
        }
        self.fly();
        if self.way.y > 0.0 && self.ball.y > 40.0 {
            let off = self.ball.x - self.meets - self.bat;
            let to = self.bat + off.clamp(-2.6, 2.6);
            self.bat = to.clamp(FIELD[0] + BAT, FIELD[1] - BAT);
        }
        if self.ball.y > 98.0 {
            self.lives -= 1;
            self.serve = 40;
        }
        self.left != 0 && self.lives > 0
    }
}

fn played() -> &'static [Moment] {
    static GAME: OnceLock<Vec<Moment>> = OnceLock::new();
    GAME.get_or_init(|| {
        let mut now = Moment::new();
        let mut all = Vec::new();
        for _ in 0..LONGEST {
            if !now.go_on() {
                break;
            }
            all.push(now.clone());
        }
        let end = vec![now; 40];
        all.into_iter().chain(end).collect()
    })
}

/// The game `t` seconds in.
pub fn picture(t: f32) -> Canvas {
    let now = frame(played(), t);
    let mut c = Canvas::new(0x0a0c18);
    let [lo, hi] = FIELD.map(|x| x as i32);
    let top = CEILING as i32;
    c.block([lo - 2, top - 2], [hi - lo + 4, 96], 0x8a90a8);
    c.block([lo, top], [hi - lo, 96], 0x10142c);
    for k in (0..COLUMNS * ROWS).filter(|k| now.left >> k & 1 == 1) {
        let row = k / COLUMNS;
        let at = WALL + BRICK * vec2((k % COLUMNS) as f32, row as f32);
        let at = [at.x as i32, at.y as i32];
        c.block(at, [BRICK.x as i32 - 1, BRICK.y as i32 - 1], COLOURS[row]);
    }
    let bat = [(now.bat - BAT) as i32, BAT_Y as i32];
    c.block(bat, [2 * BAT as i32, 3], 0xe0e4f0);
    c.block([bat[0] + 3, bat[1]], [2 * BAT as i32 - 6, 3], 0xd04848);
    let ball = now.ball - 1.5;
    c.spot(
        [ball.x.round() as i32, ball.y.round() as i32],
        3,
        0xffffff,
        |_, _| false,
    );
    c.number(now.score, [70, 5], 0xf0f0f0);
    for k in 1..now.lives as i32 {
        c.block([106 - 9 * k, 7], [7, 2], 0xd04848);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ball_knocks_out_most_of_the_wall() {
        let game = played();
        let end = game.last().unwrap();
        println!(
            "{} s, {} left, {} lives",
            game.len() / 30,
            end.left.count_ones(),
            end.lives
        );
        assert!(
            game.len() > 900 && end.left.count_ones() < 36,
            "{}",
            end.left.count_ones()
        );
        for now in game {
            assert!((FIELD[0]..FIELD[1]).contains(&now.ball.x), "{:?}", now.ball);
            assert!(now.ball.y >= CEILING && now.brick(now.ball).is_none());
        }
    }
}
