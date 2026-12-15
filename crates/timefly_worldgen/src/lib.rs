//! Region-world generation (spec §8.3): terrain heights and brush noise for the ground-level view.
//!
//! Pure functions only. Generation is the one place that puts the core's contexts together: it
//! reads the shared kernel ([`timefly_core::region`]), the era's water
//! ([`timefly_core::hydrology`]), the drawn surface rules ([`timefly_core::terrain`]), land use
//! and vegetation, and writes a [`RegionGrid`](timefly_core::region::grid::RegionGrid). It is a
//! crate of its own so that an edit here rebuilds none of the core.

pub mod generate;
pub mod pass;
pub mod remote;
pub mod run;

#[cfg(test)]
mod tests;

/// Revision of generation sources, dependencies and shipped data for saved flights.
pub const GENERATION_DIGEST: &str = env!("TIMEFLY_GENERATION_DIGEST");
