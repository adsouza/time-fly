//! Caves to fly into: a passage lofted along `z` inside a [`Rock`], open at its front, with
//! flat walls for the figures over a dark bench.
use super::figures::{Ink, Wall, fill};
use super::rock::{Rock, along, chance, noise, rock_at};
use super::*;

/// The cave floor's height (m) over the base, clear of the ground drawn under it.
pub(super) const FLOOR_M: f32 = 0.65;
/// How thick (m) the walls' own colliders are, past the passage at its widest.
const BACKING_M: f32 = 2.5;
/// How thick (m) the wall that closes the passage is.
const CAP_M: f32 = 0.6;
/// The length (m) of a collider along the passage.
const SLICE_M: f32 = 2.0;
/// The floor's facets from wall to wall.
const ACROSS: usize = 5;
/// How far (m) the passage starts behind the rock's face, and how much wider than the mouth.
const LIP_M: f32 = 0.03;

/// The colours of a cave's surfaces, three tones each.
pub(super) struct Lining {
    pub bench: [Colour; 3],
    pub wall: [Colour; 3],
    pub roof: [Colour; 3],
    pub floor: [Colour; 3],
}

/// A passage from its mouth at `front` back to `end` (`front > end`). Each profile holds
/// `[z, value]` rows, rising in `z`.
pub(super) struct Cave<'a> {
    pub front: f32,
    pub end: f32,
    /// Half its width (m) at the top of the bench, its widest.
    pub half: &'a [[f32; 2]],
    /// The heights (m) of the bench's top, the painted wall's top and the ceiling.
    pub bench: &'a [[f32; 2]],
    pub spring: &'a [[f32; 2]],
    pub ceiling: &'a [[f32; 2]],
    pub lining: Lining,
    pub seed: u32,
}

/// Which wall, as seen on the way in.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Side {
    Left,
    Right,
}

/// How far in the bench's foot and the wall's top stand, as shares of the half width.
const FOOT: f32 = 0.84;
const HEAD: f32 = 0.95;

impl Cave<'_> {
    /// The right half of the section at `z`: its corners `(x, y)` from the floor to the crown,
    /// with the rows, roughness (m) and lining of the run each starts.
    fn section(&self, z: f32) -> [(Vec2, usize, f32, usize); 5] {
        let [w, bench, spring, top] =
            [self.half, self.bench, self.spring, self.ceiling].map(|rows| along(rows, z));
        [
            (Vec2::new(w * FOOT, FLOOR_M), 3, 0.10, 0),
            (Vec2::new(w, bench), 4, 0.0, 1),
            (Vec2::new(w * HEAD, spring), 2, 0.12, 2),
            (
                Vec2::new(w * 0.6, spring + 0.72 * (top - spring)),
                3,
                0.18,
                2,
            ),
            (Vec2::new(0.0, top), 1, 0.18, 2),
        ]
    }

    /// The section's points at `z` from the right foot over the ceiling to the left foot, and
    /// the lining of the run each starts.
    fn ring(&self, z: f32) -> Vec<(Vec3, usize)> {
        let section = self.section(z);
        let centre = Vec2::new(0.0, (FLOOR_M + section[4].0.y) / 2.0);
        // The mouth keeps to its shape, to meet the rock's face.
        let wild = ((self.front - z) / 3.0).clamp(0.0, 1.0);
        let mut half = Vec::new();
        for pair in section.windows(2) {
            let ((a, rows, rough, look), (b, ..)) = (pair[0], pair[1]);
            for r in 0..rows {
                let flat = r == 0 && look < 2;
                half.push((
                    a.lerp(b, r as f32 / rows as f32),
                    if flat { 0.0 } else { rough * wild },
                    look,
                ));
            }
        }
        half.push((section[4].0, section[4].2 * wild, 2));
        let push = |(p, rough, look): (Vec2, f32, usize), side: f32| {
            let grain = Vec2::new(z / 1.7 + side * 40.0, (p.x + p.y) / 1.3);
            let q = p + (p - centre).normalize_or_zero() * rough * noise(grain, self.seed);
            (Vec3::new(q.x * side, q.y, z), look)
        };
        let mut out: Vec<_> = half.iter().map(|h| push(*h, 1.0)).collect();
        // Going down the left wall, the run from a point has the lining of the point under it.
        let looks: Vec<usize> = half.iter().map(|h| h.2).collect();
        for i in (0..half.len() - 1).rev() {
            let (at, _) = push(half[i], -1.0);
            out.push((at, looks[i.saturating_sub(1)]));
        }
        out
    }

    /// Draws the passage at full detail, and stands its colliders.
    pub fn build(&self, s: &mut Site, rock: &Rock) {
        if s.full() {
            self.draw(s);
        }
        self.colliders(s, rock);
    }

    fn draw(&self, s: &mut Site) {
        let steps = ((self.front - self.end) / 0.7).ceil() as usize;
        let at = |i: usize| {
            self.front - LIP_M - (self.front - LIP_M - self.end) * i as f32 / steps as f32
        };
        let linings = [self.lining.bench, self.lining.wall, self.lining.roof];
        let mut last = self.ring(at(0));
        for i in 1..=steps {
            let next = self.ring(at(i));
            let inside = Vec3::new(0.0, along(self.bench, at(i)) + 0.3, at(i));
            for r in 0..next.len() - 1 {
                let quad = [last[r].0, last[r + 1].0, next[r + 1].0, next[r].0];
                let mid = (quad[0] + quad[2]) / 2.0;
                let tone = self.tone(mid);
                patch(s, linings[last[r].1][tone], &quad, inside - mid);
            }
            let (n, foot) = (next.len() - 1, |ring: &[(Vec3, usize)], i: usize| ring[i].0);
            let across = |ring: &[(Vec3, usize)], k: usize| {
                let (a, b) = (foot(ring, 0), foot(ring, n));
                // Joints that wander, or the floor's patches draw lines down the passage.
                let stray = if k.is_multiple_of(ACROSS) {
                    0.0
                } else {
                    0.8 * noise(Vec2::new(a.z / 0.9, 7.0 * k as f32), self.seed ^ 13)
                };
                let p = a.lerp(b, (k as f32 + stray) / ACROSS as f32);
                Vec3::new(p.x, FLOOR_M, p.z)
            };
            for k in 0..ACROSS {
                let quad = [
                    across(&last, k),
                    across(&last, k + 1),
                    across(&next, k + 1),
                    across(&next, k),
                ];
                let tone = self.tone((quad[0] + quad[2]) / 2.0);
                patch(s, self.lining.floor[tone], &quad, Vec3::Y);
            }
            last = next;
        }
        // The passage closes on a last wall.
        let ring: Vec<Vec3> = last.iter().map(|p| p.0).collect();
        let centre = ring.iter().sum::<Vec3>() / ring.len() as f32 - Vec3::Z * 0.4;
        for i in 0..ring.len() {
            let t = [ring[i], ring[(i + 1) % ring.len()], centre];
            patch(s, self.lining.roof[i % 3], &t, Vec3::Z);
        }
    }

    fn tone(&self, at: Vec3) -> usize {
        let bed = noise(
            Vec2::new(at.z / 1.6 + at.x * 0.9, at.y * 1.1),
            self.seed ^ 3,
        ) + 0.4 * noise(Vec2::new(at.z * 1.3 + at.x, at.y * 2.0), self.seed ^ 11);
        usize::from(bed > -0.3) + usize::from(bed > 0.35)
    }

    /// The box round the passage and its backing, which the rock over it leaves open.
    pub fn hollow(&self) -> [Vec3; 2] {
        let most = |rows: &[[f32; 2]]| rows.iter().fold(0f32, |a, r| a.max(r[1]));
        let reach = most(self.half) + BACKING_M;
        [
            Vec3::new(-reach, 0.0, self.end - CAP_M),
            Vec3::new(reach, most(self.ceiling) + 0.6, self.front + 0.1),
        ]
    }

    /// Slices of wall and roof round the passage, under the rock's own surface.
    fn colliders(&self, s: &mut Site, rock: &Rock) {
        let [lo, hi] = self.hollow();
        let outer: Vec<Vec2> = (rock.section)(0.0).iter().map(|c| c.at).collect();
        let slices = ((self.front - self.end) / SLICE_M).ceil() as usize;
        let deep = (self.front - self.end) / slices as f32;
        let mut stand = |x: [f32; 2], y: [f32; 2], z: [f32; 2]| {
            if x[1] - x[0] > 0.02 && y[1] - y[0] > 0.02 {
                let (a, b) = (Vec3::new(x[0], y[0], z[0]), Vec3::new(x[1], y[1], z[1]));
                s.m.collide((a + b) / 2.0, b - a);
            }
        };
        for i in 0..slices {
            let near = self.front - deep * i as f32;
            let z = near - deep / 2.0;
            let span = [near - deep, near];
            // The rock's top over this slice, for what stands under its sloping front.
            let cover = [span[0] + 0.05, span[1] - 0.05]
                .map(|z| rock_at(&outer, z).last().map_or(0.0, |r| r[1]));
            let top = hi.y.min(cover[0]).min(cover[1]);
            let [foot, bench, spring, haunch, crown] = self.section(z).map(|c| c.0);
            for side in [-1.0, 1.0] {
                let mut wall = |x: f32, y0: f32, y1: f32| {
                    let across = if side > 0.0 { [x, hi.x] } else { [lo.x, -x] };
                    stand(across, [y0, y1], span);
                };
                wall((foot.x + bench.x) / 2.0, 0.0, bench.y);
                wall((bench.x + spring.x) / 2.0, bench.y, spring.y);
                wall((spring.x + haunch.x) / 2.0, spring.y, haunch.y);
                wall(haunch.x * 0.8, haunch.y, top);
            }
            stand(
                [-haunch.x, haunch.x],
                [crown.y, top.max(crown.y + 0.3)],
                span,
            );
            stand([-foot.x, foot.x], [0.0, FLOOR_M], span);
        }
        let cap = rock_at(&outer, lo.z).last().map_or(0.0, |r| r[1]);
        stand([lo.x, hi.x], [0.0, cap.min(hi.y)], [lo.z, self.end]);
    }

    /// How far (m) up the wall its painted band reaches at `z`.
    pub fn band(&self, z: f32) -> f32 {
        let [_, bench, spring, ..] = self.section(z).map(|c| c.0);
        bench.distance(spring)
    }

    /// The painted band of a wall where the passage keeps its width, its origin on the bench at
    /// `z`: `x` runs right as the wall is seen.
    pub fn wall(&self, side: Side, z: f32) -> Wall {
        let [_, bench, spring, ..] = self.section(z).map(|c| c.0);
        let lean = (spring - bench).normalize();
        let sign = if side == Side::Left { -1.0 } else { 1.0 };
        Wall {
            origin: Vec3::new(bench.x * sign, bench.y, z),
            right: Vec3::Z * sign,
            up: Vec3::new(lean.x * sign, lean.y, 0.0),
        }
    }
}

/// The wandering edges of a painted band `long` metres long from the origin of `wall`: the
/// bench climbing its foot and the roof's crust hanging over its head at `high`.
pub(super) fn edges(s: &mut Site, cave: &Cave, wall: &Wall, long: f32, high: f32, seed: u32) {
    let step = 0.45;
    let n = (long / step).ceil() as usize;
    let at = |i: usize| long * i as f32 / n as f32;
    let reach = |i: usize, salt: u32| {
        // Nothing at the ends, where the wall turns away.
        let near = (at(i).min(long - at(i)) / 1.2).min(1.0);
        near * (0.5 + 0.5 * noise(Vec2::new(at(i) / 1.1, 0.0), seed + salt))
    };
    for i in 0..n {
        for (salt, base, way, tones) in [
            (0, 0.0, 0.26, cave.lining.bench),
            (9, high, -0.75, cave.lining.roof),
        ] {
            let edge = |i: usize| Vec2::new(at(i), base + way * reach(i, salt));
            let foot = |i: usize| Vec2::new(at(i), base);
            let tone = tones[usize::from(chance(i, seed + salt) > 0.4) + salt as usize / 9];
            fill(
                s,
                wall,
                Ink(tone, 0),
                &[foot(i), foot(i + 1), edge(i + 1), edge(i)],
            );
        }
    }
}

/// Draws a quad or triangle facing `out`, leaving out what has no area.
fn patch(s: &mut Site, colour: Colour, points: &[Vec3], out: Vec3) {
    for i in 1..points.len() - 1 {
        let t = [points[0], points[i], points[i + 1]];
        if (t[1] - t[0]).cross(t[2] - t[0]).length() > 1e-4 {
            face(s.m.part(colour), &t, out);
        }
    }
}
