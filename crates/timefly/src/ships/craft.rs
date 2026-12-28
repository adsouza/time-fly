//! Small craft of boating places and harbour ferries, modelled whole instead of from a [`super::kits`] kit: their hulls
//! ([`Lines`]), the people who row them ([`Rower`]) and the parts a boat of one is drawn with
//! ([`Craft`]). Local `+x` is ahead, `+y` up from the waterline, `+z` to starboard.
//!
//! Each craft paints its parts by their vertices, so that it is one mesh to a [`Finish`]. A rower
//! stands, and leans forward from the feet with each stroke; the oar turns in its crutch so that
//! its loom stays in the rower's hands.

use bevy::prelude::*;
use timefly_core::maritime::Hull;
use timefly_geom::{Builder, oval, taper};

use super::KitHeights;
use super::below::painted;
use super::{double_ender, ferry, gondola, vaporetto};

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
    /// The Staten Island Ferry's paints, which keep their colour in the shade.
    Orange,
    Maroon,
    /// The ferry houses' cream paint.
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
    pub crew: Vec<Rower>,
    pub heights: KitHeights,
    /// The mouth of its funnel.
    pub exhaust: Option<Vec3>,
}

/// The craft of `type_id` with this hull; `None` for a type drawn another way.
pub fn craft(type_id: &str, hull: &Hull) -> Option<Craft> {
    gondola::craft(type_id, hull)
        .or_else(|| vaporetto::craft(type_id, hull))
        .or_else(|| ferry::craft(type_id, hull))
        .or_else(|| double_ender::craft(type_id, hull))
}

/// Whether [`craft`] has a model for `type_id`.
pub fn is_craft(type_id: &str) -> bool {
    gondola::look(type_id).is_some() || is_motor(type_id)
}

/// Whether an engine drives a craft of `type_id`.
pub fn is_motor(type_id: &str) -> bool {
    vaporetto::look(type_id).is_some()
        || ferry::look(type_id).is_some()
        || double_ender::is_double_ended(type_id)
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
        let least = 0.035;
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

/// How high (m) a rower's hands are over the deck and how far ahead of the feet, upright.
const HANDS_M: Vec2 = Vec2::new(0.36, 1.06);
/// How far (m) from the middle of the body toward the oar.
const HANDS_OUT_M: f32 = 0.2;
/// The lean (radians) at the start and the end of a stroke.
const LEAN: [f32; 2] = [-0.03, 0.34];
/// A stroke's time (s), and the share of it that drives the boat on.
pub const STROKE_S: f32 = 2.6;
const DRIVE: f32 = 0.45;
/// How much of an oar is inboard of its crutch, and outboard (m).
const LOOM_M: f32 = 1.0;
const SHAFT_M: f32 = 2.75;

/// Someone standing to row with one oar, facing ahead.
#[derive(Clone)]
pub struct Rower {
    pub at: RowerAt,
    /// About the feet, upright.
    pub body: Mesh,
    /// About the crutch, its blade along `+x`.
    pub oar: Mesh,
}

/// Where a rower stands, the crutch the oar turns in, and the oar's side (1 starboard).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowerAt {
    pub feet: Vec3,
    pub crutch: Vec3,
    pub side: f32,
}

impl RowerAt {
    /// How far through its drive the stroke is at `t` (s): 0 upright, 1 leaning in.
    fn drive(t: f32) -> f32 {
        let phase = (t / STROKE_S).rem_euclid(1.0);
        let share = if phase < DRIVE {
            phase / DRIVE
        } else {
            (1.0 - phase) / (1.0 - DRIVE)
        };
        0.5 - 0.5 * (std::f32::consts::PI * share).cos()
    }

    pub fn body_at(&self, t: f32) -> Transform {
        let lean = LEAN[0] + (LEAN[1] - LEAN[0]) * Self::drive(t);
        Transform::from_translation(self.feet).with_rotation(Quat::from_rotation_z(-lean))
    }

    /// Where the hands are at `t`.
    pub fn hands_at(&self, t: f32) -> Vec3 {
        let rest = Vec3::new(HANDS_M.x, HANDS_M.y, self.side * HANDS_OUT_M);
        self.body_at(t).transform_point(rest)
    }

    pub fn oar_at(&self, t: f32) -> Transform {
        let out = (self.crutch - self.hands_at(t)).normalize_or(Vec3::X);
        Transform::from_translation(self.crutch)
            .with_rotation(Quat::from_rotation_arc(Vec3::X, out))
    }
}

/// An oar about its crutch: the loom inboard, the blade out along `+x`.
pub fn oar_mesh(wood: [u8; 3]) -> Mesh {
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

/// A hat's shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hat {
    /// A flat straw hat with a ribbon.
    Boater([u8; 3]),
    /// A soft cap.
    Cap,
}

/// What a rower wears.
#[derive(Clone, Copy, Debug)]
pub struct Dress {
    pub legs: [[u8; 3]; 2],
    /// Bands down the body, by turns.
    pub shirt: [[u8; 3]; 2],
    pub sash: [u8; 3],
    pub hat: Hat,
    pub hat_colour: [u8; 3],
}

const SKIN: [u8; 3] = [196, 146, 112];
const HAIR: [u8; 3] = [52, 38, 30];
const SHOE: [u8; 3] = [30, 27, 26];

/// A person 1.75 m tall about the feet, standing with one foot ahead of the other, both hands on
/// an oar on `side`.
pub fn person_mesh(dress: &Dress, side: f32) -> Mesh {
    let mut layers = Layers::default();
    let hip = 0.92;
    for (k, foot) in [Vec3::new(0.2, 0.0, 0.1), Vec3::new(-0.2, 0.0, -0.1)]
        .into_iter()
        .enumerate()
    {
        let knee = Vec3::new(foot.x * 0.62 + 0.05, 0.5, foot.z * 0.95);
        let top = Vec3::new(foot.x * 0.15, hip, foot.z * 0.85);
        let cloth = layers.of(dress.legs[k]);
        taper(cloth, top, knee, 0.093, 0.068);
        taper(cloth, knee, foot + Vec3::Y * 0.07, 0.068, 0.05);
        let toe = foot + Vec3::new(0.05, 0.04, 0.0);
        layers
            .of(SHOE)
            .cuboid(toe, Vec3::new(0.26, 0.08, 0.09), Quat::IDENTITY);
    }
    // The body in bands from the waist to the neck, leaning a little into the oar.
    let spine = |t: f32| Vec3::new(0.02 + 0.07 * t, hip - 0.04 + 0.54 * t, 0.0);
    let waist = |t: f32| 0.125 + 0.05 * (std::f32::consts::PI * (0.1 + 0.62 * t)).sin();
    const BANDS: usize = 8;
    for k in 0..BANDS {
        let (a, b) = (k as f32 / BANDS as f32, (k + 1) as f32 / BANDS as f32);
        let mut band = Builder::default();
        taper(&mut band, spine(a), spine(b), waist(a), waist(b));
        // Broader across the shoulders than it is deep.
        let colour = if k == 0 {
            dress.sash
        } else {
            dress.shirt[k % 2]
        };
        layers
            .of(colour)
            .append_with(&band, |p| p * Vec3::new(1.0, 1.0, 1.28));
    }
    let shoulders = spine(0.9);
    taper(
        layers.of(dress.shirt[0]),
        spine(1.0),
        spine(1.0) + Vec3::Y * 0.05,
        waist(1.0),
        0.06,
    );
    let hands = Vec3::new(HANDS_M.x, HANDS_M.y, side * HANDS_OUT_M);
    for arm in [-1.0, 1.0] {
        let shoulder = shoulders + Vec3::new(0.0, 0.0, arm * 0.2);
        let hand = hands + Vec3::new(-0.03 * arm * side, 0.03 * arm * side, 0.05 * arm);
        let elbow = shoulder.lerp(hand, 0.5) + Vec3::new(-0.03, -0.09, arm * 0.06);
        taper(layers.of(dress.shirt[1]), shoulder, elbow, 0.055, 0.045);
        taper(
            layers.of(dress.shirt[0]),
            elbow,
            elbow.lerp(hand, 0.55),
            0.044,
            0.038,
        );
        let skin = layers.of(SKIN);
        taper(skin, elbow.lerp(hand, 0.55), hand, 0.034, 0.03);
        oval(skin, hand, Vec3::splat(0.045));
    }
    let head = spine(1.0) + Vec3::new(0.03, 0.2, 0.0);
    let skin = layers.of(SKIN);
    taper(skin, spine(1.0), head, 0.055, 0.05);
    oval(skin, head, Vec3::new(0.095, 0.125, 0.08));
    oval(
        layers.of(HAIR),
        head + Vec3::new(-0.022, 0.025, 0.0),
        Vec3::new(0.09, 0.115, 0.088),
    );
    let brow = head + Vec3::Y * 0.075;
    match dress.hat {
        Hat::Boater(ribbon) => {
            let straw = layers.of(dress.hat_colour);
            taper(straw, brow, brow + Vec3::Y * 0.018, 0.19, 0.19);
            taper(
                straw,
                brow + Vec3::Y * 0.055,
                brow + Vec3::Y * 0.095,
                0.108,
                0.104,
            );
            taper(
                layers.of(ribbon),
                brow + Vec3::Y * 0.015,
                brow + Vec3::Y * 0.056,
                0.111,
                0.11,
            );
        }
        Hat::Cap => {
            let cap = layers.of(dress.hat_colour);
            oval(
                cap,
                brow + Vec3::new(-0.02, 0.03, 0.0),
                Vec3::new(0.12, 0.07, 0.11),
            );
        }
    }
    layers.mesh().expect("a person has parts")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ships::meshes::triangle_count;
    use timefly_core::maritime::shipped_table;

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
            let all: Vec<Vec3> = c.body.iter().flat_map(|(_, m)| corners(m)).collect();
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
                .map(|r| triangle_count(&r.body) + triangle_count(&r.oar))
                .sum();
            let most = if hull.length_m < 40.0 { 4_500 } else { 9_000 };
            assert!(
                triangles + crew < most,
                "{id}: {triangles} and {crew} triangles"
            );
            assert!(c.body.len() + 2 * c.crew.len() <= 8, "{id}");
        }
        assert!(seen >= 6, "{seen}");
        for v in &shipped_table().vessels {
            let modelled = ["boating", "ferries"].contains(&v.water.kind());
            assert_eq!(is_craft(&v.type_id), modelled, "{}", v.id);
        }
    }

    /// The oar's blade is in the water and its loom in the rower's hands all through the stroke, and
    /// it drives the boat on: the blade goes aft while the rower leans in.
    #[test]
    fn a_rower_keeps_hold_of_an_oar_whose_blade_is_in_the_water() {
        let mut rowers = 0;
        for (id, _, c) in crafts() {
            for r in &c.crew {
                rowers += 1;
                let blade = |t: f32| r.at.oar_at(t).transform_point(Vec3::X * SHAFT_M);
                for k in 0..26 {
                    let t = k as f32 * 0.1;
                    let oar = r.at.oar_at(t);
                    let hands = r.at.hands_at(t);
                    let along = (hands - oar.translation).length();
                    assert!(along < LOOM_M, "{id}: hands {along} m up the loom");
                    let held = oar.transform_point(Vec3::X * -along);
                    assert!(held.distance(hands) < 1e-3, "{id}");
                    let tip = blade(t);
                    assert!((-1.1..-0.1).contains(&tip.y), "{id}: blade at {tip}");
                    assert!(tip.z * r.at.side > 0.9, "{id}: blade at {tip}");
                }
                assert!(blade(0.0).x > blade(STROKE_S * DRIVE).x + 0.5, "{id}");
            }
        }
        assert_eq!(rowers, 5);
    }
}
