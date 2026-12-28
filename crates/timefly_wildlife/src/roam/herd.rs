//! A herd of horses at grass: each crops where it stands, takes a step or two on with its head
//! down, and now and then looks up. After a while the lead mare walks off to fresh grass and the
//! rest follow one after another, the foals beside their dams.

use super::gait::{Figure, Ground};
use super::mover::{Build, Mover, Want};
use super::{Dice, Range, toward, way, wrapped};
use crate::horses::{HORSE, coat_of, kind_of};
use crate::limbs::Limb;
use bevy_math::DVec2;
use std::f64::consts::TAU;

/// Half the side of the ground a herd keeps to (m), about where it is met.
pub const HOME_M: f64 = 48.0;
/// How many grown horses a herd has, and foals.
const GROWN: [f64; 2] = [8., 14.];
const FOALS: [f64; 2] = [1., 3.];
/// The fewest that make a herd.
const FEWEST: usize = 4;
/// How far apart they graze (m).
const APART_M: f64 = 3.6;
/// How long they stay at one place (s), and how far off (m) the next is at least.
const STAY_S: [f64; 2] = [35., 80.];
const ONWARD_M: f64 = 18.;
/// How long one keeps on toward its place (s), and how long something may bar its way before it
/// steps back to try another.
const PATIENCE_S: f64 = 75.;
const BARRED_S: f64 = 1.2;
/// How far (m) from its place one that is held up tries another way there.
const ASTRAY_M: f64 = 5.;
/// How near (m) others have to be for one to mind them.
const HEEDED_M: f64 = 5.;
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

#[derive(Clone, Debug)]
struct Member {
    /// Its model: a horse in its own coat.
    kind: usize,
    build: Build,
    mover: Mover,
    doing: Doing,
    /// Where it is about to follow the herd to, and in how long (s).
    called: Option<(DVec2, f64)>,
    /// Its place in the herd, from the middle (m).
    place: DVec2,
    /// The mare a foal keeps beside.
    dam: Option<usize>,
    /// How much brisker than its own walk it follows.
    brisk: f64,
    bow: f64,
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
    centre: DVec2,
    stay_s: f64,
    dice: Dice,
}

/// The `i`th place in a herd: on a spiral out from the middle.
fn place(i: usize, turn: f64) -> DVec2 {
    way(turn + 2.399_963 * i as f64) * APART_M * (i as f64).sqrt()
}

impl Herd {
    /// A herd with legs like `limbs` round `at` on `range`, facing about `heading`. `None` where
    /// too few have room.
    pub fn new(limbs: &[Limb], range: Range, at: DVec2, heading: f64, seed: u32) -> Option<Self> {
        let mut dice = Dice::new(seed);
        let grown = dice.between(GROWN[0], GROWN[1] + 1.).floor() as usize;
        let foals = dice.between(FOALS[0], FOALS[1] + 1.).floor() as usize;
        let mut herd = Self {
            members: Vec::with_capacity(grown + foals),
            range,
            centre: at,
            stay_s: dice.between(0.3 * STAY_S[0], STAY_S[1]),
            dice,
        };
        for i in 0..3 * grown {
            if herd.members.len() < grown {
                let spot = place(i, heading) + herd.jitter();
                let scale = herd.dice.between(0.92, 1.06);
                herd.stand(limbs, spot, heading, scale, None, seed ^ (i as u32 * 7919));
            }
        }
        if herd.members.len() < FEWEST {
            return None;
        }
        for i in 0..foals.min(herd.members.len() - 1) {
            // The lead mare goes first and alone.
            let dam = 1 + i;
            let side = way(herd.members[dam].mover.heading).perp() * herd.dice.sign();
            let spot = herd.members[dam].place + side * 1.5;
            let scale = herd.dice.between(0.6, 0.7);
            let id = seed ^ (0x5bd1 + i as u32 * 104_729);
            herd.stand(limbs, spot, heading, scale, Some(dam), id);
        }
        Some(herd)
    }

    /// Puts one of `scale` at `place` from the middle, if there is room.
    fn stand(
        &mut self,
        limbs: &[Limb],
        place: DVec2,
        heading: f64,
        scale: f64,
        dam: Option<usize>,
        seed: u32,
    ) {
        let Some(build) = Build::new(HORSE, limbs.to_vec(), scale as f32) else {
            return;
        };
        let (at, heading) = (
            self.centre + place,
            heading + self.dice.between(-1.4, 1.4) * f64::from(u8::from(dam.is_none())),
        );
        let others = self.bodies(usize::MAX, at);
        if Mover::room(&build, &self.range, &others, at, heading) < 0.1 {
            return;
        }
        let left_s = self.dice.between(1., 9.);
        let brisk = self.dice.between(1., 1.22);
        self.members.push(Member {
            kind: kind_of(coat_of(seed)),
            mover: Mover::new(&build, at, heading),
            build,
            doing: Doing::Graze { left_s },
            called: None,
            place,
            dam,
            brisk: if dam.is_some() { 1.25 } else { brisk },
            bow: 1.,
            barred_s: 0.,
            held: 0,
            phase: self.dice.between(0., TAU),
        });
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

    /// The model of each and its size, the lead mare first.
    pub fn horses(&self) -> impl Iterator<Item = (usize, f32)> + '_ {
        self.members.iter().map(|m| (m.kind, m.build.scale))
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
            figure.bow = (m.bow + nod).clamp(0., 1.) as f32;
            figure
        };
        self.members.iter().map(figure).collect()
    }

    /// The circles round the bodies near `at`, but for the `i`th's.
    fn bodies(&self, i: usize, at: DVec2) -> Vec<(DVec2, f64)> {
        self.members
            .iter()
            .enumerate()
            .filter(|(j, m)| *j != i && m.mover.at.distance(at) < HEEDED_M)
            .flat_map(|(_, m)| m.mover.body(&m.build))
            .collect()
    }

    /// Fresh grass to move on to: of a few places the one most nearly ahead of the lead mare.
    fn onward(&mut self) -> Option<DVec2> {
        let far = self.range.half() - 13.;
        let lead = self.members[0].mover.heading;
        let mut best: Option<(f64, DVec2)> = None;
        for _ in 0..16 {
            let aside = DVec2::new(self.dice.between(-far, far), self.dice.between(-far, far));
            let to = self.range.centre() + aside;
            let off = to - self.centre;
            if off.length() < ONWARD_M {
                continue;
            }
            // Room for most of the herd there, and a way through to it.
            let shut = (0..9)
                .filter(|i| self.range.gap(to + place(*i, 0.), &[]) < 0.6)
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

    /// Calls the herd on to `to`: the lead mare, then the rest from the nearest to it.
    fn call(&mut self, to: DVec2) {
        self.centre = to;
        let turn = self.dice.between(0., TAU);
        let mut order: Vec<usize> = (1..self.members.len()).collect();
        order.sort_by(|a, b| {
            let off = |i: usize| self.members[i].mover.at.distance_squared(to);
            off(*a).total_cmp(&off(*b))
        });
        let mut wait = 0.;
        for (n, i) in std::iter::once(0).chain(order).enumerate() {
            let mut spot = place(n, turn) + self.jitter();
            // Where something stands it closes up toward the middle.
            while spot.length() > 1. && self.range.gap(to + spot, &[]) < 0.8 {
                spot *= 0.7;
            }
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
            let side = way(self.dice.between(0., TAU)) * 1.6;
            self.members[i].place = self.members[dam].place + side;
            self.members[i].called = Some((beside + side, wait + 0.6));
        }
    }

    /// Goes on for `dt` seconds.
    pub fn advance(&mut self, dt: f64) {
        self.stay_s -= dt;
        if self.stay_s <= 0. {
            self.stay_s = self.dice.between(STAY_S[0], STAY_S[1]);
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
                    left_s: PATIENCE_S,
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
            self.members[i].held = held.min(3);
            self.members[i].doing = match doing {
                Doing::Walk { to, .. } if at.distance(to) > ASTRAY_M => Doing::Back {
                    to,
                    left_s: self.dice.between(0.8, 2.4),
                    spin: self.dice.sign(),
                },
                Doing::Back { to, .. } => Doing::Walk {
                    to,
                    left_s: PATIENCE_S,
                },
                _ => self.next(i),
            };
            self.members[i].barred_s = 0.;
        }
        let mut others = self.bodies(i, self.members[i].mover.at);
        for (_, radius) in &mut others {
            *radius *= 1. - 0.08 * f64::from(self.members[i].held);
        }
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
        m.bow = toward(m.bow, bow, BOW_PS * dt);
        m.mover.gaze = toward(m.mover.gaze, gaze, GAZE_RPS * dt);
    }
}

#[cfg(test)]
mod tests {
    use super::super::STEP_S;
    use super::*;
    use crate::{horses, limbs::limbs};

    fn legs() -> Vec<Limb> {
        limbs(horses::model(0).iter().map(|(_, m)| *m))
    }

    fn slope(p: DVec2) -> f64 {
        40. + 0.08 * p.x - 0.05 * p.y
    }

    fn herd(rocks: &[(DVec2, f64)], seed: u32) -> Option<Herd> {
        let range = Range::new(DVec2::ZERO, HOME_M, rocks.to_vec(), slope, |_| false);
        Herd::new(&legs(), range, DVec2::new(4., -6.), 0.8, seed)
    }

    #[test]
    fn a_herd_has_grown_horses_foals_and_many_coats() {
        let mut coats = std::collections::HashSet::new();
        for seed in 0..30 {
            let h = herd(&[], seed * 977).unwrap();
            let (foals, grown): (Vec<_>, Vec<_>) = h.horses().partition(|(_, s)| *s < 0.8);
            assert!((8..=14).contains(&grown.len()), "{}", grown.len());
            assert!(foals.len() <= 3);
            coats.extend(h.horses().map(|(k, _)| k));
            assert!(h.horses().all(|(k, _)| horses::is_horse(k)));
        }
        assert_eq!(coats.len(), horses::COATS.len());
    }

    #[test]
    fn it_grazes_looks_up_and_walks_on_together() {
        let mut h = herd(&[], 5).unwrap();
        let began = h.centre;
        let (mut down, mut up, mut walking) = (0, 0, 0);
        let mut most_walking = 0;
        for _ in 0..(300. / STEP_S) as usize {
            h.advance(STEP_S);
            for m in &h.members {
                down += usize::from(m.bow > 0.9);
                up += usize::from(m.bow < 0.1);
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
        assert!(astray < 20_000 * h.members.len() / 200, "{astray}");
    }

    #[test]
    fn they_keep_clear_of_rocks_and_of_each_other() {
        let rocks = [
            (DVec2::new(12., 4.), 1.2),
            (DVec2::new(-14., 10.), 0.8),
            (DVec2::new(2., -24.), 1.5),
        ];
        for seed in [1, 8, 21] {
            let mut h = herd(&rocks, seed).unwrap();
            for _ in 0..4000 {
                h.advance(STEP_S);
                for (i, m) in h.members.iter().enumerate() {
                    let others = h.bodies(i, m.mover.at);
                    let (at, heading) = (m.mover.at, m.mover.heading);
                    let room = Mover::room(&m.build, &h.range, &others, at, heading);
                    assert!(room > -0.09, "{seed}: {i} runs {room} into something");
                }
            }
        }
    }

    #[test]
    fn hooves_stay_where_they_are_set_and_the_legs_reach_them() {
        let mut h = herd(&[], 3).unwrap();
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

    #[test]
    fn a_grazing_mouth_is_at_the_grass() {
        let [neck, head] = horses::NECK.bent(1.);
        // The nose and the poll as modelled.
        let nose = horses::nose();
        let at = head.apply(nose);
        assert!((-0.01..0.08).contains(&at.y), "the mouth is {} m up", at.y);
        let poll = horses::NECK.poll;
        assert!(neck.apply(poll).distance(head.apply(poll)) < 1e-4);
        assert!(at.x > 0.75, "{} m ahead", at.x);
        let [_, up] = horses::NECK.bent(0.);
        assert!(up.apply(nose).distance(nose) < 1e-5);
    }

    #[test]
    fn no_herd_where_there_is_no_room() {
        let range = Range::new(
            DVec2::ZERO,
            HOME_M,
            Vec::new(),
            |_| 0.,
            |p| p.length() > 2.5,
        );
        assert!(Herd::new(&legs(), range, DVec2::ZERO, 0., 4).is_none());
    }
}
