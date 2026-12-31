//! What is on television: the news of about 1950, read by two people in turn; a game of Pong, which
//! people played on their sets from 1972 on; the games in colour that came after it; and, today,
//! Time Fly. Each is drawn a frame at a time from the time alone, so that every set that has it on
//! shows the same.

mod blocks;
mod bricks;
mod canvas;
mod desk;
mod invaders;
pub(crate) mod keys;
mod laptop;
mod maze;
mod runner;
mod screen;
mod time_fly;

use std::sync::OnceLock;

use bevy_math::{Vec2, vec2};
use timefly_core::deep_time::YearCe;
use timefly_texgen::{hash3, ramp, smooth, unit};

use crate::patch::Surface;
use crate::style::Dice;
use canvas::{Canvas, GAME_HZ};

/// The size (texels) of a picture on a tube.
const WIDE: u32 = 128;
const HIGH: u32 = 96;

/// From when on sets are flat and wide.
pub const FLAT_FROM_CE: YearCe = YearCe(2008.0);

/// What a set shows.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Programme {
    News,
    Pong,
    Maze,
    Blocks,
    Invaders,
    Bricks,
    Runner,
    /// This game, on a flat screen.
    TimeFly,
    /// The files, or a table of figures, of a computer in a shop about 1991.
    Files,
    Table,
    /// This game and a table by turns, on a laptop of today.
    Laptop,
}

impl Programme {
    pub const ALL: [Programme; 11] = [
        Programme::News,
        Programme::Pong,
        Programme::Maze,
        Programme::Blocks,
        Programme::Invaders,
        Programme::Bricks,
        Programme::Runner,
        Programme::TimeFly,
        Programme::Files,
        Programme::Table,
        Programme::Laptop,
    ];
    /// The games in colour, which the sets of about 1991 have one each of.
    pub const GAMES: [Programme; 5] = [
        Programme::Maze,
        Programme::Blocks,
        Programme::Invaders,
        Programme::Bricks,
        Programme::Runner,
    ];

    /// What a set of `year` shows.
    pub fn of(year: YearCe, dice: &mut Dice) -> Self {
        match year {
            y if y < YearCe(1965.0) => Programme::News,
            y if y < YearCe(1985.0) => Programme::Pong,
            y if y < FLAT_FROM_CE => dice.pick(&Self::GAMES),
            _ => Programme::TimeFly,
        }
    }

    /// How wide and high (texels) its picture is.
    pub fn size(self) -> [u32; 2] {
        match self {
            Programme::TimeFly => time_fly::SIZE,
            Programme::Laptop => laptop::SIZE,
            Programme::Files | Programme::Table => desk::SIZE,
            _ => [WIDE, HIGH],
        }
    }

    /// What `surface` shows, if it is a set's picture.
    pub fn on(surface: Surface) -> Option<Self> {
        match surface {
            Surface::OnAir(programme) => Some(programme),
            _ => None,
        }
    }

    /// How many pictures a second it needs.
    pub fn rate_hz(self) -> f32 {
        match self {
            Programme::News => 15.0,
            Programme::Pong => 30.0,
            Programme::Files | Programme::Table => desk::HZ,
            _ => GAME_HZ,
        }
    }

    /// Its picture `t` seconds in, as sRGB texels with alpha, from the top.
    pub fn picture(self, t: f32) -> Vec<u8> {
        let grey = |grey: f32| ([grey; 3], 0.05);
        // The games' colours are clean: they come by a cable.
        let game = |canvas: Canvas| move |x, y, _| (canvas.at(x, y), 0.02);
        match self {
            Programme::News => {
                let desk = NewsDesk::at(t);
                self.on_tube(t, |_, _, p| grey(desk.grey(p)))
            }
            Programme::Pong => {
                let game = Game::at(t);
                self.on_tube(t, |_, _, p| grey(game.grey(p)))
            }
            Programme::Maze => self.on_tube(t, game(maze::picture(t))),
            Programme::Blocks => self.on_tube(t, game(blocks::picture(t))),
            Programme::Invaders => self.on_tube(t, game(invaders::picture(t))),
            Programme::Bricks => self.on_tube(t, game(bricks::picture(t))),
            Programme::Runner => self.on_tube(t, game(runner::picture(t))),
            Programme::TimeFly => time_fly::picture(t),
            Programme::Laptop => laptop::picture(t),
            Programme::Files => desk::picture(false, t),
            Programme::Table => desk::picture(true, t),
        }
    }

    /// The picture whose texels have the colours, and as much snow, as `paint` says for each and
    /// its middle.
    fn on_tube(self, t: f32, paint: impl Fn(u32, u32, Vec2) -> ([f32; 3], f32)) -> Vec<u8> {
        let tick = (t * self.rate_hz()) as u32;
        let tube = TUBE.get_or_init(tube);
        let mut texels = Vec::with_capacity((WIDE * HIGH * 4) as usize);
        for y in 0..HIGH {
            for x in 0..WIDE {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let (colour, much) = paint(x, y, p);
                let snow = much * (unit(hash3(x, y, tick)) - 0.5);
                let shown = tube[(y * WIDE + x) as usize];
                let [r, g, b] =
                    colour.map(|c| (((c + snow) * shown).clamp(0.0, 1.0) * 255.0) as u8);
                texels.extend([r, g, b, 255]);
            }
        }
        texels
    }
}

static TUBE: OnceLock<Vec<f32>> = OnceLock::new();

/// How much of each texel a tube shows: less in every other line and towards its edges, nothing
/// past its round corners.
fn tube() -> Vec<f32> {
    let half = vec2(WIDE as f32, HIGH as f32) / 2.0;
    let round = 12.0;
    let shown = |k: u32| {
        let (x, y) = (k % WIDE, k / WIDE);
        let off = vec2(x as f32 + 0.5, y as f32 + 0.5) - half;
        let out = (off.abs() - (half - round)).max(Vec2::ZERO).length() - round;
        let line = if y % 2 == 0 { 1.0 } else { 0.86 };
        line * cover(out + 1.0) * (1.0 - 0.14 * (off / half).length_squared())
    };
    (0..WIDE * HIGH).map(shown).collect()
}

/// The share of a texel that a shape covers whose edge is `d` texels off, less than 0 inside.
fn cover(d: f32) -> f32 {
    (0.5 - d).clamp(0.0, 1.0)
}

/// How far (texels) `p` is from an ellipse about `mid`, near enough at its edge.
fn oval(p: Vec2, mid: Vec2, half: Vec2) -> f32 {
    let half = half.max(Vec2::splat(0.1));
    (((p - mid) / half).length() - 1.0) * half.min_element()
}

/// How far (texels) `p` is from an upright box.
fn slab(p: Vec2, mid: Vec2, half: Vec2) -> f32 {
    ((p - mid).abs() - half).max_element()
}

/// Paints `c` over `under` where a shape at `d` covers it.
fn over(under: &mut f32, c: f32, d: f32) {
    *under += (c - *under) * cover(d);
}

/// The digits, three dots wide and five high, a bit to a dot from the top left.
const DIGITS: [u32; 10] = [
    0b111_101_101_101_111,
    0b010_110_010_010_111,
    0b111_001_111_100_111,
    0b111_001_111_001_111,
    0b101_101_111_001_001,
    0b111_100_111_001_111,
    0b111_100_111_101_111,
    0b111_001_001_001_001,
    0b111_101_111_101_111,
    0b111_101_111_001_111,
];

/// What is written on the news's desk.
const TITLE: [&str; 5] = [
    "#...#.####.#...#.####",
    "##..#.#....#...#.#...",
    "#.#.#.###..#.#.#.####",
    "#..##.#....##.##....#",
    "#...#.####.#...#.####",
];

/// The dot of two texels, right and down from `at`, that `p` is on.
fn dot(p: Vec2, at: Vec2) -> Option<[usize; 2]> {
    let q = ((p - at) / 2.0).floor();
    (q.min_element() >= 0.0).then_some([q.x as usize, q.y as usize])
}

/// Whether `p` is on the number `n`, whose last digit is written from `at` on.
fn numbered(n: u32, p: Vec2, at: Vec2) -> bool {
    let tens = n / 10;
    let digit = |d: u32, at: Vec2| {
        dot(p, at).is_some_and(|[x, y]| {
            x < 3 && y < 5 && DIGITS[d as usize] >> (14 - (y * 3 + x)) & 1 == 1
        })
    };
    digit(n % 10, at) || tens > 0 && digit(tens, at - vec2(8.0, 0.0))
}

/// A number in [0, 1) that goes smoothly from one to the next as `t` passes whole numbers.
fn drift(t: f32, seed: u32) -> f32 {
    let from = t.floor();
    let each = |k: f32| unit(hash3(k as u32, 0, seed));
    each(from) + (each(from + 1.0) - each(from)) * smooth(t.fract())
}

/// One who reads the news, as the camera has them at a moment.
struct Reader {
    /// The middle of the head.
    head: Vec2,
    /// Where on the head the face is: it turns to one side.
    turn: f32,
    /// How far open mouth and eyes are (0 to 1).
    mouth: f32,
    eyes: f32,
    /// Whether she has waved hair and pearls, or he a tie and glasses.
    waved: bool,
}

/// How long (s) each reads before the other does.
const TURN_S: f32 = 5.0;

impl Reader {
    fn at(t: f32, k: u32) -> Self {
        let mine = (t / TURN_S) as u32 % 2 == k;
        // Nobody speaks in the breath before the other's turn.
        let speaks = mine && t % TURN_S < TURN_S - 0.6;
        let lively = if speaks { 1.0 } else { 0.35 };
        let nod = vec2(drift(t * 1.3, 11 + k) - 0.5, drift(t * 1.9, 21 + k) - 0.5);
        let aside = if k == 0 { 1.0 } else { -1.0 };
        let blink = (t + 1.7 * k as f32) % 3.4 < 0.14;
        Self {
            head: vec2(if k == 0 { 38.0 } else { 90.0 }, 40.0) + nod * 5.0 * lively,
            turn: if mine { 0.0 } else { aside * 3.2 },
            mouth: if speaks {
                (1.35 * drift(t * 9.0, 31 + k) - 0.2).clamp(0.0, 1.0)
            } else {
                0.0
            },
            eyes: if blink { 0.1 } else { 1.0 },
            waved: k == 1,
        }
    }

    /// Paints the shoulders and what is worn on them.
    fn dress(&self, p: Vec2, c: &mut f32) {
        let chest = vec2(
            self.head.x * 0.3 + if self.waved { 63.0 } else { 26.6 },
            78.0,
        );
        let cloth = if self.waved { 0.66 } else { 0.2 };
        over(c, cloth, oval(p, chest, vec2(24.0, 19.0)));
        let neck = vec2((self.head.x + chest.x) / 2.0, 58.0);
        if !self.waved {
            // The shirt between the lapels, and the tie on it.
            let open = (p.x - chest.x).abs() - (76.0 - p.y) * 0.32;
            let shirt = open.max(slab(p, vec2(chest.x, 68.0), vec2(8.0, 9.0)));
            over(c, 0.92, shirt);
        }
        over(c, 0.62, slab(p, neck, vec2(4.6, 7.0)));
        if self.waved {
            let round = oval(p, vec2(neck.x, 60.0), vec2(8.0, 6.0)).abs() - 1.1;
            let bead = if (p.x * 0.9).fract() < 0.7 { 1.0 } else { 0.7 };
            over(c, bead, round.max(60.0 - p.y));
        } else {
            let tie = (p.x - chest.x).abs() - 1.4 - (p.y - 64.0) * 0.06;
            over(c, 0.1, tie.max(64.0 - p.y));
        }
    }

    /// Paints the head and its face.
    fn face(&self, p: Vec2, c: &mut f32) {
        let h = self.head;
        let hair = if self.waved { 0.16 } else { 0.1 };
        if self.waved {
            // Curls down to the jaw.
            let wave = 1.2 * (p.y * 0.8).sin();
            over(c, hair, oval(p, h + vec2(wave, 0.0), vec2(16.5, 18.5)));
        } else {
            for side in [-1.0, 1.0] {
                over(c, 0.7, oval(p, h + vec2(side * 12.4, 1.0), vec2(2.2, 3.8)));
            }
            over(c, hair, oval(p, h - vec2(0.0, 5.0), vec2(13.2, 13.4)));
        }
        let skin = 0.84 - 0.12 * ramp(2.0, 13.0, p.x - h.x);
        let brow = h.y - 8.5 - 0.02 * (p.x - h.x + 4.0).powi(2);
        over(
            c,
            skin,
            oval(p, h + vec2(0.0, 1.0), vec2(12.0, 16.0)).max(brow - p.y),
        );
        let f = h + vec2(self.turn, 0.0);
        for side in [-1.0, 1.0] {
            let eye = f + vec2(side * 5.0, -1.0);
            over(c, 0.98, oval(p, eye, vec2(2.7, 1.8 * self.eyes)));
            let look = vec2(self.turn * 0.3, 0.0);
            over(c, 0.08, oval(p, eye + look, vec2(1.3, 1.5 * self.eyes)));
            over(c, 0.25, slab(p, eye - vec2(0.0, 3.8), vec2(3.0, 0.6)));
            if !self.waved {
                over(c, 0.1, oval(p, eye, vec2(4.4, 3.7)).abs() - 0.35);
            }
        }
        if !self.waved {
            over(c, 0.1, slab(p, f - vec2(0.0, 1.6), vec2(1.0, 0.4)));
        }
        over(c, 0.6, oval(p, f + vec2(0.8, 4.2), vec2(1.5, 1.3)));
        let lips = if self.waved { 0.22 } else { 0.45 };
        let open = 2.6 * self.mouth;
        let mouth = f + vec2(0.0, 9.6);
        over(
            c,
            lips,
            oval(p, mouth, vec2(4.4 - 0.7 * self.mouth, 1.2 + open)),
        );
        over(c, 0.04, oval(p, mouth, vec2(3.2, open)));
    }
}

static WALL: OnceLock<Vec<f32>> = OnceLock::new();

/// The wall behind the readers.
fn wall() -> Vec<f32> {
    let texels = (0..HIGH).flat_map(|y| (0..WIDE).map(move |x| (x, y)));
    texels
        .map(|(x, y)| map(vec2(x as f32 + 0.5, y as f32 + 0.5)))
        .collect()
}

/// The map on it at `p`: its lands, and the lines of a globe over them.
fn map(p: Vec2) -> f32 {
    let mut c = 0.4 - 0.1 * p.y / HIGH as f32;
    for (mid, half) in [
        (vec2(24.0, 18.0), vec2(15.0, 8.0)),
        (vec2(35.0, 38.0), vec2(6.0, 12.0)),
        (vec2(64.0, 34.0), vec2(8.0, 14.0)),
        (vec2(66.0, 15.0), vec2(7.0, 5.0)),
        (vec2(92.0, 17.0), vec2(22.0, 9.0)),
        (vec2(111.0, 42.0), vec2(8.0, 5.0)),
    ] {
        let coast = 1.4 * ((p.x * 0.7).sin() + (p.y * 0.9).cos());
        over(&mut c, 0.56, oval(p, mid, half) + coast);
    }
    if (p.x + 5.0) % 16.0 < 1.0 || (p.y + 3.0) % 12.0 < 1.0 {
        c += 0.07;
    }
    c
}

/// The news: two readers at a desk before a map of the world.
struct NewsDesk([Reader; 2]);

impl NewsDesk {
    fn at(t: f32) -> Self {
        Self([0, 1].map(|k| Reader::at(t, k)))
    }

    fn grey(&self, p: Vec2) -> f32 {
        let wall = WALL.get_or_init(wall);
        let mut c = wall[(p.y as u32 * WIDE + p.x as u32) as usize];
        for reader in &self.0 {
            if p.y > 50.0 {
                reader.dress(p, &mut c);
            }
            if p.distance_squared(reader.head) < 22.0 * 22.0 {
                reader.face(p, &mut c);
            }
        }
        // The desk, with the papers on it.
        let edge = 80.0;
        over(&mut c, 0.5, edge - p.y);
        over(&mut c, 0.17, edge + 2.0 - p.y);
        for x in [38.0, 90.0] {
            over(&mut c, 0.95, slab(p, vec2(x, edge), vec2(8.0, 1.2)));
        }
        let title = dot(p, vec2(43.0, 83.0));
        if title.is_some_and(|[x, y]| {
            TITLE
                .get(y)
                .is_some_and(|r| r.as_bytes().get(x) == Some(&b'#'))
        }) {
            c = 0.9;
        }
        c
    }
}

/// Where the paddles stand and the ball turns (texels), and where it can go up and down.
const PADDLES_X: [f32; 2] = [15.0, 113.0];
const FIELD_Y: [f32; 2] = [6.0, 90.0];
/// Half a paddle's height.
const PADDLE: f32 = 7.0;
/// How fast (texels a second) the ball crosses, and how long (s) it waits to be served.
const BALL_SPEED: f32 = 76.0;
const SERVE_S: f32 = 1.2;
/// Who has this many points has won, and the next game starts so long (s) after.
const GAME: u32 = 11;
const REST_S: f32 = 4.0;

/// A game of Pong at a moment.
#[derive(Clone, Debug, PartialEq)]
struct Game {
    ball: Option<Vec2>,
    paddles: [f32; 2],
    score: [u32; 2],
}

/// The ball's way over the field once, and what the paddles do meanwhile.
#[derive(Copy, Clone, Debug)]
struct Leg {
    /// Where it starts and ends across, and up and down as if the field had no edges.
    from: Vec2,
    to: Vec2,
    paddles: [[f32; 2]; 2],
}

/// `y` thrown back by the field's edges as often as it has to be.
fn thrown_back(y: f32) -> f32 {
    let [lo, hi] = FIELD_Y;
    let high = hi - lo;
    let off = (y - lo).rem_euclid(2.0 * high);
    lo + if off > high { 2.0 * high - off } else { off }
}

/// `y` as a paddle can stand there.
fn within(y: f32) -> f32 {
    y.clamp(FIELD_Y[0] + PADDLE - 2.0, FIELD_Y[1] - PADDLE + 2.0)
}

impl Leg {
    fn seconds(&self) -> f32 {
        (self.to.x - self.from.x).abs() / BALL_SPEED
    }

    /// The ball and the paddles once `on` of it is done (0 to 1).
    fn at(&self, on: f32) -> (Vec2, [f32; 2]) {
        let ball = self.from.lerp(self.to, on);
        let eased = ramp(0.1, 0.9, on);
        let paddles = self.paddles.map(|[a, b]| a + (b - a) * eased);
        (vec2(ball.x, thrown_back(ball.y)), paddles)
    }
}

/// The ball's ways from the serve of the point `n` to the miss, served towards the player `to`
/// (0 the left one), with the paddles at `paddles`; and who misses.
fn rally(n: u32, mut to: usize, mut paddles: [f32; 2]) -> (Vec<Leg>, usize) {
    let roll = |k: u32| unit(hash3(n, k, 1972));
    let hits = 2 + (roll(0) * 6.0) as u32;
    let mid = (FIELD_Y[0] + FIELD_Y[1]) / 2.0;
    let mut from = vec2(WIDE as f32 / 2.0, mid);
    let mut legs = Vec::new();
    for k in 1..=hits {
        let missed = k == hits;
        let dy = (roll(k) - 0.5) * 150.0;
        let mut end = vec2(PADDLES_X[to], from.y + dy);
        let lands = thrown_back(end.y);
        let old = paddles;
        // One who misses is too far towards the middle or, there, too far down.
        paddles[to] = within(if !missed {
            lands + (roll(k + 20) - 0.5) * PADDLE
        } else if lands > mid {
            lands - 2.6 * PADDLE
        } else {
            lands + 2.6 * PADDLE
        });
        paddles[1 - to] = within(mid + (old[1 - to] - mid) * 0.5);
        if missed {
            // On past the paddle and out.
            let out = if to == 0 { -4.0 } else { WIDE as f32 + 4.0 };
            let more = (out - from.x) / (end.x - from.x);
            end = from + (end - from) * more;
        }
        legs.push(Leg {
            from,
            to: end,
            paddles: [0, 1].map(|p| [old[p], paddles[p]]),
        });
        from = vec2(end.x, lands);
        to = 1 - to;
    }
    (legs, 1 - to)
}

impl Game {
    /// The game that is on `t` seconds in: the same one over and over.
    fn at(t: f32) -> Self {
        let whole = Self::play(f32::INFINITY).1;
        Self::play(t.max(0.0) % whole).0
    }

    /// The game `t` seconds after its start, or its end if that comes first; and how much of it
    /// (s) that is.
    fn play(t: f32) -> (Self, f32) {
        let mid = (FIELD_Y[0] + FIELD_Y[1]) / 2.0;
        let mut now = Self {
            ball: None,
            paddles: [mid; 2],
            score: [0; 2],
        };
        let (mut past, mut to) = (0.0, 0);
        for n in 0.. {
            past += SERVE_S;
            if t < past {
                return (now, t);
            }
            let (legs, missed) = rally(n, to, now.paddles);
            for leg in legs {
                let long = leg.seconds();
                if t < past + long {
                    let (ball, paddles) = leg.at((t - past) / long);
                    let ball = Some(ball);
                    return (
                        Self {
                            ball,
                            paddles,
                            ..now
                        },
                        t,
                    );
                }
                past += long;
                now.paddles = leg.paddles.map(|p| p[1]);
            }
            now.score[1 - missed] += 1;
            to = missed;
            if now.score.contains(&GAME) {
                break;
            }
        }
        (now, past + REST_S)
    }

    fn grey(&self, p: Vec2) -> f32 {
        let mut c = 0.09;
        let middle = WIDE as f32 / 2.0;
        if p.y % 6.0 < 3.0 {
            over(&mut c, 0.8, (p.x - middle).abs() - 0.75);
        }
        for ((x, score), y) in [36.0, 80.0].into_iter().zip(self.score).zip(self.paddles) {
            if numbered(score, p, vec2(x, 10.0)) {
                c = 0.9;
            }
            let side = usize::from(x > middle);
            let outer = PADDLES_X[side] + if side == 0 { -2.5 } else { 2.5 };
            over(&mut c, 1.0, slab(p, vec2(outer, y), vec2(1.3, PADDLE)));
        }
        if let Some(ball) = self.ball {
            over(&mut c, 1.0, slab(p, ball, Vec2::splat(1.5)));
        }
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mean of the texels of `picture` in the box from `lo` to `hi`.
    fn mean(picture: &[u8], [x0, y0]: [u32; 2], [x1, y1]: [u32; 2]) -> f32 {
        let texels = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (y * WIDE + x) as usize * 4));
        let greys: Vec<f32> = texels.map(|k| f32::from(picture[k])).collect();
        greys.iter().sum::<f32>() / greys.len() as f32
    }

    #[test]
    fn each_age_has_its_programme() {
        let mut dice = Dice::new(5);
        let mut on = |year: f64| Programme::of(YearCe(year), &mut dice);
        assert_eq!(on(1950.0), Programme::News);
        assert_eq!(on(1974.0), Programme::Pong);
        assert_eq!(on(2026.0), Programme::TimeFly);
        // Each set of 1991 has one of the games, and there are some with each.
        let games: Vec<_> = (0..100).map(|_| on(1991.0)).collect();
        for game in Programme::GAMES {
            assert!(games.iter().filter(|g| **g == game).count() > 8);
        }
        for p in Programme::ALL {
            assert_eq!(Programme::on(Surface::OnAir(p)), Some(p));
            let [wide, high] = p.size();
            assert_eq!(p.picture(1.0).len(), (wide * high * 4) as usize);
            // It moves, and its corners are dark.
            assert_ne!(p.picture(1.6), p.picture(2.5));
            assert!(p.size() != [WIDE, HIGH] || mean(&p.picture(3.0), [0, 0], [2, 2]) < 4.0);
        }
        assert_eq!(Programme::on(Surface::Plain), None);
    }

    /// Whoever's turn it is speaks, and the other's mouth stays shut.
    #[test]
    fn the_readers_speak_in_turn() {
        let most = |k: u32, from: f32| {
            let times = (0..40).map(|s| from + s as f32 * 0.1);
            times
                .map(|t| Reader::at(t, k).mouth)
                .fold(0.0_f32, f32::max)
        };
        assert!(most(0, 0.0) > 0.5 && most(1, 0.0) == 0.0);
        assert!(most(1, TURN_S) > 0.5 && most(0, TURN_S) == 0.0);
    }

    /// Two light faces before a darker wall.
    #[test]
    fn the_news_has_two_heads() {
        let picture = Programme::News.picture(1.0);
        for x in [38, 90] {
            let face = mean(&picture, [x - 6, 32], [x + 6, 50]);
            let wall = mean(&picture, [x + 20, 48], [x + 26, 56]);
            assert!(face > wall + 40.0, "{face} {wall}");
        }
    }

    /// The ball meets every paddle but the last, stays in the field, and the points add up.
    #[test]
    fn a_game_of_pong_is_played_by_the_rules() {
        let (mut to, mut paddles) = (0, [48.0; 2]);
        for n in 0..60 {
            let (legs, missed) = rally(n, to, paddles);
            for (k, leg) in legs.iter().enumerate() {
                let side = (to + k) % 2;
                let last = k + 1 == legs.len();
                let on = (PADDLES_X[side] - leg.from.x) / (leg.to.x - leg.from.x);
                let (ball, at) = leg.at(on);
                assert!((ball.x - PADDLES_X[side]).abs() < 0.01);
                assert_eq!((ball.y - at[side]).abs() < PADDLE + 1.5, !last, "{n} {k}");
                assert_eq!(last && side == missed, last);
                assert!((0..=20).all(|s| {
                    let y = leg.at(s as f32 / 20.0).0.y;
                    (FIELD_Y[0] - 0.01..=FIELD_Y[1] + 0.01).contains(&y)
                }));
            }
            paddles = legs.last().unwrap().paddles.map(|p| p[1]);
            to = missed;
        }
        let (end, whole) = Game::play(f32::INFINITY);
        assert_eq!(end.score.iter().max(), Some(&GAME));
        assert!((60.0..400.0).contains(&whole), "{whole}");
        // It moves on by little from picture to picture, but for a serve.
        let step = 1.0 / Programme::Pong.rate_hz();
        for k in 0..(whole / step) as u32 {
            let t = k as f32 * step;
            let (a, b) = (Game::at(t), Game::at(t + step));
            if let (Some(p), Some(q)) = (a.ball, b.ball) {
                assert!(p.distance(q) < 12.0, "{t}: {p} {q}");
            }
        }
        assert_eq!(Game::at(whole + 1.0), Game::at(1.0));
    }
}
