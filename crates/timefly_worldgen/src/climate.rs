//! Pure parsing for the shipped climate table and the Beyer et al. 2020 climate manifest
//! (`data/climate/manifest.json`), shared by the Bevy shell and the offline river-baking tools.

use std::collections::HashMap;
use std::fmt;

use serde::Deserialize;
use timefly_core::deep_time::YearsBp;
use timefly_core::hydrology::climate::{
    BIOME_ORDER, CLIMATE_GRID_COLS, CLIMATE_GRID_ROWS, Climate, ClimateTable, climate_bracket,
};

/// The climate manifest, relative to the asset root.
pub const CLIMATE_MANIFEST_PATH: &str = "data/climate/manifest.json";
/// The climate manifest version this build reads.
pub const CLIMATE_MANIFEST_VERSION: u32 = 1;
/// The owner's climate table, compiled in (Task 11's Python and `timefly_core`'s tests read the
/// same file).
pub const CLIMATE_TABLE_JSON: &str = include_str!("../../../data/hydrology/climate_table.json");

#[derive(Deserialize)]
struct TableFile {
    pet_mm: Vec<(f32, f32)>,
    lake_evaporation_mm: Vec<(f32, f32)>,
    turc_pike_n: f32,
    tropical_turc_pike_n: Option<f32>,
    floodplain_width_channels: f32,
    ice_melt_runoff_mm: f32,
    biome_climate: HashMap<String, (f32, f32)>,
}

#[derive(Debug)]
pub enum ClimateTableError {
    Json(serde_json::Error),
    MissingBiome(String),
    Breakpoints(&'static str),
    FloodplainWidth,
    Exponent(&'static str),
}

impl fmt::Display for ClimateTableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClimateTableError::Json(e) => write!(f, "invalid climate table: {e}"),
            ClimateTableError::MissingBiome(name) => write!(f, "no biome_climate row for {name}"),
            ClimateTableError::Breakpoints(key) => {
                write!(f, "{key} is not an ascending breakpoint list")
            }
            ClimateTableError::FloodplainWidth => {
                f.write_str("floodplain_width_channels must be finite and nonnegative")
            }
            ClimateTableError::Exponent(key) => write!(f, "{key} must be finite and positive"),
        }
    }
}

impl std::error::Error for ClimateTableError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ClimateTableError::Json(e) => Some(e),
            ClimateTableError::MissingBiome(_)
            | ClimateTableError::Breakpoints(_)
            | ClimateTableError::FloodplainWidth
            | ClimateTableError::Exponent(_) => None,
        }
    }
}

impl From<serde_json::Error> for ClimateTableError {
    fn from(err: serde_json::Error) -> Self {
        ClimateTableError::Json(err)
    }
}

/// Parses a climate table: breakpoint lists of `[°C, mm/yr]`, the Turc-Pike exponent, the ice
/// melt runoff and `biome_climate` rows of `[precipitation mm/yr, temperature °C]` keyed by the
/// [`BIOME_ORDER`] names.
pub fn parse_climate_table(json: &str) -> Result<ClimateTable, ClimateTableError> {
    let file: TableFile = serde_json::from_str(json)?;
    let mut biome_climate = [Climate {
        precip_mm: 0.0,
        temp_c: 0.0,
    }; 12];
    for (k, biome) in BIOME_ORDER.iter().enumerate() {
        let name = format!("{biome:?}");
        let &(precip_mm, temp_c) = file
            .biome_climate
            .get(&name)
            .ok_or(ClimateTableError::MissingBiome(name))?;
        biome_climate[k] = Climate { precip_mm, temp_c };
    }
    for (key, points) in [
        ("pet_mm", &file.pet_mm),
        ("lake_evaporation_mm", &file.lake_evaporation_mm),
    ] {
        if points.is_empty() || points.windows(2).any(|w| w[0].0 >= w[1].0) {
            return Err(ClimateTableError::Breakpoints(key));
        }
    }
    if !file.floodplain_width_channels.is_finite() || file.floodplain_width_channels < 0.0 {
        return Err(ClimateTableError::FloodplainWidth);
    }
    if !(file.turc_pike_n.is_finite() && file.turc_pike_n > 0.0) {
        return Err(ClimateTableError::Exponent("turc_pike_n"));
    }
    let tropical_n = file.tropical_turc_pike_n.unwrap_or(file.turc_pike_n);
    if !(tropical_n.is_finite() && tropical_n > 0.0) {
        return Err(ClimateTableError::Exponent("tropical_turc_pike_n"));
    }
    Ok(ClimateTable {
        pet_mm: file.pet_mm,
        lake_evaporation_mm: file.lake_evaporation_mm,
        turc_pike_n: file.turc_pike_n,
        tropical_turc_pike_n: tropical_n,
        floodplain_width_channels: file.floodplain_width_channels,
        ice_melt_runoff_mm: file.ice_melt_runoff_mm,
        biome_climate,
    })
}

/// The shipped climate table. Its test guarantees it parses.
pub fn climate_table() -> ClimateTable {
    parse_climate_table(CLIMATE_TABLE_JSON).expect("the shipped climate table parses")
}

/// One baked age's grid in the manifest.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ClimateFileEntry {
    pub age_ka: f64,
    /// The file name inside `data/climate/`.
    pub file: String,
    pub bytes: u64,
    pub sha256: String,
}

impl ClimateFileEntry {
    /// The grid's asset path.
    pub fn path(&self) -> String {
        format!("data/climate/{}", self.file)
    }
}

/// The parsed `data/climate/manifest.json`: the baked ages (ka, ascending) and their files.
#[derive(Clone, Debug, PartialEq)]
pub struct ClimateManifestData {
    pub manifest_sha256: String,
    pub ages_ka: Vec<f64>,
    pub files: Vec<ClimateFileEntry>,
}

#[derive(Deserialize)]
struct ManifestFile {
    version: u32,
    grid: GridShape,
    ages_ka: Vec<f64>,
    files: Vec<ClimateFileEntry>,
}

#[derive(Deserialize)]
struct GridShape {
    rows: u32,
    cols: u32,
}

/// Why the climate manifest could not be used.
#[derive(Debug)]
pub enum ClimateManifestError {
    Decode(serde_json::Error),
    Version(u32),
    Shape(u32, u32),
    Ages,
    FileAges,
    Filename(String),
}

impl fmt::Display for ClimateManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClimateManifestError::Decode(e) => write!(f, "invalid climate manifest: {e}"),
            ClimateManifestError::Version(v) => write!(
                f,
                "climate manifest version {v} is not supported (expected {CLIMATE_MANIFEST_VERSION})"
            ),
            ClimateManifestError::Shape(rows, cols) => write!(
                f,
                "a {rows} x {cols} climate grid is not supported (expected {CLIMATE_GRID_ROWS} x {CLIMATE_GRID_COLS})"
            ),
            ClimateManifestError::Ages => {
                f.write_str("the climate ages are not finite and ascending")
            }
            ClimateManifestError::FileAges => {
                f.write_str("the climate files do not match the ages")
            }
            ClimateManifestError::Filename(name) => write!(f, "{name:?} is not a plain file name"),
        }
    }
}

impl std::error::Error for ClimateManifestError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ClimateManifestError::Decode(e) => Some(e),
            ClimateManifestError::Version(_)
            | ClimateManifestError::Shape(_, _)
            | ClimateManifestError::Ages
            | ClimateManifestError::FileAges
            | ClimateManifestError::Filename(_) => None,
        }
    }
}

impl From<serde_json::Error> for ClimateManifestError {
    fn from(err: serde_json::Error) -> Self {
        ClimateManifestError::Decode(err)
    }
}

impl ClimateManifestData {
    /// Parses and checks a manifest: version [`CLIMATE_MANIFEST_VERSION`], the 1° grid, ages
    /// finite and strictly ascending, one plain file name per age.
    pub fn parse(bytes: &[u8]) -> Result<ClimateManifestData, ClimateManifestError> {
        let file: ManifestFile = serde_json::from_slice(bytes)?;
        if file.version != CLIMATE_MANIFEST_VERSION {
            return Err(ClimateManifestError::Version(file.version));
        }
        if (file.grid.rows, file.grid.cols) != (CLIMATE_GRID_ROWS, CLIMATE_GRID_COLS) {
            return Err(ClimateManifestError::Shape(file.grid.rows, file.grid.cols));
        }
        let ascending = file.ages_ka.windows(2).all(|w| w[0] < w[1]);
        if file.ages_ka.is_empty() || !ascending || file.ages_ka.iter().any(|a| !a.is_finite()) {
            return Err(ClimateManifestError::Ages);
        }
        let matches = file.files.len() == file.ages_ka.len()
            && file
                .files
                .iter()
                .zip(&file.ages_ka)
                .all(|(f, &a)| f.age_ka == a);
        if !matches {
            return Err(ClimateManifestError::FileAges);
        }
        if let Some(f) = file
            .files
            .iter()
            .find(|f| f.file.is_empty() || f.file.contains(['/', '\\']) || f.file.starts_with('.'))
        {
            return Err(ClimateManifestError::Filename(f.file.clone()));
        }
        Ok(ClimateManifestData {
            manifest_sha256: timefly_core::sha256::sha256_hex(bytes),
            ages_ka: file.ages_ka,
            files: file.files,
        })
    }

    /// The files around `age` and the older one's weight, or `None` past the baked range
    /// ([`climate_bracket`]), where the zonal rule applies.
    pub fn bracket(&self, age: YearsBp) -> Option<([&ClimateFileEntry; 2], f64)> {
        let (younger, older, w) = climate_bracket(&self.ages_ka, age)?;
        Some(([&self.files[younger], &self.files[older]], w))
    }

    /// The present-day (0 ka) file, if the manifest holds one: past passes anchor their closed
    /// basins to today's lake map under it.
    pub fn today(&self) -> Option<&ClimateFileEntry> {
        (self.ages_ka.first() == Some(&0.0)).then(|| &self.files[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bad_climate_tables_error_names_what_is_wrong() {
        let json = parse_climate_table("{").unwrap_err();
        assert!(matches!(json, ClimateTableError::Json(_)), "{json:?}");
        for (error, names) in [
            (json, "invalid climate table: "),
            (ClimateTableError::MissingBiome("Alpine".into()), "Alpine"),
            (ClimateTableError::Breakpoints("pet_mm"), "pet_mm"),
            (
                ClimateTableError::FloodplainWidth,
                "floodplain_width_channels",
            ),
            (ClimateTableError::Exponent("turc_pike_n"), "turc_pike_n"),
        ] {
            let told = error.to_string();
            assert!(told.contains(names), "{told:?}");
        }
    }
}
