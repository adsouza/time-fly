//! Carvings in rock faces (landmark plan D5, Task 17): figures cut into a cliff's niches, and
//! heads carved out of a mountain's crag.
//!
//! - `cliff_niches`: the Bamiyan Buddhas. Two standing figures in tall arched niches cut into
//!   the valley's conglomerate cliff, its face pocked with the monks' caves. Each niche is
//!   uncut, holds its figure with its face (the upper face a wooden mask, long lost), without
//!   it, or stands empty over the rubble of 2001.
//! - `summit_heads`: Mount Rushmore. A granite massif, its front cut into an escarpment
//!   whose flat middle holds heads at their stage of carving (from a roughed-out mass to the
//!   finished face), over the talus of the rock blasted off it; forest and scrub climb its
//!   lower slopes.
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
/// Mount Rushmore's weathered granite (pale, a little warm), its fresh-cut faces, the talus,
/// and the mountain's lower slopes: scrub, then pine forest.
const GRANITE: [u8; 3] = [176, 168, 156];
const CUT_GRANITE: [u8; 3] = [216, 208, 196];
const TALUS: [u8; 3] = [184, 176, 164];
const SCRUB: [u8; 3] = [132, 130, 108];
const PINES: [u8; 3] = [84, 96, 72];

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
// Mount Rushmore: heads carved from a crag.

struct Head {
    /// Where along the face its middle stands, its chin's height, its face's height (chin to
    /// crown), its turn (degrees, positive toward `+x`) and how far it is set back from the
    /// face's foot (m): the leaning face's own set-back at its mid-height, plus the stage's.
    x: f32,
    chin: f32,
    size: f32,
    turn: f32,
    back: f32,
    /// How far its carving has gone: 0 untouched, under 0.5 roughed out, 1 finished.
    carved: f32,
    beard: bool,
}

/// The mountain the heads are carved from: a massif rising from a rounded, uneven outline to
/// a knobbly summit, its front cut into an escarpment that runs flat across the carving and
/// bends back at either side, with a slope of rubble and forest falling away in front.
#[derive(Clone, Copy, Debug)]
struct Massif {
    /// The outline's half-length along the face, and how far it reaches behind the face.
    half: f32,
    back: f32,
    /// How far the slope in front of the escarpment runs out.
    front: f32,
    /// The summit's height over the base, and how far under the base the outline's foot lies.
    top: f32,
    skirt: f32,
    /// The carved face's half-width (where the escarpment runs flat), and the escarpment's lean
    /// back from the vertical (radians).
    face_half: f32,
    tilt: f32,
    seed: u32,
}

/// The summit's share of the outline that stays level, and how far behind the face the
/// summit's middle stands as a share of `back`.
const PLATEAU: f32 = 0.15;
const SUMMIT_BACK: f32 = 0.1;
/// The dome reaches this far in front of its middle (m), before the escarpment cuts it.
const DOME_FRONT_M: f32 = 140.0;
/// How sharply the escarpment bends back beyond the carving (m: the radius of the bend).
const BEND_M: f32 = 120.0;
/// How much the outline's radius wanders (share), and the bumps on the slopes (m).
const OUTLINE_WANDER: f32 = 0.12;
const BUMPS_M: f32 = 14.0;
/// The spur in front of the face reaches this far (m) to either side beyond the carving.
const APRON_FADE_M: f32 = 110.0;
/// The profile's power: over 1, the lower slopes run out longer and gentler.
const PROFILE_POWER: f32 = 1.7;

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Massif {
    /// How far the escarpment's foot lies behind the face's line at `x`.
    fn bend(&self, x: f32) -> f32 {
        let out = (x.abs() - self.face_half).max(0.0);
        out * out / (2.0 * BEND_M)
    }

    /// A smooth wobble in `[-1, 1]` round the outline, at angle `a`.
    fn wander(&self, a: f32) -> f32 {
        let p = |k: u32| std::f32::consts::PI * wobble(self.seed, k);
        ((2.0 * a + p(1)).sin() * 0.5 + (3.0 * a + p(2)).sin() * 0.3 + (5.0 * a + p(3)).sin() * 0.2)
            .clamp(-1.0, 1.0)
    }

    /// Bumps on the slopes, in `[-1, 1]`.
    fn bumps(&self, x: f32, z: f32) -> f32 {
        let p = |k: u32| std::f32::consts::PI * wobble(self.seed, k);
        ((x / 47.0 + p(4)).sin() * (z / 39.0 + p(5)).cos() * 0.45
            + (x / 23.0 + z / 31.0 + p(6)).sin() * 0.3
            + (x / 11.0 + p(7)).sin() * (z / 13.0 + p(8)).sin() * 0.25)
            .clamp(-1.0, 1.0)
    }

    /// The dome's height at `(x, z)`, before the escarpment cuts its front.
    fn dome(&self, x: f32, z: f32) -> f32 {
        let zc = -SUMMIT_BACK * self.back;
        let rz = if z < zc { self.back + zc } else { DOME_FRONT_M };
        let (u, v) = (x / self.half, (z - zc) / rz);
        let r = (u * u + v * v).sqrt() / (1.0 + OUTLINE_WANDER * self.wander(v.atan2(u)));
        if r >= 1.0 {
            return -self.skirt;
        }
        let p = (1.0 - smoothstep(PLATEAU, 1.0, r)).powf(PROFILE_POWER);
        let slope = (4.0 * r * (1.0 - r)).max(0.35 * (1.0 - r));
        -self.skirt + (self.top + self.skirt) * p + BUMPS_M * slope * self.bumps(x, z)
    }

    /// The escarpment as a height: zero at its foot, rising steeply behind it.
    fn cliff(&self, x: f32, z: f32) -> f32 {
        (-z - self.bend(x)) / self.tilt.tan()
    }

    /// The spur in front of the escarpment: a rounded mound falling from the face's foot to
    /// the outline's foot.
    fn apron(&self, x: f32, z: f32) -> f32 {
        let d = (z + self.bend(x)).max(0.0);
        let (u, v) = (x / (self.face_half + APRON_FADE_M), d / self.front);
        let r = (u * u + v * v).sqrt();
        -self.skirt + self.skirt * (1.0 - smoothstep(0.0, 1.0, r)).powf(PROFILE_POWER)
    }

    /// The mountain's height at `(x, z)` (`z` out of the face).
    fn height(&self, x: f32, z: f32) -> f32 {
        self.apron(x, z)
            .max(self.dome(x, z).min(self.cliff(x, z)))
            .max(-self.skirt)
    }

    /// Where the face stands at height `y` along `x`.
    fn face_z(&self, x: f32, y: f32) -> f32 {
        -self.bend(x) - y * self.tilt.tan()
    }

    fn valid(&self) -> bool {
        [self.half, self.back, self.front, self.top, self.face_half]
            .iter()
            .all(|v| v.is_finite() && *v > 1.0)
            && self.skirt.is_finite()
            && self.skirt >= 0.0
            && self.face_half < self.half * 0.6
            && (0.0..0.6).contains(&self.tilt)
    }
}

struct Crag {
    massif: Massif,
    heads: Vec<Head>,
    talus: f32,
    facing: f32,
}

impl Crag {
    fn from_params(params: &Map<String, Value>) -> Option<Crag> {
        let [half, back, top]: [f32; 3] = floats(params, "massif_m")?.try_into().ok()?;
        let [face_half, tilt]: [f32; 2] = floats(params, "face_m")?.try_into().ok()?;
        let massif = Massif {
            half,
            back,
            front: num(params, "front_m")?,
            top,
            skirt: num(params, "skirt_m").unwrap_or(0.0),
            face_half,
            tilt: tilt.to_radians(),
            seed: num(params, "seed").unwrap_or(0.0) as u32,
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
                // Set into the leaning face at the head's mid-height, then back as given.
                back: s[4] - massif.face_z(s[0], s[1] + s[2] / 2.0),
                carved: c,
                beard: beards.contains(&i),
            })
            .collect();
        let crag = Crag {
            massif,
            heads,
            talus: num(params, "talus_m").unwrap_or(0.0),
            facing: facing(params)?,
        };
        let m = crag.massif;
        let valid = m.valid()
            && beards.iter().all(|&i| i < crag.heads.len())
            && crag.talus.is_finite()
            && crag.talus >= 0.0
            && crag.talus < m.top / 2.0
            && crag.heads.iter().all(|h| {
                let crown = h.chin + h.size;
                (0.0..=1.0).contains(&h.carved)
                    && h.size > 2.0
                    && h.size < 60.0
                    && h.chin >= 0.0
                    && h.x.abs() + h.size <= m.face_half
                    && h.turn.abs() <= 60.0
                    && h.back >= 0.0
                    && h.back < m.back / 4.0
                    // The rock stands over each head's crown just behind the face.
                    && m.height(h.x, m.face_z(h.x, crown) - 2.0) >= crown
            });
        valid.then_some(crag)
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
    let ms = crag.massif;
    mountain(&mut m, &ms, lod, &to);
    for h in crag.heads.iter().filter(|h| h.carved > 0.0) {
        head(&mut m, h, lod, &to);
    }
    if crag.talus > 0.0 {
        let (x0, x1) = crag.heads.iter().fold((f32::MAX, f32::MIN), |(lo, hi), h| {
            (lo.min(h.x - h.size), hi.max(h.x + h.size))
        });
        let t = crag.talus;
        let slope = [
            Vec2::new(-1.0, -t),
            Vec2::new(1.8 * t, -t),
            Vec2::new(0.0, t),
            Vec2::new(-1.0, t),
        ];
        site_slab(m.part(TALUS), x0, x1, &slope, &to);
        collide(
            &mut m,
            Vec3::new(x0, 0.0, 0.0),
            Vec3::new(x1, t * 0.6, t * 0.9),
            &to,
        );
    }
    mountain_colliders(&mut m, &ms, &to);
    Some(m)
}

/// The mountain as a grid of heights, each triangle coloured by what covers it: fresh-cut
/// granite on the carved face, weathered granite on the crags and the summit, then scrub and
/// pine forest down the gentler lower slopes.
fn mountain(m: &mut Model, ms: &Massif, lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
    let (step, fine) = match lod {
        Lod::Full => (8.0, 2.0),
        Lod::Mid => (16.0, 4.0),
        Lod::Far => (36.0, 9.0),
    };
    let reach = ms.top * ms.tilt.tan() + 4.0;
    let xs = spaced(
        -ms.half,
        ms.half,
        step,
        (-ms.face_half - 20.0, ms.face_half + 20.0, step / 2.0),
    );
    let zs = spaced(-ms.back, ms.front, step, (-reach, 2.0, fine));
    let at = |x: f32, z: f32| Vec3::new(x, ms.height(x, z), z);
    let mut parts: Vec<([u8; 3], Vec<[Vec3; 3]>)> = [CUT_GRANITE, GRANITE, SCRUB, PINES]
        .into_iter()
        .map(|c| (c, Vec::new()))
        .collect();
    let floor = -ms.skirt + 0.01;
    for (i, wx) in xs.windows(2).enumerate() {
        for (k, wz) in zs.windows(2).enumerate() {
            let q = [
                at(wx[0], wz[0]),
                at(wx[1], wz[0]),
                at(wx[1], wz[1]),
                at(wx[0], wz[1]),
            ];
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                if t.iter().all(|p| p.y <= floor) {
                    continue;
                }
                let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
                let n = if n.y < 0.0 { -n } else { n };
                let mid = (t[0] + t[1] + t[2]) / 3.0;
                let jitter = 0.12 * ms.top * wobble(ms.seed, (i * 997 + k) as u32);
                let on_face = mid.x.abs() < ms.face_half + 8.0 && mid.z > -reach && n.y < 0.6;
                let colour = if on_face {
                    0
                } else if n.y < 0.45 || mid.y > 0.75 * ms.top + jitter {
                    1
                } else if mid.y > 0.45 * ms.top + jitter {
                    2
                } else {
                    3
                };
                parts[colour].1.push(t);
            }
        }
    }
    for (colour, tris) in parts {
        let b = m.smooth_part(colour);
        for t in tris {
            let mid = (t[0] + t[1] + t[2]) / 3.0;
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            let up = if n.y < 0.0 { -n } else { n };
            face(b, &t.map(to), to(mid + up) - to(mid));
        }
    }
}

/// Boxes under the mountain's surface: a grid of cells, each topped between its lowest and
/// its mean height, and columns behind the carved face.
fn mountain_colliders(m: &mut Model, ms: &Massif, to: &dyn Fn(Vec3) -> Vec3) {
    let cell = MOUNTAIN_CELL_M;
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
        let crest = ms.height(xm, ms.face_z(xm, ms.top) - 4.0);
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

/// One head, in head space (`x` across, `y` up from the chin, `z` out of the crag) turned and
/// placed on the crag's face: roughed out as a mass, or with its brow, nose, chin and hair.
fn head(m: &mut Model, h: &Head, lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
    let s = h.size / 18.0;
    let (sin, cos) = h.turn.to_radians().sin_cos();
    let place = move |p: Vec3| {
        let x = p.x * cos + p.z * sin;
        let z = p.z * cos - p.x * sin;
        to(Vec3::new(h.x + x, h.chin + p.y, z - h.back))
    };
    let blocks = |b: &mut Builder, list: &[(Vec3, Vec3)]| {
        for &(lo, hi) in list {
            let corners = [
                Vec3::new(lo.x, lo.y, lo.z),
                Vec3::new(hi.x, lo.y, lo.z),
                Vec3::new(hi.x, lo.y, hi.z),
                Vec3::new(lo.x, lo.y, hi.z),
                Vec3::new(lo.x, hi.y, lo.z),
                Vec3::new(hi.x, hi.y, lo.z),
                Vec3::new(hi.x, hi.y, hi.z),
                Vec3::new(lo.x, hi.y, hi.z),
            ]
            .map(|c| place(c * s));
            let centre = corners.iter().copied().sum::<Vec3>() / 8.0;
            for q in [
                [0, 1, 2, 3],
                [4, 5, 6, 7],
                [0, 1, 5, 4],
                [1, 2, 6, 5],
                [2, 3, 7, 6],
                [3, 0, 4, 7],
            ] {
                let pts = q.map(|i| corners[i]);
                let mid = pts.iter().copied().sum::<Vec3>() / 4.0;
                face(b, &pts, mid - centre);
            }
        }
    };
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    if h.carved < 0.5 {
        // Roughed out: the head's mass standing out of the crag, more of it as work goes on.
        let out = 2.0 + 6.0 * h.carved / 0.5;
        let b = m.part(GRANITE);
        blocks(b, &[(v(-6.5, -2.0, -6.0), v(6.5, 19.0, out))]);
    } else {
        let b = m.part(CUT_GRANITE);
        let mut list = vec![
            // The cranium and the hair over it.
            (v(-6.0, 4.0, -6.0), v(6.0, 18.0, 6.0)),
            // The face's plane, from the brow to the mouth.
            (v(-4.6, 2.5, 5.0), v(4.6, 12.5, 7.0)),
            // The jaw and the chin.
            (v(-3.4, 0.0, 3.5), v(3.4, 3.5, 7.5)),
            // The neck, into the crag.
            (v(-4.0, -6.0, -6.0), v(4.0, 0.5, 3.0)),
        ];
        if h.carved >= 1.0 {
            list.extend([
                // The brow's ridge.
                (v(-4.4, 11.0, 6.5), v(4.4, 12.4, 7.8)),
                // The nose.
                (v(-1.1, 6.5, 7.0), v(1.1, 11.0, 9.6)),
                // The ears.
                (v(-6.6, 7.0, 0.0), v(-5.8, 11.5, 2.5)),
                (v(5.8, 7.0, 0.0), v(6.6, 11.5, 2.5)),
            ]);
            if h.beard {
                list.push((v(-4.2, -1.0, 3.0), v(4.2, 4.0, 7.9)));
            }
            if lod == Lod::Full {
                // The eyes' sockets: shallow shelves under the brow.
                list.extend([
                    (v(-3.4, 9.6, 6.6), v(-1.4, 10.4, 7.1)),
                    (v(1.4, 9.6, 6.6), v(3.4, 10.4, 7.1)),
                ]);
            }
        }
        blocks(b, &list);
    }
    let (lo, hi) = (v(-6.0, -2.0, -6.0) * s, v(6.0, 18.0, 7.5) * s);
    let centre = place((lo + hi) / 2.0);
    let half = (hi - lo) / 2.0;
    // An axis-aligned box round the turned head (the turn is small).
    let reach = Vec3::new(
        half.x * cos.abs() + half.z * sin.abs(),
        half.y,
        half.z * cos.abs() + half.x * sin.abs(),
    );
    m.collide(centre, 2.0 * reach);
}

#[cfg(test)]
#[path = "carvings_tests.rs"]
mod tests;
