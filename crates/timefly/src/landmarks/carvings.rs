//! Carvings in rock faces (landmark plan D5, Task 17): figures cut into a cliff's niches, and
//! heads carved out of a mountain's crag.
//!
//! - `cliff_niches`: the Bamiyan Buddhas. Two standing figures in tall arched niches cut into
//!   the valley's conglomerate cliff, its face pocked with the monks' caves. Each niche is
//!   uncut, holds its figure with its face (the upper face a wooden mask, long lost), without
//!   it, or stands empty over the rubble of 2001.
//! - `summit_heads`: Mount Rushmore. Rounded granite knobs crowded into a massif, the biggest
//!   cut at its front into an escarpment whose flat middle holds heads at their stage of
//!   carving (from a roughed-out mass to the finished face, in relief and shaded in their own
//!   hollows so they read in any light), over the talus of the rock blasted off it.
//!
//! The terrain grid (293 m texels) cannot hold a cliff or a crag, so each is drawn in the
//! model, as Abu Simbel's hill is. Model space as [`super::models`]: `+x` along the face (the
//! entry's yaw), the face looking `-z` or `+z` (`face`), `+y` up from the model's base; `z = 0`
//! is the face's foot.

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::models::{Lod, Model, num, text};
use super::parts::{block, face};
use crate::geometry::Builder;

/// The Bamiyan cliff's conglomerate and the figures' bare stone.
const CONGLOMERATE: [u8; 3] = [168, 142, 112];
/// A niche's walls, a shade darker under its arch.
const NICHE: [u8; 3] = [136, 112, 88];
/// A cave mouth's shadow.
const SHADOW: [u8; 3] = [44, 36, 30];
/// The rubble left in an emptied niche.
const RUBBLE: [u8; 3] = [150, 128, 104];
/// Robes: the larger figure's carmine, the smaller's colours (its robe blue), and either once
/// the paint had worn back toward the stone.
const CARMINE: [u8; 3] = [150, 52, 42];
const LAPIS: [u8; 3] = [72, 88, 128];
const WORN: [u8; 3] = [158, 120, 96];
/// Mount Rushmore's granite: weathered (dark in its cracks, pale on its humps), fresh-cut on
/// the escarpment and the heads (pale on their humps, shaded in their hollows), and the talus
/// blasted off it; scrub and pines rooted on its ledges.
const GRANITE_DARK: [u8; 3] = [112, 108, 100];
const GRANITE: [u8; 3] = [150, 145, 136];
const GRANITE_LIGHT: [u8; 3] = [176, 170, 158];
const CUT_GRANITE: [u8; 3] = [208, 201, 188];
const HEAD_LIGHT: [u8; 3] = [232, 226, 214];
const HEAD_SHADOW: [u8; 3] = [104, 99, 92];
const TALUS: [u8; 3] = [190, 184, 172];
const SCRUB: [u8; 3] = [104, 106, 82];
const PINES: [u8; 3] = [62, 76, 54];

/// The cliff's and the crag's tops fall over this share of their length at each end.
const END_RAMP: f32 = 0.18;
/// How far (m) apart the cliff's and the crag's colliders are along the face.
const COLLIDER_STEP_M: f32 = 30.0;
/// The mountain's colliders are cells this wide (m).
const MOUNTAIN_CELL_M: f32 = 32.0;

fn floats(params: &Map<String, Value>, key: &str) -> Option<Vec<f32>> {
    params
        .get(key)?
        .as_array()?
        .iter()
        .map(|v| v.as_f64().map(|x| x as f32))
        .collect()
}

fn rows(params: &Map<String, Value>, key: &str, width: usize) -> Option<Vec<Vec<f32>>> {
    params
        .get(key)?
        .as_array()?
        .iter()
        .map(|row| {
            let row: Option<Vec<f32>> = row
                .as_array()?
                .iter()
                .map(|v| v.as_f64().map(|x| x as f32))
                .collect();
            row.filter(|r| r.len() == width && r.iter().all(|v| v.is_finite()))
        })
        .collect()
}

fn texts<'a>(params: &'a Map<String, Value>, key: &str) -> Option<Vec<&'a str>> {
    params
        .get(key)?
        .as_array()?
        .iter()
        .map(Value::as_str)
        .collect()
}

fn facing(params: &Map<String, Value>) -> Option<f32> {
    match text(params, "face")? {
        "right" => Some(1.0),
        "left" => Some(-1.0),
        _ => None,
    }
}

/// A hash in `[-1, 1)`.
fn wobble(seed: u32, k: u32) -> f32 {
    let h = (seed ^ k.wrapping_mul(0x9E37_79B9))
        .wrapping_mul(0x85EB_CA6B)
        .rotate_left(13)
        .wrapping_mul(0xC2B2_AE35);
    (h >> 8) as f32 / (1u32 << 23) as f32 - 1.0
}

/// A rock mass behind a face along `x`: its length, its depth back from the foot, its height
/// at the face's edge.
#[derive(Clone, Copy)]
struct Mass {
    size: Vec3,
    /// How far (m) under the base its face and sides reach, to meet the drawn ground below it.
    skirt: f32,
}

impl Mass {
    /// Its height at `x` and `back` metres behind the face: highest at the edge, falling away
    /// behind and at both ends.
    fn top(&self, x: f32, back: f32) -> f32 {
        let half = self.size.x / 2.0;
        let t = ((half - x.abs()) / (END_RAMP * self.size.x)).clamp(0.0, 1.0);
        let along = t * t * (3.0 - 2.0 * t);
        let u = (back / self.size.z).clamp(0.0, 1.0);
        self.size.y * along * (1.0 - u * u)
    }

    fn valid(&self) -> bool {
        self.size.is_finite()
            && self.size.min_element() > 1.0
            && self.skirt.is_finite()
            && self.skirt >= 0.0
    }

    /// The top behind the face, smooth shaded, at the LOD's spacing.
    fn draw_top(&self, m: &mut Model, colour: [u8; 3], lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
        let step = match lod {
            Lod::Full => 8.0,
            Lod::Mid => 16.0,
            Lod::Far => 40.0,
        };
        let (half, depth) = (self.size.x / 2.0, self.size.z);
        let nx = (self.size.x / step).ceil().max(2.0) as usize;
        let nz = (depth / step).ceil().max(2.0) as usize;
        let at = |i: usize, k: usize| {
            let x = -half + self.size.x * i as f32 / nx as f32;
            let back = depth * k as f32 / nz as f32;
            Vec3::new(x, self.top(x, back), -back)
        };
        let b = m.smooth_part(colour);
        for i in 0..nx {
            for k in 0..nz {
                let q = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
                for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                    face(b, &t.map(to), to(Vec3::Y) - to(Vec3::ZERO));
                }
            }
        }
        // The skirt round the back and the ends, down to under the base.
        if self.skirt > 0.0 {
            let y = -self.skirt;
            for (p, q, out) in [
                (
                    Vec3::new(-half, 0.0, -depth),
                    Vec3::new(half, 0.0, -depth),
                    Vec3::NEG_Z,
                ),
                (
                    Vec3::new(-half, 0.0, 0.0),
                    Vec3::new(-half, 0.0, -depth),
                    Vec3::NEG_X,
                ),
                (
                    Vec3::new(half, 0.0, 0.0),
                    Vec3::new(half, 0.0, -depth),
                    Vec3::X,
                ),
            ] {
                let quad = [p.with_y(y), q.with_y(y), q, p];
                face(b, &quad.map(to), to(out) - to(Vec3::ZERO));
            }
        }
    }

    /// The face itself between `x0` and `x1`: from `foot(x)` up to the top's edge, sampled at
    /// `xs` (sorted).
    fn draw_face(
        &self,
        b: &mut Builder,
        xs: &[f32],
        foot: &dyn Fn(f32) -> f32,
        to: &dyn Fn(Vec3) -> Vec3,
    ) {
        for w in xs.windows(2) {
            let (x0, x1) = (w[0], w[1]);
            let (f0, f1) = (foot(x0), foot(x1));
            let (t0, t1) = (self.top(x0, 0.0), self.top(x1, 0.0));
            if t0 <= f0 && t1 <= f1 {
                continue;
            }
            let quad = [
                Vec3::new(x0, f0, 0.0),
                Vec3::new(x1, f1, 0.0),
                Vec3::new(x1, t1.max(f1), 0.0),
                Vec3::new(x0, t0.max(f0), 0.0),
            ];
            face(b, &quad.map(to), to(Vec3::Z) - to(Vec3::ZERO));
        }
    }
}

/// A box from `lo` to `hi` in site space.
fn site_block(b: &mut Builder, lo: Vec3, hi: Vec3, to: &dyn Fn(Vec3) -> Vec3) {
    let (a, c) = (to(lo), to(hi));
    block(b, a.min(c), a.max(c));
}

fn collide(m: &mut Model, lo: Vec3, hi: Vec3, to: &dyn Fn(Vec3) -> Vec3) {
    let (a, c) = (to(lo), to(hi));
    let (lo, hi) = (a.min(c), a.max(c));
    m.collide((lo + hi) / 2.0, hi - lo);
}

// ---------------------------------------------------------------------------------------------
// Bamiyan: figures in a cliff's niches.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Figure {
    /// The niche not yet cut: the cliff stands whole there.
    Uncut,
    /// The figure with its face.
    Faced,
    /// The figure, its face above the mouth gone.
    Faceless,
    /// The niche empty, its floor heaped with rubble.
    Gone,
}

struct Niche {
    /// Where along the cliff its middle stands, its width, its height to the arch's crown,
    /// and its depth into the cliff.
    x: f32,
    width: f32,
    height: f32,
    depth: f32,
    figure: Figure,
    /// The figure's height.
    figure_h: f32,
    robe: [u8; 3],
}

impl Niche {
    /// Where the arch springs from its straight sides.
    fn spring(&self) -> f32 {
        self.height - 0.42 * self.width
    }

    /// The niche's top at `x` across it (its sides straight to the spring, then the arch).
    fn top(&self, x: f32) -> f32 {
        let u = ((x - self.x) / (self.width / 2.0)).clamp(-1.0, 1.0);
        self.spring() + (self.height - self.spring()) * (1.0 - u * u).sqrt()
    }

    fn cut(&self) -> bool {
        self.figure != Figure::Uncut
    }
}

struct Cliff {
    mass: Mass,
    niches: Vec<Niche>,
    caves: u32,
    seed: u32,
    rubble: f32,
    facing: f32,
}

impl Cliff {
    fn from_params(params: &Map<String, Value>) -> Option<Cliff> {
        let size: [f32; 3] = floats(params, "cliff_m")?.try_into().ok()?;
        let mass = Mass {
            size: Vec3::from(size),
            skirt: num(params, "skirt_m").unwrap_or(0.0),
        };
        let shapes = rows(params, "niches_m", 4)?;
        let heights = floats(params, "figures_m")?;
        let figures = texts(params, "figures")?;
        let robes = match params.get("robes") {
            None => vec!["stone"; shapes.len()],
            Some(_) => texts(params, "robes")?,
        };
        if heights.len() != shapes.len()
            || figures.len() != shapes.len()
            || robes.len() != shapes.len()
            || shapes.is_empty()
            || shapes.len() > 4
        {
            return None;
        }
        let niches: Option<Vec<Niche>> = shapes
            .iter()
            .zip(&heights)
            .zip(figures.iter().zip(&robes))
            .map(|((s, &h), (&fig, &robe))| {
                Some(Niche {
                    x: s[0],
                    width: s[1],
                    height: s[2],
                    depth: s[3],
                    figure: match fig {
                        "uncut" => Figure::Uncut,
                        "faced" => Figure::Faced,
                        "faceless" => Figure::Faceless,
                        "gone" => Figure::Gone,
                        _ => return None,
                    },
                    figure_h: h,
                    robe: match robe {
                        "carmine" => CARMINE,
                        "lapis" => LAPIS,
                        "worn" => WORN,
                        "stone" => CONGLOMERATE,
                        _ => return None,
                    },
                })
            })
            .collect();
        let cliff = Cliff {
            mass,
            niches: niches?,
            caves: params
                .get("caves")
                .map_or(Some(0), Value::as_u64)?
                .try_into()
                .ok()?,
            seed: num(params, "seed").unwrap_or(0.0) as u32,
            rubble: num(params, "rubble_m").unwrap_or(0.0),
            facing: facing(params)?,
        };
        let half = cliff.mass.size.x / 2.0 * (1.0 - END_RAMP);
        let mut spans: Vec<(f32, f32)> = Vec::new();
        for n in &cliff.niches {
            let ok = n.width > 2.0
                && n.depth > 0.5
                && n.depth < cliff.mass.size.z / 2.0
                && n.spring() > 0.0
                && n.height < cliff.mass.size.y - 2.0
                && n.x.abs() + n.width / 2.0 <= half
                && n.figure_h >= 0.0
                && n.figure_h < n.height - 0.5
                && (n.figure_h > 0.0 || n.figure != Figure::Faced && n.figure != Figure::Faceless);
            if !ok {
                return None;
            }
            spans.push((n.x - n.width / 2.0, n.x + n.width / 2.0));
        }
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let apart = spans.windows(2).all(|w| w[0].1 + 2.0 < w[1].0);
        let valid = cliff.mass.valid()
            && apart
            && cliff.caves <= 600
            && cliff.rubble.is_finite()
            && cliff.rubble >= 0.0
            && num(params, "seed").is_none_or(f32::is_finite);
        valid.then_some(cliff)
    }

    /// The niche whose span holds `x`, if it is cut.
    fn niche_at(&self, x: f32) -> Option<&Niche> {
        self.niches
            .iter()
            .find(|n| n.cut() && (x - n.x).abs() < n.width / 2.0 - 1e-3)
    }
}

/// Figures in a cliff's niches from the parameters ([module docs](self)).
pub fn cliff_niches(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let cliff = Cliff::from_params(params)?;
    let f = cliff.facing;
    let to = move |p: Vec3| Vec3::new(p.x, p.y, p.z * f);
    let mut m = Model::default();
    let mass = cliff.mass;
    mass.draw_top(&mut m, CONGLOMERATE, lod, &to);
    // The face: sampled every few metres, and closely across each niche's arch.
    let step = match lod {
        Lod::Full => 6.0,
        Lod::Mid => 12.0,
        Lod::Far => 30.0,
    };
    let half = mass.size.x / 2.0;
    let mut xs: Vec<f32> = (0..=(mass.size.x / step).ceil() as usize)
        .map(|i| (-half + step * i as f32).min(half))
        .collect();
    let arch = match lod {
        Lod::Full => 12,
        Lod::Mid => 6,
        Lod::Far => 3,
    };
    for n in cliff.niches.iter().filter(|n| n.cut()) {
        xs.retain(|&x| (x - n.x).abs() >= n.width / 2.0);
        xs.extend((0..=arch).map(|k| n.x - n.width / 2.0 + n.width * k as f32 / arch as f32));
    }
    xs.sort_by(f32::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    let foot = |x: f32| match cliff.niche_at(x) {
        Some(n) => n.top(x),
        None => -mass.skirt,
    };
    let face_b = m.part(CONGLOMERATE);
    mass.draw_face(face_b, &xs, &foot, &to);
    for n in cliff.niches.iter().filter(|n| n.cut()) {
        niche(&mut m, n, arch, &to);
        match n.figure {
            Figure::Faced | Figure::Faceless => figure(&mut m, n, lod, &to),
            Figure::Gone if cliff.rubble > 0.0 => {
                let (x0, x1) = (n.x - n.width * 0.45, n.x + n.width * 0.45);
                let r = cliff.rubble;
                let heap = [
                    Vec2::new(-n.depth, 0.0),
                    Vec2::new(r * 1.4, 0.0),
                    Vec2::new(r * 0.3, r),
                    Vec2::new(-n.depth, r),
                ];
                site_slab(m.part(RUBBLE), x0, x1, &heap, &to);
                collide(
                    &mut m,
                    Vec3::new(x0, 0.0, -n.depth),
                    Vec3::new(x1, r, r * 0.6),
                    &to,
                );
            }
            _ => {}
        }
    }
    if cliff.caves > 0 && lod != Lod::Far {
        caves(&mut m, &cliff, &to);
    }
    // Colliders: the cliff's mass in steps, set back behind any niche it crosses, and the
    // rock over each niche's arch.
    let n_steps = (mass.size.x / COLLIDER_STEP_M).ceil() as usize;
    for i in 0..n_steps {
        let x0 = -half + mass.size.x * i as f32 / n_steps as f32;
        let x1 = -half + mass.size.x * (i + 1) as f32 / n_steps as f32;
        let h = mass.top((x0 + x1) / 2.0, mass.size.z * 0.25);
        if h <= 1.0 {
            continue;
        }
        let back = cliff
            .niches
            .iter()
            .filter(|n| n.cut() && n.x - n.width / 2.0 < x1 && n.x + n.width / 2.0 > x0)
            .map(|n| n.depth)
            .fold(0.0, f32::max);
        collide(
            &mut m,
            Vec3::new(x0, 0.0, -mass.size.z * 0.5),
            Vec3::new(x1, h, -back),
            &to,
        );
    }
    for n in cliff.niches.iter().filter(|n| n.cut()) {
        let top = mass.top(n.x, 0.0);
        collide(
            &mut m,
            Vec3::new(n.x - n.width / 2.0, n.spring(), -n.depth),
            Vec3::new(n.x + n.width / 2.0, top, 0.0),
            &to,
        );
    }
    Some(m)
}

/// A convex polygon in site `(z, y)` extruded along `x` from `x0` to `x1`, closed, its points
/// taken through `to` (which may mirror `z`) and each face turned outward.
fn site_slab(b: &mut Builder, x0: f32, x1: f32, poly: &[Vec2], to: &dyn Fn(Vec3) -> Vec3) {
    let at = |x: f32, q: Vec2| Vec3::new(x, q.y, q.x);
    let mid2 = poly.iter().copied().sum::<Vec2>() / poly.len() as f32;
    let centre = to(at((x0 + x1) / 2.0, mid2));
    let ends: [Vec<Vec3>; 2] = [x0, x1].map(|x| poly.iter().map(|q| to(at(x, *q))).collect());
    for end in &ends {
        let mid = end.iter().copied().sum::<Vec3>() / end.len() as f32;
        face(b, end, mid - centre);
    }
    for i in 0..poly.len() {
        let k = (i + 1) % poly.len();
        let quad = [ends[0][i], ends[0][k], ends[1][k], ends[1][i]];
        let mid = quad.iter().copied().sum::<Vec3>() / 4.0;
        face(b, &quad, mid - centre);
    }
}

/// A niche's walls: its back, its sides, and its arch's soffit.
fn niche(m: &mut Model, n: &Niche, arch: usize, to: &dyn Fn(Vec3) -> Vec3) {
    let b = m.part(NICHE);
    let (x0, x1, d) = (n.x - n.width / 2.0, n.x + n.width / 2.0, n.depth);
    let xs: Vec<f32> = (0..=arch)
        .map(|k| x0 + n.width * k as f32 / arch as f32)
        .collect();
    // The back wall, a strip per arch step.
    for w in xs.windows(2) {
        let quad = [
            Vec3::new(w[0], 0.0, -d),
            Vec3::new(w[1], 0.0, -d),
            Vec3::new(w[1], n.top(w[1]), -d),
            Vec3::new(w[0], n.top(w[0]), -d),
        ];
        face(b, &quad.map(to), to(Vec3::Z) - to(Vec3::ZERO));
        // The soffit, facing down.
        let soffit = [
            Vec3::new(w[0], n.top(w[0]), 0.0),
            Vec3::new(w[1], n.top(w[1]), 0.0),
            Vec3::new(w[1], n.top(w[1]), -d),
            Vec3::new(w[0], n.top(w[0]), -d),
        ];
        face(b, &soffit.map(to), to(Vec3::NEG_Y) - to(Vec3::ZERO));
    }
    for (x, out) in [(x0, Vec3::X), (x1, Vec3::NEG_X)] {
        let side = [
            Vec3::new(x, 0.0, 0.0),
            Vec3::new(x, 0.0, -d),
            Vec3::new(x, n.spring(), -d),
            Vec3::new(x, n.spring(), 0.0),
        ];
        face(b, &side.map(to), to(out) - to(Vec3::ZERO));
    }
}

/// A standing figure against its niche's back wall: its robed legs, its body and shoulders,
/// its head with its topknot, the face (or the flat cut where it was).
fn figure(m: &mut Model, n: &Niche, lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
    let s = n.figure_h;
    let back = -n.depth;
    let x = n.x;
    let bx = |w: f32, y0: f32, y1: f32, d: f32| {
        (
            Vec3::new(x - w * s / 2.0, y0 * s, back),
            Vec3::new(x + w * s / 2.0, y1 * s, back + d * s),
        )
    };
    let robe = m.part(n.robe);
    for (w, y0, y1, d) in [
        // The robe's hem, flaring.
        (0.36, 0.0, 0.08, 0.17),
        // The legs under the robe.
        (0.32, 0.08, 0.52, 0.18),
        // The body.
        (0.34, 0.52, 0.72, 0.19),
        // The shoulders.
        (0.42, 0.72, 0.8, 0.16),
    ] {
        let (lo, hi) = bx(w, y0, y1, d);
        site_block(robe, lo, hi, to);
    }
    if lod == Lod::Full {
        // The robe's folds: shallow ridges across the body.
        for k in 0..6 {
            let y = 0.18 + 0.08 * k as f32;
            let (lo, hi) = bx(0.3, y, y + 0.015, 0.195);
            site_block(robe, lo, hi, to);
        }
    }
    let stone = m.part(CONGLOMERATE);
    for (w, y0, y1, d) in [
        // The neck, the head, the topknot.
        (0.1, 0.8, 0.83, 0.12),
        (0.14, 0.83, 0.88, 0.16),
        (0.08, 0.96, 1.0, 0.1),
    ] {
        let (lo, hi) = bx(w, y0, y1, d);
        site_block(stone, lo, hi, to);
    }
    // The upper head: whole with its face, or cut back flat where the mask was.
    let depth = if n.figure == Figure::Faced { 0.16 } else { 0.1 };
    let (lo, hi) = bx(0.14, 0.88, 0.96, depth);
    site_block(stone, lo, hi, to);
    if n.figure == Figure::Faced {
        let (lo, hi) = bx(0.03, 0.88, 0.92, 0.18);
        site_block(stone, lo, hi, to);
    }
    let (lo, hi) = bx(0.36, 0.0, 1.0, 0.19);
    collide(m, lo, hi, to);
}

/// The caves' mouths across the face, clear of the niches.
fn caves(m: &mut Model, cliff: &Cliff, to: &dyn Fn(Vec3) -> Vec3) {
    let mass = cliff.mass;
    let half = mass.size.x / 2.0;
    let b = m.part(SHADOW);
    let mut placed = 0;
    let mut k = 0;
    while placed < cliff.caves && k < cliff.caves * 8 {
        k += 1;
        let x = half * 0.9 * wobble(cliff.seed, 2 * k);
        let top = mass.top(x, 0.0);
        let y = top * (0.1 + 0.6 * (0.5 + 0.5 * wobble(cliff.seed, 2 * k + 1)));
        let w = 2.0 + 1.5 * (0.5 + 0.5 * wobble(cliff.seed, 7 * k));
        let h = 2.0 + 1.2 * (0.5 + 0.5 * wobble(cliff.seed, 7 * k + 3));
        let clear = cliff
            .niches
            .iter()
            .filter(|n| n.cut())
            .all(|n| (x - n.x).abs() > n.width / 2.0 + w + 2.0);
        if !clear || y + h > top - 3.0 {
            continue;
        }
        let quad = [
            Vec3::new(x - w / 2.0, y, 0.05),
            Vec3::new(x + w / 2.0, y, 0.05),
            Vec3::new(x + w / 2.0, y + h, 0.05),
            Vec3::new(x - w / 2.0, y + h, 0.05),
        ];
        face(b, &quad.map(to), to(Vec3::Z) - to(Vec3::ZERO));
        placed += 1;
    }
}

// ---------------------------------------------------------------------------------------------
// Mount Rushmore: heads carved from a granite massif.

/// One head: where along the face its middle stands, its chin's height, its face's height
/// (chin to crown), its turn (degrees, positive toward `+x`), how far the face is cut back
/// round it (m), how far its carving has gone (0 untouched, under 0.5 roughed out, 1
/// finished), and whether it is bearded.
struct Head {
    x: f32,
    chin: f32,
    size: f32,
    turn: f32,
    recess: f32,
    carved: f32,
    beard: bool,
}

impl Head {
    /// The skull's half-width.
    fn half(&self) -> f32 {
        0.36 * self.size
    }
}

/// A rounded granite knob: its middle, its half-reach along `x` and `z`, its top's height
/// over the base, and how gently its foot runs out (1 a steep-sided dome, 3 a broad hill).
#[derive(Clone, Copy, Debug)]
struct Knob {
    x: f32,
    z: f32,
    ax: f32,
    az: f32,
    top: f32,
    spread: f32,
}

/// The mountain: rounded granite knobs crowded together, the biggest cut at its front into an
/// escarpment leaning back over a steep rock slope and a fan of talus. The escarpment runs flat
/// across the carving and swings out at either side until it leaves the rock, so the knobs
/// beyond keep their own shapes.
struct Massif {
    /// The grid's half-length along the face, and its reach behind and in front of the face.
    half: f32,
    back: f32,
    front: f32,
    /// How far under the base the knobs' feet lie.
    skirt: f32,
    knobs: Vec<Knob>,
    /// The broad forested hill the knobs break out of (never cut by the carving).
    hill: Knob,
    /// The carved face's half-width (where the escarpment runs flat), and its lean back from the
    /// vertical (radians).
    face_half: f32,
    tilt: f32,
    /// Each head's middle, half-width and how far the face is cut back round it.
    recesses: Vec<(f32, f32, f32)>,
    /// The talus's height against the face's foot, and its half-width there.
    talus: f32,
    talus_half: f32,
    seed: u32,
}

/// How sharply the escarpment swings out beyond the carving (m: the radius of the bend).
const BEND_M: f32 = 25.0;
/// The bumps on the knobs (m), and how wide the clefts where knobs meet are rounded (m).
const BUMPS_M: f32 = 6.0;
const BLEND_M: f32 = 14.0;
/// How far the hill rolls up and down (m).
const HILL_ROLL_M: f32 = 14.0;
/// The rock slope under the face's foot falls this much per metre out.
const SHELF_SLOPE: f32 = 1.2;
const SHELF_ROUGH_M: f32 = 9.0;
/// The talus falls this much per metre out (about 37°), and its roughness (m).
const TALUS_SLOPE: f32 = 0.75;
const TALUS_ROUGH_M: f32 = 2.0;
/// How much faster the talus falls to its sides, and behind the face's foot, than out.
const TALUS_SIDE: f32 = 2.0;
const TALUS_BEHIND: f32 = 8.0;
/// A hollow or a hump deeper than this (m), against the ground round it, darkens or lightens
/// The forest's upper edge (m over the base), wandering 25 m either way.
const TREELINE_M: f32 = 45.0;

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Massif {
    /// Bumps in `[-1, 1]`.
    fn bumps(&self, x: f32, z: f32) -> f32 {
        let p = |k: u32| std::f32::consts::PI * wobble(self.seed, k);
        ((x / 37.0 + p(4)).sin() * (z / 31.0 + p(5)).cos() * 0.45
            + (x / 17.0 + z / 23.0 + p(6)).sin() * 0.3
            + (x / 7.0 + p(7)).sin() * (z / 9.0 + p(8)).sin() * 0.25)
            .clamp(-1.0, 1.0)
    }

    /// One knob's height at `(x, z)`, unbumped.
    fn knob(&self, k: &Knob, x: f32, z: f32) -> f32 {
        let r2 = ((x - k.x) / k.ax).powi(2) + ((z - k.z) / k.az).powi(2);
        if r2 >= 1.0 {
            // Under the floor, so the smooth union doesn't lift the ground between knobs.
            -self.skirt - BLEND_M
        } else {
            -self.skirt + (k.top + self.skirt) * (1.0 - r2 * r2).powf(k.spread)
        }
    }

    /// The hill's height at `(x, z)`, rolling.
    fn hill(&self, x: f32, z: f32) -> f32 {
        let h = self.knob(&self.hill, x, z).max(-self.skirt);
        let lift = ((h + self.skirt) / 40.0).clamp(0.0, 1.0);
        h + HILL_ROLL_M * lift * self.bumps(x / 3.0 - 200.0, z / 3.0)
    }

    /// The knobs' height at `(x, z)`: the highest of them, bumped.
    fn knobs(&self, x: f32, z: f32) -> f32 {
        let h = self
            .knobs
            .iter()
            .map(|k| self.knob(k, x, z))
            .fold(f32::NEG_INFINITY, |a, b| {
                // A smooth union, so neighbouring knobs meet in rounded clefts.
                let k = (BLEND_M - (a - b).abs()).max(0.0) / BLEND_M;
                a.max(b) + k * k * BLEND_M / 4.0
            })
            .max(-self.skirt);
        let lift = ((h + self.skirt) / 40.0).clamp(0.0, 1.0);
        h + BUMPS_M * lift * self.bumps(x, z)
    }

    /// Where the face's foot stands along `x`: swung out beyond the carving, cut back round
    /// each head.
    fn foot_z(&self, x: f32) -> f32 {
        let out = (x.abs() - self.face_half).max(0.0);
        let recess = self
            .recesses
            .iter()
            .map(|&(hx, half, depth)| {
                depth * (1.0 - smoothstep(0.6 * half, 1.6 * half, (x - hx).abs()))
            })
            .fold(0.0, f32::max);
        out * out / (2.0 * BEND_M) - recess
    }

    /// Where the face stands at height `y` along `x`.
    fn face_z(&self, x: f32, y: f32) -> f32 {
        self.foot_z(x) - y * self.tilt.tan()
    }

    /// The most rock the carving leaves at `(x, z)`: the escarpment behind the face's foot,
    /// the steep slope in front of it.
    fn cap(&self, x: f32, z: f32) -> f32 {
        let d = z - self.foot_z(x);
        if d <= 0.0 {
            -d / self.tilt.tan()
        } else {
            // Broken rock, not a plane.
            -d * SHELF_SLOPE + SHELF_ROUGH_M * (d / 20.0).min(1.0) * self.bumps(x + 900.0, z)
        }
    }

    /// The talus heaped against the face's foot.
    fn talus(&self, x: f32, z: f32) -> f32 {
        if self.talus <= 0.0 {
            return f32::NEG_INFINITY;
        }
        // A fan: falling gently out from the face, steeply to the sides, and ending at once
        // behind the face's foot.
        let half = 0.6 * self.talus_half;
        let side = TALUS_SIDE * (x.abs() - half).max(0.0);
        let d = z - self.foot_z(x.clamp(-half, half));
        let out = d.max(0.0) + TALUS_BEHIND * (-d).max(0.0);
        let rough = TALUS_ROUGH_M * self.bumps(3.0 * x + 500.0, 3.0 * z);
        self.talus - TALUS_SLOPE * (side * side + out * out).sqrt() + rough
    }

    /// The mountain's height at `(x, z)` (`z` out of the face).
    fn height(&self, x: f32, z: f32) -> f32 {
        self.knobs(x, z)
            .min(self.cap(x, z))
            .max(self.hill(x, z))
            .max(self.talus(x, z))
            .max(-self.skirt)
    }

    /// How high the escarpment reaches along `x` (0 where the knobs never reach the face).
    fn face_top(&self, x: f32) -> f32 {
        let above = |y: f32| self.knobs(x, self.face_z(x, y)) - y;
        if above(0.0) <= 0.0 {
            return 0.0;
        }
        let top = self.knobs.iter().map(|k| k.top).fold(0.0, f32::max) + BUMPS_M;
        if above(top) > 0.0 {
            return top;
        }
        let (mut lo, mut hi) = (0.0, top);
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if above(mid) > 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }

    fn valid(&self) -> bool {
        [self.half, self.back, self.front, self.face_half]
            .iter()
            .all(|v| v.is_finite() && *v > 1.0)
            && self.skirt.is_finite()
            && self.skirt >= 0.0
            && self.face_half < self.half * 0.6
            && (0.0..0.6).contains(&self.tilt)
            && (1..=24).contains(&self.knobs.len())
            && self.knobs.iter().chain([&self.hill]).all(|k| {
                [k.x, k.z, k.ax, k.az, k.top].iter().all(|v| v.is_finite())
                    && (1.0..=4.0).contains(&k.spread)
                    && k.ax > 1.0
                    && k.az > 1.0
                    && k.top > -self.skirt
                    && k.x.abs() + k.ax <= self.half + 0.5
                    && k.z - k.az >= -self.back - 0.5
                    && k.z + k.az <= self.front + 0.5
            })
    }
}

struct Crag {
    massif: Massif,
    heads: Vec<Head>,
    facing: f32,
}

impl Crag {
    fn from_params(params: &Map<String, Value>) -> Option<Crag> {
        let [half, back, front]: [f32; 3] = floats(params, "massif_m")?.try_into().ok()?;
        let [face_half, tilt]: [f32; 2] = floats(params, "face_m")?.try_into().ok()?;
        let knobs: Vec<Knob> = rows(params, "knobs_m", 6)?
            .iter()
            .map(|k| Knob {
                x: k[0],
                z: k[1],
                ax: k[2],
                az: k[3],
                top: k[4],
                spread: k[5],
            })
            .collect();
        let [hx, hz, hax, haz, htop, hspread]: [f32; 6] =
            floats(params, "hill_m")?.try_into().ok()?;
        let hill = Knob {
            x: hx,
            z: hz,
            ax: hax,
            az: haz,
            top: htop,
            spread: hspread,
        };
        let shapes = rows(params, "heads_m", 5)?;
        let carved = floats(params, "carved")?;
        let beards: Vec<usize> = match params.get("beard") {
            None => Vec::new(),
            Some(v) => v
                .as_array()?
                .iter()
                .map(|i| i.as_u64().map(|i| i as usize))
                .collect::<Option<_>>()?,
        };
        if carved.len() != shapes.len() || shapes.is_empty() || shapes.len() > 6 {
            return None;
        }
        let heads: Vec<Head> = shapes
            .iter()
            .zip(&carved)
            .enumerate()
            .map(|(i, (s, &c))| Head {
                x: s[0],
                chin: s[1],
                size: s[2],
                turn: s[3],
                recess: s[4],
                carved: c,
                beard: beards.contains(&i),
            })
            .collect();
        let talus_half = heads
            .iter()
            .map(|h| h.x.abs() + h.half())
            .fold(0.0, f32::max);
        let massif = Massif {
            half,
            back,
            front,
            skirt: num(params, "skirt_m").unwrap_or(0.0),
            knobs,
            hill,
            face_half,
            tilt: tilt.to_radians(),
            recesses: heads.iter().map(|h| (h.x, h.half(), h.recess)).collect(),
            talus: num(params, "talus_m").unwrap_or(0.0),
            talus_half,
            seed: num(params, "seed").unwrap_or(0.0) as u32,
        };
        let m = &massif;
        let valid = m.valid()
            && beards.iter().all(|&i| i < heads.len())
            && m.talus.is_finite()
            && m.talus >= 0.0
            && heads.iter().all(|h| {
                let crown = h.chin + h.size;
                (0.0..=1.0).contains(&h.carved)
                    && h.size > 2.0
                    && h.size < 60.0
                    && h.chin > m.talus + h.size
                    && h.x.abs() + h.half() <= m.face_half
                    && h.turn.abs() <= 60.0
                    && (0.0..20.0).contains(&h.recess)
                    // The escarpment stands over each head's crown across its width.
                    && [-1.0, 0.0, 1.0]
                        .iter()
                        .all(|s| m.face_top(h.x + s * h.half()) >= crown + 1.0)
            });
        valid.then_some(Crag {
            massif,
            heads,
            facing: facing(params)?,
        })
    }
}

/// The samples along one side of the mountain's grid: close over `fine` (the face), at
/// `step` elsewhere, both ends included.
fn spaced(lo: f32, hi: f32, step: f32, fine: (f32, f32, f32)) -> Vec<f32> {
    let (f0, f1, fstep) = fine;
    let mut out = vec![lo];
    let mut x = lo;
    while x < hi {
        let s = if x >= f0 - 1e-3 && x < f1 {
            fstep
        } else {
            step
        };
        let mut next = (x + s).min(hi);
        // Land on the fine band's edges.
        if x < f0 && next > f0 {
            next = f0;
        } else if x < f1 && next > f1 {
            next = f1;
        }
        out.push(next);
        x = next;
    }
    out
}

/// Heads carved from a mountain from the parameters ([module docs](self)).
pub fn summit_heads(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let crag = Crag::from_params(params)?;
    let f = crag.facing;
    let to = move |p: Vec3| Vec3::new(p.x, p.y, p.z * f);
    let mut m = Model::default();
    let ms = &crag.massif;
    mountain(&mut m, ms, lod, &to);
    for h in crag.heads.iter().filter(|h| h.carved > 0.0) {
        head(&mut m, ms, h, lod, &to);
    }
    mountain_colliders(&mut m, ms, &to);
    Some(m)
}

/// The `z` of each of a column's rows, front to back. Across the carving they run down the
/// slope in front to the face's foot, up the escarpment to its top edge (so the rows follow
/// the face's edges and never cut across them), then back over the knobs; beyond it they are
/// evenly spaced, and between the two they blend.
fn column(ms: &Massif, x: f32, counts: (usize, usize, usize)) -> Vec<f32> {
    let (n_front, n_face, n_back) = counts;
    let lo = -ms.back;
    let n = n_front + n_face + n_back;
    let even = (0..=n).map(|i| ms.front + (lo - ms.front) * i as f32 / n as f32);
    let w = 1.0 - smoothstep(ms.face_half + 20.0, ms.face_half + 110.0, x.abs());
    if w <= 0.0 {
        return even.collect();
    }
    let foot = ms.foot_z(x).clamp(lo + 1.0, ms.front - 1.0);
    let top = ms.face_top(x);
    let edge = ms.face_z(x, top).clamp(lo + 1.0, foot);
    let mut zs: Vec<f32> = (0..n_front)
        .map(|i| ms.front + (foot - ms.front) * i as f32 / n_front as f32)
        .collect();
    zs.extend((0..=n_face).map(|i| {
        let y = top * i as f32 / n_face as f32;
        ms.face_z(x, y).clamp(edge, foot)
    }));
    zs.extend((1..=n_back).map(|i| edge + (lo - edge) * i as f32 / n_back as f32));
    zs.iter().zip(even).map(|(a, b)| b + (a - b) * w).collect()
}

/// The mountain as a grid of heights, each triangle coloured by what covers it: fresh-cut
/// granite on the escarpment, the talus under it, weathered granite (dark in the cracks,
/// pale on the humps), and scrub and pines on the gentler ledges.
fn mountain(m: &mut Model, ms: &Massif, lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
    let (step, counts) = match lod {
        Lod::Full => (10.0, (40, 24, 90)),
        Lod::Mid => (20.0, (20, 12, 45)),
        Lod::Far => (45.0, (8, 6, 18)),
    };
    let band = ms.face_half + 30.0;
    let xs = spaced(-ms.half, ms.half, step, (-band, band, step / 2.0));
    let grid: Vec<Vec<Vec3>> = xs
        .iter()
        .map(|&x| {
            column(ms, x, counts)
                .into_iter()
                .map(|z| Vec3::new(x, ms.height(x, z), z))
                .collect()
        })
        .collect();
    let palette = [
        CUT_GRANITE,
        TALUS,
        GRANITE_DARK,
        GRANITE,
        GRANITE_LIGHT,
        SCRUB,
        PINES,
    ];
    let mut parts: Vec<Vec<[Vec3; 3]>> = vec![Vec::new(); palette.len()];
    let floor = -ms.skirt + 0.01;
    for pair in grid.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        for k in 0..a.len() - 1 {
            let q = [a[k], b[k], b[k + 1], a[k + 1]];
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                let n = (t[1] - t[0]).cross(t[2] - t[0]);
                if n.length_squared() < 1e-6 || t.iter().all(|p| p.y <= floor) {
                    continue;
                }
                let n = n.normalize();
                let n = if n.y < 0.0 { -n } else { n };
                let mid = (t[0] + t[1] + t[2]) / 3.0;
                parts[cover(ms, mid, n)].push(t);
            }
        }
    }
    for (colour, tris) in palette.into_iter().zip(parts) {
        if tris.is_empty() {
            continue;
        }
        let b = m.smooth_part(colour);
        for t in tris {
            let mid = (t[0] + t[1] + t[2]) / 3.0;
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            let up = if n.y < 0.0 { -n } else { n };
            face(b, &t.map(to), to(mid + up) - to(mid));
        }
    }
}

/// Which of the mountain's covers (an index into its palette) a triangle with middle `mid`
/// and upward normal `n` takes. Every choice reads slow fields over the ground, never the
/// triangle itself, so neighbouring triangles agree and covers come in patches.
fn cover(ms: &Massif, mid: Vec3, n: Vec3) -> usize {
    let (x, z) = (mid.x, mid.z);
    let rock = ms.knobs(x, z).min(ms.cap(x, z));
    let talus = ms.talus(x, z);
    let patch = ms.bumps(0.4 * x + 300.0, 0.4 * z);
    let clearing = ms.bumps(0.25 * z - 700.0, 0.25 * x);
    let forest = if clearing > -0.55 { 6 } else { 5 };
    if talus >= rock.max(ms.hill(x, z)) - 0.1 && talus > -ms.skirt + 0.5 {
        // Pines root on the talus's old lower reaches.
        return if mid.y < ms.talus - 40.0 + 15.0 * patch {
            forest
        } else {
            1
        };
    }
    if ms.hill(x, z) >= rock - 0.1 {
        // The hill is forest, bare only where it is steep.
        return if n.y > 0.5 { forest } else { 2 };
    }
    let carved = z <= ms.foot_z(x) + 0.5 && ms.cap(x, z) < ms.knobs(x, z) - 0.3;
    if carved && n.y < 0.75 && mid.y > -1.0 {
        return 0;
    }
    // Forest climbs the knobs' lower slopes wherever they aren't too steep, and scrub holds
    // the gentler tops.
    if n.y > 0.55 && mid.y < TREELINE_M + 25.0 * patch {
        return forest;
    }
    if n.y > 0.85 && patch > 0.3 {
        return 5;
    }
    // Weathered granite in broad streaks of tone, darker low down where the forest's shade
    // and the wet stain it.
    let tone = ms.bumps(0.15 * x - 40.0, 0.6 * mid.y) + 0.012 * (mid.y - TREELINE_M);
    if tone < -0.35 {
        2
    } else if tone > 0.4 {
        4
    } else {
        3
    }
}

/// Boxes under the mountain's surface: a grid of cells, each topped between its lowest and
/// its mean height, and columns behind the carved face.
fn mountain_colliders(m: &mut Model, ms: &Massif, to: &dyn Fn(Vec3) -> Vec3) {
    // Cells wide enough that the whole mountain takes a few hundred.
    let cell = MOUNTAIN_CELL_M.max((2.0 * ms.half * (ms.back + ms.front) / 320.0).sqrt());
    let nx = ((2.0 * ms.half) / cell).ceil() as usize;
    let nz = ((ms.back + ms.front) / cell).ceil() as usize;
    for i in 0..nx {
        for k in 0..nz {
            let (x0, z0) = (-ms.half + cell * i as f32, -ms.back + cell * k as f32);
            let (x1, z1) = ((x0 + cell).min(ms.half), (z0 + cell).min(ms.front));
            let hs: Vec<f32> = (0..3)
                .flat_map(|a| {
                    (0..3).map(move |c| {
                        (
                            x0 + (x1 - x0) * a as f32 / 2.0,
                            z0 + (z1 - z0) * c as f32 / 2.0,
                        )
                    })
                })
                .map(|(x, z)| ms.height(x, z))
                .collect();
            let lo = hs.iter().copied().fold(f32::INFINITY, f32::min);
            let mean = hs.iter().sum::<f32>() / hs.len() as f32;
            let top = lo + 0.5 * (mean - lo);
            if top > -ms.skirt + 1.0 {
                collide(
                    m,
                    Vec3::new(x0, -ms.skirt - 1.0, z0),
                    Vec3::new(x1, top, z1),
                    to,
                );
            }
        }
    }
    let n = (2.0 * ms.face_half / COLLIDER_STEP_M).ceil() as usize;
    for i in 0..n {
        let x0 = -ms.face_half + 2.0 * ms.face_half * i as f32 / n as f32;
        let x1 = -ms.face_half + 2.0 * ms.face_half * (i + 1) as f32 / n as f32;
        let xm = (x0 + x1) / 2.0;
        let crest = ms.face_top(xm);
        if crest > 1.0 {
            let front = ms.face_z(xm, crest / 2.0);
            collide(
                m,
                Vec3::new(x0, 0.0, front - MOUNTAIN_CELL_M),
                Vec3::new(x1, crest, front),
                to,
            );
        }
    }
}

/// How far a head stands out of the face at `(u, v)` (`u` across as a share of the skull's
/// half-width, `v` up from the chin as a share of its height), in shares of its height:
/// the skull and the jaw as rounded masses with the neck under them, and the face's
/// features carved `t` of the way (0 a rough mass, 1 finished).
fn relief(u: f32, v: f32, t: f32, beard: bool) -> f32 {
    let dome = |cu: f32, cv: f32, ru: f32, rv: f32, depth: f32| {
        let r2 = ((u - cu) / ru).powi(2) + ((v - cv) / rv).powi(2);
        depth * (1.0 - r2).max(0.0).sqrt()
    };
    let swell = |cu: f32, cv: f32, ru: f32, rv: f32, depth: f32| {
        let r2 = ((u - cu) / ru).powi(2) + ((v - cv) / rv).powi(2);
        depth * (1.0 - r2).max(0.0).powi(2)
    };
    let bump = |cu: f32, cv: f32, su: f32, sv: f32| {
        (-((u - cu) / su).powi(2) - ((v - cv) / sv).powi(2)).exp()
    };
    let skull = dome(0.0, 0.58, 1.0, 0.5, 0.36);
    let jaw = dome(0.0, 0.26, 0.66, 0.3, 0.4);
    // The neck running down into the face, and the rock round the head, so it rises out of
    // the mountain rather than sitting on it.
    let neck = dome(0.0, 0.0, 0.6, 0.42, 0.24);
    let rock = swell(0.0, 0.4, 1.12, 0.9, 0.1);
    let mass = skull.max(jaw).max(neck).max(rock);
    if t <= 0.0 {
        return mass;
    }
    // The nose: a wedge from the brow to its tip, standing out more toward the tip.
    let down = ((0.66 - v) / 0.28).clamp(0.0, 1.0);
    let nose =
        0.13 * down * (1.0 - u.abs() / (0.07 + 0.12 * down)).max(0.0) * smoothstep(0.35, 0.41, v);
    let mut features = nose + 0.07 * bump(0.0, 0.67, 0.6, 0.045)
        - 0.1 * (bump(-0.33, 0.6, 0.15, 0.06) + bump(0.33, 0.6, 0.15, 0.06))
        - 0.045 * bump(0.0, 0.27, 0.33, 0.025)
        + 0.05 * bump(0.0, 0.1, 0.3, 0.07)
        + 0.035 * (bump(-0.45, 0.47, 0.2, 0.08) + bump(0.45, 0.47, 0.2, 0.08));
    if beard {
        features += 0.06 * bump(0.0, 0.14, 0.6, 0.14);
    }
    let shaped = mass + t * features * (mass > 0.02) as u8 as f32;
    shaped.max(0.0)
}

/// One head as a relief standing out of the face (`u` across, `v` up from the chin), turned
/// and coloured by its own hollows and humps: pale on the brow, the nose and the cheeks,
/// shaded in the eyes' sockets, under the brow, the nose and the chin.
fn head(m: &mut Model, ms: &Massif, h: &Head, lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
    let cell = match lod {
        Lod::Full => 0.5,
        Lod::Mid => 1.0,
        Lod::Far => 2.5,
    } * h.size
        / 18.0;
    let t = ((h.carved - 0.5) / 0.5).clamp(0.0, 1.0) * (h.carved >= 0.5) as u8 as f32;
    let out = if h.carved < 0.5 { h.carved / 0.5 } else { 1.0 };
    let w = h.half();
    let nu = ((2.3 * w) / cell).ceil() as usize;
    let nv = ((2.0 * h.size) / cell).ceil() as usize;
    let (sin, cos) = h.turn.to_radians().sin_cos();
    let mut depth = vec![vec![0.0f32; nv + 1]; nu + 1];
    let mut pts = vec![vec![Vec3::ZERO; nv + 1]; nu + 1];
    for (i, (drow, prow)) in depth.iter_mut().zip(pts.iter_mut()).enumerate() {
        let u = -1.15 + 2.3 * i as f32 / nu as f32;
        for (k, (d, p)) in drow.iter_mut().zip(prow.iter_mut()).enumerate() {
            let v = -0.95 + 2.0 * k as f32 / nv as f32;
            let rough = if t < 1.0 {
                0.012 * (1.0 - t) * wobble(ms.seed, (i * 977 + k) as u32 + 7)
            } else {
                0.0
            };
            *d = (out * relief(u, v, t, h.beard) + rough).max(0.0) * h.size;
            let x = h.x + u * w;
            let y = h.chin + v * h.size;
            *p = Vec3::new(x + *d * sin, y, ms.face_z(x, y) + *d * cos);
        }
    }
    // Each point's depth against its neighbours' (blurred over a couple of metres).
    let r = ((2.0 * h.size / 18.0) / cell).round().max(1.0) as isize;
    let blurred = |i: usize, k: usize| {
        let (mut sum, mut n) = (0.0, 0.0);
        for di in -r..=r {
            for dk in -r..=r {
                let (a, b) = (i as isize + di, k as isize + dk);
                if a >= 0 && b >= 0 && (a as usize) <= nu && (b as usize) <= nv {
                    sum += depth[a as usize][b as usize];
                    n += 1.0;
                }
            }
        }
        sum / n
    };
    let shade = 0.012 * h.size;
    let palette = if t > 0.0 {
        [HEAD_SHADOW, CUT_GRANITE, HEAD_LIGHT]
    } else {
        [GRANITE_DARK, GRANITE_LIGHT, GRANITE_LIGHT]
    };
    let mut parts: Vec<Vec<[Vec3; 3]>> = vec![Vec::new(); 3];
    for i in 0..nu {
        for k in 0..nv {
            let ids = [(i, k), (i + 1, k), (i + 1, k + 1), (i, k + 1)];
            if ids.iter().all(|&(a, b)| depth[a][b] < 0.02 * h.size) {
                continue;
            }
            let q = ids.map(|(a, b)| pts[a][b]);
            let crease = depth[i][k] - blurred(i, k);
            // The relief's outline, where it leaves the face, keeps the face's own tone.
            let rim = ids.iter().any(|&(a, b)| depth[a][b] < 0.03 * h.size);
            for tri in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                if n.length_squared() < 1e-8 {
                    continue;
                }
                let n = n.normalize();
                let n = if n.z < 0.0 { -n } else { n };
                let tone = if rim {
                    1
                } else if n.y < -0.35 || crease < -shade {
                    0
                } else if crease > shade || n.y > 0.55 {
                    2
                } else {
                    1
                };
                parts[tone].push(tri);
            }
        }
    }
    for (colour, tris) in palette.into_iter().zip(parts) {
        if tris.is_empty() {
            continue;
        }
        let b = m.smooth_part(colour);
        for tri in tris {
            let mid = (tri[0] + tri[1] + tri[2]) / 3.0;
            let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
            let out = if n.z < 0.0 { -n } else { n };
            face(b, &tri.map(to), to(mid + out) - to(mid));
        }
    }
    let lo = Vec3::new(h.x - w, h.chin - 0.3 * h.size, 0.0);
    let hi = Vec3::new(h.x + w, h.chin + h.size, 0.0);
    let back = ms.face_z(h.x, h.chin);
    collide(
        m,
        Vec3::new(lo.x, lo.y, back - 4.0),
        Vec3::new(hi.x, hi.y, back + 0.4 * h.size),
        to,
    );
}

#[cfg(test)]
#[path = "carvings_tests.rs"]
mod tests;
