//! Landmark builders (sacred). Pure: no ECS.

pub use timefly_landmarks_kit::world::Site as KitSite;
pub use timefly_landmarks_kit::{
    CalendarYear, EMBED_M, GroundGrid, Mouth, RIVER_FOOTING_M, Seat, aircraft, beckon, carved,
    castles, doors, geometry, interiors, mine, moving, oil_rigs, ornament, paintings, parts,
    prelude, presidents, sculpt, stadium, stained, surveyed_parts,
};

pub mod models {
    pub use timefly_landmarks_kit::models::*;
    #[cfg(test)]
    pub(crate) use timefly_landmarks_kit::test_json::{ShippedJson, from_json};
}

pub mod abbey;
pub mod basilica;
pub mod basilica_interior;
pub mod blue_mosque;
pub mod ceilings;
pub mod djenne;
pub mod dome_of_the_rock;
pub mod domes;
pub mod gaudi;
pub mod gaudi_interior;
pub mod hagia_sophia;
pub mod historic_sanctuaries;
pub mod notre_dame;
pub mod st_pauls;
pub mod stone_monuments;
pub mod sultanahmet;
pub mod world;
