//! The order of a frame's flight systems. Navigation, both flights and whatever runs between
//! them name each other's sets here, so none has to import another to be ordered.

#[cfg(doc)]
use super::flight::{FlyState, GlobeFlightState};
use bevy::prelude::*;

/// The navigation systems; the fly camera and the terrain scene order themselves after them.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NavigationSystems;

/// The fly camera's systems: [`FlySystems::Step`] turns input into [`FlyState`] while flying;
/// [`FlySystems::Apply`] moves the region camera to it. A scripted driver writes [`FlyState`]
/// after `Step` and before `Apply`.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlySystems {
    Step,
    Apply,
}

/// What finds out how the vehicle the fly is in has moved
/// ([`FlyCarry`](super::flight::FlyCarry)): between [`FlySystems::Step`] and
/// [`FlySystems::Apply`], so that the fly's own motion is over and the camera comes along.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CarrySystems;

/// Globe flight's systems: [`GlobeFlightSystems::Step`] turns input into
/// [`GlobeFlightState`] on the globe; [`GlobeFlightSystems::Apply`] moves the globe camera and
/// writes the fly's pose. Anything else that writes the state (region navigation, the region
/// bench) runs before `Apply`.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GlobeFlightSystems {
    Step,
    Apply,
}
