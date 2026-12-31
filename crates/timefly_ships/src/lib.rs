//! The boats' models: the builders that turn a vessel of the core's table
//! ([`timefly_core::maritime`]) into coloured meshes, and what can be told of a boat without
//! drawing it. Pure: no ECS. The game's `ships` module spawns, sails and sounds them.
//!
//! - Most vessels are put together from a **kit** ([`kits`]: a hull's form, its masts, oars,
//!   funnels and paints) by [`meshes`], on planks and spars of [`timber`]. The cruise ships'
//!   ([`cruise`]) carry slides ([`water_slides`]).
//! - Others are modelled whole, as a [`craft::Craft`]: [`fleet`] says which. People row them
//!   ([`crew`]) and ride in them ([`company`]).
//! - [`submarine`]s are a hull under the water and a periscope over it.
//! - [`below`] is what a nymph sees of a hull, [`wake`] what a boat leaves behind it.
//! - [`landing`]s and [`cruise_pier`]s are where they call.
//! - [`ice`] keeps their lanes clear of the floes.

pub mod below;
pub mod company;
pub mod craft;
pub mod crew;
pub mod cruise;
pub mod cruise_pier;
pub mod double_ender;
mod ferry;
pub mod fleet;
mod gondola;
mod houseboat;
pub mod ice;
pub mod kits;
pub mod landing;
mod longship;
pub mod meshes;
mod passenger;
pub mod pose;
mod rowboat;
mod slip;
pub mod steamboat;
pub mod submarine;
pub mod timber;
mod townboat;
mod trajinera;
mod vaporetto;
pub mod wake;
pub mod water_slides;

#[cfg(test)]
mod tests;

pub use pose::{BoatPose, KitHeights};

use timefly_core::deep_time::YearsBp;
use timefly_core::maritime::{Vessel, shipped_vessels};

/// The Bevy names the models use, as `bevy::prelude` gives them in the game.
mod prelude {
    pub use bevy_color::prelude::*;
    pub use bevy_math::prelude::*;
    pub use bevy_mesh::Mesh;
    pub use bevy_transform::components::Transform;
}

/// Each vessel's [`KitHeights`], by index into [`shipped_vessels`] (`None` without a kit),
/// worked out once.
pub fn kit_heights() -> &'static [Option<KitHeights>] {
    static HEIGHTS: std::sync::OnceLock<Vec<Option<KitHeights>>> = std::sync::OnceLock::new();
    HEIGHTS.get_or_init(|| {
        shipped_vessels()
            .iter()
            .map(|v| {
                let Some(kit) = kits::kit(&v.type_id) else {
                    return submarine::heights(&v.type_id, &v.hull)
                        .or_else(|| Some(fleet::craft(&v.type_id, &v.hull)?.heights));
                };
                let (top_m, top_x_m) = meshes::tallest(&kit, &v.hull);
                Some(KitHeights {
                    deck_m: kit.form.deck_m,
                    top_m,
                    top_x_m,
                })
            })
            .collect()
    })
}

/// Whether `v` sails at `age`: its era holds the age and its type has a kit ([`kits::kit`]), or
/// is a submarine or a steamboat.
pub fn sails(v: &Vessel, age: YearsBp) -> bool {
    let id = &v.type_id;
    v.in_era(age)
        && (kits::kit(id).is_some() || submarine::is_submarine(id) || steamboat::is_steamboat(id))
}
