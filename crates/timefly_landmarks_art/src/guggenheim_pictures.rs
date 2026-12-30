//! The show on the Guggenheim's ramp: parodies of famous paintings with the game's
//! dragonfly in the leading part (Tony, 2026-12-26).
//!
//! They hang in the order of the originals' years, from Van Eyck at the ramp's foot to Mondrian
//! under the skylight, each on the outer wall below the ribbon windows and tipped back with it, as
//! on the easel Wright had in mind. Each has a frame, a title plate on the frame's lower rail and
//! a lamp of its own.
//!
//! Eight of the modern ones were made for the Tates and hang there too (Tony, 2026-12-30).

use std::f32::consts::TAU;

use crate::prelude::*;

use super::castles::Colour;
use super::doors::{Lamp, WARM};
use super::guggenheim_rotunda::{RAMP_START, TURNS, WALL_M, outer, ramp_top};
use super::models::{Collider, Lod, Model};
use super::paintings::{PROUD_M, Painting};

/// A picture and its width over its height.
type Canvas = (&'static str, f32);

/// The show, by the year of the original.
#[rustfmt::skip]
pub const SHOW: [Canvas; 48] = [
    ("parody-arnolfini", 0.711),
    ("parody-ermine", 0.743),
    ("parody-vitruvian", 0.769),
    ("parody-self-portrait-28", 0.723),
    ("parody-mona-lisa", 0.671),
    ("parody-creation", 2.186),
    ("parody-henry-viii", 0.568),
    ("parody-vertumnus", 0.807),
    ("parody-basket", 1.264),
    ("parody-cavalier", 0.821),
    ("parody-night-watch", 1.151),
    ("parody-meninas", 1.297),
    ("parody-milkmaid", 0.891),
    ("parody-pearl-earring", 0.855),
    ("parody-napoleon", 0.821),
    ("parody-wanderer", 0.781),
    ("parody-great-wave", 1.487),
    ("parody-washington", 1.739),
    ("parody-horse-fair", 2.128),
    ("parody-gleaners", 1.336),
    ("parody-whistlers-mother", 1.124),
    ("parody-sunrise", 1.301),
    ("parody-boating", 1.325),
    ("parody-dance-class", 0.925),
    ("parody-folies-bergere", 1.340),
    ("parody-madame-x", 0.734),
    ("parody-grande-jatte", 1.501),
    ("parody-sunflowers", 0.792),
    ("parody-bandaged-ear", 0.822),
    ("parody-starry-night", 1.264),
    ("tate-surprised", 1.240),
    ("parody-card-players", 1.256),
    ("parody-scream", 0.806),
    ("parody-chat-noir", 0.693),
    ("parody-adele", 0.808),
    ("parody-kiss", 0.789),
    ("parody-dance", 1.495),
    ("tate-blue-horse", 0.758),
    ("tate-discs", 1.000),
    ("tate-sunblind", 0.702),
    ("parody-malevich", 1.000),
    ("tate-architectonic", 0.750),
    ("tate-red-wedge", 1.249),
    ("tate-hebuterne", 0.649),
    ("tate-senecio", 0.951),
    ("parody-kandinsky", 1.000),
    ("parody-mondrian", 1.000),
    ("parody-american-gothic", 0.829),
];

/// The first picture whose original is modern enough to go without a gilt frame.
const MODERN: &str = "tate-blue-horse";

/// The share of each picture file's height that is the painting. Its title fills the rest.
pub const TITLE_FROM: f32 = 0.92;

/// The most a picture spans, across and up (m).
const ROOM: Vec2 = Vec2::new(3.2, 2.0);
/// A picture's middle over the ramp (m).
const EYE_LEVEL_M: f32 = 1.6;
/// How wide a frame's rail is, and how far it stands out from the wall at its ends (m).
const RAIL_M: f32 = 0.11;
const DEPTH_M: f32 = 0.1;
/// A title plate's height beside its picture's, at the same width: it fills the lower rail, so
/// that it reads from across the ramp.
const PLATE: f32 = (1.0 - TITLE_FROM) / TITLE_FROM;

/// A picture lamp's strength beside a hall's.
const LAMP: f32 = 0.7;

const GILT: Colour = [184, 142, 62];
const EBONY: Colour = [38, 34, 32];

/// Where a picture hangs: its middle, and the ways right, up and out into the room as a viewer
/// before it has them.
struct Hook {
    at: Vec3,
    right: Vec3,
    up: Vec3,
    out: Vec3,
    bearing: f32,
}

/// The place of the `i`-th picture on the wall of the rotunda about `c`.
fn hook(c: Vec2, i: usize) -> Hook {
    let turn = (i as f32 + 0.5) * TURNS / SHOW.len() as f32;
    let bearing = RAMP_START - TAU * turn;
    let y = ramp_top(turn) + EYE_LEVEL_M;
    let (sin, cos) = bearing.sin_cos();
    let away = Vec3::new(cos, 0.0, sin);
    let lean = outer(y + 0.5) - outer(y - 0.5);
    let r = outer(y) - WALL_M;
    Hook {
        at: Vec3::new(c.x, y, c.y) + away * r,
        right: Vec3::new(-sin, 0.0, cos),
        up: (away * lean + Vec3::Y).normalize(),
        out: (Vec3::Y * lean - away).normalize(),
        bearing,
    }
}

/// A picture's width and height (m).
fn size(aspect: f32) -> Vec2 {
    let high = ROOM.y.min(ROOM.x / aspect);
    Vec2::new(high * aspect, high)
}

/// Hangs the show round the rotunda about `c`: the frames in both hollow models, the pictures only
/// up close.
pub(super) fn hang(m: &mut Model, c: Vec2, lod: Lod) {
    let modern = SHOW.iter().position(|(name, _)| *name == MODERN);
    for (i, &(name, aspect)) in SHOW.iter().enumerate() {
        let h = hook(c, i);
        let s = size(aspect);
        // The wall curves away behind a flat picture, so the frame is as deep as the wall's bow
        // across it.
        let bow = s.x * s.x / (8.0 * (outer(h.at.y) - WALL_M));
        let front = bow + DEPTH_M;
        let gilt = modern.is_none_or(|m| i < m);
        frame(m, &h, s, front, if gilt { GILT } else { EBONY });
        light(m, &h);
        if lod == Lod::Full {
            m.hang(picture(name, &h, s, front));
        }
    }
}

/// The four rails, from the wall out to `front`; the lower one holds the title.
fn frame(m: &mut Model, h: &Hook, s: Vec2, front: f32, colour: Colour) {
    let turn = Quat::from_mat3(&Mat3::from_cols(h.right, h.up, h.out));
    let rails = m.part(colour);
    let out = h.out * front * 0.5;
    for (side, high) in [(-1.0, PLATE * s.y), (1.0, RAIL_M)] {
        rails.cuboid(
            h.at + out + h.up * side * 0.5 * (s.y + high),
            Vec3::new(s.x + 2.0 * RAIL_M, high, front),
            turn,
        );
        rails.cuboid(
            h.at + out + h.right * side * 0.5 * (s.x + RAIL_M),
            Vec3::new(RAIL_M, s.y, front),
            turn,
        );
    }
}

/// The painting inside its frame, and its title on the lower rail.
fn picture(name: &'static str, h: &Hook, s: Vec2, front: f32) -> Painting {
    let panel = |middle: Vec3, s: Vec2| {
        let corner = middle - h.right * 0.5 * s.x + h.up * 0.5 * s.y;
        Painting::panel(name, corner, h.right * s.x, -h.up * s.y)
    };
    // A little behind the rails' faces.
    let canvas = panel(h.at + h.out * (front - 0.03 - PROUD_M), s);
    let title = Vec2::new(s.x, PLATE * s.y);
    let plate = panel(h.at - h.up * 0.5 * (s.y + title.y) + h.out * front, title);
    canvas
        .cropped(0.0, TITLE_FROM)
        .with(plate.cropped(TITLE_FROM, 1.0))
}

/// The picture's own lamp, under the turn of the ramp above.
fn light(m: &mut Model, h: &Hook) {
    let away = Vec3::new(h.bearing.cos(), 0.0, h.bearing.sin());
    let at = h.at - away * 2.4 + Vec3::Y * 0.9;
    m.lamps.push(Lamp {
        at,
        reach_m: 2.4,
        room: Collider {
            shell: None,
            yaw: -h.bearing,
            centre: h.at - away * 1.2,
            half: Vec3::new(1.8, 1.75, 5.2),
        },
        colour: WARM * LAMP,
    });
}

#[cfg(test)]
#[path = "guggenheim_pictures_tests.rs"]
mod tests;
