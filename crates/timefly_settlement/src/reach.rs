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
/// How far (m) a street block of town houses keeps its stretches of roof and the range in its
/// yard; past that a pixel is over half a metre, and its rows are drawn whole.
pub const STREET_BLOCK_DETAIL_M: f32 = 1_500.0;
/// The houses and the block boxes crossfade over this band (m), centred on the near range.
pub const CITY_BAND_M: f32 = 100.0;

/// Load survey chunk geometry (`roads`, `freeways`, `buildings`, `surfaces`) ahead of
/// `survey::MESH_RANGE_M` (3,200 m).
pub const CHUNK_LOAD_M: f64 = 3_600.0;
/// Keep loaded survey chunk geometry past `MESH_RANGE_M + CHUNK_M / 2` (3,400 m).
pub const CHUNK_KEEP_M: f64 = 4_400.0;
/// Load street detail pieces ahead of `street_detail::KEEP_M + CHUNK_M` (1,000 m).
pub const STREET_LOAD_M: f64 = 1_200.0;
/// Keep loaded street detail pieces past `street_detail::KEEP_M + CHUNK_M` (1,000 m).
pub const STREET_KEEP_M: f64 = 1_800.0;

/// How much close-range survey geometry a settlement tile builds and retains.
#[derive(
    Copy,
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum TileDetail {
    /// Buildings, roofs, and reservations only; no `survey.chunks`.
    Far,
    /// `survey.chunks` (`roads`, `freeways`, `buildings`, `surfaces`), no `chunk.street`.
    Chunks,
    /// Full detail including `chunk.street`.
    #[default]
    Street,
}

impl TileDetail {
    pub fn chunks(self) -> bool {
        self >= Self::Chunks
    }

    pub fn street(self) -> bool {
        self >= Self::Street
    }
}

/// The detail level wanted for a tile at `distance_m` from the camera.
pub fn wanted_detail(distance_m: f64) -> TileDetail {
    if distance_m <= STREET_LOAD_M {
        TileDetail::Street
    } else if distance_m <= CHUNK_LOAD_M {
        TileDetail::Chunks
    } else {
        TileDetail::Far
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_detail_ordering_and_hysteresis_bounds() {
        assert!(TileDetail::Far < TileDetail::Chunks);
        assert!(TileDetail::Chunks < TileDetail::Street);
        const {
            assert!(STREET_LOAD_M < STREET_KEEP_M);
            assert!(STREET_KEEP_M < CHUNK_LOAD_M);
            assert!(CHUNK_LOAD_M < CHUNK_KEEP_M);
        }

        assert_eq!(wanted_detail(0.0), TileDetail::Street);
        assert_eq!(wanted_detail(STREET_LOAD_M), TileDetail::Street);
        assert_eq!(wanted_detail(STREET_LOAD_M + 1.0), TileDetail::Chunks);
        assert_eq!(wanted_detail(CHUNK_LOAD_M), TileDetail::Chunks);
        assert_eq!(wanted_detail(CHUNK_LOAD_M + 1.0), TileDetail::Far);
        assert_eq!(
            wanted_detail(BUILDING_BLOCK_RANGE_M as f64),
            TileDetail::Far
        );

        assert!(!TileDetail::Far.chunks() && !TileDetail::Far.street());
        assert!(TileDetail::Chunks.chunks() && !TileDetail::Chunks.street());
        assert!(TileDetail::Street.chunks() && TileDetail::Street.street());
    }
}
