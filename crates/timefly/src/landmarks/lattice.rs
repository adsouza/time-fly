//! Lattice towers (landmark plan D5 "Engineering", Task 19): the Eiffel Tower's four legs of
//! wrought-iron lattice curving in from a square base, joined by the decorative arches under
//! the first floor, standing apart up to the second floor and braced together above it into
//! one shaft, with its three floors, the lantern on top and its flagpole or antennas
//! (`lattice_tower`).
//!
//! Model space as [`super::models`]: `+x` and `+z` along the tower's two faces (the entry's
//! yaw is one face's bearing), `+y` up from the base. The model is centred on the tower's axis.
//!
//! Each leg is a box girder at a corner of the tower's square: its outer corner on the
//! tower's outline, `outer(y)` from the axis along both faces, its section `leg(y)` wide. Its
//! four corner chords carry X-bracing on each of its faces, in panels about as tall as the leg
//! is wide. Between the legs each face stands open up to `braced_from_m`, and is braced above
//! it. Close up every bar is drawn; further off the panels double in height and the bars
//! thicken so the lattice still reads; far off each leg is a solid tapered post.

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::models::{Lod, Model, num, text};
use super::parts::{block, face, wire};

/// The timber of the 1887 staging towers.
const TIMBER: [u8; 3] = [150, 116, 78];
/// The floors' decks and the third floor's glazed cabin.
const DECK: [u8; 3] = [92, 86, 80];
const GLAZING: [u8; 3] = [70, 84, 96];
/// The broadcast antennas' white and red bands.
const ANTENNA: [u8; 3] = [214, 214, 210];
const ANTENNA_RED: [u8; 3] = [184, 60, 48];

/// The paints the tower has worn, base to top, and how many bands the shades step in: the
/// Venetian red it opened in (1889), ochre-brown (1892), five yellows graded up the tower
/// (1899), yellow-brown (1907–1947), reddish-brown (1954–1961), "Eiffel Tower brown" in three
/// tones darkening to the base (from 1968), and the golden yellow-brown of the campaign before
/// the 2024 Olympics.
fn paint(name: &str) -> Option<([u8; 3], [u8; 3], usize)> {
    Some(match name {
        "aviation_orange" => ([219, 91, 47], [229, 227, 214], 1),
        "venetian_red" => ([138, 56, 40], [138, 56, 40], 1),
        "ochre_brown" => ([142, 96, 56], [142, 96, 56], 1),
        "graded_yellow" => ([178, 118, 46], [224, 198, 122], 5),
        "yellow_brown" => ([152, 114, 66], [152, 114, 66], 1),
        "red_brown" => ([122, 70, 50], [122, 70, 50], 1),
        "eiffel_brown" => ([88, 72, 58], [124, 104, 84], 3),
        "golden_brown" => ([150, 112, 62], [176, 138, 82], 3),
        _ => return None,
    })
}

/// Panels this many times as tall as the leg is wide, close up; double that further off.
const PANEL_SHARE: f32 = 1.0;
/// No panel shorter or taller than these (m).
const PANEL_MIN_M: f32 = 2.5;
const PANEL_MAX_M: f32 = 22.0;
/// The bars' radius (m) as a share of the leg's width: chords, then bracing.
const CHORD_SHARE: f32 = 0.045;
const BRACE_SHARE: f32 = 0.022;
/// Bars no thinner than this (m), and how much thicker they draw at mid range.
const BAR_MIN_M: f32 = 0.18;
const MID_THICKEN: f32 = 2.2;
/// Colliders: bands this tall (m) up the legs.
const COLLIDER_BAND_M: f32 = 14.0;

/// A height table: `(y, value)` pairs rising in `y`.
type Profile = Vec<(f32, f32)>;

fn profile(params: &Map<String, Value>, key: &str) -> Option<Profile> {
    let rows: Profile = params
        .get(key)?
        .as_array()?
        .iter()
        .map(|r| match r.as_array()?.as_slice() {
            [y, v] => Some((y.as_f64()? as f32, v.as_f64()? as f32)),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let rising = rows.windows(2).all(|w| w[1].0 > w[0].0);
    (rows.len() >= 2 && rising && rows.iter().all(|(y, v)| y.is_finite() && v.is_finite()))
        .then_some(rows)
}

fn at(p: &Profile, y: f32) -> f32 {
    let i = p.partition_point(|&(py, _)| py <= y).clamp(1, p.len() - 1);
    let ((y0, v0), (y1, v1)) = (p[i - 1], p[i]);
    let t = ((y - y0) / (y1 - y0)).clamp(0.0, 1.0);
    v0 + (v1 - v0) * t
}

fn rows<const N: usize>(params: &Map<String, Value>, key: &str) -> Option<Vec<[f32; N]>> {
    match params.get(key) {
        None => Some(Vec::new()),
        Some(v) => v
            .as_array()?
            .iter()
            .map(|r| {
                let r = r.as_array()?;
                (r.len() == N).then_some(())?;
                let mut out = [0.0; N];
                for (o, x) in out.iter_mut().zip(r) {
                    *o = x.as_f64()? as f32;
                }
                Some(out)
            })
            .collect(),
    }
}

struct Tower {
    outer: Profile,
    leg: Profile,
    braced_from: f32,
    /// Each floor: its height, its deck's half-width, its depth, and the frieze hung round it.
    floors: Vec<[f32; 4]>,
    /// The arches under the first floor: where they spring and their crown.
    arch: Option<[f32; 2]>,
    /// The structure's top (the lantern's roof) and what rises over it: `[top, radius]`.
    top: f32,
    masts: Vec<[f32; 3]>,
    /// The third floor's cabin: `[floor, height, half-width]`.
    cabin: Option<[f32; 3]>,
    built: f32,
    staging: bool,
    paint: ([u8; 3], [u8; 3], usize),
    aviation_bands: Option<u8>,
}

impl Tower {
    fn from_params(params: &Map<String, Value>) -> Option<Tower> {
        let outer = profile(params, "outer_m")?;
        let leg = profile(params, "leg_m")?;
        let top = num(params, "top_m")?;
        let t = Tower {
            braced_from: num(params, "braced_from_m")?,
            floors: rows::<4>(params, "floors_m")?,
            arch: rows::<2>(params, "arch_m")?.first().copied(),
            masts: rows::<3>(params, "masts_m")?,
            cabin: rows::<3>(params, "cabin_m")?.first().copied(),
            built: params
                .get("built_m")
                .map_or(Some(f32::INFINITY), |v| v.as_f64().map(|x| x as f32))?,
            staging: params.get("staging").map_or(Some(false), Value::as_bool)?,
            paint: paint(text(params, "paint")?)?,
            aviation_bands: params
                .get("aviation_bands")
                .and_then(Value::as_u64)
                .and_then(|n| u8::try_from(n).ok()),
            outer,
            leg,
            top,
        };
        let ok = t.outer[0].0 == 0.0
            && t.outer.last()?.0 >= top
            && t.leg[0].0 == 0.0
            && t.leg.last()?.0 >= top
            && t.outer.iter().all(|&(_, w)| w > 0.0)
            && t.leg.iter().all(|&(y, d)| d > 0.0 && d <= at(&t.outer, y))
            && t.outer.windows(2).all(|w| w[1].1 <= w[0].1)
            && (0.0..top).contains(&t.braced_from)
            && t.floors.iter().all(|&[y, half, depth, frieze]| {
                y > 0.0 && y < top && half > 0.0 && depth > 0.0 && frieze >= 0.0
            })
            && t.arch
                .is_none_or(|[spring, crown]| 0.0 <= spring && spring < crown)
            && t.masts.iter().all(|&[y0, y1, r]| y0 < y1 && r > 0.0)
            && t.cabin
                .is_none_or(|[y, h, half]| y > 0.0 && h > 0.0 && half > 0.0)
            && t.built > 0.0;
        ok.then_some(t)
    }

    fn outer(&self, y: f32) -> f32 {
        at(&self.outer, y)
    }

    fn leg(&self, y: f32) -> f32 {
        at(&self.leg, y)
    }

    /// The highest point drawn.
    fn tip(&self) -> f32 {
        self.masts
            .iter()
            .map(|m| m[1])
            .fold(self.top, f32::max)
            .min(self.built)
    }

    /// The panel breaks up the tower, from the base to the lantern's roof.
    fn breaks(&self, share: f32) -> Vec<f32> {
        let mut ys = vec![0.0];
        // Every floor is a break, so panels meet the decks.
        let mut stops: Vec<f32> = self.floors.iter().map(|f| f[0]).collect();
        stops.push(self.braced_from);
        stops.push(self.top);
        stops.sort_by(f32::total_cmp);
        let mut y = 0.0;
        for stop in stops {
            while y < stop - 1e-3 {
                let step = (self.leg(y) * share).clamp(PANEL_MIN_M, PANEL_MAX_M);
                // Spread what's left evenly rather than leave a sliver.
                let n = ((stop - y) / step).ceil().max(1.0);
                y += (stop - y) / n;
                ys.push(y);
            }
        }
        ys.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        ys
    }

    /// The paint at height `y`, stepped into the tones' bands.
    fn colour(&self, y: f32) -> [u8; 3] {
        let (base, top, tones) = self.paint;
        if let Some(count) = self.aviation_bands
            && y > 150.
        {
            let band = ((y - 150.) / (333. - 150.) * f32::from(count)) as u32;
            return if band.is_multiple_of(2) { top } else { base };
        }
        if tones <= 1 {
            return base;
        }
        let band = ((y / self.top) * tones as f32)
            .floor()
            .clamp(0.0, tones as f32 - 1.0);
        let t = band / (tones as f32 - 1.0);
        std::array::from_fn(|i| {
            (f32::from(base[i]) + (f32::from(top[i]) - f32::from(base[i])) * t) as u8
        })
    }

    /// One leg's four chords at height `y`, quadrant `(sx, sz)`: outer corner first, then
    /// along `x`, inner, along `z`.
    fn chords(&self, y: f32, sx: f32, sz: f32) -> [Vec3; 4] {
        let (w, d) = (self.outer(y), self.leg(y));
        let i = w - d;
        [
            Vec3::new(sx * w, y, sz * w),
            Vec3::new(sx * i, y, sz * w),
            Vec3::new(sx * i, y, sz * i),
            Vec3::new(sx * w, y, sz * i),
        ]
    }
}

const QUADRANTS: [(f32, f32); 4] = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];

/// The Eiffel Tower and towers like it: `outer_m` (the tower's half-width up its height, as
/// `[y, half]` rows from the base past the top) and `leg_m` (each leg's width likewise),
/// `braced_from_m` (where the faces between the legs close), `floors_m` (`[y, half, depth,
/// frieze]` each), `arch_m` (`[[spring, crown]]`, the arches between the legs), `top_m` (the
/// lantern's roof), `masts_m` (`[y0, y1, radius]` each: flagpole and antennas), `cabin_m`
/// (`[[floor, height, half]]`), `paint` (see [`paint`]); while building, `built_m` (how high
/// it stands) and `staging` (the timber towers under the legs).
pub fn lattice_tower(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let t = Tower::from_params(params)?;
    let mut m = Model::default();
    match lod {
        Lod::Far => solid_legs(&mut m, &t),
        Lod::Mid => lattice(&mut m, &t, 2.0 * PANEL_SHARE, MID_THICKEN),
        Lod::Full => lattice(&mut m, &t, PANEL_SHARE, 1.0),
    }
    floors(&mut m, &t, lod);
    if lod != Lod::Far {
        arches(&mut m, &t, lod);
    }
    lantern(&mut m, &t);
    if t.staging {
        staging(&mut m, &t);
    }
    colliders(&mut m, &t);
    Some(m)
}

/// Whether the part between `y0` and `y1` is up yet.
fn up(t: &Tower, y1: f32) -> bool {
    y1 <= t.built + 1e-3
}

fn lattice(m: &mut Model, t: &Tower, share: f32, thicken: f32) {
    let ys = t.breaks(share);
    for w in ys.windows(2) {
        let (y0, y1) = (w[0], w[1]);
        if !up(t, y1) || y0 >= t.top {
            continue;
        }
        let d = t.leg((y0 + y1) / 2.0);
        let chord = (d * CHORD_SHARE).max(BAR_MIN_M) * thicken;
        let brace = (d * BRACE_SHARE).max(BAR_MIN_M * 0.8) * thicken;
        let b = m.part(t.colour((y0 + y1) / 2.0));
        for (sx, sz) in QUADRANTS {
            let (lo, hi) = (t.chords(y0, sx, sz), t.chords(y1, sx, sz));
            for k in 0..4 {
                let n = (k + 1) % 4;
                wire(b, lo[k], hi[k], chord);
                // X-bracing on the leg's face between chords k and n, and a strut across.
                wire(b, lo[k], hi[n], brace);
                wire(b, lo[n], hi[k], brace);
                wire(b, hi[k], hi[n], brace);
            }
        }
        // Above where the faces close, bracing spans between the legs on each face.
        if y0 >= t.braced_from - 1e-3 {
            for f in 0..4 {
                let (a, c) = (QUADRANTS[f], QUADRANTS[(f + 1) % 4]);
                let (la, ha) = (t.chords(y0, a.0, a.1), t.chords(y1, a.0, a.1));
                let (lc, hc) = (t.chords(y0, c.0, c.1), t.chords(y1, c.0, c.1));
                // The neighbours' facing chords on this face: along x for faces at ±z, along z
                // for faces at ±x.
                let (ka, kc) = if f % 2 == 0 { (1, 1) } else { (3, 3) };
                wire(b, la[ka], hc[kc], brace);
                wire(b, lc[kc], ha[ka], brace);
                wire(b, ha[ka], hc[kc], brace);
            }
        }
    }
}

/// Far off: each leg a solid post of four faces, the shaft above the bracing one post.
fn solid_legs(m: &mut Model, t: &Tower) {
    let ys = t.breaks(4.0);
    for w in ys.windows(2) {
        let (y0, y1) = (w[0], w[1]);
        if !up(t, y1) || y0 >= t.top {
            continue;
        }
        let b = m.part(t.colour((y0 + y1) / 2.0));
        if y0 >= t.braced_from - 1e-3 {
            let (s0, s1) = (t.outer(y0), t.outer(y1));
            post(
                b,
                [Vec2::splat(-s0), Vec2::splat(s0)],
                [Vec2::splat(-s1), Vec2::splat(s1)],
                y0,
                y1,
            );
            continue;
        }
        for (sx, sz) in QUADRANTS {
            let (lo, hi) = (t.chords(y0, sx, sz), t.chords(y1, sx, sz));
            let span = |c: [Vec3; 4]| {
                let a = Vec2::new(c[0].x.min(c[2].x), c[0].z.min(c[2].z));
                let b = Vec2::new(c[0].x.max(c[2].x), c[0].z.max(c[2].z));
                [a, b]
            };
            post(b, span(lo), span(hi), y0, y1);
        }
    }
}

/// The four sides of a post from the rectangle `lo` at `y0` to `hi` at `y1`.
fn post(b: &mut crate::geometry::Builder, lo: [Vec2; 2], hi: [Vec2; 2], y0: f32, y1: f32) {
    let corners = |r: [Vec2; 2], y: f32| {
        [
            Vec3::new(r[0].x, y, r[0].y),
            Vec3::new(r[1].x, y, r[0].y),
            Vec3::new(r[1].x, y, r[1].y),
            Vec3::new(r[0].x, y, r[1].y),
        ]
    };
    let (a, c) = (corners(lo, y0), corners(hi, y1));
    let mid = (a.iter().chain(&c).copied().sum::<Vec3>()) / 8.0;
    for k in 0..4 {
        let n = (k + 1) % 4;
        let out = (a[k] + a[n] + c[k] + c[n]) / 4.0 - mid;
        face(b, &[a[k], a[n], c[n], c[k]], out.with_y(0.0));
    }
}

/// The floors: a deck round the tower at each, the frieze hung round its edge below it, and
/// the third floor's cabin.
fn floors(m: &mut Model, t: &Tower, lod: Lod) {
    for &[y, half, depth, frieze] in &t.floors {
        if !up(t, y) {
            continue;
        }
        // The deck rings the tower, open in the middle where the legs stand apart.
        let inner = (t.outer(y) - t.leg(y)).max(0.0);
        let deck = m.part(DECK);
        ring_slab(deck, y - depth, y, half, inner);
        if frieze > 0.0 {
            let b = m.part(t.colour(y - frieze));
            ring_slab(b, y - depth - frieze, y - depth, half, half - 0.8);
            if lod == Lod::Full {
                // Railings round the deck.
                ring_slab(m.part(t.colour(y)), y, y + 1.1, half, half - 0.15);
            }
        }
    }
    if let Some([y, h, half]) = t.cabin
        && up(t, y + h)
    {
        block(
            m.part(GLAZING),
            Vec3::new(-half, y, -half),
            Vec3::new(half, y + h, half),
        );
        block(
            m.part(DECK),
            Vec3::new(-half - 0.4, y + h, -half - 0.4),
            Vec3::new(half + 0.4, y + h + 0.8, half + 0.4),
        );
    }
}

/// A square slab from `y0` to `y1` between half-widths `inner` and `outer` (solid when
/// `inner` is 0): four boards round a hole.
fn ring_slab(b: &mut crate::geometry::Builder, y0: f32, y1: f32, outer: f32, inner: f32) {
    if inner <= 0.0 {
        block(
            b,
            Vec3::new(-outer, y0, -outer),
            Vec3::new(outer, y1, outer),
        );
        return;
    }
    block(b, Vec3::new(-outer, y0, inner), Vec3::new(outer, y1, outer));
    block(
        b,
        Vec3::new(-outer, y0, -outer),
        Vec3::new(outer, y1, -inner),
    );
    block(b, Vec3::new(inner, y0, -inner), Vec3::new(outer, y1, inner));
    block(
        b,
        Vec3::new(-outer, y0, -inner),
        Vec3::new(-inner, y1, inner),
    );
}

/// The arches on each face between the legs, from their springing on the legs' inner chords
/// to their crown under the first floor: a pair of curved chords with a zigzag between.
fn arches(m: &mut Model, t: &Tower, lod: Lod) {
    let Some([spring, crown]) = t.arch else {
        return;
    };
    if !up(t, crown) {
        return;
    }
    let half = t.outer(spring) - t.leg(spring);
    // A circle through the springings and the crown, in the face's plane.
    let rise = crown - spring;
    let r = (half * half + rise * rise) / (2.0 * rise);
    let centre = crown - r;
    // The springings may lie below the circle's centre: measure the angle from the crown.
    let reach = half.atan2(spring - centre);
    let n = if lod == Lod::Full { 24 } else { 12 };
    let depth = 2.6;
    let bar = if lod == Lod::Full {
        0.35
    } else {
        0.35 * MID_THICKEN
    };
    let b = m.part(t.colour(spring));
    let point = |u: f32, inset: f32, face: usize| {
        let a = -reach + 2.0 * reach * u;
        let s = (r - inset) * a.sin();
        let y = centre + (r - inset) * a.cos();
        let w = t.outer(y);
        match face {
            0 => Vec3::new(s, y, w),
            1 => Vec3::new(-w, y, s),
            2 => Vec3::new(-s, y, -w),
            _ => Vec3::new(w, y, -s),
        }
    };
    for f in 0..4 {
        for k in 0..n {
            let (u0, u1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            wire(b, point(u0, 0.0, f), point(u1, 0.0, f), bar);
            wire(b, point(u0, depth, f), point(u1, depth, f), bar);
            wire(
                b,
                point(u0, if k % 2 == 0 { 0.0 } else { depth }, f),
                point(u1, if k % 2 == 0 { depth } else { 0.0 }, f),
                bar * 0.7,
            );
        }
    }
}

/// The lantern over the third floor, and the flagpole or antennas over it.
fn lantern(m: &mut Model, t: &Tower) {
    if !up(t, t.top) {
        return;
    }
    let w = t.outer(t.top).max(1.5);
    block(
        m.part(t.colour(t.top)),
        Vec3::new(-w, t.top - 4.0, -w),
        Vec3::new(w, t.top, w),
    );
    for (i, &[y0, y1, r]) in t.masts.iter().enumerate() {
        if !up(t, y1) {
            continue;
        }
        let colour = if i == 0 && t.masts.len() == 1 && y1 - y0 < 15.0 {
            t.colour(t.top)
        } else if i % 2 == 0 {
            ANTENNA
        } else {
            ANTENNA_RED
        };
        block(m.part(colour), Vec3::new(-r, y0, -r), Vec3::new(r, y1, r));
    }
}

/// The timber staging towers the legs leaned on until they met the first floor (1887).
fn staging(m: &mut Model, t: &Tower) {
    let b = m.part(TIMBER);
    for (sx, sz) in QUADRANTS {
        for k in [0.45f32, 0.8] {
            let y = (t.built * k).min(t.built);
            let c = t.chords(y, sx, sz);
            let at = (c[0] + c[2]) / 2.0;
            let s = 3.0;
            block(
                b,
                Vec3::new(at.x - s, 0.0, at.z - s),
                Vec3::new(at.x + s, y - 0.5, at.z + s),
            );
        }
    }
}

/// The legs in bands, the shaft above the bracing, and the floors.
fn colliders(m: &mut Model, t: &Tower) {
    let height = t.top.min(t.built);
    let n = (height / COLLIDER_BAND_M).ceil().max(1.0) as usize;
    for k in 0..n {
        let y0 = height * k as f32 / n as f32;
        let y1 = height * (k + 1) as f32 / n as f32;
        if y0 >= t.braced_from - 1e-3 {
            let w = t.outer(y0);
            m.collide(
                Vec3::new(0.0, (y0 + y1) / 2.0, 0.0),
                Vec3::new(2.0 * w, y1 - y0, 2.0 * w),
            );
            continue;
        }
        for (sx, sz) in QUADRANTS {
            // The leg's span over the band: its widest reach at the bottom, its inner edge at
            // the top.
            let lo = t.chords(y0, sx, sz);
            let hi = t.chords(y1, sx, sz);
            let xs = [lo[0].x, lo[2].x, hi[0].x, hi[2].x];
            let zs = [lo[0].z, lo[2].z, hi[0].z, hi[2].z];
            let (x0, x1) = (
                xs.iter().copied().fold(f32::INFINITY, f32::min),
                xs.iter().copied().fold(f32::NEG_INFINITY, f32::max),
            );
            let (z0, z1) = (
                zs.iter().copied().fold(f32::INFINITY, f32::min),
                zs.iter().copied().fold(f32::NEG_INFINITY, f32::max),
            );
            m.collide(
                Vec3::new((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0),
                Vec3::new(x1 - x0, y1 - y0, z1 - z0),
            );
        }
    }
    for &[y, half, depth, frieze] in &t.floors {
        if up(t, y) {
            let h = depth + frieze;
            m.collide(
                Vec3::new(0.0, y - h / 2.0, 0.0),
                Vec3::new(2.0 * half, h, 2.0 * half),
            );
        }
    }
    let tip = t.tip();
    if tip > t.top {
        m.collide(
            Vec3::new(0.0, (t.top + tip) / 2.0, 0.0),
            Vec3::new(2.0, tip - t.top, 2.0),
        );
    }
}

#[cfg(test)]
#[path = "lattice_tests.rs"]
mod tests;
