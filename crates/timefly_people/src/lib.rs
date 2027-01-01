//! The game's people, wherever they are: at the oars, the reins and the wheel, on a train or a
//! swing.
//!
//! They are a blend of a toy's moulded figures and of a cartoon's: a big smooth head with round
//! white eyes on a small tapered body. Each has a [`Look`], a pick from every feature's own set of
//! options, and heads that turn on their necks ([`gaze`]) toward a fly that comes near.
//!
//! What a person does is their own model's to pose: [`figure`] puts a body together from where its
//! hips, hands and feet are, and [`head`] is the head. Both are [`Layers`]: surfaces in colours, whose
//! textures the shell lays on. People face along `x`, their right to `z`.
//!
//! Some companies have a model of their own: bathers ([`bathers`], [`bathing`]), the caulkers of
//! ships ([`caulkers`]) and children on swings ([`swings`]).
mod baby;
pub mod band;
pub mod bathers;
pub mod bathing;
mod beard;
pub mod caulkers;
mod face;
pub mod figure;
pub mod gaze;
mod glasses;
mod hair;
mod hats;
mod look;
pub mod motion;
pub mod newspaper;
mod paint;
mod pelt;
pub mod shape;
mod skull;
pub mod swimwear;
pub mod swings;
#[cfg(test)]
mod tests;

pub use baby::{Baby, Infant, Room};
pub use gaze::{Gaze, Mind};
pub use hats::{Hat, Headgear};
pub use look::{
    Beard, Build, Curl, FRAMES, Folk, Front, Glasses, HAIR, Length, Look, Nose, SHUT, Skins,
    TONE_COUNT, roll,
};
pub use paint::{Layers, Logo, Rgb, Surface, mix};
pub use timefly_core::culture::hominins::Hominin;

use bevy_math::prelude::*;
use bevy_mesh::Mesh;

/// How high (m) the top of a bare head is over the foot of its neck.
pub const HEAD_M: f32 = 0.33;

/// The head of someone with `look`, about the foot of the neck, in what they wear on it.
pub fn head(look: &Look, worn: Headgear) -> Layers {
    dressed(Layers::default(), look, worn)
}

/// The same as it is drawn from far off, a quarter as heavy.
pub fn far_head(look: &Look, worn: Headgear) -> Layers {
    dressed(Layers::far(), look, worn)
}

fn dressed(mut l: Layers, look: &Look, worn: Headgear) -> Layers {
    face::draw(&mut l, look);
    hair::draw(&mut l, look, worn.hat);
    beard::draw(&mut l, look);
    if !l.is_far() || look.glasses == Glasses::Sunglasses {
        glasses::draw(&mut l, look);
    }
    hats::draw(&mut l, worn, look);
    l
}

/// Someone as they are drawn: the body, and the head apart, which turns on its neck.
#[derive(Clone, Debug)]
pub struct Figure {
    pub body: Mesh,
    pub head: Head,
}

/// Someone's head and where it goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Head {
    pub look: Look,
    pub worn: Headgear,
    /// The foot of the neck, in the body's space.
    pub neck: Vec3,
    /// How the body is turned from facing `x`, about the vertical (radians).
    pub yaw: f32,
    /// How large it is of the usual.
    pub size: f32,
    pub mind: Mind,
}

impl Head {
    /// Someone's of the usual size, who looks straight ahead.
    pub fn new(look: Look, worn: Headgear, neck: Vec3, seed: u64) -> Self {
        Head {
            look,
            worn,
            neck,
            yaw: 0.0,
            size: 1.0,
            mind: Mind::new(seed, Gaze::default()),
        }
    }

    pub fn mesh(&self) -> Mesh {
        head(&self.look, self.worn).mesh()
    }

    pub fn far_mesh(&self) -> Mesh {
        far_head(&self.look, self.worn).mesh()
    }
}
