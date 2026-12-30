//! Who is in the water of a pool, a lagoon or a spring on a warm day, and on its edge.
use std::f32::consts::TAU;

use bevy_math::prelude::*;

use crate::geometry::bathers::{Act, Bather, Fashion, Kind};
use crate::geometry::people::roll;
use crate::parts::within;
use crate::world::radial;

/// The water is shared out in squares this large (m), so that nobody swims into anybody.
const CELL_M: f32 = 5.6;
/// How far from the middle of theirs people get (m).
pub const REACH_M: f32 = 2.5;

/// What people come to a water for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Water {
    /// To swim and to play.
    Swim,
    /// To swim where nobody can stand.
    Deep,
    /// For small children.
    Wade,
    /// To stand about in, warm.
    Soak,
}

/// A water with people in it.
#[derive(Clone, Copy, Debug)]
pub struct Bath {
    pub water: Water,
    /// How high its surface is, and how far under it the floor (m).
    pub level: f32,
    pub deep: f32,
    /// The first age that people came in.
    pub since: Fashion,
}

/// The number that whoever is at `p` picks who they are by.
pub fn seed(p: Vec2) -> u64 {
    let part = |v: f32| u64::from((v * 16.).round() as i32 as u32);
    part(p.x) << 32 | part(p.y)
}

/// Someone at `p`, `y` high, who faces along `way`.
pub fn someone(p: Vec2, y: f32, way: Vec2, (act, kind): (Act, Kind), since: Fashion) -> Bather {
    Bather {
        at: Vec3::new(p.x, y, p.y),
        yaw: (-way.y).atan2(way.x),
        act,
        kind,
        seed: seed(p),
        since,
    }
}

/// A spot on the edge of a water: which way the edge runs, and which way the water is.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub p: Vec2,
    pub along: Vec2,
    pub inward: Vec2,
}

/// Spots every `step` m round the edge `ring` of a water, clear of its sharp corners.
pub fn round_the_edge(ring: &[Vec2], step: f32) -> Vec<Spot> {
    let mut out = Vec::new();
    // How far on the next one is.
    let mut next = 0.5 * step;
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
        let long = a.distance(b);
        let along = (b - a).normalize_or_zero();
        let mut inward = along.perp();
        if !within(ring, a.midpoint(b) + 0.1 * inward) {
            inward = -inward;
        }
        while next < long {
            // Short sides are pieces of a curve.
            let t = if long > 4. {
                next.clamp(1., long - 1.75)
            } else {
                next
            };
            out.push(Spot {
                p: a + t * along,
                along,
                inward,
            });
            next += step;
        }
        next -= long;
    }
    out
}

impl Bath {
    fn add(&self, out: &mut Vec<Bather>, p: Vec2, way: Vec2, who: (Act, Kind)) {
        out.push(someone(p, self.level, way, who, self.since));
    }

    /// People here and there between `lo` and `hi` where it is `open` water: about this many
    /// groups of one to three.
    pub fn mill(
        &self,
        out: &mut Vec<Bather>,
        [lo, hi]: [Vec2; 2],
        open: impl Fn(Vec2) -> bool,
        groups: f32,
    ) {
        let count = ((hi - lo) / CELL_M).floor().max(Vec2::ONE);
        let cell = (hi - lo) / count;
        let mut free = Vec::new();
        for i in 0..count.x as usize {
            for k in 0..count.y as usize {
                let p = lo + cell * Vec2::new(i as f32 + 0.5, k as f32 + 0.5);
                if (0..8).all(|a| open(p + REACH_M * radial(a, 8))) {
                    free.push(p);
                }
            }
        }
        let share = (groups / free.len() as f32).min(0.7);
        for p in free {
            if roll(seed(p), 301) < share {
                self.group(out, p);
            }
        }
    }

    /// [`Self::mill`] inside `ring`.
    pub fn mill_in(&self, out: &mut Vec<Bather>, ring: &[Vec2], groups: f32) {
        let ends = (ring.iter()).fold([Vec2::MAX, Vec2::MIN], |[lo, hi], p| {
            [lo.min(*p), hi.max(*p)]
        });
        self.mill(out, ends, |p| within(ring, p), groups);
    }

    /// One to three people about `p`.
    fn group(&self, out: &mut Vec<Bather>, p: Vec2) {
        let r = |salt| roll(seed(p), salt);
        let (deep, water) = (self.deep, self.water);
        let way = Vec2::from_angle(TAU * r(302));
        let alone = |out: &mut Vec<Bather>, act| self.add(out, p, way, (act, Kind::Adult));
        let kind = r(303);
        let round = Act::Round {
            radius: 1.3 + 0.7 * r(304),
        };
        match water {
            Water::Deep if kind < 0.35 => alone(out, round),
            Water::Deep if kind < 0.5 => alone(out, Act::Float),
            Water::Deep => {
                for side in [-0.9, 0.9] {
                    self.add(out, p + side * way, -side * way, (Act::Tread, Kind::Adult));
                }
            }
            Water::Swim if kind < 0.28 => alone(out, round),
            Water::Swim if kind < 0.4 => alone(out, Act::Float),
            Water::Soak if kind < 0.12 && deep > 0.8 => alone(out, Act::Float),
            Water::Soak if kind < 0.3 => alone(out, Act::Stand { deep }),
            // Two children throw water at each other.
            Water::Swim | Water::Wade if kind < 0.68 => {
                for side in [-0.95, 0.95] {
                    let who = (Act::Splash { deep }, Kind::Child);
                    self.add(out, p + side * way, -side * way, who);
                }
            }
            _ => {
                let n = 2 + usize::from(r(305) < 0.5);
                let small_share = match water {
                    Water::Wade => 1.,
                    Water::Soak => 0.12,
                    _ => 0.4,
                };
                for k in 0..n {
                    let from = radial(k, n).rotate(way) * 0.85;
                    let small = k > 0 && r(306 + k as u64) < small_share;
                    let who = if small { Kind::Child } else { Kind::Adult };
                    self.add(out, p + from, -from, (Act::Stand { deep }, who));
                }
            }
        }
    }

    /// People on the edge `ring` of the water, `high` over it, with their feet in: about `most`.
    pub fn perch(&self, out: &mut Vec<Bather>, ring: &[Vec2], high: f32, most: usize) {
        let mid = ring.iter().copied().sum::<Vec2>() / ring.len() as f32;
        let mut left = most;
        for Spot { p, along, inward } in round_the_edge(ring, 6.5) {
            if left == 0 || roll(seed(p), 311) > 0.32 {
                continue;
            }
            left -= 1;
            let child = roll(seed(p), 312) < 0.4;
            let kind = if child { Kind::Child } else { Kind::Adult };
            self.add(out, p, inward, (Act::Sit { high }, kind));
            // Often with a friend.
            if roll(seed(p), 313) < 0.5 && p.distance(mid) > 1. {
                self.add(out, p + 0.75 * along, inward, (Act::Sit { high }, kind));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPRING: Bath = Bath {
        water: Water::Soak,
        level: 2.,
        deep: 1.2,
        since: Fashion::Seventies,
    };

    #[test]
    fn people_stay_in_open_water_and_nobody_splashes_in_a_warm_one() {
        let ends = [Vec2::splat(-40.), Vec2::splat(40.)];
        let mut all = Vec::new();
        SPRING.mill(&mut all, ends, |p| p.length() < 35., 20.);
        assert!((15..70).contains(&all.len()), "{}", all.len());
        for one in &all {
            assert!(one.at.xz().length() < 35. && one.at.y == 2.);
            assert!(!one.act.splashes() && one.since == Fashion::Seventies);
        }
        // Nobody comes where there is no room.
        let mut none = Vec::new();
        SPRING.mill(&mut none, ends, |_| false, 20.);
        assert!(none.is_empty());
    }

    #[test]
    fn those_on_the_edge_face_the_water() {
        let ring = [[0., 0.], [60., 0.], [60., 40.], [0., 40.]].map(Vec2::from);
        let mut all = Vec::new();
        SPRING.perch(&mut all, &ring, 0.2, 9);
        assert!((3..=18).contains(&all.len()), "{}", all.len());
        for one in &all {
            let ahead = one.at + Quat::from_rotation_y(one.yaw) * Vec3::X;
            assert!(within(&ring, ahead.xz()), "{one:?}");
        }
    }

    #[test]
    fn a_curved_edge_has_as_many_spots_as_a_straight_one() {
        let round: Vec<Vec2> = (0..40).map(|k| 16. * radial(k, 40)).collect();
        let spots = round_the_edge(&round, 5.);
        assert!((19..=21).contains(&spots.len()), "{}", spots.len());
        for Spot { p, inward, .. } in spots {
            assert!(inward.dot(-p.normalize()) > 0.95, "{p}");
        }
    }
}
