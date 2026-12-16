//! Towers by setbacks (landmark plan D5 "tower grammar", Task 13): a stack of boxes as the
//! buildings' surveyed parts give them, hipped roofs where a block has one, the window bays
//! drawn as dark columns close up, masts and antennas as tapers, twisted glass towers as
//! square antiprisms, and memorial pools. The Empire State Building and the Waldorf-Astoria
//! that stood on its lot before it; the World Trade Center's towers, then its pools and One
//! World Trade Center (`setback_tower`).
//!
//! Model space as [`super::models`]: `+x` along the entry's yaw, `+z` to its right, `+y` up
//! from the pad.

use crate::prelude::*;
use timefly_core::landmarks::params::modern::{Cladding, SetbackTower};

use super::models::{Lod, Model};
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
/// Aluminium cladding (the World Trade Center's towers).
const ALUMINIUM: [u8; 3] = [188, 190, 192];
/// The grey dust and steel of a collapsed building's pile.
const RUBBLE: [u8; 3] = [128, 122, 112];
/// A building site's painted plywood hoarding.
const HOARDING: [u8; 3] = [168, 158, 136];
/// One World Trade Center's curtain wall: the blue-grey of its glass seen through the face. Drawn
/// with the glass finish ([`super::models::Finish::Glass`]), which mirrors the sky over it,
/// tinted by this blue, so the tower reads as bluish reflective glass, each facet a different
/// share of the sky.
const GLASS: [u8; 3] = [84, 106, 128];
/// Black granite round a memorial pool, its water, and the void at its centre.
const BLACK_GRANITE: [u8; 3] = [46, 46, 50];
const POOL_WATER: [u8; 3] = [60, 78, 92];
const POOL_VOID: [u8; 3] = [16, 18, 20];

/// The model's base lies this far (m) under its pad's ground (the shell's seat sinks it), so
/// flat things on the ground are lifted by it.
const PAD_SINK_M: f32 = super::EMBED_M as f32;
/// A memorial pool's granite parapet: its width and its height (m) over the model's base
/// (0.9 m over the plaza).
const POOL_RIM_M: (f32, f32) = (1.5, PAD_SINK_M + 0.9);
/// The pool's water sits this far (m) over the model's base, clear of the pad's ground even
/// where the grid's slopes leave it a little high, and the void a little over the water.
const POOL_WATER_M: f32 = super::models::GROUND_TOP_M;
const POOL_VOID_M: f32 = POOL_WATER_M + 0.07;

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

fn tiers(list: &[Vec<f32>]) -> Option<Vec<Tier>> {
    let out: Option<Vec<Tier>> = list
        .iter()
        .map(|v| {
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
    out
}

/// The rows, where each passes `ok`.
fn rows<const N: usize>(
    list: &[[f32; N]],
    ok: impl Fn(&[f32; N]) -> bool,
) -> Option<Vec<[f32; N]>> {
    list.iter().all(ok).then(|| list.to_vec())
}

/// A building in setbacks, or a site of several: `tiers` (each `[x0, x1, z0, z1, y0, y1]`
/// metres, and a hipped roof's height as a seventh) clad in `facade` (`limestone`,
/// `red_brick`, `aluminium`, `rubble` or `hoarding`); `bay_m` (the window bays' spacing; none, no windows)
/// and `floor_m` (the floors' height, for punched windows; without it each bay is one column
/// from the street to the top, as dark spandrels between the windows make it); `spires` (each
/// `[x, z, y0, y1, r0, r1]`); `twists` (glass towers, each `[x, z, y0, y1, side0, side1, deg0,
/// deg1]`, a square of `side0` turned `deg0` toward `+z` at `y0` to one of `side1` turned
/// `deg1` at `y1`: a prism when the turns match, an antiprism when they differ by 45°); and
/// `pools` (each `[x, z, side, void]`, a memorial pool and the square void at its centre).
pub fn setback_tower(params: &SetbackTower, lod: Lod) -> Option<Model> {
    let tiers = tiers(&params.tiers)?;
    let spires = rows(&params.spires, |s| s[3] > s[2] && s[4] > 0.0 && s[5] >= 0.0)?;
    let twists = rows(&params.twists, twist_ok)?;
    let pools = rows(&params.pools, |p| {
        p[2] > 2.0 * POOL_RIM_M.0 + p[3] && p[3] > 0.0
    })?;
    let facade = cladding_colour(params.facade, tiers.is_empty())?;
    let bay = params.bay_m;
    let floor = params.floor_m;
    if bay.is_some_and(|b| b <= 0.0) || floor.is_some_and(|f| f <= 0.0) {
        return None;
    }
    let mut m = Model::default();
    draw_tiers(&mut m, &tiers, facade, lod, bay, floor);
    if !twists.is_empty() {
        let b = m.glass_part(GLASS);
        for t in &twists {
            twist(b, t);
        }
    }
    if !spires.is_empty() {
        let b = m.part(STEEL);
        for &[x, z, y0, y1, r0, r1] in &spires {
            taper(b, Vec3::new(x, y0, z), Vec3::new(x, y1, z), r0, r1);
        }
    }
    for p in &pools {
        pool(&mut m, p);
    }
    collide(&mut m, &tiers, &spires, &twists);
    Some(m)
}

/// A twisting tower rises, has a positive section and turns by 0° or 45° from base to top.
fn twist_ok(t: &[f32; 8]) -> bool {
    let turn = (t[7] - t[6]).abs();
    t[3] > t[2] && t[4] > 0.0 && t[5] > 0.0 && (turn < 1e-3 || (turn - 45.0).abs() < 1.0)
}

/// The blocks' colour; `None` where blocks have no cladding (aluminium when there are none).
fn cladding_colour(cladding: Option<Cladding>, no_tiers: bool) -> Option<[u8; 3]> {
    match cladding {
        Some(Cladding::Limestone) => Some(LIMESTONE),
        Some(Cladding::RedBrick) => Some(RED_BRICK),
        Some(Cladding::Aluminium) => Some(ALUMINIUM),
        Some(Cladding::Rubble) => Some(RUBBLE),
        Some(Cladding::Hoarding) => Some(HOARDING),
        None if no_tiers => Some(ALUMINIUM),
        None => None,
    }
}

/// The stacked blocks: their walls and flat tops, the hipped roofs and, at full detail with a
/// bay, the windows.
fn draw_tiers(
    m: &mut Model,
    tiers: &[Tier],
    facade: [u8; 3],
    lod: Lod,
    bay: Option<f32>,
    floor: Option<f32>,
) {
    if !tiers.is_empty() {
        let b = m.part(facade);
        for t in tiers {
            // No floor: each block stands on the one below or on the pad.
            walls(b, t.lo, t.hi);
            if t.hip == 0.0 {
                block(b, Vec3::new(t.lo.x, t.hi.y - 0.01, t.lo.z), t.hi);
            }
        }
    }
    if tiers.iter().any(|t| t.hip > 0.0) {
        let b = m.part(SLATE);
        for t in tiers.iter().filter(|t| t.hip > 0.0) {
            hip_roof(b, t);
        }
    }
    if let (Lod::Full, Some(bay), false) = (lod, bay, tiers.is_empty()) {
        let b = m.part(WINDOWS);
        for t in tiers {
            windows(b, t, bay, floor);
        }
    }
}

/// The boxes the fly bounces off: each block to its roof's ridge, each spire, and four boxes up
/// each twisting tower, each the square inside the section's narrowest width.
fn collide(m: &mut Model, tiers: &[Tier], spires: &[[f32; 6]], twists: &[[f32; 8]]) {
    for t in tiers {
        let top = Vec3::new(t.hi.x, t.hi.y + t.hip, t.hi.z);
        m.collide((t.lo + top) / 2.0, top - t.lo);
    }
    for &[x, z, y0, y1, r0, _] in spires {
        m.collide(
            Vec3::new(x, (y0 + y1) / 2.0, z),
            Vec3::new(1.4 * r0, y1 - y0, 1.4 * r0),
        );
    }
    for &[x, z, y0, y1, s0, s1, _, _] in twists {
        const STEPS: usize = 4;
        for k in 0..STEPS {
            let (a, c) = (k as f32 / STEPS as f32, (k + 1) as f32 / STEPS as f32);
            let side = s0.lerp(s1, c).min(s0.lerp(s1, a)) * TWIST_COLLIDER_SHARE;
            m.collide(
                Vec3::new(x, y0 + (y1 - y0) * (a + c) / 2.0, z),
                Vec3::new(side, (y1 - y0) / STEPS as f32, side),
            );
        }
    }
}

/// The share of a twisted tower's side its colliders' squares take: inside the octagon its
/// sections pass through, whatever the turn.
const TWIST_COLLIDER_SHARE: f32 = 0.7;

/// A square of `side` centred on `(x, z)` at `y`, turned `deg` from `+x` toward `+z`, its
/// corners in order.
fn square(x: f32, z: f32, y: f32, side: f32, deg: f32) -> [Vec3; 4] {
    let r = side / std::f32::consts::SQRT_2;
    std::array::from_fn(|k| {
        let a = (deg + 45.0 + 90.0 * k as f32).to_radians();
        Vec3::new(x + r * a.cos(), y, z + r * a.sin())
    })
}

/// A twisted tower: a prism or frustum when its two squares turn alike, else a square
/// antiprism (eight triangles, four on the base's edges and four on the top's), its top
/// closed.
fn twist(b: &mut Builder, &[x, z, y0, y1, s0, s1, d0, d1]: &[f32; 8]) {
    let lo = square(x, z, y0, s0, d0);
    let hi = square(x, z, y1, s1, d1);
    let centre = Vec3::new(x, (y0 + y1) / 2.0, z);
    let out = |pts: &[Vec3]| {
        let mid = pts.iter().copied().sum::<Vec3>() / pts.len() as f32;
        Vec3::new(mid.x - centre.x, 0.0, mid.z - centre.z)
    };
    if (d1 - d0).abs() < 1e-3 {
        for k in 0..4 {
            let q = [lo[k], lo[(k + 1) % 4], hi[(k + 1) % 4], hi[k]];
            face(b, &q, out(&q));
        }
    } else {
        // Each top corner sits over the middle of a base edge: with the top turned +45° it
        // is the edge from corner k to k + 1.
        let shift = if d1 > d0 { 0 } else { 1 };
        for k in 0..4 {
            let t = hi[(k + shift) % 4];
            let up = [lo[k], lo[(k + 1) % 4], t];
            face(b, &up, out(&up));
            let down = [t, hi[(k + shift + 1) % 4], lo[(k + 1) % 4]];
            face(b, &down, out(&down));
        }
    }
    face(b, &hi, Vec3::Y);
}

/// A memorial pool `[x, z, side, void]`: its granite parapet, the water, and the dark square
/// void at its centre that the water falls into.
fn pool(m: &mut Model, &[x, z, side, void]: &[f32; 4]) {
    let (rim, rim_h) = POOL_RIM_M;
    let (h, inner) = (side / 2.0, side / 2.0 - rim);
    // Four parapet walls round the water, overlapping at the corners; the fly bounces off them.
    for (lo, hi) in [
        (Vec2::new(-h, -h), Vec2::new(h, -inner)),
        (Vec2::new(-h, inner), Vec2::new(h, h)),
        (Vec2::new(-h, -inner), Vec2::new(-inner, inner)),
        (Vec2::new(inner, -inner), Vec2::new(h, inner)),
    ] {
        let (lo, hi) = (
            Vec3::new(x + lo.x, 0.0, z + lo.y),
            Vec3::new(x + hi.x, rim_h, z + hi.y),
        );
        block(m.part(BLACK_GRANITE), lo, hi);
        m.collide((lo + hi) / 2.0, hi - lo);
    }
    let flat = |b: &mut Builder, half: f32, y: f32| {
        face(b, &square(x, z, y, 2.0 * half, 0.0), Vec3::Y);
    };
    flat(m.part(POOL_WATER), inner, POOL_WATER_M);
    flat(m.part(POOL_VOID), void / 2.0, POOL_VOID_M);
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
