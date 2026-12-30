//! The vault over a hall of Paris's metro: an ellipse from wall to wall that springs over the
//! platforms' posters, open where the stairs come down through it, and the arches at its ends that
//! the trains go in under.

use bevy_math::{Vec2, Vec3};

use super::{BuiltHall, Run, cut_out};

/// How high (m) over the platforms it springs from the walls.
pub(super) const SPRING_M: f32 = 2.1;
/// How high (m) over the platforms the tunnels are, and the ends' arches over a tunnel's sides.
pub(super) const BORE_M: f32 = 3.15;
const MOUTH_M: f32 = 2.35;
/// In how many flat strips it is built.
const STRIPS: usize = 14;

/// A flat piece of a vault or of a wall under it: its corners, and how far (m) each is round the
/// arch from the first wall.
pub(super) struct Piece {
    pub corners: Vec<(Vec3, f32)>,
    /// Along the hall.
    pub along: Vec2,
    /// Toward those who look at it.
    pub towards: Vec3,
}

fn up(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

impl BuiltHall {
    /// The height of its ceiling over `p`.
    pub fn ceiling(&self, p: Vec2) -> f32 {
        if !self.vaulted {
            return self.floor + self.height;
        }
        let [left, right] = &self.walls;
        let mut nearest = (f32::INFINITY, 0.0);
        for i in 1..left.len() {
            let [a, b] = [i - 1, i].map(|k| (left[k] + right[k]) / 2.0);
            let dir = b - a;
            let share = ((p - a).dot(dir) / dir.length_squared()).clamp(0.0, 1.0);
            let away = (a + dir * share).distance(p);
            if away < nearest.0 {
                let half = dir.normalize_or_zero().perp_dot(left[i] - a).abs();
                let off = dir.normalize_or_zero().perp_dot(p - a).abs();
                nearest = (away, off / half);
            }
        }
        self.floor + self.arch(nearest.1)
    }

    /// The vault's height over the platforms, `share` of the way from its middle to a wall.
    fn arch(&self, share: f32) -> f32 {
        let share = share.clamp(0.0, 1.0);
        SPRING_M + (self.height - SPRING_M) * (1.0 - share * share).sqrt()
    }

    /// The vault in flat pieces, without what `runs` cut out of it.
    pub fn vault(&self, runs: &[Run]) -> Vec<Piece> {
        let mut all = Vec::new();
        if !self.vaulted {
            return all;
        }
        let crown = self.floor + self.height;
        let through = |r: &&Run| r.foot() < crown - 0.5 && r.top.y > crown;
        let holes: Vec<_> = runs.iter().filter(through).map(Run::body).collect();
        let [left, right] = &self.walls;
        // The share of the way from wall to wall, closer together where it is steep.
        let share = |k: usize| {
            let turn = k as f32 / STRIPS as f32 * std::f32::consts::PI;
            (1.0 - turn.cos()) / 2.0
        };
        for i in 1..left.len() {
            let at = |k: usize, f: f32| left[k].lerp(right[k], f);
            let along = (left[i] - left[i - 1]).normalize_or_zero();
            let wide = left[i].distance(right[i]);
            let mut round = 0.0;
            for k in 0..STRIPS {
                let [f, g] = [share(k), share(k + 1)];
                let [low, high] = [f, g].map(|f| self.floor + self.arch((2.0 * f - 1.0).abs()));
                let long = ((g - f) * wide).hypot(high - low);
                let quad = [at(i - 1, f), at(i, f), at(i, g), at(i - 1, g)];
                let mut pieces = vec![quad.to_vec()];
                for hole in &holes {
                    let cut = pieces.into_iter().flat_map(|p| cut_out(p, hole));
                    pieces = cut.collect();
                }
                let over = |p: &Vec2| {
                    let [near, far] = [quad[0], quad[3]].map(|q| along.perp_dot(p - q).abs());
                    let part = near / (near + far).max(1e-6);
                    (up(*p, low + (high - low) * part), round + long * part)
                };
                let axis = up((at(i - 1, 0.5) + at(i, 0.5)) / 2.0, self.floor);
                let mid = up((quad[0] + quad[2]) / 2.0, (low + high) / 2.0);
                all.extend(pieces.iter().map(|piece| Piece {
                    corners: piece.iter().map(over).collect(),
                    along,
                    towards: (axis - mid).normalize(),
                }));
                round += long;
            }
        }
        all
    }

    /// The walls at the hall's ends over the ways into the tunnels: arches as wide as each bed.
    pub fn mouths(&self) -> Vec<Piece> {
        const STEPS: usize = 10;
        let mut all = Vec::new();
        if !self.vaulted {
            return all;
        }
        let n = self.walls[0].len();
        // From wall to wall: a wall, then each platform's edges, then the other wall.
        let mut edges = vec![&self.walls[0]];
        edges.extend(self.platforms.iter().flatten());
        edges.push(&self.walls[1]);
        for (end, next) in [(0, 1), (n - 1, n - 2)] {
            let inward = (self.walls[0][next] - self.walls[0][end]).normalize_or_zero();
            for bed in edges.as_chunks::<2>().0 {
                let [a, b] = bed.map(|line| line[end]);
                let wide = a.distance(b);
                if wide < 2.0 {
                    continue;
                }
                let point = |k: usize| {
                    let share = k as f32 / STEPS as f32;
                    let p = a.lerp(b, share);
                    let off = 2.0 * share - 1.0;
                    let arch = MOUTH_M + (BORE_M - 0.05 - MOUTH_M) * (1.0 - off * off).sqrt();
                    let top = self.ceiling(p);
                    [up(p, (self.floor + arch).min(top)), up(p, top)]
                };
                for k in 0..STEPS {
                    let ([p0, q0], [p1, q1]) = (point(k), point(k + 1));
                    let across = |k: usize| wide * k as f32 / STEPS as f32;
                    all.push(Piece {
                        corners: vec![
                            (p0, across(k)),
                            (p1, across(k + 1)),
                            (q1, across(k + 1)),
                            (q0, across(k)),
                        ],
                        along: inward.perp(),
                        towards: up(inward, 0.0),
                    });
                }
            }
        }
        all
    }

    /// The wall over the foot of `run`, from the stair's own ceiling up to the vault.
    pub fn over_foot(&self, run: &Run) -> Vec<Piece> {
        const STEPS: usize = 6;
        let half = run.half + 0.2;
        let low = run.foot() + run.arrival;
        let point = |k: usize| {
            let v = half * (2.0 * k as f32 / STEPS as f32 - 1.0);
            let p = run.at(run.length, v, low);
            [p, p.with_y(self.ceiling(Vec2::new(p.x, p.z)).max(low))]
        };
        let across = |k: usize| 2.0 * half * k as f32 / STEPS as f32;
        (0..STEPS)
            .map(|k| {
                let ([p0, q0], [p1, q1]) = (point(k), point(k + 1));
                let at = [across(k), across(k + 1)];
                Piece {
                    corners: vec![(p0, at[0]), (p1, at[1]), (q1, at[1]), (q0, at[0])],
                    along: run.along.perp(),
                    towards: up(run.along, 0.0),
                }
            })
            .collect()
    }

    /// How high over its foot the ceiling of a stair down to it is.
    pub fn arrival(&self, run: &Run) -> f32 {
        let ends = [-run.half, run.half].map(|v| run.at(run.length, v, 0.0));
        let least = ends.map(|p| self.ceiling(Vec2::new(p.x, p.z)));
        least[0].min(least[1]) - self.floor
    }
}
