//! The surveyed roads' drawing: the road decks' concrete and the elevated roads' columns. The
//! roads themselves (decoding, the network, grades, freeways and dated approaches) are
//! [`timefly_settlement::roads`].
use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_landmarks::geometry::Builder;

pub use timefly_settlement::roads::freeway;

pub mod columns;
pub(super) mod concrete;
