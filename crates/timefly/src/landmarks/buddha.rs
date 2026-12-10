//! A seated figure carved into a river cliff (landmark plan Task 27): the Leshan Giant Buddha
//! in Lingyun Hill's sandstone over the Min (`cliff_buddha`).
//!
//! The terrain's grid cannot hold the cliff, so the model carries the hill: a heightfield
//! taken from GLO-30 behind the cliff's face (its forest crest lifted to the surveyed top where
//! the radar smooths the drop) and in front of it down into the river, falling to just under
//! the drawn ground at its rim with a skirt below. The face is a sheer wall between the two
//! along `z = 0`; in its middle a niche is cut back into the hill, open to the sky, and in it
//! sits the Maitreya: on his bench, his hands on his knees, his feet on the terrace at the
//! water's edge.
//!
//! - **Carving** (`carved`): the monks cut from the head down (713–803); the niche reaches as
//!   far down as the share carved, the rock still whole below it.
//! - **The pavilion** (`pavilion`): the thirteen storeys of timber built over the figure,
//!   lost in the wars at the end of the Yuan.
//! - **Weathering** (`weathered`): the stone darkened and green with moss, as it stood until
//!   its repairs.
//!
//! Model space as [`super::models`]: `+x` along the cliff (the entry's yaw), `+z` out from the
//! face over the river (the way the figure looks), `+y` up from sea level (the entry's fixed
//! ground is at 0 m).
//!
//! The hill's geometry lives in its own file under `data/landmarks/sites/`, named by `site`:
//! the grid's `xs_m` along the face, the rows behind it (`back_zs_m` from 0 going back, their
//! heights `back_m`) and in front (`front_zs_m` from 0 going out, `front_m`), the terrace's
//! height `foot_m`, the niche's width and depth `niche_m` (both on grid lines) and the
//! figure's height `figure_m`.

use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::models::{Lod, Model, num, text};
use super::parts::{block, face, lathe};
use crate::geometry::Builder;

/// The surveyed sites, by name.
const SITES: &[(&str, &str)] = &[(
    "lingyun",
    include_str!("../../../../data/landmarks/sites/lingyun.json"),
)];

/// The cliff's red sandstone, streaked; the forest over the hill; the terrace's paving.
pub const CLIFF: [u8; 3] = [140, 100, 80];
pub const FOREST: [u8; 3] = [58, 88, 50];
const TERRACE: [u8; 3] = [150, 138, 120];
/// The river's bank and bed in front of the face, mostly under the water.
pub const BANK: [u8; 3] = [112, 102, 88];
/// The figure's stone, clean and weathered; its hair's dark curls.
pub const SANDSTONE: [u8; 3] = [168, 108, 84];
pub const WEATHERED: [u8; 3] = [112, 98, 78];
const HAIR: [u8; 3] = [66, 62, 58];
/// The pavilion's red timber and its grey tiles.
pub const TIMBER: [u8; 3] = [150, 64, 46];
const TILE: [u8; 3] = [72, 74, 78];

/// A face steeper than this rise over its run is bare rock.
const CLIFF_RISE: f32 = 1.4;
/// The skirt's depth under the rim (m) comes from the site; the colliders' cells along each
/// grid axis.
const COLLIDER_CELLS: usize = 3;
/// The pavilion: its storeys, their height (m), how far out from the face it stands, and its
/// eaves' reach.
const STOREYS: usize = 13;
const STOREY_M: f32 = 6.0;
const PAVILION_OUT_M: f32 = 18.0;
const EAVES_M: f32 = 2.2;
/// How far (m) the terrace's front reaches down, past the bank's drawn ground.
const TERRACE_DEPTH_M: f32 = 8.0;
/// The least share carved.
const MIN_CARVED: f32 = 0.25;
/// The figure's proportions are given for a 71 m figure and scaled to the site's.
const BASE_M: f32 = 71.0;
const SIDES: usize = 16;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    xs_m: Vec<f32>,
    back_zs_m: Vec<f32>,
    back_m: Vec<Vec<f32>>,
    front_zs_m: Vec<f32>,
    front_m: Vec<Vec<f32>>,
    foot_m: f32,
    niche_m: [f32; 2],
    figure_m: f32,
    skirt_m: f32,
}

impl Site {
    fn named(name: &str) -> Option<Self> {
        let (_, text) = SITES.iter().find(|(n, _)| *n == name)?;
        let s: Site = serde_json::from_str(text).ok()?;
        let rising = |v: &[f32]| v.windows(2).all(|w| w[1] > w[0]);
        let falling = |v: &[f32]| v.windows(2).all(|w| w[1] < w[0]);
        let grid = |zs: &[f32], hs: &[Vec<f32>]| {
            zs.len() >= 2
                && hs.len() == zs.len()
                && hs
                    .iter()
                    .all(|r| r.len() == s.xs_m.len() && r.iter().all(|h| h.is_finite()))
        };
        let [w, d] = s.niche_m;
        let on = |v: &[f32], x: f32| v.iter().any(|&q| (q - x).abs() < 1e-3);
        let ok = s.xs_m.len() >= 4
            && rising(&s.xs_m)
            && s.back_zs_m.first() == Some(&0.0)
            && falling(&s.back_zs_m)
            && s.front_zs_m.first() == Some(&0.0)
            && rising(&s.front_zs_m)
            && grid(&s.back_zs_m, &s.back_m)
            && grid(&s.front_zs_m, &s.front_m)
            && w > 0.0
            && d > 0.0
            && on(&s.xs_m, -w / 2.0)
            && on(&s.xs_m, w / 2.0)
            && on(&s.back_zs_m, -d)
            && s.figure_m > 0.0
            && s.foot_m.is_finite()
            && s.skirt_m >= 0.0;
        if !ok {
            return None;
        }
        // The figure fits its niche, under the rock round it.
        let k = s.figure_m / BASE_M;
        let crest = s
            .xs_m
            .iter()
            .enumerate()
            .filter(|(_, x)| x.abs() <= w / 2.0 + 1e-3)
            .map(|(i, _)| s.back_m[0][i].min(s.back_m[1][i]))
            .fold(f32::MAX, f32::min);
        let fits = 19.0 * k < w / 2.0 && 16.0 * k < d && crest > s.foot_m + s.figure_m;
        fits.then_some(s)
    }

    fn in_niche(&self, x0: f32, x1: f32, z0: f32, z1: f32) -> bool {
        let [w, d] = self.niche_m;
        x0 >= -w / 2.0 - 1e-3 && x1 <= w / 2.0 + 1e-3 && z0 >= -d - 1e-3 && z1 <= 1e-3
    }

    /// The lowest ground anywhere on the hill, less the skirt.
    fn base(&self) -> f32 {
        self.back_m
            .iter()
            .chain(&self.front_m)
            .flatten()
            .fold(f32::MAX, |a, &h| a.min(h))
            - self.skirt_m
    }
}

/// A heightfield's cells over `xs` × `zs` (either order along `z`), split into triangles each
/// coloured rock or `gentle` by its steepness; `skip` leaves a cell out.
fn heightfield(
    m: &mut Model,
    xs: &[f32],
    zs: &[f32],
    hs: &[Vec<f32>],
    gentle: [u8; 3],
    skip: &dyn Fn(f32, f32, f32, f32) -> bool,
) {
    for j in 0..zs.len() - 1 {
        for i in 0..xs.len() - 1 {
            let (za, zb) = (zs[j].min(zs[j + 1]), zs[j].max(zs[j + 1]));
            if skip(xs[i], xs[i + 1], za, zb) {
                continue;
            }
            let p = |ii: usize, jj: usize| Vec3::new(xs[ii], hs[jj][ii], zs[jj]);
            let q = [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)];
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
                let n = if n.y < 0.0 { -n } else { n };
                let run = Vec2::new(n.x, n.z).length();
                // A face's rise over its run is its normal's run over its rise.
                let colour = if run > n.y * CLIFF_RISE {
                    CLIFF
                } else {
                    gentle
                };
                face(m.part(colour), &t, Vec3::Y);
            }
        }
    }
}

/// A vertical quad over the segment from `a` to `b` in `(x, z)`, between `lo` and `hi` heights
/// at each end, facing `out`.
fn wall(b: &mut Builder, a: Vec2, c: Vec2, lo: [f32; 2], hi: [f32; 2], out: Vec3) {
    if hi[0] <= lo[0] && hi[1] <= lo[1] {
        return;
    }
    face(
        b,
        &[
            Vec3::new(a.x, lo[0], a.y),
            Vec3::new(c.x, lo[1], c.y),
            Vec3::new(c.x, hi[1].max(lo[1]), c.y),
            Vec3::new(a.x, hi[0].max(lo[0]), a.y),
        ],
        out,
    );
}

/// The hill: its top behind the face, the ground in front down into the river, the face, the
/// niche cut back to `floor`, and the skirt round the rim.
fn hill(m: &mut Model, s: &Site, floor: f32) {
    let skip_back = |x0: f32, x1: f32, z0: f32, z1: f32| s.in_niche(x0, x1, z0, z1);
    heightfield(m, &s.xs_m, &s.back_zs_m, &s.back_m, FOREST, &skip_back);
    let terrace = |x0: f32, x1: f32, _: f32, z1: f32| {
        x0.abs().max(x1.abs()) <= s.niche_m[0] / 2.0 + 1e-3 && z1 <= s.front_zs_m[1] + 1e-3
    };
    heightfield(m, &s.xs_m, &s.front_zs_m, &s.front_m, BANK, &terrace);
    let [w, d] = s.niche_m;
    let n = s.xs_m.len();
    let rock = m.part(CLIFF);
    // The face along z = 0, and across the niche the rock left below its floor.
    for i in 0..n - 1 {
        let (x0, x1) = (s.xs_m[i], s.xs_m[i + 1]);
        let lo = [s.front_m[0][i], s.front_m[0][i + 1]];
        let hi = if s.in_niche(x0, x1, -d, 0.0) {
            [floor, floor]
        } else {
            [s.back_m[0][i], s.back_m[0][i + 1]]
        };
        wall(
            rock,
            Vec2::new(x0, 0.0),
            Vec2::new(x1, 0.0),
            lo,
            hi,
            Vec3::Z,
        );
    }
    // The niche's sides and back wall, from its floor up to the hill's top.
    let kd = s
        .back_zs_m
        .iter()
        .position(|&z| (z + d).abs() < 1e-3)
        .expect("validated");
    for (side, out) in [(-w / 2.0, Vec3::X), (w / 2.0, Vec3::NEG_X)] {
        let i = s
            .xs_m
            .iter()
            .position(|&x| (x - side).abs() < 1e-3)
            .expect("validated");
        for j in 0..kd {
            let (z0, z1) = (s.back_zs_m[j], s.back_zs_m[j + 1]);
            let hi = [s.back_m[j][i], s.back_m[j + 1][i]];
            wall(
                rock,
                Vec2::new(side, z0),
                Vec2::new(side, z1),
                [floor; 2],
                hi,
                out,
            );
        }
    }
    for i in 0..n - 1 {
        let (x0, x1) = (s.xs_m[i], s.xs_m[i + 1]);
        if s.in_niche(x0, x1, -d, 0.0) {
            let hi = [s.back_m[kd][i], s.back_m[kd][i + 1]];
            wall(
                rock,
                Vec2::new(x0, -d),
                Vec2::new(x1, -d),
                [floor; 2],
                hi,
                Vec3::Z,
            );
        }
    }
    // The skirt: down from the rim round the back, the front's far edge and both ends.
    let base = s.base();
    let back_last = s.back_zs_m.len() - 1;
    let front_last = s.front_zs_m.len() - 1;
    for (row, z, out) in [
        (&s.back_m[back_last], s.back_zs_m[back_last], Vec3::NEG_Z),
        (&s.front_m[front_last], s.front_zs_m[front_last], Vec3::Z),
    ] {
        for i in 0..n - 1 {
            wall(
                rock,
                Vec2::new(s.xs_m[i], z),
                Vec2::new(s.xs_m[i + 1], z),
                [base; 2],
                [row[i], row[i + 1]],
                out,
            );
        }
    }
    for (i, out) in [(0, Vec3::NEG_X), (n - 1, Vec3::X)] {
        let x = s.xs_m[i];
        for (zs, hs) in [(&s.back_zs_m, &s.back_m), (&s.front_zs_m, &s.front_m)] {
            for j in 0..zs.len() - 1 {
                wall(
                    rock,
                    Vec2::new(x, zs[j]),
                    Vec2::new(x, zs[j + 1]),
                    [base; 2],
                    [hs[j][i], hs[j + 1][i]],
                    out,
                );
            }
        }
    }
    // The terrace at the figure's feet, out over the bank.
    block(
        m.part(TERRACE),
        Vec3::new(-w / 2.0, s.foot_m - TERRACE_DEPTH_M, 0.0),
        Vec3::new(w / 2.0, s.foot_m, s.front_zs_m[1]),
    );
    // The niche's floor: the terrace once carved down to it, else the rock left standing.
    let colour = if floor <= s.foot_m + 0.01 {
        TERRACE
    } else {
        CLIFF
    };
    block(
        m.part(colour),
        Vec3::new(-w / 2.0, floor - 0.5, -d),
        Vec3::new(w / 2.0, floor, 0.0),
    );
}

/// The hill's colliders: a box per few cells up to the lowest ground in it.
fn hill_colliders(m: &mut Model, s: &Site) {
    let base = s.base();
    for (zs, hs) in [(&s.back_zs_m, &s.back_m), (&s.front_zs_m, &s.front_m)] {
        for j in (0..zs.len() - 1).step_by(COLLIDER_CELLS) {
            let j1 = (j + COLLIDER_CELLS).min(zs.len() - 1);
            for i in (0..s.xs_m.len() - 1).step_by(COLLIDER_CELLS) {
                let i1 = (i + COLLIDER_CELLS).min(s.xs_m.len() - 1);
                let (x0, x1) = (s.xs_m[i], s.xs_m[i1]);
                let (z0, z1) = (zs[j].min(zs[j1]), zs[j].max(zs[j1]));
                let [w, d] = s.niche_m;
                let crosses = x0 < w / 2.0 && x1 > -w / 2.0 && z0 < 0.0 && z1 > -d;
                let top = if crosses {
                    s.foot_m
                } else {
                    (j..=j1)
                        .flat_map(|jj| (i..=i1).map(move |ii| hs[jj][ii]))
                        .fold(f32::MAX, f32::min)
                };
                if top > base + 1.0 {
                    m.collide(
                        Vec3::new((x0 + x1) / 2.0, (base + top) / 2.0, (z0 + z1) / 2.0),
                        Vec3::new(x1 - x0, top - base, z1 - z0),
                    );
                }
            }
        }
    }
}

/// The part of a convex polygon in `(x, y)` at or above `cut`.
fn above(poly: &[Vec2], cut: f32) -> Vec<Vec2> {
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        if p.y >= cut {
            out.push(p);
        }
        if (p.y - cut) * (q.y - cut) < 0.0 {
            out.push(p + (q - p) * (cut - p.y) / (q.y - p.y));
        }
    }
    out
}

/// A convex polygon in `(x, y)` extruded along `z` from `z0` to `z1`, closed.
fn slab_z(b: &mut Builder, poly: &[Vec2], z0: f32, z1: f32) {
    if poly.len() < 3 {
        return;
    }
    let mid = poly.iter().copied().sum::<Vec2>() / poly.len() as f32;
    let at = |q: Vec2, z: f32| Vec3::new(q.x, q.y, z);
    face(
        b,
        &poly.iter().map(|q| at(*q, z0)).collect::<Vec<_>>(),
        Vec3::NEG_Z,
    );
    face(
        b,
        &poly.iter().map(|q| at(*q, z1)).collect::<Vec<_>>(),
        Vec3::Z,
    );
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let e = (p + q) / 2.0 - mid;
        face(
            b,
            &[at(p, z0), at(q, z0), at(q, z1), at(p, z1)],
            Vec3::new(e.x, e.y, 0.0),
        );
    }
}

/// The seated Maitreya against the niche's back wall at `back`, his feet on `foot`, scaled by
/// `k` from a 71 m figure; only what stands above `cut` is carved.
fn figure(m: &mut Model, s: &Site, cut: f32, stone: [u8; 3], lod: Lod) {
    let k = s.figure_m / BASE_M;
    let (y0, back) = (s.foot_m, -s.niche_m[1]);
    let at = |x: f32, y: f32| Vec2::new(x * k, y0 + y * k);
    // Boxes as (x0, x1, y0, y1, z0, z1) in the 71 m figure's metres from the back wall, each
    // mirrored across the middle when `pair`.
    let boxes: &[([f32; 6], bool)] = &[
        // The thighs out to the knees, a little past the face.
        ([3.0, 13.0, 17.0, 27.0, 8.0, 29.0], true),
        // The robe's drape between the knees.
        ([-3.5, 3.5, 17.0, 25.0, 12.0, 27.0], false),
        // The shins and the feet on the terrace.
        ([3.5, 12.5, 4.0, 19.0, 21.0, 29.0], true),
        ([3.0, 12.0, 0.0, 5.0, 22.0, 36.0], true),
        // The upper arms, the forearms along the thighs, and the hands on the knees.
        ([13.5, 18.5, 28.0, 50.0, 3.0, 13.0], true),
        ([12.0, 17.0, 27.0, 32.0, 9.0, 25.0], true),
        ([4.0, 13.5, 27.0, 30.5, 19.0, 29.5], true),
        // The ears.
        ([5.0, 6.4, 57.0, 64.0, 8.0, 11.0], true),
    ];
    let stone_b = m.part(stone);
    for (b, pair) in boxes {
        let sides: &[f32] = if *pair { &[1.0, -1.0] } else { &[1.0] };
        for &sx in sides {
            let (xa, xb) = (b[0] * sx, b[1] * sx);
            let lo = Vec3::new(xa.min(xb) * k, (y0 + b[2] * k).max(cut), back + b[4] * k);
            let hi = Vec3::new(xa.max(xb) * k, y0 + b[3] * k, back + b[5] * k);
            if hi.y > lo.y {
                block(stone_b, lo, hi);
            }
        }
    }
    // The body, from the lap to the shoulders.
    let torso = [
        at(-13.0, 24.0),
        at(13.0, 24.0),
        at(14.5, 47.0),
        at(12.0, 52.5),
        at(-12.0, 52.5),
        at(-14.5, 47.0),
    ];
    slab_z(stone_b, &above(&torso, cut), back + k, back + 15.0 * k);
    if lod != Lod::Far {
        // The robe's folds across the chest and the hem over the shins.
        for (y, w) in [(30.0, 12.0), (35.0, 12.5), (40.0, 13.0), (45.0, 13.5)] {
            let lo = Vec3::new(-w * k, y0 + y * k, back + 15.0 * k);
            let hi = Vec3::new(w * k, y0 + (y + 0.8) * k, back + 15.6 * k);
            if lo.y > cut {
                block(stone_b, lo, hi);
            }
        }
    }
    let c = Vec2::new(0.0, back + 9.5 * k);
    let sides = if lod == Lod::Far { SIDES / 2 } else { SIDES };
    // The neck and the face up to the hairline.
    let face_profile: Vec<(f32, f32)> = [
        (4.2, 51.0),
        (4.2, 56.3),
        (4.6, 58.0),
        (5.3, 61.0),
        (5.4, 63.5),
    ]
    .iter()
    .map(|&(r, y)| (r * k, y0 + y * k))
    .filter(|&(_, y)| y >= cut)
    .collect();
    if face_profile.len() >= 2 {
        lathe(m.part(stone), c, &face_profile, sides, 0.0);
    }
    let hair: Vec<(f32, f32)> = [
        (5.5, 63.5),
        (5.3, 66.5),
        (4.3, 69.0),
        (2.6, 70.3),
        (0.0, 71.0),
    ]
    .iter()
    .map(|&(r, y)| (r * k, y0 + y * k))
    .collect();
    lathe(m.part(HAIR), c, &hair, sides, 0.0);
    // The nose.
    if lod != Lod::Far {
        block(
            m.part(stone),
            Vec3::new(-1.1 * k, y0 + 59.5 * k, c.y + 5.0 * k),
            Vec3::new(1.1 * k, y0 + 62.5 * k, c.y + 6.2 * k),
        );
    }
    let collide = |m: &mut Model, lo: Vec3, hi: Vec3| {
        let lo = lo.with_y(lo.y.max(cut));
        if hi.y > lo.y {
            m.collide((lo + hi) / 2.0, hi - lo);
        }
    };
    collide(
        m,
        Vec3::new(-14.5 * k, y0, back),
        Vec3::new(14.5 * k, y0 + 52.5 * k, back + 15.0 * k),
    );
    collide(
        m,
        Vec3::new(-13.0 * k, y0, back + 15.0 * k),
        Vec3::new(13.0 * k, y0 + 27.0 * k, back + 36.0 * k),
    );
    collide(
        m,
        Vec3::new(-5.5 * k, y0 + 52.5 * k, c.y - 5.5 * k),
        Vec3::new(5.5 * k, y0 + 71.0 * k, c.y + 5.5 * k),
    );
}

/// The thirteen storeys of timber over the niche, out over the terrace, each under its eaves.
fn pavilion(m: &mut Model, s: &Site) {
    let [w, d] = s.niche_m;
    let half = w / 2.0 + 1.0;
    for k in 0..STOREYS {
        let y = s.foot_m + STOREY_M * k as f32;
        block(
            m.part(TIMBER),
            Vec3::new(-half, y, -d),
            Vec3::new(half, y + STOREY_M - 0.8, PAVILION_OUT_M),
        );
        block(
            m.part(TILE),
            Vec3::new(-half - EAVES_M, y + STOREY_M - 0.8, -d),
            Vec3::new(half + EAVES_M, y + STOREY_M, PAVILION_OUT_M + EAVES_M),
        );
    }
    let top = s.foot_m + STOREY_M * STOREYS as f32;
    m.collide(
        Vec3::new(0.0, (s.foot_m + top) / 2.0, (PAVILION_OUT_M - d) / 2.0),
        Vec3::new(2.0 * half, top - s.foot_m, PAVILION_OUT_M + d),
    );
}

/// Params: `site`, `carved` (the share of the figure cut, from the head down, 0.25–1),
/// `pavilion`, `weathered`.
pub fn cliff_buddha(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let site = Site::named(text(params, "site")?)?;
    let carved = num(params, "carved")?;
    if !(MIN_CARVED..=1.0).contains(&carved) {
        return None;
    }
    let flag = |key: &str| match params.get(key) {
        None => Some(false),
        Some(v) => v.as_bool(),
    };
    let (roofed, weathered) = (flag("pavilion")?, flag("weathered")?);
    let cut = site.foot_m + site.figure_m * (1.0 - carved);
    let mut m = Model::default();
    hill(&mut m, &site, cut);
    hill_colliders(&mut m, &site);
    let stone = if weathered { WEATHERED } else { SANDSTONE };
    figure(&mut m, &site, cut, stone, lod);
    if roofed {
        pavilion(&mut m, &site);
    }
    Some(m)
}

#[cfg(test)]
#[path = "buddha_tests.rs"]
mod tests;
