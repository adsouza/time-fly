//! A Chinese imperial palace (landmark plan Task 25): the Forbidden City's halls, courtyards,
//! walls and moat from its survey (`palace_halls`).
//!
//! Model space as [`super::models`]: `+x` along the entry's yaw (up the palace's axis, north),
//! `+z` across it, `+y` up from the pad. The site is drawn from four kinds of part:
//!
//! - **Slabs:** outlines raised from `y0_m` to `y1_m` in one stuff: the courtyards' paving, the
//!   three-tier marble terraces, the red walls and their tiled copings, the Meridian Gate's
//!   platform, the gardens' lawns.
//! - **Halls:** red-walled halls on a rectangle from `base_m` to their eaves, under a roof of
//!   yellow glazed tiles rising to `ridge_m`: hipped (the ridge two-fifths of the length short
//!   of each end), hip-and-gable (a longer ridge), gabled (the full length) or pyramidal (a
//!   point). With `lower_m`, a second, lower eave runs round the hall: a skirt roof from
//!   `lower_m[0]` up to the walls at `lower_m[1]`, the upper walls set in over it.
//! - **Walls:** the courtyards' walls as polylines, red under a tiled coping.
//! - **Water:** the moat round the palace and the Inner Golden Water River; and the gardens'
//!   trees.
//!
//! The site's geometry lives in its own file under `data/landmarks/sites/`, named by `site`.

use crate::prelude::*;
use serde::Deserialize;

use super::models::{GROUND_TOP_M, Lod, Model, jitter};
use super::parts::{face, prism};
use crate::geometry::Builder;
use timefly_core::landmarks::params::sites::PalaceHalls;

/// The surveyed sites, by name.
const SITES: &[(&str, &str)] = &[(
    "forbidden-city",
    include_str!("../../../data/landmarks/sites/forbidden-city.json"),
)];

/// The palace's vermilion walls, its yellow glazed tiles (and the green of the princes' halls),
/// the courtyards' grey brick paving, the white marble terraces, and the gardens' lawn and trees.
pub const RED: [u8; 3] = [150, 46, 38];
pub const YELLOW: [u8; 3] = [214, 168, 52];
const GREEN_TILE: [u8; 3] = [72, 120, 84];
pub const PAVING: [u8; 3] = [146, 142, 134];
pub const MARBLE: [u8; 3] = [224, 222, 214];
const LAWN: [u8; 3] = [96, 132, 70];
const CROWN: [u8; 3] = [44, 78, 48];
pub const WATER: [u8; 3] = [58, 88, 92];
/// The eaves' dark undersides (a hall's frieze under its roof).
const SHADE: [u8; 3] = [70, 60, 52];

/// Water's top over the pad (m).
const WATER_TOP_M: f32 = GROUND_TOP_M + 0.07;
/// How far (m) a roof's eaves overhang the walls, and a lower eave's skirt.
const OVERHANG_M: f32 = 1.4;
const SKIRT_M: f32 = 3.2;
/// The frieze under the eaves (m).
const FRIEZE_M: f32 = 0.8;
/// A courtyard wall's height and thickness (m), and its coping's.
const WALL_M: f32 = 6.5;
const WALL_THICK_M: f32 = 1.6;
const COPING_M: f32 = 0.7;
/// The hipped roof's ridge falls short of each end by this share of the hall's width; the
/// hip-and-gable's by less.
const HIP_INSET: f32 = 0.5;
const HIP_GABLE_INSET: f32 = 0.22;
/// At range, halls smaller than this (m²) and courtyard walls go.
const FAR_HALL_M2: f32 = 900.0;
const MID_HALL_M2: f32 = 60.0;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    slabs: Vec<Slab>,
    halls: Vec<Hall>,
    walls_m: Vec<Vec<[f32; 2]>>,
    waters: Vec<Vec<[f32; 2]>>,
    moat: Vec<Vec<[f32; 2]>>,
    /// `[x, z, radius]`.
    trees_m: Vec<[f32; 3]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Slab {
    outline_m: Vec<[f32; 2]>,
    y0_m: f32,
    y1_m: f32,
    stuff: Stuff,
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
enum Stuff {
    Paving,
    Marble,
    Red,
    Tile,
    Lawn,
}

impl Stuff {
    fn colour(self) -> [u8; 3] {
        match self {
            Stuff::Paving => PAVING,
            Stuff::Marble => MARBLE,
            Stuff::Red => RED,
            Stuff::Tile => YELLOW,
            Stuff::Lawn => LAWN,
        }
    }
}

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub(super) enum Roof {
    Hip,
    HipGable,
    Gable,
    Pyramid,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Hall {
    /// `[x0, z0, x1, z1]`.
    rect_m: [f32; 4],
    base_m: f32,
    eave_m: f32,
    ridge_m: f32,
    roof: Roof,
    /// A lower eave: the skirt's foot and where it meets the upper walls.
    #[serde(default)]
    lower_m: Option<[f32; 2]>,
    #[serde(default)]
    tiles: Option<String>,
    /// The Hall of Supreme Harmony, which the fly may enter ([`super::supreme_harmony`]).
    #[serde(default)]
    enterable: bool,
}

impl Site {
    fn named(name: &str) -> Option<Self> {
        let (_, text) = SITES.iter().find(|(n, _)| *n == name)?;
        serde_json::from_str(text).ok()
    }
}

impl Hall {
    fn area(&self) -> f32 {
        let [x0, z0, x1, z1] = self.rect_m;
        (x1 - x0) * (z1 - z0)
    }
}

fn v2(p: [f32; 2]) -> Vec2 {
    Vec2::new(p[0], p[1])
}

fn outline(p: &[[f32; 2]]) -> Vec<Vec2> {
    p.iter().map(|q| v2(*q)).collect()
}

/// A closed solid between a quad `lo` and the quad `hi` over it (corners in the same order),
/// each face turned out from the middle; faces that close to nothing are left out.
pub(super) fn hexa(b: &mut Builder, lo: [Vec3; 4], hi: [Vec3; 4]) {
    let c = (lo.iter().chain(hi.iter()).copied().sum::<Vec3>()) / 8.0;
    let mut quad = |q: [Vec3; 4]| {
        let n = (q[1] - q[0]).cross(q[2] - q[0]) + (q[2] - q[0]).cross(q[3] - q[0]);
        if n.length_squared() < 1e-8 {
            return;
        }
        let mid = q.iter().copied().sum::<Vec3>() / 4.0;
        face(b, &q, mid - c);
    };
    quad(lo);
    quad(hi);
    for k in 0..4 {
        let j = (k + 1) % 4;
        quad([lo[k], lo[j], hi[j], hi[k]]);
    }
}

pub(super) fn corners([x0, z0, x1, z1]: [f32; 4], y: f32) -> [Vec3; 4] {
    [
        Vec3::new(x0, y, z0),
        Vec3::new(x1, y, z0),
        Vec3::new(x1, y, z1),
        Vec3::new(x0, y, z1),
    ]
}

pub(super) fn grow([x0, z0, x1, z1]: [f32; 4], d: f32) -> [f32; 4] {
    [x0 - d, z0 - d, x1 + d, z1 + d]
}

/// A box over `r` from `y0` to `y1`.
fn block(b: &mut Builder, r: [f32; 4], y0: f32, y1: f32) {
    hexa(b, corners(r, y0), corners(r, y1));
}

/// A roof over `r` (its eaves already grown) from `y` up to `top`: the ridge along the longer
/// side, short of each end by `inset` of the width (0 for a gable, a point for a pyramid).
pub(super) fn roof(b: &mut Builder, r: [f32; 4], y: f32, top: f32, kind: Roof) {
    let [x0, z0, x1, z1] = r;
    let (lx, lz) = (x1 - x0, z1 - z0);
    let (cx, cz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let w = lx.min(lz);
    let end = match kind {
        Roof::Hip => HIP_INSET * w,
        Roof::HipGable => HIP_GABLE_INSET * w,
        Roof::Gable => 0.0,
        Roof::Pyramid => lx.max(lz) / 2.0,
    };
    let ridge = if lx >= lz {
        let h = (lx / 2.0 - end).max(0.0);
        [cx - h, cz, cx + h, cz]
    } else {
        let h = (lz / 2.0 - end).max(0.0);
        [cx, cz - h, cx, cz + h]
    };
    hexa(b, corners(r, y), corners(ridge, top));
}

fn hall(m: &mut Model, h: &Hall, seed: u32, k: usize) {
    let tiles = match h.tiles.as_deref() {
        Some("green") => GREEN_TILE,
        _ => YELLOW,
    };
    let r = h.rect_m;
    let walls = m.part(jitter(RED, seed + k as u32, 4));
    match h.lower_m {
        Some([skirt, upper]) => {
            block(walls, r, h.base_m, skirt);
            // The upper storey, set in over the skirt.
            let w = (r[2] - r[0]).min(r[3] - r[1]);
            let inner = grow(r, -(w * 0.12).min(SKIRT_M));
            block(walls, inner, skirt, h.eave_m - FRIEZE_M);
            block(m.part(SHADE), inner, h.eave_m - FRIEZE_M, h.eave_m);
            let b = m.part(tiles);
            hexa(
                b,
                corners(grow(r, SKIRT_M), skirt),
                corners(grow(inner, 0.2), upper),
            );
            roof(b, grow(inner, OVERHANG_M), h.eave_m, h.ridge_m, h.roof);
        }
        None => {
            block(walls, r, h.base_m, h.eave_m - FRIEZE_M);
            block(m.part(SHADE), r, h.eave_m - FRIEZE_M, h.eave_m);
            roof(
                m.part(tiles),
                grow(r, OVERHANG_M),
                h.eave_m,
                h.ridge_m,
                h.roof,
            );
        }
    }
}

/// A wall along `p`–`q` from the ground to [`WALL_M`], its coping over it, run out half its
/// thickness past each end so the joints close.
fn wall(walls: &mut Builder, coping: &mut Builder, p: Vec2, q: Vec2) {
    let d = (q - p).normalize_or(Vec2::X);
    let s = Vec2::new(-d.y, d.x);
    let (p, q) = (p - d * WALL_THICK_M / 2.0, q + d * WALL_THICK_M / 2.0);
    let quad = |half: f32, y: f32| {
        [p - s * half, q - s * half, q + s * half, p + s * half].map(|c| Vec3::new(c.x, y, c.y))
    };
    let t = WALL_THICK_M / 2.0;
    hexa(walls, quad(t, 0.0), quad(t, WALL_M));
    hexa(coping, quad(t + 0.4, WALL_M), quad(0.05, WALL_M + COPING_M));
}

fn crown(b: &mut Builder, c: Vec3, r: f32) {
    let h = 1.1 * r;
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

/// The Forbidden City from its surveyed site.
pub fn palace_halls(st: &PalaceHalls, lod: Lod) -> Option<Model> {
    let site = Site::named(&st.site)?;
    let mut m = Model::default();
    for w in &site.moat {
        prism(m.part(WATER), &outline(w), 0.0, WATER_TOP_M, false);
    }
    for s in &site.slabs {
        let pts = outline(&s.outline_m);
        prism(m.part(s.stuff.colour()), &pts, s.y0_m, s.y1_m, false);
        if s.y1_m - s.y0_m > 2.0 {
            let (lo, hi) = pts
                .iter()
                .fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
            // Long walls only as their bounding boxes where those stay thin.
            if (hi - lo).min_element() < 40.0 || s.stuff == Stuff::Marble {
                m.collide(
                    Vec3::new(
                        (lo.x + hi.x) / 2.0,
                        (s.y0_m + s.y1_m) / 2.0,
                        (lo.y + hi.y) / 2.0,
                    ),
                    Vec3::new(hi.x - lo.x, s.y1_m - s.y0_m, hi.y - lo.y),
                );
            }
        }
    }
    for w in &site.waters {
        prism(m.part(WATER), &outline(w), 0.0, WATER_TOP_M + 0.02, false);
    }
    let least = match lod {
        Lod::Full => 0.0,
        Lod::Mid => MID_HALL_M2,
        Lod::Far => FAR_HALL_M2,
    };
    for (k, h) in site.halls.iter().enumerate() {
        if h.area() < least {
            continue;
        }
        if h.enterable && lod != Lod::Far {
            let [x0, z0, x1, z1] = h.rect_m;
            let front = Vec2::new(x0, 0.5 * (z0 + z1));
            debug_assert_eq!(
                [x1 - x0, z1 - z0].map(|d| (d * 10.0).round()),
                [366.0, 635.0]
            );
            m.extend_placed(super::supreme_harmony::hall(lod), front, 0.0);
            continue;
        }
        hall(&mut m, h, st.seed, k);
        if h.area() > 400.0 {
            let [x0, z0, x1, z1] = h.rect_m;
            m.collide(
                Vec3::new(
                    (x0 + x1) / 2.0,
                    (h.base_m + h.ridge_m) / 2.0,
                    (z0 + z1) / 2.0,
                ),
                Vec3::new(x1 - x0, h.ridge_m - h.base_m, z1 - z0),
            );
        }
    }
    if lod != Lod::Far {
        let (mut walls, mut coping) = (Builder::default(), Builder::default());
        for line in &site.walls_m {
            for w in line.windows(2) {
                wall(&mut walls, &mut coping, v2(w[0]), v2(w[1]));
            }
        }
        m.part(RED).append_shifted(&walls, Vec3::ZERO);
        m.part(YELLOW).append_shifted(&coping, Vec3::ZERO);
        let mut trees = Builder::default();
        for [x, z, r] in &site.trees_m {
            crown(&mut trees, Vec3::new(*x, 2.5 + 1.1 * r, *z), *r);
        }
        m.part(CROWN).append_shifted(&trees, Vec3::ZERO);
    }
    Some(m)
}

#[cfg(test)]
#[path = "imperial_tests.rs"]
mod tests;
