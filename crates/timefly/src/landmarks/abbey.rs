//! Abbey mounts (landmark plan D5 "Religious", Task 19): Mont-Saint-Michel's granite rock
//! rising out of the bay, its abbey's halls, church and spire standing on the summit and its
//! flanks, the village's houses stepping down the slope inside the ramparts, and the woods on
//! its north side (`abbey_mount`).
//!
//! Model space as [`super::models`]: `+x` north and `+z` east for an entry at yaw 0, `+y` up
//! from the bay's water (the entry's fixed ground height).
//!
//! The rock is a field of heights about its summit: flat over the summit's plateau, then
//! falling to its foot at the surveyed shore along every bearing, so its flanks steepen where
//! the shore comes close (the west and north) and the long south-east slope holds the village.
//! Every building stands on it: its walls reach down to the lowest ground under it, so the
//! abbey's halls rise sheer from the rock on its steep sides. The abbey's buildings are given
//! with their heights above the water (`blocks`), the houses with their storeys over the
//! ground they stand on.

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::models::{Lod, Model, jitter, num, text};
use super::parts::{block, face, prism};

/// The granite of the rock's bare faces.
const ROCK: [u8; 3] = [124, 118, 106];
/// Grass on the gentler slopes, and the woods on the north side.
const GRASS: [u8; 3] = [104, 122, 72];
const WOODS: [u8; 3] = [62, 88, 52];
/// The abbey's and ramparts' granite, dressed.
const ASHLAR: [u8; 3] = [158, 150, 134];
/// The ramparts' walkways and the terraces' paving.
const PAVING: [u8; 3] = [140, 134, 122];
/// Slate, and the lead and copper-sheathed spire.
const SLATE: [u8; 3] = [70, 74, 82];
const LEAD: [u8; 3] = [96, 100, 104];
/// Frémiet's gilded Saint Michael.
const GILT: [u8; 3] = [214, 172, 64];
/// The houses' walls: granite, rendered and timber-framed fronts.
const HOUSE_WALLS: [[u8; 3]; 3] = [[150, 142, 128], [176, 166, 148], [168, 150, 124]];

/// How far (m) every wall and the rock's skirt reach below the water.
const FOOTING_M: f32 = 1.5;
/// A storey's height (m) in the village.
const STOREY_M: f32 = 3.0;
/// The ramparts' thickness (m), how far their walkway stands over the ground behind them at
/// least (m), and the merlons' spacing (m).
const WALL_THICK_M: f32 = 2.8;
const WALL_OVER_M: f32 = 5.0;
const MERLON_STEP_M: f32 = 2.6;
/// The towers stand this far (m) over the walls.
const TOWER_OVER_M: f32 = 3.5;
/// Slopes steeper than this (the normal's `y`) show bare rock.
const STEEP: f32 = 0.74;
/// The woods cling to slopes up to this steep.
const WOODED_STEEP: f32 = 0.42;
/// The rock's colliders are columns on a grid this fine (m), ramparts pieces at most this
/// long (m).
const ROCK_CELL_M: f32 = 24.0;
const WALL_PIECE_M: f32 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Roof {
    Gable,
    Hip,
    Flat,
    Pyramid,
    /// An octagonal spire.
    Spire,
    /// A gilded statue on its spire's tip.
    Statue,
}

/// One of the abbey's buildings: its centre, size along and across `yaw` (degrees from `+x`
/// toward `+z`), its eaves and its roof's top (m above the water), its roof, and flying
/// buttresses along its two long sides.
#[derive(Clone, Copy, Debug)]
struct Block {
    at: Vec2,
    size: Vec2,
    yaw: f32,
    eaves: f32,
    top: f32,
    roof: Roof,
    buttresses: usize,
}

impl Block {
    fn axes(&self) -> (Vec2, Vec2) {
        let (s, c) = self.yaw.to_radians().sin_cos();
        (Vec2::new(c, s), Vec2::new(-s, c))
    }

    /// Its corners, anticlockwise in `(x, z)`.
    fn corners(&self) -> [Vec2; 4] {
        let (u, v) = self.axes();
        let (a, b) = (u * self.size.x / 2.0, v * self.size.y / 2.0);
        [
            self.at - a - b,
            self.at + a - b,
            self.at + a + b,
            self.at - a + b,
        ]
    }
}

struct Rock {
    summit: Vec2,
    top: f32,
    plateau: f32,
    power: f32,
    foot: f32,
}

struct Mount {
    island: Vec<Vec2>,
    woods: Vec<Vec<Vec2>>,
    rock: Rock,
    walls: Vec<Vec<Vec2>>,
    wall_top: f32,
    towers: Vec<[f32; 3]>,
    houses: Vec<[f32; 6]>,
    blocks: Vec<Block>,
    seed: u32,
}

fn points(v: &Value) -> Option<Vec<Vec2>> {
    v.as_array()?
        .iter()
        .map(|p| match p.as_array()?.as_slice() {
            [x, z] => Some(Vec2::new(x.as_f64()? as f32, z.as_f64()? as f32)),
            _ => None,
        })
        .collect()
}

fn lines(params: &Map<String, Value>, key: &str) -> Option<Vec<Vec<Vec2>>> {
    match params.get(key) {
        None => Some(Vec::new()),
        Some(v) => v.as_array()?.iter().map(points).collect(),
    }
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

fn blocks(params: &Map<String, Value>) -> Option<Vec<Block>> {
    let Some(v) = params.get("blocks") else {
        return Some(Vec::new());
    };
    v.as_array()?
        .iter()
        .map(|b| {
            let b = b.as_object()?;
            let pair = |k: &str| -> Option<Vec2> {
                match b.get(k)?.as_array()?.as_slice() {
                    [x, y] => Some(Vec2::new(x.as_f64()? as f32, y.as_f64()? as f32)),
                    _ => None,
                }
            };
            let roof = match text(b, "roof")? {
                "gable" => Roof::Gable,
                "hip" => Roof::Hip,
                "flat" => Roof::Flat,
                "pyramid" => Roof::Pyramid,
                "spire" => Roof::Spire,
                "statue" => Roof::Statue,
                _ => return None,
            };
            let block = Block {
                at: pair("at_m")?,
                size: pair("size_m")?,
                yaw: num(b, "yaw_deg").unwrap_or(0.0),
                eaves: num(b, "eaves_m")?,
                top: num(b, "top_m")?,
                roof,
                buttresses: num(b, "buttresses").unwrap_or(0.0) as usize,
            };
            let ok = block.size.min_element() > 0.0
                && block.at.is_finite()
                && block.top >= block.eaves
                && (block.roof != Roof::Flat || block.top == block.eaves)
                && block.buttresses <= 12;
            ok.then_some(block)
        })
        .collect()
}

/// Twice the signed area.
fn area2(p: &[Vec2]) -> f32 {
    (0..p.len())
        .map(|i| p[i].perp_dot(p[(i + 1) % p.len()]))
        .sum()
}

fn inside(poly: &[Vec2], p: Vec2) -> bool {
    let mut inside = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            inside = !inside;
        }
    }
    inside
}

impl Mount {
    fn from_params(params: &Map<String, Value>) -> Option<Mount> {
        let island = points(params.get("island_m")?)?;
        let rock = match params.get("rock_m")?.as_array()?.as_slice() {
            [x, z, top, plateau, power, foot] => Rock {
                summit: Vec2::new(x.as_f64()? as f32, z.as_f64()? as f32),
                top: top.as_f64()? as f32,
                plateau: plateau.as_f64()? as f32,
                power: power.as_f64()? as f32,
                foot: foot.as_f64()? as f32,
            },
            _ => return None,
        };
        let m = Mount {
            woods: lines(params, "woods_m")?,
            walls: lines(params, "walls_m")?,
            wall_top: num(params, "wall_top_m").unwrap_or(0.0),
            towers: rows::<3>(params, "towers_m")?,
            houses: rows::<6>(params, "houses_m")?,
            blocks: blocks(params)?,
            seed: num(params, "seed").unwrap_or(0.0) as u32,
            island,
            rock,
        };
        let r = &m.rock;
        let ok = m.island.len() >= 3
            && m.island.iter().all(|p| p.is_finite())
            && inside(&m.island, r.summit)
            && r.top > r.foot
            && r.foot >= 0.0
            && r.plateau >= 0.0
            && (0.5..=4.0).contains(&r.power)
            && m.woods.iter().all(|w| w.len() >= 3)
            && m.walls.iter().all(|w| w.len() >= 2)
            && m.towers.iter().all(|t| t[2] > 0.0)
            && m.houses
                .iter()
                .all(|h| h[2] > 0.0 && h[3] > 0.0 && h[5] >= 1.0)
            && m.blocks.iter().all(|b| inside(&m.island, b.at));
        ok.then_some(m)
    }

    /// How far (m) the shore lies from the summit along `dir`.
    fn reach(&self, dir: Vec2) -> f32 {
        let o = self.rock.summit;
        let mut best: f32 = 0.0;
        for i in 0..self.island.len() {
            let (a, b) = (self.island[i], self.island[(i + 1) % self.island.len()]);
            let e = b - a;
            let den = dir.perp_dot(e);
            if den.abs() < 1e-9 {
                continue;
            }
            let t = (a - o).perp_dot(e) / den;
            let s = (a - o).perp_dot(dir) / den;
            if t > 0.0 && (0.0..=1.0).contains(&s) {
                best = best.max(t);
            }
        }
        best
    }

    /// The rock's height at `share` (0 at the summit, 1 at the shore) along a bearing whose
    /// shore lies `reach` off.
    fn profile(&self, share: f32, reach: f32) -> f32 {
        let r = &self.rock;
        let d = share * reach;
        if d <= r.plateau {
            return r.top;
        }
        let u = ((d - r.plateau) / (reach - r.plateau).max(1.0)).clamp(0.0, 1.0);
        r.foot + (r.top - r.foot) * (1.0 - u.powf(r.power))
    }

    /// The ground (m above the water) at `p`: the rock inside the shore, the foot beyond.
    fn ground(&self, p: Vec2) -> f32 {
        let off = p - self.rock.summit;
        let d = off.length();
        if d < 1e-3 {
            return self.rock.top;
        }
        let reach = self.reach(off / d);
        if reach <= 0.0 || d >= reach {
            return self.rock.foot;
        }
        self.profile(d / reach, reach)
    }

    fn lowest(&self, pts: &[Vec2]) -> f32 {
        pts.iter()
            .map(|&p| self.ground(p))
            .fold(f32::INFINITY, f32::min)
    }

    fn highest(&self, pts: &[Vec2]) -> f32 {
        pts.iter()
            .map(|&p| self.ground(p))
            .fold(f32::NEG_INFINITY, f32::max)
    }
}

/// Mont-Saint-Michel: `island_m` (the shore, `[x, z]` points), `rock_m` (`[x, z, top,
/// plateau, power, foot]`: the summit, its height and plateau's radius, how the flanks fall,
/// and the foot's height), `woods_m` (outlines), and, as they stand at the stage, `walls_m`
/// (the ramparts' lines) with `wall_top_m` (their walkway's height above the water),
/// `towers_m` (`[x, z, radius]`), `houses_m` (`[x, z, length, width, yaw, storeys]`) and
/// `blocks` (the abbey: `at_m`, `size_m`, `yaw_deg`, `eaves_m`, `top_m`, `roof` one of
/// `gable`, `hip`, `flat`, `pyramid`, `spire` or `statue`, and `buttresses`).
pub fn abbey_mount(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let mt = Mount::from_params(params)?;
    let mut m = Model::default();
    rock(&mut m, &mt, lod);
    for b in &mt.blocks {
        building(&mut m, &mt, b, lod);
    }
    houses(&mut m, &mt, lod);
    ramparts(&mut m, &mt, lod);
    colliders(&mut m, &mt);
    Some(m)
}

/// The rock: rings about the summit out to the shore, coloured by slope and cover, and a
/// skirt from the shore down under the water.
fn rock(m: &mut Model, mt: &Mount, lod: Lod) {
    let (sectors, rings) = match lod {
        Lod::Full => (72, 20),
        Lod::Mid => (44, 12),
        Lod::Far => (24, 7),
    };
    let o = mt.rock.summit;
    let reaches: Vec<f32> = (0..sectors)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / sectors as f32;
            mt.reach(Vec2::new(a.cos(), a.sin()))
        })
        .collect();
    // Rings bunch toward the shore, where the flanks steepen.
    let share = |j: usize| 1.0 - (1.0 - j as f32 / rings as f32).powf(1.6);
    let vertex = |k: usize, j: usize| {
        let k = k % sectors;
        let a = std::f32::consts::TAU * k as f32 / sectors as f32;
        let s = share(j);
        let p = o + Vec2::new(a.cos(), a.sin()) * reaches[k] * s;
        Vec3::new(p.x, mt.profile(s, reaches[k]), p.y)
    };
    let (mut bare, mut grass, mut woods) = (Vec::new(), Vec::new(), Vec::new());
    for k in 0..sectors {
        for j in 0..rings {
            let quad = [
                vertex(k, j),
                vertex(k + 1, j),
                vertex(k + 1, j + 1),
                vertex(k, j + 1),
            ];
            for tri in [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]] {
                let n = (tri[1] - tri[0])
                    .cross(tri[2] - tri[0])
                    .normalize_or(Vec3::Y);
                if (tri[1] - tri[0]).cross(tri[2] - tri[0]).length() < 1e-4 {
                    continue;
                }
                let c = (tri[0] + tri[1] + tri[2]) / 3.0;
                let flat = Vec2::new(c.x, c.z);
                // The woods hold all but the sheer faces; elsewhere bare rock shows where
                // it is steep.
                let wooded = mt.woods.iter().any(|w| inside(w, flat));
                let list = if wooded && n.y.abs() > WOODED_STEEP {
                    &mut woods
                } else if n.y.abs() < STEEP {
                    &mut bare
                } else {
                    &mut grass
                };
                list.push(tri);
            }
        }
    }
    for (colour, tris) in [(ROCK, bare), (GRASS, grass), (WOODS, woods)] {
        let b = m.part(colour);
        for t in tris {
            face(b, &t, Vec3::Y);
        }
    }
    // The skirt: the shore's edge down below the water.
    let b = m.part(ROCK);
    for k in 0..sectors {
        let (p, q) = (vertex(k, rings), vertex(k + 1, rings));
        let out = Vec3::new(p.x + q.x, 0.0, p.z + q.z) / 2.0 - Vec3::new(o.x, 0.0, o.y);
        face(b, &[p, q, q.with_y(-FOOTING_M), p.with_y(-FOOTING_M)], out);
    }
}

/// One of the abbey's buildings, its walls from the lowest ground under it.
fn building(m: &mut Model, mt: &Mount, b: &Block, lod: Lod) {
    let corners = b.corners();
    let base = mt.lowest(&corners) - FOOTING_M;
    let walls = match b.roof {
        Roof::Statue => GILT,
        Roof::Flat => ASHLAR,
        _ => ASHLAR,
    };
    if b.roof == Roof::Statue {
        statue(m.part(GILT), b);
        return;
    }
    let lo = if b.roof == Roof::Spire { b.eaves } else { base };
    if b.roof != Roof::Spire {
        prism(m.part(walls), &corners, lo, b.eaves, false);
    }
    let (u, v) = b.axes();
    let (hl, hw) = (b.size.x / 2.0, b.size.y / 2.0);
    let at = |s: f32, t: f32, y: f32| {
        let p = b.at + u * s + v * t;
        Vec3::new(p.x, y, p.y)
    };
    match b.roof {
        Roof::Flat => {
            // A parapet round a paved top.
            if lod == Lod::Full {
                let p = m.part(PAVING);
                prism(p, &corners, b.eaves, b.eaves + 1.0, false);
            }
        }
        Roof::Gable => {
            let r = m.part(SLATE);
            let (e, t) = (b.eaves, b.top);
            let ridge = [at(-hl, 0.0, t), at(hl, 0.0, t)];
            face(
                r,
                &[at(-hl, -hw, e), at(hl, -hw, e), ridge[1], ridge[0]],
                (-v).extend(0.0).xzy() + Vec3::Y,
            );
            face(
                r,
                &[at(-hl, hw, e), at(hl, hw, e), ridge[1], ridge[0]],
                v.extend(0.0).xzy() + Vec3::Y,
            );
            let g = m.part(walls);
            face(
                g,
                &[at(-hl, -hw, e), at(-hl, hw, e), ridge[0]],
                (-u).extend(0.0).xzy(),
            );
            face(
                g,
                &[at(hl, -hw, e), at(hl, hw, e), ridge[1]],
                u.extend(0.0).xzy(),
            );
        }
        Roof::Hip | Roof::Pyramid | Roof::Spire => {
            let r = m.part(if b.roof == Roof::Spire { LEAD } else { SLATE });
            let (e, t) = (b.eaves, b.top);
            if b.roof == Roof::Spire {
                // Eight faces to the tip.
                let tip = at(0.0, 0.0, t);
                for k in 0..8 {
                    let a0 = std::f32::consts::TAU * k as f32 / 8.0;
                    let a1 = std::f32::consts::TAU * (k + 1) as f32 / 8.0;
                    let p0 = at(hl * a0.cos(), hw * a0.sin(), e);
                    let p1 = at(hl * a1.cos(), hw * a1.sin(), e);
                    let mid = (p0 + p1) / 2.0 - at(0.0, 0.0, e);
                    face(r, &[p0, p1, tip], mid + Vec3::Y);
                }
                return;
            }
            let inset = if b.roof == Roof::Pyramid {
                hl.min(hw)
            } else {
                hw.min(hl)
            };
            let ridge = [
                at(-(hl - inset).max(0.0), 0.0, t),
                at((hl - inset).max(0.0), 0.0, t),
            ];
            let c = corners.map(|p| Vec3::new(p.x, e, p.y));
            let centre = at(0.0, 0.0, e);
            // Long sides to the ridge, ends to its ends.
            for (i, j, top) in [(0, 1, [ridge[0], ridge[1]]), (2, 3, [ridge[1], ridge[0]])] {
                let out = (c[i] + c[j]) / 2.0 - centre;
                face(r, &[c[i], c[j], top[1], top[0]], out + Vec3::Y);
            }
            for (i, j, top) in [(1, 2, ridge[1]), (3, 0, ridge[0])] {
                let out = (c[i] + c[j]) / 2.0 - centre;
                face(r, &[c[i], c[j], top], out + Vec3::Y);
            }
        }
        Roof::Statue => {}
    }
    if b.buttresses > 0 && lod != Lod::Far {
        // Flying buttresses: slabs out from each long side, falling from under the eaves.
        let s = m.part(ASHLAR);
        for side in [-1.0f32, 1.0] {
            for k in 0..b.buttresses {
                let along = -hl + b.size.x * (k as f32 + 0.5) / b.buttresses as f32;
                let foot = at(along, side * (hw + 6.0), 0.0);
                let ground = mt.ground(Vec2::new(foot.x, foot.z));
                let p0 = at(along - 0.6, side * hw, b.eaves - 2.0);
                let p1 = at(along + 0.6, side * hw, b.eaves - 2.0);
                let q0 = at(along - 0.6, side * (hw + 6.0), ground.max(b.eaves - 14.0));
                let q1 = at(along + 0.6, side * (hw + 6.0), ground.max(b.eaves - 14.0));
                face(s, &[p0, p1, q1, q0], v.extend(0.0).xzy() * side + Vec3::Y);
                // The pier the flyer lands on.
                let pier = at(along, side * (hw + 6.0), 0.0);
                block(
                    s,
                    Vec3::new(pier.x - 0.9, ground - FOOTING_M, pier.z - 0.9),
                    Vec3::new(pier.x + 0.9, q0.y + 1.5, pier.z + 0.9),
                );
            }
        }
    }
}

/// Saint Michael on the spire's tip: a slim gilded figure with raised wings and sword.
fn statue(b: &mut crate::geometry::Builder, s: &Block) {
    let (lo, hi) = (s.eaves, s.top);
    let h = hi - lo;
    let w = s.size.x.min(s.size.y) / 2.0;
    let c = Vec3::new(s.at.x, 0.0, s.at.y);
    block(
        b,
        c + Vec3::new(-w, lo, -w),
        c + Vec3::new(w, lo + 0.7 * h, w),
    );
    // Wings, and the sword raised over the head.
    block(
        b,
        c + Vec3::new(-w * 0.4, lo + 0.45 * h, -w * 2.4),
        c + Vec3::new(w * 0.4, lo + 0.85 * h, w * 2.4),
    );
    block(
        b,
        c + Vec3::new(-0.12, lo + 0.7 * h, -0.12),
        c + Vec3::new(0.12, hi, 0.12),
    );
}

/// The village's houses: walls from the lowest ground under each to its storeys over the
/// highest, under a slate gable along its length.
fn houses(m: &mut Model, mt: &Mount, lod: Lod) {
    for (i, &[x, z, l, w, yaw, storeys]) in mt.houses.iter().enumerate() {
        let b = Block {
            at: Vec2::new(x, z),
            size: Vec2::new(l, w),
            yaw,
            eaves: 0.0,
            top: 0.0,
            roof: Roof::Gable,
            buttresses: 0,
        };
        let corners = b.corners();
        let base = mt.lowest(&corners) - 0.5;
        let eaves = mt.highest(&corners) + storeys * STOREY_M;
        let seed = mt.seed.wrapping_add(i as u32 * 7919);
        let wall = jitter(HOUSE_WALLS[(seed % 3) as usize], seed, 8);
        prism(m.part(wall), &corners, base, eaves, false);
        let roof = Block {
            eaves,
            top: eaves + 0.42 * w.min(l),
            size: if l >= w {
                Vec2::new(l, w)
            } else {
                Vec2::new(w, l)
            },
            yaw: if l >= w { yaw } else { yaw + 90.0 },
            ..b
        };
        if lod == Lod::Full {
            roof_only(m, &roof, jitter(SLATE, seed ^ 0x51, 6));
        } else {
            roof_only(m, &roof, SLATE);
        }
    }
}

fn roof_only(m: &mut Model, b: &Block, colour: [u8; 3]) {
    let (u, v) = b.axes();
    let (hl, hw) = (b.size.x / 2.0, b.size.y / 2.0);
    let at = |s: f32, t: f32, y: f32| {
        let p = b.at + u * s + v * t;
        Vec3::new(p.x, y, p.y)
    };
    let (e, t) = (b.eaves, b.top);
    let ridge = [at(-hl, 0.0, t), at(hl, 0.0, t)];
    let r = m.part(colour);
    face(
        r,
        &[at(-hl, -hw, e), at(hl, -hw, e), ridge[1], ridge[0]],
        (-v).extend(0.0).xzy() + Vec3::Y,
    );
    face(
        r,
        &[at(-hl, hw, e), at(hl, hw, e), ridge[1], ridge[0]],
        v.extend(0.0).xzy() + Vec3::Y,
    );
    face(
        r,
        &[at(-hl, -hw, e), at(-hl, hw, e), ridge[0]],
        (-u).extend(0.0).xzy(),
    );
    face(
        r,
        &[at(hl, -hw, e), at(hl, hw, e), ridge[1]],
        u.extend(0.0).xzy(),
    );
}

/// The ramparts: a wall along each line, its walkway at least `wall_top_m` above the water
/// and its merlons close up, and the towers standing over them.
fn ramparts(m: &mut Model, mt: &Mount, lod: Lod) {
    if mt.walls.is_empty() && mt.towers.is_empty() {
        return;
    }
    let walls = m.part(ASHLAR);
    let mut merlons = Vec::new();
    for line in &mt.walls {
        for s in line.windows(2) {
            let (a, c) = (s[0], s[1]);
            let len = (c - a).length();
            if len < 0.1 {
                continue;
            }
            let along = (c - a) / len;
            let across = along.perp() * WALL_THICK_M / 2.0;
            let base = mt.lowest(&[a, c]) - FOOTING_M;
            let top = mt.wall_top.max(mt.highest(&[a, c]) + WALL_OVER_M);
            let outline = [a - across, c - across, c + across, a + across];
            let outline = if area2(&outline) < 0.0 {
                [outline[3], outline[2], outline[1], outline[0]]
            } else {
                outline
            };
            prism(walls, &outline, base, top, false);
            if lod == Lod::Full {
                let n = (len / MERLON_STEP_M).floor() as usize;
                for k in 0..n {
                    let p = a + along * (MERLON_STEP_M * (k as f32 + 0.5));
                    let q = p - along.perp() * (WALL_THICK_M / 2.0 - 0.35);
                    merlons.push((q, top));
                }
            }
        }
    }
    let b = m.part(ASHLAR);
    for (p, top) in merlons {
        block(
            b,
            Vec3::new(p.x - 0.6, top, p.y - 0.6),
            Vec3::new(p.x + 0.6, top + 1.4, p.y + 0.6),
        );
    }
    let t = m.part(ASHLAR);
    let sides = if lod == Lod::Far { 6 } else { 10 };
    for &[x, z, r] in &mt.towers {
        let c = Vec2::new(x, z);
        let ring: Vec<Vec2> = (0..sides)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / sides as f32;
                c + Vec2::new(a.cos(), a.sin()) * r
            })
            .collect();
        let base = mt.lowest(&ring) - FOOTING_M;
        let top = mt.wall_top.max(mt.highest(&ring) + WALL_OVER_M) + TOWER_OVER_M;
        prism(t, &ring, base, top, false);
    }
}

/// Columns of rock, the abbey's buildings and the houses in pieces, the ramparts in lengths.
fn colliders(m: &mut Model, mt: &Mount) {
    let (lo, hi) = mt.island.iter().fold(
        (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
        |(a, b), &p| (a.min(p), b.max(p)),
    );
    let (nx, nz) = (
        ((hi.x - lo.x) / ROCK_CELL_M).ceil() as usize,
        ((hi.y - lo.y) / ROCK_CELL_M).ceil() as usize,
    );
    for i in 0..nx {
        for j in 0..nz {
            let c0 = lo + Vec2::new(i as f32, j as f32) * ROCK_CELL_M;
            let c1 = c0 + Vec2::splat(ROCK_CELL_M);
            let mid = (c0 + c1) / 2.0;
            if !inside(&mt.island, mid) {
                continue;
            }
            let top = mt.lowest(&[c0, c1, Vec2::new(c0.x, c1.y), Vec2::new(c1.x, c0.y), mid]);
            m.collide(
                Vec3::new(mid.x, (top - FOOTING_M) / 2.0, mid.y),
                Vec3::new(ROCK_CELL_M, top + FOOTING_M, ROCK_CELL_M),
            );
        }
    }
    let piece = |m: &mut Model, corners: [Vec2; 4], y0: f32, y1: f32| {
        // Split along the longer side so each piece's box stays close to the building.
        let (a, b, d) = (corners[0], corners[1], corners[3]);
        let (long, short) = ((b - a).length(), (d - a).length());
        let n = (long / short.max(4.0)).ceil().clamp(1.0, 6.0) as usize;
        for k in 0..n {
            let t0 = k as f32 / n as f32;
            let t1 = (k + 1) as f32 / n as f32;
            let pts = [
                a + (b - a) * t0,
                a + (b - a) * t1,
                d + (b - a) * t1,
                d + (b - a) * t0,
            ];
            let (lo, hi) = pts.iter().fold(
                (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
                |(l, h), &p| (l.min(p), h.max(p)),
            );
            let mid = (lo + hi) / 2.0;
            m.collide(
                Vec3::new(mid.x, (y0 + y1) / 2.0, mid.y),
                Vec3::new(hi.x - lo.x, y1 - y0, hi.y - lo.y),
            );
        }
    };
    for b in &mt.blocks {
        let corners = b.corners();
        let y0 = if matches!(b.roof, Roof::Spire | Roof::Statue) {
            b.eaves
        } else {
            mt.lowest(&corners) - FOOTING_M
        };
        let y1 = if matches!(b.roof, Roof::Spire | Roof::Statue) {
            b.top
        } else {
            b.eaves
        };
        piece(m, corners, y0, y1);
    }
    for &[x, z, l, w, yaw, storeys] in &mt.houses {
        let b = Block {
            at: Vec2::new(x, z),
            size: Vec2::new(l, w),
            yaw,
            eaves: 0.0,
            top: 0.0,
            roof: Roof::Gable,
            buttresses: 0,
        };
        let corners = b.corners();
        let y1 = mt.highest(&corners) + storeys * STOREY_M;
        let (lo, hi) = corners.iter().fold(
            (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
            |(l, h), &p| (l.min(p), h.max(p)),
        );
        let y0 = mt.lowest(&corners);
        let mid = (lo + hi) / 2.0;
        m.collide(
            Vec3::new(mid.x, (y0 + y1) / 2.0, mid.y),
            Vec3::new(hi.x - lo.x, y1 - y0, hi.y - lo.y),
        );
    }
    for line in &mt.walls {
        for s in line.windows(2) {
            let (a, c) = (s[0], s[1]);
            let n = ((c - a).length() / WALL_PIECE_M).ceil().max(1.0) as usize;
            for k in 0..n {
                let p = a + (c - a) * (k as f32 / n as f32);
                let q = a + (c - a) * ((k + 1) as f32 / n as f32);
                let lo = p.min(q) - Vec2::splat(WALL_THICK_M / 2.0);
                let hi = p.max(q) + Vec2::splat(WALL_THICK_M / 2.0);
                let top = mt.wall_top.max(mt.highest(&[p, q]) + WALL_OVER_M);
                let mid = (lo + hi) / 2.0;
                m.collide(
                    Vec3::new(mid.x, top / 2.0, mid.y),
                    Vec3::new(hi.x - lo.x, top, hi.y - lo.y),
                );
            }
        }
    }
    for &[x, z, r] in &mt.towers {
        let c = Vec2::new(x, z);
        let top = mt.wall_top.max(mt.ground(c) + WALL_OVER_M) + TOWER_OVER_M;
        m.collide(Vec3::new(x, top / 2.0, z), Vec3::new(2.0 * r, top, 2.0 * r));
    }
}

#[cfg(test)]
#[path = "abbey_tests.rs"]
mod tests;
