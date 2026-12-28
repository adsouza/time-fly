//! The walk of an animal that lives on both sides of the water's edge: down the bank, into the
//! water until it floats, and back up again, resting at either end. A walk is laid once along a
//! straight way over the ground as it is drawn ([`seek`]) and then gives the animal's place at any
//! time ([`ShoreWalk::pose`]), feet on the ground all the way.

use crate::region::grid::RegionGrid;
use crate::terrain::{LodSettings, blended_water, drawn_ground_m};
use bevy_math::{DVec2, DVec3};
use std::f64::consts::{PI, TAU};

/// The ground on the way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// The height of the ground, or of the bed (m).
    pub ground_m: f64,
    /// The height of the water over it (m), if there is any.
    pub level_m: Option<f64>,
}

impl Spot {
    /// How deep the water is (m); 0 on dry ground.
    pub fn depth_m(&self) -> f64 {
        self.level_m.map_or(0.0, |l| (l - self.ground_m).max(0.0))
    }
}

/// How an animal goes about its walk.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gait {
    /// How fast it walks, and swims (m/s).
    pub walk_mps: f64,
    pub swim_mps: f64,
    /// How long it rests ashore and in the water, and takes to turn round (s).
    pub ashore_s: f64,
    pub afloat_s: f64,
    pub turn_s: f64,
    /// How far its feet are under the surface when it swims (m); `None` for one that only walks.
    pub draft_m: Option<f64>,
    /// Goes sideways, like a crab, and so never turns.
    pub sideways: bool,
    /// How far from the water's edge it rests ashore (m).
    pub ashore_m: f64,
    /// The water it goes out to, and the least that will do (m deep).
    pub deep_m: f64,
    pub least_m: f64,
    /// How far it swims on through water that deep (m).
    pub swim_m: f64,
    /// The longest way it takes (m).
    pub reach_m: f64,
    /// Half the length it stands on (m), which the ground's slope is taken over.
    pub half_m: f64,
    /// How far apart the points of its way are (m).
    pub step_m: f64,
}

/// A nesting sea turtle, which drags itself over the sand and flies through the water.
pub const SEA_TURTLE: Gait = Gait {
    walk_mps: 0.22,
    swim_mps: 0.7,
    ashore_s: 22.0,
    afloat_s: 9.0,
    turn_s: 9.0,
    draft_m: Some(0.34),
    sideways: false,
    ashore_m: 6.0,
    deep_m: 0.75,
    least_m: 0.4,
    swim_m: 0.0,
    reach_m: 40.0,
    half_m: 0.4,
    step_m: 0.5,
};
/// A turtle of ponds and slow rivers.
pub const POND_TURTLE: Gait = Gait {
    walk_mps: 0.13,
    swim_mps: 0.3,
    ashore_s: 16.0,
    turn_s: 4.0,
    draft_m: Some(0.09),
    ashore_m: 2.0,
    deep_m: 0.6,
    least_m: 0.15,
    reach_m: 20.0,
    half_m: 0.13,
    step_m: 0.25,
    ..SEA_TURTLE
};
/// A shore crab.
pub const CRAB: Gait = Gait {
    walk_mps: 0.32,
    swim_mps: 0.32,
    ashore_s: 3.5,
    afloat_s: 5.0,
    turn_s: 0.0,
    draft_m: None,
    sideways: true,
    ashore_m: 1.0,
    deep_m: 0.3,
    least_m: 0.05,
    swim_m: 0.0,
    reach_m: 8.0,
    half_m: 0.07,
    step_m: 0.25,
};
/// An alligator or a crocodile, which floats with its eyes and nostrils out.
pub const CROCODILIAN: Gait = Gait {
    walk_mps: 0.45,
    swim_mps: 0.6,
    ashore_s: 24.0,
    afloat_s: 26.0,
    turn_s: 5.0,
    draft_m: Some(0.22),
    sideways: false,
    ashore_m: 3.0,
    deep_m: 0.8,
    least_m: 0.3,
    swim_m: 0.0,
    reach_m: 30.0,
    half_m: 0.7,
    step_m: 0.5,
};
/// A water monitor, which walks with its body off the ground, swims out with sweeps of its tail and
/// is soon on its way again.
pub const WATER_MONITOR: Gait = Gait {
    walk_mps: 0.5,
    swim_mps: 0.75,
    ashore_s: 16.0,
    afloat_s: 3.0,
    turn_s: 4.5,
    draft_m: Some(0.135),
    ashore_m: 2.0,
    deep_m: 0.6,
    least_m: 0.25,
    swim_m: 14.0,
    reach_m: 36.0,
    half_m: 0.35,
    ..CROCODILIAN
};

/// The steepest ground it takes (m per m).
const STEEPEST: f64 = 0.6;
/// The ways tried from where it lives.
const WAYS: u32 = 16;
/// The shortest walk worth taking (m).
const SHORTEST_M: f64 = 0.75;
/// It takes this long to get going, and to stop (s).
const EASE_S: f64 = 0.8;
/// The band of depths it goes from walking to swimming over (m), up to where it floats.
const LIFT_M: f64 = 0.12;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    /// Where its feet are (m).
    feet_m: f64,
    /// 0 walking, 1 swimming.
    afloat: f64,
    /// When it is here (s), going steadily from the dry end.
    at_s: f64,
}

/// A way between a dry spot and the water, and the animal's time on it.
#[derive(Clone, Debug, PartialEq)]
pub struct ShoreWalk {
    dry: DVec2,
    out: DVec2,
    gait: Gait,
    points: Vec<Point>,
    /// Lives at the wet end, so its time starts there.
    from_water: bool,
}

/// Where the animal is and how it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkPose {
    pub at: DVec2,
    /// The height of its feet (m).
    pub feet_m: f64,
    /// The way it faces.
    pub heading: DVec2,
    /// Square to the ground under it.
    pub up: DVec3,
    /// 0 on its feet, 1 swimming.
    pub afloat: f64,
    /// How far it has walked (m), for its legs to keep step with.
    pub walked_m: f64,
    /// How much it is on the move, 0 at rest to 1.
    pub moving: f64,
}

/// One way tried from where an animal lives, spot by spot.
struct Way {
    way: DVec2,
    spots: Vec<Spot>,
    /// Nothing more to look at on it.
    ended: bool,
}

impl Way {
    /// The next spot on the way, `None` for something that bars it. True once it ends at a place
    /// that will do.
    fn on(&mut self, spot: Option<Spot>, gait: &Gait) -> bool {
        let last = self.spots.last().copied();
        let from_water = self.spots.first().is_some_and(|s| s.depth_m() > 0.0);
        let Some(here) = spot.filter(|h| {
            let rise = |l: Spot| (h.ground_m - l.ground_m).abs();
            // A river that stands over its banks has no edge to walk in at.
            let edge = |l: Spot| match (l.depth_m() > 0.0, h.depth_m() > 0.0) {
                (true, false) => l.depth_m(),
                (false, true) => h.depth_m(),
                _ => 0.0,
            };
            last.is_none_or(|l| rise(l).max(edge(l)) <= STEEPEST * gait.step_m)
        }) else {
            self.ended = true;
            return !from_water && self.shallows(gait);
        };
        let dry = here.depth_m() == 0.0;
        let was_dry = last.is_none_or(|l| l.depth_m() == 0.0);
        if from_water {
            // Up the bank and no farther into the next water.
            self.ended = !dry && was_dry;
            if self.ended {
                return false;
            }
            self.spots.push(here);
            let up = self.spots.iter().filter(|s| s.depth_m() == 0.0).count();
            return up as f64 * gait.step_m >= gait.ashore_m && self.long_enough(gait);
        }
        if dry && !was_dry {
            // It doesn't cross to another shore.
            self.ended = true;
            return self.shallows(gait);
        }
        self.spots.push(here);
        let deep = self.spots.iter().rev();
        let swum = deep.take_while(|s| s.depth_m() >= gait.deep_m).count();
        swum > (gait.swim_m / gait.step_m).round() as usize && self.long_enough(gait)
    }

    /// Cuts the way off at its deepest spot: whether that is deep enough, if barely.
    fn shallows(&mut self, gait: &Gait) -> bool {
        let depth = |k: usize| self.spots[k].depth_m();
        let deepest = (0..self.spots.len())
            .max_by(|&a, &b| depth(a).total_cmp(&depth(b)).then(b.cmp(&a)))
            .unwrap_or(0);
        self.spots.truncate(deepest + 1);
        let deep = self.spots.last().map_or(0.0, Spot::depth_m);
        deep >= gait.least_m && self.long_enough(gait)
    }

    fn long_enough(&self, gait: &Gait) -> bool {
        self.spots.len() as f64 * gait.step_m > SHORTEST_M
    }
}

/// The shortest walk from `home`, dry or wet, over the ground `spot` gives; `None` where that has
/// something in the way.
pub fn seek(home: DVec2, gait: &Gait, spot: impl Fn(DVec2) -> Option<Spot>) -> Option<ShoreWalk> {
    let first = spot(home)?;
    let from_water = first.depth_m() > 0.0;
    if from_water && first.depth_m() < gait.least_m {
        return None;
    }
    let mut ways: Vec<Way> = (0..WAYS)
        .map(|k| Way {
            way: DVec2::from_angle(TAU * f64::from(k) / f64::from(WAYS)),
            spots: vec![first],
            ended: false,
        })
        .collect();
    let steps = (gait.reach_m / gait.step_m).round() as u32;
    // All of them a step at a time, so the first to arrive is the shortest.
    let mut found = (1..=steps).find_map(|k| {
        let along = gait.step_m * f64::from(k);
        ways.iter_mut()
            .position(|w| !w.ended && w.on(spot(home + w.way * along), gait))
    });
    if found.is_none() && !from_water {
        found = ways.iter_mut().position(|w| !w.ended && w.shallows(gait));
    }
    let Way { way, mut spots, .. } = ways.swap_remove(found?);
    let (mut dry, mut out) = (home, way);
    if from_water {
        dry = home + way * gait.step_m * (spots.len() - 1) as f64;
        out = -way;
        spots.reverse();
    }
    Some(ShoreWalk::laid(dry, out, *gait, &spots, from_water))
}

/// A stroll over dry ground, `long_m` along `way` from `home`, for an animal too far from the
/// water to go in.
pub fn stroll(
    home: DVec2,
    way: DVec2,
    long_m: f64,
    gait: &Gait,
    spot: impl Fn(DVec2) -> Option<Spot>,
) -> Option<ShoreWalk> {
    let steps = (long_m / gait.step_m).round().max(1.0) as u32;
    let spots = (0..=steps)
        .map(|k| spot(home + way * gait.step_m * f64::from(k)).filter(|s| s.depth_m() == 0.0))
        .collect::<Option<Vec<Spot>>>()?;
    let rise = |w: &[Spot]| (w[1].ground_m - w[0].ground_m).abs();
    spots
        .windows(2)
        .all(|w| rise(w) <= STEEPEST * gait.step_m)
        .then(|| ShoreWalk::laid(home, way, *gait, &spots, false))
}

/// The ground as it is drawn at `p`, and the water on it.
pub fn drawn_spot(grid: &RegionGrid, settings: &LodSettings, p: DVec2) -> Spot {
    let ground = drawn_ground_m(grid, settings, p.x, p.y, 0);
    let water = blended_water(grid, p.x, p.y);
    Spot {
        ground_m: f64::from(ground),
        level_m: (water.ribbon_m >= 0.0 && water.level_m > ground)
            .then_some(f64::from(water.level_m)),
    }
}

fn smooth(x: f64) -> f64 {
    let t = x.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far along a steady trip of `whole` seconds it is `t` seconds after it set out, getting
/// going and stopping gently (both 0 to 1), and how much it is moving.
fn eased(t: f64, whole: f64) -> (f64, f64) {
    let ease = EASE_S.min(whole);
    let long = whole + ease;
    let t = t.clamp(0.0, long);
    let gone = |t: f64| {
        if t < ease {
            t * t / (2.0 * ease)
        } else {
            t - ease / 2.0
        }
    };
    let at = if t < long / 2.0 {
        gone(t)
    } else {
        whole - gone(long - t)
    };
    (at, (t.min(long - t) / ease).clamp(0.0, 1.0))
}

impl ShoreWalk {
    fn laid(dry: DVec2, out: DVec2, gait: Gait, spots: &[Spot], from_water: bool) -> ShoreWalk {
        let mut at_s = 0.0;
        let mut last = 0.0;
        let points = spots.iter().enumerate().map(|(k, s)| {
            let (feet_m, afloat) = match (gait.draft_m, s.level_m) {
                (Some(draft), Some(level)) => (
                    s.ground_m.max(level - draft),
                    smooth((s.depth_m() - draft + LIFT_M) / LIFT_M),
                ),
                _ => (s.ground_m, 0.0),
            };
            if k > 0 {
                let share = 0.5 * (last + afloat);
                at_s += gait.step_m / (gait.walk_mps + (gait.swim_mps - gait.walk_mps) * share);
            }
            last = afloat;
            Point {
                feet_m,
                afloat,
                at_s,
            }
        });
        ShoreWalk {
            dry,
            out,
            gait,
            points: points.collect(),
            from_water,
        }
    }

    /// How long the way is (m).
    pub fn long_m(&self) -> f64 {
        self.gait.step_m * (self.points.len() - 1) as f64
    }

    /// Its resting place ashore.
    pub fn ashore(&self) -> DVec3 {
        DVec3::new(self.dry.x, self.points[0].feet_m, self.dry.y)
    }

    /// The way it goes to the water.
    pub fn out(&self) -> DVec2 {
        self.out
    }

    /// The height of its feet `s` metres from the dry end, and how far it swims there.
    fn at(&self, s: f64) -> (f64, f64) {
        let last = self.points.len() - 1;
        let k = (s / self.gait.step_m).clamp(0.0, last as f64);
        let i = (k as usize).min(last.saturating_sub(1));
        let (a, b) = (self.points[i], self.points[(i + 1).min(last)]);
        let f = k - i as f64;
        (
            a.feet_m + (b.feet_m - a.feet_m) * f,
            a.afloat + (b.afloat - a.afloat) * f,
        )
    }

    /// How far from the dry end (m) a steady walk is after `t` seconds.
    fn gone(&self, t: f64) -> f64 {
        let k = self.points.partition_point(|p| p.at_s <= t);
        if k == 0 || k == self.points.len() {
            return if k == 0 { 0.0 } else { self.long_m() };
        }
        let (a, b) = (self.points[k - 1], self.points[k]);
        self.gait.step_m * ((k - 1) as f64 + (t - a.at_s) / (b.at_s - a.at_s))
    }

    /// How long each part of its round takes (s): the rest ashore, the way out, the rest in the
    /// water, the turn there, the way back and the turn ashore.
    fn parts(&self) -> [f64; 6] {
        let whole = self.points[self.points.len() - 1].at_s;
        let trip = whole + EASE_S.min(whole);
        let turn = if self.gait.sideways {
            0.0
        } else {
            self.gait.turn_s
        };
        [
            self.gait.ashore_s,
            trip,
            self.gait.afloat_s,
            turn,
            trip,
            turn,
        ]
    }

    /// How long its round takes (s).
    pub fn round_s(&self) -> f64 {
        self.parts().iter().sum()
    }

    /// Where it is `t` seconds after it was at rest at home, facing the water.
    pub fn pose(&self, t: f64) -> WalkPose {
        let parts = self.parts();
        let start = if self.from_water {
            parts[0] + parts[1]
        } else {
            0.0
        };
        let mut t = (t + start).rem_euclid(self.round_s());
        let mut part = 0;
        while part < 5 && t >= parts[part] {
            t -= parts[part];
            part += 1;
        }
        let long = self.long_m();
        let whole = self.points[self.points.len() - 1].at_s;
        // How far from the dry end, how far turned from facing the water, and how much it moves.
        let (s, turned, moving) = match part {
            0 => (0.0, 0.0, 0.0),
            1 => {
                let (at, moving) = eased(t, whole);
                (self.gone(at), 0.0, moving)
            }
            2 => (long, 0.0, 0.0),
            3 => (long, smooth(t / parts[3]), (PI * t / parts[3]).sin()),
            4 => {
                let (at, moving) = eased(t, whole);
                (self.gone(whole - at), 1.0, moving)
            }
            _ => (0.0, 1.0 + smooth(t / parts[5]), (PI * t / parts[5]).sin()),
        };
        // The legs go on through a turn as if it walked its own length round.
        let round = PI * self.gait.half_m;
        let walked_m = match part {
            0..=2 => s,
            4 => long + round + (long - s),
            3 => long + round * turned,
            _ => 2.0 * long + round * turned,
        };
        let (feet_m, afloat) = self.at(s);
        let half = self.gait.half_m;
        // It pivots on its middle, so the slope under it is the same whichever way it faces.
        let (a, b) = ((s - half).max(0.0), (s + half).min(long));
        let slope = if b > a {
            (self.at(b).0 - self.at(a).0) / (b - a)
        } else {
            0.0
        };
        let up = DVec3::new(-self.out.x * slope, 1.0, -self.out.y * slope).normalize();
        let heading = if self.gait.sideways {
            self.out.perp()
        } else {
            DVec2::from_angle(PI * turned).rotate(self.out)
        };
        WalkPose {
            at: self.dry + self.out * s,
            feet_m,
            heading,
            up,
            afloat,
            // A crab's legs run backwards on its way back.
            walked_m: if self.gait.sideways { s } else { walked_m },
            moving,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WADER: Gait = Gait {
        walk_mps: 0.4,
        swim_mps: 0.8,
        ashore_s: 10.0,
        afloat_s: 8.0,
        turn_s: 4.0,
        draft_m: Some(0.22),
        sideways: false,
        ashore_m: 3.0,
        deep_m: 0.6,
        least_m: 0.3,
        swim_m: 0.0,
        reach_m: 30.0,
        half_m: 0.7,
        step_m: 0.25,
    };
    const SCUTTLER: Gait = Gait {
        draft_m: None,
        sideways: true,
        deep_m: 0.25,
        least_m: 0.08,
        half_m: 0.1,
        ..WADER
    };

    /// A beach that falls 1 in 10 toward +x, the sea's edge at x = 0.
    fn beach(p: DVec2) -> Option<Spot> {
        Some(Spot {
            ground_m: -0.1 * p.x,
            level_m: (p.x > 0.0).then_some(0.0),
        })
    }

    #[test]
    fn a_swimmer_goes_on_from_where_it_is_deep() {
        let gait = Gait {
            swim_m: 5.0,
            ..WADER
        };
        let short = seek(DVec2::new(-4.0, 0.0), &WADER, beach).unwrap();
        let long = seek(DVec2::new(-4.0, 0.0), &gait, beach).unwrap();
        assert!((long.long_m() - short.long_m() - 5.0).abs() < 0.3);
        // Where the water ends before that, it stops where it is deepest.
        let pond = |p: DVec2| {
            let r = p.distance(DVec2::new(3.5, 0.0)) / 3.5;
            Some(Spot {
                ground_m: -0.9 * (1.0 - r * r).max(0.0),
                level_m: (r < 1.0).then_some(0.0),
            })
        };
        let walk = seek(DVec2::new(-1.5, 0.0), &gait, pond).unwrap();
        assert!((4.0..5.5).contains(&walk.long_m()), "{}", walk.long_m());
        assert_eq!(walk.pose(gait.ashore_s + walk.parts()[1] + 1.0).afloat, 1.0);
    }

    #[test]
    fn it_walks_straight_down_to_water_deep_enough_and_back() {
        let walk = seek(DVec2::new(-4.0, 7.0), &WADER, beach).unwrap();
        assert!(walk.out().abs_diff_eq(DVec2::X, 1e-9), "{:?}", walk.out());
        assert!((walk.long_m() - 10.0).abs() < 0.3, "{}", walk.long_m());
        let first = walk.pose(0.0);
        assert_eq!(first.at, DVec2::new(-4.0, 7.0));
        assert_eq!((first.moving, first.afloat), (0.0, 0.0));
        let out = walk.pose(WADER.ashore_s + walk.parts()[1] + 1.0);
        assert!((out.at.x - 6.0).abs() < 0.3 && out.afloat == 1.0);
        // It floats with its feet its draft under the surface.
        assert!((out.feet_m + 0.22).abs() < 1e-9);
    }

    #[test]
    fn it_doesnt_climb_into_a_river_that_stands_over_its_banks() {
        let river = |p: DVec2| {
            Some(Spot {
                ground_m: 0.0,
                level_m: (p.x > 0.0).then_some(1.8),
            })
        };
        assert!(seek(DVec2::new(-4.0, 0.0), &WADER, river).is_none());
        assert!(seek(DVec2::new(4.0, 0.0), &WADER, river).is_none());
    }

    #[test]
    fn its_feet_stay_on_the_ground_until_it_floats() {
        let walk = seek(DVec2::new(-4.0, 7.0), &WADER, beach).unwrap();
        for i in 0..2000 {
            let p = walk.pose(f64::from(i) * walk.round_s() / 2000.0);
            let ground = beach(p.at).unwrap().ground_m;
            assert!(p.feet_m > ground - 1e-6, "{p:?}");
            if p.afloat == 0.0 {
                assert!((p.feet_m - ground).abs() < 0.02, "{p:?}");
            }
        }
    }

    #[test]
    fn nothing_about_it_jumps() {
        for (gait, home) in [
            (WADER, -4.0),
            (WADER, 4.0),
            (SCUTTLER, -2.0),
            (SCUTTLER, 1.0),
        ] {
            let walk = seek(DVec2::new(home, 0.0), &gait, beach).unwrap();
            let dt = 0.02;
            let n = (1.5 * walk.round_s() / dt) as u32;
            for i in 0..n {
                let (a, b) = (
                    walk.pose(f64::from(i) * dt),
                    walk.pose(f64::from(i + 1) * dt),
                );
                let most = gait.walk_mps.max(gait.swim_mps) * dt * 1.01;
                assert!(a.at.distance(b.at) <= most, "{home}: {a:?} {b:?}");
                assert!((a.feet_m - b.feet_m).abs() < 0.01);
                assert!(a.heading.distance(b.heading) < 0.03);
                assert!(a.up.distance(b.up) < 0.02);
                assert!((a.moving - b.moving).abs() < 0.05);
                assert!(b.heading.is_normalized() && b.up.is_normalized());
            }
        }
    }

    #[test]
    fn it_faces_the_way_it_goes_and_a_crab_goes_sideways() {
        for gait in [WADER, SCUTTLER] {
            let walk = seek(DVec2::new(-2.0, 0.0), &gait, beach).unwrap();
            for i in 0..2000 {
                let t = f64::from(i) * walk.round_s() / 2000.0;
                let (a, b) = (walk.pose(t), walk.pose(t + 0.01));
                let way = b.at - a.at;
                if way.length() < 1e-6 {
                    continue;
                }
                let ahead = way.normalize().dot(a.heading);
                let wanted = if gait.sideways { 0.0 } else { 1.0 };
                assert!((ahead.abs() - wanted).abs() < 1e-6, "{ahead} at {t}");
            }
        }
    }

    #[test]
    fn its_legs_keep_step_with_the_ground() {
        let walk = seek(DVec2::new(-4.0, 0.0), &WADER, beach).unwrap();
        let (a, b) = (walk.pose(14.0), walk.pose(15.0));
        assert!((b.walked_m - a.walked_m - a.at.distance(b.at)).abs() < 1e-9);
        assert!(b.walked_m > a.walked_m);
    }

    #[test]
    fn one_that_lives_in_the_water_starts_there() {
        let home = DVec2::new(5.0, 0.0);
        let walk = seek(home, &WADER, beach).unwrap();
        assert!(walk.pose(0.0).at.abs_diff_eq(home, 1e-9));
        assert_eq!(walk.pose(0.0).afloat, 1.0);
        // It climbs out and rests the bank's width from the edge.
        assert!((walk.ashore().x + WADER.ashore_m).abs() <= WADER.step_m);
    }

    #[test]
    fn it_keeps_off_what_is_in_its_way() {
        let home = DVec2::new(-4.0, 0.0);
        let tree = DVec2::new(-1.0, 0.0);
        let clear = |p: DVec2| (p.distance(tree) > 0.8).then(|| beach(p)).flatten();
        let walk = seek(home, &WADER, clear).unwrap();
        for i in 0..500 {
            let p = walk.pose(f64::from(i) * walk.round_s() / 500.0);
            assert!(p.at.distance(tree) > 0.7, "{p:?}");
        }
        assert!(seek(home, &WADER, |p| (p.x < -2.0).then(|| beach(p)).flatten()).is_none());
    }

    #[test]
    fn there_is_no_walk_over_a_cliff_or_far_from_the_water() {
        let cliff = |p: DVec2| {
            Some(Spot {
                ground_m: if p.x < 0.0 { 3.0 } else { -2.0 },
                level_m: (p.x > 0.0).then_some(0.0),
            })
        };
        assert!(seek(DVec2::new(-4.0, 0.0), &WADER, cliff).is_none());
        assert!(seek(DVec2::new(-60.0, 0.0), &WADER, beach).is_none());
        assert!(seek(DVec2::new(5.0, 0.0), &WADER, cliff).is_none());
    }

    #[test]
    fn a_stroll_stays_dry() {
        let home = DVec2::new(-9.0, 2.0);
        let walk = stroll(home, DVec2::Y, 1.5, &SCUTTLER, beach).unwrap();
        assert!((walk.long_m() - 1.5).abs() < 1e-9);
        assert!((0..200).all(|i| walk.pose(f64::from(i) * 0.3).feet_m > 0.0));
        assert!(stroll(DVec2::new(-0.5, 0.0), DVec2::X, 1.5, &SCUTTLER, beach).is_none());
    }
}
