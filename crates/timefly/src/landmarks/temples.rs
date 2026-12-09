//! Rock-cut temples (landmark plan D5, Task 16): Abu Simbel's two temples, their façades cut
//! into a sandstone hill. The Great Temple's façade with its four seated colossi of Ramesses II
//! (one broken by an ancient earthquake, its head and torso at its feet), the Small Temple's
//! with its six standing figures, the hill itself (the cliff over the Nile, or from 1968 the
//! artificial hill over the domes on the new site), and the sand that buried them to the knees
//! by the 6th century BCE and almost to the top before it was cleared (`rock_temple`).
//!
//! The terrain grid (293 m texels) cannot hold a 33 m façade, so the hill is drawn in the model,
//! as the Statue of Liberty's island is. Model space as [`super::models`]: `+x` along the
//! cliff (the entry's yaw), the façades facing `-z` or `+z` (`face`), `+y` up from the pad;
//! `z = 0` is the cliff's foot.

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::models::{Lod, Model, num, text};
use super::parts::{block, face};
use crate::geometry::{Builder, taper};

/// Nubian sandstone, the hill and the carving.
const SANDSTONE: [u8; 3] = [176, 128, 88];
/// The figures, a paler bed of the same stone.
const CARVED: [u8; 3] = [196, 152, 108];
/// Drifted sand.
const SAND: [u8; 3] = [212, 176, 122];
/// A doorway's shadow.
const SHADOW: [u8; 3] = [48, 38, 30];

/// How far (m) in front of the cliff the façade's figures sit.
const TERRACE_M: f32 = 9.0;
/// Each seated colossus's footprint (m): across, and front to back.
const COLOSSUS_W: f32 = 7.0;
const COLOSSUS_D: f32 = 9.0;
/// A standing figure's width (m) and depth (m) at the Small Temple, per metre of height.
const STANDING_W: f32 = 0.28;
const STANDING_D: f32 = 0.22;
/// Sand slopes from the façade at this run per unit of rise.
const SAND_RUN: f32 = 2.5;
/// The hill's sides fall over this share of its length at each end.
const HILL_RAMP: f32 = 0.22;
/// How far the saddle between the temples dips (a share of the hill's height) and how wide it
/// is (a share of the temples' spacing).
const SADDLE: f32 = 0.45;
const SADDLE_WIDTH: f32 = 0.25;

struct Temple {
    /// Where along the cliff the façade's middle stands, its width and height.
    x: f32,
    width: f32,
    height: f32,
}

struct Site {
    /// The hill: its length along the cliff, its depth back from the foot, its height at the
    /// cliff's edge.
    hill: Vec3,
    great: Temple,
    colossus_h: f32,
    /// Which colossus (from `-x`) lost its head and torso, if any.
    broken: Option<usize>,
    small: Temple,
    /// How far (m) in front of the Great Temple's façade the Small Temple's stands: the cliff
    /// swings forward between them.
    small_out: f32,
    figures: u32,
    sand: f32,
    /// `-1` where the façades face `-z`, `+1` for `+z`.
    facing: f32,
}

fn floats(params: &Map<String, Value>, key: &str) -> Option<Vec<f32>> {
    params
        .get(key)?
        .as_array()?
        .iter()
        .map(|v| v.as_f64().map(|x| x as f32))
        .collect()
}

fn temple(params: &Map<String, Value>, key: &str) -> Option<Temple> {
    let [x, width, height] = floats(params, key)?.try_into().ok()?;
    (width > 0.0 && height > 0.0 && x.is_finite()).then_some(Temple { x, width, height })
}

impl Site {
    fn from_params(params: &Map<String, Value>) -> Option<Site> {
        let [hl, hd, hh] = floats(params, "hill_m")?.try_into().ok()?;
        let site = Site {
            hill: Vec3::new(hl, hh, hd),
            great: temple(params, "great_m")?,
            colossus_h: num(params, "colossus_m")?,
            broken: params
                .get("broken")
                .map(|v| v.as_u64().map(|i| i as usize))
                .unwrap_or(Some(usize::MAX))
                .filter(|&i| i < 4 || i == usize::MAX)
                .map(|i| (i < 4).then_some(i))?,
            small: temple(params, "small_m")?,
            small_out: num(params, "small_out_m").unwrap_or(0.0),
            figures: params.get("figures").and_then(Value::as_u64)? as u32,
            sand: num(params, "sand_m").unwrap_or(0.0),
            facing: match text(params, "face")? {
                "left" => -1.0,
                "right" => 1.0,
                _ => return None,
            },
        };
        let inside = |t: &Temple| t.x.abs() + t.width / 2.0 <= hl / 2.0 * (1.0 - HILL_RAMP);
        let valid = [hl, hd, hh, site.colossus_h]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0)
            && site.small_out.is_finite()
            && site.small_out >= 0.0
            && site.small_out < hd
            && site.sand >= 0.0
            && site.sand.is_finite()
            && site.great.height < hh
            && site.small.height < hh
            && site.colossus_h < site.great.height
            && inside(&site.great)
            && inside(&site.small)
            && (2..=8).contains(&site.figures);
        valid.then_some(site)
    }

    /// The hill's height at `x` along the cliff and `back` metres behind its foot: highest at
    /// the cliff's edge, falling away behind and at both ends.
    fn hill_at(&self, x: f32, back: f32) -> f32 {
        let half = self.hill.x / 2.0;
        let ramp = HILL_RAMP * self.hill.x;
        let t = ((half - x.abs()) / ramp).clamp(0.0, 1.0);
        let along = t * t * (3.0 - 2.0 * t);
        let u = (back / self.hill.z).clamp(0.0, 1.0);
        // A saddle between the two temples' hills (Meha and Ibshek, and their concrete domes).
        let span = (self.small.x - self.great.x).abs().max(1.0);
        let d = (x - (self.great.x + self.small.x) / 2.0) / (SADDLE_WIDTH * span);
        let saddle = 1.0 - SADDLE * (-d * d).exp();
        self.hill.y * along * saddle * (1.0 - u * u)
    }

    /// Where the cliff's foot runs (site `z`) at `x` along it: flush with the Great Temple's
    /// façade across its whole width, swinging forward between the two façades, flush with the
    /// Small Temple's across its width. Starting the swing at the façades' inner edges keeps the
    /// cliff face from standing in front of either.
    fn front(&self, x: f32) -> f32 {
        let dir = (self.small.x - self.great.x).signum();
        let a = self.great.x + dir * self.great.width / 2.0;
        let b = self.small.x - dir * self.small.width / 2.0;
        let span = b - a;
        if span * dir < 1e-3 {
            return if (x - self.great.x) * dir > (self.small.x - self.great.x) * dir / 2.0 {
                self.small_out
            } else {
                0.0
            };
        }
        let t = ((x - a) / span).clamp(0.0, 1.0);
        self.small_out * t * t * (3.0 - 2.0 * t)
    }
}

/// A rock-cut temple site from its parameters ([module docs](self)).
pub fn rock_temple(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let site = Site::from_params(params)?;
    let f = site.facing;
    // Model space from site space: `z` positive in front of the cliff, the way the façades face.
    let to = move |p: Vec3| Vec3::new(p.x, p.y, p.z * f);
    let mut m = Model::default();
    hill(&mut m, &site, lod, &to);
    great_temple(&mut m, &site, lod, &to);
    small_temple(&mut m, &site, lod, &to);
    if site.sand > 0.0 {
        sand(&mut m, &site, &to);
    }
    Some(m)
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

/// The hill: a height field behind the cliff's foot and the cliff face itself.
fn hill(m: &mut Model, site: &Site, lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
    let step = match lod {
        Lod::Full => 6.0,
        Lod::Mid => 12.0,
        Lod::Far => 30.0,
    };
    let (half, depth) = (site.hill.x / 2.0, site.hill.z);
    let nx = (site.hill.x / step).ceil().max(2.0) as usize;
    let nz = (depth / step).ceil().max(2.0) as usize;
    let at = |i: usize, k: usize| {
        let x = -half + site.hill.x * i as f32 / nx as f32;
        // Behind the foot is `-z` in site space.
        let back = depth * k as f32 / nz as f32;
        Vec3::new(x, site.hill_at(x, back), site.front(x) - back)
    };
    let b = m.smooth_part(SANDSTONE);
    for i in 0..nx {
        for k in 0..nz {
            let q = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
            for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                face(b, &t.map(to), to(Vec3::Y) - to(Vec3::ZERO));
            }
        }
    }
    // The cliff face along the foot, from the ground to the hill's edge.
    let b = m.part(SANDSTONE);
    for i in 0..nx {
        let (p, q) = (at(i, 0), at(i + 1, 0));
        if p.y <= 0.0 && q.y <= 0.0 {
            continue;
        }
        let quad = [p.with_y(0.0), q.with_y(0.0), q, p];
        face(b, &quad.map(to), to(Vec3::Z) - to(Vec3::ZERO));
    }
    // Colliders: steps of the hill's mass, 30 m along, its height at the edge, half its depth.
    let n = (site.hill.x / 30.0).ceil() as usize;
    for i in 0..n {
        let x0 = -half + site.hill.x * i as f32 / n as f32;
        let x1 = -half + site.hill.x * (i + 1) as f32 / n as f32;
        let mid = (x0 + x1) / 2.0;
        let h = site.hill_at(mid, depth * 0.25);
        let z = site.front(mid);
        if h > 1.0 {
            collide(
                m,
                Vec3::new(x0, 0.0, z - depth * 0.5),
                Vec3::new(x1, h, z),
                to,
            );
        }
    }
}

/// The Great Temple: its façade standing proud of the cliff, the doorway, and the four seated
/// colossi on their terrace.
fn great_temple(m: &mut Model, site: &Site, lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
    let t = &site.great;
    let (x0, x1) = (t.x - t.width / 2.0, t.x + t.width / 2.0);
    // The façade, battered like a pylon, cut back into the hill. It keeps the hill's tone so
    // the paler colossi read against it: their fronts share its normal, so under flat shading
    // only a difference in colour sets them apart.
    site_block(
        m.part(SANDSTONE),
        Vec3::new(x0, 0.0, -2.0),
        Vec3::new(x1, t.height, 1.0),
        to,
    );
    collide(
        m,
        Vec3::new(x0, 0.0, -2.0),
        Vec3::new(x1, t.height, 1.0),
        to,
    );
    // The terrace the colossi sit on.
    let deep = TERRACE_M + COLOSSUS_D;
    site_block(
        m.part(CARVED),
        Vec3::new(x0 - 2.0, 0.0, 1.0),
        Vec3::new(x1 + 2.0, 1.2, deep),
        to,
    );
    // The doorway between the inner pair.
    let door = Vec2::new(4.0, 0.4 * site.colossus_h);
    site_block(
        m.part(SHADOW),
        Vec3::new(t.x - door.x / 2.0, 1.2, 1.0),
        Vec3::new(t.x + door.x / 2.0, 1.2 + door.y, 1.05),
        to,
    );
    let h = site.colossus_h;
    let pitch = t.width / 4.0;
    for k in 0..4 {
        let cx = x0 + pitch * (k as f32 + 0.5);
        let z0 = 1.0 + TERRACE_M - COLOSSUS_D * 0.4;
        colossus(m, cx, z0, h, site.broken == Some(k), lod, to);
    }
}

/// A seated colossus centred across at `cx`, its throne's back at `z0`, `h` tall: the throne
/// and legs, the torso, the head in its nemes, the double crown. A broken one keeps its throne
/// and legs, its head and torso lying at its feet.
fn colossus(
    m: &mut Model,
    cx: f32,
    z0: f32,
    h: f32,
    broken: bool,
    lod: Lod,
    to: &dyn Fn(Vec3) -> Vec3,
) {
    let s = h / 20.0;
    let w = COLOSSUS_W * s;
    let base = 1.2;
    let b = m.part(CARVED);
    // Throne and lap.
    site_block(
        b,
        Vec3::new(cx - w / 2.0, base, z0),
        Vec3::new(cx + w / 2.0, base + 8.5 * s, z0 + 5.0 * s),
        to,
    );
    // Shins and feet, out in front.
    site_block(
        b,
        Vec3::new(cx - w * 0.4, base, z0 + 5.0 * s),
        Vec3::new(cx + w * 0.4, base + 7.0 * s, z0 + COLOSSUS_D * s),
        to,
    );
    collide(
        m,
        Vec3::new(cx - w / 2.0, base, z0),
        Vec3::new(cx + w / 2.0, base + 8.5 * s, z0 + COLOSSUS_D * s),
        to,
    );
    let torso = (
        Vec3::new(cx - w * 0.38, base + 8.5 * s, z0),
        Vec3::new(cx + w * 0.38, base + 14.5 * s, z0 + 3.4 * s),
    );
    let head = (
        Vec3::new(cx - w * 0.3, base + 14.5 * s, z0 + 0.2 * s),
        Vec3::new(cx + w * 0.3, base + 17.5 * s, z0 + 3.4 * s),
    );
    if broken {
        // Fallen forward to lie before the feet.
        let z = z0 + COLOSSUS_D * s + 1.0;
        let b = m.part(CARVED);
        site_block(
            b,
            Vec3::new(cx - w * 0.4, base, z),
            Vec3::new(cx + w * 0.4, base + 3.4 * s, z + 6.0 * s),
            to,
        );
        site_block(
            b,
            Vec3::new(cx - w * 0.3, base, z + 6.5 * s),
            Vec3::new(cx + w * 0.3, base + 3.2 * s, z + 9.5 * s),
            to,
        );
        return;
    }
    let b = m.part(CARVED);
    site_block(b, torso.0, torso.1, to);
    site_block(b, head.0, head.1, to);
    if lod != Lod::Far {
        // The nemes' lappets falling to the chest, and the double crown.
        for side in [-1.0, 1.0] {
            let x = cx + side * w * 0.34;
            site_block(
                b,
                Vec3::new(x - 0.5 * s, base + 11.5 * s, z0 + 1.0 * s),
                Vec3::new(x + 0.5 * s, base + 15.0 * s, z0 + 3.6 * s),
                to,
            );
        }
        let crown = to(Vec3::new(cx, base + 17.5 * s, z0 + 1.8 * s));
        let tip = to(Vec3::new(cx, base + h - 1.2, z0 + 1.8 * s));
        taper(m.part(CARVED), crown, tip, 1.6 * s, 0.9 * s);
    }
    collide(
        m,
        torso.0,
        Vec3::new(head.1.x, base + h - 1.2, head.1.z),
        to,
    );
}

/// The Small Temple: its façade and the six standing figures, three each side of the door.
fn small_temple(m: &mut Model, site: &Site, lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
    let out = site.small_out;
    let shifted = move |p: Vec3| to(p + Vec3::new(0.0, 0.0, out));
    let to: &dyn Fn(Vec3) -> Vec3 = &shifted;
    let t = &site.small;
    let (x0, x1) = (t.x - t.width / 2.0, t.x + t.width / 2.0);
    site_block(
        m.part(CARVED),
        Vec3::new(x0, 0.0, -2.0),
        Vec3::new(x1, t.height, 0.8),
        to,
    );
    collide(
        m,
        Vec3::new(x0, 0.0, -2.0),
        Vec3::new(x1, t.height, 0.8),
        to,
    );
    let door = 3.0;
    site_block(
        m.part(SHADOW),
        Vec3::new(t.x - door / 2.0, 0.0, 0.8),
        Vec3::new(t.x + door / 2.0, 0.45 * t.height, 0.85),
        to,
    );
    let h = (t.height - 1.5).min(10.5);
    let n = site.figures as usize;
    let half = n / 2;
    // Figures in two groups either side of the door, between buttresses.
    let span = (t.width - door) / 2.0;
    let b = m.part(CARVED);
    for k in 0..n {
        let (side, j) = if k < half { (-1.0, k) } else { (1.0, k - half) };
        let cx = t.x + side * (door / 2.0 + span * (j as f32 + 0.5) / half.max(1) as f32);
        let (w, d) = (STANDING_W * h, STANDING_D * h);
        site_block(
            b,
            Vec3::new(cx - w / 2.0, 0.0, 0.8),
            Vec3::new(cx + w / 2.0, 0.82 * h, 0.8 + d),
            to,
        );
        if lod != Lod::Far {
            site_block(
                b,
                Vec3::new(cx - w * 0.32, 0.82 * h, 0.8),
                Vec3::new(cx + w * 0.32, h, 0.8 + d * 0.9),
                to,
            );
        }
    }
}

/// The sand drifted against the cliff: a ramp before each façade from its depth there down to
/// the ground, a little wider than the façade. It never reached the Small Temple's top.
fn sand(m: &mut Model, site: &Site, to: &dyn Fn(Vec3) -> Vec3) {
    let small = site.sand.min(0.5 * site.small.height);
    for (t, s, out) in [
        (&site.great, site.sand, 0.0),
        (&site.small, small, site.small_out),
    ] {
        let run = SAND_RUN * s + TERRACE_M;
        let (lo, hi) = (t.x - 0.75 * t.width, t.x + 0.75 * t.width);
        let p = |x: f32, y: f32, z: f32| to(Vec3::new(x, y, z + out));
        let n = |v: Vec3| to(v) - to(Vec3::ZERO);
        let b = m.smooth_part(SAND);
        face(
            b,
            &[
                p(lo, s, -1.0),
                p(hi, s, -1.0),
                p(hi, 0.0, run),
                p(lo, 0.0, run),
            ],
            n(Vec3::new(0.0, 1.0, 0.4)),
        );
        face(
            b,
            &[p(lo, 0.0, -1.0), p(lo, s, -1.0), p(lo, 0.0, run)],
            n(Vec3::NEG_X),
        );
        face(
            b,
            &[p(hi, 0.0, -1.0), p(hi, s, -1.0), p(hi, 0.0, run)],
            n(Vec3::X),
        );
        // The fly lands on it rather than in it: two steps of the ramp.
        let shift = Vec3::new(0.0, 0.0, out);
        collide(
            m,
            Vec3::new(lo, 0.0, -1.0) + shift,
            Vec3::new(hi, s * 0.75, run * 0.25) + shift,
            to,
        );
        collide(
            m,
            Vec3::new(lo, 0.0, run * 0.25) + shift,
            Vec3::new(hi, s * 0.4, run * 0.6) + shift,
            to,
        );
    }
}

#[cfg(test)]
#[path = "temples_tests.rs"]
mod tests;
