//! Mughal parts (landmark plan Task 22): the domed tombs, sandstone halls, gateways,
//! minarets, enclosure walls and four-part gardens of the Taj Mahal, reused by Agra Fort and
//! the Red Fort (`mughal`).
//!
//! Model space as [`super::models`]: `+x` along the entry's yaw, `+z` across it (east for an
//! entry facing north), `+y` up from the footprint's graded ground.
//!
//! A complex is lists of parts, each placed in model space:
//!
//! - **Platforms:** raised rectangles of sandstone or marble (the riverfront terrace, the
//!   tomb's plinth).
//! - **Blocks:** a building's mass, square or with chamfered corners, with a framed arch
//!   (*pishtaq*) on the faces it names, smaller arches beside it, domes on drums with their
//!   finials, corner turrets and kiosks (*chhatris*).
//! - **Minarets:** tapering shafts in three stages with balconies, a kiosk on top.
//! - **Walls and towers:** enclosure walls along polylines, octagonal towers with kiosks.
//! - **The garden:** paved walks, water channels and the central tank, lawn beds and
//!   cypress rows.

use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::models::{Lod, Model};
use super::parts::{face, prism};
use crate::geometry::Builder;

/// Makrana marble, the domes a shade paler.
const MARBLE: [u8; 3] = [232, 228, 218];
const DOME_MARBLE: [u8; 3] = [240, 237, 230];
/// Red sandstone from Fatehpur Sikri.
const SANDSTONE: [u8; 3] = [164, 84, 62];
/// The shadowed depth of an arch.
const RECESS: [u8; 3] = [66, 60, 56];
const RECESS_RED: [u8; 3] = [86, 46, 38];
/// The gilt finials.
const GILT: [u8; 3] = [200, 162, 74];
/// The walks' pale sandstone paving, the channels' water, the lawns and the cypresses.
const PAVING: [u8; 3] = [196, 176, 150];
const WATER: [u8; 3] = [72, 108, 124];
const LAWN: [u8; 3] = [92, 124, 64];
const CYPRESS: [u8; 3] = [42, 66, 40];

/// How far (m) platforms and walls reach below the ground.
const FOOTING_M: f32 = 1.5;
/// The tops (m) of the walks, the lawns and the water.
const WALK_TOP_M: f32 = 0.5;
const LAWN_TOP_M: f32 = 0.6;
const WATER_TOP_M: f32 = 0.35;
/// How far (m) a pishtaq's frame stands out from its wall, and its arch's recess from the frame.
const FRAME_OUT_M: f32 = 1.2;
const RECESS_OUT_M: f32 = 0.08;
/// Collider pieces along a wall are at most this long (m).
const WALL_PIECE_M: f32 = 20.0;
/// The most parts of each kind a complex may list.
const MAX_PARTS: usize = 400;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Stone {
    Marble,
    Sandstone,
}

impl Stone {
    fn colour(self) -> [u8; 3] {
        match self {
            Stone::Marble => MARBLE,
            Stone::Sandstone => SANDSTONE,
        }
    }

    fn recess(self) -> [u8; 3] {
        match self {
            Stone::Marble => RECESS,
            Stone::Sandstone => RECESS_RED,
        }
    }
}

/// A raised rectangle `[x0, z0, x1, z1]` with its top (m) and stone.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Platform {
    rect_m: [f32; 4],
    top_m: f32,
    stone: Stone,
}

/// A dome on its drum: its centre relative to the block's, the drum's radius and top, the
/// bulb's widest radius and its top, and the finial's top (m above the ground).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Dome {
    at_m: [f32; 2],
    drum_m: [f32; 2],
    bulb_m: [f32; 2],
    finial_m: f32,
}

/// A kiosk: its centre relative to the block's, radius, base and top (m).
type Chhatri = [f32; 5];

/// A building's mass.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Block {
    at_m: [f32; 2],
    size_m: [f32; 2],
    #[serde(default)]
    base_m: f32,
    top_m: f32,
    stone: Stone,
    /// The corners cut back this far (m) along each side.
    #[serde(default)]
    chamfer_m: f32,
    /// The faces with a pishtaq: "+x", "-x", "+z" or "-z".
    #[serde(default)]
    arches: Vec<String>,
    /// The pishtaq's width and top (m).
    #[serde(default)]
    pishtaq_m: Option<[f32; 2]>,
    #[serde(default)]
    domes: Vec<Dome>,
    /// Corner turrets' radius and top (m), each crowned by a kiosk.
    #[serde(default)]
    turrets_m: Option<[f32; 2]>,
    #[serde(default)]
    chhatris_m: Vec<Chhatri>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Complex {
    #[serde(default)]
    platforms: Vec<Platform>,
    #[serde(default)]
    blocks: Vec<Block>,
    /// `[x, z, base, top, radius]`.
    #[serde(default)]
    minarets_m: Vec<[f32; 5]>,
    #[serde(default)]
    walls_m: Vec<Vec<[f32; 2]>>,
    /// The walls' top and thickness (m).
    #[serde(default)]
    wall_m: Option<[f32; 2]>,
    /// `[x, z, radius, top]`.
    #[serde(default)]
    towers_m: Vec<[f32; 4]>,
    /// Rectangles `[x0, z0, x1, z1]`.
    #[serde(default)]
    walks_m: Vec<[f32; 4]>,
    #[serde(default)]
    water_m: Vec<[f32; 4]>,
    #[serde(default)]
    lawns_m: Vec<[f32; 4]>,
    /// Rows `[x0, z0, x1, z1, spacing, height]`.
    #[serde(default)]
    cypresses_m: Vec<[f32; 6]>,
}

fn rect_ok(r: &[f32; 4]) -> bool {
    r.iter().all(|v| v.is_finite()) && r[2] > r[0] && r[3] > r[1]
}

impl Complex {
    fn from_params(params: &Map<String, Value>) -> Option<Complex> {
        let c: Complex = serde_json::from_value(Value::Object(params.clone())).ok()?;
        let face_ok = |f: &String| matches!(f.as_str(), "+x" | "-x" | "+z" | "-z");
        let block_ok = |b: &Block| {
            let half = b.size_m[0].min(b.size_m[1]) / 2.0;
            b.size_m.iter().all(|s| *s > 0.0)
                && b.top_m > b.base_m
                && (0.0..half).contains(&b.chamfer_m)
                && b.arches.iter().all(face_ok)
                && (b.arches.is_empty() || b.pishtaq_m.is_some())
                && b.pishtaq_m.is_none_or(|[w, top]| {
                    w > 0.0 && w < b.size_m[0].max(b.size_m[1]) && top > b.base_m
                })
                && b.domes.iter().all(|d| {
                    d.drum_m[0] > 0.0
                        && d.bulb_m[0] >= d.drum_m[0]
                        && d.drum_m[1] >= b.top_m
                        && d.bulb_m[1] > d.drum_m[1]
                        && d.finial_m >= d.bulb_m[1]
                })
                && b.turrets_m.is_none_or(|[r, top]| r > 0.0 && top > b.top_m)
                && b.chhatris_m.iter().all(|c| c[2] > 0.0 && c[4] > c[3])
        };
        let ok = c.platforms.len() + c.blocks.len() + c.minarets_m.len() <= MAX_PARTS
            && c.platforms
                .iter()
                .all(|p| rect_ok(&p.rect_m) && p.top_m > 0.0)
            && c.blocks.iter().all(block_ok)
            && c.minarets_m.iter().all(|m| m[3] > m[2] && m[4] > 0.0)
            && c.walls_m.iter().all(|w| w.len() >= 2)
            && (c.walls_m.is_empty() || c.wall_m.is_some_and(|[t, d]| t > 0.0 && d > 0.0))
            && c.towers_m.iter().all(|t| t[2] > 0.0 && t[3] > 0.0)
            && [&c.walks_m, &c.water_m, &c.lawns_m]
                .iter()
                .all(|rs| rs.iter().all(rect_ok))
            && c.cypresses_m.iter().all(|r| r[4] > 1.0 && r[5] > 0.0)
            && !(c.platforms.is_empty() && c.blocks.is_empty());
        ok.then_some(c)
    }
}

/// Sides of a round part at each tier.
fn sides(lod: Lod, full: usize) -> usize {
    match lod {
        Lod::Full => full,
        Lod::Mid => (full / 2).max(8),
        Lod::Far => (full / 4).max(6),
    }
}

/// A solid of revolution about the vertical through `c` from a profile of `(radius, height)`
/// pairs climbing from its foot: each band faces out along the profile's own normal; a foot or
/// head of non-zero radius is capped flat.
fn lathe(b: &mut Builder, c: Vec2, profile: &[(f32, f32)], n: usize, phase: f32) {
    let at = |k: usize, r: f32, y: f32| {
        let t = phase + std::f32::consts::TAU * k as f32 / n as f32;
        Vec3::new(c.x + r * t.cos(), y, c.y + r * t.sin())
    };
    let radial = |k: f32| {
        let t = phase + std::f32::consts::TAU * k / n as f32;
        Vec3::new(t.cos(), 0.0, t.sin())
    };
    for w in profile.windows(2) {
        let ((r0, y0), (r1, y1)) = (w[0], w[1]);
        for k in 0..n {
            let j = (k + 1) % n;
            let out = radial(k as f32 + 0.5) * (y1 - y0) + Vec3::Y * (r0 - r1);
            if out.length_squared() < 1e-12 {
                continue;
            }
            let (a0, a1, b0, b1) = (at(k, r0, y0), at(j, r0, y0), at(k, r1, y1), at(j, r1, y1));
            if r0 <= 0.0 {
                face(b, &[a0, b1, b0], out);
            } else if r1 <= 0.0 {
                face(b, &[a0, a1, b0], out);
            } else {
                face(b, &[a0, a1, b1, b0], out);
            }
        }
    }
    for (&(r, y), down) in [(profile.first(), true), (profile.last(), false)]
        .into_iter()
        .filter_map(|(p, d)| p.map(|p| (p, d)))
    {
        if r > 0.0 {
            let ring: Vec<Vec3> = (0..n).map(|k| at(k, r, y)).collect();
            face(b, &ring, if down { Vec3::NEG_Y } else { Vec3::Y });
        }
    }
}

/// An octagonal shaft of radius `r` from `y0` to `y1`.
fn octagon(b: &mut Builder, c: Vec2, r: f32, y0: f32, y1: f32) {
    lathe(b, c, &[(r, y0), (r, y1)], 8, std::f32::consts::PI / 8.0);
}

/// An onion dome from its drum's top `y0` (radius `neck`) to its tip `y1`, widest (`r`) a
/// quarter of the way up.
fn onion(r: f32, neck: f32, y0: f32, y1: f32) -> Vec<(f32, f32)> {
    let h = y1 - y0;
    [
        (neck / r, 0.0),
        (0.96, 0.11),
        (1.0, 0.24),
        (0.96, 0.37),
        (0.84, 0.5),
        (0.66, 0.62),
        (0.45, 0.73),
        (0.25, 0.84),
        (0.1, 0.94),
        (0.0, 1.0),
    ]
    .iter()
    .map(|&(f, t)| (f * r, y0 + t * h))
    .collect()
}

/// A gilt finial from `y0` to `y1`: a stem with two knops.
fn finial(m: &mut Model, c: Vec2, y0: f32, y1: f32, lod: Lod) {
    let h = y1 - y0;
    if h <= 0.0 {
        return;
    }
    let w = (h * 0.09).max(0.12);
    let profile = [
        (w * 1.6, y0),
        (w * 2.2, y0 + 0.12 * h),
        (w, y0 + 0.25 * h),
        (w * 2.0, y0 + 0.42 * h),
        (w * 0.8, y0 + 0.58 * h),
        (w * 1.6, y0 + 0.72 * h),
        (w * 0.5, y0 + 0.86 * h),
        (0.0, y1),
    ];
    lathe(m.part(GILT), c, &profile, sides(lod, 8), 0.0);
}

/// A kiosk at `c`: a plinth, eight pillars (a solid core at a distance), a wide eave and a
/// small dome with its finial.
fn chhatri(m: &mut Model, c: Vec2, r: f32, base: f32, top: f32, stone: Stone, lod: Lod) {
    let h = top - base;
    if lod == Lod::Far {
        // A post and a cap.
        lathe(
            m.part(stone.colour()),
            c,
            &[(r, base), (r, base + 0.55 * h)],
            6,
            0.0,
        );
        lathe(
            m.part(DOME_MARBLE),
            c,
            &[(r * 1.1, base + 0.55 * h), (0.0, top)],
            6,
            0.0,
        );
        return;
    }
    let (plinth, eave, dome0) = (base + 0.08 * h, base + 0.5 * h, base + 0.58 * h);
    let dome_top = base + 0.9 * h;
    octagon(m.part(stone.colour()), c, r, base, plinth);
    let pillars = m.part(stone.colour());
    if lod == Lod::Full {
        for k in 0..8 {
            let t = std::f32::consts::TAU * (k as f32 + 0.5) / 8.0;
            let p = c + Vec2::new(t.cos(), t.sin()) * r * 0.8;
            octagon(pillars, p, r * 0.1, plinth, eave);
        }
        octagon(m.part(stone.recess()), c, r * 0.55, plinth, eave);
    } else {
        octagon(pillars, c, r * 0.85, plinth, eave);
    }
    lathe(
        m.part(stone.colour()),
        c,
        &[
            (r * 1.18, eave),
            (r * 1.18, eave + 0.03 * h),
            (r * 0.9, dome0),
        ],
        8,
        std::f32::consts::PI / 8.0,
    );
    let dome = onion(r * 0.85, r * 0.75, dome0, dome_top);
    lathe(m.smooth_part(DOME_MARBLE), c, &dome, sides(lod, 16), 0.0);
    finial(m, c, dome_top, top, lod);
}

/// The unit outward normal and the in-face direction (to the right, seen from outside) of a
/// block's face.
fn face_axes(f: &str) -> (Vec3, Vec3) {
    match f {
        "+x" => (Vec3::X, Vec3::NEG_Z),
        "-x" => (Vec3::NEG_X, Vec3::Z),
        "+z" => (Vec3::Z, Vec3::X),
        _ => (Vec3::NEG_Z, Vec3::NEG_X),
    }
}

/// A convex outline in a face's plane, `(along, up)` about `origin`, raised `depth` toward
/// `out`.
fn relief(b: &mut Builder, origin: Vec3, u: Vec3, out: Vec3, outline: &[Vec2], depth: f32) {
    let at = |q: Vec2, d: f32| origin + u * q.x + Vec3::Y * q.y + out * d;
    let front: Vec<Vec3> = outline.iter().map(|q| at(*q, depth)).collect();
    let back: Vec<Vec3> = outline.iter().map(|q| at(*q, 0.0)).collect();
    face(b, &front, out);
    face(b, &back, -out);
    let mid = outline.iter().copied().sum::<Vec2>() / outline.len() as f32;
    for i in 0..outline.len() {
        let (p, q) = (outline[i], outline[(i + 1) % outline.len()]);
        let side = (p + q) / 2.0 - mid;
        face(
            b,
            &[at(p, 0.0), at(q, 0.0), at(q, depth), at(p, depth)],
            u * side.x + Vec3::Y * side.y,
        );
    }
}

/// A pointed (four-centred) arch's outline, `w` wide from its sill at `y0` to its apex `y1`.
fn arch(w: f32, y0: f32, y1: f32) -> Vec<Vec2> {
    let spring = y1 - 0.42 * w.min(y1 - y0);
    let half = w / 2.0;
    let mut p = vec![
        Vec2::new(-half, y0),
        Vec2::new(half, y0),
        Vec2::new(half, spring),
    ];
    for k in 1..4 {
        let t = k as f32 / 4.0;
        // Bowed out from the straight chord toward the apex.
        let x = half * (1.0 - t);
        let y = spring + (y1 - spring) * (t + 0.35 * t * (1.0 - t));
        p.push(Vec2::new(x, y));
    }
    p.push(Vec2::new(0.0, y1));
    for k in (1..4).rev() {
        let q = p[2 + k];
        p.push(Vec2::new(-q.x, q.y));
    }
    p.push(Vec2::new(-half, spring));
    p
}

fn block(m: &mut Model, b: &Block, lod: Lod) {
    let c = Vec2::from(b.at_m);
    let half = Vec2::from(b.size_m) / 2.0;
    let ch = b.chamfer_m;
    let outline: Vec<Vec2> = [
        (half.x, -half.y + ch),
        (half.x, half.y - ch),
        (half.x - ch, half.y),
        (-half.x + ch, half.y),
        (-half.x, half.y - ch),
        (-half.x, -half.y + ch),
        (-half.x + ch, -half.y),
        (half.x - ch, -half.y),
    ]
    .iter()
    .map(|&(x, z)| c + Vec2::new(x, z))
    .collect::<Vec<_>>();
    let mut outline = outline;
    outline.dedup_by(|a, b| a.distance(*b) < 1e-3);
    if outline
        .first()
        .zip(outline.last())
        .is_some_and(|(a, z)| a.distance(*z) < 1e-3)
    {
        outline.pop();
    }
    let base = b.base_m - if b.base_m <= 0.0 { FOOTING_M } else { 0.0 };
    prism(m.part(b.stone.colour()), &outline, base, b.top_m, true);
    // A parapet's coping, a little proud.
    let coping: Vec<Vec2> = outline
        .iter()
        .map(|p| c + (*p - c) * (1.0 + 0.4 / half.min_element()))
        .collect();
    prism(
        m.part(b.stone.colour()),
        &coping,
        b.top_m - 0.6,
        b.top_m + 0.4,
        true,
    );
    m.collide(
        Vec3::new(c.x, (b.base_m + b.top_m) / 2.0, c.y),
        Vec3::new(b.size_m[0], b.top_m - b.base_m, b.size_m[1]),
    );

    if let Some([w, top]) = b.pishtaq_m {
        for f in &b.arches {
            let (out, u) = face_axes(f);
            let reach = if out.x != 0.0 { half.x } else { half.y };
            let span = if out.x != 0.0 { half.y } else { half.x };
            let origin = Vec3::new(c.x, 0.0, c.y) + out * reach;
            let frame = [
                Vec2::new(-w / 2.0, b.base_m),
                Vec2::new(w / 2.0, b.base_m),
                Vec2::new(w / 2.0, top),
                Vec2::new(-w / 2.0, top),
            ];
            relief(
                m.part(b.stone.colour()),
                origin,
                u,
                out,
                &frame,
                FRAME_OUT_M,
            );
            let inner = arch(0.66 * w, b.base_m, b.base_m + 0.8 * (top - b.base_m));
            let front = origin + out * FRAME_OUT_M;
            relief(
                m.part(b.stone.recess()),
                front,
                u,
                out,
                &inner,
                RECESS_OUT_M,
            );
            if lod == Lod::Far {
                continue;
            }
            // Two storeys of arches each side of the frame, to the chamfer.
            let side_w = span - ch - w / 2.0;
            if side_w > 2.0 {
                let aw = 0.62 * side_w;
                let storey = (b.top_m - b.base_m) / 2.0;
                for s in [-1.0f32, 1.0] {
                    let mid = s * (w / 2.0 + side_w / 2.0);
                    for k in 0..2 {
                        let y0 = b.base_m + storey * k as f32 + 0.12 * storey;
                        let y1 = y0 + 0.72 * storey;
                        let a: Vec<Vec2> = arch(aw, y0, y1)
                            .iter()
                            .map(|q| Vec2::new(q.x + mid, q.y))
                            .collect();
                        relief(m.part(b.stone.recess()), origin, u, out, &a, RECESS_OUT_M);
                    }
                }
            }
        }
        // The chamfered faces' arches.
        if ch > 2.0 && lod != Lod::Far {
            for (sx, sz) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                let corner = Vec2::new(sx * half.x, sz * half.y);
                let (p, q) = (
                    c + corner - Vec2::new(sx * ch, 0.0),
                    c + corner - Vec2::new(0.0, sz * ch),
                );
                let mid = (p + q) / 2.0;
                let out = Vec3::new(sx, 0.0, sz).normalize();
                let along = (q - p).normalize();
                let u = Vec3::new(along.x, 0.0, along.y);
                let wide = p.distance(q);
                let storey = (b.top_m - b.base_m) / 2.0;
                for k in 0..2 {
                    let y0 = b.base_m + storey * k as f32 + 0.12 * storey;
                    let a = arch(0.6 * wide, y0, y0 + 0.72 * storey);
                    relief(
                        m.part(b.stone.recess()),
                        Vec3::new(mid.x, 0.0, mid.y),
                        u,
                        out,
                        &a,
                        RECESS_OUT_M,
                    );
                }
            }
        }
    }

    for d in &b.domes {
        let at = c + Vec2::from(d.at_m);
        let (rd, drum_top) = (d.drum_m[0], d.drum_m[1]);
        let (rb, bulb_top) = (d.bulb_m[0], d.bulb_m[1]);
        let n = sides(lod, 40);
        lathe(
            m.part(MARBLE),
            at,
            &[(rd, b.top_m - 0.5), (rd, drum_top)],
            n,
            0.0,
        );
        lathe(
            m.smooth_part(DOME_MARBLE),
            at,
            &onion(rb, rd, drum_top, bulb_top),
            n,
            0.0,
        );
        finial(
            m,
            at,
            bulb_top - 0.02 * (bulb_top - drum_top),
            d.finial_m,
            lod,
        );
        m.collide(
            Vec3::new(at.x, (b.top_m + bulb_top) / 2.0, at.y),
            Vec3::new(2.0 * rb, bulb_top - b.top_m, 2.0 * rb),
        );
    }

    if let Some([r, top]) = b.turrets_m {
        let kiosk = (top - b.top_m).max(3.0 * r);
        for (sx, sz) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let p = c + Vec2::new(sx * (half.x - ch * 0.5), sz * (half.y - ch * 0.5));
            let shaft_top = top - kiosk;
            if shaft_top > b.base_m {
                let foot = if b.base_m <= 0.0 {
                    -FOOTING_M
                } else {
                    b.base_m
                };
                octagon(m.part(b.stone.colour()), p, r, foot, shaft_top);
            }
            chhatri(m, p, r * 1.05, shaft_top.max(b.top_m), top, b.stone, lod);
        }
    }
    for k in &b.chhatris_m {
        // Small kiosks in rows are lost at a distance.
        if lod == Lod::Far && k[2] < 2.0 {
            continue;
        }
        chhatri(
            m,
            c + Vec2::new(k[0], k[1]),
            k[2],
            k[3],
            k[4],
            Stone::Marble,
            lod,
        );
    }
}

/// A minaret: a tapering shaft in three stages divided by balconies, a kiosk on top.
fn minaret(m: &mut Model, [x, z, base, top, r]: [f32; 5], lod: Lod) {
    let c = Vec2::new(x, z);
    let h = top - base;
    let shaft_top = base + 0.8 * h;
    let n = sides(lod, 16);
    let taper = |y: f32| r * (1.0 - 0.22 * (y - base) / (shaft_top - base));
    let stages = [base, base + 0.3 * h, base + 0.56 * h, shaft_top];
    // A square foot.
    prism(
        m.part(MARBLE),
        &[
            c + Vec2::new(-1.3 * r, -1.3 * r),
            c + Vec2::new(1.3 * r, -1.3 * r),
            c + Vec2::new(1.3 * r, 1.3 * r),
            c + Vec2::new(-1.3 * r, 1.3 * r),
        ],
        base - 0.2,
        base + 1.0,
        true,
    );
    for w in stages.windows(2) {
        lathe(
            m.part(MARBLE),
            c,
            &[(taper(w[0]), w[0]), (taper(w[1]), w[1])],
            n,
            0.0,
        );
        if lod == Lod::Far {
            continue;
        }
        // A balcony on brackets.
        let rb = taper(w[1]) + 0.9;
        lathe(
            m.part(MARBLE),
            c,
            &[
                (taper(w[1]), w[1] - 1.2),
                (rb, w[1] - 0.2),
                (rb, w[1] + 0.3),
            ],
            n,
            0.0,
        );
    }
    chhatri(
        m,
        c,
        taper(shaft_top) * 1.15,
        shaft_top + 0.3,
        top,
        Stone::Marble,
        lod,
    );
    m.collide(
        Vec3::new(x, (base + top) / 2.0, z),
        Vec3::new(2.6 * r, top - base, 2.6 * r),
    );
}

fn slab(m: &mut Model, colour: [u8; 3], [x0, z0, x1, z1]: [f32; 4], y0: f32, y1: f32) {
    prism(
        m.part(colour),
        &[
            Vec2::new(x0, z0),
            Vec2::new(x1, z0),
            Vec2::new(x1, z1),
            Vec2::new(x0, z1),
        ],
        y0,
        y1,
        true,
    );
}

fn walls(m: &mut Model, c: &Complex, lod: Lod) {
    let Some([top, thick]) = c.wall_m else {
        return;
    };
    for line in &c.walls_m {
        for w in line.windows(2) {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let d = b - a;
            let len = d.length();
            if len < 1e-3 {
                continue;
            }
            let n = Vec2::new(-d.y, d.x) / len * thick / 2.0;
            // Overlap at the joints by half a thickness.
            let (a, b) = (a - d / len * thick / 2.0, b + d / len * thick / 2.0);
            let quad = [a - n, b - n, b + n, a + n];
            prism(m.part(SANDSTONE), &quad, -FOOTING_M, top, true);
            if lod != Lod::Far {
                let cap: Vec<Vec2> =
                    [a - n * 1.25, b - n * 1.25, b + n * 1.25, a + n * 1.25].to_vec();
                prism(m.part(SANDSTONE), &cap, top - 0.4, top + 0.3, true);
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
    for &[x, z, r, t] in &c.towers_m {
        let p = Vec2::new(x, z);
        let kiosk = (2.6 * r).min(t * 0.4);
        octagon(m.part(SANDSTONE), p, r, -FOOTING_M, t - kiosk);
        chhatri(m, p, r * 0.9, t - kiosk, t, Stone::Sandstone, lod);
        m.collide(Vec3::new(x, t / 2.0, z), Vec3::new(2.0 * r, t, 2.0 * r));
    }
}

fn garden(m: &mut Model, c: &Complex, lod: Lod) {
    for r in &c.walks_m {
        slab(m, PAVING, *r, -FOOTING_M, WALK_TOP_M);
    }
    for r in &c.lawns_m {
        slab(m, LAWN, *r, -FOOTING_M, LAWN_TOP_M);
    }
    for r in &c.water_m {
        slab(m, WATER, *r, -FOOTING_M, WATER_TOP_M);
    }
    if lod == Lod::Far {
        return;
    }
    let n = if lod == Lod::Full { 8 } else { 5 };
    for &[x0, z0, x1, z1, step, h] in &c.cypresses_m {
        let (a, b) = (Vec2::new(x0, z0), Vec2::new(x1, z1));
        let count = (a.distance(b) / step).floor() as usize + 1;
        for k in 0..count {
            let p = a + (b - a) * (k as f32 / (count - 1).max(1) as f32);
            let r = 0.16 * h;
            lathe(
                m.part(CYPRESS),
                p,
                &[
                    (0.25 * r, LAWN_TOP_M - 0.3),
                    (r, 0.12 * h),
                    (0.85 * r, 0.55 * h),
                    (0.0, h),
                ],
                n,
                0.0,
            );
        }
    }
}

/// A Mughal complex from its parts.
pub fn mughal(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let c = Complex::from_params(params)?;
    let mut m = Model::default();
    for p in &c.platforms {
        let [x0, z0, x1, z1] = p.rect_m;
        slab(&mut m, p.stone.colour(), p.rect_m, -FOOTING_M, p.top_m);
        m.collide(
            Vec3::new(
                (x0 + x1) / 2.0,
                (p.top_m - FOOTING_M) / 2.0,
                (z0 + z1) / 2.0,
            ),
            Vec3::new(x1 - x0, p.top_m + FOOTING_M, z1 - z0),
        );
    }
    garden(&mut m, &c, lod);
    for b in &c.blocks {
        block(&mut m, b, lod);
    }
    for k in &c.minarets_m {
        minaret(&mut m, *k, lod);
    }
    walls(&mut m, &c, lod);
    Some(m)
}

#[cfg(test)]
#[path = "mughal_tests.rs"]
mod tests;
