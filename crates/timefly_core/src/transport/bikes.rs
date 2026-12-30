//! People on bicycles: along today's cycle lanes and paths (Tony, 2026-12-30: "people actually
//! riding bikes along them when the fly is nearby"), and by the kerbs of other streets, today and
//! in the years since people cycled. Here is where they ride ([`Lanes`]) and how they move
//! ([`Riders`]), minding what else drives ([`Vehicle`]). The settlement tiles say where the lanes
//! are drawn ([`Lane`]); how a rider looks is `timefly_settlement::cyclists`.
use std::collections::{HashMap, VecDeque};

use bevy_math::{DVec2, DVec3, IVec2, Vec3Swizzles};

use crate::deep_time::YearCe;
use crate::settlement::city::bike_racks::Cycling;

/// A stretch along which people ride one way, from its first end to its last (m, in the region).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Lane {
    pub ends: [DVec2; 2],
    /// Its surface's height (m) over the road or path drawn there or, where it lies beside the
    /// road, over the ground.
    pub over: Over,
    /// How much people cycle in its city: which of [`APART_M`].
    pub busy: u8,
    /// Whether it is no cycle lane or path, only the side of a street.
    pub street: bool,
}

/// How far (m) apart people ride one way: where few cycle, where some do and where many do.
const APART_M: [f64; 3] = [55.0, 38.0, 24.0];
/// And by the kerb of a street that has no lane for them.
const STREET_APART_M: [f64; 3] = [700.0, 300.0, 80.0];
/// How much more seldom someone turns from a lane into a street that has none.
const OFF_LANES: f64 = 0.15;

/// Bicycles with two wheels of one size and air in their tyres: from the 1890s.
const RIDDEN_FROM_CE: YearCe = YearCe(1895.0);
/// And from when a few people had one even where cycling never caught on.
const EVERYWHERE_FROM_CE: YearCe = YearCe(1920.0);

/// Whether people rode bicycles in the streets in `year`, in a country where they cycle as much
/// as `cycling` then.
pub fn ridden(year: YearCe, cycling: Cycling) -> bool {
    year >= EVERYWHERE_FROM_CE || (year >= RIDDEN_FROM_CE && cycling > Cycling::Little)
}

#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Over {
    Road(f32),
    Ground(f32),
    /// It is a bridge's deck, or a ramp up to one.
    Deck,
}

impl Lane {
    fn way(&self) -> DVec2 {
        (self.ends[1] - self.ends[0]).normalize_or_zero()
    }

    fn length_m(&self) -> f64 {
        self.ends[0].distance(self.ends[1])
    }

    /// How many people ride it at once.
    fn holds(&self) -> f64 {
        let apart = if self.street { STREET_APART_M } else { APART_M };
        self.length_m() / apart[usize::from(self.busy).min(2)]
    }
}

/// Ends this near (m) each other are one place: a lane goes on there.
const JOINED_M: f64 = 1.5;
/// A line by the kerb breaks off at a bend, to go on at most so far (m) away, maybe further back.
const BENT_M: f64 = 4.0;
/// How far (m) ahead a rider looks for the next lane where one stops: over a junction.
const ACROSS_M: f64 = 24.0;
/// And, where none goes on, for one to turn back by.
const BACK_M: f64 = 16.0;

/// Lanes put together: which ones follow each.
#[derive(Clone, Debug, Default)]
pub struct Lanes {
    lanes: Vec<Lane>,
    onward: Vec<Vec<u32>>,
}

/// The lanes by where they start.
struct Starts<'a> {
    lanes: &'a [Lane],
    cells: HashMap<IVec2, Vec<u32>>,
}

impl<'a> Starts<'a> {
    fn cell(p: DVec2) -> IVec2 {
        (p / ACROSS_M).floor().as_ivec2()
    }

    fn of(lanes: &'a [Lane]) -> Self {
        let mut cells: HashMap<IVec2, Vec<u32>> = HashMap::new();
        for (k, lane) in lanes.iter().enumerate() {
            let cell = Self::cell(lane.ends[0]);
            cells.entry(cell).or_default().push(k as u32);
        }
        Starts { lanes, cells }
    }

    /// Those that start within `reach` (at most [`ACROSS_M`]) of `p`.
    fn near(&self, p: DVec2, reach: f64) -> impl Iterator<Item = u32> {
        let home = Self::cell(p);
        (-1..=1)
            .flat_map(move |x| (-1..=1).map(move |y| home + IVec2::new(x, y)))
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
            .copied()
            .filter(move |&k| self.lanes[k as usize].ends[0].distance(p) < reach)
    }

    /// The lanes that lane `k` goes on by: the same line's next piece, or else those over the
    /// junction where it stops, or else those that lead back.
    fn after(&self, k: usize) -> Vec<u32> {
        let from = self.lanes[k];
        let (end, way) = (from.ends[1], from.way());
        let ahead = |&next: &u32, least: f64| self.lanes[next as usize].way().dot(way) > least;
        let mut on: Vec<u32> = self
            .near(end, JOINED_M)
            .filter(|n| ahead(n, -0.3))
            .collect();
        if on.is_empty() {
            on = self
                .near(end, ACROSS_M)
                .filter(|n| {
                    let (gap, far) = (self.lanes[*n as usize].ends[0] - end).normalize_and_length();
                    let bent = far < BENT_M && ahead(n, 0.5);
                    bent || (ahead(n, -0.2) && gap.dot(way) > 0.2)
                })
                .collect();
        }
        if on.is_empty() {
            let back = |n: &u32| *n as usize != k && !ahead(n, 0.5);
            on = self.near(end, BACK_M).filter(back).collect();
        }
        on
    }
}

impl Lanes {
    /// `lanes`, less those that only lead to where nobody can ride on. One that ends more than
    /// `known_m` from `centre` leads on: more lie beyond.
    pub fn joined(lanes: &[Lane], (centre, known_m): (DVec2, f64)) -> Lanes {
        let lanes: Vec<Lane> = lanes
            .iter()
            .filter(|l| l.length_m() > 0.05)
            .copied()
            .collect();
        let starts = Starts::of(&lanes);
        let onward: Vec<Vec<u32>> = (0..lanes.len()).map(|k| starts.after(k)).collect();
        let mut before: Vec<Vec<u32>> = vec![Vec::new(); lanes.len()];
        let mut left: Vec<usize> = onward.iter().map(Vec::len).collect();
        for (k, on) in onward.iter().enumerate() {
            for &next in on {
                before[next as usize].push(k as u32);
            }
        }
        let open = |k: usize| lanes[k].ends[1].distance(centre) > known_m;
        let mut dead = vec![false; lanes.len()];
        let mut lost: Vec<usize> = (0..lanes.len())
            .filter(|&k| left[k] == 0 && !open(k))
            .collect();
        while let Some(k) = lost.pop() {
            dead[k] = true;
            for &b in &before[k] {
                let b = b as usize;
                left[b] -= 1;
                if left[b] == 0 && !open(b) {
                    lost.push(b);
                }
            }
        }
        let mut number = 0;
        let numbers: Vec<u32> = (dead.iter())
            .map(|&dead| {
                number += u32::from(!dead);
                number.wrapping_sub(1)
            })
            .collect();
        let mut out = Lanes::default();
        for (k, on) in onward.iter().enumerate().filter(|(k, _)| !dead[*k]) {
            let on = on.iter().filter(|k| !dead[**k as usize]);
            out.onward.push(on.map(|&k| numbers[k as usize]).collect());
            out.lanes.push(lanes[k]);
        }
        out
    }

    pub fn is_empty(&self) -> bool {
        self.lanes.is_empty()
    }

    /// The lane that runs along `way` at `at`.
    fn under(&self, at: DVec2, way: DVec2) -> Option<u32> {
        const WITHIN_M: f64 = 2.0;
        let off = |lane: &Lane| {
            let along = (at - lane.ends[0]).dot(lane.way());
            let inside =
                (-1.0..=lane.length_m() + 1.0).contains(&along) && lane.way().dot(way) > 0.7;
            inside.then(|| lane.way().perp_dot(at - lane.ends[0]).abs())
        };
        let all = self.lanes.iter().enumerate();
        let near = all.filter_map(|(k, lane)| Some((k as u32, off(lane)?)));
        near.filter(|(_, off)| *off < WITHIN_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k)
    }
}

/// Riders come on between these distances (m) of the fly; at first, for so long (s) from when a
/// lane is known, while the streets still come in, they are anywhere nearer.
const COME_M: [f64; 2] = [90.0, 170.0];
const FIRST_S: f64 = 6.0;
/// And past this they are taken away.
const GONE_M: f64 = 200.0;
/// How far (m) from another a rider comes on.
const ROOM_M: f64 = 9.0;
/// How far (m) ahead a rider steers for, standing still, and more for each m/s.
const LOOK_M: f64 = 1.6;
const LOOK_S: f64 = 0.35;
/// The tightest turn (m).
const TURN_M: f64 = 2.2;
/// How hard they speed up and brake (m/s²).
const FASTER: f64 = 0.8;
const SLOWER: f64 = 2.5;
/// How far (m) behind another a rider keeps, middle to middle.
const BEHIND_M: f64 = 2.6;
/// How far (m) of lanes a rider has picked out ahead.
const PICKED_M: f64 = 30.0;
/// The longest step (s) taken at once.
const STEP_S: f64 = 0.05;

/// Someone on a bicycle.
#[derive(Clone, Debug)]
pub struct Rider {
    pub id: u32,
    /// How much people cycle where it came on ([`Lane::busy`]).
    pub busy: u8,
    /// Where the wheels meet the road (m), and the way it goes.
    pub at: DVec3,
    pub ahead: DVec2,
    pub speed: f64,
    /// How far (m) it has gone.
    pub ridden_m: f64,
    /// How far (radians) it leans to its right.
    pub lean: f64,
    /// How steeply (rise over run) it climbs.
    pub climb: f64,
    /// The speed it would go at.
    likes: f64,
    /// The lane it is on and those it takes next.
    route: VecDeque<u32>,
    dice: u64,
}

fn roll(dice: &mut u64) -> f64 {
    *dice = dice.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *dice;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

impl Rider {
    /// Picks lanes until enough lie ahead: mostly the straightest.
    fn pick(&mut self, lanes: &Lanes) {
        let mut ahead: f64 = self
            .route
            .iter()
            .skip(1)
            .map(|&k| lanes.lanes[k as usize].length_m())
            .sum();
        while ahead < PICKED_M {
            let Some(&last) = self.route.back() else {
                return;
            };
            let from = &lanes.lanes[last as usize];
            let on = &lanes.onward[last as usize];
            let weight = |k: u32| {
                let to = &lanes.lanes[k as usize];
                let leaves = to.street && !from.street;
                (1.05 + to.way().dot(from.way())).powi(4) * if leaves { OFF_LANES } else { 1.0 }
            };
            let mut left = roll(&mut self.dice) * on.iter().map(|&k| weight(k)).sum::<f64>();
            let taken = on.iter().copied().find(|&k| {
                left -= weight(k);
                left <= 0.0
            });
            let Some(next) = taken.or(on.last().copied()) else {
                return;
            };
            self.route.push_back(next);
            ahead += lanes.lanes[next as usize].length_m().max(0.1);
        }
    }

    /// Where it steers for: a point on its lanes some way ahead, past the bends of a line that
    /// goes on. `None` once it has come to the end of them.
    fn aim(&mut self, lanes: &Lanes) -> Option<DVec2> {
        let at = self.at_ground();
        let along = |k: u32| {
            let lane = &lanes.lanes[k as usize];
            ((at - lane.ends[0]).dot(lane.way()), lane)
        };
        while let Some(&k) = self.route.front() {
            let (s, lane) = along(k);
            if s < lane.length_m() {
                break;
            }
            self.route.pop_front();
        }
        self.pick(lanes);
        let (s, first) = along(*self.route.front()?);
        let mut reach = s + LOOK_M + LOOK_S * self.speed;
        let mut lane = first;
        for &next in self.route.iter().skip(1) {
            let next = &lanes.lanes[next as usize];
            let over = reach - lane.length_m();
            if over <= 0.0 || next.ends[0].distance(lane.ends[1]) > JOINED_M {
                break;
            }
            (reach, lane) = (over, next);
        }
        Some(lane.ends[0] + lane.way() * reach)
    }

    fn at_ground(&self) -> DVec2 {
        self.at.xz()
    }

    /// Rides on for `dt` seconds, no faster than `most`.
    fn ride(&mut self, dt: f64, lanes: &Lanes, most: f64) -> bool {
        let Some(aim) = self.aim(lanes) else {
            return false;
        };
        let to = (aim - self.at_ground()).normalize_or(self.ahead);
        let off = self.ahead.angle_to(to);
        let wish = (self.likes * (1.0 - 0.6 * (off.abs() / 1.2).min(1.0))).min(most);
        let change = (wish - self.speed).clamp(-SLOWER * dt, FASTER * dt);
        self.speed = (self.speed + change).max(0.0);
        let turn = (off * 4.0).clamp(-self.speed / TURN_M, self.speed / TURN_M);
        self.ahead = DVec2::from_angle(turn * dt).rotate(self.ahead).normalize();
        let lean = (self.speed * turn / 9.81).atan().clamp(-0.45, 0.45);
        self.lean += (lean - self.lean) * (dt * 5.0).min(1.0);
        let step = self.speed * dt;
        self.at += DVec3::new(self.ahead.x, 0.0, self.ahead.y) * step;
        self.ridden_m += step;
        true
    }

    /// Where it is, for the others.
    fn spot(&self, lanes: &Lanes) -> Spot {
        let lane = self.route.front().copied();
        let along = lane.map_or(0.0, |k| {
            let lane = &lanes.lanes[k as usize];
            (self.at_ground() - lane.ends[0]).dot(lane.way())
        });
        Spot {
            id: self.id,
            at: self.at_ground(),
            ahead: self.ahead,
            speed: self.speed,
            lane,
            along,
        }
    }

    /// How far (m) ahead of it `other` is on the way that it takes, if it is there.
    fn gap(&self, own: &Spot, other: &Spot, lanes: &Lanes) -> Option<f64> {
        let mut before = -own.along;
        for (k, pair) in self
            .route
            .iter()
            .zip(self.route.iter().skip(1).map(Some).chain([None]))
        {
            let lane = &lanes.lanes[*k as usize];
            let gap = before + other.along;
            if other.lane == Some(*k) && (gap > 0.0 || (gap == 0.0 && other.id < self.id)) {
                return Some(gap);
            }
            let over = pair.map_or(0.0, |&n| {
                lanes.lanes[n as usize].ends[0].distance(lane.ends[1])
            });
            before += lane.length_m() + over;
        }
        None
    }

    /// How far (m) straight ahead of it `other` is, going much the same way.
    fn close(&self, other: &Spot) -> Option<f64> {
        let off = other.at - self.at_ground();
        let (on, aside) = (off.dot(self.ahead), off.perp_dot(self.ahead).abs());
        // Of two side by side, one goes first.
        let first = on > 0.5 || (on > -0.5 && other.id < self.id);
        (first && aside < 1.0 && other.ahead.dot(self.ahead) > 0.0).then_some(on)
    }

    /// The most speed that keeps it behind `others` ahead of it.
    fn behind(&self, others: &[Spot], lanes: &Lanes) -> f64 {
        const SEEN_M: f64 = 12.0;
        let Some(own) = others.iter().find(|o| o.id == self.id) else {
            return f64::INFINITY;
        };
        (others.iter())
            .filter(|o| o.id != self.id && o.at.distance(own.at) < SEEN_M)
            .filter_map(|o| {
                let gaps = [self.gap(own, o, lanes), self.close(o)];
                let gap = gaps.into_iter().flatten().reduce(f64::min)?;
                Some((o.speed + (gap - BEHIND_M) * 0.8).max(0.0))
            })
            .fold(f64::INFINITY, f64::min)
    }
}

/// What else drives in the street: a bus, a cart or a car.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Vehicle {
    /// The ground under its middle (m), the way it faces, and half its length and width (m).
    pub at: DVec2,
    pub ahead: DVec2,
    pub half: DVec2,
    pub speed: f64,
}

/// How much room (m) a rider wants beside a vehicle.
const BESIDE_M: f64 = 0.4;

impl Vehicle {
    /// Where `p` is from its middle: along it and across (m).
    fn from_middle(&self, p: DVec2) -> DVec2 {
        let off = p - self.at;
        DVec2::new(off.dot(self.ahead), off.perp_dot(self.ahead))
    }

    /// Whether `p` is in it, or within `room` (m) of it.
    pub(super) fn holds(&self, p: DVec2, room: f64) -> bool {
        self.from_middle(p)
            .abs()
            .cmple(self.half + DVec2::splat(room))
            .all()
    }

    /// The most speed for a rider at `at` on their way `ahead` to keep out of it.
    fn lets(&self, at: DVec2, ahead: DVec2) -> f64 {
        // From full speed they need so far to stop.
        const SEEN_M: f64 = 14.0;
        const STEP_M: f64 = 0.5;
        const STOP_M: f64 = 1.2;
        // Beside its front half they ride on: it waits for them.
        if self.at.distance(at) > SEEN_M + self.half.x
            || (self.ahead.dot(ahead) > 0.3
                && self.holds(at, BESIDE_M)
                && self.from_middle(at).x > 0.0)
        {
            return f64::INFINITY;
        }
        let steps = (SEEN_M / STEP_M) as u32;
        let far = (0..=steps)
            .map(|k| f64::from(k) * STEP_M)
            .find(|m| self.holds(at + ahead * *m, BESIDE_M));
        far.map_or(f64::INFINITY, |far| {
            let goes = self.speed * self.ahead.dot(ahead).max(0.0);
            goes + (1.6 * SLOWER * (far - STOP_M).max(0.0)).sqrt()
        })
    }
}

/// Where a rider is, for the others.
struct Spot {
    id: u32,
    at: DVec2,
    ahead: DVec2,
    speed: f64,
    lane: Option<u32>,
    along: f64,
}

/// The people riding about the fly.
#[derive(Clone, Debug)]
pub struct Riders {
    pub riders: Vec<Rider>,
    /// What drives among them.
    pub traffic: Vec<Vehicle>,
    /// The most of them at once.
    most: usize,
    lanes: Lanes,
    next: u32,
    dice: u64,
    /// For how long (s) there have been lanes to ride.
    known_s: f64,
}

/// The height (m) of a lane's surface at a place along a way, near a height if one is given.
pub trait Heights {
    fn height_m(&self, at: DVec2, way: DVec2, over: Over, from: Option<f64>) -> Option<f64>;
}

impl Rider {
    /// It and how fast it goes, for what else drives.
    pub fn vehicle(&self) -> Vehicle {
        Vehicle {
            at: self.at_ground(),
            ahead: self.ahead,
            half: DVec2::new(0.9, 0.3),
            speed: self.speed,
        }
    }
}

impl Riders {
    pub fn new(seed: u64, most: usize) -> Riders {
        Riders {
            riders: Vec::new(),
            traffic: Vec::new(),
            most,
            lanes: Lanes::default(),
            next: 0,
            dice: seed,
            known_s: 0.0,
        }
    }

    /// Has them ride on by `lanes` from where they are: more or others are known now.
    pub fn follow(&mut self, lanes: Lanes) {
        self.riders.retain_mut(|r| {
            let on = lanes.under(r.at_ground(), r.ahead);
            r.route = on.into_iter().collect();
            on.is_some()
        });
        self.lanes = lanes;
    }

    /// Moves them for `dt` seconds with the fly over `eye`, lets those go it has left behind and
    /// has others come on.
    pub fn step(&mut self, dt: f64, eye: DVec2, heights: &impl Heights) {
        let steps = (dt / STEP_S).ceil().clamp(1.0, 8.0);
        let dt = dt.min(steps * STEP_S) / steps;
        for _ in 0..steps as usize {
            let lanes = &self.lanes;
            let all: Vec<Spot> = self.riders.iter().map(|r| r.spot(lanes)).collect();
            let traffic = &self.traffic;
            self.riders.retain_mut(|r| {
                let (at, ahead) = (r.at_ground(), r.ahead);
                let most = (traffic.iter().map(|v| v.lets(at, ahead)))
                    .fold(r.behind(&all, lanes), f64::min);
                r.ride(dt, lanes, most) && r.at_ground().distance(eye) < GONE_M
            });
        }
        for r in &mut self.riders {
            let over = (r.route.front()).map(|&k| self.lanes.lanes[k as usize].over);
            let Some(over) = over else { continue };
            r.settle(steps * dt, over, heights);
        }
        if !self.lanes.is_empty() {
            self.come_on(eye, heights);
            self.known_s += steps * dt;
        }
    }

    fn come_on(&mut self, eye: DVec2, heights: &impl Heights) {
        let near = |lane: &Lane| {
            let middle = lane.ends[0].midpoint(lane.ends[1]);
            middle.distance(eye) < COME_M[1]
        };
        let holds = |street: bool| -> f64 {
            let all = self.lanes.lanes.iter();
            all.filter(|l| l.street == street && near(l))
                .map(Lane::holds)
                .sum()
        };
        // Those on lanes and paths come first, and the streets have the rest.
        let most = self.most as f64;
        let (own, streets) = (holds(false).min(most), holds(true));
        let thinned = ((most - own) / streets.max(1e-9)).min(1.0);
        let close: Vec<(u32, f64)> = (self.lanes.lanes.iter().enumerate())
            .filter(|(_, lane)| near(lane))
            .map(|(k, lane)| {
                let share = if lane.street { thinned } else { 1.0 };
                (k as u32, share * lane.holds())
            })
            .collect();
        let share: f64 = close.iter().map(|(_, share)| share).sum();
        let want = (share.round() as usize).min(self.most);
        // At first all at once, later one a step.
        let tries = if self.known_s < FIRST_S { 4 * want } else { 1 };
        for _ in 0..tries {
            if self.riders.len() >= want {
                break;
            }
            let mut left = roll(&mut self.dice) * share;
            let pick = close.iter().find(|(_, share)| {
                left -= share;
                left <= 0.0
            });
            let Some(&(k, _)) = pick.or(close.last()) else {
                break;
            };
            self.start(k, eye, heights);
        }
    }

    /// Puts someone on the lane `k` if nobody is near there.
    fn start(&mut self, k: u32, eye: DVec2, heights: &impl Heights) {
        let lane = self.lanes.lanes[k as usize];
        let at = lane.ends[0].lerp(lane.ends[1], roll(&mut self.dice));
        let least = if self.known_s < FIRST_S {
            0.0
        } else {
            COME_M[0]
        };
        let free = |r: &Rider| r.at_ground().distance(at) > ROOM_M;
        let clear = |v: &Vehicle| !v.holds(at, ROOM_M / 2.0);
        if at.distance(eye) < least
            || !self.riders.iter().all(free)
            || !self.traffic.iter().all(clear)
        {
            return;
        }
        let Some(y) = heights.height_m(at, lane.way(), lane.over, None) else {
            return;
        };
        let likes = 3.8 + 2.4 * roll(&mut self.dice);
        self.riders.push(Rider {
            id: self.next,
            busy: lane.busy,
            at: DVec3::new(at.x, y, at.y),
            ahead: lane.way(),
            speed: likes,
            ridden_m: 10.0 * roll(&mut self.dice),
            lean: 0.0,
            climb: 0.0,
            likes,
            route: VecDeque::from([k]),
            dice: self.dice ^ u64::from(self.next).wrapping_mul(0xD6E8_FEB8_6659_FD93),
        });
        self.next = self.next.wrapping_add(1);
    }
}

impl Rider {
    /// Brings its height to its lane's, over a kerb without a jump.
    fn settle(&mut self, dt: f64, over: Over, heights: &impl Heights) {
        let (at, y) = (self.at_ground(), self.at.y);
        let on = |p: DVec2| heights.height_m(p, self.ahead, over, Some(y));
        let Some(to) = on(at) else { return };
        let climb = on(at + self.ahead * 0.55)
            .zip(on(at - self.ahead * 0.55))
            .map_or(0.0, |(a, b)| ((a - b) / 1.1).clamp(-0.3, 0.3));
        let near = (dt * 8.0).min(1.0);
        self.at.y += if (to - y).abs() > 2.0 {
            to - y
        } else {
            (to - y) * near
        };
        self.climb += (climb - self.climb) * near;
    }
}

#[cfg(test)]
mod tests;
