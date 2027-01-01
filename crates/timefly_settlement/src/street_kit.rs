//! Shared street geometry primitives, constants, and the [`Ground`] trait used across street
//! detail, paving, roads, signs, trees, billboards, climbers, and troughs.

use std::f64::consts::PI;

use bevy_math::{DVec2, Quat, Vec3};
use timefly_core::settlement::city::cycle_colours::LaneColour;
use timefly_core::settlement::city::street_detail::{
    CYCLE_TRACK_M, Cycle, Sides, Sidewalk, Style, sidewalk_m,
};
use timefly_geom::Builder;

/// Default concrete pavement colour (sRGB).
pub const CONCRETE: [u8; 3] = [176, 172, 164];

/// Paint's rise over the carriageway (m), enough to keep it off the road's strip.
pub(crate) const PAINT_RISE: f32 = 0.04;
/// The rise (m) of paint that can lie over a coloured cycle lane: the lane's line and symbols, and
/// crossings.
pub(crate) const MARK_RISE: f32 = PAINT_RISE + 0.02;
/// How far (m) from a canal's water a made-up block's pavement stops: at the back of the canal's
/// own stone edge.
pub const CANAL_CLEAR_M: f64 = timefly_core::landmarks::marks::QUAY_EDGE_M;

pub(crate) const SIDEWALK: [u8; 3] = CONCRETE;
pub(crate) const KERB: [u8; 3] = [150, 148, 143];
pub(crate) const TRACK: [u8; 3] = [92, 92, 90];
pub(crate) const RED_TRACK: [u8; 3] = [146, 74, 62];
pub(crate) const GREEN_TRACK: [u8; 3] = [64, 146, 84];
pub(crate) const BLUE_TRACK: [u8; 3] = [52, 118, 168];
/// The cycle tracks and lanes, asphalt whatever its colour.
pub const CYCLE_PAVING: [[u8; 3]; 4] = [TRACK, RED_TRACK, GREEN_TRACK, BLUE_TRACK];

/// The paint of cycle lanes of a `colour`.
pub(crate) fn lane_paint(colour: LaneColour) -> [u8; 3] {
    match colour {
        LaneColour::Red => RED_TRACK,
        LaneColour::Green => GREEN_TRACK,
        LaneColour::Blue => BLUE_TRACK,
    }
}

pub(crate) const PAINT: [u8; 3] = [228, 226, 218];

/// One street at a junction (or the street a node lies on): its direction away from the node,
/// its half width (m), whether traffic on it reaches the node (one-way away from it: no), and its
/// sidewalk's width on its left and right as seen leaving the node.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Arm {
    pub dir: DVec2,
    pub half: f64,
    pub inbound: bool,
}

/// A street's sides as drawn: each side's sidewalk width (m, 0 for none) and cycle lane, from
/// the way's left, then its right (as `Sides` reads them).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Kerbs {
    pub sidewalk_m: [f64; 2],
    /// Whether the map doesn't tell that a side's sidewalk is there, at the kerb: a divided
    /// street's middle has none.
    pub guessed: [bool; 2],
    /// Whether people walk along it: on its own sidewalks or on ones mapped as paths beside it.
    pub walked: bool,
    pub cycle: [Cycle; 2],
    /// Whether a cycleway beside it is mapped as a path of its own.
    pub cycle_path: bool,
    /// The colour its cycle lanes and tracks are surfaced in, where they are ([`Style::lanes`]),
    /// and the one that carries them across a side street, where there is one.
    pub surface: Option<[u8; 3]>,
    pub crossing: Option<[u8; 3]>,
    /// The paint of its sidewalks ([`crate::paving::walk_paint`]).
    pub paving: [u8; 3],
}

/// The kerbs of a street `width` m wide tagged `sides` (by side: is it a city street
/// (`urban`)?), where traffic keeps left (`left_hand`).
pub fn kerbs(width: f64, sides: Sides, urban: bool, style: Style) -> Kerbs {
    let side = |left: bool| match sides.sidewalk(left) {
        Sidewalk::Yes => sidewalk_m(width, true).unwrap_or(0.0),
        Sidewalk::Unknown if urban => sidewalk_m(width, false).unwrap_or(0.0),
        _ => 0.0,
    };
    let cycle = |left: bool| match sides.cycle(left, style.left_hand()) {
        // A shared bus lane and a separately mapped cycleway draw nothing here.
        Cycle::BusLane | Cycle::Separate => Cycle::None,
        c => c,
    };
    Kerbs {
        sidewalk_m: [side(true), side(false)],
        guessed: [true, false].map(|left| sides.sidewalk(left) != Sidewalk::Yes),
        walked: [true, false]
            .into_iter()
            .any(|left| side(left) > 0.0 || sides.sidewalk(left) == Sidewalk::Separate),
        cycle: [cycle(true), cycle(false)],
        cycle_path: [true, false]
            .into_iter()
            .any(|left| sides.cycle(left, style.left_hand()) == Cycle::Separate),
        surface: style.lanes().map(lane_paint),
        crossing: style.lane_crossings().map(lane_paint),
        paving: SIDEWALK,
    }
}

impl Kerbs {
    /// How far (m) out from the carriageway's edge the wider side reaches.
    pub fn width_m(&self) -> f64 {
        let track = |c| {
            if c == Cycle::Track {
                CYCLE_TRACK_M
            } else {
                0.0
            }
        };
        (0..2)
            .map(|k| self.sidewalk_m[k] + track(self.cycle[k]))
            .fold(0.0, f64::max)
    }

    pub fn any(&self) -> bool {
        self.sidewalk_m.iter().any(|&w| w > 0.0) || self.cycle.iter().any(|&c| c != Cycle::None)
    }
}

/// How far (m) from the node a street `arm` cuts its kerbs back: to the kerb line of the widest
/// other street, met at its angle (at most three of its half widths). A street carrying straight
/// on (within 15°) doesn't cut it.
pub fn trim_m(arm: &Arm, others: &[Arm]) -> f64 {
    others
        .iter()
        .filter(|o| o.dir.perp_dot(arm.dir).abs() >= 0.26)
        .map(|o| {
            let sin = o.dir.perp_dot(arm.dir).abs().max(0.33);
            o.half / sin
        })
        .fold(0.0, f64::max)
}

/// The ground under `p` and the carriageway's top there, which the pieces sit on.
pub trait Ground {
    fn ground(&self, p: DVec2) -> f32;
    /// The carriageway's top at `p` (the drawn road's rise over the ground).
    fn road(&self, p: DVec2) -> f32 {
        self.ground(p) + 0.23
    }
    /// [`Self::road`] and [`Self::ground`] at `p`, from one terrain sample where they share it.
    fn road_and_ground(&self, p: DVec2) -> (f32, f32) {
        (self.road(p), self.ground(p))
    }
    /// Whether a canal's water lies within `reach_m` of `p`.
    fn canal_within(&self, _p: DVec2, _reach_m: f64) -> bool {
        false
    }
    /// Whether an outdoor escalator stands at `p`.
    fn escalator_at(&self, _p: DVec2) -> bool {
        false
    }
}

pub(crate) fn v3(p: DVec2, y: f32) -> Vec3 {
    Vec3::new(p.x as f32, y, p.y as f32)
}

/// The yaw (local) of a horizontal direction `d`.
pub(crate) fn yaw(d: DVec2) -> f32 {
    (-d.y).atan2(d.x) as f32
}

/// The street a point lies on: its centreline from `a` to `b`, half width, and the street's kerbs.
#[derive(Copy, Clone, Debug)]
pub struct Street {
    pub a: DVec2,
    pub b: DVec2,
    pub half: f64,
    pub kerbs: Kerbs,
    pub one_way: bool,
}

impl Street {
    pub(crate) fn axis(&self) -> DVec2 {
        (self.b - self.a).normalize_or_zero()
    }
    /// The nearest point on the centreline to `p`, and the distance to it.
    pub(crate) fn nearest(&self, p: DVec2) -> (DVec2, f64) {
        let d = self.b - self.a;
        let t = ((p - self.a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
        let q = self.a + d * t;
        (q, q.distance(p))
    }
}

/// A junction (or a street node): its place and its streets.
#[derive(Clone, Debug)]
pub struct Junction {
    pub at: DVec2,
    pub arms: Vec<Arm>,
}

/// The kerb corners round `junction`: between each street and the next counter-clockwise, the
/// point where their kerb lines meet, and the yaw pointing out into the corner.
pub(crate) fn corners(junction: &Junction) -> Vec<(DVec2, DVec2, usize, usize)> {
    let mut order: Vec<usize> = (0..junction.arms.len()).collect();
    let angle = |a: &Arm| a.dir.y.atan2(a.dir.x);
    order.sort_by(|&i, &j| angle(&junction.arms[i]).total_cmp(&angle(&junction.arms[j])));
    let mut out = Vec::new();
    for k in 0..order.len() {
        let (i, j) = (order[k], order[(k + 1) % order.len()]);
        let (a, b) = (&junction.arms[i], &junction.arms[j]);
        let mut turn = b.dir.y.atan2(b.dir.x) - a.dir.y.atan2(a.dir.x);
        if turn <= 0.0 {
            turn += 2.0 * PI;
        }
        if !(0.45..PI * 0.95).contains(&turn) {
            // Skip straight-through sides (a T's top) and acute slivers that fling poles far out.
            continue;
        }
        let bis = (a.dir + b.dir).normalize_or(a.dir.perp());
        let sin = (turn * 0.5).sin().max(0.2);
        // The kerbs' meeting point, `half / sin(θ/2)` out along the bisector for equal halves.
        let reach = a.half.max(b.half) / sin;
        out.push((junction.at + bis * reach, bis, i, j));
    }
    out
}

/// A quad wound to face up: counter-clockwise seen from above, so `(c - a) × (d - a)` points up
/// (the builder's outward side, [`Builder::cuboid`]). Wound the other way, the sidewalks' tops
/// and the road paint faced down and were culled: only the kerbs' faces and the sidewalks'
/// backs stood, as pairs of low walls along the streets (Governors Island bug shot, 2026-12-18).
pub(crate) fn quad_up(b: &mut Builder, [a, c, d, e]: [Vec3; 4]) {
    let up = (c - a).cross(d - a).y > 0.0;
    let q = if up { [a, c, d, e] } else { [a, e, d, c] };
    b.add(&q, &[[0, 1, 2], [0, 2, 3]]);
}

pub(crate) fn turn(yaw: f32) -> Quat {
    Quat::from_rotation_y(yaw)
}

/// Deterministic spatial hash in `[0.0, 1.0)` quantised to a 1 m grid.
pub(crate) fn hash_at(p: DVec2, salt: u32) -> f64 {
    let x = p.x.round() as i64 as u64;
    let z = p.y.round() as i64 as u64;
    let mut h = x
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(z.wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add(u64::from(salt).wrapping_mul(0x94D0_49BB_1331_11EB));
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    (h >> 11) as f64 / ((1u64 << 53) as f64)
}
