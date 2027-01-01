//! Landmark builders (engineering). Pure: no ECS.

pub use timefly_landmarks_kit::world::Site as KitSite;
pub use timefly_landmarks_kit::{
    CalendarYear, EMBED_M, GroundGrid, Mouth, RIVER_FOOTING_M, Seat, aircraft, beckon, carved,
    castles, doors, geometry, interiors, mine, moving, oil_rigs as oil_rig_kit, ornament,
    paintings, parts, power, prelude, presidents, sculpt, stadium, surveyed_parts,
};

pub mod models {
    pub use timefly_landmarks_kit::models::*;
    #[cfg(test)]
    pub(crate) use timefly_landmarks_kit::test_json::{ShippedJson, from_json};
    #[cfg(test)]
    pub(crate) use timefly_landmarks_kit::typed;
}

pub mod arches;
pub mod bascules;
pub mod bridges;
pub mod cantilevers;
pub mod causeways;
pub mod channel_terminals;
pub mod dams;
pub mod engineering;
pub mod gorges;
mod high_roller;
pub mod lattice;
pub mod lighthouses;
pub mod locks;
mod london_eye;
pub mod modern_spans;
pub mod oil_rigs;
pub mod power_plants;
pub mod wheels;
pub mod world;

pub use timefly_core::landmarks::{
    CHAMPLAIN_DECK, SAINT_LAURENT_HALF_M, SAINT_LAURENT_RAIL_M, oresund_road, victoria_rail,
};
