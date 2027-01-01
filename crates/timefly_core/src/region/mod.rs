//! The shared kernel of a region world (spec §19): what every context that reads or makes a
//! region agrees on. The region frame and its tangent basis, the generated grid and its byte
//! layouts, the coarse truth sampled from the real data (and the present-day tiles behind it),
//! the detail noise mirrored by `assets/shaders/noise.wesl`, the biome classes, the wind axis,
//! and the dated volcanic landforms.
//!
//! Feature contexts (hydrology, terrain, land use, vegetation, settlements, maritime) read these
//! types; only region generation (the `timefly_worldgen` crate) puts them together. Nothing here imports
//! a feature context, so the dependency rules stay acyclic (`tools/dev/check-architecture.py`).

pub mod bedrock;
pub mod biome;
pub mod clip;
pub mod coarse;
pub mod codec_io;
pub mod falls_ground;
pub mod fine_relief;
pub mod fine_shore;
pub mod frame;
pub mod geyser;
pub mod glaciers;
pub mod grid;
pub mod grid_codec;
pub mod ground_feature;
pub mod ice_shelves;
pub mod land_cover;
pub mod level_ground;
pub mod noise;
pub mod river_joins;
pub mod shore;
pub mod solar_rows;
pub mod strata;
pub mod tidal_rivers;
pub(crate) mod tiled;
pub mod tiles;
pub mod volcano;
pub mod wind;

/// Side of a region's inner field, in metres.
pub const REGION_SIZE_M: f64 = 300_000.0;
/// Samples per side of the inner field.
pub const REGION_RES: u32 = 1025;
/// Side of the outer apron, in metres.
pub const APRON_SIZE_M: f64 = 2_400_000.0;
/// Samples per side of the outer apron.
pub const APRON_RES: u32 = 513;
/// Apron texels inside the inner field's edge over which the inner field fades into the apron.
pub const BLEND_APRON_TEXELS: f64 = 4.0;
