//! Small craft of boating places, harbour ferries and the American rivers' steamboats, modelled
//! whole instead of from a [`super::kits`] kit: their hulls
//! ([`Lines`]), the people who row them ([`Rower`]) and the parts a boat of one is drawn with
//! ([`Craft`]). Local `+x` is ahead, `+y` up from the waterline, `+z` to starboard.
//!
//! Each craft paints its parts by their vertices, so that it is one mesh to a [`Finish`]. A rower
//! stands ([`RowerAt`]), and leans forward from the feet with each stroke, or sits facing astern and
//! sculls ([`Sculler`]); an oar turns in its crutch so that its loom stays in the rower's hands,
//! whose arms bend at the elbow to keep hold of it ([`Arm`]).

use bevy::prelude::*;
use timefly_core::maritime::Hull;
use timefly_geom::people::Head;
use timefly_geom::people::figure::{BONES, Bone, Elbow};
use timefly_geom::{Builder, taper};

use super::KitHeights;
use super::below::painted;
use super::company::Company;
use super::crew::{Dress, Hand, Part, Post};
use super::steamboat::{self, Wheel};
use super::{
    double_ender, ferry, gondola, houseboat, passenger, rowboat, townboat, trajinera, vaporetto,
};

/// How a part takes the light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    /// Lacquer, varnish and glass.
    Gloss,
    /// Cloth, skin and bare wood.
    Matte,
    Metal,
    /// White paint and canvas, which stay light in the shade.
    White,
    /// The Staten Island Ferry's paints, and the second the red of a circus tent, which keep their
    /// colour in the shade.
    Orange,
    Maroon,
    /// Cream paint, a ferry house's or a boat's.
    Cream,
}

impl Finish {
    pub const ALL: [Finish; 7] = [
        Finish::Gloss,
        Finish::Matte,
        Finish::Metal,
        Finish::White,
        Finish::Orange,
        Finish::Maroon,
        Finish::Cream,
    ];

    /// How light its face turned from the sun stays (sRGB).
    pub fn shade(self) -> [f32; 3] {
        match self {
            Finish::Gloss => [0.05; 3],
            Finish::Matte => [0.16; 3],
            Finish::Metal => [0.3; 3],
            Finish::White => [0.93; 3],
            Finish::Orange => [0.9, 0.45, 0.1],
            Finish::Maroon => [0.44, 0.14, 0.15],
            Finish::Cream => [0.84, 0.79, 0.67],
        }
    }
}

/// A craft's parts.
pub struct Craft {
    pub body: Vec<(Finish, Mesh)>,
    /// What lies under the water, for a nymph.
    pub below: Mesh,
    pub crew: Vec<Limb>,
    /// Those it carries.
    pub company: Company,
    pub heights: KitHeights,
    /// The mouths of its funnels.
    pub exhaust: Vec<Vec3>,
    /// Its paddle wheels, where they turn in sight.
    pub wheels: Option<Wheel>,
}

/// The craft of `type_id` with this hull; `None` for a type drawn another way.
pub fn craft(type_id: &str, hull: &Hull) -> Option<Craft> {
    gondola::craft(type_id, hull)
        .or_else(|| vaporetto::craft(type_id, hull))
        .or_else(|| rowboat::craft(type_id, hull))
        .or_else(|| townboat::craft(type_id, hull))
        .or_else(|| trajinera::craft(type_id, hull))
        .or_else(|| houseboat::craft(type_id, hull))
        .or_else(|| ferry::craft(type_id, hull))
        .or_else(|| double_ender::craft(type_id, hull))
        .or_else(|| passenger::craft(type_id, hull))
        .or_else(|| steamboat::craft(type_id, hull))
}

/// Whether [`craft`] has a model for `type_id`.
pub fn is_craft(type_id: &str) -> bool {
    gondola::look(type_id).is_some()
        || rowboat::look(type_id).is_some()
        || townboat::kind(type_id).is_some()
        || trajinera::kind(type_id).is_some()
        || houseboat::kind(type_id).is_some()
        || is_motor(type_id)
}

/// Whether an engine drives a craft of `type_id`.
pub fn is_motor(type_id: &str) -> bool {
    vaporetto::look(type_id).is_some()
        || ferry::look(type_id).is_some()
        || townboat::kind(type_id).is_some_and(townboat::Kind::is_motor)
        || houseboat::kind(type_id) == Some(houseboat::Kind::Houseboat)
        || double_ender::is_double_ended(type_id)
        || passenger::look(type_id).is_some()
        || steamboat::is_steamboat(type_id)
}

/// A craft's parts by their finish, while it is put together.
#[derive(Default)]
pub struct Yard {
    pub gloss: Layers,
    pub matte: Layers,
    pub metal: Layers,
    pub company: Company,
}

impl Yard {
    /// The craft of these parts on a hull of `lines`, painted `bottom` under the water.
    pub fn launch(
        self,
        lines: &Lines,
        bottom: [u8; 3],
        heights: KitHeights,
        crew: Vec<Limb>,
    ) -> Craft {
        let mut below = Builder::default();
        lines.skin(&mut below);
        let body = [
            (Finish::Gloss, self.gloss.mesh()),
            (Finish::Matte, self.matte.mesh()),
            (Finish::Metal, self.metal.mesh()),
        ];
        Craft {
            body: body
                .into_iter()
                .filter_map(|(f, m)| Some((f, m?)))
                .collect(),
            below: painted(&below, |_| linear(bottom)),
            crew,
            company: self.company,
            heights,
            exhaust: Vec::new(),
            wheels: None,
        }
    }
}

/// Coloured parts of one finish.
#[derive(Default)]
pub struct Layers(Vec<(Builder, [u8; 3])>);

impl Layers {
    /// The parts of this colour so far, to add to.
    pub fn of(&mut self, colour: [u8; 3]) -> &mut Builder {
        let k = self.0.iter().position(|(_, c)| *c == colour);
        let k = k.unwrap_or_else(|| {
            self.0.push((Builder::default(), colour));
            self.0.len() - 1
        });
        &mut self.0[k].0
    }

    /// The parts of this colour, taken out for another finish.
    pub fn split_off(&mut self, colour: [u8; 3]) -> Layers {
        let (of, others) = self.0.drain(..).partition(|(_, c)| *c == colour);
        self.0 = others;
        Layers(of)
    }

    /// Adds `other`'s parts, each point where `f` puts it.
    pub fn place(&mut self, other: &Layers, f: impl Fn(Vec3) -> Vec3 + Copy) {
        for (b, colour) in &other.0 {
            self.of(*colour).append_with(b, f);
        }
    }

    /// All of them as one mesh, painted by its vertices.
    pub fn mesh(&self) -> Option<Mesh> {
        self.0
            .iter()
            .filter(|(b, _)| !b.is_empty())
            .map(|(b, colour)| painted(b, |_| linear(*colour)))
            .reduce(|mut all, part| {
                all.merge(&part).expect("the parts share their attributes");
                all
            })
    }
}

/// An sRGB colour in linear light.
pub fn linear([r, g, b]: [u8; 3]) -> Vec3 {
    Color::srgb_u8(r, g, b).to_linear().to_vec3()
}

/// The lines of an open flat-bottomed hull, by its station: −1 at the stern, 1 at the bow.
#[derive(Clone, Copy, Debug)]
pub struct Lines {
    pub half_length_m: f32,
    pub half_beam_m: f32,
    pub draft_m: f32,
    /// The sheer's height amidships.
    pub side_m: f32,
    /// How much higher the sheer is at the stern and at the bow, and how late it rises.
    pub rise_m: [f32; 2],
    pub rise_power: f32,
    /// How far up the bottom curves at the stern and at the bow.
    pub rocker_m: [f32; 2],
    /// How full the ends are: the power of the station that the beam falls off with.
    pub fullness: f32,
    /// The bottom's width as a share of the sheer's.
    pub floor: f32,
    /// How far to port the middle of the hull bows out of the line between its ends.
    pub lopsided_m: f32,
    /// How wide the stern and the bow end, as shares of the beam; 0 where they come to a point.
    pub square: [f32; 2],
}

/// How high (m) over the waterline an open boat's floor lies: the water's surface is drawn right
/// through the hull, and would stand in a lower one.
pub const FLOOR_M: f32 = 0.1;

/// Stations along a hull.
const STATIONS: usize = 24;

/// The station `s` of the way from station `from` to station `to`. They come closer together
/// toward the ends, where a full hull's sides turn in. What lies along the whole hull in
/// [`STATIONS`] steps has its corners where the skin has its own, so neither pokes through the
/// other.
fn station(from: f32, to: f32, s: f32) -> f32 {
    let (a, b) = (from.asin(), to.asin());
    (a + (b - a) * s).sin()
}

impl Lines {
    pub fn x(&self, u: f32) -> f32 {
        u * self.half_length_m
    }

    pub fn sheer_m(&self, u: f32) -> f32 {
        let rise = self.rise_m[usize::from(u > 0.0)];
        self.side_m + rise * u.abs().powf(self.rise_power)
    }

    pub fn bottom_m(&self, u: f32) -> f32 {
        -self.draft_m + self.rocker_m[usize::from(u > 0.0)] * u.abs().powi(3)
    }

    /// Half the width at the sheer.
    pub fn half_m(&self, u: f32) -> f32 {
        let least = (self.square[usize::from(u > 0.0)] * self.half_beam_m).max(0.035);
        least + (self.half_beam_m - least) * (1.0 - u.abs().powf(self.fullness)).max(0.0)
    }

    pub fn middle_m(&self, u: f32) -> f32 {
        -self.lopsided_m * (1.0 - u * u)
    }

    /// The point `side` (−1 port to 1 starboard) across station `u`, `up` of the way from the
    /// bottom to the sheer, `inset` metres inside the skin.
    pub fn at(&self, u: f32, side: f32, up: f32, inset: f32) -> Vec3 {
        let half = self.half_m(u) * (self.floor + (1.0 - self.floor) * up.sqrt());
        let y = self.bottom_m(u) + (self.sheer_m(u) - self.bottom_m(u)) * up;
        let half = (half - inset).max(0.01);
        Vec3::new(self.x(u), y, self.middle_m(u) + side * half)
    }

    /// The skin: both sides and the bottom.
    pub fn skin(&self, b: &mut Builder) {
        let u = |s: f32| station(-1.0, 1.0, s);
        b.sheet(3, STATIONS, |s, t| self.at(u(s), 1.0, 1.0 - t, 0.0));
        b.sheet(3, STATIONS, |s, t| self.at(u(s), -1.0, t, 0.0));
        b.sheet(1, STATIONS, |s, t| self.at(u(s), 1.0 - 2.0 * t, 0.0, 0.0));
        for (end, square) in [-1.0, 1.0].into_iter().zip(self.square) {
            if square > 0.0 {
                b.sheet(3, 1, |s, t| {
                    self.at(end, end * (1.0 - 2.0 * s), 1.0 - t, 0.0)
                });
            }
        }
    }

    /// A band along the whole hull, a second skin over the first, between two shares of the way up.
    pub fn band(&self, b: &mut Builder, [low, high]: [f32; 2], proud_m: f32) {
        for side in [1.0f32, -1.0] {
            b.sheet(1, STATIONS, |s, t| {
                let u = side * station(-1.0, 1.0, s);
                let top = self.at(u, side, high, -proud_m);
                top.lerp(self.at(u, side, low, -proud_m), t)
            });
        }
    }

    /// A deck between stations `from` and `to`, `crown` higher along its middle.
    pub fn deck(&self, b: &mut Builder, from: f32, to: f32, crown: f32) {
        let rows = if to - from > 1.0 { STATIONS } else { 8 };
        b.sheet(4, rows, |s, t| {
            let side = 2.0 * t - 1.0;
            let p = self.at(station(from, to, s), side, 1.0, 0.0);
            p + Vec3::Y * (crown * (1.0 - side * side) - 0.01)
        });
        // Its bulkhead, down to the floor of the well.
        for end in [from, to] {
            if end.abs() < 0.95 {
                b.sheet(1, 4, |s, t| {
                    let side = 2.0 * s - 1.0;
                    let top = self.at(end, side, 1.0, 0.02);
                    let foot = self.at(end, side, 0.2, 0.03);
                    top.lerp(foot, t) + Vec3::Y * (1.0 - t) * crown * (1.0 - side * side)
                });
            }
        }
    }

    /// The open well between two stations: its floor at [`FLOOR_M`], and the inside of its sides.
    pub fn well(&self, b: &mut Builder, from: f32, to: f32) {
        let u = |s: f32| from + (to - from) * s;
        let floor = |u: f32| {
            let bottom = self.bottom_m(u);
            ((FLOOR_M - bottom) / (self.sheer_m(u) - bottom)).max(0.05)
        };
        b.sheet(1, 10, |s, t| {
            self.at(u(s), 1.0 - 2.0 * t, floor(u(s)), 0.03)
        });
        for side in [-1.0, 1.0] {
            b.sheet(1, 10, |s, t| {
                self.at(u(s), side, 1.0 + (floor(u(s)) - 1.0) * t, 0.03)
            });
        }
    }

    /// A rail along both sheers between two stations.
    pub fn rail(&self, b: &mut Builder, from: f32, to: f32, wide_m: f32, high_m: f32) {
        for side in [-1.0, 1.0] {
            let corner = |s: f32, k: usize| {
                let p = self.at(station(from, to, s), side, 1.0, 0.0);
                let [z, y] = [
                    [-wide_m, -0.01],
                    [-wide_m, high_m],
                    [0.012, high_m],
                    [0.012, -0.02],
                ][k];
                p + Vec3::new(0.0, y, side * z)
            };
            for k in 0..3 {
                b.sheet(1, STATIONS, |s, t| corner(s, k).lerp(corner(s, k + 1), t));
            }
        }
    }
}

/// How high (m) a standing rower's hands are over the deck and how far ahead of the feet, upright,
/// at the start and the end of a stroke: an oar is pushed away.
const HANDS_M: [Vec2; 2] = [Vec2::new(0.22, 1.04), Vec2::new(0.46, 1.07)];
/// How far (m) from the middle of the body toward the oar.
const HANDS_OUT_M: f32 = 0.2;
/// How far (m) either hand is from the middle of the two.
const HAND_APART_M: f32 = 0.07;
/// The lean (radians) at the start and the end of a stroke.
const LEAN: [f32; 2] = [-0.03, 0.34];
/// A stroke's time (s), and the share of it that drives the boat on.
pub const STROKE_S: f32 = 2.6;
const DRIVE: f32 = 0.45;
/// How much of an oar is inboard of its crutch, and outboard (m).
const LOOM_M: f32 = 1.0;
const SHAFT_M: f32 = 2.75;

/// What a [`Limb`] is.
#[derive(Clone)]
pub enum What {
    Oar(Mesh),
    /// A part of someone, who may be any of several people.
    Body(Hand, Part),
}

/// A part of someone aboard, or their oar, and each place it is drawn in.
#[derive(Clone)]
pub struct Limb {
    pub what: What,
    pub motions: Vec<Motion>,
}

impl What {
    /// Its mesh, and the head on it, if it is of the `who`th person who may be aboard.
    pub fn mesh(&self, who: u64) -> (Mesh, Option<Head>) {
        match self {
            What::Oar(mesh) => (mesh.clone(), None),
            What::Body(hand, part) => hand.part(*part, who),
        }
    }
}

/// How a [`Limb`] moves with the stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// The body of someone standing, about the feet.
    Stand(RowerAt),
    /// The oar of one who stands, about its crutch, its blade along `+x`.
    Oar(RowerAt),
    /// The body of someone sculling, about the hips.
    Sit(Sculler),
    /// Their legs, which stay where they are.
    Seat(Sculler),
    /// Half of someone's arm, like [`figure::bone`]'s.
    Arm(Arm),
    /// A sculler's oar on this side, about its pin, its blade along `+x`.
    Scull(Sculler, f32),
    /// The body of someone who pushes the boat along with a pole, about the feet.
    Push(PolerAt),
    /// Their pole, about the hands, its foot along `+x`.
    Pole(PolerAt),
}

impl Motion {
    /// Its pose `t` seconds into the voyage.
    pub fn pose(&self, t: f32) -> Transform {
        match self {
            Motion::Stand(at) => at.body_at(t),
            Motion::Oar(at) => at.oar_at(t),
            Motion::Sit(at) => at.body_at(t),
            Motion::Seat(at) => at.seat(),
            Motion::Arm(arm) => {
                let (at, long) = arm.elbow(t).place(arm.bone);
                Transform::from_isometry(at).with_scale(Vec3::new(long, 1.0, 1.0))
            }
            Motion::Scull(at, side) => at.oar_at(t, *side),
            Motion::Push(at) => at.stance().body_at(t),
            Motion::Pole(at) => at.pole_at(t),
        }
    }
}

/// Someone who works a boat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Crewman {
    Sculler(Sculler),
    Rower(RowerAt),
    Poler(PolerAt),
}

/// Half of the arm that someone has on `side` (1 their right).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arm {
    pub of: Crewman,
    pub side: f32,
    pub bone: Bone,
    /// Where the shoulder is on the body, which depends on who it is.
    pub shoulder: Vec3,
}

impl Arm {
    /// Both halves of both arms, each half's as one limb: they are modelled alike.
    fn all(of: Crewman, hand: Hand) -> [Limb; 2] {
        BONES.map(|bone| Limb {
            what: What::Body(hand, Part::Arm(bone)),
            motions: [-1.0, 1.0]
                .map(|side| {
                    let shoulder = hand.shoulder(0, side);
                    Motion::Arm(Arm {
                        of,
                        side,
                        bone,
                        shoulder,
                    })
                })
                .to_vec(),
        })
    }

    pub fn elbow(&self, t: f32) -> Elbow {
        let side = self.side;
        let (body, hand) = match self.of {
            // They face the other way about.
            Crewman::Sculler(at) => (at.body_at(t), at.hand_at(t, -side)),
            Crewman::Rower(at) => (at.body_at(t), at.hold_at(t, side)),
            Crewman::Poler(at) => (at.stance().body_at(t), at.hold_at(t, side)),
        };
        Elbow::on(body.to_isometry(), self.shoulder, side, hand, 1.0)
    }
}

/// How far through its drive a stroke is at `t` (s): 0 at the catch, 1 at the finish.
fn drive(t: f32) -> f32 {
    let phase = (t / STROKE_S).rem_euclid(1.0);
    let share = if phase < DRIVE {
        phase / DRIVE
    } else {
        (1.0 - phase) / (1.0 - DRIVE)
    };
    0.5 - 0.5 * (std::f32::consts::PI * share).cos()
}

/// How far a sculler's blade is up between two strokes at `t` (s): 0 all through the drive.
fn feather(t: f32) -> f32 {
    let phase = (t / STROKE_S).rem_euclid(1.0);
    let back = ((phase - DRIVE) / (1.0 - DRIVE)).max(0.0);
    (std::f32::consts::PI * back).sin()
}

/// Someone sitting to row with a pair of oars, facing astern.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sculler {
    pub hips: Vec3,
    /// Where the starboard oar turns; the other's is across the boat from it.
    pub pin: Vec3,
    /// The floor that the feet are on.
    pub floor_m: f32,
}

/// How a sculler leans toward the stern at the catch and toward the bow at the finish (radians).
const SWING: [f32; 2] = [0.42, -0.2];
/// How far (m) astern of the hips a sculler's hands are at the catch and the finish, and out from
/// the middle.
const REACH_M: [f32; 2] = [0.66, 0.2];
const APART_M: f32 = 0.13;
/// How long a scull is outboard of its pin and inboard (m), how deep its blade goes, and how high it
/// comes back.
const SCULL_M: [f32; 2] = [1.6, 0.62];
const DIP_M: [f32; 2] = [-0.09, 0.14];

impl Sculler {
    pub fn body_at(&self, t: f32) -> Transform {
        let lean = SWING[0] + (SWING[1] - SWING[0]) * drive(t);
        let seat = self.seat();
        seat.with_rotation(Quat::from_rotation_z(lean) * seat.rotation)
    }

    /// Where the hips are; those of a body that is modelled facing ahead.
    fn seat(&self) -> Transform {
        Transform::from_translation(self.hips)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
    }

    fn pin_on(&self, side: f32) -> Vec3 {
        self.pin * Vec3::new(1.0, 1.0, side)
    }

    /// Where the hand on `side` is at `t`: as high as puts the blade where it should be.
    pub fn hand_at(&self, t: f32, side: f32) -> Vec3 {
        let astern = REACH_M[0] + (REACH_M[1] - REACH_M[0]) * drive(t);
        let pin = self.pin_on(side);
        let level = Vec3::new(self.hips.x - astern, pin.y, side * APART_M);
        let loom = level.distance(pin);
        let blade_m = DIP_M[0] + (DIP_M[1] - DIP_M[0]) * feather(t);
        level + Vec3::Y * ((pin.y - blade_m) * loom / SCULL_M[0])
    }

    pub fn oar_at(&self, t: f32, side: f32) -> Transform {
        let pin = self.pin_on(side);
        let out = (pin - self.hand_at(t, side)).normalize_or(Vec3::Z * side);
        Transform::from_translation(pin).with_rotation(Quat::from_rotation_arc(Vec3::X, out))
    }

    /// The sculler in `dress`, with oars of `wood`.
    pub fn limbs(self, dress: &Dress, wood: [u8; 3]) -> Vec<Limb> {
        let mut oar = Builder::default();
        let [out, inboard] = SCULL_M;
        taper(
            &mut oar,
            Vec3::X * -inboard,
            Vec3::X * (out - 0.5),
            0.02,
            0.024,
        );
        oar.cuboid(
            Vec3::X * (out - 0.25),
            Vec3::new(0.55, 0.13, 0.02),
            Quat::IDENTITY,
        );
        let post = Post::Sitting {
            floor_m: self.floor_m - self.hips.y,
        };
        let hand = Hand::new(*dress, post, self.hips);
        let of = |part, motions| Limb {
            what: What::Body(hand, part),
            motions,
        };
        let mut all = vec![
            of(Part::Legs, vec![Motion::Seat(self)]),
            of(Part::Trunk, vec![Motion::Sit(self)]),
            Limb {
                what: What::Oar(painted(&oar, |_| linear(wood))),
                motions: vec![Motion::Scull(self, -1.0), Motion::Scull(self, 1.0)],
            },
        ];
        all.extend(Arm::all(Crewman::Sculler(self), hand));
        all
    }
}

/// Where a rower stands, the crutch the oar turns in, and the oar's side (1 starboard).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowerAt {
    pub feet: Vec3,
    pub crutch: Vec3,
    pub side: f32,
}

impl RowerAt {
    pub fn body_at(&self, t: f32) -> Transform {
        let lean = LEAN[0] + (LEAN[1] - LEAN[0]) * drive(t);
        Transform::from_translation(self.feet).with_rotation(Quat::from_rotation_z(-lean))
    }

    /// Where the hands are at `t`.
    pub fn hands_at(&self, t: f32) -> Vec3 {
        self.body_at(t).transform_point(self.hold(drive(t)))
    }

    /// Where the middle of the hands is on an upright body, `pushed` from 0 to 1.
    fn hold(&self, pushed: f32) -> Vec3 {
        let [near, far] = HANDS_M;
        near.lerp(far, pushed).extend(self.side * HANDS_OUT_M)
    }

    /// Where the hand on `arm`'s side of the body holds the oar.
    fn hold_at(&self, t: f32, arm: f32) -> Vec3 {
        let hands = self.hands_at(t);
        hands + (self.crutch - hands).normalize_or(Vec3::X) * self.apart(arm)
    }

    /// How far (m) down the oar from the middle of the hands the hand of an arm is: that on the
    /// oar's side is lower.
    fn apart(&self, arm: f32) -> f32 {
        HAND_APART_M * arm * self.side
    }

    pub fn oar_at(&self, t: f32) -> Transform {
        let out = (self.crutch - self.hands_at(t)).normalize_or(Vec3::X);
        Transform::from_translation(self.crutch)
            .with_rotation(Quat::from_rotation_arc(Vec3::X, out))
    }

    /// The rower in `dress`, with an oar of `wood`.
    pub fn limbs(self, dress: &Dress, wood: [u8; 3]) -> [Limb; 4] {
        let hand = Hand::new(*dress, Post::Standing, self.feet);
        let [upper, fore] = Arm::all(Crewman::Rower(self), hand);
        [
            Limb {
                what: What::Body(hand, Part::Standing),
                motions: vec![Motion::Stand(self)],
            },
            Limb {
                what: What::Oar(oar_mesh(wood)),
                motions: vec![Motion::Oar(self)],
            },
            upper,
            fore,
        ]
    }
}

/// Where someone stands who pushes the boat along with a pole set on the bed, and the pole's side
/// (1 starboard).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolerAt {
    pub feet: Vec3,
    pub side: f32,
}

/// How far (m) ahead of the feet a pole's foot is at the start and the end of a push, how far out,
/// how deep, and how high it comes back.
const POLE_REACH_M: [f32; 2] = [0.35, -0.85];
const POLE_OUT_M: f32 = 0.62;
const POLE_DEPTH_M: f32 = 1.3;
const POLE_LIFT_M: f32 = 0.7;
/// How much of a pole is over the hands, and how long it is below them (m).
const POLE_M: [f32; 2] = [1.3, 4.4];

impl PolerAt {
    fn stance(&self) -> RowerAt {
        RowerAt {
            feet: self.feet,
            crutch: self.feet,
            side: self.side,
        }
    }

    /// Where the middle of the hands is at `t`: a pole that starts ahead is drawn back past them.
    pub fn hands_at(&self, t: f32) -> Vec3 {
        let stance = self.stance();
        let hold = stance.hold(1.0 - drive(t));
        stance.body_at(t).transform_point(hold)
    }

    /// Where the hand on `arm`'s side of the body holds the pole.
    fn hold_at(&self, t: f32, arm: f32) -> Vec3 {
        let down = self.stance().apart(arm);
        self.pole_at(t).transform_point(Vec3::X * down)
    }

    /// The spot on the bed that the pole pushes from at `t`.
    pub fn foot_at(&self, t: f32) -> Vec3 {
        let ahead = POLE_REACH_M[0] + (POLE_REACH_M[1] - POLE_REACH_M[0]) * drive(t);
        let out = self.feet.z + self.side * POLE_OUT_M;
        let up = POLE_LIFT_M * feather(t) - POLE_DEPTH_M;
        Vec3::new(self.feet.x + ahead, up, out)
    }

    pub fn pole_at(&self, t: f32) -> Transform {
        let hands = self.hands_at(t);
        let down = (self.foot_at(t) - hands).normalize_or(Vec3::NEG_Y);
        Transform::from_translation(hands).with_rotation(Quat::from_rotation_arc(Vec3::X, down))
    }

    /// The poler in `dress`, with a pole of `wood`.
    pub fn limbs(self, dress: &Dress, wood: [u8; 3]) -> [Limb; 4] {
        let mut pole = Builder::default();
        let [over, under] = POLE_M;
        taper(&mut pole, Vec3::X * -over, Vec3::X * under, 0.022, 0.03);
        let hand = Hand::new(*dress, Post::Standing, self.feet);
        let [upper, fore] = Arm::all(Crewman::Poler(self), hand);
        [
            Limb {
                what: What::Body(hand, Part::Standing),
                motions: vec![Motion::Push(self)],
            },
            Limb {
                what: What::Oar(painted(&pole, |_| linear(wood))),
                motions: vec![Motion::Pole(self)],
            },
            upper,
            fore,
        ]
    }
}

/// An oar about its crutch: the loom inboard, the blade out along `+x`.
fn oar_mesh(wood: [u8; 3]) -> Mesh {
    let mut b = Builder::default();
    taper(
        &mut b,
        Vec3::X * -LOOM_M,
        Vec3::X * (SHAFT_M - 1.1),
        0.024,
        0.03,
    );
    b.cuboid(
        Vec3::X * (SHAFT_M - 0.55),
        Vec3::new(1.15, 0.025, 0.15),
        Quat::IDENTITY,
    );
    painted(&b, |_| linear(wood))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ships::meshes::triangle_count;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::maritime::shipped_table;
    use timefly_geom::people::figure::ARM_M;

    fn crafts() -> impl Iterator<Item = (&'static str, Hull, Craft)> {
        shipped_table()
            .types
            .iter()
            .filter_map(|t| Some((t.id.as_str(), t.hull, craft(&t.id, &t.hull)?)))
    }

    fn corners(mesh: &Mesh) -> Vec<Vec3> {
        let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        at.as_float3()
            .unwrap()
            .iter()
            .map(|p| Vec3::from_array(*p))
            .collect()
    }

    /// Every type of a boating place has a model, of its table's size and light enough for
    /// hundreds.
    #[test]
    fn every_boating_type_has_a_model_of_its_size() {
        let mut seen = 0;
        for (id, hull, c) in crafts() {
            seen += 1;
            assert!(is_craft(id));
            let mut all: Vec<Vec3> = c.body.iter().flat_map(|(_, m)| corners(m)).collect();
            let turning = c.wheels.as_ref().map_or(0, |w| {
                let wheel = corners(&w.mesh);
                let placed = w.axles.iter().flat_map(|at| wheel.iter().map(|p| *p + *at));
                all.extend(placed);
                w.axles.len() * triangle_count(&w.mesh)
            });
            let reach = |f: fn(&Vec3) -> f32| {
                let v = all.iter().map(f);
                v.clone().fold(f32::MIN, f32::max) - v.fold(f32::MAX, f32::min)
            };
            let (long, wide) = (reach(|p| p.x), reach(|p| p.z));
            assert!(
                (long - hull.length_m as f32).abs() < 0.6,
                "{id}: {long} m long"
            );
            assert!(
                (wide - hull.beam_m as f32).abs() < 0.35,
                "{id}: {wide} m wide"
            );
            let low = corners(&c.below)
                .iter()
                .map(|p| p.y)
                .fold(f32::MAX, f32::min);
            assert!((low + hull.draft_m as f32).abs() < 0.05, "{id}: {low}");
            let triangles: usize = c.body.iter().map(|(_, m)| triangle_count(m)).sum();
            let crew: usize = c
                .crew
                .iter()
                .map(|limb| limb.motions.len() * triangle_count(&limb.what.mesh(3).0))
                .sum();
            let most = if hull.length_m < 40.0 { 7_800 } else { 9_000 };
            assert!(
                triangles + crew + turning < most,
                "{id}: {triangles}, {crew} and {turning} triangles"
            );
            let moving: usize = c.crew.iter().map(|limb| limb.motions.len()).sum();
            assert!(c.body.len() + moving <= 16, "{id}: {moving}");
        }
        assert!(seen >= 10, "{seen}");
        for v in &shipped_table().vessels {
            let modelled = ["boating", "ferries"].contains(&v.water.kind())
                || steamboat::is_steamboat(&v.type_id);
            assert_eq!(is_craft(&v.type_id), modelled, "{}", v.id);
        }
    }

    /// A line whose boats go back the way they came, either end first, has boats with two bows,
    /// and no other line has.
    #[test]
    fn boats_that_turn_round_at_sea_have_one_bow() {
        for route in &timefly_core::maritime::ferries::shipped_ferries().routes {
            let (first, last) = route.era.unwrap_or((YearsBp(0.0), YearsBp(0.0)));
            let vessel = [first, YearsBp((first.0 + last.0) / 2.0), last]
                .into_iter()
                .find_map(|age| route.vessel(age))
                .unwrap_or_else(|| panic!("{}: no boat", route.id));
            let v = &shipped_table().vessels[vessel];
            let both = super::super::double_ender::is_double_ended(&v.type_id);
            assert_eq!(both, route.double_ended, "{}: {}", route.id, v.id);
        }
    }

    /// The oar's blade is in the water and its loom in the rower's hands all through the stroke, and
    /// it drives the boat on: the blade goes aft while the rower leans in.
    #[test]
    fn a_rower_keeps_hold_of_an_oar_whose_blade_is_in_the_water() {
        let mut rowers = 0;
        for (id, _, c) in crafts() {
            for limb in &c.crew {
                let [Motion::Oar(at)] = limb.motions[..] else {
                    continue;
                };
                rowers += 1;
                let blade = |t: f32| at.oar_at(t).transform_point(Vec3::X * SHAFT_M);
                for k in 0..26 {
                    let t = k as f32 * 0.1;
                    let oar = at.oar_at(t);
                    let hands = at.hands_at(t);
                    let along = (hands - oar.translation).length();
                    assert!(along < LOOM_M, "{id}: hands {along} m up the loom");
                    let held = oar.transform_point(Vec3::X * -along);
                    assert!(held.distance(hands) < 1e-3, "{id}");
                    let tip = blade(t);
                    assert!((-1.1..-0.1).contains(&tip.y), "{id}: blade at {tip}");
                    assert!(tip.z * at.side > 0.9, "{id}: blade at {tip}");
                }
                assert!(blade(0.0).x > blade(STROKE_S * DRIVE).x + 0.5, "{id}");
            }
        }
        assert_eq!(rowers, 7);
    }

    /// A pole's foot stays on one spot of the bed while its boat goes on, held in both hands.
    #[test]
    fn a_poler_pushes_from_the_bed() {
        let mut polers = 0;
        for (id, _, c) in crafts() {
            for limb in &c.crew {
                let [Motion::Pole(at)] = limb.motions[..] else {
                    continue;
                };
                polers += 1;
                for k in 0..26 {
                    let t = k as f32 * 0.1;
                    let pole = at.pole_at(t);
                    let foot = at.foot_at(t);
                    let long = foot.distance(pole.translation);
                    assert!(long < POLE_M[1], "{id}: {long} m to the bed");
                    let end = pole.transform_point(Vec3::X * long);
                    assert!(end.distance(foot) < 1e-3, "{id}");
                    assert!(foot.y < -0.5, "{id}: the pole's foot at {foot}");
                }
                let went = at.foot_at(0.0).x - at.foot_at(STROKE_S * DRIVE).x;
                assert!(went > 0.8, "{id}: {went} m");
            }
        }
        assert_eq!(polers, 4);
    }

    /// A sculler's hands stay on the looms and within an arm's reach; both blades are in the water
    /// through the drive, going aft, and out of it on the way back; the oars clear the gunwales.
    #[test]
    fn a_sculler_pulls_both_blades_through_the_water_and_lifts_them_back() {
        let mut scullers = 0;
        for (id, _, c) in crafts() {
            for limb in &c.crew {
                let [Motion::Scull(at, a), Motion::Scull(_, b)] = limb.motions[..] else {
                    continue;
                };
                scullers += 1;
                for side in [a, b] {
                    let blade = |t: f32| at.oar_at(t, side).transform_point(Vec3::X * SCULL_M[0]);
                    for k in 0..26 {
                        let t = k as f32 * 0.1;
                        let hand = at.hand_at(t, side);
                        let loom = hand.distance(at.pin_on(side));
                        assert!(loom < SCULL_M[1] + 0.12, "{id}: {loom} m up the loom");
                        let tip = blade(t);
                        assert!(tip.z * side > 1.3, "{id}: blade at {tip}");
                        let phase = t / STROKE_S;
                        if phase < DRIVE {
                            assert!((-0.2..0.0).contains(&tip.y), "{id}: blade at {tip}");
                        } else if (0.6..0.85).contains(&phase) {
                            assert!(tip.y > 0.02, "{id}: blade at {tip}");
                        }
                    }
                    assert!(blade(0.0).x > blade(STROKE_S * DRIVE).x + 0.7, "{id}");
                }
            }
        }
        assert_eq!(scullers, 5);
    }

    /// Everyone's hands hold on all through the stroke, whoever they are, and their elbows bend and
    /// straighten: nobody's arms are stretched far, or stiff.
    #[test]
    fn arms_bend_at_the_elbow_and_hold_on() {
        let mut arms = 0;
        for (id, _, c) in crafts() {
            for limb in &c.crew {
                let What::Body(hand, Part::Arm(Bone::Fore)) = &limb.what else {
                    continue;
                };
                for motion in &limb.motions {
                    let Motion::Arm(arm) = motion else {
                        panic!("{id}: an arm that isn't one");
                    };
                    arms += 1;
                    for who in 0..16 {
                        let shoulder = hand.shoulder(who, arm.side);
                        let arm = Arm { shoulder, ..*arm };
                        let (mut least, mut most) = (f32::MAX, 0.0_f32);
                        for k in 0..26 {
                            let t = k as f32 * 0.1;
                            let elbow = arm.elbow(t);
                            let end = Motion::Arm(arm).pose(t);
                            let end = end.transform_point(Vec3::X * 0.5 * ARM_M);
                            assert!(end.distance(elbow.hand) < 1e-3, "{id}");
                            let reach = elbow.shoulder.distance(elbow.hand) / ARM_M;
                            (least, most) = (least.min(reach), most.max(reach));
                        }
                        let said = format!("{id}, {who}, {}: {least} to {most}", arm.side);
                        assert!(most < 1.06 && least > 0.2, "{said}");
                        assert!(least < 0.8 && most - least > 0.12, "{said}");
                    }
                }
            }
        }
        assert_eq!(arms, 2 * (7 + 4 + 5));
    }
}
