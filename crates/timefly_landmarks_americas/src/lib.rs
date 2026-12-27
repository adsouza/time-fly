//! Landmark builders (americas). Pure: no ECS.

pub use timefly_landmarks_kit::world::Site as KitSite;
pub use timefly_landmarks_kit::{
    CalendarYear, EMBED_M, GroundGrid, Mouth, RIVER_FOOTING_M, Seat, aircraft, beckon, carved,
    castles, doors, geometry, interiors, mine, moving, oil_rigs, ornament, paintings, parts,
    prelude, presidents, sculpt, stadium, surveyed_parts,
};

pub mod models {
    pub use timefly_landmarks_kit::models::*;
    #[cfg(test)]
    pub(crate) use timefly_landmarks_kit::test_json::{ShippedJson, from_json};
    #[cfg(test)]
    pub(crate) use timefly_landmarks_kit::typed;
}

pub mod ancient_monuments;
pub mod earthworks;
pub mod inca;
pub mod mesoamerica;
pub mod world;

#[cfg(test)]
mod ancient_monuments_tests;
