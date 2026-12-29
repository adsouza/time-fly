//! All the trucks about the eye: enough of them for the highways there, each minding the others.
use bevy_math::{DVec2, DVec3};

use super::{Seen, Truck, Vehicle, World};
use crate::transport::buses::drive::Dice;
use crate::transport::buses::kinds::Kind;
use crate::transport::trucks::highways::{Network, Run};

/// Trucks are drawn within this distance (m) of the eye. They come on a little beyond it, and
/// are taken off beyond that.
pub const REACH_M: f64 = 2_500.0;
const COME_ON_M: f64 = REACH_M + 200.0;
const OFF_M: f64 = REACH_M + 300.0;
/// A road that ends this far (m) from the eye leads out of sight, and one that ends nearer does
/// while the roads farther out aren't drawn yet.
const AWAY_M: f64 = 4_500.0;
const AWAY_AT_FIRST_M: f64 = 3_500.0;
/// When the eye has moved this far (m), the roads that lead out of sight are looked up again.
const MOVED_M: f64 = 150.0;
/// Metres of one direction of highway to a truck. A slip road counts for less of it.
const ROAD_M: f64 = 420.0;
const RAMP_SHARE: f64 = 0.15;
/// How far apart (m) two trucks are when one comes on.
const APART_M: f64 = 75.0;
/// How often a truck comes on in the slow lane.
const SLOW_LANE: f64 = 0.7;
/// Metres of one direction of highway to a car, how far apart (m) from the others one comes on,
/// and how often in the slow lane.
const CAR_ROAD_M: f64 = 700.0;
const CAR_APART_M: f64 = 45.0;
const CAR_SLOW_LANE: f64 = 0.35;
/// How often (s) trucks may come on, how many then, and the places tried for each.
const EVERY_S: f64 = 0.2;
const AT_ONCE: usize = 2;
const TRIES: usize = 12;
/// When the eye has just come they come on all about it, until no new road has been drawn for
/// this long (s).
const FILL_S: f64 = 6.0;
/// An eye that is this far (m) from where it just was has just come.
const JUMPED_M: f64 = 1_500.0;
/// The longest step (s) worked out at once, and the longest taken in a frame.
const STEP_S: f64 = 0.1;
const FRAME_S: f64 = 1.0;

/// A piece of a run near the eye: from and to how far along it (m).
type Piece = (Run, [f64; 2]);

/// What the roads look like from where the eye is.
#[derive(Clone, Debug, Default)]
struct Outlook {
    eye: DVec3,
    /// How far (m) from the eye a road leads out of sight.
    away: f64,
    /// Whether each run leads out of sight.
    good: Vec<bool>,
    /// The pieces of those runs trucks come on to, each with its share of them.
    pieces: Vec<(Piece, f64)>,
    /// How much road (m) that is.
    road_m: f64,
}

impl Outlook {
    fn new(net: &Network, eye: DVec3, away: f64) -> Outlook {
        let good = leading_away(net, eye, away);
        let mut pieces = Vec::new();
        let close = |r: &Run| good[*r] && net.apart_m(*r, eye) < COME_ON_M;
        for run in net.runs().filter(close) {
            let share = if net.is_ramp(run) { RAMP_SHARE } else { 1.0 };
            for piece in near(net, run, eye) {
                pieces.push(((run, piece), share * (piece[1] - piece[0])));
            }
        }
        Outlook {
            eye,
            away,
            road_m: pieces.iter().map(|p| p.1).sum(),
            good,
            pieces,
        }
    }
}

/// Which runs lead to a road's end that is out of sight, or to another run that does.
fn leading_away(net: &Network, eye: DVec3, away: f64) -> Vec<bool> {
    let ground = |p: DVec3| DVec2::new(p.x, p.z);
    let mut good = vec![false; net.size()];
    let mut found = Vec::new();
    for run in net.runs() {
        if ground(net.end(run)).distance(ground(eye)) > away {
            good[run] = true;
            found.push(run);
        }
    }
    while let Some(run) = found.pop() {
        for &before in net.feeders(run) {
            if !good[before] {
                good[before] = true;
                found.push(before);
            }
        }
    }
    good
}

/// The pieces of `run` near enough to `eye` for trucks to come on.
fn near(net: &Network, run: Run, eye: DVec3) -> Vec<[f64; 2]> {
    let mut found: Vec<[f64; 2]> = Vec::new();
    let mut m = 0.0;
    let mut last: Option<DVec3> = None;
    for point in net.points(run) {
        let Some(from) = last.replace(point.at) else {
            continue;
        };
        let start = m;
        m += from.distance(point.at);
        if ((from + point.at) / 2.0).distance(eye) > COME_ON_M {
            continue;
        }
        match found.last_mut() {
            Some(piece) if piece[1] == start => piece[1] = m,
            _ => found.push([start, m]),
        }
    }
    found
}

/// The point `m` metres along `run`, and the way it runs there.
fn spot(net: &Network, run: Run, m: f64) -> Option<(DVec3, DVec3)> {
    let mut before = 0.0;
    let mut last: Option<DVec3> = None;
    for point in net.points(run) {
        if let Some(from) = last.replace(point.at) {
            let length = from.distance(point.at);
            if before + length >= m {
                let at = from.lerp(point.at, (m - before) / length.max(1e-9));
                return Some((at, (point.at - from).normalize_or_zero()));
            }
            before += length;
        }
    }
    None
}

/// The trucks.
#[derive(Clone, Debug)]
pub struct Fleet {
    pub trucks: Vec<Truck>,
    /// Where the eye was.
    eye: Option<DVec3>,
    outlook: Option<Outlook>,
    dice: Dice,
    next_id: u32,
    wait: f64,
    /// How much longer (s) trucks come on near the eye.
    filling: f64,
}

impl Fleet {
    pub fn new(seed: u64) -> Fleet {
        Fleet {
            trucks: Vec::new(),
            eye: None,
            outlook: None,
            dice: Dice(seed),
            next_id: 0,
            wait: 0.0,
            filling: 0.0,
        }
    }

    /// The trucks, or the cars among them.
    pub fn of(&self, cars: bool) -> impl Iterator<Item = &Truck> + Clone {
        self.trucks
            .iter()
            .filter(move |t| t.vehicle.is_car() == cars)
    }

    /// What comes on next.
    fn vehicle(&mut self, world: &World, cars: bool) -> Option<Vehicle> {
        if !cars {
            return Some(Vehicle::Truck(world.manners.tractor));
        }
        let k = self.dice.pick(world.cars.iter().map(|m| m.1))?;
        match world.cars[k].0 {
            Kind::Car(car) => Some(Vehicle::Car(car)),
            _ => None,
        }
    }

    /// Has the roads looked up again: the network is a new one.
    pub fn roads_changed(&mut self) {
        self.outlook = None;
        if self.filling > 0.0 {
            self.filling = FILL_S;
        }
    }

    /// Lets `dt` seconds pass, with the eye at `eye`.
    pub fn step(&mut self, dt: f64, eye: DVec3, world: &World) {
        if self
            .eye
            .replace(eye)
            .is_none_or(|e| e.distance(eye) > JUMPED_M)
        {
            self.filling = FILL_S;
        }
        let away = if self.filling > 0.0 {
            AWAY_AT_FIRST_M
        } else {
            AWAY_M
        };
        let outlook = self
            .outlook
            .take()
            .filter(|o| o.away == away && o.eye.distance(eye) < MOVED_M)
            .unwrap_or_else(|| Outlook::new(world.net, eye, away));
        self.trucks.retain(|t| {
            let at = t.rig().trailer.at;
            at.distance(eye) < OFF_M && !(t.stranded() && !(world.seen)(at))
        });
        if !outlook.pieces.is_empty() {
            self.filling -= dt;
        }
        self.wait -= dt;
        if self.wait <= 0.0 {
            self.wait = EVERY_S;
            self.come_on(eye, world, &outlook, false);
            if !world.cars.is_empty() {
                self.come_on(eye, world, &outlook, true);
            }
        }
        let mut left = dt.min(FRAME_S);
        while left > 0.0 {
            let now = left.min(STEP_S);
            left -= now;
            let seen: Vec<Seen> = self.trucks.iter().map(Truck::seen).collect();
            for truck in &mut self.trucks {
                truck.step(now, world, &outlook.good, &seen);
            }
        }
        self.outlook = Some(outlook);
    }

    /// Brings on trucks, or `cars`, where there is room for them and nobody sees them come.
    fn come_on(&mut self, eye: DVec3, world: &World, outlook: &Outlook, cars: bool) {
        let (road_m, most, apart_m, slow_lane) = if cars {
            (CAR_ROAD_M, world.most_cars, CAR_APART_M, CAR_SLOW_LANE)
        } else {
            (ROAD_M, world.most, APART_M, SLOW_LANE)
        };
        let wanted = ((outlook.road_m / road_m) as usize).min(most);
        let mut count = self.of(cars).count();
        let filling = self.filling > 0.0;
        let at_once = if filling { 4 * AT_ONCE } else { AT_ONCE };
        for _ in 0..at_once * TRIES {
            if count >= wanted {
                break;
            }
            let Some(k) = self.dice.pick(outlook.pieces.iter().map(|p| p.1)) else {
                break;
            };
            let (run, piece) = outlook.pieces[k].0;
            let m = self.dice.between(piece);
            let Some((at, way)) = spot(world.net, run, m) else {
                continue;
            };
            let coming = at.distance(eye) > REACH_M && way.dot(eye - at) > 0.0;
            if !filling && !coming && (world.seen)(at) {
                continue;
            }
            let close = |t: &Truck| t.rig().trailer.at.distance(at) < apart_m;
            if self.trucks.iter().any(close) {
                continue;
            }
            let lane = u8::from(self.dice.roll() > slow_lane);
            let Some(vehicle) = self.vehicle(world, cars) else {
                break;
            };
            let dice = Dice(self.dice.0 ^ (u64::from(self.next_id) << 32));
            let place = (run, m, lane);
            let what = (self.next_id, vehicle);
            if let Some(truck) = Truck::new(what, place, world, &outlook.good, dice) {
                self.next_id += 1;
                count += 1;
                self.trucks.push(truck);
            }
        }
    }
}
