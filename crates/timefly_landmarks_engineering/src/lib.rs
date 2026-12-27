//! World-site landmark builders (engineering). Pure: no ECS.

pub use timefly_landmarks_kit::world::Site as KitSite;
pub use timefly_landmarks_kit::{
    CalendarYear, EMBED_M, Mouth, RIVER_FOOTING_M, Seat, aircraft, beckon, carved, castles, doors,
    geometry, interiors, mine, models, moving, oil_rigs as oil_rig_kit, ornament, paintings, parts,
    prelude, presidents, sculpt, stadium,
};

pub mod world;

pub use timefly_core::landmarks::oresund_road;
