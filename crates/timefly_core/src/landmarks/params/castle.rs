//! What a generic castle, fortress, palace or ruin from Castles of the World is given
//! ([`castles`](crate::landmarks::castles)).
use serde::Deserialize;

/// A generic fortification, residence or ruined site drawn from a compact row.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CastleFort {
    pub style: CastleStyle,
    pub masonry: CastleMasonry,
    /// Footprint `[length, width]` (m).
    pub size_m: [f32; 2],
    /// Deterministic variation seed from the entry's ID.
    pub seed: u32,
}

/// Which silhouette to draw, matching Castles of the World's four categories.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CastleStyle {
    /// Curtain wall, corner towers, gatehouse and central keep.
    Castle,
    /// Low battered bastion walls and central citadel barracks.
    Fortress,
    /// Residential wings around a court under hipped roofs, without battlements.
    Palace,
    /// Broken variable-height stone walls, partial tower stub and fallen blocks.
    Ruin,
}

impl CastleStyle {
    pub const ALL: [Self; 4] = [Self::Castle, Self::Fortress, Self::Palace, Self::Ruin];

    pub fn name(self) -> &'static str {
        match self {
            Self::Castle => "castle",
            Self::Fortress => "fortress",
            Self::Palace => "palace",
            Self::Ruin => "ruin",
        }
    }
}

/// Broad regional wall and roof palette.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CastleMasonry {
    /// Grey dressed stone under slate roofs.
    Grey,
    /// Pale limestone or stucco under terracotta tile roofs.
    Pale,
    /// Red brick under dark clay tiles (northern European plain).
    Brick,
    /// Warm sandstone or mud-brick plaster (arid latitudes).
    Sandstone,
    /// White plaster over stone base with dark sweeping tiled roofs (East Asia).
    Timber,
}

impl CastleMasonry {
    pub const ALL: [Self; 5] = [
        Self::Grey,
        Self::Pale,
        Self::Brick,
        Self::Sandstone,
        Self::Timber,
    ];
}
