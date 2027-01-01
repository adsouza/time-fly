//! The settlements apart from the ECS. The building kits: the form meshes ([`meshes`]), the
//! kit families and their materials ([`kits`]), the finishes a building's walls and roof take
//! ([`finishes`]) and the kit textures' texels ([`textures`]). The layout of a settlement tile:
//! its placement a step at a time ([`tiles`]), which of its buildings draw ([`ranking`]),
//! the surveyed buildings and roads it reads
//! ([`survey`], [`roads`]), the street frontages, suburban infill and factories it fits
//! ([`frontages`], [`suburbs`], [`industry`]), its playgrounds ([`playgrounds`]) and the
//! mapped roofs it paints ([`mapped_roofs`]), its street and highway signs ([`street_signs`]),
//! its street trees ([`street_trees`]), the chimneys of its cold lands' houses ([`chimneys`]), the paving of its old streets ([`paving`]), its golf courses ([`golf`]), the people at tennis on its courts ([`tennis`]), at baseball on its ball fields ([`baseball`]) and at soccer penalty kicks on its soccer fields ([`soccer`]), its farm and street troughs
//! ([`troughs`]), the machines and bales on its fields ([`farm_machines`]), its sheep's
//! wool ([`fleece`]) and the flocks on its solar farms ([`solar_flock`]); the decks that join piers and waterside buildings to
//! the drawn shore ([`quays`]); how far all of it reaches ([`reach`]); and how the
//! web's worker places tiles for the page ([`remote`]).
//!
//! Pure builders and decisions over the core's settlement layouts: no systems, resources or
//! entities. The shell's `settlement` module streams the tiles, loads the survey packs and
//! draws what these build.

pub mod baseball;
pub mod billboards;
pub mod buses;
pub mod chimneys;
pub mod climbers;
pub mod courts;
pub mod cyclists;
pub mod docks;
pub mod farm_machines;
pub mod finishes;
pub mod fleece;
pub mod frontages;
pub mod golf;
pub mod industry;
pub mod kits;
pub mod mapped_roofs;
pub mod marina;
pub mod meshes;
pub mod oilfields;
pub mod paddocks;
pub mod paving;
pub mod playgrounds;
pub mod pools;
pub mod power;
pub mod pylons;
pub mod quays;
pub mod ranking;
pub mod reach;
pub mod remote;
pub mod roads;
pub mod scooters;
mod shop_runs;
pub mod sitters;
pub mod skateboards;
pub mod soccer;
pub mod solar;
pub mod solar_flock;
pub mod street_detail;
pub mod street_fronts;
pub mod street_kit;
pub mod street_signs;
pub mod street_trees;
pub mod suburbs;
pub mod survey;
pub mod survey_types;
pub mod surveyed_city;
pub mod tank_circuits;
pub mod tennis;
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
pub mod textures;
pub mod tile_types;
pub mod tiles;
pub mod troughs;
pub mod trucks;
pub mod wind;
pub mod wind_models;

/// What the layout modules took from Bevy's prelude: its maths and transforms, and `default()`.
mod prelude {
    pub use bevy_math::DVec2;
    pub use bevy_math::prelude::*;
    pub use bevy_transform::prelude::*;

    /// `T::default()`, as Bevy's prelude has it.
    pub fn default<T: Default>() -> T {
        T::default()
    }
}
