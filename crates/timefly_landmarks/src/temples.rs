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

use crate::prelude::*;
use timefly_core::landmarks::params::monuments::{Facing, RockTemple};

use super::abu_simbel::{self, DOOR_M, FLOOR_M, ROCK};
use super::beckon::WayIn;
use super::interiors::wall;
use super::models::{Lod, Model};
use super::parts::{block, face};
use super::ramesses::Statue;
use crate::geometry::Builder;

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

fn temple([x, width, height]: [f32; 3]) -> Option<Temple> {
    (width > 0.0 && height > 0.0 && x.is_finite()).then_some(Temple { x, width, height })
}

impl Site {
    fn from_params(params: &RockTemple) -> Option<Site> {
        let [hl, hd, hh] = params.hill_m;
        let site = Site {
            hill: Vec3::new(hl, hh, hd),
            great: temple(params.great_m)?,
            colossus_h: params.colossus_m,
            broken: match params.broken {
                None => None,
                Some(i) if i < 4 => Some(i as usize),
                Some(_) => return None,
            },
            small: temple(params.small_m)?,
            small_out: params.small_out_m,
            figures: params.figures,
            sand: params.sand_m,
            facing: match params.face {
                Facing::Left => -1.0,
                Facing::Right => 1.0,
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

    /// Whether the fly may go into the Great Temple: near enough to draw its rooms, and with no
    /// sand over its door.
    fn open(&self, lod: Lod) -> bool {
        lod != Lod::Far && self.sand == 0.0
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
pub fn rock_temple(params: &RockTemple, lod: Lod) -> Option<Model> {
    let site = Site::from_params(params)?;
    let f = site.facing;
    // Model space from site space: `z` positive in front of the cliff, the way the façades face.
    let to = move |p: Vec3| Vec3::new(p.x, p.y, p.z * f);
    let mut m = Model::default();
    hill(&mut m, &site, lod, &to);
    great_temple(&mut m, &site, lod, &to);
    if site.open(lod) {
        rooms(&mut m, &site, lod);
    }
    small_temple(&mut m, &site, lod, &to);
    if site.sand > 0.0 {
        sand(&mut m, &site, &to);
    }
    Some(m)
}

/// The Great Temple's rooms, and where the eye beckons to them: before the terrace, clear of the
/// colossi either side of the door.
fn rooms(m: &mut Model, site: &Site, lod: Lod) {
    let mut within = abu_simbel::rooms_within(lod);
    within.ways_in = vec![WayIn {
        at: Vec2::new(0.0, TERRACE_M + COLOSSUS_D),
        inward: Vec2::NEG_Y,
        y: [FLOOR_M, FLOOR_M + DOOR_M[1]],
    }];
    let turn = if site.facing > 0.0 {
        0.0
    } else {
        std::f32::consts::PI
    };
    m.extend_placed(within, Vec2::new(site.great.x, 0.0), turn);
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
        // Behind the façade it starts over the rooms, so that it never bars their door.
        let within = site.open(lod) && (0.5 * (p.x + q.x) - site.great.x).abs() < ROCK[1].x;
        let foot = if within { ROCK[1].y } else { 0.0 };
        let quad = [p.with_y(foot), q.with_y(foot), q, p];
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
        if h <= 1.0 {
            continue;
        }
        let mut put = |x0: f32, x1: f32, y: f32| {
            if x1 > x0 {
                collide(
                    m,
                    Vec3::new(x0, y, z - depth * 0.5),
                    Vec3::new(x1, h, z),
                    to,
                );
            }
        };
        let [r0, r1] = ROCK.map(|c| site.great.x + c.x);
        if site.open(lod) && x0 < r1 && x1 > r0 {
            // Round the rock the rooms are cut in, and over it.
            put(x0, r0, 0.0);
            put(x0.max(r0), x1.min(r1), ROCK[1].y);
            put(r1, x1, 0.0);
        } else {
            put(x0, x1, 0.0);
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
    let [door_w, door_h] = DOOR_M;
    let doorway = [t.x - door_w / 2.0, t.x + door_w / 2.0, FLOOR_M + door_h];
    let doorways = [doorway];
    let (z0, z1) = (-2.0 * site.facing, site.facing);
    wall(
        m,
        SANDSTONE,
        true,
        [x0, x1],
        [z0.min(z1), z0.max(z1)],
        [0.0, t.height],
        if site.open(lod) { &doorways } else { &[] },
    );
    // The terrace the colossi sit on.
    let deep = TERRACE_M + COLOSSUS_D;
    site_block(
        m.part(CARVED),
        Vec3::new(x0 - 2.0, 0.0, 1.0),
        Vec3::new(x1 + 2.0, 1.2, deep),
        to,
    );
    // The doorway between the inner pair: the terrace runs in under it, or, from afar and while
    // the sand lies over it, only its shadow.
    let (y, z, colour) = if site.open(lod) {
        ([0.0, FLOOR_M], [-2.0, 1.0], CARVED)
    } else {
        ([FLOOR_M, doorway[2]], [1.0, 1.05], SHADOW)
    };
    let sill = [
        Vec3::new(doorway[0], y[0], z[0]),
        Vec3::new(doorway[1], y[1], z[1]),
    ];
    site_block(m.part(colour), sill[0], sill[1], to);
    if site.open(lod) {
        collide(m, sill[0], sill[1], to);
    }
    let h = site.colossus_h;
    // The inner pair stand clear of the doorway, the outer pair half a throne beyond them.
    for (k, out) in [-14.6, -6.1, 6.1, 14.6].into_iter().enumerate() {
        let cx = t.x + out * t.width / 38.0;
        colossus(m, cx, h, site.broken == Some(k), lod, to);
    }
}

/// A seated colossus centred across at `cx`, its back to the façade, `h` tall, in blocks from
/// afar. A broken one keeps its throne and legs, its head and shoulders lying at its feet.
fn colossus(m: &mut Model, cx: f32, h: f32, broken: bool, lod: Lod, to: &dyn Fn(Vec3) -> Vec3) {
    let s = h / 20.0;
    let w = COLOSSUS_W * s;
    let (base, z0) = (FLOOR_M, 1.0);
    let boxes = [
        // Throne and lap; the torso; the head and its crown.
        ([0.5, 0.0, 0.0], [8.5, COLOSSUS_D]),
        ([0.38, 8.5, 0.0], [14.5, 3.4]),
        ([0.3, 14.5, 0.2], [18.8, 3.4]),
    ];
    for ([half, y0, back], [y1, front]) in &boxes[..if broken { 1 } else { 3 }] {
        let lo = Vec3::new(cx - w * half, base + y0 * s, z0 + back * s);
        let hi = Vec3::new(cx + w * half, base + y1 * s, z0 + front * s);
        collide(m, lo, hi, to);
        if lod == Lod::Far {
            site_block(m.part(CARVED), lo, hi, to);
        }
    }
    // Fallen forward and to one side, before its neighbour.
    let lies = Vec3::new(-0.8, 0.0, 0.6);
    let head = Vec3::new(cx - 0.5, base, z0 + COLOSSUS_D * s + 1.5);
    if broken {
        let mid = head + lies * 4.0 * s;
        let half = Vec3::new(4.0, 0.0, 3.0) * s;
        let (lo, hi) = (mid - half, mid + half + Vec3::Y * 3.4 * s);
        collide(m, lo, hi, to);
        if lod == Lod::Far {
            site_block(m.part(CARVED), lo, hi, to);
        }
    }
    if lod == Lod::Far {
        return;
    }
    let way = |v: Vec3| to(v) - to(Vec3::ZERO);
    let scale = 0.95 * s;
    let up = [Vec3::Y, way(Vec3::Z)];
    let foot = to(Vec3::new(cx, base, z0));
    if broken {
        Statue::Broken.place(m, CARVED, foot, up, scale, lod);
        // Its carving starts at the breast, 11 m up the whole figure.
        let at = to(head - lies * 11.0 * scale - Vec3::Y * 0.4 * s);
        Statue::Fallen.place(m, CARVED, at, [way(lies), Vec3::Y], scale, lod);
    } else {
        Statue::Enthroned.place(m, CARVED, foot, up, scale, lod);
    }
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
