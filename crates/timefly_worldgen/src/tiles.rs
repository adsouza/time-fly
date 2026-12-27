//! Pure parsing for the present-day tile manifest (`data/tiles/manifest.json`), shared by the
//! Bevy shell and the offline river-baking tools.

use std::collections::HashMap;
use std::fmt;

use serde::Deserialize;
use timefly_core::region::tiles::{TILE_COLS, TILE_DEG, TILE_ROWS, TILE_SAMPLES};

/// The tile manifest, relative to the asset root.
pub const TILE_MANIFEST_PATH: &str = "data/tiles/manifest.json";
/// The global overview grid (ruling R7), relative to the asset root.
pub const OVERVIEW_PATH: &str = "data/tiles/overview.tfgrid";
pub const TILE_MANIFEST_VERSION: u32 = 2;

/// The asset path of tile `(row, col)`.
pub fn tile_path(row: u8, col: u8) -> String {
    format!("data/tiles/r{row:02}c{col:02}.tfgrid")
}

/// Resolve a standard tile asset path in the given tile generation directory.
pub fn payload_path_for(generation: Option<&str>, standard: &str) -> String {
    match generation {
        Some(id) => format!(
            "data/tiles/{id}/{}",
            standard.rsplit('/').next().unwrap_or(standard)
        ),
        None => standard.to_owned(),
    }
}

/// A file's manifest entry.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct TileFileEntry {
    pub bytes: u64,
    pub sha256: String,
}

/// The parsed `data/tiles/manifest.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct TileManifestData {
    pub manifest_sha256: String,
    pub generation: Option<String>,
    pub overview: Option<TileFileEntry>,
    pub tiles: HashMap<(u8, u8), TileFileEntry>,
}

#[derive(Deserialize)]
struct ManifestFile {
    generation: Option<String>,
    version: u32,
    tile_deg: f64,
    samples: u32,
    #[serde(default)]
    overview: Option<TileFileEntry>,
    tiles: Vec<TileFile>,
}

#[derive(Deserialize)]
struct TileFile {
    row: u8,
    col: u8,
    #[serde(flatten)]
    entry: TileFileEntry,
}

/// Why the tile manifest could not be used.
#[derive(Clone, Debug, PartialEq)]
pub enum TileManifestError {
    Io(String),
    Json(String),
    Version(u32),
    InvalidGeneration,
    Layout { tile_deg: f64, samples: u32 },
    BadTile { row: u8, col: u8 },
}

impl fmt::Display for TileManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TileManifestError::Io(e) => write!(f, "could not read: {e}"),
            TileManifestError::Json(e) => write!(f, "invalid tile manifest: {e}"),
            TileManifestError::InvalidGeneration => write!(f, "invalid tile generation digest"),
            TileManifestError::Version(v) => write!(
                f,
                "tile manifest version {v} is not supported (supported versions: 1 and {TILE_MANIFEST_VERSION})"
            ),
            TileManifestError::Layout { tile_deg, samples } => write!(
                f,
                "tiles of {tile_deg}° with {samples} samples are not supported \
                 (expected {TILE_DEG}° with {TILE_SAMPLES})"
            ),
            TileManifestError::BadTile { row, col } => {
                write!(f, "tile r{row:02}c{col:02} is outside the tile map")
            }
        }
    }
}

impl std::error::Error for TileManifestError {}

impl TileManifestData {
    /// Resolve a standard tile asset path in the generation selected by this manifest.
    pub fn payload_path(&self, standard: &str) -> String {
        payload_path_for(self.generation.as_deref(), standard)
    }

    /// Parses and checks a manifest.
    pub fn parse(bytes: &[u8]) -> Result<TileManifestData, TileManifestError> {
        let file: ManifestFile =
            serde_json::from_slice(bytes).map_err(|e| TileManifestError::Json(e.to_string()))?;
        if !matches!(file.version, 1 | TILE_MANIFEST_VERSION) {
            return Err(TileManifestError::Version(file.version));
        }
        match (file.version, file.generation.as_deref()) {
            (1, None) => {}
            (TILE_MANIFEST_VERSION, Some(id))
                if id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()) => {}
            _ => return Err(TileManifestError::InvalidGeneration),
        }
        if file.tile_deg != TILE_DEG || file.samples != TILE_SAMPLES {
            return Err(TileManifestError::Layout {
                tile_deg: file.tile_deg,
                samples: file.samples,
            });
        }
        let mut tiles = HashMap::with_capacity(file.tiles.len());
        for t in file.tiles {
            if t.row >= TILE_ROWS || t.col >= TILE_COLS {
                return Err(TileManifestError::BadTile {
                    row: t.row,
                    col: t.col,
                });
            }
            tiles.insert((t.row, t.col), t.entry);
        }
        Ok(TileManifestData {
            manifest_sha256: timefly_core::sha256::sha256_hex(bytes),
            generation: file.generation,
            overview: file.overview,
            tiles,
        })
    }
}
