//! What a nymph sees under the water, as models: the builders that turn the core's swimmers
//! ([`timefly_core::fauna::swimmers`]), bed life ([`timefly_core::vegetation::bed_life`]), wrecks
//! ([`timefly_core::landmarks::wrecks`]) and lost things ([`timefly_core::landmarks::channels`])
//! into meshes painted in their vertices. Pure: no ECS. `timefly_underwater` puts them in the water
//! and moves them.
//!
//! - [`animal_models`] knows every swimmer; the larger and the odder ones have a module each,
//!   and share their [`parts`].
//! - [`growth_models`] is what grows on the bed, on wrecks and on sculptures.
//! - [`wrecks`] is the famous wrecks, the sunken towns and the sculptures.
//! - [`finds`] is what was lost in a city's canals.
//! - [`shading`] is how their material makes them wave, flap and glow.

pub mod animal_models;
pub mod comb_jelly;
pub mod electric_eel;
pub mod finds;
pub mod firefly_squid;
pub mod growth_models;
mod hunters;
mod manatee;
pub mod manta;
mod octopus;
pub mod parts;
mod platypus;
mod sea_star;
mod seahorse;
pub mod shading;
pub mod wrecks;

/// The Bevy names the models use, as `bevy::prelude` gives them in the game.
mod prelude {
    pub use bevy_color::prelude::*;
    pub use bevy_math::prelude::*;
    pub use bevy_mesh::Mesh;
    pub use bevy_transform::components::Transform;
}
