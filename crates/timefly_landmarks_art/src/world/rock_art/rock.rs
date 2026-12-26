//! Rock to paint and carve on: a mass lofted along `x` from cross-sections, so a face can lean,
//! overhang or hold a shelter, with flat walls where the figures go.
use super::*;

/// How far (m) a rock's foot reaches under the base, to meet the ground drawn below it.
const SKIRT_M: f32 = 1.5;
/// The length (m) of a collider's column along the rock, unless that makes over
/// [`COLUMNS`] of them, and the depth of its slices across it.
const COLLIDER_M: Vec2 = Vec2::new(3.0, 2.5);
const COLUMNS: usize = 24;

/// One corner of a cross-section, `(z, y)`, and the run from it to the next.
#[derive(Clone, Copy)]
pub(super) struct Corner {
    pub at: Vec2,
    /// Facets along the run at full detail.
    pub rows: usize,
    /// How far (m) the run's surface wanders: 0 keeps a wall flat for its figures.
    pub rough: f32,
    /// Which of the rock's palettes the run takes.
    pub palette: usize,
}

pub(super) const fn corner(z: f32, y: f32, rows: usize, rough: f32, palette: usize) -> Corner {
    Corner {
        at: Vec2::new(z, y),
        rows,
        rough,
        palette,
    }
}

/// A mass of rock along `x`, its face toward `+z`.
pub(super) struct Rock<'a> {
    pub half_m: f32,
    /// The length (m) over which each end falls to the ground.
    pub ends_m: f32,
    /// The facets' length (m) along the rock at full detail.
    pub step_m: f32,
    /// How thick (m) its beds of colour are, and how far along (m) one keeps its colour.
    pub beds_m: Vec2,
    pub palettes: &'a [[Colour; 3]],
    pub seed: u32,
    /// The section at `x`: from the front foot up the face, over the top and down the back.
    /// Every section has the same number of corners.
    pub section: &'a dyn Fn(f32) -> Vec<Corner>,
}

/// A hash of a lattice point in `[-1, 1)`.
fn lattice(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = seed ^ (x as u32).wrapping_mul(0x9E37_79B9) ^ (y as u32).wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0xC2B2_AE35);
    h = (h ^ (h >> 13)).wrapping_mul(0x27D4_EB2F);
    ((h ^ (h >> 16)) >> 8) as f32 / (1u32 << 23) as f32 - 1.0
}

/// Smooth noise in `[-1, 1)`, a unit apart.
pub(super) fn noise(p: Vec2, seed: u32) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let f = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let (x, y) = (i.x as i32, i.y as i32);
    let at = |dx, dy| lattice(x + dx, y + dy, seed);
    let low = at(0, 0) + (at(1, 0) - at(0, 0)) * f.x;
    let high = at(0, 1) + (at(1, 1) - at(0, 1)) * f.x;
    low + (high - low) * f.y
}

/// A hash of `k` in `[0, 1)`.
pub(super) fn chance(k: usize, seed: u32) -> f32 {
    0.5 + 0.5 * lattice(k as i32, 0, seed)
}

pub(super) fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A value read from `[x, value]` rows, eased from each to the next.
pub(super) fn along(rows: &[[f32; 2]], x: f32) -> f32 {
    let i = rows.partition_point(|r| r[0] < x);
    match (i.checked_sub(1).map(|j| rows[j]), rows.get(i)) {
        (Some([x0, a]), Some([x1, b])) => a + (b - a) * ease((x - x0) / (x1 - x0)),
        (Some([_, a]), None) => a,
        (None, Some([_, b])) => *b,
        (None, None) => 0.0,
    }
}

impl Rock<'_> {
    /// How much of its height the rock keeps at `x`.
    fn stand(&self, x: f32) -> f32 {
        ease((self.half_m - x.abs()) / self.ends_m)
    }

    /// The section at `x` as drawn: its corners lowered toward the ends, their feet buried.
    fn standing(&self, x: f32) -> Vec<Corner> {
        let stand = self.stand(x);
        let mut section = (self.section)(x);
        for c in &mut section {
            c.at.y = (c.at.y + SKIRT_M) * stand - SKIRT_M;
        }
        section
    }

    /// The section's points at `x`, each run cut to `share` of its rows, wandering by its
    /// roughness, and the palette of the run each starts. Past the foot each point strays along
    /// the rock by up to `stray` metres, and along its run, so the facets are no grid.
    fn points(&self, x: f32, share: f32, stray: f32) -> Vec<(Vec3, usize)> {
        let section = self.standing(x);
        let beside = self.standing(x + stray);
        let mut out = Vec::new();
        for (i, c) in section.iter().enumerate() {
            let last = i + 1 == section.len();
            let rows = if last {
                1
            } else {
                ((c.rows as f32 * share).round() as usize).max(1)
            };
            for r in 0..rows {
                let k = out.len() as i32;
                let off = |salt| lattice((x * 16.0).round() as i32, k, self.seed ^ salt);
                let mut shift = if k == 0 || last { 0.0 } else { off(22) * stray };
                // Not where a shelter's side turns in, which would raise fins there.
                if (beside[i].at.x - c.at.x).abs() > 1.2 * stray {
                    shift = 0.0;
                }
                let along = if r == 0 || stray == 0.0 {
                    0.0
                } else {
                    0.32 * off(21)
                };
                let t = (r as f32 + along) / rows as f32;
                out.push((self.point(x + shift, i, r == 0, t), c.palette));
            }
        }
        out
    }

    /// The surface at `x`, a share `t` along run `i` of the section, or on the corner it starts.
    fn point(&self, x: f32, i: usize, corner: bool, t: f32) -> Vec3 {
        let section = self.standing(x);
        let c = section[i];
        let Some(next) = section.get(i + 1) else {
            return Vec3::new(x, c.at.y, c.at.x);
        };
        let run = next.at - c.at;
        // Up the face the rock lies behind: outward is to the right of the way along.
        let out_of = Vec2::new(run.y, -run.x).normalize_or_zero();
        let before = i.checked_sub(1).map_or(0.0, |j| section[j].rough);
        let rough = if corner { before.min(c.rough) } else { c.rough };
        let p = c.at + run * t;
        let grain = Vec2::new(x / 5.0, (p.y - 0.6 * p.x) / 3.0);
        let wander =
            0.7 * noise(grain, self.seed) + 0.3 * noise(grain * 3.1, self.seed.wrapping_add(7));
        let q = p + out_of * (wander * rough * self.stand(x));
        Vec3::new(x, q.y, q.x)
    }

    /// Draws the rock and stands its colliders.
    pub fn build(&self, s: &mut Site) {
        self.build_over(s, None);
    }

    /// As [`Rock::build`], but with no collider under the top of the box `cave` (two corners),
    /// whose walls the caller stands.
    pub fn build_over(&self, s: &mut Site, cave: Option<[Vec3; 2]>) {
        let (step, share) = match s.lod {
            Lod::Full => (self.step_m, 1.0),
            Lod::Mid => (self.step_m * 2.5, 0.5),
            Lod::Far => (self.step_m * 7.0, 0.25),
        };
        let columns = ((2.0 * self.half_m / step).ceil() as usize).max(6);
        let at = |c: usize| self.half_m * (2.0 * c as f32 / columns as f32 - 1.0);
        let mut looks: Vec<Vec<Builder>> = self
            .palettes
            .iter()
            .map(|p| p.iter().map(|_| Builder::default()).collect())
            .collect();
        let stray = |c: usize| {
            if c == 0 || c == columns {
                0.0
            } else {
                0.6 * self.half_m / columns as f32
            }
        };
        let mut last = self.points(at(0), share, stray(0));
        for c in 1..=columns {
            let next = self.points(at(c), share, stray(c));
            for r in 0..next.len() - 1 {
                let quad = [last[r].0, next[r].0, next[r + 1].0, last[r + 1].0];
                let mid = (quad[0] + quad[2]) / 2.0;
                let bed = noise(
                    Vec2::new(mid.x, mid.y - 0.3 * mid.z) / self.beds_m,
                    self.seed ^ 5,
                ) + 0.35 * noise(Vec2::new(mid.x, mid.y + mid.z) * 1.7, self.seed ^ 9);
                let tone = usize::from(bed > -0.25) + usize::from(bed > 0.3);
                for [a, b, d] in [[0, 1, 2], [0, 2, 3]].map(|t| t.map(|i| quad[i])) {
                    if (b - a).cross(d - a).length() > 1e-4 {
                        looks[last[r].1][tone].add(&[a, b, d], &[[0, 1, 2]]);
                    }
                }
            }
            last = next;
        }
        for (palette, builders) in self.palettes.iter().zip(&looks) {
            for (colour, builder) in palette.iter().zip(builders) {
                if !builder.is_empty() {
                    s.m.part(*colour).append_shifted(builder, Vec3::ZERO);
                }
            }
        }
        self.colliders(s, cave);
    }

    /// How many slices the rock takes between two cuts: one where its surface is nearly level.
    fn slices(section: &[Vec2], cut: &[f32]) -> f32 {
        let climbs = section.windows(2).filter_map(|run| {
            let ([a, b], deep) = ([run[0], run[1]], (run[1].x - run[0].x).abs());
            let over = a.x.min(b.x) < cut[1] && a.x.max(b.x) > cut[0];
            (over && deep > 0.0).then(|| (b.y - a.y).abs() * (cut[1] - cut[0]) / deep)
        });
        let climb = climbs.fold(0.0, f32::max);
        (climb.min(cut[1] - cut[0]) / COLLIDER_M.y).ceil().max(1.0)
    }

    /// Boxes through the rock and not across a shelter's mouth.
    fn colliders(&self, s: &mut Site, cave: Option<[Vec3; 2]>) {
        let columns = ((2.0 * self.half_m / COLLIDER_M.x).ceil() as usize).min(COLUMNS);
        let width = 2.0 * self.half_m / columns as f32;
        for c in 0..columns {
            let x = -self.half_m + width * (c as f32 + 0.5);
            let section: Vec<Vec2> = self.standing(x).iter().map(|c| c.at).collect();
            // Slices end at the corners, so a wall's boxes stop at the wall.
            let mut cuts: Vec<f32> = section.iter().map(|p| p.x).collect();
            cuts.sort_unstable_by(f32::total_cmp);
            for pair in cuts.windows(2).filter(|p| p[1] - p[0] > 0.05) {
                let slices = Self::slices(&section, pair);
                let deep = (pair[1] - pair[0]) / slices;
                for k in 0..slices as usize {
                    let z = pair[0] + deep * (k as f32 + 0.5);
                    let over = cave.filter(|[lo, hi]| {
                        let reach = Vec2::new(width, deep) / 2.0;
                        x + reach.x > lo.x
                            && x - reach.x < hi.x
                            && z + reach.y > lo.z
                            && z - reach.y < hi.z
                    });
                    for [y0, y1] in rock_at(&section, z) {
                        let y0 = over.map_or(y0, |[_, hi]| y0.max(hi.y));
                        if y1 > 0.3 && y1 - y0 > 0.2 {
                            s.m.collide(
                                Vec3::new(x, (y0 + y1) / 2.0, z),
                                Vec3::new(width, y1 - y0, deep),
                            );
                        }
                    }
                }
            }
        }
    }
}

/// The heights between which a section is rock at `z`, from the ground up.
pub(super) fn rock_at(section: &[Vec2], z: f32) -> Vec<[f32; 2]> {
    let mut crossings = vec![-SKIRT_M];
    for i in 0..section.len() - 1 {
        let (a, b) = (section[i], section[i + 1]);
        if (a.x <= z) != (b.x <= z) {
            crossings.push(a.y + (b.y - a.y) * (z - a.x) / (b.x - a.x));
        }
    }
    crossings.sort_unstable_by(f32::total_cmp);
    // The foot itself is a crossing: rock lies between every pair counted down from the top.
    if crossings.len() % 2 == 1 {
        crossings.remove(0);
    }
    crossings.as_chunks::<2>().0.to_vec()
}

/// A block of rock standing apart, its face near upright: half its length, its height and depth.
pub(super) fn block(s: &mut Site, tones: [Colour; 3], [half, high, deep]: [f32; 3], seed: u32) {
    let section = |x: f32| {
        let crest = high * (1.0 + 0.16 * noise(Vec2::new(x / 3.0, 0.0), seed));
        vec![
            corner(0.5 * deep, 0.0, 3, 0.4, 0),
            corner(0.46 * deep, 0.62 * high, 3, 0.6, 0),
            corner(0.28 * deep, crest, 3, 0.5, 0),
            corner(-0.34 * deep, 0.9 * crest, 4, 0.7, 0),
            corner(-0.5 * deep, 0.0, 1, 0.0, 0),
        ]
    };
    Rock {
        half_m: half,
        ends_m: 0.3 * half,
        step_m: 0.9,
        beds_m: Vec2::new(5.0, 1.6),
        palettes: &[tones],
        seed,
        section: &section,
    }
    .build(s);
}

/// A weathered boulder of half-sizes `r`, sunk a third into the ground at `at`.
pub(super) fn boulder(s: &mut Site, tones: [Colour; 3], at: Vec3, r: Vec3, seed: u32) {
    let (rows, cols) = (s.steps(8, 5, 3), s.steps(14, 8, 5));
    let centre = at + Vec3::Y * (r.y * 0.45);
    let shape = |t: f32, u: f32| {
        // Close the seam: the last column repeats the first.
        let (polar, turn) = (t * PI, (u % 1.0) * TAU);
        let d = Vec3::new(
            polar.sin() * turn.cos(),
            polar.cos(),
            polar.sin() * turn.sin(),
        );
        let lump = noise(Vec2::new(d.x * 1.6 + 5.0, d.z * 1.6 + d.y), seed);
        centre + d * r * (1.0 + 0.16 * lump)
    };
    let mut looks = [const { Vec::new() }; 3];
    for i in 0..rows {
        for j in 0..cols {
            let p = |a: usize, b: usize| shape(a as f32 / rows as f32, b as f32 / cols as f32);
            let quad = [p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)];
            let out = (quad[0] + quad[2]) / 2.0 - centre;
            // Patches of colour wider than a facet, or the boulder is chequered.
            let d = out / r;
            let bed = noise(
                Vec2::new(d.x + 0.6 * d.z, d.y * 1.5 + 0.8 * d.z) * 1.4,
                seed ^ 5,
            );
            let tone = usize::from(bed > -0.2) + usize::from(bed > 0.3);
            looks[tone].push((quad, out));
        }
    }
    for (colour, quads) in tones.iter().zip(looks) {
        let part = s.m.part(*colour);
        for (q, out) in quads {
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                if (t[1] - t[0]).cross(t[2] - t[0]).length() > 1e-5 {
                    face(part, &t, out);
                }
            }
        }
    }
    s.m.collide(centre, r * 1.6);
}
