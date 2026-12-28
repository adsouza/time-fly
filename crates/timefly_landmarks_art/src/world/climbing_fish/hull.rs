//! The hollow planked body of a climbing fish, and the slides and tubes that share its shape.
use super::*;

/// The body at one place along its spine: the spine's own point, how far the skin stands from it
/// to either side, over it and under it (m).
#[derive(Clone, Copy)]
pub struct Station {
    at: Vec3,
    half: Vec3,
}

/// A [`Station`] at `at` whose skin stands `[side, over, under]` from the spine.
pub const fn station(at: [f32; 3], half: [f32; 3]) -> Station {
    Station {
        at: Vec3::from_array(at),
        half: Vec3::from_array(half),
    }
}

/// How a hull's skin is laid: so many planks round it and so many along it, each filling a share
/// of its place so that light falls through between the rows.
pub struct Planking {
    pub round: usize,
    pub along: usize,
    pub fill: f32,
}

/// Where the spine is and which way it goes, part of the way along.
pub struct Frame {
    pub at: Vec3,
    pub along: Vec3,
    pub side: Vec3,
    pub up: Vec3,
    half: Vec3,
}

/// Points the spine is measured at from one station to the next.
const FINE: usize = 12;

pub struct Hull {
    line: Vec<Station>,
    /// How far along the spine each point of `line` is (m).
    reach: Vec<f32>,
    /// No part of the skin lies lower (m).
    floor: f32,
}

impl Hull {
    pub fn new(stations: &[Station], floor: f32) -> Self {
        let last = stations.len() - 1;
        let spline = |a: Vec3, b: Vec3, c: Vec3, d: Vec3, t: f32| {
            0.5 * (2. * b
                + (c - a) * t
                + (2. * a - 5. * b + 4. * c - d) * t * t
                + (3. * b - a - 3. * c + d) * t * t * t)
        };
        let line: Vec<Station> = (0..=last * FINE)
            .map(|k| {
                let i = (k / FINE).min(last - 1);
                let t = (k - i * FINE) as f32 / FINE as f32;
                let near = [i.saturating_sub(1), i, i + 1, (i + 2).min(last)];
                let [a, b, c, d] = near.map(|j| stations[j]);
                Station {
                    at: spline(a.at, b.at, c.at, d.at, t),
                    half: b.half.lerp(c.half, t),
                }
            })
            .collect();
        let mut reach = vec![0.];
        for pair in line.windows(2) {
            reach.push(reach[reach.len() - 1] + pair[0].at.distance(pair[1].at));
        }
        Self { line, reach, floor }
    }

    /// The spine's length (m).
    pub fn length(&self) -> f32 {
        self.reach[self.reach.len() - 1]
    }

    /// The spine `share` of the way from the first station to the last.
    pub fn frame(&self, share: f32) -> Frame {
        let far = share.clamp(0., 1.) * self.length();
        let i = self
            .reach
            .partition_point(|r| *r < far)
            .clamp(1, self.line.len() - 1);
        let (a, b) = (self.line[i - 1], self.line[i]);
        let t = (far - self.reach[i - 1]) / (self.reach[i] - self.reach[i - 1]).max(1e-6);
        let ends = [i.saturating_sub(3), (i + 2).min(self.line.len() - 1)];
        let along = (self.line[ends[1]].at - self.line[ends[0]].at).normalize();
        let side = along.cross(Vec3::Y).normalize();
        Frame {
            at: a.at.lerp(b.at, t),
            along,
            side,
            up: side.cross(along),
            half: a.half.lerp(b.half, t),
        }
    }

    /// A point `out` metres outside the skin, `share` of the way along and `turn` of the way
    /// round: 0 is the back, a quarter the side to the right of one who looks from the first
    /// station to the last, a half the belly.
    pub fn skin(&self, share: f32, turn: f32, out: f32) -> Vec3 {
        let f = self.frame(share);
        let (sin, cos) = (turn * TAU).sin_cos();
        let high = if cos > 0. { f.half.y } else { f.half.z };
        let mut p = f.at + f.side * (f.half.x + out) * sin + f.up * (high + out) * cos;
        p.y = p.y.max(self.floor);
        p
    }

    /// Lay the skin. `colour` is asked for each plank by its row round the hull and its column
    /// along it, and leaves out the ones it gives none.
    pub fn plank(
        &self,
        paints: &mut Paints,
        laid: &Planking,
        colour: impl Fn(usize, usize) -> Option<Colour>,
    ) {
        for row in 0..laid.round {
            for col in 0..laid.along {
                let Some(c) = colour(row, col) else { continue };
                let share = |k: usize| k as f32 / laid.along as f32;
                let turn = |k: f32| (row as f32 + 0.5 + k * laid.fill) / laid.round as f32;
                let at = |k: usize, edge: f32| self.skin(share(k), turn(edge), 0.);
                paints.board(
                    c,
                    [
                        at(col, -0.5),
                        at(col + 1, -0.5),
                        at(col + 1, 0.5),
                        at(col, 0.5),
                    ],
                );
            }
        }
    }

    /// A hoop round the hull, `wide` metres along it and `out` metres outside its skin.
    pub fn hoop(&self, paints: &mut Paints, c: Colour, share: f32, wide: f32, out: f32) {
        let half = 0.5 * wide / self.length();
        const SIDES: usize = 12;
        for k in 0..SIDES {
            let turn = |k: usize| k as f32 / SIDES as f32;
            let at = |end: f32, k: usize| self.skin(share + end * half, turn(k), out);
            paints.board(c, [at(-1., k), at(1., k), at(1., k + 1), at(-1., k + 1)]);
        }
    }

    /// A flat badge on the skin at `[share, turn]`: `[long, tall, thick, out]`, how long it is along
    /// the hull and tall across it, how thick, and how far its middle stands from the skin (m). Four
    /// corners make a sturgeon's diamond scute, ten an eye.
    pub fn badge(
        &self,
        paints: &mut Paints,
        c: Colour,
        [share, turn]: [f32; 2],
        [long, tall, thick, out]: [f32; 4],
        corners: usize,
    ) {
        let mid = self.skin(share, turn, out);
        let along = self.frame(share).along;
        let across = (self.skin(share, turn + 0.01, out) - mid).normalize_or(Vec3::Y);
        let outline: Vec<Vec3> = (0..corners)
            .map(|k| {
                let p = radial(k, corners);
                mid + along * p.x * 0.5 * long + across * p.y * 0.5 * tall
            })
            .collect();
        paints.plate(c, &outline, thick);
    }

    /// Thin walls for the fly along the skin, `solid` asked for each by its middle's place along
    /// and round the hull.
    pub fn wall(
        &self,
        m: &mut Model,
        [along, round]: [usize; 2],
        solid: impl Fn(f32, f32) -> bool,
    ) {
        for i in 0..along {
            for j in 0..round {
                let share = |k: f32| (i as f32 + k) / along as f32;
                let turn = |k: f32| (j as f32 + k) / round as f32;
                if !solid(share(0.5), turn(0.5)) {
                    continue;
                }
                let corners = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]]
                    .map(|[u, v]| self.skin(share(u), turn(v), 0.));
                let lo = corners.into_iter().reduce(Vec3::min).unwrap_or_default();
                let hi = corners.into_iter().reduce(Vec3::max).unwrap_or_default();
                m.collide((lo + hi) / 2., (hi - lo).max(Vec3::splat(0.15)));
            }
        }
    }
}

/// How far round from the back a plank lies: 0 on the back, 1 on the belly.
pub fn down_the_side(turn: f32) -> f32 {
    1. - (2. * turn.rem_euclid(1.) - 1.).abs()
}
