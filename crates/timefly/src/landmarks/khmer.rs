//! Khmer temple-mountains (landmark plan Task 22): Angkor Wat's moat and causeways, its laterite
//! enclosure, galleries rising on terraces, and the quincunx of lotus-bud towers (`khmer_temple`).
//!
//! Model space as [`super::models`]: `+x` along the entry's yaw (north at yaw 0), `+z` across
//! it, `+y` up from the footprint's graded ground.
//!
//! A temple is lists of parts, each placed in model space:
//!
//! - **The moat:** water between an outer and an inner rectangle, edged by laterite steps.
//! - **Slabs:** raised rectangles of sandstone, laterite or earth (causeways, terraces, the
//!   level the outer gallery stands on), or water (ponds).
//! - **Walls:** the laterite enclosure along polylines.
//! - **Galleries:** rings of roofed colonnades round a rectangle, with gate pavilions at the
//!   middle of each side and pavilions at the corners.
//! - **Halls:** rectangular buildings under a corbelled ridge roof (libraries, gate bodies,
//!   the cruciform cloister).
//! - **Terraces:** stepped platforms (the central temple's high base).
//! - **Towers:** lotus-bud towers in diminishing tiers to a tip.
//! - **Stairs:** steep flights up the terraces.

use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::models::{GROUND_TOP_M, Lod, Model};
use super::parts::{face, lathe, prism};
use crate::geometry::Builder;

/// Weathered grey sandstone, its roofs and tiers darker with lichen.
const SANDSTONE: [u8; 3] = [140, 132, 114];
const ROOF: [u8; 3] = [104, 98, 88];
/// The laterite of the enclosure and the moat's steps.
const LATERITE: [u8; 3] = [142, 92, 66];
/// The eastern earthen causeway.
const EARTH: [u8; 3] = [130, 112, 84];
/// The moat's and ponds' still, green water.
const WATER: [u8; 3] = [60, 92, 90];
/// The shade of a colonnade.
const SHADE: [u8; 3] = [58, 54, 48];

/// How far (m) slabs and walls reach below the ground.
const FOOTING_M: f32 = 1.5;
/// The water's surface (m over the ground) and the moat's laterite steps' top.
const WATER_TOP_M: f32 = GROUND_TOP_M;
const KERB_TOP_M: f32 = 1.0;
/// Collider pieces along a wall are at most this long (m).
const WALL_PIECE_M: f32 = 40.0;
/// The most parts of each kind a temple may list.
const MAX_PARTS: usize = 400;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Stuff {
    Sandstone,
    Laterite,
    Earth,
    Water,
}

impl Stuff {
    fn colour(self) -> [u8; 3] {
        match self {
            Stuff::Sandstone => SANDSTONE,
            Stuff::Laterite => LATERITE,
            Stuff::Earth => EARTH,
            Stuff::Water => WATER,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Moat {
    outer_m: [f32; 4],
    inner_m: [f32; 4],
    /// The width (m) of the laterite steps along each bank.
    kerb_m: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Slab {
    rect_m: [f32; 4],
    top_m: f32,
    stuff: Stuff,
}

/// A ring of galleries round `rect_m`, `width_m` deep, from `base_m` under a roof whose eaves
/// and ridge are given; gate pavilions `[length, depth, top]` at each side's middle and corner
/// pavilions `[size, top]`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Gallery {
    rect_m: [f32; 4],
    width_m: f32,
    base_m: f32,
    eaves_m: f32,
    top_m: f32,
    #[serde(default)]
    gates_m: Option<[f32; 3]>,
    #[serde(default)]
    corners_m: Option<[f32; 2]>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Hall {
    rect_m: [f32; 4],
    #[serde(default)]
    base_m: f32,
    eaves_m: f32,
    top_m: f32,
}

/// A stepped platform: `tiers` steps from `base_m` to `top_m`, each inset `inset_m`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Terrace {
    rect_m: [f32; 4],
    base_m: f32,
    top_m: f32,
    tiers: u32,
    inset_m: f32,
}

/// A lotus-bud tower: its centre, base, tiers `[top, half-width]` climbing from the base, and
/// its tip's height.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Tower {
    at_m: [f32; 2],
    base_m: f32,
    tiers_m: Vec<[f32; 2]>,
    tip_m: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Temple {
    #[serde(default)]
    moat: Option<Moat>,
    #[serde(default)]
    slabs: Vec<Slab>,
    #[serde(default)]
    walls_m: Vec<Vec<[f32; 2]>>,
    /// The walls' top and thickness (m).
    #[serde(default)]
    wall_m: Option<[f32; 2]>,
    #[serde(default)]
    galleries: Vec<Gallery>,
    #[serde(default)]
    halls: Vec<Hall>,
    #[serde(default)]
    terraces: Vec<Terrace>,
    #[serde(default)]
    towers: Vec<Tower>,
    /// Flights `[x_top, z_top, x_foot, z_foot, width, y_foot, y_top]`.
    #[serde(default)]
    stairs_m: Vec<[f32; 7]>,
}

fn rect_ok(r: &[f32; 4]) -> bool {
    r.iter().all(|v| v.is_finite()) && r[2] > r[0] && r[3] > r[1]
}

fn inside(a: &[f32; 4], b: &[f32; 4]) -> bool {
    a[0] > b[0] && a[1] > b[1] && a[2] < b[2] && a[3] < b[3]
}

impl Temple {
    fn from_params(params: &Map<String, Value>) -> Option<Temple> {
        let t: Temple = serde_json::from_value(Value::Object(params.clone())).ok()?;
        let count = t.slabs.len()
            + t.galleries.len()
            + t.halls.len()
            + t.terraces.len()
            + t.towers.len()
            + t.stairs_m.len();
        let ok = count <= MAX_PARTS
            && t.moat.as_ref().is_none_or(|m| {
                rect_ok(&m.outer_m)
                    && rect_ok(&m.inner_m)
                    && inside(&m.inner_m, &m.outer_m)
                    && m.kerb_m > 0.0
            })
            && t.slabs.iter().all(|s| rect_ok(&s.rect_m) && s.top_m > 0.0)
            && t.walls_m.iter().all(|w| w.len() >= 2)
            && (t.walls_m.is_empty() || t.wall_m.is_some_and(|[h, d]| h > 0.0 && d > 0.0))
            && t.galleries.iter().all(|g| {
                let r = g.rect_m;
                rect_ok(&r)
                    && g.width_m > 0.0
                    && 2.0 * g.width_m < (r[2] - r[0]).min(r[3] - r[1])
                    && g.eaves_m > g.base_m
                    && g.top_m >= g.eaves_m
                    && g.gates_m
                        .is_none_or(|[l, d, top]| l > 0.0 && d > 0.0 && top > g.base_m)
                    && g.corners_m.is_none_or(|[s, top]| s > 0.0 && top > g.base_m)
            })
            && t.halls
                .iter()
                .all(|h| rect_ok(&h.rect_m) && h.eaves_m > h.base_m && h.top_m >= h.eaves_m)
            && t.terraces.iter().all(|r| {
                let half = (r.rect_m[2] - r.rect_m[0]).min(r.rect_m[3] - r.rect_m[1]) / 2.0;
                rect_ok(&r.rect_m)
                    && r.top_m > r.base_m
                    && (1..=12).contains(&r.tiers)
                    && r.inset_m >= 0.0
                    && r.inset_m * r.tiers as f32 <= half
            })
            && t.towers.iter().all(|w| {
                let mut y = w.base_m;
                !w.tiers_m.is_empty()
                    && w.tiers_m.iter().all(|&[top, half]| {
                        let up = top > y && half > 0.0;
                        y = top;
                        up
                    })
                    && w.tip_m > y
            })
            && t.stairs_m.iter().all(|s| s[4] > 0.0 && s[6] > s[5]);
        ok.then_some(t)
    }
}

fn rect_outline([x0, z0, x1, z1]: [f32; 4]) -> [Vec2; 4] {
    [
        Vec2::new(x0, z0),
        Vec2::new(x1, z0),
        Vec2::new(x1, z1),
        Vec2::new(x0, z1),
    ]
}

fn slab(m: &mut Model, colour: [u8; 3], r: [f32; 4], y0: f32, y1: f32) {
    prism(m.part(colour), &rect_outline(r), y0, y1, true);
}

fn collide_rect(m: &mut Model, [x0, z0, x1, z1]: [f32; 4], y0: f32, y1: f32) {
    m.collide(
        Vec3::new((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0),
        Vec3::new(x1 - x0, y1 - y0, z1 - z0),
    );
}

/// A ridge roof over `r` from its eaves to its ridge, the ridge along the longer side.
fn ridge(b: &mut Builder, [x0, z0, x1, z1]: [f32; 4], eaves: f32, top: f32) {
    let along_x = x1 - x0 >= z1 - z0;
    let (zm, xm) = ((z0 + z1) / 2.0, (x0 + x1) / 2.0);
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    if top - eaves < 1e-3 {
        return;
    }
    let (a, c, e, f) = if along_x {
        (
            [
                p(x0, eaves, z0),
                p(x1, eaves, z0),
                p(x1, top, zm),
                p(x0, top, zm),
            ],
            [
                p(x0, eaves, z1),
                p(x1, eaves, z1),
                p(x1, top, zm),
                p(x0, top, zm),
            ],
            [p(x0, eaves, z0), p(x0, eaves, z1), p(x0, top, zm)],
            [p(x1, eaves, z0), p(x1, eaves, z1), p(x1, top, zm)],
        )
    } else {
        (
            [
                p(x0, eaves, z0),
                p(x0, eaves, z1),
                p(xm, top, z1),
                p(xm, top, z0),
            ],
            [
                p(x1, eaves, z0),
                p(x1, eaves, z1),
                p(xm, top, z1),
                p(xm, top, z0),
            ],
            [p(x0, eaves, z0), p(x1, eaves, z0), p(xm, top, z0)],
            [p(x0, eaves, z1), p(x1, eaves, z1), p(xm, top, z1)],
        )
    };
    let mid = Vec3::new(xm, eaves, zm);
    for q in [&a[..], &c[..], &e[..], &f[..]] {
        let centre = q.iter().copied().sum::<Vec3>() / q.len() as f32;
        face(b, q, centre - mid);
    }
}

/// A hall: walls to its eaves, a ridge roof above.
fn hall(m: &mut Model, r: [f32; 4], base: f32, eaves: f32, top: f32, lod: Lod) {
    let foot = if base <= 0.0 { -FOOTING_M } else { base };
    slab(m, SANDSTONE, r, foot, eaves);
    ridge(m.part(ROOF), r, eaves, top);
    if lod == Lod::Full {
        // A shaded colonnade band round its walls.
        let band = [r[0] - 0.05, r[1] - 0.05, r[2] + 0.05, r[3] + 0.05];
        let (y0, y1) = (base + 0.15 * (eaves - base), base + 0.8 * (eaves - base));
        let s = m.part(SHADE);
        for (a, b, out) in [
            (
                Vec2::new(band[0], band[1]),
                Vec2::new(band[2], band[1]),
                Vec3::NEG_Z,
            ),
            (
                Vec2::new(band[2], band[1]),
                Vec2::new(band[2], band[3]),
                Vec3::X,
            ),
            (
                Vec2::new(band[2], band[3]),
                Vec2::new(band[0], band[3]),
                Vec3::Z,
            ),
            (
                Vec2::new(band[0], band[3]),
                Vec2::new(band[0], band[1]),
                Vec3::NEG_X,
            ),
        ] {
            let inset = (b - a).normalize() * 0.8;
            let (a, b) = (a + inset, b - inset);
            face(
                s,
                &[
                    Vec3::new(a.x, y0, a.y),
                    Vec3::new(b.x, y0, b.y),
                    Vec3::new(b.x, y1, b.y),
                    Vec3::new(a.x, y1, a.y),
                ],
                out,
            );
        }
    }
    collide_rect(m, r, base.min(0.0), top);
}

fn gallery(m: &mut Model, g: &Gallery, lod: Lod) {
    let [x0, z0, x1, z1] = g.rect_m;
    let w = g.width_m;
    let sides = [
        [x0, z0, x0 + w, z1],
        [x1 - w, z0, x1, z1],
        [x0 + w, z0, x1 - w, z0 + w],
        [x0 + w, z1 - w, x1 - w, z1],
    ];
    for r in sides {
        hall(m, r, g.base_m, g.eaves_m, g.top_m, lod);
    }
    let (xm, zm) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    if let Some([l, d, top]) = g.gates_m {
        let eaves = g.base_m + 0.7 * (top - g.base_m);
        for r in [
            [
                x0 - d / 2.0 + w / 2.0,
                zm - l / 2.0,
                x0 + d / 2.0 + w / 2.0,
                zm + l / 2.0,
            ],
            [
                x1 - d / 2.0 - w / 2.0,
                zm - l / 2.0,
                x1 + d / 2.0 - w / 2.0,
                zm + l / 2.0,
            ],
            [
                xm - l / 2.0,
                z0 - d / 2.0 + w / 2.0,
                xm + l / 2.0,
                z0 + d / 2.0 + w / 2.0,
            ],
            [
                xm - l / 2.0,
                z1 - d / 2.0 - w / 2.0,
                xm + l / 2.0,
                z1 + d / 2.0 - w / 2.0,
            ],
        ] {
            hall(m, r, g.base_m, eaves, top, lod);
        }
    }
    if let Some([s, top]) = g.corners_m {
        let eaves = g.base_m + 0.65 * (top - g.base_m);
        for (cx, cz) in [
            (x0 + w / 2.0, z0 + w / 2.0),
            (x0 + w / 2.0, z1 - w / 2.0),
            (x1 - w / 2.0, z0 + w / 2.0),
            (x1 - w / 2.0, z1 - w / 2.0),
        ] {
            let r = [cx - s / 2.0, cz - s / 2.0, cx + s / 2.0, cz + s / 2.0];
            let foot = if g.base_m <= 0.0 {
                -FOOTING_M
            } else {
                g.base_m
            };
            slab(m, SANDSTONE, r, foot, eaves);
            // A stepped pyramid roof.
            let steps = if lod == Lod::Far { 1 } else { 3 };
            for k in 0..steps {
                let t0 = k as f32 / steps as f32;
                let t1 = (k + 1) as f32 / steps as f32;
                let inset = s * 0.4 * t0;
                let y0 = eaves + (top - eaves) * t0;
                let y1 = eaves + (top - eaves) * t1;
                slab(
                    m,
                    ROOF,
                    [r[0] + inset, r[1] + inset, r[2] - inset, r[3] - inset],
                    y0,
                    y1,
                );
            }
            collide_rect(m, r, g.base_m.min(0.0), top);
        }
    }
}

fn terrace(m: &mut Model, t: &Terrace) {
    let rise = (t.top_m - t.base_m) / t.tiers as f32;
    for k in 0..t.tiers {
        let i = t.inset_m * k as f32;
        let r = [
            t.rect_m[0] + i,
            t.rect_m[1] + i,
            t.rect_m[2] - i,
            t.rect_m[3] - i,
        ];
        let y0 = if k == 0 && t.base_m <= 0.0 {
            -FOOTING_M
        } else {
            t.base_m + rise * k as f32 - 0.01
        };
        slab(m, SANDSTONE, r, y0, t.base_m + rise * (k + 1) as f32);
        // Each tier's moulded cornice.
        slab(
            m,
            ROOF,
            [r[0] - 0.4, r[1] - 0.4, r[2] + 0.4, r[3] + 0.4],
            t.base_m + rise * (k + 1) as f32 - 0.5,
            t.base_m + rise * (k + 1) as f32 + 0.05,
        );
    }
    collide_rect(m, t.rect_m, t.base_m.min(0.0), t.top_m);
}

/// A lotus-bud tower: each tier a redented octagonal band, a little narrower at its top, a
/// darker cornice between tiers; at a distance one smooth bud.
fn tower(m: &mut Model, t: &Tower, lod: Lod) {
    let c = Vec2::from(t.at_m);
    let phase = std::f32::consts::PI / 8.0;
    let mut profile = Vec::new();
    let mut y = t.base_m;
    for &[top, half] in &t.tiers_m {
        // Octagon radius for a square of this half-width with cut corners.
        let r = half * 1.08;
        if lod == Lod::Far {
            profile.push((r, y));
        } else {
            profile.push((r, y));
            profile.push((r * 0.94, top - 0.4));
            profile.push((r * 0.82, top));
        }
        y = top;
    }
    let last = t.tiers_m.last().map_or(1.0, |l| l[1]);
    profile.push((last * 0.5, y));
    profile.push((0.0, t.tip_m));
    if lod == Lod::Far {
        profile.dedup_by(|a, b| (a.1 - b.1).abs() < 1e-3);
    }
    lathe(m.part(SANDSTONE), c, &profile, 8, phase);
    if lod == Lod::Full {
        // Darker cornices at each tier's top.
        let ledges = m.part(ROOF);
        for &[top, half] in &t.tiers_m {
            let r = half * 1.08;
            lathe(
                ledges,
                c,
                &[(r * 0.97, top - 0.9), (r, top - 0.35)],
                8,
                phase,
            );
        }
    }
    let widest = t.tiers_m.iter().map(|t| t[1]).fold(0.0, f32::max);
    m.collide(
        Vec3::new(c.x, (t.base_m + t.tip_m) / 2.0, c.y),
        Vec3::new(2.0 * widest, t.tip_m - t.base_m, 2.0 * widest),
    );
}

fn stairs(m: &mut Model, s: &[f32; 7]) {
    let [xt, zt, xf, zf, w, y0, y1] = *s;
    let (top, foot) = (Vec2::new(xt, zt), Vec2::new(xf, zf));
    let d = foot - top;
    if d.length() < 1e-3 {
        return;
    }
    let n = Vec2::new(-d.y, d.x).normalize() * w / 2.0;
    let p = |q: Vec2, y: f32| Vec3::new(q.x, y, q.y);
    let b = m.part(ROOF);
    // A wedge: its sloping face, two sides and its back against the terrace.
    let pts = [
        p(top + n, y1),
        p(top - n, y1),
        p(foot - n, y0),
        p(foot + n, y0),
    ];
    let out = Vec3::new(d.x, 0.0, d.y).normalize() * (y1 - y0) + Vec3::Y * d.length();
    face(b, &pts, out);
    face(
        b,
        &[p(top + n, y1), p(top + n, y0), p(foot + n, y0)],
        Vec3::new(n.x, 0.0, n.y),
    );
    face(
        b,
        &[p(top - n, y1), p(top - n, y0), p(foot - n, y0)],
        -Vec3::new(n.x, 0.0, n.y),
    );
    face(
        b,
        &[
            p(top + n, y1),
            p(top - n, y1),
            p(top - n, y0),
            p(top + n, y0),
        ],
        -Vec3::new(d.x, 0.0, d.y),
    );
    face(
        b,
        &[
            p(top + n, y0),
            p(top - n, y0),
            p(foot - n, y0),
            p(foot + n, y0),
        ],
        Vec3::NEG_Y,
    );
}

fn walls(m: &mut Model, t: &Temple, lod: Lod) {
    let Some([top, thick]) = t.wall_m else {
        return;
    };
    for line in &t.walls_m {
        for w in line.windows(2) {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let d = b - a;
            let len = d.length();
            if len < 1e-3 {
                continue;
            }
            let n = Vec2::new(-d.y, d.x) / len * thick / 2.0;
            let (a, b) = (a - d / len * thick / 2.0, b + d / len * thick / 2.0);
            prism(
                m.part(LATERITE),
                &[a - n, b - n, b + n, a + n],
                -FOOTING_M,
                top,
                true,
            );
            if lod != Lod::Far {
                let cap = [a - n * 1.4, b - n * 1.4, b + n * 1.4, a + n * 1.4];
                prism(m.part(LATERITE), &cap, top - 0.3, top + 0.2, true);
            }
            let pieces = (len / WALL_PIECE_M).ceil().max(1.0) as usize;
            for k in 0..pieces {
                let p = a + (b - a) * ((k as f32 + 0.5) / pieces as f32);
                let piece = (b - a).abs() / pieces as f32;
                m.collide(
                    Vec3::new(p.x, top / 2.0, p.y),
                    Vec3::new(piece.x.max(thick), top, piece.y.max(thick)),
                );
            }
        }
    }
}

fn moat(m: &mut Model, w: &Moat) {
    let (o, i, k) = (w.outer_m, w.inner_m, w.kerb_m);
    // The water as four strips round the island.
    for r in [
        [o[0], o[1], i[0], o[3]],
        [i[2], o[1], o[2], o[3]],
        [i[0], o[1], i[2], i[1]],
        [i[0], i[3], i[2], o[3]],
    ] {
        slab(m, WATER, r, -FOOTING_M, WATER_TOP_M);
    }
    // Laterite steps along both banks, each a ring of four strips.
    for (r, out) in [(o, true), (i, false)] {
        let (a, b) = if out {
            ([r[0] - k, r[1] - k, r[2] + k, r[3] + k], r)
        } else {
            (r, [r[0] + k, r[1] + k, r[2] - k, r[3] - k])
        };
        for s in [
            [a[0], a[1], b[0], a[3]],
            [b[2], a[1], a[2], a[3]],
            [b[0], a[1], b[2], b[1]],
            [b[0], b[3], b[2], a[3]],
        ] {
            slab(m, LATERITE, s, -FOOTING_M, KERB_TOP_M);
        }
    }
}

/// A Khmer temple from its parts.
pub fn khmer_temple(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let t = Temple::from_params(params)?;
    let mut m = Model::default();
    if let Some(w) = &t.moat {
        moat(&mut m, w);
    }
    for s in &t.slabs {
        slab(&mut m, s.stuff.colour(), s.rect_m, -FOOTING_M, s.top_m);
        if s.stuff != Stuff::Water && s.top_m > 1.0 {
            collide_rect(&mut m, s.rect_m, 0.0, s.top_m);
        }
    }
    walls(&mut m, &t, lod);
    for r in &t.terraces {
        terrace(&mut m, r);
    }
    for g in &t.galleries {
        gallery(&mut m, g, lod);
    }
    for h in &t.halls {
        hall(&mut m, h.rect_m, h.base_m, h.eaves_m, h.top_m, lod);
    }
    for w in &t.towers {
        tower(&mut m, w, lod);
    }
    if lod != Lod::Far {
        for s in &t.stairs_m {
            stairs(&mut m, s);
        }
    }
    Some(m)
}

#[cfg(test)]
#[path = "khmer_tests.rs"]
mod tests;
