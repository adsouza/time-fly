//! Landmark builders (art). Pure: no ECS.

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
}

pub mod baroque;
pub mod carvings;
pub mod guggenheim;
pub mod guggenheim_pictures;
pub mod guggenheim_rotunda;
pub mod landscapes;
pub mod moai;
pub mod monuments;
pub mod park;
mod park_rocks;
pub mod redeemer;
pub mod semuc;
pub mod shells;
pub mod statues;
pub mod terraces;
pub mod unity;
pub mod watercourse;
pub mod world;
