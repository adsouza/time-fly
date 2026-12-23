//! What the fly has seen: every kind of thing there is to find ([`Find`], [`kinds`]), when a
//! thing in view counts as seen ([`watch`]), and the saved record of each sighting with the
//! tally made from it ([`journal`]).
//!
//! A sighting is one encounter with one kind: a herd of zebra is one, and seeing zebra again
//! after a minute without any is another. Animals, vehicles on the move and natural phenomena
//! count when they are close enough to recognise; a landmark counts as visited when the fly is
//! at it, and the visit also says whether the fly went inside.
//!
//! The kinds come from the game's own tables (the fauna, the vessels, the fleet, the rolling
//! stock, the landmarks), so a new one joins the tally by itself.

pub mod journal;
pub mod kinds;
pub mod watch;

pub use journal::{Sighting, Tally};
pub use kinds::{Chapter, Find, Kind, Section, kinds, natural_landmarks};
