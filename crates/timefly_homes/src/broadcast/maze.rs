//! A game in a maze: a round eater clears it of its dots while four ghosts hunt it, or, when it
//! has had one of the large dots, flee from it for a while.

use std::collections::VecDeque;
use std::sync::OnceLock;

use timefly_texgen::hash3;

use super::canvas::{Canvas, frame};

/// Walls (`#`), dots (`.` and the large `o`) and the door of the ghosts' den (`-`).
const MAZE: [&str; TALL] = [
    "###################",
    "#........#........#",
    "#o##.###.#.###.##o#",
    "#.................#",
    "#.##.#.#####.#.##.#",
    "#....#.......#....#",
    "####.#.##-##.#.####",
    "    ...#   #...    ",
    "####.#.#####.#.####",
    "#....#.......#....#",
    "#.##.#.#####.#.##.#",
    "#o...............o#",
    "###################",
];
const LONG: usize = 19;
const TALL: usize = 13;
/// A tile's side (dots), and where the maze is in the picture.
const TILE: i32 = 6;
const LEFT: i32 = 7;
const TOP: i32 = 14;
const DOOR: Tile = [9, 6];
const DEN: Tile = [9, 7];
const START: Tile = [9, 9];
/// The ways to go: right, down, left and up.
const WAYS: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
const CORNERS: [Tile; 4] = [[17, 1], [1, 1], [17, 11], [1, 11]];
const GHOSTS: [u32; 4] = [0xe8423a, 0xf2a0c8, 0x46d0dc, 0xf0a040];
/// How many pictures the ghosts are afraid for, and an end or a loss is shown for.
const FEAR: u32 = 190;
const PAUSE: u32 = 50;

type Tile = [i32; 2];
/// A number for each tile.
type Field = [u8; LONG * TALL];
const FAR: u8 = u8::MAX;

fn index([x, y]: Tile) -> usize {
    y as usize * LONG + x as usize
}

/// The next tile that way; the maze's two sides are joined.
fn next([x, y]: Tile, way: usize) -> Tile {
    let [dx, dy] = WAYS[way];
    [(x + dx).rem_euclid(LONG as i32), y + dy]
}

fn letter([x, y]: Tile) -> u8 {
    MAZE[y as usize].as_bytes()[x as usize]
}

fn open(tile: Tile, door: bool) -> bool {
    match letter(tile) {
        b'#' => false,
        b'-' => door,
        _ => true,
    }
}

/// How many steps it is to each tile from `from`, over tiles that `may` be stepped on after so
/// many steps.
fn steps(from: Tile, may: impl Fn(Tile, u8) -> bool) -> Field {
    let mut field = [FAR; LONG * TALL];
    field[index(from)] = 0;
    let mut queue = VecDeque::from([from]);
    while let Some(tile) = queue.pop_front() {
        let on = field[index(tile)] + 1;
        for to in (0..4).map(|w| next(tile, w)) {
            if field[index(to)] == FAR && may(to, on) {
                field[index(to)] = on;
                queue.push_back(to);
            }
        }
    }
    field
}

/// One who goes about the maze, in dots from its corner.
#[derive(Copy, Clone, Debug)]
struct Walker {
    at: [i32; 2],
    way: usize,
}

impl Walker {
    fn new(tile: Tile, way: usize) -> Self {
        Self {
            at: tile.map(|k| k * TILE),
            way,
        }
    }

    /// The tile it stands on, if it is not between two.
    fn tile(&self) -> Option<Tile> {
        let on = self.at.iter().all(|k| k % TILE == 0);
        on.then(|| self.nearest())
    }

    fn nearest(&self) -> Tile {
        let [x, y] = self.at.map(|k| (k + TILE / 2) / TILE);
        [x % LONG as i32, y]
    }

    fn step(&mut self) {
        let [dx, dy] = WAYS[self.way];
        let round = LONG as i32 * TILE;
        self.at = [(self.at[0] + dx).rem_euclid(round), self.at[1] + dy];
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum Mood {
    /// In the den for so many more pictures.
    Waits(u32),
    Hunts,
    Flees,
    /// Eaten: only its eyes go home.
    Eyes,
}

/// What the picture is of.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Scene {
    Play,
    Caught(u32),
    Cleared(u32),
}

/// The game at one moment.
#[derive(Clone, Debug)]
pub struct Moment {
    eater: Walker,
    ghosts: [(Walker, Mood); 4],
    /// The tiles whose dots are left.
    dots: [u32; TALL],
    fear: u32,
    score: u32,
    lives: u32,
    scene: Scene,
}

impl Moment {
    fn new() -> Self {
        let row = |row: &str| {
            let dots = row.bytes().enumerate().filter(|(_, c)| b".o".contains(c));
            dots.map(|(x, _)| 1 << x).sum()
        };
        let mut new = Self {
            eater: Walker::new(START, 2),
            ghosts: [(Walker::new(DEN, 3), Mood::Hunts); 4],
            dots: MAZE.map(row),
            fear: 0,
            score: 0,
            lives: 3,
            scene: Scene::Play,
        };
        new.line_up();
        new
    }

    /// Everyone back where they start.
    fn line_up(&mut self) {
        self.eater = Walker::new(START, 2);
        self.fear = 0;
        for (k, ghost) in self.ghosts.iter_mut().enumerate() {
            let tile = [8 + k as i32 % 3, DEN[1]];
            *ghost = (Walker::new(tile, 3), Mood::Waits(30 + 70 * k as u32));
        }
    }

    fn dot(&self, [x, y]: Tile) -> bool {
        self.dots[y as usize] >> x & 1 == 1
    }

    /// Which way the eater goes from `tile`: to a ghost that flees or the nearest dot it can
    /// reach before a hunter does, else away from them.
    fn eaters_way(&self, tile: Tile) -> usize {
        let mut danger = [FAR; LONG * TALL];
        for (ghost, _) in self.ghosts.iter().filter(|g| g.1 == Mood::Hunts) {
            let near = steps(ghost.nearest(), |t, _| open(t, false));
            danger
                .iter_mut()
                .zip(near)
                .for_each(|(d, n)| *d = (*d).min(n));
        }
        let may = |t: Tile, on: u8| open(t, false) && danger[index(t)] > on.saturating_add(1);
        let reach = steps(tile, may);
        let prey = (self.ghosts.iter())
            .filter(|g| g.1 == Mood::Flees)
            .map(|g| g.0.nearest())
            .filter(|t| reach[index(*t)] < 7);
        let tiles = (0..TALL as i32).flat_map(|y| (0..LONG as i32).map(move |x| [x, y]));
        let nearest = |t: &Tile| reach[index(*t)];
        let goal = prey
            .min_by_key(nearest)
            .or(tiles.filter(|t| self.dot(*t)).min_by_key(nearest))
            .filter(|t| (1..FAR).contains(&reach[index(*t)]));
        let ways = (0..4).filter(|w| open(next(tile, *w), false));
        if let Some(goal) = goal {
            let back = steps(goal, |t, _| reach[index(t)] != FAR);
            let to = |w: &usize| back[index(next(tile, *w))];
            ways.min_by_key(to).unwrap_or(self.eater.way)
        } else {
            let from = |w: &usize| danger[index(next(tile, *w))];
            ways.max_by_key(from).unwrap_or(self.eater.way)
        }
    }

    /// Which way the ghost `k` goes from `tile` at the picture `n`; it never turns back.
    fn ghosts_way(&self, k: usize, tile: Tile, n: u32) -> usize {
        let (ghost, mood) = self.ghosts[k];
        let eater = self.eater.nearest();
        let inside = tile[1] == DEN[1] && (8..=10).contains(&tile[0]) || tile == DOOR;
        let door = inside || mood == Mood::Eyes;
        let goal = match mood {
            Mood::Eyes => DEN,
            _ if inside => [DOOR[0], DOOR[1] - 1],
            // Now and then they all let go of it for a while.
            _ if n % 600 < 150 => CORNERS[k],
            _ if k == 1 => {
                // It heads the eater off.
                let ahead = (0..3).fold(eater, |t, _| {
                    let on = next(t, self.eater.way);
                    if open(on, false) { on } else { t }
                });
                if ahead == tile { eater } else { ahead }
            }
            _ => eater,
        };
        let off = steps(goal, |t, _| open(t, door));
        let ways: Vec<usize> = (0..4)
            .filter(|w| open(next(tile, *w), door))
            .filter(|w| inside || *w != (ghost.way + 2) % 4)
            .collect();
        let roll = hash3(n, k as u32, 1980) as usize;
        let strays = !inside && mood == Mood::Hunts && roll % 8 < k;
        let distance = |w: &usize| off[index(next(tile, *w))];
        let chosen = if strays || mood == Mood::Flees && !inside && roll.is_multiple_of(3) {
            ways.get((roll >> 8) % ways.len().max(1)).copied()
        } else if mood == Mood::Flees && !inside {
            ways.into_iter().max_by_key(distance)
        } else {
            ways.into_iter().min_by_key(distance)
        };
        chosen.unwrap_or((ghost.way + 2) % 4)
    }

    /// The eater goes on, and eats what it comes to.
    fn eat(&mut self) {
        if let Some(tile) = self.eater.tile() {
            if self.dot(tile) {
                self.dots[tile[1] as usize] &= !(1 << tile[0]);
                self.score += 10;
                if letter(tile) == b'o' {
                    self.score += 40;
                    self.fear = FEAR;
                    for (_, mood) in &mut self.ghosts {
                        if *mood == Mood::Hunts {
                            *mood = Mood::Flees;
                        }
                    }
                }
            }
            self.eater.way = self.eaters_way(tile);
        }
        self.eater.step();
    }

    /// The ghost `k` goes on.
    fn haunt(&mut self, k: usize, n: u32) {
        let paces = match &mut self.ghosts[k].1 {
            Mood::Waits(0) => {
                self.ghosts[k].1 = Mood::Hunts;
                0
            }
            Mood::Waits(more) => {
                *more -= 1;
                0
            }
            Mood::Hunts => u32::from(!n.is_multiple_of(8)),
            Mood::Flees => n % 2,
            Mood::Eyes => 2,
        };
        for _ in 0..paces {
            if let Some(tile) = self.ghosts[k].0.tile() {
                if self.ghosts[k].1 == Mood::Eyes && tile == DEN {
                    self.ghosts[k].1 = Mood::Waits(20);
                    return;
                }
                self.ghosts[k].0.way = self.ghosts_way(k, tile, n);
            }
            self.ghosts[k].0.step();
        }
    }

    /// The next picture; `false` once the game is over.
    fn go_on(&mut self, n: u32) -> bool {
        match &mut self.scene {
            Scene::Cleared(left) | Scene::Caught(left) if *left > 0 => *left -= 1,
            Scene::Cleared(_) => return false,
            Scene::Caught(_) => {
                if self.lives == 0 {
                    return false;
                }
                self.scene = Scene::Play;
                self.line_up();
            }
            Scene::Play => {
                self.eat();
                for k in 0..4 {
                    self.haunt(k, n);
                }
                self.fear = self.fear.saturating_sub(1);
                self.meet();
                if self.dots == [0; TALL] {
                    self.scene = Scene::Cleared(PAUSE);
                }
            }
        }
        true
    }

    /// What comes of the eater and a ghost in one place.
    fn meet(&mut self) {
        for (ghost, mood) in &mut self.ghosts {
            if self.fear == 0 && *mood == Mood::Flees {
                *mood = Mood::Hunts;
            }
            let [dx, dy] = [0, 1].map(|i| (ghost.at[i] - self.eater.at[i]).abs());
            if dx + dy > 3 {
                continue;
            }
            match mood {
                Mood::Flees => {
                    *mood = Mood::Eyes;
                    self.score += 200;
                }
                Mood::Hunts => {
                    self.lives -= 1;
                    self.scene = Scene::Caught(PAUSE);
                    return;
                }
                _ => {}
            }
        }
    }
}

/// The whole game, a picture at a time.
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
        all
    })
}

/// The maze's walls, bright along the ways between them.
fn walls(bright: u32) -> Canvas {
    let mut c = Canvas::new(0x050508);
    for (y, row) in (0..).zip(MAZE) {
        for (x, letter) in (0..).zip(row.bytes()) {
            let at = [LEFT + x * TILE, TOP + y * TILE];
            if letter == b'-' {
                c.block([at[0], at[1] + 2], [TILE, 2], 0xe8b8c8);
            }
            if letter != b'#' {
                continue;
            }
            c.block(at, [TILE, TILE], 0x0c0f3c);
            for [dx, dy] in WAYS {
                let to = [x + dx, y + dy];
                let within = (0..LONG as i32).contains(&to[0]) && (0..TALL as i32).contains(&to[1]);
                if !within || self::letter(to) == b'#' {
                    continue;
                }
                let far = TILE - 1;
                let size = [
                    if dx == 0 { TILE } else { 1 },
                    if dy == 0 { TILE } else { 1 },
                ];
                c.block(
                    [at[0] + far * dx.max(0), at[1] + far * dy.max(0)],
                    size,
                    bright,
                );
            }
        }
    }
    c
}

const GHOST: [&str; 6] = [".####.", "######", "#ew#ew", "#ww#ww", "######", "#.##.#"];

/// The game `t` seconds in.
pub fn picture(t: f32) -> Canvas {
    static WALLS: OnceLock<[Canvas; 2]> = OnceLock::new();
    let now = frame(played(), t);
    let blinks = matches!(now.scene, Scene::Cleared(left) if left / 8 % 2 == 1);
    let walls = WALLS.get_or_init(|| [walls(0x3b55ff), walls(0xe8ecff)]);
    let mut c = walls[usize::from(blinks)].clone();
    let place = |at: [i32; 2]| [LEFT + at[0], TOP + at[1]];
    for y in 0..TALL as i32 {
        for x in (0..LONG as i32).filter(|x| now.dot([*x, y])) {
            let [px, py] = place([x * TILE, y * TILE]);
            if letter([x, y]) == b'o' {
                if ((t * 4.0) as u32).is_multiple_of(2) {
                    c.spot([px + 1, py + 1], 4, 0xffd9b0, |_, _| false);
                }
            } else {
                c.block([px + 2, py + 2], [2, 2], 0xe8b890);
            }
        }
    }
    let on = (t * 10.0) as u32;
    // Its mouth opens and shuts, and opens all round when it is caught.
    let mouth = match now.scene {
        Scene::Caught(left) => 1.0 + 7.0 * (1.0 - left as f32 / PAUSE as f32),
        _ => [0.2, 1.0, 1.6, 1.0][on as usize % 4],
    };
    let [dx, dy] = WAYS[now.eater.way].map(|k| k as f32);
    c.spot(place(now.eater.at), TILE, 0xffe02e, |x, y| {
        let turned = (x * dx + y * dy).atan2(x * dy - y * dx) - std::f32::consts::FRAC_PI_2;
        turned.abs() < mouth / 2.0 || mouth > 7.5
    });
    if now.scene == Scene::Play {
        for ((ghost, mood), colour) in now.ghosts.iter().zip(GHOSTS) {
            let ends = now.fear < 60 && now.fear / 8 % 2 == 1;
            let body = match mood {
                Mood::Flees if ends => Some(0xe8ecff),
                Mood::Flees => Some(0x2f46e0),
                Mood::Eyes => None,
                _ => Some(colour),
            };
            c.figure(&GHOST, place(ghost.at), |letter| match letter {
                b'#' => body,
                b'w' => Some(0xf4f4ff),
                b'e' => Some(0x2030a0),
                _ => None,
            });
        }
    }
    // The tunnel's ends are outside the maze.
    c.block([0, TOP], [LEFT, TILE * TALL as i32], 0x050508);
    c.block(
        [LEFT + LONG as i32 * TILE, TOP],
        [LEFT, TILE * TALL as i32],
        0x050508,
    );
    c.number(now.score, [70, 6], 0xf4f4ff);
    for k in 0..now.lives.saturating_sub(1) {
        c.spot([100 - 7 * k as i32, 6], 5, 0xffe02e, |x, y| {
            x < 0.0 && y.abs() < -x
        });
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dot_can_be_reached() {
        let all = steps(START, |t, _| open(t, false));
        let start = Moment::new();
        for y in 0..TALL as i32 {
            for x in 0..LONG as i32 {
                assert_eq!(MAZE[y as usize].len(), LONG);
                assert!(!start.dot([x, y]) || all[index([x, y])] < FAR, "{x} {y}");
            }
        }
    }

    /// Nobody walks through a wall, most dots are eaten, and some ghosts are.
    #[test]
    fn the_eater_keeps_to_the_ways_and_eats() {
        let game = played();
        let seconds = game.len() as f32 / super::super::canvas::GAME_HZ;
        let (start, end) = (&game[0], game.last().unwrap());
        let left = |m: &Moment| m.dots.iter().map(|r| r.count_ones()).sum::<u32>();
        println!(
            "{seconds} s, {} of {} dots left, {end:?}",
            left(end),
            left(start)
        );
        assert!((30.0..299.0).contains(&seconds), "{seconds}");
        assert!(left(end) * 3 < left(start), "{} left", left(end));
        assert!(
            game.iter()
                .any(|m| m.ghosts.iter().any(|g| g.1 == Mood::Eyes))
        );
        for pair in game[29..].windows(2) {
            let [a, b] = [&pair[0], &pair[1]];
            assert!(open(b.eater.nearest(), false));
            assert!(b.ghosts.iter().all(|g| open(g.0.nearest(), true)));
            if a.scene == Scene::Play && b.scene == Scene::Play {
                let moved = [0, 1].map(|i| (a.eater.at[i] - b.eater.at[i]).abs());
                assert!(moved[0] + moved[1] == 1 || moved[0] > 100, "{moved:?}");
            }
        }
    }
}
