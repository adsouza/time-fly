//! What carries people about, near the fly: the subway and its trains, airfields and their
//! aircraft, airships, balloons, ropeways, escalators, and the armies' aircraft and tanks. The core's
//! `transport` and `aviation` say where each is at a given time; the plugins here draw it, give it
//! its sound and tell the fly what it can bump into. Nothing but the game itself imports them.

pub(crate) use timefly_shell::{
    application, audio, landmarks, people, railways, scatter, scene, spotting, terrain,
};
#[cfg(test)]
pub(crate) use timefly_shell::{fly_camera, region};

pub mod aerialways;
pub mod airports;
pub mod airships;
pub mod balloons;
pub mod escalators;
pub mod subway;
pub mod tanks;
pub mod warplanes;
