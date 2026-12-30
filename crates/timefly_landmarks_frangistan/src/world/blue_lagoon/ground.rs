//! Lava, silica and milky water on one 5 m lattice. Its triangles are cut along the shoreline,
//! the edge of the white silica and the water's own depth bands, so all three run smoothly.
use super::*;
use crate::geometry::bathers::Fashion;
use timefly_landmarks_kit::bathing::{Bath, Water};

/// The water's height in the model: clear of the ground drawn under the site.
pub(super) const WATER_M: f32 = 0.75;
/// How deep it is where people stand in it.
const DEEP_M: f32 = 1.25;
const STEP_M: f32 = 5.;
/// How far a corner may stray, in steps.
const SHAKE: f32 = 0.62;
/// Land ends where it has sunk this low, under the plain round the site.
pub(super) const BURIED_M: f32 = super::super::super::models::GROUND_TOP_M;
/// The survey's unit and zero for each grid (`bake_blue_lagoon.py`).
const SHORE: [f32; 2] = [0.25, -11.25];
const HEIGHT: [f32; 2] = [0.15, -0.6];
const WHITE: f32 = 45.5;
/// Metres from the shore at which the water turns to its next colour.
const SHELVES: [f32; 2] = [-1.4, -5.5];

const SILICA: [Colour; 3] = [[236, 234, 226], [226, 222, 212], [214, 212, 206]];

/// The three shades of a kind of lava or made ground.
fn lava(kind: u8) -> [Colour; 3] {
    match kind {
        b'm' => [[106, 107, 76], [92, 95, 66], [80, 80, 60]],
        b'l' => [[80, 77, 72], [66, 64, 61], [54, 53, 51]],
        b'd' => [[63, 60, 57], [53, 51, 49], [45, 43, 42]],
        b'g' => [[126, 119, 110], [121, 114, 105], [116, 109, 101]],
        b'f' => [[43, 40, 42], [35, 33, 35], [28, 26, 28]],
        _ => [[112, 98, 82], [104, 91, 76], [97, 84, 70]],
    }
}
/// A kind of water from its silty rim to its deepest part.
fn water(kind: u8) -> [Colour; 3] {
    match kind {
        b'b' => [[208, 238, 232], [148, 218, 214], [110, 201, 204]],
        b's' => [[222, 239, 239], [180, 219, 226], [152, 204, 219]],
        b'a' => [[194, 204, 176], [140, 172, 142], [110, 150, 128]],
        _ => [[222, 240, 240], [168, 214, 228], [132, 194, 219]],
    }
}

#[derive(Deserialize)]
pub(super) struct Grid {
    shore: Vec<String>,
    height: Vec<String>,
    pale: Vec<String>,
    kind: Vec<String>,
}

/// A corner of the lattice, or a point on an edge between two.
#[derive(Clone, Copy)]
struct Corner {
    at: Vec3,
    shore: f32,
    pale: f32,
}

pub(super) struct Land {
    cols: usize,
    rows: usize,
    size: Vec2,
    corners: Vec<Corner>,
    kinds: Vec<u8>,
}

/// The number a character of the survey stands for.
fn code(c: u8) -> f32 {
    f32::from(c - 35 - u8::from(c > b'\\'))
}

/// The parts of a convex polygon where `value` is over `at`, and where it is not.
fn cut(polygon: &[Corner], at: f32, value: impl Fn(&Corner) -> f32) -> (Vec<Corner>, Vec<Corner>) {
    let (mut over, mut under) = (Vec::new(), Vec::new());
    for (i, a) in polygon.iter().enumerate() {
        let b = &polygon[(i + 1) % polygon.len()];
        let (p, q) = (value(a) - at, value(b) - at);
        if p > 0. { &mut over } else { &mut under }.push(*a);
        if (p > 0.) != (q > 0.) {
            let t = p / (p - q);
            let edge = Corner {
                at: a.at.lerp(b.at, t),
                shore: a.shore + (b.shore - a.shore) * t,
                pale: a.pale + (b.pale - a.pale) * t,
            };
            over.push(edge);
            under.push(edge);
        }
    }
    (over, under)
}

fn hash(i: usize, j: usize) -> usize {
    let n = (i as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((j as u32).wrapping_mul(668_265_263));
    ((n ^ (n >> 13)).wrapping_mul(1_274_126_177) >> 12) as usize
}

impl Land {
    pub(super) fn new(grid: &Grid, size: [f32; 2]) -> Self {
        let (rows, cols) = (grid.shore.len(), grid.shore[0].len());
        let read = |rows: &[String], [unit, zero]: [f32; 2]| {
            rows.iter()
                .flat_map(|r| r.bytes())
                .map(|c| zero + unit * code(c))
                .collect::<Vec<_>>()
        };
        let shore = read(&grid.shore, SHORE);
        let height = read(&grid.height, HEIGHT);
        let pale = read(&grid.pale, [1., 0.]);
        let corners = (0..rows * cols)
            .map(|k| {
                let lift = if shore[k] > 0. { height[k] } else { 0. };
                let (i, j) = (k % cols, k / cols);
                // Away from the shores and the seams the lattice is shaken out of its rows.
                let inside = i > 0 && j > 0 && i < cols - 1 && j < rows - 1;
                let shake = if inside && shore[k] > 8. {
                    let n = hash(i, j);
                    Vec2::new((n % 64) as f32, (n / 64 % 64) as f32) / 64. - 0.5
                } else {
                    Vec2::ZERO
                };
                let at = (Vec2::new(i as f32, j as f32) + shake * SHAKE) * STEP_M;
                Corner {
                    at: point(at - Vec2::from(size) / 2., WATER_M + lift),
                    shore: shore[k],
                    pale: pale[k],
                }
            })
            .collect();
        Land {
            cols,
            rows,
            size: size.into(),
            corners,
            kinds: grid.kind.iter().flat_map(|r| r.bytes()).collect(),
        }
    }

    /// The lattice between the four corners round `p`, as `(value of each, weight of each)`.
    fn round(&self, p: Vec2) -> [(&Corner, f32); 4] {
        let q = (p + self.size / 2.) / STEP_M;
        let (i, j) = (
            (q.x.max(0.) as usize).min(self.cols - 2),
            (q.y.max(0.) as usize).min(self.rows - 2),
        );
        let (u, v) = (
            (q.x - i as f32).clamp(0., 1.),
            (q.y - j as f32).clamp(0., 1.),
        );
        [
            (i, j, (1. - u) * (1. - v)),
            (i + 1, j, u * (1. - v)),
            (i, j + 1, (1. - u) * v),
            (i + 1, j + 1, u * v),
        ]
        .map(|(i, j, w)| (&self.corners[j * self.cols + i], w))
    }
    /// The height of the ground, or of the water, at `p`.
    pub(super) fn height(&self, p: Vec2) -> f32 {
        self.round(p).iter().map(|(c, w)| c.at.y * w).sum()
    }
    pub(super) fn wet(&self, p: Vec2) -> bool {
        self.round(p).iter().map(|(c, w)| c.shore * w).sum::<f32>() <= 0.
    }

    /// Whether there is water of `kind` all round `p`, or any if none is asked for.
    fn is_open(&self, p: Vec2, kind: Option<u8>) -> bool {
        self.round(p).iter().all(|(c, _)| c.shore <= 0.)
            && kind.is_none_or(|kind| self.kind_at(p) == kind)
    }
    fn kind_at(&self, p: Vec2) -> u8 {
        let q = ((p + self.size / 2.) / STEP_M).round().max(Vec2::ZERO);
        let (i, j) = (
            (q.x as usize).min(self.cols - 1),
            (q.y as usize).min(self.rows - 1),
        );
        self.kinds[j * self.cols + i]
    }

    /// Bathers in the milky water within `reach` m of `c`: about this many groups.
    pub(super) fn bathers(&self, s: &mut Site, c: Vec2, reach: f32, kind: Option<u8>, groups: f32) {
        let bath = Bath {
            water: Water::Soak,
            level: WATER_M,
            deep: DEEP_M,
            since: Fashion::Seventies,
        };
        let open = |p: Vec2| p.distance(c) < reach && self.is_open(p, kind);
        let ends = [c - reach, c + reach];
        bath.mill(&mut s.m.bathers, ends, open, groups);
    }

    pub(super) fn draw(&self, s: &mut Site) {
        let step = s.steps(1, 2, 4);
        for j in (0..self.rows - 1).step_by(step) {
            for i in (0..self.cols - 1).step_by(step) {
                let at = |a: usize, b: usize| (j + b * step) * self.cols + i + a * step;
                let quad = [at(0, 0), at(1, 0), at(1, 1), at(0, 1)];
                // The diagonal turns from cell to cell, or the lava would show its rows.
                let halves = if ((i + j) / step).is_multiple_of(2) {
                    [[0, 1, 2], [0, 2, 3]]
                } else {
                    [[1, 2, 3], [1, 3, 0]]
                };
                let level = self.level(i, j);
                for half in halves {
                    self.triangle(s, half.map(|k| quad[k]), level);
                }
                if s.full() {
                    self.boulder(s, quad[0], hash(i + 977, j));
                }
            }
        }
        self.collide(s);
    }

    /// The ground's mean height round a corner of the lattice.
    fn level(&self, i: usize, j: usize) -> f32 {
        const REACH: usize = 2;
        let span = |k: usize, n: usize| k.saturating_sub(REACH)..(k + REACH + 1).min(n);
        let around = span(j, self.rows)
            .flat_map(|b| span(i, self.cols).map(move |a| (a, b)))
            .map(|(a, b)| self.corners[b * self.cols + a].at.y);
        let (sum, n) = around.fold((0., 0.), |(sum, n), y| (sum + y, n + 1.));
        sum / n
    }

    fn triangle(&self, s: &mut Site, t: [usize; 3], level: f32) {
        let corners = t.map(|k| self.corners[k]);
        if corners.iter().all(|c| c.at.y < BURIED_M) {
            return;
        }
        // Lighter on the crests of the lava, darker in its hollows.
        let shade = match corners.iter().map(|c| c.at.y).sum::<f32>() / 3. - level {
            over if over > 0.25 => 0,
            over if over < -0.25 => 2,
            _ => 1,
        };
        let kind = |wet: bool| {
            t.iter()
                .find(|&&k| (self.corners[k].shore <= 0.) == wet)
                .map(|&k| self.kinds[k])
        };
        // The shoreline lies at the water's height, whatever the bank beyond it.
        let (mut land, wet) = cut(&corners, 0., |c| c.shore);
        for c in &mut land {
            if c.shore <= 1e-4 {
                c.at.y = WATER_M;
            }
        }
        if let Some(kind) = kind(false).filter(|_| land.len() > 2) {
            let (white, bare) = cut(&land, WHITE, |c| c.pale);
            fan(s, SILICA[shade], &white);
            fan(s, lava(kind)[shade], &bare);
        }
        if let Some(kind) = kind(true).filter(|_| wet.len() > 2) {
            let shades = water(kind);
            let mut rest = wet;
            for c in &mut rest {
                c.at.y = WATER_M;
            }
            if s.near() {
                for (shade, shelf) in shades.into_iter().zip(SHELVES) {
                    // Silt drifts: the shelves wander by a metre or so.
                    let drift = |c: &Corner| c.shore - (c.pale * 0.7).sin() * 0.6;
                    let (over, under) = cut(&rest, shelf, drift);
                    fan(s, shade, &over);
                    rest = under;
                }
                fan(s, shades[2], &rest);
            } else {
                fan(s, shades[1], &rest);
            }
        }
    }

    /// A block of lava standing here and there by the shores.
    fn boulder(&self, s: &mut Site, k: usize, seed: usize) {
        let (c, kind) = (self.corners[k], self.kinds[k]);
        let odds = match kind {
            b'm' | b'l' if c.shore < 11. => 13,
            b'm' | b'l' | b'd' | b'f' => 37,
            _ => return,
        };
        // None may reach over the site's edge.
        let inner = (self.size / 2. - c.at.xz().abs()).min_element() > 6.;
        if !inner
            || c.shore < 1.
            || c.at.y < WATER_M
            || !seed.is_multiple_of(odds)
            || c.pale > WHITE
        {
            return;
        }
        let size = 0.7 + (seed / 16 % 10) as f32 * 0.11;
        let turn = (seed / 160 % 7) as f32;
        // A squat block with a broken, tilted head.
        let ring = |n: usize, spread: f32, y: f32| {
            let a = TAU * (n % 5) as f32 / 5. + turn;
            let r = size * spread * (1. + 0.25 * (a * 3. + turn).sin());
            c.at + Vec3::new(a.cos() * r, y + 0.35 * size * (a + turn).sin(), a.sin() * r)
        };
        let part = s.m.part(lava(kind)[2]);
        let head = [0, 1, 2, 3, 4].map(|n| ring(n, 0.85, size * 1.1));
        face(part, &head, Vec3::Y);
        for n in 0..5 {
            let foot = [ring(n, 1.3, -0.8), ring(n + 1, 1.3, -0.8)];
            let wall = [foot[0], foot[1], head[(n + 1) % 5], head[n]];
            face(part, &wall, (foot[0] + foot[1]) / 2. - c.at + Vec3::Y);
        }
    }

    /// Boxes under the higher ground, 20 m square and joined along a row where they are level.
    fn collide(&self, s: &mut Site) {
        const SPAN: usize = 4;
        for j in (0..self.rows - 1).step_by(SPAN) {
            let mut run: Option<(f32, f32, f32)> = None;
            let z = (j as f32 + SPAN as f32 / 2.) * STEP_M - self.size.y / 2.;
            let mut close = |run: Option<(f32, f32, f32)>| {
                if let Some((x0, x1, y)) = run.filter(|r| r.2 > 1.5) {
                    s.m.collide(
                        Vec3::new((x0 + x1) / 2., y / 2., z),
                        Vec3::new(x1 - x0, y, SPAN as f32 * STEP_M),
                    );
                }
            };
            for i in (0..self.cols - 1).step_by(SPAN) {
                let x = i as f32 * STEP_M - self.size.x / 2.;
                let y = (0..=SPAN)
                    .flat_map(|b| (0..=SPAN).map(move |a| (a, b)))
                    .map(|(a, b)| self.corners[(j + b) * self.cols + i + a].at.y)
                    .sum::<f32>()
                    / (SPAN + 1).pow(2) as f32;
                let end = x + SPAN as f32 * STEP_M;
                run = match run {
                    Some((x0, _, h)) if (h - y).abs() < 0.4 => Some((x0, end, h)),
                    before => {
                        close(before);
                        Some((x, end, y))
                    }
                };
            }
            close(run);
        }
    }
}

fn fan(s: &mut Site, c: Colour, polygon: &[Corner]) {
    let part = s.m.part(c);
    for pair in polygon.get(1..).unwrap_or_default().windows(2) {
        let t = [polygon[0].at, pair[0].at, pair[1].at];
        if (t[1] - t[0]).cross(t[2] - t[0]).length_squared() > 1e-6 {
            face(part, &t, Vec3::Y);
        }
    }
}
