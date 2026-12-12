//! Dams (landmark plan D5 "dam walls", Task 20): a rockfill embankment (the Aswan High Dam) or
//! a masonry wall pierced by sluices (the Aswan Low Dam's granite, the Hoover Dam's concrete
//! arch), along a surveyed crest, with its intake towers and its halls at the toe.
//!
//! Model space as [`super::models`]: `+x` along the footprint, `+z` across it toward the
//! reservoir (upstream), `+y` up from the entry's fixed ground height, the riverbed at the dam.
//! The crest is a line of `[x, z]` points at `height_m`. The body falls from the crest's edges
//! to the riverbed on both sides; where the valley's walls rise above it the drawn ground hides
//! it, so a dam needs no outline of the hills it closes.
//!
//! A masonry dam's `finish` is `granite` (red ashlar, the default) or `concrete`. Optional
//! `towers_m` (`[x, z, radius, foot, top]`, m) stand round shafts with a cornice and a flat cap
//! (the Hoover Dam's intake towers), and `halls` (`{ "outline_m": [[x, z], ...], "top_m" }`)
//! raise flat-roofed buildings from the riverbed (its powerhouse's wings).

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::bridges::{list, pair};
use super::models::{Lod, Model, num, text};
use super::parts::{face, lathe, prism};
use crate::geometry::Builder;

/// The crest road and its kerbs.
const ROAD: [u8; 3] = [86, 86, 88];
const KERB: [u8; 3] = [196, 190, 178];
/// The rip-rap of an embankment's upstream face, and its downstream rockfill.
const RIP_RAP: [u8; 3] = [128, 118, 104];
const ROCKFILL: [u8; 3] = [168, 142, 108];
/// The berms across a rockfill face, drawn as paler bands.
const BERM: [u8; 3] = [186, 164, 128];
/// Red Aswan granite ashlar, and the dark steel of the sluice gates.
const ASHLAR: [u8; 3] = [156, 106, 90];
/// Pale aggregate concrete (the Hoover Dam), and its halls' walls.
const CONCRETE: [u8; 3] = [204, 194, 176];
const HALL: [u8; 3] = [214, 206, 190];
/// An intake tower's cornice: how far it stands out (share of the radius) and how tall (m).
const CORNICE: [f32; 2] = [1.18, 3.0];
const GATE: [u8; 3] = [54, 52, 50];

/// The parapets' height and thickness (m).
const PARAPET_M: [f32; 2] = [1.2, 0.5];
/// A rockfill face's berms: one every this many metres of height, this wide (m).
const BERM_STEP_M: f32 = 20.0;
const BERM_M: f32 = 6.0;
/// Collider pieces are at most this long (m), and an embankment's in this many tiers.
const PIECE_M: f32 = 60.0;
const TIERS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Style {
    /// Rockfill: run per rise on the upstream and downstream faces.
    Embankment { up: f32, down: f32 },
    /// Masonry: the base's width (the upstream face plumb, the downstream battered), and the
    /// sluices `[count, width, height, sill]` (m), spread evenly along the crest.
    Masonry { base: f32, sluices: [f32; 4] },
}

struct Dam {
    crest: Vec<Vec2>,
    height: f32,
    width: f32,
    style: Style,
    /// Spillway gate limits along the curved crest, in metres from its first point.
    gate_chainage: Option<[f32; 2]>,
    /// How far (m) the faces reach plumb below the riverbed.
    footing: f32,
    /// A masonry dam's stone.
    stone: [u8; 3],
    /// Round towers `[x, z, radius, foot, top]` (m).
    towers: Vec<[f32; 5]>,
    /// Flat-roofed halls: an outline and a roof height (m), from the riverbed.
    halls: Vec<(Vec<Vec2>, f32)>,
}

impl Dam {
    fn from_params(params: &Map<String, Value>) -> Option<Dam> {
        let crest: Vec<Vec2> = params
            .get("crest_m")?
            .as_array()?
            .iter()
            .map(|p| match p.as_array()?.as_slice() {
                [x, z] => Some(Vec2::new(x.as_f64()? as f32, z.as_f64()? as f32)),
                _ => None,
            })
            .collect::<Option<_>>()?;
        let height = num(params, "height_m")?;
        let width = num(params, "crest_width_m")?;
        let footing = num(params, "footing_m").unwrap_or(0.0);
        let style = match text(params, "style")? {
            "embankment" => {
                let [up, down] = pair(params, "slopes")?;
                Style::Embankment { up, down }
            }
            "masonry" => Style::Masonry {
                base: num(params, "base_width_m")?,
                sluices: list(params, "sluices")?.try_into().ok()?,
            },
            _ => return None,
        };
        let stone = match params.get("finish").map(|v| v.as_str()) {
            None => ASHLAR,
            Some(Some("granite")) => ASHLAR,
            Some(Some("concrete")) => CONCRETE,
            _ => return None,
        };
        let towers: Vec<[f32; 5]> = match params.get("towers_m") {
            None => Vec::new(),
            Some(v) => v
                .as_array()?
                .iter()
                .map(|t| {
                    let t: Vec<f32> = t
                        .as_array()?
                        .iter()
                        .map(|x| x.as_f64().map(|x| x as f32))
                        .collect::<Option<_>>()?;
                    let t: [f32; 5] = t.try_into().ok()?;
                    (t.iter().all(|v| v.is_finite()) && t[2] > 0.0 && t[4] > t[3]).then_some(t)
                })
                .collect::<Option<_>>()?,
        };
        let halls: Vec<(Vec<Vec2>, f32)> = match params.get("halls") {
            None => Vec::new(),
            Some(v) => v
                .as_array()?
                .iter()
                .map(|h| {
                    let h = h.as_object()?;
                    let outline: Vec<Vec2> = h
                        .get("outline_m")?
                        .as_array()?
                        .iter()
                        .map(|p| match p.as_array()?.as_slice() {
                            [x, z] => Some(Vec2::new(x.as_f64()? as f32, z.as_f64()? as f32)),
                            _ => None,
                        })
                        .collect::<Option<_>>()?;
                    let top = num(h, "top_m")?;
                    (outline.len() >= 3 && outline.iter().all(|p| p.is_finite()) && top > 0.0)
                        .then_some((outline, top))
                })
                .collect::<Option<_>>()?,
        };
        let gate_chainage = if params.contains_key("gate_chainage_m") {
            Some(pair(params, "gate_chainage_m")?)
        } else {
            None
        };
        let ok = crest.len() >= 2
            && crest.iter().all(|p| p.is_finite())
            && crest.windows(2).all(|w| (w[1] - w[0]).length() > 1.0)
            && gate_chainage.is_none_or(|[lo, hi]| {
                lo >= 0.
                    && hi > lo
                    && hi <= crest.windows(2).map(|v| v[0].distance(v[1])).sum::<f32>()
            })
            && height > 0.0
            && width > 0.0
            && footing.is_finite()
            && footing >= 0.0
            && match style {
                Style::Embankment { up, down } => up > 0.0 && down > 0.0,
                Style::Masonry { base, sluices } => {
                    base >= width
                        && sluices.iter().all(|v| v.is_finite() && *v >= 0.0)
                        && sluices[2] + sluices[3] < height
                }
            };
        ok.then_some(Dam {
            crest,
            gate_chainage,
            height,
            width,
            style,
            footing,
            stone,
            towers,
            halls,
        })
    }

    /// How far (m) the body reaches from the crest's centre line at height `y`: toward the
    /// reservoir (`+z`) and away from it.
    fn reach(&self, y: f32) -> (f32, f32) {
        let half = self.width / 2.0;
        let drop = (self.height - y).max(0.0);
        match self.style {
            Style::Embankment { up, down } => (half + drop * up, half + drop * down),
            Style::Masonry { base, .. } => {
                let batter = (base - self.width) / self.height;
                (half, half + drop * batter)
            }
        }
    }

    /// The crest's points with their across directions (unit, toward `+z`), mitred at bends.
    fn frames(&self) -> Vec<(Vec2, Vec2)> {
        let n = self.crest.len();
        (0..n)
            .map(|i| {
                let dir = |a: usize, b: usize| (self.crest[b] - self.crest[a]).normalize();
                let t = match i {
                    0 => dir(0, 1),
                    _ if i == n - 1 => dir(n - 2, n - 1),
                    _ => (dir(i - 1, i) + dir(i, i + 1)).normalize(),
                };
                let across = Vec2::new(-t.y, t.x);
                // Keep the faces parallel through the bend: stretch by the mitre.
                let seg = if i == 0 { dir(0, 1) } else { dir(i - 1, i) };
                let mitre = across.dot(Vec2::new(-seg.y, seg.x)).max(0.5);
                (self.crest[i], across / mitre)
            })
            .collect()
    }

    /// The crest's length (m).
    fn length(&self) -> f32 {
        self.crest.windows(2).map(|w| (w[1] - w[0]).length()).sum()
    }
}

/// A point at `p + across × s`, height `y`.
fn at((p, across): (Vec2, Vec2), s: f32, y: f32) -> Vec3 {
    let q = p + across * s;
    Vec3::new(q.x, y, q.y)
}

/// A strip of quads along the crest between offsets `s0` at `y0` and `s1` at `y1`, facing up
/// and toward the reservoir (`side` `+1`) or away from it (`-1`).
fn strip(
    b: &mut Builder,
    frames: &[(Vec2, Vec2)],
    (s0, y0): (f32, f32),
    (s1, y1): (f32, f32),
    side: f32,
) {
    for w in frames.windows(2) {
        let quad = [
            at(w[0], s0, y0),
            at(w[1], s0, y0),
            at(w[1], s1, y1),
            at(w[0], s1, y1),
        ];
        let mid = (w[0].1 + w[1].1).normalize_or_zero() * side;
        face(b, &quad, Vec3::new(mid.x, 1.0, mid.y));
    }
}

/// A dam: `crest_m` (`[x, z]` points), `height_m` (the crest over the riverbed),
/// `crest_width_m`, and `style`: `embankment` with `slopes` (`[upstream, downstream]` run per
/// rise) or `masonry` with `base_width_m` and `sluices` (`[count, width, height, sill]`);
/// `footing_m` (default 0) carries the faces plumb below the riverbed.
pub fn dam(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let d = Dam::from_params(params)?;
    let frames = d.frames();
    let (h, half) = (d.height, d.width / 2.0);
    let (up0, down0) = d.reach(0.0);
    let mut m = Model::default();
    // The crest road.
    strip(m.part(ROAD), &frames, (-half, h), (half, h), 1.0);
    match d.style {
        Style::Embankment { down, .. } => {
            strip(m.part(RIP_RAP), &frames, (half, h), (up0, 0.0), 1.0);
            let fill = m.part(ROCKFILL);
            strip(fill, &frames, (-half, h), (-down0, 0.0), -1.0);
            if lod == Lod::Full {
                // Paler berms across the downstream face, a little proud of it.
                let berms = m.part(BERM);
                let mut y = h - BERM_STEP_M;
                while y > BERM_STEP_M / 2.0 {
                    let s = half + (h - y) * down;
                    strip(
                        berms,
                        &frames,
                        (-s + 0.2, y + 0.3),
                        (-s - BERM_M, y + 0.3 - BERM_M / down),
                        -1.0,
                    );
                    y -= BERM_STEP_M;
                }
            }
        }
        Style::Masonry { sluices, .. } => {
            let stone = m.part(d.stone);
            // The plumb upstream face and the battered downstream one.
            strip(stone, &frames, (half, h), (half, 0.0), 1.0);
            strip(stone, &frames, (-half, h), (-down0, 0.0), -1.0);
            if lod == Lod::Full {
                sluice_gates(&mut m, &d, &frames, sluices);
            }
        }
    }
    // The footing: the faces carried plumb below the riverbed, so a dam standing on ground
    // above a drawn channel still closes it.
    if d.footing > 0.0 {
        let (upstream, downstream) = match d.style {
            Style::Embankment { .. } => (RIP_RAP, ROCKFILL),
            Style::Masonry { .. } => (d.stone, d.stone),
        };
        strip(
            m.part(upstream),
            &frames,
            (up0, 0.0),
            (up0, -d.footing),
            1.0,
        );
        strip(
            m.part(downstream),
            &frames,
            (-down0, 0.0),
            (-down0, -d.footing),
            -1.0,
        );
    }
    // Close the ends (the valley's walls usually bury them).
    let ends = [
        (frames[0], -1.0f32),
        (*frames.last().expect("two points"), 1.0),
    ];
    let stone = m.part(match d.style {
        Style::Embankment { .. } => ROCKFILL,
        Style::Masonry { .. } => d.stone,
    });
    for ((p, across), sign) in ends {
        let along = Vec2::new(across.y, -across.x).normalize() * sign;
        let f = (p, across);
        face(
            stone,
            &[
                at(f, -half, h),
                at(f, half, h),
                at(f, up0, 0.0),
                at(f, -down0, 0.0),
            ],
            Vec3::new(along.x, 0.0, along.y),
        );
    }
    if lod != Lod::Far {
        let kerb = m.part(KERB);
        let [ph, pt] = PARAPET_M;
        for s in [-half, half - pt] {
            strip(kerb, &frames, (s, h + ph), (s + pt, h + ph), 1.0);
            strip(kerb, &frames, (s, h), (s, h + ph), -1.0);
            strip(kerb, &frames, (s + pt, h), (s + pt, h + ph), 1.0);
        }
    }
    towers(&mut m, &d, lod);
    for (outline, top) in &d.halls {
        prism(m.part(HALL), outline, 0.0, *top, false);
        let (lo, hi) = outline.iter().fold(
            (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)),
            |(lo, hi), p| (lo.min(*p), hi.max(*p)),
        );
        let c = (lo + hi) / 2.0;
        m.collide(
            Vec3::new(c.x, top / 2.0, c.y),
            Vec3::new(hi.x - lo.x, *top, hi.y - lo.y),
        );
    }
    colliders(&mut m, &d);
    Some(m)
}

/// The round towers: a shaft, a cornice standing out [`CORNICE`] at its top, and a flat cap, in
/// the dam's stone; fewer sides further off.
fn towers(m: &mut Model, d: &Dam, lod: Lod) {
    let sides = match lod {
        Lod::Full => 20,
        Lod::Mid => 12,
        Lod::Far => 6,
    };
    let [out, tall] = CORNICE;
    for &[x, z, r, foot, top] in &d.towers {
        let profile = [
            (r, foot),
            (r, top - tall),
            (r * out, top - tall),
            (r * out, top),
            (0.0, top),
        ];
        lathe(m.part(d.stone), Vec2::new(x, z), &profile, sides, 0.0);
        m.collide(
            Vec3::new(x, (foot + top) / 2.0, z),
            Vec3::new(2.0 * r, top - foot, 2.0 * r),
        );
    }
}

/// The sluice gates: dark panels on the downstream face, `count` spread evenly along the crest
/// between its ends' last tenth, each `width` by `height` from `sill` up.
fn sluice_gates(m: &mut Model, d: &Dam, frames: &[(Vec2, Vec2)], [count, w, gh, sill]: [f32; 4]) {
    let gates = m.part(GATE);
    let n = count as usize;
    if n == 0 {
        return;
    }
    let total = d.length();
    let [from, to] = d.gate_chainage.unwrap_or([0.1 * total, 0.9 * total]);
    // Where along the crest each gate's centre lies, and the crest's frame there.
    let mut seg = 0;
    let mut before = 0.0;
    for k in 0..n {
        let s = from + (to - from) * (k as f32 + 0.5) / n as f32;
        while seg + 2 < frames.len() && before + (frames[seg + 1].0 - frames[seg].0).length() < s {
            before += (frames[seg + 1].0 - frames[seg].0).length();
            seg += 1;
        }
        let (a, b) = (frames[seg], frames[seg + 1]);
        let t = ((s - before) / (b.0 - a.0).length()).clamp(0.0, 1.0);
        let p = a.0.lerp(b.0, t);
        let across = a.1.lerp(b.1, t);
        let along = (b.0 - a.0).normalize();
        let (y0, y1) = (sill, sill + gh);
        // On the battered face, a little proud of it.
        let off = |y: f32| -d.reach(y).1 - 0.15;
        let corner = |u: f32, y: f32| {
            let q = p + along * u + across * off(y);
            Vec3::new(q.x, y, q.y)
        };
        let out = -across;
        face(
            gates,
            &[
                corner(-w / 2.0, y0),
                corner(w / 2.0, y0),
                corner(w / 2.0, y1),
                corner(-w / 2.0, y1),
            ],
            Vec3::new(out.x, 0.3, out.y),
        );
    }
}

/// Boxes along the crest in pieces, each spanning the piece's points: an embankment in
/// [`TIERS`] stacked tiers narrowing toward the crest, a masonry wall in two.
fn colliders(m: &mut Model, d: &Dam) {
    let frames = d.frames();
    let tiers = match d.style {
        Style::Embankment { .. } => TIERS,
        Style::Masonry { .. } => 2,
    };
    for w in frames.windows(2) {
        let len = (w[1].0 - w[0].0).length();
        let n = (len / PIECE_M).ceil().max(1.0) as usize;
        for k in 0..n {
            let a = (w[0].0.lerp(w[1].0, k as f32 / n as f32), w[0].1);
            let b = (w[0].0.lerp(w[1].0, (k + 1) as f32 / n as f32), w[1].1);
            for t in 0..tiers {
                let y0 = d.height * t as f32 / tiers as f32;
                let y1 = d.height * (t + 1) as f32 / tiers as f32;
                // The tier's top width: the body there is at least that wide all through it.
                let (up, down) = d.reach(y1);
                let pts = [
                    at(a, up, y0),
                    at(a, -down, y0),
                    at(b, up, y0),
                    at(b, -down, y0),
                ];
                let lo = pts.iter().fold(Vec3::splat(f32::MAX), |s, p| s.min(*p));
                let hi = pts.iter().fold(Vec3::splat(f32::MIN), |s, p| s.max(*p));
                let top = if t + 1 == tiers {
                    y1 + PARAPET_M[0]
                } else {
                    y1
                };
                m.collide(
                    Vec3::new((lo.x + hi.x) / 2.0, (y0 + top) / 2.0, (lo.z + hi.z) / 2.0),
                    Vec3::new(hi.x - lo.x, top - y0, hi.z - lo.z),
                );
            }
        }
    }
}

#[cfg(test)]
#[path = "dams_tests.rs"]
mod tests;
