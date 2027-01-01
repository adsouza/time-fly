//! Landmark builders (castles). Pure: no ECS.

pub use timefly_landmarks_kit::world::Site as KitSite;
pub use timefly_landmarks_kit::{
    CalendarYear, EMBED_M, GroundGrid, Mouth, RIVER_FOOTING_M, Seat, aircraft, beckon, carved,
    doors, geometry, interiors, mine, moving, oil_rigs, ornament, paintings, parts, prelude,
    presidents, sculpt, stadium, surveyed_parts,
};

pub mod models {
    pub use timefly_landmarks_kit::models::*;
}

pub mod castles;
pub mod frangistani_castles;
pub mod generic;
pub mod lalibela;
pub mod milecastle;
pub mod prayer_hall;
pub mod walls;
pub mod world;

#[cfg(test)]
mod castles_tests;
