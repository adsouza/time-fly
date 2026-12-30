//! A herd at grass: each crops where it stands, takes a step or two on with its head down, and
//! now and then looks up. After a while its leader walks off to fresh grass and the rest follow
//! one after another, the young beside their dams.

use super::gait::{Figure, Ground};
use super::mover::{Build, Mover, Want};
use super::{Dice, Range, toward, way, wrapped};
use bevy_math::DVec2;
use std::f64::consts::TAU;

/// How long something may bar one's way before it steps back to try another (s).
const BARRED_S: f64 = 1.2;
/// How much nearer one brushes past the others, over their breadth, each time it has been held
/// up, and how often it is before it minds them no more.
const BRUSH: f64 = 0.08;
const MOST_HELD: u8 = 4;
/// How fast a head goes down and comes up (1/s), and how fast it turns aside (radians/s).
const BOW_PS: f64 = 0.7;
const GAZE_RPS: f64 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    /// Cropping the grass where it stands.
    Graze { left_s: f64 },
    /// Its head up, looking about.
    Look { left_s: f64, aside: f64 },
    /// A step or two on, its mouth still at the grass.
    Shift { to: DVec2, left_s: f64 },
    /// On its way with the herd.
    Walk { to: DVec2, left_s: f64 },
    /// A step back out of another's way, before it goes on.
    Back { to: DVec2, left_s: f64, spin: f64 },
}

/// One that stands in a herd as it sets out.
#[derive(Clone, Debug)]
pub struct Placed {
    /// The model it is drawn with: a horse in its own coat, say.
    pub kind: usize,
    pub build: Build,
    pub at: DVec2,
    /// The way it faces (radians).
    pub heading: f64,
    /// Which of the others a young one keeps beside.
    pub dam: Option<usize>,
}

/// The distances (m) and times (s) a herd keeps, by the size of its animals and its ground.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ways {
    /// How far apart they graze.
    apart_m: f64,
    /// How far from the middle of its ground it goes, and how far off its next place is at least.
    far_m: f64,
    onward_m: f64,
    /// How long it stays at one place.
    stay_s: [f64; 2],
    /// How long one keeps on toward its place.
    patience_s: f64,
    /// How far from its place one that is held up tries another way there.
    astray_m: f64,
    /// How near others have to be for one to mind them.
    heeded_m: f64,
    /// How far from its dam's middle a young one stands.
    beside_m: f64,
}

impl Ways {
    /// Those of `grown` animals the size of `build` on ground `half` a side about its middle.
    fn new(build: &Build, grown: usize, half: f64) -> Self {
        let long = build.sweep();
        let wide = (grown as f64).sqrt();
        let apart_m = (2.6 * long).min(0.5 * half / wide);
        let far_m = (half - apart_m * wide).max(0.25 * half);
        // Bigger animals take longer over everything.
        let slow = (long / 1.4).sqrt();
        // Kangaroos are the restless ones.
        let stay = if build.hops() { 0.35 } else { slow };
        Self {
            apart_m,
            far_m,
            onward_m: (0.375 * half).min(0.8 * far_m),
            stay_s: [35. * stay, 80. * stay],
            patience_s: (1.9 * half / build.walk_mps).max(75. * slow),
            astray_m: 1.4 * apart_m,
            heeded_m: 3.6 * long,
            beside_m: 1.15 * long,
        }
    }
}

#[derive(Clone, Debug)]
struct Member {
    kind: usize,
    build: Build,
    mover: Mover,
    doing: Doing,
    /// Where it is about to follow the herd to, and in how long (s).
    called: Option<(DVec2, f64)>,
    /// Its place in the herd, from the middle (m).
    place: DVec2,
    /// The one a young one keeps beside.
    dam: Option<usize>,
    /// How much brisker than its own walk it follows.
    brisk: f64,
    barred_s: f64,
    /// How often it has been held up on this walk: it brushes past the others the sooner.
    held: u8,
    /// Where it is in the sweep of its head as it crops.
    phase: f64,
}

#[derive(Clone, Debug)]
pub struct Herd {
    members: Vec<Member>,
    range: Range,
    ways: Ways,
    centre: DVec2,
    stay_s: f64,
    dice: Dice,
}

/// The `i`th place in a herd whose animals stand `apart` (m): on a spiral out from the middle.
pub(super) fn place(i: usize, turn: f64, apart: f64) -> DVec2 {
    way(turn + 2.399_963 * i as f64) * apart * (i as f64).sqrt()
}

impl Herd {
    /// A herd of `members` as they stand on `range`, its leader first.
    ///
    /// # Panics
    /// If there are none.
    pub fn new(range: Range, members: Vec<Placed>, seed: u32) -> Self {
        let mut dice = Dice::new(seed);
        let grown = members.iter().filter(|m| m.dam.is_none()).count();
        let ways = Ways::new(&members[0].build, grown, range.half());
        let centre = members.iter().map(|m| m.at).sum::<DVec2>() / members.len() as f64;
        let mut set_out = |m: Placed| {
            let brisk = dice.between(1., 1.22);
            let mut mover = Mover::new(&m.build, m.at, m.heading);
            mover.bow_to(1.);
            Member {
                kind: m.kind,
                mover,
                build: m.build,
                doing: Doing::Graze {
                    left_s: dice.between(1., 9.),
                },
                called: None,
                place: m.at - centre,
                dam: m.dam,
                brisk: if m.dam.is_some() { 1.25 } else { brisk },
                barred_s: 0.,
                held: 0,
                phase: dice.between(0., TAU),
            }
        };
        let members = members.into_iter().map(&mut set_out).collect();
        Self {
            members,
            range,
            ways,
            centre,
            stay_s: dice.between(0.3 * ways.stay_s[0], ways.stay_s[1]),
            dice,
        }
    }

    fn jitter(&mut self) -> DVec2 {
        DVec2::new(self.dice.between(-0.7, 0.7), self.dice.between(-0.7, 0.7))
    }

    pub fn range(&self) -> &Range {
        &self.range
    }

    pub fn range_mut(&mut self) -> &mut Range {
        &mut self.range
    }

    /// The model of each and its size, the leader first.
    pub fn animals(&self) -> impl Iterator<Item = (usize, f32)> + '_ {
        self.members.iter().map(|m| (m.kind, m.build.scale))
    }

    pub(super) fn walkers(&mut self) -> impl Iterator<Item = (&Build, &mut Mover)> {
        self.members.iter_mut().map(|m| (&m.build, &mut m.mover))
    }

    pub fn movers(&self) -> impl Iterator<Item = &Mover> {
        self.members.iter().map(|m| &m.mover)
    }

    /// How each stands on `ground`.
    pub fn figures(&self, ground: &Ground) -> Vec<Figure> {
        let figure = |m: &Member| {
            let mut figure = m.mover.figure(&m.build, ground);
            // The head nods twice a stride.
            let (part, moving) = m.mover.beat();
            let nod = 0.05 * moving * (2. * TAU * part).sin();
            figure.bow = (m.mover.bow() + nod).clamp(0., 1.) as f32;
            figure
        };
        self.members.iter().map(figure).collect()
    }

    /// The circles round the bodies near `at`, but for the `i`th's.
    fn bodies(&self, i: usize, at: DVec2) -> Vec<(DVec2, f64)> {
        self.members
            .iter()
            .enumerate()
            .filter(|(j, m)| *j != i && m.mover.at.distance(at) < self.ways.heeded_m)
            .flat_map(|(_, m)| m.mover.body(&m.build))
            .collect()
    }

    /// Those of the [`Herd::bodies`] that the `i`th minds, each drawn in the more, the oftener
    /// that one was held up. In the end it shoulders its way out past those it is locked with.
    fn in_the_way(&self, i: usize) -> Vec<(DVec2, f64)> {
        let me = &self.members[i];
        if me.held == MOST_HELD {
            return Vec::new();
        }
        let mut all = self.bodies(i, me.mover.at);
        for (_, radius) in &mut all {
            *radius *= 1. - BRUSH * f64::from(me.held);
        }
        all
    }

    /// Fresh grass to move on to: of a few places the one most nearly ahead of its leader.
    fn onward(&mut self) -> Option<DVec2> {
        let Ways {
            apart_m,
            far_m: far,
            onward_m,
            ..
        } = self.ways;
        let lead = self.members[0].mover.heading;
        let mut best: Option<(f64, DVec2)> = None;
        for _ in 0..16 {
            let aside = DVec2::new(self.dice.between(-far, far), self.dice.between(-far, far));
            let to = self.range.centre() + aside;
            let off = to - self.centre;
            if off.length() < onward_m {
                continue;
            }
            // Room for most of the herd there, and a way through to it.
            let shut = (0..9)
                .filter(|i| self.range.gap(to + place(*i, 0., apart_m), &[]) < 0.6)
                .count();
            let barred = (1..8)
                .filter(|i| self.range.gap(self.centre + off * f64::from(*i) / 8., &[]) < 0.6)
                .count();
            if shut > 3 || barred > 2 {
                continue;
            }
            let turn = wrapped(off.to_angle() - lead).abs();
            let cost = turn + 0.5 * (shut + barred) as f64 + self.dice.unit();
            if best.is_none_or(|(least, _)| cost < least) {
                best = Some((cost, to));
            }
        }
        best.map(|(_, to)| to)
    }

    /// Calls the herd on to `to`: its leader, then the rest from the nearest to it.
    fn call(&mut self, to: DVec2) {
        self.centre = to;
        let turn = self.dice.between(0., TAU);
        let mut order: Vec<usize> = (1..self.members.len()).collect();
        order.sort_by(|a, b| {
            let off = |i: usize| self.members[i].mover.at.distance_squared(to);
            off(*a).total_cmp(&off(*b))
        });
        let mut wait = 0.;
        // Room to turn round in, wherever about its place it comes to stand.
        let room = self.ways.beside_m + 0.7;
        let mut places = 0..4 * self.members.len();
        for i in std::iter::once(0).chain(order) {
            // The next place out from the middle with nothing standing on it.
            let mut free = || {
                let spot = place(places.next()?, turn, self.ways.apart_m);
                Some((spot, self.range.gap(to + spot, &[])))
            };
            let spot = loop {
                match free() {
                    Some((spot, gap)) if gap > room => break spot,
                    Some(_) => {}
                    // None is left: it stays about where it is.
                    None => break self.members[i].mover.at - to,
                }
            };
            let spot = spot + self.jitter();
            self.members[i].place = spot;
            self.members[i].called = Some((to + spot, wait));
            wait += self.dice.between(0.4, 2.2);
        }
        for i in 0..self.members.len() {
            let Some(dam) = self.members[i].dam else {
                continue;
            };
            let Some((beside, wait)) = self.members[dam].called else {
                continue;
            };
            let side = way(self.dice.between(0., TAU)) * self.ways.beside_m;
            self.members[i].place = self.members[dam].place + side;
            self.members[i].called = Some((beside + side, wait + 0.6));
        }
    }

    /// Goes on for `dt` seconds.
    pub fn advance(&mut self, dt: f64) {
        self.stay_s -= dt;
        if self.stay_s <= 0. {
            self.stay_s = self.dice.between(self.ways.stay_s[0], self.ways.stay_s[1]);
            if let Some(to) = self.onward() {
                // They graze as long there, however far the walk.
                let pace = self.members[0].build.walk_mps;
                self.stay_s += self.members[0].mover.at.distance(to) / pace;
                self.call(to);
            }
        }
        for i in 0..self.members.len() {
            self.go_on(i, dt);
        }
    }

    /// What one that has done cropping, looking or stepping does next.
    fn next(&mut self, i: usize) -> Doing {
        let m = &self.members[i];
        let (at, heading) = (m.mover.at, m.mover.heading);
        let roll = self.dice.unit();
        if matches!(m.doing, Doing::Graze { .. }) && roll < 0.6 {
            let to = at + way(heading + self.dice.between(-0.7, 0.7)) * self.dice.between(0.5, 1.5);
            return Doing::Shift { to, left_s: 5. };
        }
        if matches!(m.doing, Doing::Graze { .. }) && roll < 0.82 {
            return Doing::Look {
                left_s: self.dice.between(3., 8.),
                aside: self.dice.between(-0.7, 0.7),
            };
        }
        Doing::Graze {
            left_s: self.dice.between(4., 14.),
        }
    }

    fn go_on(&mut self, i: usize, dt: f64) {
        if let Some((to, wait)) = self.members[i].called {
            self.members[i].called = (wait > dt).then_some((to, wait - dt));
            if wait <= dt {
                self.members[i].doing = Doing::Walk {
                    to,
                    left_s: self.ways.patience_s,
                };
                self.members[i].barred_s = 0.;
            }
        }
        let m = &self.members[i];
        let done = match m.doing {
            Doing::Graze { left_s } | Doing::Look { left_s, .. } | Doing::Back { left_s, .. } => {
                left_s <= 0.
            }
            Doing::Shift { to, left_s } => {
                left_s <= 0. || m.barred_s > 0.4 || m.mover.at.distance(to) < 0.12
            }
            Doing::Walk { to, left_s } => {
                left_s <= 0. || m.barred_s > BARRED_S || m.mover.at.distance(to) < 0.3
            }
        };
        if done {
            let (doing, at, held) = (m.doing, m.mover.at, m.held);
            let held = match doing {
                Doing::Walk { .. } => held + 1,
                Doing::Back { .. } => held,
                _ => 0,
            };
            self.members[i].held = held.min(MOST_HELD);
            self.members[i].doing = match doing {
                Doing::Walk { to, .. } if at.distance(to) > self.ways.astray_m => Doing::Back {
                    to,
                    // Farther each time, to come at it from elsewhere.
                    left_s: self.dice.between(0.8, 2.4) * f64::from(1 + held.min(MOST_HELD)) * 0.5,
                    spin: self.dice.sign(),
                },
                Doing::Back { to, .. } => Doing::Walk {
                    to,
                    left_s: self.ways.patience_s,
                },
                _ => self.next(i),
            };
            self.members[i].barred_s = 0.;
        }
        let others = self.in_the_way(i);
        let range = &self.range;
        let m = &mut self.members[i];
        let walk = m.build.walk_mps;
        let heading = m.mover.heading;
        let stay = Want {
            heading,
            pace: 0.,
            turn: 0.,
        };
        m.phase += 0.45 * dt;
        let crop = 0.2 * m.phase.sin();
        let (want, bow, gaze) = match &mut m.doing {
            Doing::Graze { left_s } => {
                *left_s -= dt;
                (stay, 1., crop)
            }
            Doing::Look { left_s, aside } => {
                *left_s -= dt;
                (stay, 0., *aside)
            }
            Doing::Shift { to, left_s } => {
                *left_s -= dt;
                let want = Want {
                    heading: (*to - m.mover.at).to_angle(),
                    pace: 0.36 * walk,
                    turn: 0.4 * m.build.turn_rps,
                };
                (want, 0.93, 0.5 * crop)
            }
            Doing::Back { left_s, spin, .. } => {
                *left_s -= dt;
                let want = Want {
                    heading: heading + *spin * 0.6,
                    pace: -0.5 * walk,
                    turn: 0.5 * m.build.turn_rps,
                };
                (want, 0.2, 0.)
            }
            Doing::Walk { to, left_s } => {
                *left_s -= dt;
                let off = *to - m.mover.at;
                let on = off.length();
                let straight = off.to_angle();
                let heading = if on < 1. {
                    straight
                } else {
                    m.mover.steer(&m.build, range, &others, straight)
                };
                let want = Want {
                    heading,
                    pace: walk * m.brisk * (on / 1.2).clamp(0.3, 1.),
                    turn: m.build.turn_rps,
                };
                (want, 0.2, 0.)
            }
        };
        let free = m.mover.advance(&m.build, range, &others, want, dt);
        m.barred_s = if free { 0. } else { m.barred_s + dt };
        m.mover.bow_to(toward(m.mover.bow(), bow, BOW_PS * dt));
        m.mover.gaze = toward(m.mover.gaze, gaze, GAZE_RPS * dt);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{STEP_S, home_m, muster};
    use super::*;
    use crate::horses::HORSE;
    use crate::{limbs::limbs, zebras};

    fn slope(p: DVec2) -> f64 {
        40. + 0.08 * p.x - 0.05 * p.y
    }

    fn herd(rocks: &[(DVec2, f64)], seed: u32) -> Herd {
        let range = Range::new(
            DVec2::ZERO,
            home_m(HORSE).unwrap(),
            rocks.to_vec(),
            slope,
            |_| false,
        );
        muster::tests::herd(range, seed).unwrap()
    }

    /// Eleven zebras and a foal as a survey stands them, in one 64 m tile.
    fn zebras(rocks: &[(DVec2, f64)], seed: u32) -> Herd {
        let range = Range::new(DVec2::ZERO, 32., rocks.to_vec(), slope, |_| false);
        let legs = limbs(zebras::model().iter().map(|(_, m)| *m));
        let placed = |i: usize| Placed {
            kind: zebras::ZEBRA,
            build: Build::new(
                zebras::ZEBRA,
                legs.clone(),
                if i < 11 { 0.95 } else { 0.65 },
            )
            .unwrap(),
            at: DVec2::new(-3., 2.) + place(i, 0.4, 4.8),
            heading: 0.3 * i as f64,
            dam: (i == 11).then_some(8),
        };
        Herd::new(range, (0..12).map(placed).collect(), seed)
    }

    #[test]
    fn it_grazes_looks_up_and_walks_on_together() {
        for h in [herd(&[], 5), zebras(&[], 5), zebras(&[], 11)] {
            grazes_and_walks(h);
        }
    }

    fn grazes_and_walks(mut h: Herd) {
        let began = h.centre;
        let (mut down, mut up, mut walking) = (0, 0, 0);
        let mut most_walking = 0;
        for _ in 0..(300. / STEP_S) as usize {
            h.advance(STEP_S);
            for m in &h.members {
                down += usize::from(m.mover.bow() > 0.9);
                up += usize::from(m.mover.bow() < 0.1);
            }
            let now = h.members.iter();
            let now = now.filter(|m| matches!(m.doing, Doing::Walk { .. }));
            most_walking = most_walking.max(now.clone().count());
            walking += now.count();
        }
        let all = h.members.len() * (300. / STEP_S) as usize;
        let share = |n: usize| n as f64 / all as f64;
        assert!(share(down) > 0.45, "down {}", share(down));
        assert!((0.02..0.3).contains(&share(up)), "up {}", share(up));
        assert!((0.1..0.6).contains(&share(walking)), "{}", share(walking));
        assert!(most_walking + 2 >= h.members.len(), "{most_walking}");
        assert!(h.centre.distance(began) > 1.);
        // They keep together: seldom is one far from the rest.
        let mut astray = 0;
        for _ in 0..20_000 {
            h.advance(STEP_S);
            let settled = h.stay_s < 20.;
            let far = |m: &&Member| m.mover.at.distance(h.centre) > 25.;
            astray += usize::from(settled) * h.members.iter().filter(far).count();
        }
        let all = h.members.len();
        assert!(astray < 20_000 * all / 200, "{astray} of {all}");
    }

    #[test]
    fn they_keep_clear_of_rocks_and_seldom_brush_past_each_other() {
        let rocks = [
            (DVec2::new(12., 4.), 1.2),
            (DVec2::new(-14., 10.), 0.8),
            (DVec2::new(2., -20.), 1.5),
        ];
        for (seed, mut h) in [1, 8, 21]
            .into_iter()
            .flat_map(|s| [(s, herd(&rocks, s)), (s, zebras(&rocks, s))])
        {
            let (mut brushed, mut all) = (0, 0);
            // Where each last got on from, and how long it has been trying to since (s).
            let mut held: Vec<_> = h.members.iter().map(|m| (m.mover.at, 0.)).collect();
            for _ in 0..6000 {
                h.advance(STEP_S);
                for (i, m) in h.members.iter().enumerate() {
                    let (at, heading) = (m.mover.at, m.mover.heading);
                    let room = |others: &[_]| Mover::room(&m.build, &h.range, others, at, heading);
                    assert!(room(&[]) > -0.09, "{seed}: {i} runs into something");
                    brushed += usize::from(room(&h.bodies(i, at)) < -0.1);
                    all += 1;
                    let goes = matches!(m.doing, Doing::Walk { .. } | Doing::Back { .. });
                    if !goes || at.distance(held[i].0) > 0.5 {
                        held[i] = (at, 0.);
                    }
                    held[i].1 += STEP_S;
                    assert!(held[i].1 < 40., "{seed}: {i} is stuck at {at}");
                }
            }
            assert!(brushed < all / 30, "{seed}: {brushed} of {all}");
        }
    }

    #[test]
    fn hooves_stay_where_they_are_set_and_the_legs_reach_them() {
        for h in [herd(&[], 3), zebras(&[], 3)] {
            keeps_its_feet(h);
        }
    }

    fn keeps_its_feet(mut h: Herd) {
        let mut worst = 0f64;
        for _ in 0..3000 {
            let before: Vec<_> = h.movers().map(Mover::gait_planted).collect();
            h.advance(STEP_S);
            let figures = h.figures(&slope);
            for ((m, before), figure) in h.members.iter().zip(&before).zip(&figures) {
                let tall = f64::from(m.build.limbs[0].hip.y * m.build.scale);
                let after = m.mover.gait_planted();
                for ((a, b), limb) in before.iter().zip(&after).zip(&m.build.limbs) {
                    let Some(b) = b else { continue };
                    if let Some(a) = a {
                        assert_eq!(a, b, "a hoof slid");
                    }
                    let sole = figure.sole(limb, m.build.scale);
                    let want = bevy_math::DVec3::new(b.x, slope(*b), b.y);
                    worst = worst.max(sole.distance(want) / tall);
                }
            }
        }
        assert!(worst < 0.06, "{worst}");
    }
}
