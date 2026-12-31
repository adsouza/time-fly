//! The plants' models, and those of the things that lie about on beaches: the builders that turn the
//! core's kinds of plant ([`timefly_core::vegetation::kinds`]) and crop into meshes. Pure: no ECS.
//! `timefly_plants` plants, draws and moves them.
//!
//! - [`meshes`]: every kind of plant, in three variants at one to three levels of detail.
//! - [`look`]: what a vertex tells the plants' shader, and that shader's steps in Rust.
//! - [`crops`]: the runs of a field's rows, young and ripe.
//! - [`ground_fruit`], [`coconut`] and [`flytrap`]: plants seen from close by.
//! - [`beach`]: shells, pebbles, sandcastles, and what bathers bring.

pub mod beach;
pub mod coconut;
pub mod crops;
pub mod flytrap;
pub mod ground_fruit;
pub mod look;
pub mod meshes;

/// The Bevy names the models use, as `bevy::prelude` gives them in the game.
mod prelude {
    pub use bevy_color::prelude::*;
    pub use bevy_math::Vec3Swizzles;
    pub use bevy_math::prelude::*;
    pub use bevy_mesh::Mesh;
}
