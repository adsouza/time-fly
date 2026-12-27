//! The axes every control speaks and both flight models read: speed multiples and turning.

use bevy::prelude::*;

/// The cruise throttle's range, in multiples of the fly's height-scaled speed: reverse at 1x at
/// most, forward up to 4x (the old boost).
pub const CRUISE_RANGE: (f32, f32) = (-1.0, 4.0);
/// The climb throttle's range: descend up to 4x (F1's fast descent), climb at 1x at most.
pub const CLIMB_RANGE: (f32, f32) = (-4.0, 1.0);
/// The climb axis's range ([`clamp_axes`]): the throttle's fastest descent both ways. The
/// throttle still climbs at 1x at most; the Unity and Minecraft keys scale vertical speed with
/// altitude ([`timefly_core::flight::speed::vertical_speed_multiple`]).
pub const CLIMB_AXIS_RANGE: (f32, f32) = (CLIMB_RANGE.0, -CLIMB_RANGE.0);
/// The horizontal axes' range ([`clamp_axes`]): up to [`CRUISE_RANGE`]'s top in any direction so
/// boosted strafing and backing work in Unity controls.
pub const HORIZONTAL_AXIS_RANGE: (f32, f32) = (-CRUISE_RANGE.1, CRUISE_RANGE.1);

/// Local movement and turning. The movement carries speed multiples, not directions alone.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct FlightAxes {
    /// See [`super::FlyInput::move_local`]: `x` strafe in [-1, 1], `y` the climb
    /// multiple in [`CLIMB_AXIS_RANGE`], `z` the negated cruise multiple (`-z` forward, so `z` is in
    /// `-CRUISE_RANGE.1..=-CRUISE_RANGE.0`).
    pub move_local: Vec3,
    /// See [`super::FlyInput::turn`].
    pub turn: f32,
    /// The view pitch's rate in [-1, 1] (`↑` / `↓`): `+1` looks up. `gather_intent` turns it
    /// into a vertical look drag of `-pitch` × `flight_input::KEY_PITCH_DEG_PER_S` (dragging down, `+y`,
    /// looks further down), so both worlds' tilt limits apply; the flight models do not read it.
    pub pitch: f32,
}

/// `move_local` limited to the axes' ranges: `x` and `z` to [`HORIZONTAL_AXIS_RANGE`], `y` to
/// [`CLIMB_AXIS_RANGE`].
pub fn clamp_axes(move_local: Vec3) -> Vec3 {
    Vec3::new(
        move_local
            .x
            .clamp(HORIZONTAL_AXIS_RANGE.0, HORIZONTAL_AXIS_RANGE.1),
        move_local.y.clamp(CLIMB_AXIS_RANGE.0, CLIMB_AXIS_RANGE.1),
        move_local
            .z
            .clamp(HORIZONTAL_AXIS_RANGE.0, HORIZONTAL_AXIS_RANGE.1),
    )
}
