//! A spinosaur by its water: it walks the bank and the shallows, stands where it is deep enough for
//! fish with its snout over the water, strikes, and now and then comes up with one.

use super::gait::{Figure, Ground, smooth};
use super::mover::{Build, Mover};
use super::{Dice, Range, Wander, toward, way};
use bevy_math::DVec2;
use std::f64::consts::PI;

/// The deepest water it wades (m).
pub const DEEPEST_M: f64 = 1.15;
/// How deep the water is where it fishes (m).
const FISH_M: [f64; 2] = [0.35, 1.1];
/// How far apart (m) the water is sounded.
const CELL_M: f64 = 2.;
/// The most places it knows to fish at.
const MOST_PLACES: usize = 60;
/// How long (s) it stands at one place, and watches before it strikes.
const STAND_S: [f64; 2] = [25., 60.];
const WATCH_S: [f64; 2] = [3., 9.];
/// How often a strike brings up a fish, and how long (s) it is about it after.
const CATCHES: f64 = 0.55;
const HAUL_S: f64 = 5.;
/// How high over the water (m) it holds its snout as it watches, and how far under it strikes.
const OVER_M: f64 = 0.75;
const UNDER_M: f64 = 0.2;

/// The ground and the water over it on a square of the land (m), sounded every [`CELL_M`].
#[derive(Clone, Debug)]
pub struct Soundings {
    corner: DVec2,
    side: usize,
    /// The ground's height and the water's depth, row by row.
    nodes: Vec<(f64, f64)>,
}

impl Soundings {
    /// Those of the square of `half` its side about `centre`, `at` a place giving both.
    pub fn new(centre: DVec2, half: f64, at: impl Fn(DVec2) -> (f64, f64)) -> Self {
        let side = (2. * half / CELL_M).ceil() as usize + 1;
        let corner = centre - DVec2::splat(half);
        let node = |i: usize| corner + DVec2::new((i % side) as f64, (i / side) as f64) * CELL_M;
        Self {
            corner,
            side,
            nodes: (0..side * side).map(|i| at(node(i))).collect(),
        }
    }

    /// The ground's height and the water's depth at `p`, between the nodes round it.
    pub fn at(&self, p: DVec2) -> (f64, f64) {
        let last = (self.side - 1) as f64;
        let q = ((p - self.corner) / CELL_M).clamp(DVec2::ZERO, DVec2::splat(last - 1e-6));
        let (i, j) = (q.x as usize, q.y as usize);
        let f = q.fract();
        let mix =
            |a: (f64, f64), b: (f64, f64), t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        let row = |j: usize| {
            let k = j * self.side + i;
            mix(self.nodes[k], self.nodes[k + 1], f.x)
        };
        mix(row(j), row(j + 1), f.y)
    }

    /// Where it is deep enough to fish and not too deep to stand, an even share of them all.
    fn places(&self) -> Vec<DVec2> {
        let good = |i: &usize| (FISH_M[0]..=FISH_M[1]).contains(&self.nodes[*i].1);
        let all: Vec<_> = (0..self.nodes.len()).filter(good).collect();
        let every = all.len().div_ceil(MOST_PLACES).max(1);
        let at = |i: &usize| DVec2::new((i % self.side) as f64, (i / self.side) as f64);
        (all.iter().step_by(every))
            .map(|i| self.corner + at(i) * CELL_M)
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    Watch {
        left_s: f64,
    },
    Strike,
    /// Its head up again, with a fish or without.
    Haul {
        caught: bool,
        for_s: f64,
    },
}

#[derive(Clone, Debug)]
pub struct Wade {
    walk: Wander,
    water: Soundings,
    doing: Doing,
    dice: Dice,
    look: f64,
}

impl Wade {
    /// One of `build` at `at` with `heading`, at home on `range` and in its `water`.
    pub fn new(
        build: Build,
        range: Range,
        water: Soundings,
        at: DVec2,
        heading: f64,
        seed: u32,
    ) -> Self {
        let places = water.places();
        Self {
            walk: Wander::new(build, range, at, heading, places, seed).resting(STAND_S),
            water,
            doing: Doing::Watch { left_s: 4. },
            dice: Dice::new(seed ^ 0x6f1d_52b3),
            look: 0.,
        }
    }

    pub fn build(&self) -> &Build {
        self.walk.build()
    }

    pub(super) fn walkers(&mut self) -> impl Iterator<Item = (&Build, &mut Mover)> {
        self.walk.walkers()
    }

    pub fn mover(&self) -> &Mover {
        self.walk.mover()
    }

    pub fn range(&self) -> &Range {
        self.walk.range()
    }

    pub fn range_mut(&mut self) -> &mut Range {
        self.walk.range_mut()
    }

    pub fn figure(&self, ground: &Ground) -> Figure {
        self.walk.figure(ground)
    }

    /// How high (m) over the ground it stands on the water lies under its snout; `None` where that
    /// is too shallow for fish or too far down for it, or it is on its way.
    fn surface_m(&self) -> Option<f64> {
        if self.walk.walks() {
            return None;
        }
        let mover = self.mover();
        let snout = mover.at + way(mover.heading) * self.build().mouth(0.6)?.x;
        let (bed, deep) = self.water.at(snout);
        let high = bed + deep - self.water.at(mover.at).0;
        let lowest = self.build().mouth(1.)?.y;
        (deep > 0.6 * FISH_M[0] && high - UNDER_M > lowest).then_some(high)
    }

    /// How far down its stoop its mouth is `high` (m) over the ground it stands on.
    fn bow_to_reach(&self, high: f64) -> f64 {
        let (mut up, mut down) = (0., 1.);
        for _ in 0..14 {
            let mid = 0.5 * (up + down);
            if self.build().mouth(mid).is_some_and(|m| m.y > high) {
                up = mid;
            } else {
                down = mid;
            }
        }
        0.5 * (up + down)
    }

    /// Goes on for `dt` seconds.
    pub fn advance(&mut self, dt: f64) {
        self.walk.advance(dt);
        let surface = self.surface_m();
        let Some(high) = surface.filter(|_| self.build().stoop.is_some()) else {
            self.doing = Doing::Watch { left_s: 3. };
            let mover = self.walk.mover_mut();
            mover.gape = toward(mover.gape, 0., 2. * dt);
            mover.holds = toward(mover.holds, 0., 2. * dt);
            mover.gaze = toward(mover.gaze, 0., 0.5 * dt);
            let bow = toward(mover.bow(), 0., 0.45 * dt);
            mover.bow_to(bow);
            mover.bite(0., 0.6 * dt, 0.);
            return;
        };
        let watching = self.bow_to_reach(high + OVER_M);
        let struck = self.bow_to_reach(high - UNDER_M);
        let before = self.mover().bow();
        // How far down it goes and how fast, how wide its jaws are and how fast they move.
        let (bow, quick, gape, snap) = match self.doing {
            Doing::Watch { left_s } if left_s > 0. => {
                self.doing = Doing::Watch {
                    left_s: left_s - dt,
                };
                if self.dice.chance(0.4 * dt) {
                    self.look = self.dice.between(-0.22, 0.22);
                }
                (watching, 0.35, 0.12, 0.6)
            }
            Doing::Watch { .. } => {
                self.doing = Doing::Strike;
                (struck, 2.2, 1., 6.)
            }
            Doing::Strike if (before - struck).abs() < 0.03 => {
                let caught = self.dice.chance(CATCHES);
                self.doing = Doing::Haul { caught, for_s: 0. };
                (struck, 2.2, 0., 9.)
            }
            Doing::Strike => (struck, 2.2, 1., 6.),
            Doing::Haul { caught, for_s } => {
                self.doing = if for_s < HAUL_S {
                    Doing::Haul {
                        caught,
                        for_s: for_s + dt,
                    }
                } else {
                    let left_s = self.dice.between(WATCH_S[0], WATCH_S[1]);
                    Doing::Watch { left_s }
                };
                // It holds the fish for a while, then tosses it down in two gulps.
                let gulps = (PI * (1.2 * (for_s - 2.6).max(0.)).fract()).sin();
                let gape = match caught {
                    true if for_s < 2.6 => f64::from(crate::bitten::HOLD),
                    true if for_s < 4.3 => 0.3 + 0.5 * gulps,
                    _ => 0.,
                };
                (0.45 * watching, 0.7, gape, 5.)
            }
        };
        let holds = match self.doing {
            Doing::Haul {
                caught: true,
                for_s,
            } => 1. - smooth((for_s - 3.) / 1.2),
            _ => 0.,
        };
        let look = self.look;
        let bow = toward(before, bow, quick * dt);
        let nod = self.build().stoop.map_or(0., |s| s.nod(bow));
        let mover = self.walk.mover_mut();
        mover.bow_to(bow);
        mover.bite(nod, 1.6 * quick.max(0.6) * dt, 0.);
        mover.gape = toward(mover.gape, gape, snap * dt);
        mover.holds = holds;
        mover.gaze = toward(mover.gaze, look, 0.4 * dt);
    }
}

#[cfg(test)]
mod tests {
    use super::super::STEP_S;
    use super::*;
    use crate::limbs::limbs;
    use crate::spinosaur::{self, SPINOSAUR};

    /// A river along z whose bed falls 1 in 8 from its bank at x = 0.
    fn river(p: DVec2) -> (f64, f64) {
        let ground = 0.6 - 0.125 * (p.x + 5.).max(0.);
        (ground, (0. - ground).max(0.))
    }

    fn wade(seed: u32) -> Wade {
        let legs = limbs(spinosaur::model().iter().map(|(_, m)| *m));
        let build = Build::new(SPINOSAUR, legs, 1.).unwrap();
        let range = Range::new(
            DVec2::ZERO,
            45.,
            Vec::new(),
            |p| river(p).0,
            |p| river(p).1 > DEEPEST_M,
        );
        let water = Soundings::new(DVec2::ZERO, 45., river);
        Wade::new(build, range, water, DVec2::new(-12., 0.), 0.3, seed)
    }

    #[test]
    fn soundings_give_the_ground_between_them() {
        let s = Soundings::new(DVec2::ZERO, 20., river);
        for p in [DVec2::new(3.3, -7.1), DVec2::new(9., 11.7)] {
            let ((a, b), (c, d)) = (s.at(p), river(p));
            assert!((a - c).abs() < 1e-9 && (b - d).abs() < 1e-9);
        }
        let places = s.places();
        assert!(places.len() > 10 && places.len() <= MOST_PLACES);
        assert!(places.iter().all(|p| river(*p).1 >= FISH_M[0]));
    }

    #[test]
    fn it_wades_in_strikes_at_the_water_and_comes_up_with_fish() {
        let (mut strikes, mut fish, mut wet) = (0, 0, 0);
        for seed in 0..4 {
            let mut w = wade(seed * 97 + 5);
            let (mut was, mut held) = (Doing::Strike, 0.);
            for _ in 0..(420. / STEP_S) as usize {
                w.advance(STEP_S);
                let m = w.mover();
                let (ground, deep) = river(m.at);
                assert!(deep <= DEEPEST_M + 0.1, "it is out of its depth: {deep}");
                wet += usize::from(deep > 0.05);
                if matches!(w.doing, Doing::Haul { for_s, .. } if for_s == 0.)
                    && was == Doing::Strike
                {
                    strikes += 1;
                    let mouth = w.build().mouth(m.bow()).unwrap();
                    let under = 0. - (ground + mouth.y);
                    assert!((-0.1..0.6).contains(&under), "{under} m under the water");
                }
                fish += usize::from(held == 0. && m.holds > 0.5);
                held = if m.holds > 0. { m.holds } else { 0. };
                was = w.doing;
            }
        }
        assert!(strikes > 8, "{strikes} strikes");
        assert!(fish > 3 && fish < strikes, "{fish} of {strikes}");
        assert!(wet > 4000, "{wet}");
    }

    #[test]
    fn its_head_and_jaws_move_smoothly() {
        let mut w = wade(3);
        for _ in 0..8000 {
            let before = w.mover().clone();
            w.advance(STEP_S);
            let m = w.mover();
            assert!((m.bow() - before.bow()).abs() <= 2.3 * STEP_S);
            assert!((m.gape - before.gape).abs() <= 9.1 * STEP_S);
            assert!((0. ..=1.).contains(&m.gape));
        }
    }
}
