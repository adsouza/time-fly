//! Landmark builders (civic). Pure: no ECS.

pub use timefly_landmarks_kit::world::Site as KitSite;
pub use timefly_landmarks_kit::{
    CalendarYear, EMBED_M, GroundGrid, Mouth, RIVER_FOOTING_M, Seat, aircraft, beckon, carved,
    castles, difference_engine, doors, geometry, interiors, mine, moving, oil_rigs, ornament,
    paintings, parts, prelude, presidents, sculpt, stained, surveyed_parts,
};

pub mod models {
    pub use timefly_landmarks_kit::models::*;
    #[cfg(test)]
    pub(crate) use timefly_landmarks_kit::test_json::{ShippedJson, from_json};
    #[cfg(test)]
    pub(crate) use timefly_landmarks_kit::typed;
}

pub mod blocks;
pub mod city_towers;
pub mod civic_monuments;
pub mod colosseum;
pub mod cultural_sites;
pub mod lincoln;
pub mod lujiazui;
pub mod modern_sites;
pub mod precincts;
pub mod pudong_waterfront;
pub mod skydome;
pub mod stadium;
pub mod towers;
pub mod world;
