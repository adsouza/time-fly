//! The insides of people's homes, for the fly to enter by an open window and leave by any other.
//!
//! [`plan`] finds a building's rooms and which of its windows stand open, from its form
//! ([`shell`]) or its mapped outline ([`footprint`]), the windows its walls are painted with ([`facade`]) and the stock of room layouts
//! ([`layout`]); [`style`] and [`stock`] furnish them for their place and year ([`furnish`]); and
//! [`cut`] opens the windows in the building's own mesh; and [`build`] makes it all: the lit
//! meshes ([`rooms`], [`light`]) and what the fly meets there ([`solids`]). [`saloon`] is the one
//! place of business among them.

pub mod broadcast;
pub mod build;
mod crafts;
pub mod cut;
pub mod facade;
pub mod flames;
pub mod footprint;
pub mod furnish;
mod goods;
pub mod jokes;
pub mod layout;
pub mod light;
pub mod market;
mod parts;
mod pastimes;
pub mod patch;
mod pear;
pub mod people;
pub mod plan;
pub mod rooms;
pub mod saloon;
mod services;
pub mod shell;
pub mod shop;
pub mod solids;
pub mod stock;
pub mod style;
pub mod texture;
mod tilework;

#[cfg(test)]
mod build_tests;
