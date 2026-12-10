//! An Inca estate on its ridge (landmark plan Task 23): Machu Picchu's terraces and houses on a
//! surveyed ground grid (`terraces`).
//!
//! Model space as [`super::models`]: `+x` along the entry's yaw, `+z` across it, `+y` up from
//! the entry's fixed height. The terrain's grid (1′) smooths a ridge like this one away, so the
//! model carries its own ground: a grid of heights from the DEM over the whole footprint, grass
//! where the site was laid out and forest round it, with a skirt down to `floor_m` under it, so
//! the drawn ground (and the entry's relief round the footprint) meets it at its edge. On it:
//!
//! - **Walls:** the terrace retaining walls and the free-standing walls, each a polyline of
//!   `[x, z, top, bottom]` points (flat in `walls_m`), drawn as a stone band 0.9 m thick.
//! - **Houses:** granite outlines from `foot_m` (under the lowest ground round them) to
//!   [`WALL_M`] over `floor_m`, under a steep thatched gable on their oriented box `gable_m`
//!   (`[x, z, length, width, turn°]`) with stone gable ends while roofed; once the roofs are
//!   gone, only their walls, a little lower and open to the sky.
//! - **Forest:** tree crowns over the forest cells at every stage, and over the whole site while
//!   it is `overgrown`.
//!
//! The site's geometry lives in its own file under `data/landmarks/sites/`, named by `site`;
//! the stage's params only say which roofs stand and whether the forest has the site.

use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::models::{Lod, Model, jitter};
use super::parts::{face, prism, triangulate};
use crate::geometry::Builder;

/// The surveyed sites, by name.
const SITES: &[(&str, &str)] = &[(
    "machu-picchu",
    include_str!("../../../../data/landmarks/sites/machu-picchu.json"),
)];

/// Cut granite, the grass of the terraces and plazas, the forest floor and the scrub that takes
/// an abandoned site, the thatch, and the tree crowns.
const GRANITE: [u8; 3] = [170, 164, 150];
const GRASS: [u8; 3] = [112, 142, 74];
const FOREST_FLOOR: [u8; 3] = [56, 80, 46];
const SCRUB: [u8; 3] = [74, 100, 56];
const THATCH: [u8; 3] = [148, 120, 76];
const CROWN: [u8; 3] = [52, 86, 46];

/// A house's walls (m) over its floor while roofed, and what stands of them in ruin.
pub const WALL_M: f32 = 3.0;
const RUIN_WALL_M: f32 = 2.4;
/// A ruined house's wall thickness (m), and a retaining wall's.
const HOUSE_WALL_THICK_M: f32 = 0.7;
const WALL_THICK_M: f32 = 0.9;
/// A gable's rise over its width, and how far (m) the thatch overhangs the walls.
const ROOF_RISE: f32 = 0.75;
const EAVE_M: f32 = 0.5;
/// A tree crown's radius (m) at full detail, how much it varies, and how high (m) its centre
/// stands over the ground; the younger growth on an abandoned site is smaller.
const CROWN_M: f32 = 4.5;
const CROWN_VARY: f32 = 0.3;
const CROWN_HEIGHT_M: f32 = 7.0;
const SCRUB_CROWN_M: f32 = 3.2;
const SCRUB_HEIGHT_M: f32 = 4.5;
/// How far (m) the flare round the ground's edge runs out for each metre it falls.
const FLARE_RUN: f32 = 1.0;
/// How far (m) the flare falls: the relief fitted round the footprint lies within about 40 m of
/// the surveyed ground at its edge, and the drawn ground under the knobs may lie lower than the
/// fit's (the 2026-12-10 renders showed a wall below a 70 m flare).
const FLARE_DROP_M: f32 = 100.0;
/// Where down the flare (shares of its run) the rows of crowns stand.
const FLARE_ROWS: [f32; 5] = [0.1, 0.3, 0.5, 0.7, 0.9];
/// The ground's colliders are blocks this many cells on a side.
const COLLIDER_CELLS: usize = 5;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stage {
    site: String,
    #[serde(default)]
    roofs: bool,
    #[serde(default)]
    overgrown: bool,
    #[serde(default)]
    seed: u32,
    /// The drawn ground's height at the footprint's two ends, which the shell adds to every
    /// fixed landmark's params. The site carries its own ground and flare, so it goes unused,
    /// but refusing it would leave the site undrawn in the game.
    #[serde(default, rename = "approach_end_m")]
    _approach_end_m: Option<[f32; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    ground: Ground,
    walls_m: Vec<Vec<f32>>,
    houses: Vec<House>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ground {
    origin_m: [f32; 2],
    step_m: f32,
    cols: usize,
    rows: usize,
    heights_m: Vec<f32>,
    /// One letter per cell, row by row: `g` grass, `f` forest.
    cover: String,
    floor_m: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct House {
    outline_m: Vec<[f32; 2]>,
    floor_m: f32,
    foot_m: f32,
    gable_m: [f32; 5],
}

impl Ground {
    fn at(&self, i: usize, j: usize) -> Vec3 {
        Vec3::new(
            self.origin_m[0] + i as f32 * self.step_m,
            self.heights_m[j * self.cols + i],
            self.origin_m[1] + j as f32 * self.step_m,
        )
    }

    /// Whether the cell with its least corner at `(i, j)` is grass.
    fn grass(&self, i: usize, j: usize) -> bool {
        let (i, j) = (i.min(self.cols - 2), j.min(self.rows - 2));
        self.cover.as_bytes()[j * (self.cols - 1) + i] == b'g'
    }

    /// The ground's height (m) at `(x, z)`, as the full grid draws it.
    fn height(&self, x: f32, z: f32) -> f32 {
        let fx = ((x - self.origin_m[0]) / self.step_m).clamp(0.0, (self.cols - 1) as f32 - 1e-4);
        let fz = ((z - self.origin_m[1]) / self.step_m).clamp(0.0, (self.rows - 1) as f32 - 1e-4);
        let (i, j) = (fx as usize, fz as usize);
        let (u, v) = (fx - i as f32, fz - j as f32);
        let h = |a: usize, b: usize| self.heights_m[(j + b) * self.cols + i + a];
        if u >= v {
            h(0, 0) + (h(1, 0) - h(0, 0)) * u + (h(1, 1) - h(1, 0)) * v
        } else {
            h(0, 0) + (h(0, 1) - h(0, 0)) * v + (h(1, 1) - h(0, 1)) * u
        }
    }

    /// The grid indices drawn at a stride of `s` cells, the last always among them.
    fn picks(n: usize, s: usize) -> Vec<usize> {
        let mut v: Vec<usize> = (0..n).step_by(s).collect();
        if v.last() != Some(&(n - 1)) {
            v.push(n - 1);
        }
        v
    }
}

impl Site {
    fn named(name: &str) -> Option<Site> {
        let (_, text) = SITES.iter().find(|(n, _)| *n == name)?;
        let site: Site = serde_json::from_str(text).ok()?;
        site.valid().then_some(site)
    }

    fn valid(&self) -> bool {
        let g = &self.ground;
        let finite = |v: &[f32]| v.iter().all(|x| x.is_finite());
        g.cols >= 2
            && g.rows >= 2
            && g.step_m > 0.0
            && g.heights_m.len() == g.cols * g.rows
            && finite(&g.heights_m)
            && g.cover.len() == (g.cols - 1) * (g.rows - 1)
            && g.cover.bytes().all(|c| c == b'g' || c == b'f')
            && g.heights_m.iter().all(|&h| h > g.floor_m)
            && self
                .walls_m
                .iter()
                .all(|w| w.len() >= 8 && w.len() % 4 == 0 && finite(w))
            && self.houses.iter().all(|h| {
                h.outline_m.len() >= 3
                    && h.outline_m
                        .iter()
                        .all(|p| p[0].is_finite() && p[1].is_finite())
                    && h.foot_m < h.floor_m
                    && h.gable_m[2] > 0.0
                    && h.gable_m[3] > 0.0
            })
    }
}

/// A hash of `k` under `seed` in [0, 1).
fn unit(seed: u32, k: u32) -> f32 {
    let mut h = seed ^ k.wrapping_mul(0x9E37_79B9);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    (h >> 8) as f32 / 16_777_216.0
}

/// The ground grid at a stride of `s` cells, its skirt and its floor.
fn ground(m: &mut Model, g: &Ground, s: usize, overgrown: bool) {
    let (is, js) = (Ground::picks(g.cols, s), Ground::picks(g.rows, s));
    // One smooth part for each cover, so the shading runs on across the cells.
    let (mut site, mut wild) = (Builder::default(), Builder::default());
    for b in 0..js.len() - 1 {
        for a in 0..is.len() - 1 {
            let (i0, i1, j0, j1) = (is[a], is[a + 1], js[b], js[b + 1]);
            let part = if g.grass(i0, j0) {
                &mut site
            } else {
                &mut wild
            };
            let (p00, p10, p01, p11) = (g.at(i0, j0), g.at(i1, j0), g.at(i0, j1), g.at(i1, j1));
            face(part, &[p00, p10, p11], Vec3::Y);
            face(part, &[p00, p11, p01], Vec3::Y);
        }
    }
    let colour = if overgrown { SCRUB } else { GRASS };
    for (colour, b) in [(colour, site), (FOREST_FLOOR, wild)] {
        if !b.is_empty() {
            m.smooth_part(colour).append_shifted(&b, Vec3::ZERO);
        }
    }
    // The flare round the edge, the wall from its toe down to the floor, and the floor under
    // it all.
    let flare = m.part(FOREST_FLOOR);
    let ring = flare_ring(g, s);
    for k in 0..ring.len() {
        let (p, q) = (ring[k], ring[(k + 1) % ring.len()]);
        let out = Vec3::new(
            p.1.x - p.0.x + q.1.x - q.0.x,
            0.0,
            p.1.z - p.0.z + q.1.z - q.0.z,
        );
        face(
            flare,
            &[p.0, q.0, q.1, p.1],
            out.normalize_or_zero() + Vec3::Y,
        );
        let low = |v: Vec3| Vec3::new(v.x, g.floor_m, v.z);
        face(flare, &[p.1, q.1, low(q.1), low(p.1)], out);
    }
    let toes: Vec<Vec2> = ring.iter().map(|(_, t)| Vec2::new(t.x, t.z)).collect();
    for t in triangulate(&toes) {
        let pts: Vec<Vec3> = t
            .iter()
            .map(|&i| Vec3::new(toes[i].x, g.floor_m, toes[i].y))
            .collect();
        face(flare, &pts, Vec3::NEG_Y);
    }
}

/// The ground's edge at a stride of `s` cells, round the grid, each point with its toe: the
/// flare runs out from the edge and [`FLARE_DROP_M`] down (no lower than the floor) at
/// [`FLARE_RUN`] metres out for each metre down, so where the drawn ground lies below the
/// model's edge a forested slope meets it, not a cliff; a wall drops from the toe to the floor.
/// A corner runs out along both its sides' normals.
fn flare_ring(g: &Ground, s: usize) -> Vec<(Vec3, Vec3)> {
    let (is, js) = (Ground::picks(g.cols, s), Ground::picks(g.rows, s));
    let (li, lj) = (g.cols - 1, g.rows - 1);
    let mut ring: Vec<(usize, usize)> = Vec::new();
    ring.extend(is.iter().map(|&i| (i, 0)));
    ring.extend(js[1..].iter().map(|&j| (li, j)));
    ring.extend(is.iter().rev().skip(1).map(|&i| (i, lj)));
    ring.extend(js.iter().rev().skip(1).take(js.len() - 2).map(|&j| (0, j)));
    ring.into_iter()
        .map(|(i, j)| {
            let x = if i == 0 {
                -1.0
            } else if i == li {
                1.0
            } else {
                0.0
            };
            let z = if j == 0 {
                -1.0
            } else if j == lj {
                1.0
            } else {
                0.0
            };
            let p = g.at(i, j);
            let drop = (p.y - g.floor_m).min(FLARE_DROP_M);
            let run = drop * FLARE_RUN;
            (p, Vec3::new(p.x + x * run, p.y - drop, p.z + z * run))
        })
        .collect()
}

/// A band of stone `thick` wide along the line `p → q`, each end from its `bottom` to its
/// `top`: a closed box with sloping top and bottom.
fn band(b: &mut Builder, [p, q]: [Vec2; 2], [tp, tq]: [f32; 2], [bp, bq]: [f32; 2], thick: f32) {
    let t = (q - p).normalize_or_zero();
    if t == Vec2::ZERO {
        return;
    }
    let n = Vec2::new(-t.y, t.x) * (thick / 2.0);
    let v = |c: Vec2, y: f32| Vec3::new(c.x, y, c.y);
    let (pl, pr, ql, qr) = (p + n, p - n, q + n, q - n);
    let side = Vec3::new(n.x, 0.0, n.y);
    let along = Vec3::new(t.x, 0.0, t.y);
    face(b, &[v(pl, bp), v(ql, bq), v(ql, tq), v(pl, tp)], side);
    face(b, &[v(pr, bp), v(qr, bq), v(qr, tq), v(pr, tp)], -side);
    face(b, &[v(pl, tp), v(ql, tq), v(qr, tq), v(pr, tp)], Vec3::Y);
    face(
        b,
        &[v(pl, bp), v(ql, bq), v(qr, bq), v(pr, bp)],
        Vec3::NEG_Y,
    );
    face(b, &[v(pl, bp), v(pr, bp), v(pr, tp), v(pl, tp)], -along);
    face(b, &[v(ql, bq), v(qr, bq), v(qr, tq), v(ql, tq)], along);
}

fn walls(m: &mut Model, site: &Site) {
    for (k, w) in site.walls_m.iter().enumerate() {
        let b = m.part(jitter(GRANITE, k as u32, 6));
        let pts: Vec<[f32; 4]> = w
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| [c[0], c[1], c[2], c[3]])
            .collect();
        for s in pts.windows(2) {
            let [a, c] = [s[0], s[1]];
            band(
                b,
                [Vec2::new(a[0], a[1]), Vec2::new(c[0], c[1])],
                [a[2], c[2]],
                [a[3], c[3]],
                WALL_THICK_M,
            );
        }
    }
}

/// A steep thatched gable on the oriented box `[x, z, length, width, turn°]`, its eaves at
/// `eave`, with stone gable ends.
fn roof(m: &mut Model, [x, z, length, width, turn]: [f32; 5], eave: f32) {
    let (s, c) = turn.to_radians().sin_cos();
    let (u, w) = (Vec2::new(c, s), Vec2::new(-s, c));
    let centre = Vec2::new(x, z);
    let ridge = eave + ROOF_RISE * width;
    let half = length / 2.0;
    let span = width / 2.0 + EAVE_M;
    let v = |a: f32, b: f32, y: f32| {
        let p = centre + u * a + w * b;
        Vec3::new(p.x, y, p.y)
    };
    let thatch = m.part(THATCH);
    for side in [-1.0f32, 1.0] {
        let out = Vec3::new(w.x * side, span / (ridge - eave).max(0.1), w.y * side);
        face(
            thatch,
            &[
                v(-half - EAVE_M, side * span, eave),
                v(half + EAVE_M, side * span, eave),
                v(half + EAVE_M, 0.0, ridge),
                v(-half - EAVE_M, 0.0, ridge),
            ],
            out,
        );
    }
    face(
        thatch,
        &[
            v(-half - EAVE_M, -span, eave),
            v(half + EAVE_M, -span, eave),
            v(half + EAVE_M, span, eave),
            v(-half - EAVE_M, span, eave),
        ],
        Vec3::NEG_Y,
    );
    for end in [-1.0f32, 1.0] {
        let a = end * (half + EAVE_M);
        face(
            m.part(THATCH),
            &[v(a, -span, eave), v(a, span, eave), v(a, 0.0, ridge)],
            Vec3::new(u.x * end, 0.0, u.y * end),
        );
        // The stone gable stands in the wall's plane, under the thatch's overhang.
        let a = end * half;
        let inner = width / 2.0;
        face(
            m.part(GRANITE),
            &[
                v(a, -inner, eave),
                v(a, inner, eave),
                v(a, 0.0, eave + ROOF_RISE * inner),
            ],
            Vec3::new(u.x * end, 0.0, u.y * end),
        );
    }
}

fn houses(m: &mut Model, site: &Site, roofs: bool, lod: Lod) {
    for (k, h) in site.houses.iter().enumerate() {
        let outline: Vec<Vec2> = h.outline_m.iter().map(|p| Vec2::new(p[0], p[1])).collect();
        let stone = jitter(GRANITE, 100 + k as u32, 8);
        if roofs || lod == Lod::Far {
            let top = h.floor_m + if roofs { WALL_M } else { RUIN_WALL_M };
            prism(m.part(stone), &outline, h.foot_m, top, true);
            if roofs {
                roof(m, h.gable_m, top);
            }
            continue;
        }
        // Roofless: each wall a band inside the outline, open to the sky.
        let mid = outline.iter().copied().sum::<Vec2>() / outline.len() as f32;
        let b = m.part(stone);
        let top = h.floor_m + RUIN_WALL_M;
        for i in 0..outline.len() {
            let (p, q) = (outline[i], outline[(i + 1) % outline.len()]);
            let e = (q - p).normalize_or_zero();
            let mut n = Vec2::new(-e.y, e.x);
            if n.dot(mid - (p + q) / 2.0) < 0.0 {
                n = -n;
            }
            let inset = n * (HOUSE_WALL_THICK_M / 2.0);
            band(
                b,
                [p + inset, q + inset],
                [top, top],
                [h.foot_m, h.foot_m],
                HOUSE_WALL_THICK_M,
            );
        }
    }
}

/// A tree's crown: an octahedron of radius `r` at `c`, flattened a little.
fn crown(b: &mut Builder, c: Vec3, r: f32) {
    let h = 0.8 * r;
    let p = [
        c + Vec3::new(r, 0.0, 0.0),
        c + Vec3::new(0.0, 0.0, r),
        c + Vec3::new(-r, 0.0, 0.0),
        c + Vec3::new(0.0, 0.0, -r),
        c + Vec3::new(0.0, h, 0.0),
        c + Vec3::new(0.0, -h, 0.0),
    ];
    b.add(
        &p,
        &[
            [0, 4, 1],
            [1, 4, 2],
            [2, 4, 3],
            [3, 4, 0],
            [0, 1, 5],
            [1, 2, 5],
            [2, 3, 5],
            [3, 0, 5],
        ],
    );
}

/// Crowns over the forest cells, and over the grass ones too while the site is overgrown: one
/// a cell at full detail, one per `s × s` cells, larger, further off.
fn forest(m: &mut Model, g: &Ground, s: usize, overgrown: bool, seed: u32) {
    let grow = (s as f32).sqrt();
    let (lo, hi) = (
        Vec2::new(g.origin_m[0], g.origin_m[1]),
        Vec2::new(g.at(g.cols - 1, 0).x, g.at(0, g.rows - 1).z),
    );
    let parts: Vec<[u8; 3]> = (0..4).map(|k| jitter(CROWN, seed + k, 10)).collect();
    let mut builders: Vec<Builder> = parts.iter().map(|_| Builder::default()).collect();
    for j in (0..g.rows - 1).step_by(s) {
        for i in (0..g.cols - 1).step_by(s) {
            let grass = g.grass(i, j);
            if grass && !overgrown {
                continue;
            }
            let k = (j * g.cols + i) as u32;
            let (r0, rise) = if grass {
                (SCRUB_CROWN_M, SCRUB_HEIGHT_M)
            } else {
                (CROWN_M, CROWN_HEIGHT_M)
            };
            let r = r0 * grow * (1.0 + CROWN_VARY * (2.0 * unit(seed, 3 * k) - 1.0));
            let cell = g.step_m * s as f32;
            let p = Vec2::new(
                g.origin_m[0] + i as f32 * g.step_m + cell * unit(seed, 3 * k + 1),
                g.origin_m[1] + j as f32 * g.step_m + cell * unit(seed, 3 * k + 2),
            )
            .clamp(lo + r, hi - r);
            let y = g.height(p.x, p.y) + rise;
            crown(&mut builders[(k % 4) as usize], Vec3::new(p.x, y, p.y), r);
        }
    }
    // Down the flare, a few rows of crowns along each of its strips.
    for (k, w) in flare_ring(g, s).windows(2).enumerate() {
        let [(p0, t0), (p1, t1)] = [w[0], w[1]];
        for (row, f) in FLARE_ROWS.iter().enumerate() {
            let key = (100_000 + 8 * k + row) as u32;
            let along = unit(seed, 3 * key);
            let top = p0.lerp(p1, along);
            let toe = t0.lerp(t1, along);
            let r = CROWN_M * grow * (1.0 + CROWN_VARY * (2.0 * unit(seed, 3 * key + 1) - 1.0));
            let c = top.lerp(toe, *f) + Vec3::Y * (CROWN_HEIGHT_M * 0.6);
            crown(&mut builders[(key % 4) as usize], c, r);
        }
    }
    for (colour, b) in parts.into_iter().zip(builders) {
        if !b.is_empty() {
            m.part(colour).append_shifted(&b, Vec3::ZERO);
        }
    }
}

/// Blocks of the ground, from the floor to the highest ground in each.
fn colliders(m: &mut Model, g: &Ground) {
    for j in (0..g.rows - 1).step_by(COLLIDER_CELLS) {
        for i in (0..g.cols - 1).step_by(COLLIDER_CELLS) {
            let (i1, j1) = (
                (i + COLLIDER_CELLS).min(g.cols - 1),
                (j + COLLIDER_CELLS).min(g.rows - 1),
            );
            let top = (j..=j1)
                .flat_map(|b| (i..=i1).map(move |a| (a, b)))
                .map(|(a, b)| g.heights_m[b * g.cols + a])
                .fold(f32::MIN, f32::max);
            let (p, q) = (g.at(i, j), g.at(i1, j1));
            let lo = Vec3::new(p.x, g.floor_m, p.z);
            let hi = Vec3::new(q.x, top, q.z);
            m.collide((lo + hi) / 2.0, hi - lo);
        }
    }
}

/// An Inca site from its surveyed ground, walls and houses.
pub fn terraces(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let stage: Stage = serde_json::from_value(Value::Object(params.clone())).ok()?;
    let site = Site::named(&stage.site)?;
    let stride = match lod {
        Lod::Full => 1,
        Lod::Mid => 2,
        Lod::Far => 4,
    };
    let mut m = Model::default();
    ground(&mut m, &site.ground, stride, stage.overgrown);
    if lod != Lod::Far {
        walls(&mut m, &site);
    }
    houses(&mut m, &site, stage.roofs, lod);
    forest(&mut m, &site.ground, stride, stage.overgrown, stage.seed);
    colliders(&mut m, &site.ground);
    Some(m)
}

#[cfg(test)]
#[path = "inca_tests.rs"]
mod tests;
