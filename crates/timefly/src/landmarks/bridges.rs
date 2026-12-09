//! Suspension bridges (landmark plan D5 "Engineering", Task 13): masonry towers pierced by
//! pointed arches, the main cables hung between them and down to the anchorages, the
//! suspenders and the diagonal stays, the stiffened deck with its trusses and raised
//! promenade, and the masonry approaches running down to the streets (`suspension_bridge`).
//!
//! Model space as [`super::models`]: `+x` along the bridge from its first end to its second
//! (the entry's yaw), `+z` across, `+y` up from the water (the entry's fixed ground height).
//! The model is centred on its whole length, approaches included, so the footprint's centre is
//! the middle of the two ends, not of the main span.

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::models::{Lod, Model, num};
use crate::geometry::Builder;

/// The towers' and approaches' granite and limestone.
const MASONRY: [u8; 3] = [176, 166, 146];
/// The shadow inside an arch seen from far off, and the approaches' street arches.
const MASONRY_SHADOW: [u8; 3] = [62, 58, 52];
/// The cables, stays and trusses: the "Brooklyn Bridge Tan" of the city's repainting.
const STEEL: [u8; 3] = [190, 172, 138];
/// The deck's sides and underside.
const DECK: [u8; 3] = [96, 92, 86];
/// The roadways' surface.
const ROAD: [u8; 3] = [74, 74, 76];
/// The promenade's boards.
const BOARDS: [u8; 3] = [150, 118, 84];

/// How far (m) the towers' footings, the anchorages and the approaches reach below the base, so
/// that none floats over a river bed or a street lower than the model assumes.
const FOOTING_M: f32 = 15.0;
/// The deck's depth (m) from the road's surface to its underside, outside the trusses.
const DECK_DEPTH_M: f32 = 2.0;
/// How much lower (m) the road meets the towers than it crosses mid-span (the deck's camber).
const CAMBER_M: f32 = 5.2;
/// The promenade's height above the roadways (m), its width and thickness.
const PROMENADE_RISE_M: f32 = 5.5;
const PROMENADE_WIDTH_M: f32 = 5.0;
const PROMENADE_THICK_M: f32 = 0.5;
/// The cables pass at least this far (m) over the trusses' top chords.
const CABLE_OVER_TRUSS_M: f32 = 1.0;
/// Over how many metres before an anchorage the trusses fade into the masonry.
const TRUSS_FADE_M: f32 = 30.0;
/// The saddles sit this far (m) below the tower's top.
const SADDLE_DROP_M: f32 = 1.5;
/// The cables enter the anchorage this far (m) above its top, and this far (m) in from its
/// river face.
const ANCHOR_ENTRY_M: Vec2 = Vec2::new(2.0, 1.5);
/// A pointed (equilateral) arch's head rises this share of its width above the springing
/// line, in this many straight pieces a side.
const ARCH_HEAD_SHARE: f32 = 0.866;
const ARCH_PIECES: usize = 4;
/// The spacing (m) of the drawn suspenders and of the trusses' diagonals.
const SUSPENDER_STEP_M: f32 = 5.0;
/// The deck and the cables are cut into pieces of at most this length (m).
const SEGMENT_M: f32 = 10.0;
/// A cable's collider pieces rise at most this much (m) each, since the fly's boxes turn only
/// about the vertical.
const CABLE_COLLIDER_RISE_M: f32 = 2.5;
/// The deck's and approaches' collider pieces are at most this long (m).
const DECK_COLLIDER_M: f32 = 25.0;

/// One suspension bridge's dimensions (m), from its stage's parameters.
#[derive(Clone, Debug)]
struct Bridge {
    main: f32,
    sides: [f32; 2],
    /// Each approach's length from the anchorage's river face to the street, anchorage
    /// included.
    approaches: [f32; 2],
    /// The street's height at each end, above the base.
    ends: [f32; 2],
    tower_h: f32,
    /// The tower's size along the bridge and across it, above the roadway.
    tower: Vec2,
    /// Each arch's width and its height from the roadway to the apex.
    arch: Vec2,
    clearance: f32,
    deck_w: f32,
    truss: f32,
    sag: f32,
    /// The anchorage's size along, across and its height (the road crosses its top).
    anchorage: Vec3,
    /// The cables' positions across the deck.
    cables: Vec<f32>,
    stay_reach: f32,
    stays: u32,
    /// Added to every `x` so the model centres on its whole length.
    shift: f32,
}

fn pair(params: &Map<String, Value>, key: &str) -> Option<[f32; 2]> {
    let a = params.get(key)?.as_array()?;
    match a.as_slice() {
        [x, y] => Some([x.as_f64()? as f32, y.as_f64()? as f32]),
        _ => None,
    }
}

fn list(params: &Map<String, Value>, key: &str) -> Option<Vec<f32>> {
    params
        .get(key)?
        .as_array()?
        .iter()
        .map(|v| v.as_f64().map(|x| x as f32))
        .collect()
}

impl Bridge {
    fn from_params(params: &Map<String, Value>) -> Option<Bridge> {
        let main = num(params, "main_span_m")?;
        let sides = pair(params, "side_spans_m")?;
        let approaches = pair(params, "approaches_m")?;
        let [tl, tw] = pair(params, "tower_m")?;
        let [aw, ah] = pair(params, "arch_m")?;
        let anchorage = list(params, "anchorage_m")?;
        let &[al, ac, aht] = anchorage.as_slice() else {
            return None;
        };
        let mut b = Bridge {
            main,
            sides,
            approaches,
            ends: pair(params, "approach_end_m").unwrap_or([8.0, 8.0]),
            tower_h: num(params, "tower_height_m")?,
            tower: Vec2::new(tl, tw),
            arch: Vec2::new(aw, ah),
            clearance: num(params, "clearance_m")?,
            deck_w: num(params, "deck_width_m")?,
            truss: num(params, "truss_m").unwrap_or(6.0),
            sag: num(params, "cable_sag_m")?,
            anchorage: Vec3::new(al, ac, aht),
            cables: list(params, "cables_m")?,
            stay_reach: num(params, "stay_reach_m").unwrap_or(0.0),
            stays: num(params, "stays_per_side").unwrap_or(0.0) as u32,
            shift: 0.0,
        };
        let valid = [
            main, sides[0], sides[1], tl, tw, aw, ah, al, ac, aht, b.deck_w,
        ]
        .iter()
        .all(|v| v.is_finite() && *v > 0.0)
            && approaches.iter().all(|a| *a > al)
            && 2.0 * aw < tw
            && b.road_at_tower() + ah < b.tower_h - SADDLE_DROP_M;
        if !valid {
            return None;
        }
        let [e0, e1] = b.ends_x();
        b.shift = -(e0 + e1) / 2.0;
        Some(b)
    }

    /// The towers' centres along the bridge, before the shift.
    fn towers_x(&self) -> [f32; 2] {
        [-self.main / 2.0, self.main / 2.0]
    }

    /// The anchorages' river faces.
    fn anchors_x(&self) -> [f32; 2] {
        let [t0, t1] = self.towers_x();
        [t0 - self.sides[0], t1 + self.sides[1]]
    }

    /// The streets at the two ends.
    fn ends_x(&self) -> [f32; 2] {
        let [a0, a1] = self.anchors_x();
        [a0 - self.approaches[0], a1 + self.approaches[1]]
    }

    fn road_mid(&self) -> f32 {
        self.clearance + DECK_DEPTH_M
    }

    fn road_at_tower(&self) -> f32 {
        self.road_mid() - CAMBER_M
    }

    /// The road's surface (m above the base) at `x` (before the shift).
    fn road(&self, x: f32) -> f32 {
        let [t0, t1] = self.towers_x();
        let [a0, a1] = self.anchors_x();
        let [e0, e1] = self.ends_x();
        let rt = self.road_at_tower();
        let ra = self.anchorage.z;
        let al = self.anchorage.x;
        if (t0..=t1).contains(&x) {
            let u = 2.0 * x / self.main;
            rt + (self.road_mid() - rt) * (1.0 - u * u)
        } else if (a0..t0).contains(&x) {
            ra + (rt - ra) * (x - a0) / self.sides[0]
        } else if x > t1 && x <= a1 {
            rt + (ra - rt) * (x - t1) / self.sides[1]
        } else if x < a0 - al {
            self.ends[0] + (ra - self.ends[0]) * (x - e0) / (a0 - al - e0)
        } else if x > a1 + al {
            self.ends[1] + (ra - self.ends[1]) * (e1 - x) / (e1 - a1 - al)
        } else {
            ra
        }
    }

    /// How high (m) the trusses stand above the road at `x`: full over the spans, fading into
    /// the anchorages, and kept under the cables where they come down to meet the deck.
    fn truss_at(&self, x: f32) -> f32 {
        let [a0, a1] = self.anchors_x();
        let reach = (x - a0).min(a1 - x);
        if reach <= 0.0 {
            return 0.0;
        }
        let full = self.truss * (reach / TRUSS_FADE_M).min(1.0);
        match self.cable(x) {
            Some(y) => full.min((y - CABLE_OVER_TRUSS_M - self.road(x)).max(0.0)),
            None => full,
        }
    }

    fn saddle_y(&self) -> f32 {
        self.tower_h - SADDLE_DROP_M
    }

    /// The cable's height at `x` over the spans (before the shift), if it hangs there.
    fn cable(&self, x: f32) -> Option<f32> {
        let [t0, t1] = self.towers_x();
        let [a0, a1] = self.anchors_x();
        let top = self.saddle_y();
        let entry = self.anchorage.z + ANCHOR_ENTRY_M.y;
        if (t0..=t1).contains(&x) {
            let u = 2.0 * x / self.main;
            return Some(top - self.sag * (1.0 - u * u));
        }
        // The side spans carry the same tension per unit weight, so their sag goes as the
        // square of their length.
        let side = |u: f32, len: f32| {
            let sag = self.sag * (len / self.main).powi(2);
            top + (entry - top) * u - 4.0 * sag * u * (1.0 - u)
        };
        let (e0, e1) = (a0 + ANCHOR_ENTRY_M.x, a1 - ANCHOR_ENTRY_M.x);
        if (e0..t0).contains(&x) {
            Some(side((t0 - x) / (t0 - e0), t0 - e0))
        } else if x > t1 && x <= e1 {
            Some(side((x - t1) / (e1 - t1), e1 - t1))
        } else {
            None
        }
    }

    /// Whether `x` passes through a tower's middle pier, where the promenade parts.
    fn in_tower(&self, x: f32, margin: f32) -> bool {
        self.towers_x()
            .iter()
            .any(|t| (x - t).abs() < self.tower.x / 2.0 + margin)
    }

    /// The arches' centres across the tower, and the piers' width.
    fn arches_z(&self) -> ([f32; 2], f32) {
        let pier = (self.tower.y - 2.0 * self.arch.x) / 3.0;
        let c = pier / 2.0 + self.arch.x / 2.0;
        ([-c, c], pier)
    }
}

/// Samples from `a` to `b` at most `step` apart, both ends included.
fn samples(a: f32, b: f32, step: f32) -> Vec<f32> {
    let n = ((b - a) / step).ceil().max(1.0) as usize;
    (0..=n).map(|i| a + (b - a) * i as f32 / n as f32).collect()
}

/// A convex polygon facing `out`, whichever way its points run.
fn face(b: &mut Builder, pts: &[Vec3], out: Vec3) {
    let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
    let mut p = pts.to_vec();
    if n.dot(out) < 0.0 {
        p.reverse();
    }
    let tris: Vec<[usize; 3]> = (1..p.len() - 1).map(|i| [0, i, i + 1]).collect();
    b.add(&p, &tris);
}

/// A convex polygon in the `(z, y)` plane extruded along `x` from `x0` to `x1`, closed.
fn slab(b: &mut Builder, x0: f32, x1: f32, poly: &[Vec2]) {
    let at = |x: f32, q: Vec2| Vec3::new(x, q.y, q.x);
    let front: Vec<Vec3> = poly.iter().map(|q| at(x0, *q)).collect();
    let back: Vec<Vec3> = poly.iter().map(|q| at(x1, *q)).collect();
    face(b, &front, Vec3::NEG_X);
    face(b, &back, Vec3::X);
    let mid = poly.iter().copied().sum::<Vec2>() / poly.len() as f32;
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let edge = q - p;
        let mut n = Vec2::new(edge.y, -edge.x);
        if n.dot((p + q) / 2.0 - mid) < 0.0 {
            n = -n;
        }
        face(
            b,
            &[at(x0, p), at(x0, q), at(x1, q), at(x1, p)],
            Vec3::new(0.0, n.y, n.x),
        );
    }
}

/// A box from `lo` to `hi`.
fn block(b: &mut Builder, lo: Vec3, hi: Vec3) {
    b.cuboid((lo + hi) / 2.0, hi - lo, Quat::IDENTITY);
}

/// A thin three-sided wire from `a` to `c` (open ends): a cable, a stay or a suspender.
fn wire(b: &mut Builder, a: Vec3, c: Vec3, r: f32) {
    let axis = (c - a).normalize_or(Vec3::Y);
    let side = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let u = axis.cross(side).normalize();
    let v = axis.cross(u);
    let ring: Vec<Vec3> = (0..3)
        .map(|k| {
            let t = std::f32::consts::TAU * k as f32 / 3.0;
            (u * t.cos() + v * t.sin()) * r
        })
        .collect();
    for k in 0..3 {
        let (p, q) = (ring[k], ring[(k + 1) % 3]);
        face(b, &[a + p, a + q, c + q, c + p], p + q);
    }
}

/// A ribbon along `xs` between `top(x)` and `bottom(x)`, `half` either side of `z0` across:
/// its top, underside, sides and end caps.
fn ribbon(
    b: &mut Builder,
    xs: &[f32],
    z0: f32,
    half: f32,
    top: impl Fn(f32) -> f32,
    bottom: impl Fn(f32) -> f32,
) {
    let (zl, zr) = (z0 - half, z0 + half);
    for w in xs.windows(2) {
        let (x0, x1) = (w[0], w[1]);
        let (t0, t1, b0, b1) = (top(x0), top(x1), bottom(x0), bottom(x1));
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        face(
            b,
            &[p(x0, t0, zl), p(x1, t1, zl), p(x1, t1, zr), p(x0, t0, zr)],
            Vec3::Y,
        );
        face(
            b,
            &[p(x0, b0, zl), p(x1, b1, zl), p(x1, b1, zr), p(x0, b0, zr)],
            Vec3::NEG_Y,
        );
        face(
            b,
            &[p(x0, b0, zl), p(x1, b1, zl), p(x1, t1, zl), p(x0, t0, zl)],
            Vec3::NEG_Z,
        );
        face(
            b,
            &[p(x0, b0, zr), p(x1, b1, zr), p(x1, t1, zr), p(x0, t0, zr)],
            Vec3::Z,
        );
    }
    if let (Some(&first), Some(&last)) = (xs.first(), xs.last()) {
        for (x, out) in [(first, Vec3::NEG_X), (last, Vec3::X)] {
            let (t, bo) = (top(x), bottom(x));
            face(
                b,
                &[
                    Vec3::new(x, bo, zl),
                    Vec3::new(x, bo, zr),
                    Vec3::new(x, t, zr),
                    Vec3::new(x, t, zl),
                ],
                out,
            );
        }
    }
}

/// A suspension bridge: `main_span_m`, `side_spans_m` `[first, second]`, `approaches_m` (from
/// each anchorage's river face to the street), `approach_end_m` (the streets' heights above the
/// base; the shell sets them from the drawn ground), `tower_height_m`, `tower_m` `[along,
/// across]`, `arch_m` `[width, height from the road]`, `clearance_m` (to the deck's underside
/// mid-span), `deck_width_m`, `truss_m`, `cable_sag_m`, `anchorage_m` `[along, across,
/// height]`, `cables_m` (positions across), `stay_reach_m` and `stays_per_side`.
pub fn suspension_bridge(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let br = Bridge::from_params(params)?;
    let mut m = Model::default();
    towers(&mut m, &br, lod);
    anchorages_and_approaches(&mut m, &br, lod);
    deck(&mut m, &br, lod);
    cables(&mut m, &br, lod);
    colliders(&mut m, &br);
    Some(m)
}

fn towers(m: &mut Model, br: &Bridge, lod: Lod) {
    let rt = br.road_at_tower();
    let apex = rt + br.arch.y;
    let spring = apex - ARCH_HEAD_SHARE * br.arch.x;
    let over = apex + 1.0;
    let (h, s) = (br.tower_h, br.shift);
    let half = br.tower / 2.0;
    let ([c0, c1], pier) = br.arches_z();
    let piers = [
        (-half.y, -half.y + pier),
        (-pier / 2.0, pier / 2.0),
        (half.y - pier, half.y),
    ];
    for t in br.towers_x() {
        let x = t + s;
        let (x0, x1) = (x - half.x, x + half.x);
        let b = m.part(MASONRY);
        // The footing, battered out a little below the road.
        block(
            b,
            Vec3::new(x0 - 0.75, -FOOTING_M, -half.y - 0.75),
            Vec3::new(x1 + 0.75, rt - 0.5, half.y + 0.75),
        );
        if lod == Lod::Far {
            block(
                b,
                Vec3::new(x0, rt - 0.5, -half.y),
                Vec3::new(x1, h, half.y),
            );
            let shade = m.part(MASONRY_SHADOW);
            for c in [c0, c1] {
                for (fx, out) in [(x0 - 0.05, -1.0), (x1 + 0.05, 1.0)] {
                    let hw = br.arch.x / 2.0;
                    face(
                        shade,
                        &[
                            Vec3::new(fx, rt, c - hw),
                            Vec3::new(fx, rt, c + hw),
                            Vec3::new(fx, spring, c + hw),
                            Vec3::new(fx, apex, c),
                            Vec3::new(fx, spring, c - hw),
                        ],
                        Vec3::new(out, 0.0, 0.0),
                    );
                }
            }
            continue;
        }
        // The three piers between and beside the arches, up to the arches' heads.
        for (z0, z1) in piers {
            block(b, Vec3::new(x0, rt - 0.5, z0), Vec3::new(x1, over, z1));
        }
        // The pointed heads over each arch: equilateral, each side an arc centred on the
        // other side's springing point, in a few straight pieces.
        for c in [c0, c1] {
            let w = br.arch.x;
            for side in [-1.0f32, 1.0] {
                let centre = c - side * w / 2.0;
                let arc: Vec<Vec2> = (0..=ARCH_PIECES)
                    .map(|k| {
                        let a = std::f32::consts::FRAC_PI_3 * k as f32 / ARCH_PIECES as f32;
                        Vec2::new(centre + side * w * a.cos(), spring + w * a.sin())
                    })
                    .collect();
                for seg in arc.windows(2) {
                    slab(
                        b,
                        x0,
                        x1,
                        &[
                            seg[0],
                            seg[1],
                            Vec2::new(seg[1].x, over),
                            Vec2::new(seg[0].x, over),
                        ],
                    );
                }
            }
        }
        // The wall over the arches, the cornice and the cap.
        block(
            b,
            Vec3::new(x0, over, -half.y),
            Vec3::new(x1, h - 2.5, half.y),
        );
        block(
            b,
            Vec3::new(x0 - 0.6, h - 2.5, -half.y - 0.6),
            Vec3::new(x1 + 0.6, h - 1.2, half.y + 0.6),
        );
        block(
            b,
            Vec3::new(x0 + 0.3, h - 1.2, -half.y + 0.3),
            Vec3::new(x1 - 0.3, h, half.y - 0.3),
        );
    }
}

fn anchorages_and_approaches(m: &mut Model, br: &Bridge, lod: Lod) {
    let s = br.shift;
    let [a0, a1] = br.anchors_x();
    let [e0, e1] = br.ends_x();
    let a = br.anchorage;
    let hw = br.deck_w / 2.0;
    let b = m.part(MASONRY);
    for (inner, dir) in [(a0, -1.0f32), (a1, 1.0)] {
        let outer = inner + dir * a.x;
        let (lo, hi) = (inner.min(outer) + s, inner.max(outer) + s);
        block(
            b,
            Vec3::new(lo, -FOOTING_M, -a.y / 2.0),
            Vec3::new(hi, a.z, a.y / 2.0),
        );
    }
    // The approaches: solid masonry from below the street up to the road.
    for (from, to) in [(e0, a0 - a.x), (a1 + a.x, e1)] {
        let xs = samples(from, to, SEGMENT_M);
        let shifted: Vec<f32> = xs.iter().map(|x| x + s).collect();
        ribbon(b, &shifted, 0.0, hw, |x| br.road(x - s), |_| -FOOTING_M);
    }
    if lod == Lod::Far {
        return;
    }
    // The street arches under the approaches, where the road stands well above the street
    // (taken to fall from the end's height to 2 m at the anchorage).
    let shade = m.part(MASONRY_SHADOW);
    for (end, near, street) in [(e0, a0 - a.x, br.ends[0]), (e1, a1 + a.x, br.ends[1])] {
        let n = ((near - end).abs() / 20.0).floor() as usize;
        for k in 1..n {
            let x = end + (near - end) * k as f32 / n as f32;
            let u = (x - end) / (near - end);
            let ground = street + (2.0 - street) * u;
            let top = br.road(x) - 3.0;
            if top - ground < 5.0 {
                continue;
            }
            for (z, out) in [(-hw - 0.05, -1.0), (hw + 0.05, 1.0)] {
                face(
                    shade,
                    &[
                        Vec3::new(x + s - 4.5, ground, z),
                        Vec3::new(x + s + 4.5, ground, z),
                        Vec3::new(x + s + 4.5, top - 2.0, z),
                        Vec3::new(x + s, top, z),
                        Vec3::new(x + s - 4.5, top - 2.0, z),
                    ],
                    Vec3::new(0.0, 0.0, out),
                );
            }
        }
    }
}

fn deck(m: &mut Model, br: &Bridge, lod: Lod) {
    let s = br.shift;
    let [a0, a1] = br.anchors_x();
    let hw = br.deck_w / 2.0;
    let xs = samples(a0, a1, SEGMENT_M);
    let shifted: Vec<f32> = xs.iter().map(|x| x + s).collect();
    let road = |x: f32| br.road(x - s);
    // The road's surface over a deck whose sides and underside show the steel's shade.
    ribbon(m.part(DECK), &shifted, 0.0, hw, road, |x| {
        road(x) - DECK_DEPTH_M
    });
    let r = m.part(ROAD);
    for w in shifted.windows(2) {
        let (x0, x1) = (w[0], w[1]);
        face(
            r,
            &[
                Vec3::new(x0, road(x0) + 0.02, -hw + 0.4),
                Vec3::new(x1, road(x1) + 0.02, -hw + 0.4),
                Vec3::new(x1, road(x1) + 0.02, hw - 0.4),
                Vec3::new(x0, road(x0) + 0.02, hw - 0.4),
            ],
            Vec3::Y,
        );
    }
    if lod == Lod::Far {
        return;
    }
    // The promenade, raised over the roadways, parting round the towers' middle piers.
    let boards = m.part(BOARDS);
    let mut run: Vec<f32> = Vec::new();
    let flush = |run: &mut Vec<f32>, b: &mut Builder| {
        if run.len() > 1 {
            ribbon(
                b,
                run,
                0.0,
                PROMENADE_WIDTH_M / 2.0,
                |x| road(x) + PROMENADE_RISE_M,
                |x| road(x) + PROMENADE_RISE_M - PROMENADE_THICK_M,
            );
        }
        run.clear();
    };
    for &x in &xs {
        if br.in_tower(x, 1.0) || br.truss_at(x) < PROMENADE_RISE_M {
            flush(&mut run, boards);
        } else {
            run.push(x + s);
        }
    }
    flush(&mut run, boards);
    // The trusses on each cable's line: a top chord, and at full detail the diagonals.
    let steel = m.part(STEEL);
    let chord = |x: f32| road(x) + br.truss_at(x - s);
    for &z in &br.cables {
        for w in shifted.windows(2) {
            let (x0, x1) = (w[0], w[1]);
            if br.truss_at(x0 - s).min(br.truss_at(x1 - s)) <= 0.0 {
                continue;
            }
            let r = if lod == Lod::Full { 0.18 } else { 0.35 };
            wire(
                steel,
                Vec3::new(x0, chord(x0), z),
                Vec3::new(x1, chord(x1), z),
                r,
            );
        }
        if lod != Lod::Full {
            continue;
        }
        let xs = samples(a0, a1, SUSPENDER_STEP_M);
        for (i, w) in xs.windows(2).enumerate() {
            let (x0, x1) = (w[0] + s, w[1] + s);
            if br.truss_at(w[0]).min(br.truss_at(w[1])) <= 0.0 {
                continue;
            }
            let (lo, hi) = if i % 2 == 0 { (x0, x1) } else { (x1, x0) };
            wire(
                steel,
                Vec3::new(lo, road(lo) - DECK_DEPTH_M, z),
                Vec3::new(hi, chord(hi), z),
                0.08,
            );
        }
    }
}

fn cables(m: &mut Model, br: &Bridge, lod: Lod) {
    let s = br.shift;
    let [a0, a1] = br.anchors_x();
    let [t0, t1] = br.towers_x();
    let (e0, e1) = (a0 + ANCHOR_ENTRY_M.x, a1 - ANCHOR_ENTRY_M.x);
    let radius = match lod {
        Lod::Full => 0.25,
        Lod::Mid => 0.5,
        Lod::Far => 1.2,
    };
    let steel = m.part(STEEL);
    let spans = [(e0, t0), (t0, t1), (t1, e1)];
    let planes: Vec<f32> = if lod == Lod::Far {
        // From far off the four cables read as the outer two.
        let lo = br.cables.iter().copied().fold(f32::INFINITY, f32::min);
        let hi = br.cables.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        vec![lo, hi]
    } else {
        br.cables.clone()
    };
    for &z in &planes {
        for (from, to) in spans {
            let xs = samples(from, to, SEGMENT_M);
            for w in xs.windows(2) {
                let (Some(y0), Some(y1)) = (br.cable(w[0]), br.cable(w[1])) else {
                    continue;
                };
                wire(
                    steel,
                    Vec3::new(w[0] + s, y0, z),
                    Vec3::new(w[1] + s, y1, z),
                    radius,
                );
            }
        }
    }
    if lod != Lod::Full {
        return;
    }
    // The suspenders, from each cable down to its truss.
    for &z in &br.cables {
        for x in samples(e0, e1, SUSPENDER_STEP_M) {
            if br.in_tower(x, 0.5) {
                continue;
            }
            let Some(top) = br.cable(x) else { continue };
            let foot = br.road(x) + br.truss_at(x);
            if top - foot > 1.0 {
                wire(
                    steel,
                    Vec3::new(x + s, top, z),
                    Vec3::new(x + s, foot, z),
                    0.07,
                );
            }
        }
    }
    // The diagonal stays, fanning from just under each saddle down to the trusses.
    if br.stays == 0 || br.stay_reach <= 0.0 {
        return;
    }
    let from_y = br.saddle_y() - 2.0;
    for t in [t0, t1] {
        for dir in [-1.0f32, 1.0] {
            for k in 1..=br.stays {
                let x = t + dir * (br.tower.x / 2.0 + br.stay_reach * k as f32 / br.stays as f32);
                if !(a0..=a1).contains(&x) {
                    continue;
                }
                let foot = br.road(x) + br.truss_at(x);
                for &z in &br.cables {
                    wire(
                        steel,
                        Vec3::new(t + s + dir * br.tower.x / 2.0, from_y, z),
                        Vec3::new(x + s, foot, z),
                        0.08,
                    );
                }
            }
        }
    }
}

/// The towers (footing, piers, the wall over the arches), the anchorages, the deck and the
/// approaches in pieces following the road, and each cable in pieces that rise little.
fn colliders(m: &mut Model, br: &Bridge) {
    let s = br.shift;
    let rt = br.road_at_tower();
    let over = rt + br.arch.y + 1.0;
    let h = br.tower_h;
    let half = br.tower / 2.0;
    let (_, pier) = br.arches_z();
    let add = |m: &mut Model, lo: Vec3, hi: Vec3| m.collide((lo + hi) / 2.0, hi - lo);
    for t in br.towers_x() {
        let x = t + s;
        add(
            m,
            Vec3::new(x - half.x, -FOOTING_M, -half.y),
            Vec3::new(x + half.x, rt - 0.5, half.y),
        );
        for z in [-half.y + pier / 2.0, 0.0, half.y - pier / 2.0] {
            add(
                m,
                Vec3::new(x - half.x, rt - 0.5, z - pier / 2.0),
                Vec3::new(x + half.x, over, z + pier / 2.0),
            );
        }
        add(
            m,
            Vec3::new(x - half.x, over, -half.y),
            Vec3::new(x + half.x, h, half.y),
        );
    }
    let a = br.anchorage;
    let [a0, a1] = br.anchors_x();
    for (inner, dir) in [(a0, -1.0f32), (a1, 1.0)] {
        let outer = inner + dir * a.x;
        add(
            m,
            Vec3::new(inner.min(outer) + s, -FOOTING_M, -a.y / 2.0),
            Vec3::new(inner.max(outer) + s, a.z, a.y / 2.0),
        );
    }
    let [e0, e1] = br.ends_x();
    let hw = br.deck_w / 2.0;
    // The deck over the spans (road and underside) and the approaches down to their footings.
    for (from, to, solid) in [(e0, a0 - a.x, true), (a0, a1, false), (a1 + a.x, e1, true)] {
        for w in samples(from, to, DECK_COLLIDER_M).windows(2) {
            let (r0, r1) = (br.road(w[0]), br.road(w[1]));
            let top = r0.max(r1);
            let bottom = if solid {
                -FOOTING_M
            } else {
                r0.min(r1) - DECK_DEPTH_M
            };
            add(
                m,
                Vec3::new(w[0] + s, bottom, -hw),
                Vec3::new(w[1] + s, top, hw),
            );
        }
    }
    // The cables: each piece rises at most CABLE_COLLIDER_RISE_M, so its box hugs the cable.
    // The cables on each side of the deck share their boxes, as the stays and suspenders
    // between them make a web the fly doesn't pass.
    let [t0, t1] = br.towers_x();
    let (c0, c1) = (a0 + ANCHOR_ENTRY_M.x, a1 - ANCHOR_ENTRY_M.x);
    let sides = [
        br.cables
            .iter()
            .copied()
            .filter(|z| *z < 0.0)
            .collect::<Vec<_>>(),
        br.cables.iter().copied().filter(|z| *z >= 0.0).collect(),
    ];
    for side in sides.iter().filter(|s| !s.is_empty()) {
        let lo_z = side.iter().copied().fold(f32::INFINITY, f32::min);
        let hi_z = side.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        for (from, to) in [(c0, t0), (t0, t1), (t1, c1)] {
            let mut x = from;
            while x < to - 1e-3 {
                let y0 = br.cable(x).unwrap_or(0.0);
                let mut step = SEGMENT_M * 2.0;
                while step > 0.5
                    && (br.cable((x + step).min(to)).unwrap_or(y0) - y0).abs()
                        > CABLE_COLLIDER_RISE_M
                {
                    step /= 2.0;
                }
                let next = (x + step).min(to);
                let y1 = br.cable(next).unwrap_or(y0);
                add(
                    m,
                    Vec3::new(x + s, y0.min(y1) - 0.3, lo_z - 0.3),
                    Vec3::new(next + s, y0.max(y1) + 0.3, hi_z + 0.3),
                );
                x = next;
            }
        }
    }
}

#[cfg(test)]
#[path = "bridges_tests.rs"]
mod tests;
