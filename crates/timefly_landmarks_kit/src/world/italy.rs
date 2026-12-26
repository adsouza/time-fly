//! Shared Roman/Italian palette constants.

use super::*;

/// Thin Roman brick, and the same worn.
pub const BRICK: Colour = [184, 122, 92];
pub const WORN_BRICK: Colour = [170, 126, 98];
pub const STEEL: Colour = [132, 138, 142];
pub const GRASS: Colour = [128, 142, 82];
/// The floor inside a church.
pub const FLOOR: f32 = 0.62;
/// A wall with no doorway in it, for `Site::room`.
pub const NONE: [f32; 2] = [0., 0.];
