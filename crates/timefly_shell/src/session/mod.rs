//! A flight kept and taken up again: its saved form, shared links and restoration
//! ([`snapshot`]), and the flight to the player's own place ([`own_place`]). It is the top of the
//! state layer, as it reads and places everything the others own.
pub mod own_place;
pub mod snapshot;
