//! All the buses about the eye: enough of them for the streets there, each minding the others.
use bevy_math::DVec2;

use super::{Bus, DECIDE_M, Dice, Halt, ONE_PLACE_M, OnGround, Pose, Roads, Traffic, World, meet};
use crate::geo::{geo_to_latlon, render_to_geo};
use crate::region::frame::FrameBasis;
use crate::transport::bikes::Vehicle;
use crate::transport::buses::Network;
use crate::transport::buses::kinds::Mix;
use crate::transport::buses::lights::Lights;

/// Buses drive within this distance (m) of the eye, and are taken off a little beyond.
pub const REACH_M: f64 = 900.0;
const OFF_M: f64 = REACH_M * 1.1;
/// New ones come on beyond this distance (m) once there are some.
const COME_ON_M: f64 = REACH_M * 0.75;
/// Metres of street to a bus.
const STREET_M: f64 = 1_300.0;
/// How far apart (m) two buses are when one comes on.
const APART_M: f64 = 70.0;
/// How often (s) one may come on, and the places tried for it each time.
const EVERY_S: f64 = 0.5;
const TRIES: usize = 6;
/// When the eye has just come they come on all about it, this often (s) and for this long (s)
/// from the first: the roads are drawn little by little.
const FILL_EVERY_S: f64 = 0.05;
const FILL_S: f64 = 5.0;
/// The longest step (s) worked out at once, and the longest taken in a frame.
const STEP_S: f64 = 0.1;
const FRAME_S: f64 = 1.0;

/// The buses, and the lights that change for them.
#[derive(Clone, Debug)]
pub struct Fleet {
    pub buses: Vec<Bus>,
    pub lights: Lights,
    /// The people on bicycles among them.
    pub riders: Vec<Vehicle>,
    /// The kinds of bus that come on.
    mix: Mix,
    /// The most of them at once.
    most: usize,
    dice: Dice,
    next_id: u32,
    tickets: u64,
    wait: f64,
    /// How much longer (s) buses come on near the eye.
    filling: f64,
}

impl Fleet {
    /// No buses yet: those that come on are of the kinds in `mix`, `most` at once.
    pub fn new(seed: u64, mix: Mix, most: usize) -> Fleet {
        Fleet {
            mix,
            most,
            buses: Vec::new(),
            lights: Lights::default(),
            riders: Vec::new(),
            dice: Dice(seed),
            next_id: 0,
            tickets: 0,
            wait: 0.0,
            filling: FILL_S,
        }
    }

    /// Has them all go on along the streets of `net`, once those known have changed. Any with no
    /// street there are taken off.
    pub fn follow(&mut self, net: &Network, basis: &FrameBasis) {
        self.buses.retain_mut(|b| b.track.follow(net, basis));
    }

    /// Lets `dt` seconds pass, with the eye over `eye`.
    pub fn step<R: Roads>(&mut self, dt: f64, eye: DVec2, world: &World<R>) {
        self.buses
            .retain(|b| !b.stranded() && b.pose().at.truncate_height().distance(eye) < OFF_M);
        self.wait -= dt;
        if self.buses.is_empty() {
            self.filling = FILL_S;
        } else {
            self.filling -= dt;
        }
        if self.wait <= 0.0 {
            let full = self.come_on(eye, world);
            if full {
                self.filling = 0.0;
            }
            let filling = self.filling > 0.0;
            self.wait = if filling { FILL_EVERY_S } else { EVERY_S };
        }
        let mut left = dt.min(FRAME_S);
        while left > 0.0 {
            let now = left.min(STEP_S);
            left -= now;
            self.drive(now, world);
            self.lights.step(now, eye, OFF_M + DECIDE_M);
        }
    }

    fn drive<R: Roads>(&mut self, dt: f64, world: &World<R>) {
        for k in 0..self.buses.len() {
            let (before, rest) = self.buses.split_at_mut(k);
            let Some((bus, after)) = rest.split_first_mut() else {
                continue;
            };
            let others = || before.iter().chain(after.iter());
            let mine: Vec<DVec2> = places(bus).collect();
            let mut traffic = Traffic {
                lights: &mut self.lights,
                taken: others().filter(|b| !stands(b)).flat_map(places).collect(),
                stood_in: others()
                    .filter(|b| stands(b) && !queues_behind(b, bus))
                    .flat_map(places)
                    .collect(),
                // A bus that waits for this one to clear its junction gives way to it.
                in_hand: others()
                    .filter_map(at_lights)
                    .filter(|(held, _)| !meet(held, &mine, ONE_PLACE_M))
                    .flat_map(|(held, ticket)| held.iter().map(move |&at| (at, ticket)))
                    .collect(),
                tickets: &mut self.tickets,
                others: others().map(Bus::pose).collect(),
                riders: &self.riders,
                standing: others().filter(|b| stands(b)).map(Bus::pose).collect(),
            };
            bus.step(dt, world, &mut traffic);
        }
    }

    /// Brings on buses where there is room for them. Gives whether there are enough.
    fn come_on<R: Roads>(&mut self, eye: DVec2, world: &World<R>) -> bool {
        let (lat, lon) = geo_to_latlon(render_to_geo(world.basis.local_to_dir(eye.x, eye.y)));
        let near = world.net.near(lat, lon, REACH_M);
        let lengths = near.iter().map(|&r| world.net.length_m(r));
        let wanted = ((lengths.clone().sum::<f64>() / STREET_M) as usize).min(self.most);
        let from = if self.filling > 0.0 { 0.0 } else { COME_ON_M };
        for _ in 0..TRIES {
            if self.buses.len() >= wanted {
                break;
            }
            let Some(k) = self.dice.pick(lengths.clone()) else {
                break;
            };
            let Some(kind) = self.dice.pick(self.mix.iter().map(|m| m.1)) else {
                break;
            };
            let kind = self.mix[kind].0;
            let turned = world.net.turned(near[k]).filter(|_| self.dice.roll() < 0.5);
            let run = turned.unwrap_or(near[k]);
            let room = kind.build().length_m + 8.0;
            let length = world.net.length_m(run);
            if length < 2.0 * room + 10.0 {
                continue;
            }
            let at = self.dice.between([room, length - room]);
            let dice = Dice(self.dice.0 ^ (u64::from(self.next_id) << 32));
            let Some(bus) = Bus::new((self.next_id, kind), (run, at), world, dice) else {
                continue;
            };
            let Pose { at, .. } = bus.pose();
            let far = at.truncate_height().distance(eye);
            let clear = |b: &Bus| b.pose().at.distance(at) > APART_M;
            if (from..REACH_M).contains(&far) && self.buses.iter().all(clear) {
                self.next_id += 1;
                self.buses.push(bus);
            }
        }
        self.buses.len() >= wanted
    }
}

fn stands(bus: &Bus) -> bool {
    bus.idle > 1.0
}

/// Whether `other` stands waiting for a bus ahead of it, behind this one: it won't get out of a
/// junction until this one goes.
fn queues_behind(other: &Bus, bus: &Bus) -> bool {
    let Pose { at, ahead, .. } = bus.pose();
    other.held_up > 0.0 && (other.pose().at - at).dot(ahead) < 0.0
}

/// The places a bus is in the middle of.
fn places(bus: &Bus) -> impl Iterator<Item = DVec2> {
    bus.inside.iter().flat_map(|g| g.places.iter().copied())
}

/// The places whose lights a bus has in hand: it has made up its mind about them. With
/// its ticket.
fn at_lights(bus: &Bus) -> Option<(&[DVec2], u64)> {
    match bus.halts.front()? {
        Halt::Gate(gate) => gate.mind.map(|m| (&gate.places[..], m.ticket)),
        Halt::Stop { .. } => None,
    }
}
