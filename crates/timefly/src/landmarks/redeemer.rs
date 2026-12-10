//! A statue on a summit (landmark plan Task 27): Christ the Redeemer on Corcovado
//! (`summit_statue`).
//!
//! The terrain's grid (1′) smooths Corcovado's granite spire into a hill some 500 m lower, so
//! the model carries the peak: a heightfield on rays out from the statue, taken from GLO-30,
//! drawn up to the surveyed summit where the radar smooths the spire away, and blended out to
//! just under the drawn ground at its rim so the hill meets the land all round. Its steep faces
//! are bare granite and the rest the Tijuca forest's green. On top:
//!
//! - **The railway station** (`station`): the rack railway's terminus under the summit (1884).
//! - **The statue** (`statue`): `none`; `rising`, its pedestal built and the figure's concrete
//!   frame climbing inside its scaffold (1922–1931); or `built`, the 30 m figure in soapstone
//!   with its arms 28 m across, on its 8 m pedestal, the summit paved round it with a parapet.
//!
//! Model space as [`super::models`]: `+x` the way the figure faces (the entry's yaw, east over
//! the bay), `+z` to its right, `+y` up from sea level (the entry's fixed ground is at 0 m).
//!
//! The peak's geometry lives in its own file under `data/landmarks/sites/`, named by `site`.

use bevy::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::models::{Lod, Model, jitter, text};
use super::parts::{block, face, lathe, wire};
use crate::geometry::{Builder, oval, taper};

/// The surveyed sites, by name.
const SITES: &[(&str, &str)] = &[(
    "corcovado",
    include_str!("../../../../data/landmarks/sites/corcovado.json"),
)];

/// The granite's bare faces and the forest over the gentler slopes.
pub const GRANITE: [u8; 3] = [128, 122, 112];
pub const FOREST: [u8; 3] = [54, 84, 48];
/// The summit's paving and parapet, and the station's walls and roof.
const PAVING: [u8; 3] = [196, 190, 178];
const STATION: [u8; 3] = [206, 196, 172];
const ROOF: [u8; 3] = [146, 84, 62];
/// The figure's soapstone tiles, the pedestal's facing, and bare concrete while it rose.
pub const SOAPSTONE: [u8; 3] = [214, 214, 200];
const PEDESTAL: [u8; 3] = [184, 180, 168];
const CONCRETE: [u8; 3] = [150, 148, 140];
/// The scaffold's timber.
const SCAFFOLD: [u8; 3] = [120, 92, 60];

/// A face steeper than this rise over its run is bare rock.
const CLIFF_RISE: f32 = 1.4;
/// The pedestal's side and height (m); the figure's height and arm span.
const PEDESTAL_M: [f32; 2] = [9.5, 8.0];
const FIGURE_M: f32 = 30.0;
const SPAN_M: f32 = 28.0;
/// How much of the figure stands while it rises.
const RISING: f32 = 0.6;
/// The parapet's height and the sides of the figure's round sections.
const PARAPET_M: f32 = 1.1;
const SIDES: usize = 16;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Site {
    /// The rays out from the statue, evenly round from `+x` toward `+z`.
    rays: usize,
    /// The distances (m) along every ray, from 0 at the statue.
    dist_m: Vec<f32>,
    /// The height (m) at each distance, ray by ray.
    heights_m: Vec<Vec<f32>>,
    summit_m: f32,
    /// The station `[x0, z0, x1, z1]` and the ground under it.
    station_m: [f32; 4],
    station_y_m: f32,
}

impl Site {
    fn named(name: &str) -> Option<Self> {
        let (_, text) = SITES.iter().find(|(n, _)| *n == name)?;
        let s: Site = serde_json::from_str(text).ok()?;
        let ok = s.rays >= 8
            && s.dist_m.len() >= 3
            && s.dist_m.first() == Some(&0.0)
            && s.dist_m.windows(2).all(|w| w[1] > w[0])
            && s.heights_m.len() == s.rays
            && s.heights_m.iter().all(|r| {
                r.len() == s.dist_m.len()
                    && r[0] == s.summit_m
                    && r.windows(2).all(|w| w[1] <= w[0])
            });
        ok.then_some(s)
    }

    /// The point on ray `k` at distance index `i`.
    fn at(&self, k: usize, i: usize) -> Vec3 {
        let t = std::f32::consts::TAU * (k % self.rays) as f32 / self.rays as f32;
        let d = self.dist_m[i];
        Vec3::new(d * t.cos(), self.heights_m[k % self.rays][i], d * t.sin())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Statue {
    None,
    Rising,
    Built,
}

/// The heightfield's quads, every `step` rays: each granite where it climbs steeper than
/// [`CLIFF_RISE`], forest elsewhere; the summit's disc is left to [`summit`].
fn peak(m: &mut Model, site: &Site, step: usize, seed: u32) {
    let mut rock = Builder::default();
    let mut forest = Builder::default();
    let n = site.rays;
    for k in (0..n).step_by(step) {
        let j = k + step;
        for i in 1..site.dist_m.len() - 1 {
            let (p0, p1, q0, q1) = (
                site.at(k, i),
                site.at(j, i),
                site.at(k, i + 1),
                site.at(j, i + 1),
            );
            let rise = (p0.y + p1.y - q0.y - q1.y) / 2.0;
            let run = site.dist_m[i + 1] - site.dist_m[i];
            let out = (q1 - p0).cross(p1 - q0);
            let up = if out.y < 0.0 { -out } else { out };
            let b = if rise > CLIFF_RISE * run {
                &mut rock
            } else {
                &mut forest
            };
            face(b, &[p0, p1, q1, q0], up);
        }
    }
    // The rim's skirt straight down under the drawn ground.
    let last = site.dist_m.len() - 1;
    for k in (0..n).step_by(step) {
        let (a, c) = (site.at(k, last), site.at(k + step, last));
        let low = |p: Vec3| Vec3::new(p.x, p.y - 40.0, p.z);
        let out = Vec3::new(a.x + c.x, 0.0, a.z + c.z);
        face(&mut forest, &[a, low(a), low(c), c], out);
    }
    m.part(jitter(GRANITE, seed, 6)).append_with(&rock, |p| p);
    m.part(FOREST).append_with(&forest, |p| p);
    // Colliders: a stepped stack inside the hill, each as high as the lowest ray at its
    // inner distance.
    for i in 1..site.dist_m.len() {
        let low = |i: usize| {
            (0..n)
                .map(|k| site.heights_m[k][i])
                .fold(f32::MAX, f32::min)
        };
        let (y0, y1) = (low(i), low(i - 1));
        let half = 0.7 * site.dist_m[i];
        if y1 > y0 {
            m.collide(
                Vec3::new(0.0, (y0 + y1) / 2.0, 0.0),
                Vec3::new(2.0 * half, y1 - y0, 2.0 * half),
            );
        }
    }
}

/// The summit's disc filled flat: bare rock, or paved with a parapet round it.
fn summit(m: &mut Model, site: &Site, paved: bool) {
    let n = site.rays;
    let pts: Vec<Vec3> = (0..n).map(|k| site.at(k, 1)).collect();
    let y = site.summit_m;
    let b = m.part(if paved { PAVING } else { GRANITE });
    for k in 0..n {
        face(
            b,
            &[Vec3::new(0.0, y, 0.0), pts[(k + 1) % n], pts[k]],
            Vec3::Y,
        );
    }
    if paved {
        let b = m.part(PAVING);
        let lift = Vec3::Y * PARAPET_M / 2.0;
        for k in 0..n {
            wire(b, pts[k] + lift, pts[(k + 1) % n] + lift, 0.3);
        }
    }
}

fn station(m: &mut Model, site: &Site) {
    let [x0, z0, x1, z1] = site.station_m;
    let y = site.station_y_m;
    block(
        m.part(STATION),
        Vec3::new(x0, y - 4.0, z0),
        Vec3::new(x1, y + 5.0, z1),
    );
    block(
        m.part(ROOF),
        Vec3::new(x0 - 0.5, y + 5.0, z0 - 0.5),
        Vec3::new(x1 + 0.5, y + 6.0, z1 + 0.5),
    );
    m.collide(
        Vec3::new((x0 + x1) / 2.0, y + 1.0, (z0 + z1) / 2.0),
        Vec3::new(x1 - x0, 10.0, z1 - z0),
    );
}

/// The figure on its pedestal at `y`: the robe climbing to the shoulders, the head, the arms
/// held out across `z` with the sleeves hanging under them; only the lower part, in bare
/// concrete inside its scaffold, while it rises.
fn figure(m: &mut Model, y: f32, statue: Statue, lod: Lod) {
    let [side, tall] = PEDESTAL_M;
    let h = side / 2.0;
    block(
        m.part(PEDESTAL),
        Vec3::new(-h, y - 1.0, -h),
        Vec3::new(h, y + tall, h),
    );
    let base = y + tall;
    let s = |f: f32| base + f * FIGURE_M;
    // (radius, height) up the robe to the neck, then the head.
    let robe = [
        (3.2, s(0.0)),
        (2.9, s(0.3)),
        (2.7, s(0.55)),
        (3.0, s(0.72)),
        (2.6, s(0.8)),
        (0.9, s(0.83)),
    ];
    let sides = if lod == Lod::Far { 8 } else { SIDES };
    let stone = match statue {
        Statue::Rising => CONCRETE,
        _ => SOAPSTONE,
    };
    let b = m.part(stone);
    if statue == Statue::Rising {
        let top = s(RISING);
        let cut: Vec<(f32, f32)> = robe
            .windows(2)
            .flat_map(|w| {
                let ((r0, y0), (r1, y1)) = (w[0], w[1]);
                if y1 <= top {
                    vec![(r1, y1)]
                } else if y0 < top {
                    let t = (top - y0) / (y1 - y0);
                    vec![(r0 + (r1 - r0) * t, top)]
                } else {
                    Vec::new()
                }
            })
            .collect();
        let mut prof = vec![robe[0]];
        prof.extend(cut);
        prof.push((0.0, top));
        lathe(b, Vec2::ZERO, &prof, sides, 0.0);
        // The scaffold: four corner poles and the rings of boards round them.
        let r = 4.2;
        let sc = m.part(SCAFFOLD);
        let corners = [(-r, -r), (r, -r), (r, r), (-r, r)];
        for (x, z) in corners {
            wire(sc, Vec3::new(x, base, z), Vec3::new(x, top + 3.0, z), 0.25);
        }
        if lod == Lod::Full {
            let mut lift = base + 3.0;
            while lift < top + 3.0 {
                for k in 0..4 {
                    let (a, c) = (corners[k], corners[(k + 1) % 4]);
                    wire(
                        sc,
                        Vec3::new(a.0, lift, a.1),
                        Vec3::new(c.0, lift, c.1),
                        0.15,
                    );
                }
                lift += 3.0;
            }
        }
        m.collide(
            Vec3::new(0.0, (base + top) / 2.0, 0.0),
            Vec3::new(2.0 * r, top - base, 2.0 * r),
        );
        return;
    }
    let mut prof = robe.to_vec();
    prof.push((0.0, s(0.83)));
    lathe(b, Vec2::ZERO, &prof, sides, 0.0);
    // The head, tipped a little forward.
    oval(b, Vec3::new(0.25, s(0.93), 0.0), Vec3::new(1.5, 2.1, 1.35));
    // The arms out to the hands, and the sleeves hanging under them.
    let (shoulder, wrist) = (s(0.77), s(0.765));
    for sign in [-1.0f32, 1.0] {
        let reach = sign * SPAN_M / 2.0;
        taper(
            b,
            Vec3::new(0.0, shoulder, sign * 2.0),
            Vec3::new(0.0, wrist, reach),
            1.25,
            0.7,
        );
        if lod != Lod::Far {
            let p = |z: f32, y: f32| Vec3::new(0.0, y, z);
            let (near, far) = (sign * 2.6, sign * 8.0);
            let quad = [
                p(near, shoulder - 0.5),
                p(far, wrist - 0.6),
                p(far, wrist - 2.0),
                p(near, s(0.62)),
            ];
            face(b, &quad, Vec3::X);
            let back: Vec<Vec3> = quad.iter().rev().copied().collect();
            face(b, &back, Vec3::NEG_X);
        }
    }
    m.collide(
        Vec3::new(0.0, (base + s(1.0)) / 2.0, 0.0),
        Vec3::new(6.4, s(1.0) - base, 6.4),
    );
    m.collide(Vec3::new(0.0, shoulder, 0.0), Vec3::new(2.4, 2.4, SPAN_M));
}

/// Params: `site`, `statue` (`none`, `rising` or `built`), `station` (bool), `seed`. The
/// shell's `approach_end_m` for fixed ground is accepted and unused.
pub fn summit_statue(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let site = Site::named(text(params, "site")?)?;
    let statue = match text(params, "statue").unwrap_or("none") {
        "none" => Statue::None,
        "rising" => Statue::Rising,
        "built" => Statue::Built,
        _ => return None,
    };
    let station_on = match params.get("station") {
        None => false,
        Some(v) => v.as_bool()?,
    };
    let seed = params.get("seed").and_then(Value::as_u64).unwrap_or(0) as u32;
    let step = match lod {
        Lod::Full => 1,
        Lod::Mid => 2,
        Lod::Far => 4,
    };
    let mut m = Model::default();
    peak(&mut m, &site, step, seed);
    summit(&mut m, &site, statue == Statue::Built);
    if station_on {
        station(&mut m, &site);
    }
    if statue != Statue::None {
        figure(&mut m, site.summit_m, statue, lod);
    }
    Some(m)
}

#[cfg(test)]
#[path = "redeemer_tests.rs"]
mod tests;
