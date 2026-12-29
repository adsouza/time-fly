//! A game of invaders: rows of creatures march down the sky, dropping bombs, and a cannon below
//! shoots at them from behind four shelters.

use std::sync::OnceLock;

use timefly_texgen::{hash3, unit};

use super::canvas::{Canvas, frame};

const COLUMNS: i32 = 8;
const ROWS: i32 = 5;
/// From one creature to the next, and a creature's size (dots).
const PITCH: [i32; 2] = [11, 8];
const SIZE: [i32; 2] = [8, 6];
/// How far left and right they and the cannon go.
const FIELD: [i32; 2] = [8, 120];
const GROUND: i32 = 88;
const CANNON: [i32; 2] = [9, 5];
const SHELTERS: [i32; 4] = [18, 45, 72, 99];
const SHELTER: [i32; 2] = [12, 6];
const SHELTER_Y: i32 = 72;
/// How many pictures a hit and the end are shown for.
const PAUSE: u32 = 45;

const CREATURES: [[&str; 6]; 3] = [
    [
        "...##...", ".######.", "##.##.##", "########", ".#.##.#.", "#.#..#.#",
    ],
    [
        "#..##..#", ".######.", "#.####.#", "########", "..#..#..", ".#....#.",
    ],
    [
        ".######.", "########", "#..##..#", "########", ".##..##.", "##....##",
    ],
];
const COLOURS: [u32; 3] = [0xe860c8, 0x50d0e8, 0x70e060];

/// The game at one moment.
#[derive(Clone, Debug)]
pub struct Moment {
    /// The creatures left, a bit each, and where their first is.
    left: u64,
    at: [i32; 2],
    way: i32,
    /// How many steps they have marched, and pictures until the next.
    steps: u32,
    wait: u32,
    cannon: i32,
    /// Pictures until it can shoot again.
    loads: u32,
    shot: Option<[i32; 2]>,
    bombs: [Option<[i32; 2]>; 3],
    /// What is left of each shelter, a bit a dot.
    shelters: [u128; 4],
    score: u32,
    lives: u32,
    /// Pictures left of the pause after a hit.
    hit: u32,
}

fn bit([column, row]: [i32; 2]) -> u64 {
    1 << (row * COLUMNS + column)
}

impl Moment {
    fn new() -> Self {
        let mut shelter = 0;
        for y in 0..SHELTER[1] {
            for x in 0..SHELTER[0] {
                let corner = y == 0 && (x == 0 || x == SHELTER[0] - 1);
                let arch = y > 3 && (4..8).contains(&x);
                if !corner && !arch {
                    shelter |= 1 << (y * SHELTER[0] + x);
                }
            }
        }
        Self {
            left: (1 << (COLUMNS * ROWS)) - 1,
            at: [FIELD[0] + 4, 15],
            way: 2,
            steps: 0,
            wait: 10,
            cannon: 30,
            loads: 0,
            shot: None,
            bombs: [None; 3],
            shelters: [shelter; 4],
            score: 0,
            lives: 3,
            hit: 0,
        }
    }

    /// The creatures left, as column and row.
    fn creatures(&self) -> impl Iterator<Item = [i32; 2]> {
        let left = self.left;
        (0..ROWS)
            .flat_map(|r| (0..COLUMNS).map(move |c| [c, r]))
            .filter(move |k| left & bit(*k) != 0)
    }

    fn corner(&self, creature: [i32; 2]) -> [i32; 2] {
        [0, 1].map(|i| self.at[i] + creature[i] * PITCH[i])
    }

    /// Pictures from step to step: fewer the fewer they are.
    fn pace(&self) -> u32 {
        2 + self.left.count_ones() / 3
    }

    fn march(&mut self) {
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        self.wait = self.pace();
        self.steps += 1;
        let turns = self.creatures().any(|k| {
            let x = self.corner(k)[0] + self.way;
            x < FIELD[0] || x + SIZE[0] > FIELD[1]
        });
        if turns {
            self.way = -self.way;
            self.at[1] += 3;
        } else {
            self.at[0] += self.way;
        }
    }

    /// Whether a shelter is at `p`; what it loses then is gone.
    fn shelter_hit(&mut self, p: [i32; 2]) -> bool {
        for (left, x) in self.shelters.iter_mut().zip(SHELTERS) {
            let q = [p[0] - x, p[1] - SHELTER_Y];
            let within = |q: [i32; 2]| (0..2).all(|i| (0..SHELTER[i]).contains(&q[i]));
            let dot = |q: [i32; 2]| 1_u128 << (q[1] * SHELTER[0] + q[0]);
            if within(q) && *left & dot(q) != 0 {
                for v in -1..=1 {
                    for u in -1..=1 {
                        let r = [q[0] + u, q[1] + v];
                        if within(r) {
                            *left &= !dot(r);
                        }
                    }
                }
                return true;
            }
        }
        false
    }

    /// The shot goes up, and what it meets is gone.
    fn shoot(&mut self) {
        let Some(mut shot) = self.shot.take() else {
            return;
        };
        for _ in 0..3 {
            shot[1] -= 1;
            let met = self.creatures().find(|k| {
                let c = self.corner(*k);
                (0..2).all(|i| (c[i]..c[i] + SIZE[i]).contains(&shot[i]))
            });
            if let Some(k) = met {
                self.left &= !bit(k);
                self.score += [30, 20, 20, 10, 10][k[1] as usize];
                return;
            }
            if shot[1] < 12 || self.shelter_hit(shot) {
                return;
            }
        }
        self.shot = Some(shot);
    }

    fn bomb(&mut self, n: u32) {
        for k in 0..self.bombs.len() {
            let roll = unit(hash3(n, k as u32, 1978));
            let Some([x, y]) = self.bombs[k] else {
                if roll < 0.02 {
                    let lowest = self.lowest();
                    if let Some(from) = lowest.get((roll * 50.0 * lowest.len() as f32) as usize) {
                        let [x, y] = self.corner(*from);
                        self.bombs[k] = Some([x + SIZE[0] / 2, y + SIZE[1]]);
                    }
                }
                continue;
            };
            let to = [x, y + 1];
            let struck =
                to[1] >= GROUND - CANNON[1] && (to[0] - self.cannon).abs() <= CANNON[0] / 2;
            if struck {
                self.hit = PAUSE;
                self.lives -= 1;
            }
            let over = struck || to[1] >= GROUND || self.shelter_hit(to);
            self.bombs[k] = (!over).then_some(to);
        }
    }

    /// The lowest creature of each column.
    fn lowest(&self) -> Vec<[i32; 2]> {
        let of = |c: i32| self.creatures().filter(|k| k[0] == c).max_by_key(|k| k[1]);
        (0..COLUMNS).filter_map(of).collect()
    }

    /// The cannon gets out of a bomb's way, or under where a creature will be, and shoots.
    fn aim(&mut self) {
        let near = self
            .bombs
            .iter()
            .flatten()
            .filter(|b| b[1] > GROUND - 24 && (b[0] - self.cannon).abs() <= CANNON[0] / 2 + 2);
        let away = near
            .max_by_key(|b| b[1])
            .map(|b| if b[0] > self.cannon { -1 } else { 1 });
        let speed = self.way as f32 / (self.pace() + 1) as f32;
        let meets = |k: &[i32; 2]| {
            let [x, y] = self.corner(*k);
            let rises = (GROUND - CANNON[1] - y) as f32 / 3.0;
            x + SIZE[0] / 2 + (speed * rises) as i32
        };
        let off = self.lowest().into_iter().map(|k| meets(&k) - self.cannon);
        let off = off.min_by_key(|d| d.abs()).unwrap_or(0);
        let go = away.unwrap_or(off.signum());
        let half = CANNON[0] / 2;
        self.cannon = (self.cannon + go).clamp(FIELD[0] + half, FIELD[1] - half);
        self.loads = self.loads.saturating_sub(1);
        if self.shot.is_none() && self.loads == 0 && off.abs() <= 1 {
            self.loads = 34;
            self.shot = Some([self.cannon, GROUND - CANNON[1]]);
        }
    }

    /// The next picture; `false` once the game is over.
    fn go_on(&mut self, n: u32) -> bool {
        if self.hit > 0 {
            self.hit -= 1;
            if self.hit == 0 {
                self.bombs = [None; 3];
                self.shot = None;
            }
            return self.hit > 0 || self.lives > 0;
        }
        self.march();
        self.shoot();
        self.bomb(n);
        self.aim();
        let landed = self
            .creatures()
            .any(|k| self.corner(k)[1] + SIZE[1] > SHELTER_Y);
        self.left != 0 && !landed
    }
}

fn played() -> &'static [Moment] {
    static GAME: OnceLock<Vec<Moment>> = OnceLock::new();
    GAME.get_or_init(|| {
        let mut now = Moment::new();
        let mut all = vec![now.clone(); 30];
        for n in 0..9000 {
            if !now.go_on(n) {
                break;
            }
            all.push(now.clone());
        }
        let end = vec![now; PAUSE as usize];
        all.into_iter().chain(end).collect()
    })
}

/// The game `t` seconds in.
pub fn picture(t: f32) -> Canvas {
    let now = frame(played(), t);
    let mut c = Canvas::new(0x04040c);
    for k in 0..40 {
        let at = |i: u32, size: u32| (hash3(k, i, 7) % size) as i32;
        c.dot(at(0, 128), at(1, 80), 0x565a78);
    }
    let on = |letter: u8, c: u32| (letter == b'#').then_some(c);
    for k in now.creatures() {
        let kind = [0, 1, 1, 2, 2][k[1] as usize];
        let mut rows = CREATURES[kind];
        if now.steps % 2 == 1 {
            // The other step: their feet the other way.
            rows[5] = ["#.#..#.#", "#......#", ".##..##."][kind];
        }
        c.figure(&rows, now.corner(k), |l| on(l, COLOURS[kind]));
    }
    for (left, x) in now.shelters.iter().zip(SHELTERS) {
        for k in (0..SHELTER[0] * SHELTER[1]).filter(|k| left >> k & 1 == 1) {
            c.dot(x + k % SHELTER[0], SHELTER_Y + k / SHELTER[0], 0x58d050);
        }
    }
    let [w, h] = CANNON;
    let corner = [now.cannon - w / 2, GROUND - h];
    if now.hit > 0 {
        for k in 0..18 {
            let at = |i: u32, size: i32| (hash3(k, i, now.hit / 4) % size as u32) as i32;
            c.dot(corner[0] + at(0, w), corner[1] + at(1, h), 0xffb050);
        }
    } else {
        c.block([corner[0], corner[1] + 2], [w, h - 2], 0x60e8a0);
        c.block([now.cannon - 1, corner[1]], [3, 2], 0x60e8a0);
    }
    c.block([FIELD[0], GROUND], [FIELD[1] - FIELD[0], 1], 0x58d050);
    if let Some([x, y]) = now.shot {
        c.block([x, y], [1, 4], 0xffffff);
    }
    for [x, y] in now.bombs.into_iter().flatten() {
        for k in 0..4 {
            c.dot(x + (y / 2 + k) % 2, y - k, 0xffe060);
        }
    }
    c.number(now.score, [66, 6], 0xf0f0f0);
    for k in 1..now.lives as i32 {
        c.block([108 - 8 * k, 8], [6, 3], 0x60e8a0);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cannon_shoots_most_of_them_down() {
        let game = played();
        let end = game.last().unwrap();
        println!(
            "{} s, {} left, {} lives",
            game.len() / 30,
            end.left.count_ones(),
            end.lives
        );
        assert!((900..9000).contains(&game.len()), "{}", game.len());
        assert!(end.left.count_ones() < 12, "{}", end.left.count_ones());
        for now in game {
            assert!((FIELD[0]..FIELD[1]).contains(&now.cannon));
            for k in now.creatures() {
                let x = now.corner(k)[0];
                assert!(x >= FIELD[0] && x + SIZE[0] <= FIELD[1]);
            }
        }
    }
}
