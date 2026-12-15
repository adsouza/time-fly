//! Region-world generation (spec §8.3): terrain heights and brush noise for the ground-level view.
//!
//! Pure functions only. Generation is the one place that puts the contexts together: it reads
//! the shared kernel ([`crate::region`]), the era's water ([`crate::hydrology`]), the drawn
//! surface rules ([`crate::terrain`]), land use and vegetation, and writes a
//! [`RegionGrid`](crate::region::grid::RegionGrid).

pub mod generate;
pub mod pass;
pub mod remote;
pub mod run;
#[cfg(test)]
pub(crate) mod testkit;

/// Revision of generation sources, dependencies and shipped data for saved flights.
pub const GENERATION_DIGEST: &str = env!("TIMEFLY_GENERATION_DIGEST");
