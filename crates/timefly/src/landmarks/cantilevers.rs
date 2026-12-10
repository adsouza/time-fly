//! Cantilever truss bridges (landmark plan D5 "Engineering"): two steel trusses running the
//! whole length over masonry piers, deep over each pier and shallow between them, where the
//! arms reaching out from neighbouring piers meet; steel towers over the piers carrying the
//! top chords up to finials; a lower deck between the bottom chords and an upper one inside
//! the trusses; and approach viaducts on piers running down to the streets
//! (`cantilever_bridge`, the Queensboro Bridge).
//!
//! Model space as [`super::models`]: `+x` along the bridge from its first end to its second
//! (the entry's yaw), `+z` across, `+y` up from the water (the entry's fixed ground height).
//! The model is centred on its whole length, approaches included, as the suspension bridges
//! are.

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::bridges::{list, pair, ribbon, samples};
use super::models::{Lod, Model, num, text};
use super::parts::{block, wire};

/// The piers' and anchorages' granite.
const GRANITE: [u8; 3] = [168, 160, 146];
/// The roadways' surface.
const ROAD: [u8; 3] = [74, 74, 76];
/// How far (m) the piers and anchorages reach below the base, so that none floats over a river
/// bed or a street lower than the model assumes.
const FOOTING_M: f32 = 15.0;
/// The approach viaducts' depth (m) under the road, and their piers' spacing (m) and thickness
/// along the bridge (m).
const APPROACH_DEPTH_M: f32 = 3.0;
const APPROACH_PIER_STEP_M: f32 = 40.0;
const APPROACH_PIER_M: f32 = 4.0;
/// A chord's size (m): across and deep.
const CHORD_M: Vec2 = Vec2::new(1.6, 2.0);
/// The deck's thickness (m) and how far (m) the lower deck's outer roadways reach past the
/// trusses.
const DECK_THICK_M: f32 = 1.2;
/// A tower's posts (m), square, and how high (m) its finials rise over the top chord.
const POST_M: f32 = 2.4;
/// The deck and the approaches are cut into pieces of at most this length (m).
const SEGMENT_M: f32 = 10.0;
/// The collider pieces along the trusses and decks are at most this long (m).
const COLLIDER_M: f32 = 40.0;

/// What paints the steel.
fn paint(params: &Map<String, Value>) -> Option<[u8; 3]> {
    match text(params, "paint") {
        None | Some("grey") => Some(super::arches::BRIDGE_GREY),
        _ => None,
    }
}

/// One cantilever bridge's dimensions (m), from its stage's parameters.
#[derive(Clone, Debug)]
pub(super) struct Cantilever {
    paint: [u8; 3],
    /// The spans between the anchorages and the piers, first end to second: anchor arm,
    /// channel spans and island spans alternate as the stage lists them.
    spans: Vec<f32>,
    /// Each approach's length from the anchorage's outer face to the street.
    approaches: [f32; 2],
    /// The street's height at each end, above the base.
    ends: [f32; 2],
    /// The bottom chord's height above the water, where the lower deck runs.
    bottom: f32,
    /// The upper deck's height above the bottom chord.
    upper: f32,
    /// The top chord's height over a pier and where two arms meet.
    peak: f32,
    low: f32,
    /// The finials' tops over the piers.
    finial: f32,
    /// The trusses' positions across, and the whole deck's width.
    trusses: [f32; 2],
    deck_w: f32,
    /// A pier's size along and across.
    pier: Vec2,
    /// An anchorage's size along the bridge.
    anchorage: f32,
    panel: f32,
    /// Added to every `x` so the model centres on its whole length.
    shift: f32,
}

impl Cantilever {
    pub(super) fn from_params(params: &Map<String, Value>) -> Option<Cantilever> {
        let spans = list(params, "spans_m")?;
        let pier = pair(params, "pier_m")?;
        let c = Cantilever {
            paint: paint(params)?,
            spans,
            approaches: pair(params, "approaches_m")?,
            ends: pair(params, "approach_end_m").unwrap_or([8.0, 8.0]),
            bottom: num(params, "bottom_m")?,
            upper: num(params, "upper_deck_m")?,
            peak: num(params, "peak_m")?,
            low: num(params, "low_m")?,
            finial: num(params, "finial_m")?,
            trusses: pair(params, "trusses_z")?,
            deck_w: num(params, "deck_width_m")?,
            pier: Vec2::from(pier),
            anchorage: num(params, "anchorage_m")?,
            panel: num(params, "panel_m")?,
            shift: 0.0,
        };
        let [z0, z1] = c.trusses;
        let valid = c.spans.len() >= 3
            && c.spans.iter().all(|s| s.is_finite() && *s > 2.0 * c.panel)
            && [
                c.bottom,
                c.upper,
                c.panel,
                c.pier.x,
                c.pier.y,
                c.anchorage,
                c.deck_w,
            ]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0)
            && c.approaches.iter().all(|a| *a > c.anchorage)
            && c.bottom + c.upper + DECK_THICK_M + CHORD_M.y < c.low
            && c.low < c.peak
            && c.peak + POST_M < c.finial
            && z0 < 0.0
            && z1 > 0.0
            && -z0 + CHORD_M.x / 2.0 < c.deck_w / 2.0
            && z1 + CHORD_M.x / 2.0 < c.deck_w / 2.0
            && c.pier.y > z1 - z0 + CHORD_M.x;
        if !valid {
            return None;
        }
        let mut c = c;
        // The structure's centre sits mid-way between its anchorages; the model's on the whole
        // length.
        c.shift = (c.approaches[0] - c.approaches[1]) / 2.0;
        Some(c)
    }

    /// The structure's length between the anchorages.
    fn length(&self) -> f32 {
        self.spans.iter().sum()
    }

    /// The anchorages' inner faces, measured from the structure's centre.
    fn anchors_x(&self) -> [f32; 2] {
        let h = self.length() / 2.0;
        [-h, h]
    }

    /// The streets at the ends.
    fn ends_x(&self) -> [f32; 2] {
        let [a0, a1] = self.anchors_x();
        [a0 - self.approaches[0], a1 + self.approaches[1]]
    }

    /// Where the piers stand: between consecutive spans.
    pub(super) fn piers_x(&self) -> Vec<f32> {
        let [a0, _] = self.anchors_x();
        let mut x = a0;
        let mut out = Vec::new();
        for s in &self.spans[..self.spans.len() - 1] {
            x += s;
            out.push(x);
        }
        out
    }

    /// The top chord's height at `x`: the peak over a pier falling linearly to the low height
    /// mid-way to the next pier, or to the anchorage at an end.
    pub(super) fn top(&self, x: f32) -> f32 {
        let [a0, a1] = self.anchors_x();
        let mut stops = vec![a0];
        stops.extend(self.piers_x());
        stops.push(a1);
        // Peaks at the piers; troughs half-way between them; at the anchorages the arm comes
        // down to the low height too.
        let mut best = self.low;
        for w in stops.windows(2) {
            let (l, r) = (w[0], w[1]);
            if !(l..=r).contains(&x) {
                continue;
            }
            let mid = (l + r) / 2.0;
            let pier_l = l > a0;
            let pier_r = r < a1;
            let h = if x < mid {
                if pier_l {
                    self.low + (self.peak - self.low) * (mid - x) / (mid - l)
                } else {
                    self.low
                }
            } else if pier_r {
                self.low + (self.peak - self.low) * (x - mid) / (r - mid)
            } else {
                self.low
            };
            best = best.max(h);
        }
        best
    }

    /// The upper deck's road.
    fn upper_road(&self) -> f32 {
        self.bottom + self.upper
    }

    /// The approach road's height at `x` (outside the anchorages), running down to the street.
    fn approach_road(&self, x: f32) -> f32 {
        let [a0, a1] = self.anchors_x();
        let [e0, e1] = self.ends_x();
        let road = self.upper_road();
        if x < a0 {
            let t = ((x - e0) / (a0 - e0)).clamp(0.0, 1.0);
            self.ends[0] + (road - self.ends[0]) * t
        } else if x > a1 {
            let t = ((e1 - x) / (e1 - a1)).clamp(0.0, 1.0);
            self.ends[1] + (road - self.ends[1]) * t
        } else {
            road
        }
    }

    /// The panel points along the structure: every pier and anchorage, and evenly between.
    fn panel_xs(&self) -> Vec<f32> {
        let [a0, a1] = self.anchors_x();
        let mut stops = vec![a0];
        stops.extend(self.piers_x());
        stops.push(a1);
        let mut out = vec![a0];
        for w in stops.windows(2) {
            let xs = samples(w[0], w[1], self.panel);
            out.extend_from_slice(&xs[1..]);
        }
        out
    }
}

/// A cantilever bridge: `spans_m` (anchor arm, channel and island spans between the
/// anchorages, first end to second; piers stand between consecutive spans), `approaches_m`
/// (from each anchorage's inner face to the street), `approach_end_m` (the streets' heights
/// above the base), `bottom_m` (the bottom chord and lower deck over the water), `upper_deck_m`
/// (the upper deck over the lower), `peak_m` and `low_m` (the top chord over a pier and where
/// two arms meet), `finial_m` (the towers' finials), `trusses_z`, `deck_width_m`, `pier_m`
/// `[along, across]`, `anchorage_m` (along) and `panel_m`; `paint` is `grey`.
pub fn cantilever_bridge(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let c = Cantilever::from_params(params)?;
    let mut m = Model::default();
    trusses(&mut m, &c, lod);
    masonry(&mut m, &c);
    decks(&mut m, &c);
    colliders(&mut m, &c);
    Some(m)
}

fn trusses(m: &mut Model, c: &Cantilever, lod: Lod) {
    let s = c.shift;
    let paint = m.part(c.paint);
    let (web_r, chord) = match lod {
        Lod::Full => (0.35, CHORD_M),
        Lod::Mid => (0.5, CHORD_M),
        Lod::Far => (1.0, CHORD_M * 1.5),
    };
    let xs = c.panel_xs();
    let bottom = c.bottom;
    for &z in &c.trusses {
        let half = chord.x / 2.0;
        // The chords: the bottom one level, the top one following the arms' profile.
        ribbon(
            paint,
            &xs.iter().map(|x| x + s).collect::<Vec<_>>(),
            z,
            half,
            |_| bottom + chord.y / 2.0,
            |_| bottom - chord.y / 2.0,
        );
        ribbon(
            paint,
            &xs.iter().map(|x| x + s).collect::<Vec<_>>(),
            z,
            half,
            |x| c.top(x - s) + chord.y / 2.0,
            |x| c.top(x - s) - chord.y / 2.0,
        );
        // The webs: a post at every panel point, and at full detail a diagonal in each panel
        // falling towards the nearer pier.
        for (i, &x) in xs.iter().enumerate() {
            let skip_post = lod == Lod::Far && i % 3 != 0;
            if !skip_post {
                wire(
                    paint,
                    Vec3::new(x + s, bottom, z),
                    Vec3::new(x + s, c.top(x), z),
                    web_r,
                );
            }
        }
        if lod == Lod::Full {
            let piers = c.piers_x();
            for w in xs.windows(2) {
                let (x0, x1) = (w[0], w[1]);
                let mid = (x0 + x1) / 2.0;
                let near = piers
                    .iter()
                    .copied()
                    .min_by(|a, b| (a - mid).abs().total_cmp(&(b - mid).abs()))
                    .unwrap_or(mid);
                // From the top at the panel's end nearer the pier down to the bottom at its
                // other end.
                let (top_x, bot_x) = if (x0 - near).abs() < (x1 - near).abs() {
                    (x0, x1)
                } else {
                    (x1, x0)
                };
                wire(
                    paint,
                    Vec3::new(top_x + s, c.top(top_x), z),
                    Vec3::new(bot_x + s, bottom, z),
                    web_r,
                );
            }
        }
    }
    // The towers over the piers: four posts rising past the top chords to the finials, joined
    // by struts across.
    let [z0, z1] = c.trusses;
    for p in c.piers_x() {
        for dx in [-c.pier.x / 4.0, c.pier.x / 4.0] {
            for z in [z0, z1] {
                let x = p + dx + s;
                block(
                    paint,
                    Vec3::new(x - POST_M / 2.0, bottom, z - POST_M / 2.0),
                    Vec3::new(x + POST_M / 2.0, c.finial - POST_M, z + POST_M / 2.0),
                );
                if lod != Lod::Far {
                    // The finial: a narrower cap.
                    block(
                        paint,
                        Vec3::new(x - POST_M / 4.0, c.finial - POST_M, z - POST_M / 4.0),
                        Vec3::new(x + POST_M / 4.0, c.finial, z + POST_M / 4.0),
                    );
                }
            }
            if lod != Lod::Far {
                for y in [c.peak - 2.0 * POST_M, c.upper_road() + 8.0] {
                    let x = p + dx + s;
                    block(
                        paint,
                        Vec3::new(x - POST_M / 2.0, y - POST_M / 2.0, z0),
                        Vec3::new(x + POST_M / 2.0, y + POST_M / 2.0, z1),
                    );
                }
            }
        }
    }
    // The bracing across the top chords at every other panel point.
    if lod != Lod::Far {
        for (i, &x) in xs.iter().enumerate() {
            if i % 2 == 0 {
                let y = c.top(x);
                wire(
                    paint,
                    Vec3::new(x + s, y, z0),
                    Vec3::new(x + s, y, z1),
                    web_r,
                );
            }
        }
    }
}

/// The piers' boxes: each from below the base to the bottom chord.
fn pier_boxes(c: &Cantilever) -> Vec<(Vec3, Vec3)> {
    let s = c.shift;
    c.piers_x()
        .into_iter()
        .map(|p| {
            (
                Vec3::new(p - c.pier.x / 2.0 + s, -FOOTING_M, -c.pier.y / 2.0),
                Vec3::new(
                    p + c.pier.x / 2.0 + s,
                    c.bottom - CHORD_M.y / 2.0,
                    c.pier.y / 2.0,
                ),
            )
        })
        .collect()
}

/// The anchorages' boxes and the approach viaducts' piers.
fn base_boxes(c: &Cantilever) -> Vec<(Vec3, Vec3)> {
    let s = c.shift;
    let [a0, a1] = c.anchors_x();
    let [e0, e1] = c.ends_x();
    let hw = c.deck_w / 2.0;
    let mut out = vec![
        (
            Vec3::new(a0 - c.anchorage + s, -FOOTING_M, -hw),
            Vec3::new(a0 + s, c.upper_road() - DECK_THICK_M, hw),
        ),
        (
            Vec3::new(a1 + s, -FOOTING_M, -hw),
            Vec3::new(a1 + c.anchorage + s, c.upper_road() - DECK_THICK_M, hw),
        ),
    ];
    for (from, to) in [(e0, a0 - c.anchorage), (a1 + c.anchorage, e1)] {
        let n = ((to - from) / APPROACH_PIER_STEP_M).floor() as usize;
        for i in 1..n {
            let x = from + (to - from) * i as f32 / n as f32;
            let top = c.approach_road(x) - APPROACH_DEPTH_M;
            if top < 2.0 {
                continue;
            }
            out.push((
                Vec3::new(x - APPROACH_PIER_M / 2.0 + s, -FOOTING_M, -hw * 0.6),
                Vec3::new(x + APPROACH_PIER_M / 2.0 + s, top, hw * 0.6),
            ));
        }
    }
    out
}

fn masonry(m: &mut Model, c: &Cantilever) {
    let granite = m.part(GRANITE);
    for (lo, hi) in pier_boxes(c).into_iter().chain(base_boxes(c)) {
        block(granite, lo, hi);
    }
}

fn decks(m: &mut Model, c: &Cantilever) {
    let s = c.shift;
    let [a0, a1] = c.anchors_x();
    let [e0, e1] = c.ends_x();
    let [z0, z1] = c.trusses;
    let hw = c.deck_w / 2.0;
    let inner = (z1 - z0) / 2.0 - CHORD_M.x;
    let road = m.part(ROAD);
    let main: Vec<f32> = samples(a0, a1, SEGMENT_M).iter().map(|x| x + s).collect();
    // The lower deck, the whole width, on the bottom chords; the upper deck inside the trusses.
    let lower = c.bottom + CHORD_M.y / 2.0 + DECK_THICK_M;
    ribbon(
        road,
        &main,
        (z0 + z1) / 2.0,
        hw,
        |_| lower,
        |_| lower - DECK_THICK_M,
    );
    let upper = c.upper_road();
    ribbon(
        road,
        &main,
        (z0 + z1) / 2.0,
        inner,
        |_| upper,
        |_| upper - DECK_THICK_M,
    );
    let paint = m.part(c.paint);
    for (from, to) in [(e0, a0 - c.anchorage), (a1 + c.anchorage, e1)] {
        let xs: Vec<f32> = samples(from, to, SEGMENT_M).iter().map(|x| x + s).collect();
        ribbon(
            paint,
            &xs,
            0.0,
            hw,
            |x| c.approach_road(x - s),
            |x| c.approach_road(x - s) - APPROACH_DEPTH_M,
        );
    }
}

fn colliders(m: &mut Model, c: &Cantilever) {
    let s = c.shift;
    let add = |m: &mut Model, lo: Vec3, hi: Vec3| m.collide((lo + hi) / 2.0, hi - lo);
    let [a0, a1] = c.anchors_x();
    let [z0, z1] = c.trusses;
    let hw = c.deck_w / 2.0;
    let cw = CHORD_M.x / 2.0;
    // The trusses, piece by piece: from the bottom chord to the top chord's highest point in the
    // piece.
    let xs = samples(a0, a1, COLLIDER_M);
    for w in xs.windows(2) {
        let (x0, x1) = (w[0], w[1]);
        let hi = c.top(x0).max(c.top(x1)).max(c.top((x0 + x1) / 2.0)) + CHORD_M.y / 2.0;
        for z in [z0, z1] {
            add(
                m,
                Vec3::new(x0 + s, c.bottom - CHORD_M.y / 2.0, z - cw),
                Vec3::new(x1 + s, hi, z + cw),
            );
        }
        // The decks between and beside the trusses.
        add(
            m,
            Vec3::new(x0 + s, c.bottom - CHORD_M.y / 2.0, -hw),
            Vec3::new(x1 + s, c.upper_road() + 1.0, hw),
        );
    }
    for (lo, hi) in pier_boxes(c) {
        add(m, lo, hi);
    }
    // The towers' posts over each pier.
    for p in c.piers_x() {
        add(
            m,
            Vec3::new(p - c.pier.x / 4.0 - POST_M + s, c.bottom, z0 - POST_M),
            Vec3::new(p + c.pier.x / 4.0 + POST_M + s, c.finial, z1 + POST_M),
        );
    }
    for (lo, hi) in base_boxes(c) {
        add(m, lo, hi);
    }
    // The approach roads, in pieces stepping down to the streets.
    let [e0, e1] = c.ends_x();
    for (from, to) in [(e0, a0 - c.anchorage), (a1 + c.anchorage, e1)] {
        let xs = samples(from, to, COLLIDER_M);
        for w in xs.windows(2) {
            let (x0, x1) = (w[0], w[1]);
            let top = c.approach_road(x0).max(c.approach_road(x1)) + 1.0;
            let bot = c.approach_road(x0).min(c.approach_road(x1)) - APPROACH_DEPTH_M;
            add(m, Vec3::new(x0 + s, bot, -hw), Vec3::new(x1 + s, top, hw));
        }
    }
}

#[cfg(test)]
#[path = "cantilevers_tests.rs"]
mod tests;
