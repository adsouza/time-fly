//! How far settlements reach and draw: the settlement tile grid and a site's reach, the draw
//! tiers' ranges and bands, and the surveyed shore's step. The shell's `scene` re-exports the
//! ones the railways and the ships share.

/// A settlement tile's side (m).
pub const SETTLEMENT_TILE_M: f64 = 4_000.0;

/// A site's buildings and paths stay within this far (m) of its centre: a plant tile waits for
/// every settlement tile within this of it.
pub const SITE_REACH_M: f64 = 2_000.0;

/// Buildings draw as blocks out to this distance (m; plan constants).
pub const BUILDING_BLOCK_RANGE_M: f32 = 12_000.0;

/// Surveyed land ends this far (m) below a deck at the last wet triangle, allowing for
/// water.wesl's distance-dependent depth bias in aerial views.
pub const SHORE_HEIGHT_M: f32 = 2.;

/// Buildings draw their full form within this distance (m; plan constants).
pub const BUILDING_FULL_RANGE_M: f32 = 600.0;
/// The full and block tiers crossfade over this band (m), centred on the full range.
pub const TIER_BAND_M: f32 = 40.0;
/// A city district's houses give way to its street blocks' boxes here (m; city fabric, the
/// middle band): the houses draw inside it, the boxes beyond, out to the block range. At 1.5 km
/// London's 1776 houses alone (about 2,800 a km²) filled the 20,000-building cap.
pub const CITY_NEAR_RANGE_M: f32 = 1_000.0;
/// The houses and the block boxes crossfade over this band (m), centred on the near range.
pub const CITY_BAND_M: f32 = 100.0;
