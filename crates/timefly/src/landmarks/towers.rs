//! Towers by setbacks (landmark plan D5 "tower grammar", Task 13): a stack of boxes as the
//! buildings' surveyed parts give them, hipped roofs where a block has one, the window bays
//! drawn as dark columns close up, and masts and antennas as tapers. The Empire State Building
//! and the Waldorf-Astoria that stood on its lot before it (`setback_tower`).
//!
//! Model space as [`super::models`]: `+x` along the entry's yaw, `+z` to its right, `+y` up
//! from the pad.

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::models::{Lod, Model, num, text};
use super::parts::{block, face};
use crate::geometry::{Builder, taper};

/// Indiana limestone, the Empire State Building's blond cladding.
const LIMESTONE: [u8; 3] = [214, 202, 176];
/// Red brick, sandstone and terracotta (the Waldorf-Astoria).
const RED_BRICK: [u8; 3] = [150, 78, 58];
/// The window columns: glass between aluminium spandrels, dark from outside by day.
const WINDOWS: [u8; 3] = [78, 84, 92];
/// Slate and weathered copper on a hipped roof.
const SLATE: [u8; 3] = [84, 92, 92];
/// Steel masts and antennas.
const STEEL: [u8; 3] = [196, 198, 196];

/// How far (m) the window columns stand proud of a face, so they never fight it.
const WINDOW_PROUD_M: f32 = 0.08;
/// The share of each bay the window column takes, the rest the pier between.
const WINDOW_SHARE: f32 = 0.4;
/// The window columns stop this far (m) short of a tier's top and of the street.
const WINDOW_MARGIN_M: f32 = 1.2;
/// The share of each floor a punched window takes, the rest the wall between.
const WINDOW_HEIGHT_SHARE: f32 = 0.55;

/// One block of the stack: its plan `[x0, x1] × [z0, z1]`, its walls from `y0` to `y1`, and a
/// hipped roof `hip` high on top (0 for flat).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tier {
    lo: Vec3,
    hi: Vec3,
    hip: f32,
}

fn tiers(params: &Map<String, Value>) -> Option<Vec<Tier>> {
    let list = params.get("tiers")?.as_array()?;
    let out: Option<Vec<Tier>> = list
        .iter()
        .map(|t| {
            let v: Option<Vec<f32>> = t
                .as_array()?
                .iter()
                .map(|n| n.as_f64().map(|n| n as f32))
                .collect();
            let v = v?;
            if !(v.len() == 6 || v.len() == 7) {
                return None;
            }
            let tier = Tier {
                lo: Vec3::new(v[0], v[4], v[2]),
                hi: Vec3::new(v[1], v[5], v[3]),
                hip: v.get(6).copied().unwrap_or(0.0),
            };
            (tier.lo.cmplt(tier.hi).all() && tier.hip >= 0.0).then_some(tier)
        })
        .collect();
    out.filter(|t| !t.is_empty())
}

/// A taper `[x, z, y0, y1, r0, r1]`: a mast's shaft, a pinnacle or an antenna.
fn spires(params: &Map<String, Value>) -> Option<Vec<[f32; 6]>> {
    let Some(list) = params.get("spires") else {
        return Some(Vec::new());
    };
    list.as_array()?
        .iter()
        .map(|s| {
            let v: Option<Vec<f32>> = s
                .as_array()?
                .iter()
                .map(|n| n.as_f64().map(|n| n as f32))
                .collect();
            let v = v?;
            let s: [f32; 6] = v.try_into().ok()?;
            (s[3] > s[2] && s[4] > 0.0 && s[5] >= 0.0).then_some(s)
        })
        .collect()
}

/// A building in setbacks: `tiers` (each `[x0, x1, z0, z1, y0, y1]` metres, and a hipped
/// roof's height as a seventh), `spires` (each `[x, z, y0, y1, r0, r1]`), `facade`
/// (`limestone` or `red_brick`), `bay_m` (the window bays' spacing) and `floor_m` (the floors'
/// height, for punched windows; without it each bay is one column from the street to the top,
/// as dark spandrels between the windows make it).
pub fn setback_tower(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let tiers = tiers(params)?;
    let spires = spires(params)?;
    let facade = match text(params, "facade")? {
        "limestone" => LIMESTONE,
        "red_brick" => RED_BRICK,
        _ => return None,
    };
    let bay = num(params, "bay_m")?;
    let floor = num(params, "floor_m");
    if bay <= 0.0 || floor.is_some_and(|f| f <= 0.0) {
        return None;
    }
    let mut m = Model::default();
    let b = m.part(facade);
    for t in &tiers {
        // No floor: each block stands on the one below or on the pad.
        walls(b, t.lo, t.hi);
        if t.hip == 0.0 {
            block(b, Vec3::new(t.lo.x, t.hi.y - 0.01, t.lo.z), t.hi);
        }
    }
    if tiers.iter().any(|t| t.hip > 0.0) {
        let b = m.part(SLATE);
        for t in tiers.iter().filter(|t| t.hip > 0.0) {
            hip_roof(b, t);
        }
    }
    if lod == Lod::Full {
        let b = m.part(WINDOWS);
        for t in &tiers {
            windows(b, t, bay, floor);
        }
    }
    if !spires.is_empty() {
        let b = m.part(STEEL);
        for &[x, z, y0, y1, r0, r1] in &spires {
            taper(b, Vec3::new(x, y0, z), Vec3::new(x, y1, z), r0, r1);
        }
    }
    for t in &tiers {
        let top = Vec3::new(t.hi.x, t.hi.y + t.hip, t.hi.z);
        m.collide((t.lo + top) / 2.0, top - t.lo);
    }
    for &[x, z, y0, y1, r0, _] in &spires {
        m.collide(
            Vec3::new(x, (y0 + y1) / 2.0, z),
            Vec3::new(1.4 * r0, y1 - y0, 1.4 * r0),
        );
    }
    Some(m)
}

/// A box's four walls, open at the top and the bottom.
fn walls(b: &mut Builder, lo: Vec3, hi: Vec3) {
    let c = (lo + hi) / 2.0;
    let corners = [
        Vec2::new(lo.x, lo.z),
        Vec2::new(hi.x, lo.z),
        Vec2::new(hi.x, hi.z),
        Vec2::new(lo.x, hi.z),
    ];
    for k in 0..4 {
        let (p, q) = (corners[k], corners[(k + 1) % 4]);
        let mid = (p + q) / 2.0;
        face(
            b,
            &[
                Vec3::new(p.x, lo.y, p.y),
                Vec3::new(q.x, lo.y, q.y),
                Vec3::new(q.x, hi.y, q.y),
                Vec3::new(p.x, hi.y, p.y),
            ],
            Vec3::new(mid.x - c.x, 0.0, mid.y - c.z),
        );
    }
}

/// A hipped roof over a tier: its ridge along the longer side, the ends hipped back at the
/// same pitch.
fn hip_roof(b: &mut Builder, t: &Tier) {
    let (lo, hi, y, h) = (t.lo, t.hi, t.hi.y, t.hip);
    let size = hi - lo;
    let c = (lo + hi) / 2.0;
    let half = size.x.min(size.z) / 2.0;
    // The ridge's ends.
    let (r0, r1) = if size.x >= size.z {
        (
            Vec3::new(lo.x + half, y + h, c.z),
            Vec3::new(hi.x - half, y + h, c.z),
        )
    } else {
        (
            Vec3::new(c.x, y + h, lo.z + half),
            Vec3::new(c.x, y + h, hi.z - half),
        )
    };
    let e = [
        Vec3::new(lo.x, y, lo.z),
        Vec3::new(hi.x, y, lo.z),
        Vec3::new(hi.x, y, hi.z),
        Vec3::new(lo.x, y, hi.z),
    ];
    // Each eave edge rises to the ridge's end nearer each of its corners: a slope on a long
    // side, a hipped triangle on an end.
    for k in 0..4 {
        let (p, q) = (e[k], e[(k + 1) % 4]);
        let mid = (p + q) / 2.0;
        let out = Vec3::new(mid.x - c.x, 0.0, mid.z - c.z).normalize_or_zero() + Vec3::Y;
        let nearer = |v: Vec3| {
            if (r0 - v).length_squared() <= (r1 - v).length_squared() {
                r0
            } else {
                r1
            }
        };
        let (rp, rq) = (nearer(p), nearer(q));
        if rp == rq {
            face(b, &[p, q, rp], out);
        } else {
            face(b, &[p, q, rq, rp], out);
        }
    }
}

/// A tier's windows, standing just proud of each face: a column per bay, or with `floor` a
/// window per bay and floor.
fn windows(b: &mut Builder, t: &Tier, bay: f32, floor: Option<f32>) {
    let (y0, y1) = (t.lo.y + WINDOW_MARGIN_M, t.hi.y - WINDOW_MARGIN_M);
    if y1 <= y0 {
        return;
    }
    let rows: Vec<(f32, f32)> = match floor {
        None => vec![(y0, y1)],
        Some(f) => {
            let n = ((t.hi.y - t.lo.y) / f).floor().max(1.0) as i32;
            let h = (t.hi.y - t.lo.y) / n as f32;
            (0..n)
                .map(|k| {
                    let mid = t.lo.y + (k as f32 + 0.5) * h;
                    let half = WINDOW_HEIGHT_SHARE * h / 2.0;
                    (mid - half, mid + half)
                })
                .collect()
        }
    };
    let w = WINDOW_SHARE * bay / 2.0;
    // Each face: a corner it starts from, the way it runs, its length and its outward normal.
    let faces = [
        (
            Vec3::new(t.lo.x, 0.0, t.lo.z),
            Vec3::X,
            t.hi.x - t.lo.x,
            Vec3::NEG_Z,
        ),
        (
            Vec3::new(t.lo.x, 0.0, t.hi.z),
            Vec3::X,
            t.hi.x - t.lo.x,
            Vec3::Z,
        ),
        (
            Vec3::new(t.lo.x, 0.0, t.lo.z),
            Vec3::Z,
            t.hi.z - t.lo.z,
            Vec3::NEG_X,
        ),
        (
            Vec3::new(t.hi.x, 0.0, t.lo.z),
            Vec3::Z,
            t.hi.z - t.lo.z,
            Vec3::X,
        ),
    ];
    for (start, run, len, out) in faces {
        let n = (len / bay).floor() as i32;
        if n < 1 {
            continue;
        }
        // The bays centred on the face, a pier left at each corner.
        let first = (len - (n - 1) as f32 * bay) / 2.0;
        for i in 0..n {
            let s = first + i as f32 * bay;
            let at = |d: f32, y: f32| start + run * (s + d) + out * WINDOW_PROUD_M + Vec3::Y * y;
            for &(r0, r1) in &rows {
                face(b, &[at(-w, r0), at(w, r0), at(w, r1), at(-w, r1)], out);
            }
        }
    }
}

#[cfg(test)]
#[path = "towers_tests.rs"]
mod tests;
