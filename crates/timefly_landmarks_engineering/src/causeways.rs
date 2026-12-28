//! Causeways (landmark plan D8 "tidal flats", Task 19): a road over the flats on a stone-faced
//! embankment, or on a deck carried by piles where the water must pass (`causeway`). Mont-
//! Saint-Michel's 1879 causeway and the 2014 dike-road and bridge that replaced it; the
//! causeways across Lake Texcoco to Tenochtitlan, their cuts spanned by timber bridges.
//!
//! Model space as [`super::models`]: `+x` along the footprint from its first end (the mount)
//! to its second (the mainland), `+z` across, `+y` up from the water (the entry's fixed ground
//! height). The course is a line of `[x, z, top]` points; where it reaches the mainland it
//! ramps to the drawn ground the shell reports (`approach_end_m`).

use crate::prelude::*;
use timefly_core::landmarks::params::bridges::{Causeway as CausewayParams, Facing, Road};

use super::Seat;
use super::models::{Finish, Lod, Model};
use super::parts::{face, wire};

/// The embankment's stone facing, or a dike's grassed slopes, and the roads on it.
const FACING: [u8; 3] = [138, 132, 120];
const GRASSED: [u8; 3] = [102, 124, 70];
const GRAVEL: [u8; 3] = [160, 150, 126];
const ASPHALT: [u8; 3] = [86, 86, 88];
/// The bridge's deck (oak boards on steel) and its piles.
const DECK: [u8; 3] = [150, 130, 104];
const PILE: [u8; 3] = [110, 112, 116];
/// A cut's timber bridge stands on wooden posts.
const POST: [u8; 3] = [96, 78, 58];

/// How far (m) the embankment and the piles reach below the water.
const FOOTING_M: f32 = 1.5;
/// The embankment's sides fall this far out per metre down.
const BATTER: f32 = 1.2;
/// The deck's depth (m), the piles' spacing along it (m) and radius (m), the railings' height.
const DECK_DEPTH_M: f32 = 0.9;
const PILE_STEP_M: f32 = 11.0;
const PILE_R_M: f32 = 0.35;
const RAIL_M: f32 = 1.1;
/// The ramp to the mainland runs over this length (m) of the course's last stretch.
const RAMP_M: f32 = 90.0;
/// Collider pieces are at most this long (m).
const PIECE_M: f32 = 20.0;

struct Causeway {
    course: Vec<Vec3>,
    /// The course's points from `jetty.0` to `jetty.1` stand on piles.
    jetty: Option<(usize, usize)>,
    /// So do those of each bridge over a cut in the bank.
    bridges: Vec<(usize, usize)>,
    /// Nothing stands between the points of each breach.
    breaches: Vec<(usize, usize)>,
    width: f32,
    road: [u8; 3],
    facing: [u8; 3],
}

impl Causeway {
    fn road_finish(&self) -> Finish {
        if self.road == ASPHALT {
            Finish::Asphalt
        } else {
            Finish::Matte
        }
    }

    fn from_params(params: &CausewayParams, seat: &Seat) -> Option<Causeway> {
        let mut course: Vec<Vec3> = params
            .course_m
            .iter()
            .map(|&[x, z, y]| Vec3::new(x, y, z))
            .collect();
        let jetty = params.jetty.map(|[a, b]| (a as usize, b as usize));
        let spans = |s: &[[u32; 2]]| -> Vec<(usize, usize)> {
            s.iter().map(|&[a, b]| (a as usize, b as usize)).collect()
        };
        let (bridges, breaches) = (spans(&params.bridges), spans(&params.breaches));
        let road = match params.road {
            Road::Gravel => GRAVEL,
            Road::Asphalt => ASPHALT,
        };
        let facing = match params.facing {
            Facing::Stone => FACING,
            Facing::Grass => GRASSED,
        };
        let width = params.width_m;
        // Both roads finish with a long straight embankment. Split it at
        // the foot of the ramp so raising the mainland end leaves the ford,
        // jetty and the far end of the 1879 road at their surveyed heights.
        if let Some([_, end]) = seat.approach_end_m
            && let &[.., a, b] = course.as_slice()
            && end > b.y
        {
            let last = course.len() - 1;
            let length = (b - a).xz().length();
            let spans = jetty.iter().chain(&bridges).chain(&breaches);
            if length > RAMP_M + 0.1 && spans.clone().all(|&(_, j)| j < last) {
                course.insert(last, b.lerp(a, RAMP_M / length));
            }
            *course.last_mut()? = b.with_y(end);
        }
        let c = Causeway {
            jetty,
            bridges,
            breaches,
            width,
            road,
            facing,
            course,
        };
        let ok = c.course.len() >= 2
            && c.course.iter().all(|p| p.is_finite() && p.y > 0.0)
            && c.course
                .windows(2)
                .all(|w| (w[1] - w[0]).xz().length() > 0.1)
            && c.width > 0.0
            && c.jetty
                .iter()
                .chain(&c.bridges)
                .chain(&c.breaches)
                .all(|&(a, b)| a < b && b < c.course.len());
        ok.then_some(c)
    }

    fn on_jetty(&self, i: usize) -> bool {
        self.jetty.is_some_and(|(a, b)| (a..b).contains(&i))
    }

    fn breached(&self, i: usize) -> bool {
        self.breaches.iter().any(|&(a, b)| (a..b).contains(&i))
    }

    fn on_piles(&self, i: usize) -> bool {
        self.jetty
            .iter()
            .chain(&self.bridges)
            .any(|&(a, b)| (a..b).contains(&i))
    }
}

/// A causeway: `course_m` (`[x, z, top]` points from the mount to the mainland), `width_m`,
/// `road` (`gravel` or `asphalt`), `facing` (its sides: `stone`, the default, or a dike's
/// `grass`), `jetty` (`[first, last]`, the course's points between
/// which it stands on piles) and `bridges` (more such spans: short timber bridges over the
/// cuts in a bank) and `breaches` (spans where the bank is gone); the shell adds
/// `approach_end_m`.
pub fn causeway(params: &CausewayParams, seat: &Seat, lod: Lod) -> Option<Model> {
    let c = Causeway::from_params(params, seat)?;
    let mut m = Model::default();
    let half = c.width / 2.0;
    for i in 0..c.course.len() - 1 {
        if c.breached(i) {
            continue;
        }
        let (a, b) = (c.course[i], c.course[i + 1]);
        let along = (b - a).xz().normalize();
        let across = Vec3::new(-along.y, 0.0, along.x);
        let side = |p: Vec3, s: f32, dy: f32| p + across * s + Vec3::Y * dy;
        if c.on_piles(i) {
            let deck = m.part(DECK);
            let top = [
                side(a, -half, 0.0),
                side(b, -half, 0.0),
                side(b, half, 0.0),
                side(a, half, 0.0),
            ];
            face(deck, &top, Vec3::Y);
            let low = top.map(|p| p - Vec3::Y * DECK_DEPTH_M);
            for k in 0..4 {
                let n = (k + 1) % 4;
                let out = (top[k] + top[n]) / 2.0 - (a + b) / 2.0;
                face(deck, &[top[k], top[n], low[n], low[k]], out.with_y(0.0));
            }
            face(deck, &low, Vec3::NEG_Y);
            if lod != Lod::Far {
                let piles = m.part(if c.on_jetty(i) { PILE } else { POST });
                let len = (b - a).xz().length();
                let n = (len / PILE_STEP_M).ceil().max(1.0) as usize;
                for k in 0..n {
                    let p = a.lerp(b, k as f32 / n as f32);
                    for s in [-half + 0.6, half - 0.6] {
                        let top = side(p, s, -DECK_DEPTH_M);
                        wire(piles, top.with_y(-FOOTING_M), top, PILE_R_M);
                    }
                }
                if lod == Lod::Full {
                    for s in [-half, half] {
                        wire(piles, side(a, s, RAIL_M), side(b, s, RAIL_M), 0.06);
                    }
                }
            }
            // Keep the water between piles open at every collision LOD.
            let n = ((b - a).xz().length() / PILE_STEP_M).ceil().max(1.) as usize;
            for k in 0..n {
                let p = a.lerp(b, k as f32 / n as f32);
                for offset in [-half + 0.6, half - 0.6] {
                    let top = side(p, offset, -DECK_DEPTH_M);
                    let height = top.y + FOOTING_M;
                    m.collide(
                        top - Vec3::Y * (height * 0.5),
                        Vec3::new(2. * PILE_R_M, height, 2. * PILE_R_M),
                    );
                }
            }
        } else {
            // The embankment: the road on top, battered stone sides to below the water.
            let road = m.finished_part(c.road_finish(), c.road);
            face(
                road,
                &[
                    side(a, -half, 0.0),
                    side(b, -half, 0.0),
                    side(b, half, 0.0),
                    side(a, half, 0.0),
                ],
                Vec3::Y,
            );
            let facing = m.part(c.facing);
            for s in [-1.0f32, 1.0] {
                let foot = |p: Vec3| {
                    let drop = p.y + FOOTING_M;
                    side(p.with_y(-FOOTING_M), s * (half + drop * BATTER), 0.0)
                };
                face(
                    facing,
                    &[
                        side(a, s * half, 0.0),
                        side(b, s * half, 0.0),
                        foot(b),
                        foot(a),
                    ],
                    across * s + Vec3::Y,
                );
            }
            // Close the ends where the course turns or stops.
            for (p, out) in [(a, -along), (b, along)] {
                let drop = p.y + FOOTING_M;
                let wide = half + drop * BATTER;
                face(
                    facing,
                    &[
                        side(p, -half, 0.0),
                        side(p, half, 0.0),
                        side(p.with_y(-FOOTING_M), wide, 0.0),
                        side(p.with_y(-FOOTING_M), -wide, 0.0),
                    ],
                    Vec3::new(out.x, 0.0, out.y),
                );
            }
        }
        // Colliders in short pieces along the segment, each the box round its stretch of road
        // (not padded along the course: a short bridge's gap stays open between the banks).
        let len = (b - a).xz().length();
        let n = (len / PIECE_M).ceil().max(1.0) as usize;
        let span = (across * half).abs();
        for k in 0..n {
            let p = a.lerp(b, k as f32 / n as f32);
            let q = a.lerp(b, (k + 1) as f32 / n as f32);
            let lo = p.min(q) - span;
            let hi = p.max(q) + span;
            let top = p.y.max(q.y);
            let bottom = if c.on_piles(i) {
                p.y.min(q.y) - DECK_DEPTH_M
            } else {
                -FOOTING_M
            };
            m.collide(
                Vec3::new(
                    (lo.x + hi.x) / 2.0,
                    (top + bottom) / 2.0,
                    (lo.z + hi.z) / 2.0,
                ),
                Vec3::new(hi.x - lo.x, top - bottom, hi.z - lo.z),
            );
        }
    }
    fill_bends(&c, &mut m);
    Some(m)
}

/// Closes the open joint on the outside of each bend of the bank: each stretch is drawn square
/// to its own course, so a turn left a wedge of water between them, about 1.8 m wide at the
/// road's edge at the Tlacopan causeway's 17° bend (the second render pass of PR 857). A
/// triangle of road and a stretch of the battered side fill it.
fn fill_bends(c: &Causeway, m: &mut Model) {
    let half = c.width / 2.0;
    let bank = |i: usize| !c.on_piles(i) && !c.breached(i);
    for i in 1..c.course.len() - 1 {
        if !bank(i - 1) || !bank(i) {
            continue;
        }
        let p = c.course[i];
        let dir = |a: Vec3, b: Vec3| {
            let d = (b - a).xz().normalize();
            (Vec3::new(d.x, 0.0, d.y), Vec3::new(-d.y, 0.0, d.x))
        };
        let ((_, across_in), (along_out, across_out)) =
            (dir(c.course[i - 1], p), dir(p, c.course[i + 1]));
        let turn = across_in.dot(along_out);
        if turn.abs() < 1e-3 {
            continue;
        }
        // The outside of the bend is away from the way it turns.
        let s = -turn.signum();
        let (top_in, top_out) = (p + across_in * half * s, p + across_out * half * s);
        face(
            m.finished_part(c.road_finish(), c.road),
            &[p, top_in, top_out],
            Vec3::Y,
        );
        let wide = half + (p.y + FOOTING_M) * BATTER;
        let foot = p.with_y(-FOOTING_M);
        face(
            m.part(c.facing),
            &[
                top_in,
                top_out,
                foot + across_out * wide * s,
                foot + across_in * wide * s,
            ],
            (across_in + across_out) * s + Vec3::Y,
        );
    }
}

#[cfg(test)]
#[path = "causeways_tests.rs"]
mod tests;
