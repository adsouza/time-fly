//! Landmark builders (southeast_asia). Pure: no ECS.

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

pub mod khmer;
pub mod pagan;
pub mod world;
