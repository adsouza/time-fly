//! Causeways (landmark plan D8 "tidal flats", Task 19): a road over the flats on a stone-faced
//! embankment, or on a deck carried by piles where the water must pass (`causeway`). Mont-
//! Saint-Michel's 1879 causeway and the 2014 dike-road and bridge that replaced it.
//!
//! Model space as [`super::models`]: `+x` along the footprint from its first end (the mount)
//! to its second (the mainland), `+z` across, `+y` up from the water (the entry's fixed ground
//! height). The course is a line of `[x, z, top]` points; where it reaches the mainland it
//! ramps to the drawn ground the shell reports (`approach_end_m`).

use bevy::prelude::*;
use serde_json::{Map, Value};

use super::bridges::pair;
use super::models::{Lod, Model, num, text};
use super::parts::{face, wire};

/// The embankment's stone facing, or a dike's grassed slopes, and the roads on it.
const FACING: [u8; 3] = [138, 132, 120];
const GRASSED: [u8; 3] = [102, 124, 70];
const GRAVEL: [u8; 3] = [160, 150, 126];
const ASPHALT: [u8; 3] = [86, 86, 88];
/// The bridge's deck (oak boards on steel) and its piles.
const DECK: [u8; 3] = [150, 130, 104];
const PILE: [u8; 3] = [110, 112, 116];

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
    width: f32,
    road: [u8; 3],
    facing: [u8; 3],
}

impl Causeway {
    fn from_params(params: &Map<String, Value>) -> Option<Causeway> {
        let mut course: Vec<Vec3> = params
            .get("course_m")?
            .as_array()?
            .iter()
            .map(|p| match p.as_array()?.as_slice() {
                [x, z, y] => Some(Vec3::new(
                    x.as_f64()? as f32,
                    y.as_f64()? as f32,
                    z.as_f64()? as f32,
                )),
                _ => None,
            })
            .collect::<Option<_>>()?;
        let jetty = match params.get("jetty") {
            None => None,
            Some(_) => {
                let [a, b] = pair(params, "jetty")?;
                Some((a as usize, b as usize))
            }
        };
        let road = match text(params, "road")? {
            "gravel" => GRAVEL,
            "asphalt" => ASPHALT,
            _ => return None,
        };
        let facing = match params.get("facing") {
            None => FACING,
            Some(v) => match v.as_str()? {
                "stone" => FACING,
                "grass" => GRASSED,
                _ => return None,
            },
        };
        let width = num(params, "width_m")?;
        // Ramp the mainland end up to the drawn ground.
        if let Some([_, end]) = pair(params, "approach_end_m")
            && let Some(last) = course.last().copied()
            && end > last.y
        {
            let total = course
                .windows(2)
                .map(|w| (w[1] - w[0]).xz().length())
                .sum::<f32>();
            let mut along = 0.0;
            let n = course.len();
            for i in 0..n {
                if i > 0 {
                    along += (course[i] - course[i - 1]).xz().length();
                }
                let t = ((along - (total - RAMP_M)) / RAMP_M).clamp(0.0, 1.0);
                course[i].y = course[i].y.max(last.y + (end - last.y) * t);
            }
        }
        let c = Causeway {
            jetty,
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
            && c.jetty.is_none_or(|(a, b)| a < b && b < c.course.len());
        ok.then_some(c)
    }

    fn on_piles(&self, i: usize) -> bool {
        self.jetty.is_some_and(|(a, b)| (a..b).contains(&i))
    }
}

/// A causeway: `course_m` (`[x, z, top]` points from the mount to the mainland), `width_m`,
/// `road` (`gravel` or `asphalt`), `facing` (its sides: `stone`, the default, or a dike's
/// `grass`), and `jetty` (`[first, last]`, the course's points between
/// which it stands on piles); the shell adds `approach_end_m`.
pub fn causeway(params: &Map<String, Value>, lod: Lod) -> Option<Model> {
    let c = Causeway::from_params(params)?;
    let mut m = Model::default();
    let half = c.width / 2.0;
    for i in 0..c.course.len() - 1 {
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
                let piles = m.part(PILE);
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
            let road = m.part(c.road);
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
        // Colliders in short pieces along the segment.
        let len = (b - a).xz().length();
        let n = (len / PIECE_M).ceil().max(1.0) as usize;
        for k in 0..n {
            let p = a.lerp(b, k as f32 / n as f32);
            let q = a.lerp(b, (k + 1) as f32 / n as f32);
            let lo = p.min(q) - Vec3::new(half, 0.0, half);
            let hi = p.max(q) + Vec3::new(half, 0.0, half);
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
    Some(m)
}

#[cfg(test)]
#[path = "causeways_tests.rs"]
mod tests;
