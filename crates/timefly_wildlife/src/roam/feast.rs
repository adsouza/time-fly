//! Hunters at a kill. The prey lies on its side ([`crate::carcass`]) and they stand round it,
//! each at a place of its own, stooping to it: they bite, brace themselves and tug, chew, and now
//! and then look up. Every so often one backs off, stands about for a while and comes back to
//! another place, and one that finds none free waits its turn. Male lions eat first: the
//! lionesses and cubs stand round until the males have had their fill. Bites tear pieces
//! out of the kill ([`crate::bitten`]), which the hunters hold up, chew and swallow.

use super::gait::{Figure, Ground};
use super::mover::{Build, Mover, Want};
use super::{Dice, Range, toward, way, wrapped};
use crate::bitten::{HOLD, LEVELS, SITES};
use crate::carcass::Kill;
use crate::modern::{self, Animal};
use crate::on_foot;
use bevy_math::{DVec2, DVec3, Mat3, Quat, Vec3};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The most hunters at one kill.
pub(super) const MOST: usize = 7;
/// How near (m) the bodies of a feast come to each other.
const APART_M: f64 = 0.06;
/// How long one feeds at a time, looks up, and stands about (s).
const EAT_S: [f64; 2] = [9., 26.];
const LOOK_S: [f64; 2] = [2., 5.5];
const STAND_S: [f64; 2] = [8., 22.];
/// How long a male lion feeds before the others may, and how long he then rests (s).
const MEAL_S: [f64; 2] = [50., 120.];
const REST_S: [f64; 2] = [70., 160.];
/// How long something may bar its way (s) before it thinks again.
const BARRED_S: f64 = 2.;

/// The kill as it lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Carcass {
    pub kill: Kill,
    /// Its size over its model's.
    pub scale: f32,
    /// Where the middle of its trunk is, and the way its head points: its back is on the side of
    /// `way(heading).perp()`.
    pub at: DVec2,
    pub heading: f64,
}

/// A place to feed at.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    /// Which of the kill's sites it is at.
    site: usize,
    /// Where the front teeth close: on the ground plan and how high (m).
    bite: DVec2,
    high: f64,
    /// The way one that feeds there faces.
    heading: f64,
}

impl Carcass {
    /// Half its trunk's length, its half depth and how high it lies (m).
    fn size(&self) -> [f64; 3] {
        let t = self.kill.trunk();
        [0.5 * (t.front - t.back), t.deep, 2. * t.wide]
            .map(|m| f64::from(m) * f64::from(self.scale))
    }

    /// The circles that stand for it.
    fn body(&self) -> [(DVec2, f64); 5] {
        let [long, deep, _] = self.size();
        let along = way(self.heading);
        [-1., -0.5, 0., 0.5, 1.].map(|k| (self.at + along * k * long, deep))
    }

    /// Where one bites at `site`, `level` bites deep, and how high (m).
    fn bite(&self, site: usize, level: u8) -> (DVec2, f64) {
        let sites = self.kill.sites();
        // The teeth sink in, or close on the bottom of the hole.
        let deep = 0.85 * sites.deep(level) + 0.25 * sites.wide;
        let at = sites.all[site].at + sites.all[site].inward * deep;
        let at = (at * self.scale).as_dvec3();
        let along = way(self.heading);
        (self.at + along * at.x + along.perp() * at.z, at.y)
    }

    /// Places for hunters as broad as `wide` (m): along its back, one or two between its legs,
    /// and one at its rump, the best first.
    fn places(&self, wide: f64) -> Vec<Place> {
        let [long, ..] = self.size();
        let (along, back) = (way(self.heading), way(self.heading).perp());
        let place = |site: usize| {
            let (bite, high) = self.bite(site, 0);
            // They fan out, which gives them more room than side by side.
            let aside = (bite - self.at).dot(along) / long;
            let out = match site {
                0..4 => back + along * 0.94 * aside,
                4..6 => -back + along * 0.78 * aside,
                _ => -along,
            };
            Place {
                site,
                bite,
                high,
                heading: (-out).to_angle(),
            }
        };
        // The middle of the back is the best place, then the belly.
        let sites: &[usize] = match 0.57 * wide / long {
            room if room < 0.53 => &[2, 5, 1, 4, 3, 0, 6],
            room if room < 0.7 => &[3, 5, 0, 4, 6],
            room if room < 1.6 => &[3, 5, 0, 6],
            _ => &[2, 5, 6],
        };
        sites.iter().map(|s| place(*s)).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    /// Feeds, or looks up from it, at its place.
    Eat,
    Look,
    /// Backs off from it.
    Leave,
    /// Goes off to stand somewhere, and stands there.
    Stroll(DVec2),
    Stand,
    /// Comes back to its place, and up to it.
    Come,
    Settle,
}

/// How a hunter gets its mouth down to bite.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Bend {
    /// How far down it stoops, and how far ahead of its middle (m) its mouth then is.
    bow: f64,
    reach: f64,
    /// How far (radians) it turns its head down besides.
    nod: f64,
}

impl Bend {
    /// The one that brings the mouth of `build` as low as `high` (m); `None` if it eats no meat.
    fn new(build: &Build, high: f64) -> Option<Self> {
        let (mut low, mut most) = (0., 1.);
        for _ in 0..12 {
            let bow = 0.5 * (low + most);
            if build.mouth(bow)?.y > high {
                low = bow;
            } else {
                most = bow;
            }
        }
        Some(Self {
            bow: most,
            reach: build.mouth(most)?.x,
            nod: build.stoop?.nod(most),
        })
    }
}

#[derive(Clone, Debug)]
struct Feeder {
    build: Build,
    mover: Mover,
    doing: Doing,
    left_s: f64,
    barred_s: f64,
    /// Which place it has.
    place: Option<usize>,
    /// How it gets its mouth down, and how far (radians) it lifts its head between bites.
    bend: Bend,
    lifts: f64,
    /// Where in its round of a bite, a tug and a chew it is, 0 to 1, how long the round is (s),
    /// how hard it tugs, 0 to 1, and to which side.
    round: f64,
    round_s: f64,
    tugs: f64,
    side: f64,
    look: f64,
    /// How much longer (s) one that eats before the others feeds; `None` once he has stood back,
    /// and for the others.
    meal_s: Option<f64>,
    /// How long (s) it has gone without feeding.
    fasts_s: f64,
    /// Which way round the kill it comes to its place, and how often it may still try the other.
    veer: f64,
    tries: u32,
}

/// Whether one of `kind` eats before the others of its group: a male lion.
fn eats_first(kind: usize) -> bool {
    on_foot::resting(kind) == modern::BASE + Animal::Lion as usize
}

impl Feeder {
    fn new(mut build: Build, dice: &mut Dice) -> Option<Self> {
        // Shoulder to shoulder at a kill, they take up no more room than their bodies do.
        build.girth *= if build.limbs.len() == 2 { 0.85 } else { 0.62 };
        build.nose = build.nose.min(1.05 * build.mouth(0.)?.x);
        Some(Self {
            mover: Mover::new(&build, DVec2::ZERO, 0.),
            doing: Doing::Eat,
            left_s: dice.between(3., EAT_S[1]),
            barred_s: 0.,
            place: None,
            bend: Bend::new(&build, 0.)?,
            lifts: build.stoop?.lifts,
            build,
            round: dice.unit(),
            round_s: 2.5,
            tugs: 0.5,
            side: 1.,
            look: 0.,
            meal_s: None,
            fasts_s: 0.,
            veer: 1.,
            tries: 0,
        })
    }

    /// How it bends to feed at `place`.
    fn bend_at(&self, place: &Place) -> Bend {
        Bend::new(&self.build, place.high).unwrap_or(self.bend)
    }

    /// Where its middle is as it feeds at `place`.
    fn spot(&self, place: &Place) -> DVec2 {
        place.bite - way(place.heading) * self.bend_at(place).reach
    }

    /// How far (radians) it is round `kill` to before `place`, the shorter way.
    fn round_to(&self, place: &Place, kill: DVec2) -> f64 {
        let gate = self.spot(place) - way(place.heading) * self.clear_m();
        wrapped((gate - kill).to_angle() - (self.mover.at - kill).to_angle())
    }

    /// How far (m) it backs off before it turns.
    fn clear_m(&self) -> f64 {
        1.05 * self.build.nose + 0.4
    }

    fn does(&mut self, doing: Doing, left_s: f64) {
        (self.doing, self.left_s, self.barred_s) = (doing, left_s, 0.);
    }

    /// Its jaws and head as it goes on feeding for `dt` seconds. Whether it has just torn a piece
    /// off.
    fn bites(&mut self, dice: &mut Dice, dt: f64) -> bool {
        const TEARS: f64 = 0.62;
        let before = self.round;
        self.round += dt / self.round_s;
        if self.round >= 1. {
            self.round = 0.;
            // A bigger mouth takes longer over it.
            self.round_s = dice.between(1.7, 3.6) * self.build.nose.sqrt().clamp(0.9, 1.9);
            self.tugs = dice.between(0.15, 1.);
            self.side = dice.sign();
        }
        let part = |from: f64, to: f64| ((self.round - from) / (to - from)).clamp(0., 1.);
        let ease = |from: f64, to: f64| 0.5 - 0.5 * (PI * part(from, to)).cos();
        // With its head up it opens its jaws, strikes, and shuts them on the flesh; it leans back
        // and tugs with a shake or two until a piece comes away, and chews that with its head up.
        let up = 1. - ease(0.12, 0.22) + ease(TEARS, 0.72);
        let hold = f64::from(HOLD);
        let shuts = 1. - (1. - hold) * ease(0.22, 0.28) - hold * ease(0.9, 0.96);
        // It works the piece back in two gulps, and swallows it.
        let gulps = (PI * (2. * part(0.74, 0.94)).fract()).sin();
        self.mover.gape = ease(0., 0.1) * shuts + 0.25 * gulps;
        let gone = 0.45 * ease(0.78, 0.84) + 0.55 * ease(0.88, 0.94);
        let torn = (TEARS..1.).contains(&self.round);
        self.mover.holds = if torn { 1. - gone } else { 0. };
        let tugs = self.tugs * ease(0.3, 0.45) * (1. - part(0.6, 0.66));
        self.mover.gaze = 0.2 * self.side * tugs * (22. * (self.round - 0.3)).sin();
        let nod = self.bend.nod - self.lifts * (up + 0.35 * gulps);
        self.mover.bite(nod, 3. * dt, tugs);
        before < TEARS && self.round >= TEARS
    }
}

#[derive(Clone, Debug)]
pub struct Feast {
    range: Range,
    carcass: Carcass,
    places: Vec<Place>,
    feeders: Vec<Feeder>,
    /// How many bites are gone from each of the kill's sites.
    eaten: [u8; SITES],
    dice: Dice,
}

impl Feast {
    /// Those of `builds` at `carcass`, on `range`; `None` if they don't eat meat or most of them
    /// find no room round it.
    pub fn new(range: Range, carcass: Carcass, builds: Vec<Build>, seed: u32) -> Option<Self> {
        let mut dice = Dice::new(seed);
        let mut feeders: Vec<Feeder> = builds
            .into_iter()
            .take(MOST)
            .map(|b| Feeder::new(b, &mut dice))
            .collect::<Option<_>>()?;
        let broadest = feeders.iter().max_by(|a, b| {
            let (a, b) = (&a.build, &b.build);
            a.girth.total_cmp(&b.girth)
        })?;
        let clear = |p: &(DVec2, f64)| range.gap(p.0, &[]) > 0.3 * p.1;
        if !carcass.body().iter().all(clear) {
            return None;
        }
        let mut places = carcass.places(2. * (broadest.build.girth + APART_M));
        places.retain(|p| {
            let at = broadest.spot(p);
            Mover::room(&broadest.build, &range, &[], at, p.heading) > 0.
                && Mover::room(
                    &broadest.build,
                    &range,
                    &[],
                    at - way(p.heading) * broadest.clear_m(),
                    p.heading,
                ) > 0.
        });
        if 2 * places.len() < feeders.len().max(2) {
            return None;
        }
        // The males eat first, if there are others to wait for them.
        feeders.sort_by_key(|f| !eats_first(f.build.kind));
        let males = (feeders.iter())
            .filter(|f| eats_first(f.build.kind))
            .count();
        let eat = if (1..feeders.len()).contains(&males) {
            for male in &mut feeders[..males] {
                male.meal_s = Some(dice.between(MEAL_S[0], MEAL_S[1]));
            }
            males
        } else {
            // Of three or more, one may be standing off.
            feeders.len() - usize::from(feeders.len() > 2 && dice.chance(0.5))
        };
        let mut feast = Self {
            range,
            carcass,
            places,
            feeders: Vec::new(),
            eaten: [0; SITES],
            dice,
        };
        for (i, mut feeder) in feeders.drain(..).enumerate() {
            let others = feast.bodies(None);
            let free = |p: &Place| {
                Mover::room(
                    &feeder.build,
                    &feast.range,
                    &others,
                    feeder.spot(p),
                    p.heading,
                ) > 0.
            };
            // One alone has the best place; more of them keep their heads well apart.
            let apart = |p: usize| match i {
                0 if eat > 1 => feast.places[p].bite.distance(feast.carcass.at),
                0 => 0.,
                _ => feast.apart(p, None),
            };
            let place = (0..feast.places.len())
                .filter(|&p| i < eat && feast.free(p) && free(&feast.places[p]))
                .rev()
                .max_by(|a, b| apart(*a).total_cmp(&apart(*b)));
            let (at, heading) = match place {
                Some(p) => (feeder.spot(&feast.places[p]), feast.places[p].heading),
                None => {
                    let at = feast.somewhere(&feeder, None)?;
                    let toward = (feast.carcass.at - at).to_angle();
                    (at, toward + feast.dice.between(-1., 1.))
                }
            };
            feeder.mover = Mover::new(&feeder.build, at, heading);
            feeder.place = place;
            if let Some(p) = place {
                // They have been at it for a while.
                for _ in 0..2 {
                    if feast.dice.chance(0.6) {
                        feast.tears(p);
                    }
                }
                feeder.bend = feeder.bend_at(&feast.places[p]);
                feeder.mover.bow_to(feeder.bend.bow);
            } else {
                let left_s = feast.dice.between(4., STAND_S[1]);
                feeder.does(Doing::Stand, left_s);
            }
            feast.feeders.push(feeder);
        }
        Some(feast)
    }

    pub fn range(&self) -> &Range {
        &self.range
    }

    pub fn range_mut(&mut self) -> &mut Range {
        &mut self.range
    }

    pub fn carcass(&self) -> &Carcass {
        &self.carcass
    }

    pub(super) fn walkers(&mut self) -> impl Iterator<Item = (&Build, &mut Mover)> {
        self.feeders.iter_mut().map(|f| (&f.build, &mut f.mover))
    }

    /// Each hunter's build, and where it is.
    pub fn feeders(&self) -> impl Iterator<Item = (&Build, &Mover)> {
        self.feeders.iter().map(|f| (&f.build, &f.mover))
    }

    /// How the kill lies on `ground` and then how each hunter stands.
    pub fn figures(&self, ground: &Ground) -> Vec<Figure> {
        let [long, deep, _] = self.carcass.size();
        let at = self.carcass.at;
        let (along, back) = (way(self.carcass.heading), way(self.carcass.heading).perp());
        let span = |to: DVec2| {
            let (a, b) = (ground(at - to), ground(at + to));
            (
                DVec3::new(2. * to.x, b - a, 2. * to.y)
                    .as_vec3()
                    .normalize(),
                0.5 * (a + b),
            )
        };
        let ((x, one), (z, other)) = (span(along * long), span(back * deep.max(0.5)));
        let y = z.cross(x).normalize();
        let lies = Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)));
        // It gives a little as they pull at it.
        let tugs: f64 = (self.feeders.iter())
            .filter(|f| f.doing == Doing::Eat)
            .map(|f| f.mover.gaze * (f.build.girth / deep).min(1.))
            .sum();
        let turn = lies * Quat::from_axis_angle(Vec3::X, 0.12 * tugs as f32);
        let mut kill = Figure::lying(DVec3::new(at.x, 0.5 * (one + other), at.y), turn);
        kill.eaten = self.eaten;
        let stand = self.feeders.iter();
        std::iter::once(kill)
            .chain(stand.map(|f| f.mover.figure(&f.build, ground)))
            .collect()
    }

    /// A piece is torn out of the kill at `place`, if there is more to tear there.
    fn tears(&mut self, place: usize) {
        let place = &mut self.places[place];
        let eaten = &mut self.eaten[place.site];
        *eaten = (*eaten + 1).min(LEVELS);
        (place.bite, place.high) = self.carcass.bite(place.site, *eaten);
    }

    /// Whether there is little left to eat at the place the `i`th hunter has.
    fn spent(&self, i: usize) -> bool {
        let site = self.feeders[i].place.map(|p| self.places[p].site);
        site.is_some_and(|s| self.eaten[s] == LEVELS)
    }

    /// Whether nobody has `place`.
    fn free(&self, place: usize) -> bool {
        self.feeders.iter().all(|f| f.place != Some(place))
    }

    /// How far (m) `place` is from the nearest that another than the `but`th feeds at.
    fn apart(&self, place: usize, but: Option<usize>) -> f64 {
        let bite = self.places[place].bite;
        (self.feeders.iter().enumerate())
            .filter(|(i, _)| Some(*i) != but)
            .filter_map(|(_, f)| Some(self.places[f.place?].bite.distance(bite)))
            .fold(f64::MAX, f64::min)
    }

    /// The bodies of all the hunters but `but`, with a little room round each.
    fn bodies(&self, but: Option<usize>) -> Vec<(DVec2, f64)> {
        (self.feeders.iter().enumerate())
            .filter(|(i, _)| Some(*i) != but)
            .flat_map(|(_, f)| f.mover.body(&f.build))
            .map(|(p, r)| (p, r + APART_M))
            .collect()
    }

    /// Somewhere round the kill where `feeder`, the `i`th, can stand out of the others' way.
    fn somewhere(&mut self, feeder: &Feeder, i: Option<usize>) -> Option<DVec2> {
        let mut others = self.bodies(i);
        others.extend(self.carcass.body());
        let [long, ..] = self.carcass.size();
        let from = i.map(|_| feeder.mover.at);
        let mut best: Option<(f64, DVec2)> = None;
        for _ in 0..40 {
            let far = long + feeder.build.sweep() * self.dice.between(2.6, 4.2);
            let at = self.carcass.at + way(self.dice.between(0., TAU)) * far;
            let turns = (0..4).map(|k| f64::from(k) * FRAC_PI_2);
            let room = turns
                .map(|h| Mover::room(&feeder.build, &self.range, &others, at, h))
                .fold(f64::MAX, f64::min);
            if room < 0. {
                continue;
            }
            let cost = from.map_or(far, |p| p.distance(at));
            if best.is_none_or(|(c, _)| cost < c) {
                best = Some((cost, at));
            }
        }
        best.map(|(_, at)| at)
    }

    /// The free place that is nearest for the `i`th hunter to come to, rather one where its head
    /// isn't close to another's.
    fn next_place(&self, i: usize) -> Option<usize> {
        let f = &self.feeders[i];
        let others = self.bodies(Some(i));
        let off = |p: usize| {
            let place = &self.places[p];
            let gate = f.spot(place) - way(place.heading) * f.clear_m();
            let close = self.apart(p, Some(i)) < 0.5 * f.build.nose;
            let eaten = f64::from(self.eaten[place.site]) * f.build.nose;
            f.mover.at.distance(gate) + eaten + if close { 1000. } else { 0. }
        };
        (0..self.places.len())
            .filter(|&p| self.free(p))
            .filter(|&p| {
                let place = &self.places[p];
                let at = f.spot(place);
                Mover::room(&f.build, &self.range, &others, at, place.heading) > 0.
            })
            .min_by(|a, b| off(*a).total_cmp(&off(*b)))
    }

    /// Goes on for `dt` seconds. The hunters that have just begun to growl, by number.
    pub fn advance(&mut self, dt: f64) -> Vec<usize> {
        (0..self.feeders.len())
            .filter(|&i| self.advance_feeder(i, dt))
            .collect()
    }

    /// What the `i`th hunter goes on to do once its time is up. Whether it growls.
    fn decide(&mut self, i: usize) -> bool {
        let waits = self.feeders.iter().any(|f| f.doing == Doing::Stand);
        // A male growls at those that wait for him.
        let (leaves, growls) = match self.feeders[i].meal_s {
            Some(left_s) if left_s <= 0. => (1., 0.15),
            // It goes on to where there is more.
            meal if self.spent(i) => (0.5, if meal.is_some() { 0.4 } else { 0.15 }),
            Some(_) => (0., 0.4),
            None if waits => (0.4, 0.15),
            None => (0.12, 0.15),
        };
        let look = self.dice.between(-0.9, 0.9);
        self.feeders[i].look = look;
        match self.feeders[i].doing {
            Doing::Eat if self.dice.chance(leaves) => {
                self.feeders[i].does(Doing::Leave, 20.);
            }
            Doing::Eat => {
                let left_s = self.dice.between(LOOK_S[0], LOOK_S[1]);
                self.feeders[i].does(Doing::Look, left_s);
                return self.feeders.len() > 1 && self.dice.chance(growls);
            }
            Doing::Look | Doing::Settle if self.astray(i) < 0.2 => {
                let left_s = self.dice.between(EAT_S[0], EAT_S[1]);
                self.feeders[i].does(Doing::Eat, left_s);
            }
            Doing::Stand => self.waits(i),
            Doing::Leave if self.feeders[i].barred_s > BARRED_S && self.astray(i) < 1. => {
                // Someone is behind it: it feeds on.
                self.feeders[i].does(Doing::Settle, 14.);
            }
            Doing::Come if self.feeders[i].tries > 0 && self.feeders[i].left_s > 0. => {
                // Someone is in its way: it tries the other way round.
                let f = &mut self.feeders[i];
                (f.tries, f.veer, f.barred_s) = (f.tries - 1, -f.veer, 0.);
                self.makes_way(i);
            }
            Doing::Leave | Doing::Come | Doing::Look | Doing::Settle => {
                self.strolls(i);
            }
            Doing::Stroll(_) => self.stands(i),
        }
        false
    }

    /// What the `i`th hunter, which has stood off for a while, goes on to do.
    fn waits(&mut self, i: usize) {
        if self.must_wait(i) {
            // It is restless, and tries another spot now and then.
            if self.dice.chance(0.3) {
                self.strolls(i);
            } else {
                self.stands(i);
            }
        } else if let Some(j) = self.before(i) {
            self.feeders[j].left_s = 0.;
            self.feeders[i].left_s = self.dice.between(1., 3.);
        } else if let Some(p) = self.next_place(i) {
            let f = &mut self.feeders[i];
            f.place = Some(p);
            f.veer = f.round_to(&self.places[p], self.carcass.at).signum();
            f.tries = 3;
            f.does(Doing::Come, 40.);
        } else {
            self.feeders[i].left_s = self.dice.between(1., 3.);
        }
    }

    /// The nearest that stands about close to the `i`th hunter goes to stand somewhere else.
    fn makes_way(&mut self, i: usize) {
        let f = &self.feeders[i];
        let near = 1.2 * f.build.sweep();
        let off = |j: usize| self.feeders[j].mover.at.distance(f.mover.at);
        let stander = (0..self.feeders.len())
            .filter(|&j| self.feeders[j].doing == Doing::Stand && off(j) < near)
            .min_by(|a, b| off(*a).total_cmp(&off(*b)));
        if let Some(j) = stander {
            self.strolls(j);
        }
    }

    /// The `i`th hunter leaves its place, if it has one, to stand somewhere else.
    fn strolls(&mut self, i: usize) {
        self.feeders[i].place = None;
        let feeder = self.feeders[i].clone();
        match self.somewhere(&feeder, Some(i)) {
            Some(to) => self.feeders[i].does(Doing::Stroll(to), 30.),
            None => self.stands(i),
        }
    }

    /// How far (m) the `i`th hunter is from where it feeds.
    fn astray(&self, i: usize) -> f64 {
        let f = &self.feeders[i];
        let spot = |p: usize| f.mover.at.distance(f.spot(&self.places[p]));
        f.place.map_or(0., spot)
    }

    /// Whether the `i`th hunter must wait for one that eats before it.
    fn must_wait(&self, i: usize) -> bool {
        self.feeders[i].meal_s.is_none() && self.feeders.iter().any(|f| f.meal_s.is_some())
    }

    /// One that stands waiting too, has gone longer without feeding than the `i`th and has a place
    /// to come to.
    fn before(&self, i: usize) -> Option<usize> {
        if self.feeders[i].meal_s.is_some() {
            return None;
        }
        let fasts = |j: usize| self.feeders[j].fasts_s;
        (0..self.feeders.len())
            .filter(|&j| self.feeders[j].doing == Doing::Stand && fasts(j) > fasts(i))
            .filter(|&j| self.feeders[j].meal_s.is_none() && self.next_place(j).is_some())
            .max_by(|a, b| fasts(*a).total_cmp(&fasts(*b)))
    }

    /// The `i`th hunter stands where it is for a while and has no place.
    fn stands(&mut self, i: usize) {
        self.feeders[i].place = None;
        let full = self.feeders[i].meal_s.take_if(|left_s| *left_s <= 0.);
        let [least, most] = if full.is_some() { REST_S } else { STAND_S };
        let left_s = self.dice.between(least, most);
        self.feeders[i].does(Doing::Stand, left_s);
    }

    /// Moves the `i`th hunter on; whether it has just begun to growl.
    fn advance_feeder(&mut self, i: usize, dt: f64) -> bool {
        self.feeders[i].left_s -= dt;
        self.feeders[i].fasts_s += dt;
        let mut growls = false;
        let stays = matches!(
            self.feeders[i].doing,
            Doing::Eat | Doing::Look | Doing::Stand
        );
        if self.feeders[i].left_s < 0. || !stays && self.feeders[i].barred_s > BARRED_S {
            growls = self.decide(i);
        }
        let mut others = self.bodies(Some(i));
        let near = matches!(
            self.feeders[i].doing,
            Doing::Eat | Doing::Look | Doing::Leave | Doing::Settle
        );
        if !near {
            others.extend(self.carcass.body().map(|(p, r)| (p, r + APART_M)));
        }
        let f = &mut self.feeders[i];
        let place = f.place.map(|p| self.places[p]);
        let spot = place.map(|p| (f.spot(&p), p.heading));
        let stay = Want {
            heading: f.mover.heading,
            pace: 0.,
            turn: 0.,
        };
        let goes = |f: &Feeder, to: DVec2| {
            let off = to - f.mover.at;
            let slow = (off.length() / (0.5 * f.build.stride_m)).clamp(0.25, 1.);
            Want {
                heading: (f.mover).steer(&f.build, &self.range, &others, off.to_angle()),
                pace: slow * f.build.walk_mps,
                turn: f.build.turn_rps,
            }
        };
        let want = match (f.doing, spot) {
            (Doing::Leave, Some((spot, heading))) => {
                if f.mover.at.distance(spot) > f.clear_m() {
                    f.left_s = 0.;
                }
                Want {
                    heading,
                    // It has its head up first.
                    pace: if f.mover.bow() > 0.3 { 0. } else { -0.6 } * f.build.walk_mps,
                    turn: 0.4 * f.build.turn_rps,
                }
            }
            (Doing::Stroll(to), _) => {
                if f.mover.at.distance(to) < 0.3 * f.build.nose {
                    f.left_s = 0.;
                }
                goes(f, to)
            }
            (Doing::Come, Some((spot, heading))) => {
                let gate = spot - way(heading) * f.clear_m();
                let kill = self.carcass.at;
                let left = place.map_or(0., |p| f.round_to(&p, kill));
                if f.mover.at.distance(gate) < 0.25 * f.build.nose + 0.1 {
                    f.does(Doing::Settle, 14.);
                }
                if left.abs() < 0.7 {
                    goes(f, gate)
                } else {
                    // It goes round behind those that feed.
                    let on = (f.mover.at - kill).to_angle() + 0.7 * f.veer;
                    goes(f, kill + way(on) * 1.2 * gate.distance(kill))
                }
            }
            (Doing::Settle, Some((spot, heading))) => {
                let off = spot - f.mover.at;
                let on = off.dot(way(heading));
                let faces = wrapped(heading - f.mover.heading).abs() < 0.25;
                if on < 0.04 && faces {
                    f.left_s = 0.;
                }
                // It comes in along the line of its place.
                let aside = off.dot(way(heading).perp());
                let heading = heading + (1.5 * aside / f.build.nose).clamp(-0.5, 0.5) * on.min(1.);
                let slow = (1.5 * on / f.build.nose).clamp(0.12, 0.7);
                Want {
                    heading,
                    pace: if faces && on > 0.02 { slow } else { 0. } * f.build.walk_mps,
                    turn: f.build.turn_rps,
                }
            }
            (Doing::Stand, _) => {
                let to = (self.carcass.at - f.mover.at).to_angle();
                // It keeps the kill more or less in sight.
                let off = wrapped(to - f.mover.heading);
                Want {
                    heading: f.mover.heading + if off.abs() > 1.1 { off } else { 0. },
                    pace: 0.,
                    turn: 0.5 * f.build.turn_rps,
                }
            }
            (Doing::Eat, Some((spot, heading))) => {
                // It steps up as the hole gets deeper.
                let on = (spot - f.mover.at).dot(way(heading));
                let pace = if on > 0.04 { 0.15 } else { 0. } * f.build.walk_mps;
                Want {
                    heading,
                    pace,
                    ..stay
                }
            }
            (_, Some((_, heading))) => Want { heading, ..stay },
            _ => stay,
        };
        let free = (f.mover).advance(&f.build, &self.range, &others, want, dt);
        f.barred_s = if free { 0. } else { f.barred_s + dt };
        self.advance_head(i, growls, dt);
        growls
    }

    /// The same for its head and jaws, and what they tear off.
    fn advance_head(&mut self, i: usize, growls: bool, dt: f64) {
        let f = &mut self.feeders[i];
        let mut torn = false;
        if f.doing == Doing::Eat {
            torn = f.bites(&mut self.dice, dt);
            f.meal_s = f.meal_s.map(|left_s| left_s - dt);
            f.fasts_s = 0.;
        } else {
            f.mover.bite(0., 0.9 * dt, 0.);
            f.mover.holds = toward(f.mover.holds, 0., 1.5 * dt);
            f.round = 0.;
            f.mover.gaze = toward(f.mover.gaze, f.look, 0.9 * dt);
            // It chews on for a while.
            let chews = if f.doing == Doing::Look {
                0.1 * (5. * f.left_s).sin().max(0.)
            } else {
                0.
            };
            let gape = if growls { 0.8 } else { chews };
            f.mover.gape = toward(f.mover.gape, gape, 2.5 * dt);
        }
        // Looking up, it stays half crouched over its meat.
        let bow = match f.doing {
            Doing::Eat => f.bend.bow,
            Doing::Look => 0.42 * f.bend.bow,
            _ => 0.,
        };
        let bow = toward(f.mover.bow(), bow, 0.8 * dt);
        f.mover.bow_to(bow);
        // A lion's mouthful is small beside a hole; a tyrannosaur's isn't.
        let whole = if f.build.limbs.len() == 2 { 0.7 } else { 0.3 };
        if let Some(p) = f.place.filter(|_| torn)
            && self.dice.chance(whole)
        {
            self.tears(p);
        }
        if let Some(p) = self.feeders[i].place {
            self.feeders[i].bend = self.feeders[i].bend_at(&self.places[p]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::STEP_S;
    use super::super::herds_tests::legs_of;
    use super::*;
    use crate::{animal_scale, bitten, herds, modern, on_foot, theropods};
    use timefly_core::fauna::modern::Animal;

    fn build(kind: usize) -> Build {
        Build::new(kind, legs_of(kind), animal_scale(kind)).unwrap()
    }

    fn open() -> Range {
        Range::new(DVec2::ZERO, 32., Vec::new(), |_| 0., |_| false)
    }

    fn lying(kill: Kill, scale: f32) -> Carcass {
        Carcass {
            kill,
            scale,
            at: DVec2::new(3., -2.),
            heading: 0.8,
        }
    }

    fn feasts() -> Vec<Feast> {
        let up = |kind| build(on_foot::walking(kind).unwrap());
        let lion = up(herds::LIONESS);
        let bear = up(modern::BASE + Animal::Grizzly as usize);
        let rex = build(theropods::TYRANNOSAUR);
        let allosaur = build(theropods::ALLOSAUR);
        [
            (lying(Kill::Zebra, 1.), vec![lion; 5]),
            (lying(Kill::Hind, 1.2), vec![bear]),
            (lying(Kill::Horned, 1.), vec![rex; 2]),
            (lying(Kill::Plated, 1.), vec![allosaur; 3]),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (carcass, builds))| Feast::new(open(), carcass, builds, i as u32 * 77).unwrap())
        .collect()
    }

    #[test]
    fn they_feed_with_their_mouths_at_the_kill() {
        for feast in feasts() {
            let [long, deep, high] = feast.carcass.size();
            let mut eat = 0;
            for f in feast.feeders.iter().filter(|f| f.doing == Doing::Eat) {
                eat += 1;
                let mouth = f.build.mouth(f.mover.bow()).unwrap();
                assert!(mouth.y > 0.3 * high && mouth.y < high, "{mouth} of {high}");
                let at = f.mover.at + way(f.mover.heading) * mouth.x - feast.carcass.at;
                assert!(at.length() < (long * long + deep * deep).sqrt(), "{at}");
            }
            assert!(eat > 0 && 2 * eat >= feast.feeders.len(), "{eat}");
        }
    }

    #[test]
    fn they_open_their_jaws_and_shut_them_on_the_flesh() {
        for mut feast in feasts() {
            let mut widest = 0_f64;
            let (mut low, mut high) = (f32::MAX, f32::MIN);
            for _ in 0..(60. / STEP_S) as usize {
                feast.advance(STEP_S);
                let f = &feast.feeders[0];
                if f.doing != Doing::Eat || f.mover.bow() < f.bend.bow {
                    continue;
                }
                widest = widest.max(f.mover.gape);
                let dip = f.mover.figure(&f.build, &|_| 0.).dip;
                (low, high) = (low.min(dip), high.max(dip));
                if (0.3..0.6).contains(&f.round) {
                    // Its teeth are in it, not shut on nothing.
                    assert!((0.3..0.5).contains(&f.mover.gape), "{}", f.mover.gape);
                }
            }
            assert!(widest > 0.95, "{widest}");
            // It lifts its head clear between bites.
            let lifts = feast.feeders[0].lifts as f32;
            assert!(high - low > 0.9 * lifts, "{low} {high}");
        }
    }

    #[test]
    fn their_teeth_meet_where_their_models_hold_the_meat() {
        let walking = on_foot::RESTING.map(|k| on_foot::walking(k).unwrap());
        let models = walking.into_iter().zip(on_foot::models());
        let models = models.chain(theropods::ALL.map(|k| (k, theropods::model(k))));
        for (kind, model) in models {
            let Some(stoop) = build(kind).stoop else {
                continue;
            };
            let limbs = legs_of(kind);
            let tall = limbs.iter().map(|l| l.hip.y).fold(0., f32::max);
            let grip = (bitten::grip(&model).unwrap() / tall).truncate().as_dvec2();
            assert!(grip.distance(stoop.mouth) < 0.06, "{kind} {grip} {stoop:?}");
        }
    }

    #[test]
    fn they_tear_pieces_out_of_the_kill_and_swallow_them() {
        for mut feast in feasts() {
            let first = feast.eaten;
            let mut held = false;
            for _ in 0..(300. / STEP_S) as usize {
                let before = feast.eaten;
                feast.advance(STEP_S);
                for (site, (was, is)) in before.iter().zip(&feast.eaten).enumerate() {
                    assert!((*was..=(*was + 1).min(LEVELS)).contains(is));
                    // Only one that feeds there, with the piece in its jaws, has torn it out.
                    let tore = |f: &Feeder| {
                        f.mover.holds > 0.9 && f.place.is_some_and(|p| feast.places[p].site == site)
                    };
                    assert!(was == is || feast.feeders.iter().any(tore));
                }
                held |= feast.feeders.iter().any(|f| f.mover.holds > 0.);
            }
            assert!(held && feast.eaten != first, "{first:?}");
            assert_eq!(feast.figures(&|_| 0.)[0].eaten, feast.eaten);
        }
    }

    #[test]
    fn they_take_turns_and_never_run_into_each_other() {
        for mut feast in feasts() {
            let mut eaten = vec![0.; feast.feeders.len()];
            let mut away = 0;
            for _ in 0..(1200. / STEP_S) as usize {
                feast.advance(STEP_S);
                for (i, f) in feast.feeders.iter().enumerate() {
                    if f.doing == Doing::Eat {
                        eaten[i] += STEP_S;
                        assert!(feast.astray(i) < 0.25, "{i} {}", feast.astray(i));
                    }
                    away += usize::from(matches!(f.doing, Doing::Stroll(_)));
                }
                for (i, f) in feast.feeders.iter().enumerate() {
                    // Their trunks never overlap.
                    for g in &feast.feeders[..i] {
                        let gap = f.mover.at.distance(g.mover.at);
                        assert!(gap > 1.2 * f.build.girth, "{i} {gap}");
                    }
                }
            }
            assert!(eaten.iter().all(|s| *s > 120.), "{eaten:?}");
            assert!(away > 0);
        }
    }

    #[test]
    fn a_male_lion_eats_his_fill_before_the_others_of_his_pride() {
        let up = |kind| build(on_foot::walking(kind).unwrap());
        let male = up(modern::BASE + Animal::Lion as usize);
        for seed in 0..6 {
            // The survey's order doesn't matter.
            let mut pride = vec![up(herds::LIONESS); 4];
            pride.insert(seed as usize % 5, male.clone());
            let kill = lying(Kill::Zebra, 1.);
            let mut feast = Feast::new(open(), kill, pride, seed * 91).unwrap();
            assert_eq!(feast.feeders[0].build.kind, male.kind);
            let mut eaten = [0.; 5];
            for _ in 0..(900. / STEP_S) as usize {
                feast.advance(STEP_S);
                for (i, f) in feast.feeders.iter().enumerate() {
                    if f.place.is_some() && i > 0 {
                        assert!(eaten[0] >= MEAL_S[0], "{i} after {}", eaten[0]);
                    }
                    if f.doing == Doing::Eat {
                        eaten[i] += STEP_S;
                    }
                }
            }
            assert!(eaten.iter().all(|s| *s > 60.), "{eaten:?}");
        }
        // Alone at a kill, he has nobody to come before.
        let alone = Feast::new(open(), lying(Kill::Zebra, 1.), vec![male], 5).unwrap();
        assert_eq!(alone.feeders[0].meal_s, None);
    }

    #[test]
    fn no_kill_lies_where_there_is_no_room_for_those_that_feed_on_it() {
        let trees = (0..400)
            .map(|i| {
                (
                    DVec2::new(f64::from(i % 20), f64::from(i / 20)) * 2.5 - 25.,
                    0.3,
                )
            })
            .collect();
        let wood = Range::new(DVec2::ZERO, 32., trees, |_| 0., |_| false);
        let rex = build(theropods::TYRANNOSAUR);
        assert!(Feast::new(wood, lying(Kill::Horned, 1.), vec![rex], 5).is_none());
        let moose = build(modern::BASE + Animal::Moose as usize);
        assert!(Feast::new(open(), lying(Kill::Hind, 1.), vec![moose], 5).is_none());
    }
}
