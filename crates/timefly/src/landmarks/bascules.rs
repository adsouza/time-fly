//! Bascule bridges (landmark plan D5 "Engineering", Task 14): Tower Bridge's two stone-clad
//! towers on their piers with the road arched through them, the two bascule leaves between
//! them (drawn down), the high-level walkways joining the towers' upper storeys, and the
//! side spans hung from curved chains between the towers and the smaller shore towers
//! (`bascule_bridge`).
//!
//! Model space as [`super::models`]: `+x` along the bridge from its first bank to its second
//! (the entry's yaw), `+z` across, `+y` up from the water (the entry's fixed ground height).
//! The model is centred on its whole length.

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::models::{Lod, Model, num, text};
use super::parts::{block, face, wire};
use crate::geometry::taper;

/// Cornish granite and Portland stone over the steel.
const STONE: [u8; 3] = [196, 186, 166];
/// The towers' slate roofs.
const ROOF: [u8; 3] = [78, 84, 90];
/// The arches' shadow through a tower.
const SHADOW: [u8; 3] = [54, 52, 50];
/// The road.
const ROAD: [u8; 3] = [74, 74, 76];
/// The steel's paint: the "bright chocolate" brown it opened in, the battleship grey it wore
/// from before the Second World War, and the blue and white since 1977.
const CHOCOLATE: [u8; 3] = [104, 66, 44];
const BATTLESHIP_GREY: [u8; 3] = [120, 126, 130];
const BLUE: [u8; 3] = [70, 120, 170];
const WHITE: [u8; 3] = [226, 228, 228];

/// How far (m) the piers reach below the water.
const FOOTING_M: f32 = 12.0;
/// The piers stand this far (m) above the water.
const PIER_TOP_M: f32 = 3.0;
/// The deck's depth (m) below the road.
const DECK_DEPTH_M: f32 = 1.6;
/// The chains' depth (m) as stiffened girders, and how close (m) they come to the road
/// mid-span.
const CHAIN_DEPTH_M: f32 = 1.8;
const CHAIN_LOW_M: f32 = 1.5;
/// The spacing (m) of the side spans' hangers.
const HANGER_STEP_M: f32 = 6.0;
/// Each corner turret's radius (m), and how far (m) its spire rises over the tower's eaves.
const TURRET_R_M: f32 = 1.6;
const TURRET_SPIRE_M: f32 = 11.0;
/// A collider piece along the deck is at most this long (m).
const DECK_COLLIDER_M: f32 = 20.0;

struct Bascule {
    span: f32,
    pier: Vec2,
    tower: Vec2,
    tower_h: f32,
    roof: f32,
    /// The arch through each tower: its width and its height above the road.
    arch: Vec2,
    road: f32,
    deck_w: f32,
    /// The walkways' floor height, their depth and width, and their places across.
    walkway: Vec3,
    walkways_z: Vec<f32>,
    side: f32,
    chains_z: Vec<f32>,
    chain_top: f32,
    shore: Vec3,
    approaches: [f32; 2],
    ends: [f32; 2],
    paint: [u8; 3],
    /// The walkways' and chains' trim (white on the blue-and-white bridge).
    trim: [u8; 3],
    shift: f32,
}

fn floats(params: &Map<String, Value>, key: &str) -> Option<Vec<f32>> {
    params
        .get(key)?
        .as_array()?
        .iter()
        .map(|v| v.as_f64().map(|x| x as f32))
        .collect()
}

fn fixed<const N: usize>(params: &Map<String, Value>, key: &str) -> Option<[f32; N]> {
    floats(params, key)?.try_into().ok()
}

impl Bascule {
    fn from_params(params: &Map<String, Value>) -> Option<Bascule> {
        let [pa, pc] = fixed(params, "pier_m")?;
        let [ta, tc] = fixed(params, "tower_m")?;
        let [aw, ah] = fixed(params, "arch_m")?;
        let [wy, wd, ww] = fixed(params, "walkway_m")?;
        let [sa, sc, sh] = fixed(params, "shore_tower_m")?;
        let (paint, trim) = match text(params, "paint")? {
            "chocolate" => (CHOCOLATE, CHOCOLATE),
            "battleship_grey" => (BATTLESHIP_GREY, BATTLESHIP_GREY),
            "blue_white" => (BLUE, WHITE),
            _ => return None,
        };
        let mut b = Bascule {
            span: num(params, "span_m")?,
            pier: Vec2::new(pa, pc),
            tower: Vec2::new(ta, tc),
            tower_h: num(params, "tower_height_m")?,
            roof: num(params, "roof_m")?,
            arch: Vec2::new(aw, ah),
            road: num(params, "road_m")?,
            deck_w: num(params, "deck_width_m")?,
            walkway: Vec3::new(wy, wd, ww),
            walkways_z: floats(params, "walkways_z")?,
            side: num(params, "side_spans_m")?,
            chains_z: floats(params, "chains_z")?,
            chain_top: num(params, "chain_top_m")?,
            shore: Vec3::new(sa, sc, sh),
            approaches: fixed(params, "approaches_m").unwrap_or([0.0, 0.0]),
            ends: fixed(params, "approach_end_m").unwrap_or([PIER_TOP_M, PIER_TOP_M]),
            paint,
            trim,
            shift: 0.0,
        };
        let eaves = b.tower_h - b.roof;
        let valid = [
            b.span, pa, pc, ta, tc, aw, ah, b.road, b.deck_w, wd, ww, b.side, sa, sc, sh,
        ]
        .iter()
        .all(|v| v.is_finite() && *v > 0.0)
            && b.approaches.iter().all(|a| a.is_finite() && *a >= 0.0)
            && aw >= b.deck_w * 0.6
            && aw < tc
            && ta <= pa
            && b.road > PIER_TOP_M + DECK_DEPTH_M
            && b.road + ah < wy
            && wy + wd < eaves
            && b.chain_top > b.road + CHAIN_LOW_M + CHAIN_DEPTH_M
            && b.chain_top <= eaves
            && sh > b.road
            && b.roof > 0.0
            && !b.walkways_z.is_empty()
            && !b.chains_z.is_empty();
        if !valid {
            return None;
        }
        // Centre the model on its whole length.
        let [e0, e1] = b.ends_x();
        b.shift = -(e0 + e1) / 2.0;
        Some(b)
    }

    /// The main towers' centres along the bridge (before the shift), each on the middle of
    /// its pier.
    fn towers_x(&self) -> [f32; 2] {
        let c = self.span / 2.0 + self.pier.x / 2.0;
        [-c, c]
    }

    /// The shore towers' centres.
    fn shores_x(&self) -> [f32; 2] {
        let [t0, t1] = self.towers_x();
        let reach = self.tower.x / 2.0 + self.side + self.shore.x / 2.0;
        [t0 - reach, t1 + reach]
    }

    fn ends_x(&self) -> [f32; 2] {
        let [s0, s1] = self.shores_x();
        let h = self.shore.x / 2.0;
        [s0 - h - self.approaches[0], s1 + h + self.approaches[1]]
    }

    /// The road's height at `x` (before the shift): level over the river, sloping down the
    /// approaches to the streets.
    fn road_at(&self, x: f32) -> f32 {
        let [s0, s1] = self.shores_x();
        let [e0, e1] = self.ends_x();
        let h = self.shore.x / 2.0;
        if x < s0 - h && self.approaches[0] > 0.0 {
            self.ends[0] + (self.road - self.ends[0]) * (x - e0) / self.approaches[0]
        } else if x > s1 + h && self.approaches[1] > 0.0 {
            self.ends[1] + (self.road - self.ends[1]) * (e1 - x) / self.approaches[1]
        } else {
            self.road
        }
    }

    /// The side span's chain (its lower edge) at `x` between a main tower and its shore tower,
    /// if `x` lies on a side span: from the tower's `chain_top` down near the road and up to
    /// the shore tower's top.
    fn chain(&self, x: f32) -> Option<f32> {
        let [t0, t1] = self.towers_x();
        let [s0, s1] = self.shores_x();
        let (from, to) = if x < t0 {
            (t0 - self.tower.x / 2.0, s0 + self.shore.x / 2.0)
        } else if x > t1 {
            (t1 + self.tower.x / 2.0, s1 - self.shore.x / 2.0)
        } else {
            return None;
        };
        let u = (x - from) / (to - from);
        if !(0.0..=1.0).contains(&u) {
            return None;
        }
        // A parabola through the tower's end, the low point and the shore tower's top.
        let (y0, y1, low) = (
            self.chain_top,
            self.shore.z - 1.0,
            self.road + CHAIN_LOW_M + CHAIN_DEPTH_M,
        );
        let line = y0 + (y1 - y0) * u;
        let mid_line = (y0 + y1) / 2.0;
        Some(line - 4.0 * (mid_line - low) * u * (1.0 - u))
    }
}

/// A bascule bridge: `span_m` (between the piers' faces), `pier_m` `[along, across]`,
/// `tower_m` `[along, across]`, `tower_height_m` (to the roofs' peak), `roof_m` (the roofs'
/// height over the eaves), `arch_m` `[width, height over the road]`, `road_m` (over the water),
/// `deck_width_m`, `walkway_m` `[floor height, depth, width]` and `walkways_z` (across),
/// `side_spans_m`, `chains_z` (across) and `chain_top_m` (where the chains leave the towers),
/// `shore_tower_m` `[along, across, height]`, `approaches_m` (beyond the shore towers),
/// `approach_end_m` (the streets' heights; the shell sets them from the drawn ground) and
/// `paint` (`chocolate`, `battleship_grey` or `blue_white`).
pub fn bascule_bridge(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let br = Bascule::from_params(params)?;
    let mut m = Model::default();
    towers(&mut m, &br, lod);
    deck(&mut m, &br);
    walkways(&mut m, &br, lod);
    chains(&mut m, &br, lod);
    colliders(&mut m, &br);
    Some(m)
}

fn towers(m: &mut Model, br: &Bascule, lod: Lod) {
    let s = br.shift;
    let eaves = br.tower_h - br.roof;
    let half = br.tower / 2.0;
    let aw = br.arch.x / 2.0;
    let over = br.road + br.arch.y;
    for t in br.towers_x() {
        let x = t + s;
        let stone = m.part(STONE);
        // The pier, its cutwaters squared off.
        block(
            stone,
            Vec3::new(x - br.pier.x / 2.0, -FOOTING_M, -br.pier.y / 2.0),
            Vec3::new(x + br.pier.x / 2.0, PIER_TOP_M, br.pier.y / 2.0),
        );
        // The tower's two sides beside the arch, and its body over it.
        for (z0, z1) in [(-half.y, -aw), (aw, half.y)] {
            block(
                stone,
                Vec3::new(x - half.x, PIER_TOP_M, z0),
                Vec3::new(x + half.x, over, z1),
            );
        }
        block(
            stone,
            Vec3::new(x - half.x, over, -half.y),
            Vec3::new(x + half.x, eaves, half.y),
        );
        // The arch's head, pointed, as a shadow on each face from far off.
        if lod == Lod::Far {
            let shade = m.part(SHADOW);
            for (fx, out) in [(x - half.x - 0.05, -1.0), (x + half.x + 0.05, 1.0)] {
                face(
                    shade,
                    &[
                        Vec3::new(fx, br.road, -aw),
                        Vec3::new(fx, br.road, aw),
                        Vec3::new(fx, over - 0.3 * br.arch.x, aw),
                        Vec3::new(fx, over, 0.0),
                        Vec3::new(fx, over - 0.3 * br.arch.x, -aw),
                    ],
                    Vec3::new(out, 0.0, 0.0),
                );
            }
        }
        // The roof: a steep pyramid from the eaves to the peak.
        let roof = m.part(ROOF);
        let peak = Vec3::new(x, br.tower_h, 0.0);
        let corners = [
            Vec3::new(x - half.x, eaves, -half.y),
            Vec3::new(x + half.x, eaves, -half.y),
            Vec3::new(x + half.x, eaves, half.y),
            Vec3::new(x - half.x, eaves, half.y),
        ];
        for k in 0..4 {
            let (a, c) = (corners[k], corners[(k + 1) % 4]);
            let mid = (a + c) / 2.0;
            face(
                roof,
                &[a, c, peak],
                Vec3::new(mid.x - x, 0.0, mid.z) + Vec3::Y,
            );
        }
        // The corner turrets and their spires.
        if lod != Lod::Far {
            for c in corners {
                let base = Vec3::new(c.x, PIER_TOP_M, c.z);
                taper(m.part(STONE), base, c, TURRET_R_M, TURRET_R_M);
                taper(
                    m.part(ROOF),
                    c,
                    c + Vec3::Y * TURRET_SPIRE_M,
                    TURRET_R_M * 1.1,
                    0.1,
                );
            }
        }
    }
    // The shore towers: smaller, the road through their arches, a low pyramid roof.
    for sx in br.shores_x() {
        let x = sx + s;
        let (h, a) = (br.shore.z, br.shore.x / 2.0);
        let c = br.shore.y / 2.0;
        let stone = m.part(STONE);
        block(
            stone,
            Vec3::new(x - a, -FOOTING_M, -c),
            Vec3::new(x + a, br.road - DECK_DEPTH_M, c),
        );
        for (z0, z1) in [(-c, -aw), (aw, c)] {
            block(
                stone,
                Vec3::new(x - a, br.road - DECK_DEPTH_M, z0),
                Vec3::new(x + a, h, z1),
            );
        }
        block(
            stone,
            Vec3::new(x - a, over.min(h - 2.0), -aw),
            Vec3::new(x + a, h, aw),
        );
        let roof = m.part(ROOF);
        let peak = Vec3::new(x, h + 0.6 * a, 0.0);
        let corners = [
            Vec3::new(x - a, h, -c),
            Vec3::new(x + a, h, -c),
            Vec3::new(x + a, h, c),
            Vec3::new(x - a, h, c),
        ];
        for k in 0..4 {
            let (p, q) = (corners[k], corners[(k + 1) % 4]);
            let mid = (p + q) / 2.0;
            face(
                roof,
                &[p, q, peak],
                Vec3::new(mid.x - x, 0.0, mid.z) + Vec3::Y,
            );
        }
    }
}

/// The deck from one street to the other: the bascule leaves (down) between the piers, the
/// side spans and the approaches, its sides in the paint and its road on top.
fn deck(m: &mut Model, br: &Bascule) {
    let s = br.shift;
    let [e0, e1] = br.ends_x();
    let hw = br.deck_w / 2.0;
    let n = ((e1 - e0) / 5.0).ceil() as usize;
    let xs: Vec<f32> = (0..=n)
        .map(|i| e0 + (e1 - e0) * i as f32 / n as f32)
        .collect();
    let paint = m.part(br.paint);
    for w in xs.windows(2) {
        let (x0, x1) = (w[0], w[1]);
        let (r0, r1) = (br.road_at(x0), br.road_at(x1));
        let p = |x: f32, y: f32, z: f32| Vec3::new(x + s, y, z);
        for (z, out) in [(-hw, Vec3::NEG_Z), (hw, Vec3::Z)] {
            face(
                paint,
                &[
                    p(x0, r0 - DECK_DEPTH_M, z),
                    p(x1, r1 - DECK_DEPTH_M, z),
                    p(x1, r1 + 1.0, z),
                    p(x0, r0 + 1.0, z),
                ],
                out,
            );
        }
        face(
            paint,
            &[
                p(x0, r0 - DECK_DEPTH_M, -hw),
                p(x1, r1 - DECK_DEPTH_M, -hw),
                p(x1, r1 - DECK_DEPTH_M, hw),
                p(x0, r0 - DECK_DEPTH_M, hw),
            ],
            Vec3::NEG_Y,
        );
    }
    let road = m.part(ROAD);
    for w in xs.windows(2) {
        let (x0, x1) = (w[0], w[1]);
        let (r0, r1) = (br.road_at(x0), br.road_at(x1));
        face(
            road,
            &[
                Vec3::new(x0 + s, r0, -hw),
                Vec3::new(x1 + s, r1, -hw),
                Vec3::new(x1 + s, r1, hw),
                Vec3::new(x0 + s, r0, hw),
            ],
            Vec3::Y,
        );
    }
}

/// The two high-level walkways between the towers, each a deep girder with a white trim.
fn walkways(m: &mut Model, br: &Bascule, lod: Lod) {
    let s = br.shift;
    let [t0, t1] = br.towers_x();
    let (x0, x1) = (t0 + s, t1 + s);
    let (y, depth, width) = (br.walkway.x, br.walkway.y, br.walkway.z);
    for &z in &br.walkways_z {
        block(
            m.part(br.paint),
            Vec3::new(x0, y, z - width / 2.0),
            Vec3::new(x1, y + depth, z + width / 2.0),
        );
        if lod == Lod::Far {
            continue;
        }
        // The lattice's trim along the top and bottom chords.
        let trim = m.part(br.trim);
        for cy in [y + 0.2, y + depth - 0.2] {
            for side in [-1.0f32, 1.0] {
                block(
                    trim,
                    Vec3::new(x0, cy - 0.25, z + side * width / 2.0 - 0.06),
                    Vec3::new(x1, cy + 0.25, z + side * width / 2.0 + 0.06),
                );
            }
        }
    }
}

/// The side spans' chains, stiffened girders from the towers to the shore towers, and their
/// hangers down to the deck.
fn chains(m: &mut Model, br: &Bascule, lod: Lod) {
    let s = br.shift;
    let [t0, t1] = br.towers_x();
    let [s0, s1] = br.shores_x();
    let spans = [
        (s0 + br.shore.x / 2.0, t0 - br.tower.x / 2.0),
        (t1 + br.tower.x / 2.0, s1 - br.shore.x / 2.0),
    ];
    for &z in &br.chains_z {
        for (from, to) in spans {
            let n = ((to - from) / 4.0).ceil() as usize;
            let xs: Vec<f32> = (0..=n)
                .map(|i| from + (to - from) * i as f32 / n as f32)
                .collect();
            let b = m.part(br.trim);
            for w in xs.windows(2) {
                let (Some(y0), Some(y1)) = (br.chain(w[0]), br.chain(w[1])) else {
                    continue;
                };
                let p = |x: f32, y: f32, dz: f32| Vec3::new(x + s, y, z + dz);
                for dz in [-0.4f32, 0.4] {
                    face(
                        b,
                        &[
                            p(w[0], y0, dz),
                            p(w[1], y1, dz),
                            p(w[1], y1 + CHAIN_DEPTH_M, dz),
                            p(w[0], y0 + CHAIN_DEPTH_M, dz),
                        ],
                        Vec3::new(0.0, 0.0, dz),
                    );
                }
                face(
                    b,
                    &[
                        p(w[0], y0 + CHAIN_DEPTH_M, -0.4),
                        p(w[1], y1 + CHAIN_DEPTH_M, -0.4),
                        p(w[1], y1 + CHAIN_DEPTH_M, 0.4),
                        p(w[0], y0 + CHAIN_DEPTH_M, 0.4),
                    ],
                    Vec3::Y,
                );
            }
            if lod != Lod::Full {
                continue;
            }
            let hangers = m.part(br.paint);
            let k = ((to - from) / HANGER_STEP_M).floor() as usize;
            for i in 1..k {
                let x = from + (to - from) * i as f32 / k as f32;
                let Some(y) = br.chain(x) else { continue };
                if y - br.road > 1.0 {
                    wire(
                        hangers,
                        Vec3::new(x + s, y, z),
                        Vec3::new(x + s, br.road_at(x), z),
                        0.08,
                    );
                }
            }
        }
    }
}

/// The piers and towers (beside and over the arches), the shore towers, the walkways, the
/// deck in pieces, and the chains in pieces that rise little.
fn colliders(m: &mut Model, br: &Bascule) {
    let s = br.shift;
    let add = |m: &mut Model, lo: Vec3, hi: Vec3| m.collide((lo + hi) / 2.0, hi - lo);
    let half = br.tower / 2.0;
    let aw = br.arch.x / 2.0;
    let over = br.road + br.arch.y;
    let eaves = br.tower_h - br.roof;
    for t in br.towers_x() {
        let x = t + s;
        add(
            m,
            Vec3::new(x - br.pier.x / 2.0, -FOOTING_M, -br.pier.y / 2.0),
            Vec3::new(x + br.pier.x / 2.0, PIER_TOP_M, br.pier.y / 2.0),
        );
        for (z0, z1) in [(-half.y, -aw), (aw, half.y)] {
            add(
                m,
                Vec3::new(x - half.x, PIER_TOP_M, z0),
                Vec3::new(x + half.x, over, z1),
            );
        }
        add(
            m,
            Vec3::new(x - half.x, over, -half.y),
            Vec3::new(x + half.x, br.tower_h, half.y),
        );
    }
    for sx in br.shores_x() {
        let x = sx + s;
        let (a, c) = (br.shore.x / 2.0, br.shore.y / 2.0);
        for (z0, z1) in [(-c, -aw), (aw, c)] {
            add(
                m,
                Vec3::new(x - a, -FOOTING_M, z0),
                Vec3::new(x + a, br.shore.z, z1),
            );
        }
    }
    let [t0, t1] = br.towers_x();
    let (y, depth, width) = (br.walkway.x, br.walkway.y, br.walkway.z);
    for &z in &br.walkways_z {
        add(
            m,
            Vec3::new(t0 + s, y, z - width / 2.0),
            Vec3::new(t1 + s, y + depth.min(eaves - y), z + width / 2.0),
        );
    }
    let [e0, e1] = br.ends_x();
    let hw = br.deck_w / 2.0;
    let n = ((e1 - e0) / DECK_COLLIDER_M).ceil() as usize;
    for i in 0..n {
        let (x0, x1) = (
            e0 + (e1 - e0) * i as f32 / n as f32,
            e0 + (e1 - e0) * (i + 1) as f32 / n as f32,
        );
        let (r0, r1) = (br.road_at(x0), br.road_at(x1));
        add(
            m,
            Vec3::new(x0 + s, r0.min(r1) - DECK_DEPTH_M, -hw),
            Vec3::new(x1 + s, r0.max(r1), hw),
        );
    }
    let [s0, s1] = br.shores_x();
    for &z in &br.chains_z {
        for (from, to) in [
            (s0 + br.shore.x / 2.0, t0 - br.tower.x / 2.0),
            (t1 + br.tower.x / 2.0, s1 - br.shore.x / 2.0),
        ] {
            let n = ((to - from) / 6.0).ceil() as usize;
            for i in 0..n {
                let (x0, x1) = (
                    from + (to - from) * i as f32 / n as f32,
                    from + (to - from) * (i + 1) as f32 / n as f32,
                );
                let (Some(y0), Some(y1)) = (br.chain(x0), br.chain(x1)) else {
                    continue;
                };
                add(
                    m,
                    Vec3::new(x0 + s, y0.min(y1), z - 0.5),
                    Vec3::new(x1 + s, y0.max(y1) + CHAIN_DEPTH_M, z + 0.5),
                );
            }
        }
    }
}

#[cfg(test)]
#[path = "bascules_tests.rs"]
mod tests;
