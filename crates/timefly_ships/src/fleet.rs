//! Which vessel types are modelled whole instead of from a [`super::kits`] kit, and the model of each:
//! small craft of boating places, harbour ferries and the American rivers' steamboats. The models
//! are built from the parts in [`super::craft`], which knows none of them.

use timefly_core::maritime::Hull;

use super::craft::Craft;
use super::{
    double_ender, ferry, gondola, houseboat, passenger, rowboat, steamboat, townboat, trajinera,
    vaporetto,
};

/// The craft of `type_id` with this hull; `None` for a type drawn another way.
pub fn craft(type_id: &str, hull: &Hull) -> Option<Craft> {
    gondola::craft(type_id, hull)
        .or_else(|| vaporetto::craft(type_id, hull))
        .or_else(|| rowboat::craft(type_id, hull))
        .or_else(|| townboat::craft(type_id, hull))
        .or_else(|| trajinera::craft(type_id, hull))
        .or_else(|| houseboat::craft(type_id, hull))
        .or_else(|| ferry::craft(type_id, hull))
        .or_else(|| double_ender::craft(type_id, hull))
        .or_else(|| passenger::craft(type_id, hull))
        .or_else(|| steamboat::craft(type_id, hull))
}

/// Whether [`craft`] has a model for `type_id`.
pub fn is_craft(type_id: &str) -> bool {
    gondola::look(type_id).is_some()
        || rowboat::look(type_id).is_some()
        || townboat::kind(type_id).is_some()
        || trajinera::kind(type_id).is_some()
        || houseboat::kind(type_id).is_some()
        || is_motor(type_id)
}

/// Whether an engine drives a craft of `type_id`.
pub fn is_motor(type_id: &str) -> bool {
    vaporetto::look(type_id).is_some()
        || ferry::look(type_id).is_some()
        || townboat::kind(type_id).is_some_and(townboat::Kind::is_motor)
        || houseboat::kind(type_id) == Some(houseboat::Kind::Houseboat)
        || double_ender::is_double_ended(type_id)
        || passenger::look(type_id).is_some()
        || steamboat::is_steamboat(type_id)
}
