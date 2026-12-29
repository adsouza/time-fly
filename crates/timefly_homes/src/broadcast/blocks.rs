//! A game of falling blocks: seven shapes of four squares each come down a well one by one, and a
//! row that is full goes.

use std::sync::OnceLock;

use timefly_texgen::hash3;

use super::canvas::{Canvas, GAME_HZ};

const LONG: usize = 10;
const TALL: usize = 18;
/// A square's side (dots), and where the well is in the picture.
const SIDE: i32 = 5;
const LEFT: i32 = 39;
const TOP: i32 = 3;
/// The shapes, as squares right and down, and their colours.
const SHAPES: [[[i32; 2]; 4]; 7] = [
    [[0, 0], [1, 0], [2, 0], [3, 0]],
    [[0, 0], [1, 0], [0, 1], [1, 1]],
    [[0, 0], [1, 0], [2, 0], [1, 1]],
    [[0, 0], [1, 0], [2, 0], [0, 1]],
    [[0, 0], [1, 0], [2, 0], [2, 1]],
    [[1, 0], [2, 0], [0, 1], [1, 1]],
    [[0, 0], [1, 0], [1, 1], [2, 1]],
];
const COLOURS: [u32; 7] = [
    0x4cc8e8, 0xf0d040, 0xb060d8, 0xf09038, 0x4868e8, 0x58c850, 0xe84848,
];
/// The stack is never higher than this, and a game no longer than so many shapes.
const HIGHEST: usize = 10;
const MOST: u32 = 90;
/// How many pictures a shape lies before the next comes, a full row flashes, and the well takes
/// to fill at the end.
const LIES: u32 = 5;
const FLASH: u32 = 12;
const CURTAIN: u32 = 80;

/// The well: for each square 0, or the number of its shape from 1.
type Well = [[u8; LONG]; TALL];

/// `shape` turned `turns` quarters, its left and top squares at 0.
fn turned(shape: usize, turns: u32) -> [[i32; 2]; 4] {
    let mut squares = SHAPES[shape];
    for _ in 0..turns {
        squares = squares.map(|[x, y]| [-y, x]);
    }
    let least = [0, 1].map(|i| squares.iter().map(|s| s[i]).min().unwrap_or(0));
    squares.map(|[x, y]| [x - least[0], y - least[1]])
}

fn fits(well: &Well, squares: &[[i32; 2]; 4], [x, y]: [i32; 2]) -> bool {
    squares.iter().all(|[u, v]| {
        let (u, v) = (u + x, v + y);
        (0..LONG as i32).contains(&u)
            && (0..TALL as i32).contains(&v)
            && well[v as usize][u as usize] == 0
    })
}

/// How a shape comes down.
#[derive(Clone, Debug)]
struct Drop {
    /// The picture it starts at.
    from: u32,
    well: Well,
    shape: usize,
    turns: u32,
    /// Where its corner comes to lie.
    to: [i32; 2],
    /// The rows it fills.
    full: Vec<usize>,
    rows: u32,
    score: u32,
}

/// `well` with the squares in it, and the rows that are full then.
fn laid(well: &Well, squares: &[[i32; 2]; 4], [x, y]: [i32; 2], c: u8) -> (Well, Vec<usize>) {
    let mut well = *well;
    for [u, v] in squares {
        well[(v + y) as usize][(u + x) as usize] = c;
    }
    let full = (0..TALL).filter(|r| !well[*r].contains(&0)).collect();
    (well, full)
}

fn without(well: &Well, full: &[usize]) -> Well {
    let mut new = [[0; LONG]; TALL];
    let kept = (0..TALL).rev().filter(|r| !full.contains(r));
    for (to, from) in (0..TALL).rev().zip(kept) {
        new[to] = well[from];
    }
    new
}

fn heights(well: &Well) -> [usize; LONG] {
    std::array::from_fn(|x| {
        let top = (0..TALL).find(|y| well[*y][x] != 0);
        TALL - top.unwrap_or(TALL)
    })
}

/// How bad a well is to play on in: high, uneven, or with holes.
fn trouble(well: &Well, gone: usize) -> f32 {
    let high = heights(well);
    let holes = (0..LONG)
        .flat_map(|x| (TALL - high[x]..TALL).filter(move |y| well[*y][x] == 0))
        .count();
    let uneven: usize = high.windows(2).map(|h| h[0].abs_diff(h[1])).sum();
    let sum: usize = high.iter().sum();
    0.51 * sum as f32 + 0.36 * holes as f32 + 0.18 * uneven as f32 - 0.76 * gone as f32
}

/// Where a player lays `shape`: mostly the best place, now and then the next best.
fn choice(well: &Well, shape: usize, n: u32) -> Option<(u32, [i32; 2])> {
    let mut places = Vec::new();
    for turns in 0..4 {
        let squares = turned(shape, turns);
        for x in 0..LONG as i32 {
            let down = (0..TALL as i32).take_while(|y| fits(well, &squares, [x, *y]));
            if let Some(y) = down.last() {
                let (new, full) = laid(well, &squares, [x, y], 1);
                let new = without(&new, &full);
                places.push((trouble(&new, full.len()), turns, [x, y]));
            }
        }
    }
    places.sort_by(|a, b| a.0.total_cmp(&b.0));
    let slips = usize::from(hash3(n, 1, 1984).is_multiple_of(16));
    places.get(slips).map(|p| (p.1, p.2))
}

/// How far down a shape is after `n` pictures: slowly at first, then it is dropped.
fn row(n: u32) -> i32 {
    if n < 24 { n as i32 / 3 } else { n as i32 - 16 }
}

impl Drop {
    /// How many pictures it takes to come down.
    fn falls(&self) -> u32 {
        (0..).find(|n| row(*n) >= self.to[1]).unwrap_or(0)
    }

    fn lasts(&self) -> u32 {
        self.falls() + LIES + if self.full.is_empty() { 0 } else { FLASH }
    }

    /// The shape and its place `n` pictures in: it is turned once and pushed to its side.
    fn at(&self, n: u32) -> ([[i32; 2]; 4], [i32; 2]) {
        let turns = if n < 5 { 0 } else { self.turns };
        let squares = turned(self.shape, turns);
        let wide = squares.iter().map(|s| s[0]).max().unwrap_or(0);
        let start = 4.min(LONG as i32 - 1 - wide);
        let pushed = n as i32 / 2;
        let x = start + (self.to[0] - start).clamp(-pushed, pushed);
        (
            squares,
            [x.min(LONG as i32 - 1 - wide), row(n).min(self.to[1])],
        )
    }
}

/// The whole game: every shape, and the picture it ends at.
fn played() -> &'static (Vec<Drop>, u32) {
    static GAME: OnceLock<(Vec<Drop>, u32)> = OnceLock::new();
    GAME.get_or_init(|| {
        let mut well = [[0; LONG]; TALL];
        let (mut from, mut rows, mut score) = (0, 0, 0);
        let mut drops = Vec::new();
        for n in 0..MOST {
            let shape = shape(n);
            let high = heights(&well).into_iter().max().unwrap_or(0);
            let Some((turns, to)) = choice(&well, shape, n).filter(|_| high <= HIGHEST) else {
                break;
            };
            let (new, full) = laid(&well, &turned(shape, turns), to, shape as u8 + 1);
            let drop = Drop {
                from,
                well,
                shape,
                turns,
                to,
                full,
                rows,
                score,
            };
            from += drop.lasts();
            rows += drop.full.len() as u32;
            score += [4, 40, 100, 300, 1200][drop.full.len()];
            well = without(&new, &drop.full);
            drops.push(drop);
        }
        (drops, from)
    })
}

/// The shape that comes as the `n`th; not the same three times.
fn shape(n: u32) -> usize {
    let roll = |n: u32| hash3(n, 0, 1984) as usize % 7;
    if n > 1 && roll(n) == roll(n - 1) && roll(n) == roll(n - 2) {
        (roll(n) + 3) % 7
    } else {
        roll(n)
    }
}

/// A square with its light and dark edges.
fn square(c: &mut Canvas, [x, y]: [i32; 2], colour: u32) {
    let half = (colour >> 1) & 0x7f7f7f;
    c.block([x, y], [SIDE, SIDE], half);
    c.block([x, y], [SIDE - 1, SIDE - 1], colour);
    c.block([x, y], [SIDE - 1, 1], half + 0x808080);
}

fn in_well([x, y]: [i32; 2]) -> [i32; 2] {
    [LEFT + x * SIDE, TOP + y * SIDE]
}

/// The game `t` seconds in.
pub fn picture(t: f32) -> Canvas {
    let (drops, ends) = played();
    let n = (t.max(0.0) * GAME_HZ) as u32 % (ends + CURTAIN);
    let mut c = Canvas::new(0x1c2440);
    for y in (0..96).step_by(8) {
        for x in (0..128).step_by(8) {
            c.block([x + 2 + y % 16 / 4, y + 2], [2, 2], 0x2a3560);
        }
    }
    let (wide, high) = (LONG as i32 * SIDE, TALL as i32 * SIDE);
    c.block([LEFT - 2, TOP], [wide + 4, high + 2], 0xb8bccc);
    c.block([LEFT, TOP], [wide, high], 0x06070c);
    let k = drops.partition_point(|d| d.from <= n).max(1) - 1;
    let drop = &drops[k];
    let on = (n - drop.from).min(drop.lasts());
    let squares = turned(drop.shape, drop.turns);
    let down = on >= drop.falls();
    let well = if down {
        laid(&drop.well, &squares, drop.to, drop.shape as u8 + 1).0
    } else {
        drop.well
    };
    let flash = down && (on - drop.falls()) / 3 % 2 == 1;
    for (y, row) in well.iter().enumerate() {
        let white = flash && drop.full.contains(&y);
        for (x, s) in row.iter().enumerate().filter(|s| *s.1 != 0) {
            let colour = if white {
                0xffffff
            } else {
                COLOURS[*s as usize - 1]
            };
            square(&mut c, in_well([x as i32, y as i32]), colour);
        }
    }
    if !down {
        let (squares, [x, y]) = drop.at(on);
        for [u, v] in squares {
            square(&mut c, in_well([u + x, v + y]), COLOURS[drop.shape]);
        }
    }
    if n >= *ends {
        // The well fills from below.
        let filled = ((n - ends) as i32).min(TALL as i32);
        for y in TALL as i32 - filled..TALL as i32 {
            for x in 0..LONG as i32 {
                square(&mut c, in_well([x, y]), 0x7c8298);
            }
        }
    }
    // The next shape, and the score with the number of rows.
    for y in [20, 48, 66] {
        c.block([95, y], [28, if y == 20 { 18 } else { 10 }], 0x06070c);
    }
    for [x, y] in turned(shape(k as u32 + 1), 0) {
        square(
            &mut c,
            [99 + x * SIDE, 24 + y * SIDE],
            COLOURS[shape(k as u32 + 1)],
        );
    }
    c.number(drop.score, [120, 51], 0xf0f0f0);
    c.number(drop.rows, [120, 69], 0x80e080);
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shape never goes through what lies there, rests on something, and rows go.
    #[test]
    fn shapes_come_down_by_the_rules() {
        let (drops, ends) = played();
        let last = drops.last().unwrap();
        println!(
            "{} shapes, {} rows, {} s",
            drops.len(),
            last.rows,
            ends / 30
        );
        assert!(drops.len() > 30 && last.rows > 10);
        for drop in drops {
            for n in 0..=drop.falls() {
                let (squares, at) = drop.at(n);
                assert!(fits(&drop.well, &squares, at), "{n}: {drop:?}");
            }
            let (squares, at) = drop.at(drop.falls());
            assert_eq!(at, drop.to);
            assert!(!fits(&drop.well, &squares, [at[0], at[1] + 1]));
        }
        for pair in drops.windows(2) {
            assert_eq!(pair[1].rows - pair[0].rows, pair[0].full.len() as u32);
            assert!(pair[1].well.iter().all(|row| row.contains(&0)));
        }
    }
}
