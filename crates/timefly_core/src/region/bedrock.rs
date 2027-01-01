//! Global bedrock geology sampled from Macrostrat (`data/terrain/bedrock.bin`,
//! `tools/bakers/bake_bedrock.py`).
//!
//! Each cell of the 0.25-degree global equirectangular WGS84 grid (1440 x 720, north to south,
//! west to east) packs three fields into one byte:
//! - bits `0..=3`: [`Lithology`] (0..=15; 0 = ocean, ice, or no bedrock)
//! - bit  `4`: carbonate flag (primary or secondary limestone/dolostone/chalk/karst, excluding
//!   unconsolidated sediments and pure marble)
//! - bits `5..=7`: dominant stratigraphic [`AgeBand`] (0..=7)
//!
//! Source: Macrostrat (CC BY 4.0) and its seven zoom-3 upstream regional geological map sources
//! (`source_id` 2, 7, 11, 147, 154, 190, 1087), pinned in `data/sources.json` under
//! `tile_snapshots` and attributed in `data/README.md` and `crates/timefly/assets/credits.txt`.

use crate::table_read::{Fault, ReadError, inflated};
use std::sync::OnceLock;

/// Magic header of `data/terrain/bedrock.bin`.
pub const MAGIC: &[u8; 4] = b"TFB1";
/// Header length in bytes (`magic[4] + cols:u16 + rows:u16 + flags:u8 + reserved[3] + raw_len:u32`).
const HEADER_LEN: usize = 16;
const FLAG_ZSTD: u8 = 1;
const CARBONATE_BIT: u8 = 0x10;

/// Broad bedrock lithology classes (bits `0..=3` of each packed cell).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lithology {
    None = 0,
    Unconsolidated = 1,
    Carbonate = 2,
    Sandstone = 3,
    Shale = 4,
    Sedimentary = 5,
    Evaporite = 6,
    MaficVolcanic = 7,
    FelsicVolcanic = 8,
    Volcanic = 9,
    Granitic = 10,
    MaficPlutonic = 11,
    SchistSlate = 12,
    Gneiss = 13,
    QuartziteMarble = 14,
    Metamorphic = 15,
}

impl Lithology {
    /// Decodes a 4-bit lithology code.
    pub const fn from_u8(v: u8) -> Self {
        match v & 0x0F {
            1 => Self::Unconsolidated,
            2 => Self::Carbonate,
            3 => Self::Sandstone,
            4 => Self::Shale,
            5 => Self::Sedimentary,
            6 => Self::Evaporite,
            7 => Self::MaficVolcanic,
            8 => Self::FelsicVolcanic,
            9 => Self::Volcanic,
            10 => Self::Granitic,
            11 => Self::MaficPlutonic,
            12 => Self::SchistSlate,
            13 => Self::Gneiss,
            14 => Self::QuartziteMarble,
            15 => Self::Metamorphic,
            _ => Self::None,
        }
    }

    /// Stable kebab-case identifier used in synthesized strata zone IDs.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Unconsolidated => "unconsolidated",
            Self::Carbonate => "carbonate",
            Self::Sandstone => "sandstone",
            Self::Shale => "shale",
            Self::Sedimentary => "sedimentary",
            Self::Evaporite => "evaporite",
            Self::MaficVolcanic => "mafic-volcanic",
            Self::FelsicVolcanic => "felsic-volcanic",
            Self::Volcanic => "volcanic",
            Self::Granitic => "granitic",
            Self::MaficPlutonic => "mafic-plutonic",
            Self::SchistSlate => "schist-slate",
            Self::Gneiss => "gneiss",
            Self::QuartziteMarble => "quartzite-marble",
            Self::Metamorphic => "metamorphic",
        }
    }

    /// Whether this class represents consolidated rock rather than ocean, ice, or loose drift.
    pub const fn is_consolidated(self) -> bool {
        !matches!(self, Self::None | Self::Unconsolidated)
    }

    /// Whether this class is massive crystalline rock (plutonic, gneiss, or undivided metamorphic).
    pub const fn is_massive(self) -> bool {
        matches!(
            self,
            Self::Granitic | Self::MaficPlutonic | Self::Gneiss | Self::Metamorphic
        )
    }
}

/// Dominant stratigraphic age bands (bits `5..=7` of each packed cell).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AgeBand {
    Unknown = 0,
    Quaternary = 1,
    Cenozoic = 2,
    Cretaceous = 3,
    JurassicTriassic = 4,
    LatePaleozoic = 5,
    EarlyPaleozoic = 6,
    Precambrian = 7,
}

impl AgeBand {
    /// Decodes a 3-bit age band code.
    pub const fn from_u8(v: u8) -> Self {
        match v & 0x07 {
            1 => Self::Quaternary,
            2 => Self::Cenozoic,
            3 => Self::Cretaceous,
            4 => Self::JurassicTriassic,
            5 => Self::LatePaleozoic,
            6 => Self::EarlyPaleozoic,
            7 => Self::Precambrian,
            _ => Self::Unknown,
        }
    }

    /// Stable kebab-case identifier used in synthesized strata zone IDs.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Quaternary => "quaternary",
            Self::Cenozoic => "cenozoic",
            Self::Cretaceous => "cretaceous",
            Self::JurassicTriassic => "jurassic-triassic",
            Self::LatePaleozoic => "late-paleozoic",
            Self::EarlyPaleozoic => "early-paleozoic",
            Self::Precambrian => "precambrian",
        }
    }
}

/// One unpacked cell of the global bedrock grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BedrockCell(u8);

impl BedrockCell {
    /// Wraps a raw packed byte.
    pub const fn from_byte(b: u8) -> Self {
        Self(b)
    }

    /// The primary lithology class (bits `0..=3`).
    pub const fn lithology(self) -> Lithology {
        Lithology::from_u8(self.0)
    }

    /// Whether primary or secondary carbonate/limestone/dolostone/chalk/karst is present.
    pub const fn is_carbonate(self) -> bool {
        (self.0 & CARBONATE_BIT) != 0 || matches!(self.lithology(), Lithology::Carbonate)
    }

    /// The dominant stratigraphic age band (bits `5..=7`).
    pub const fn age(self) -> AgeBand {
        AgeBand::from_u8(self.0 >> 5)
    }

    /// True when no bedrock is mapped (ocean, water, ice sheet, or missing).
    pub const fn is_empty(self) -> bool {
        (self.0 & 0x0F) == 0
    }

    /// True for consolidated bedrock (excludes `None` and `Unconsolidated`).
    pub const fn is_consolidated(self) -> bool {
        self.lithology().is_consolidated()
    }

    /// True for massive crystalline rock (plutonic, gneiss, or undivided metamorphic).
    pub const fn is_massive(self) -> bool {
        self.lithology().is_massive()
    }
}

/// Decoded global equirectangular bedrock grid (north to south, west to east).
pub struct BedrockGrid {
    cols: usize,
    rows: usize,
    cells: Vec<u8>,
}

impl BedrockGrid {
    /// Parses and validates a `TFB1` binary buffer (raw or zstd-compressed payload).
    pub fn parse(bytes: &[u8]) -> Result<Self, ReadError> {
        if bytes.len() < HEADER_LEN {
            return Err(Fault::Truncated { at: HEADER_LEN }.into());
        }
        if &bytes[0..4] != MAGIC {
            return Err(Fault::Header("TFB1").into());
        }
        let cols = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
        let rows = u16::from_le_bytes([bytes[6], bytes[7]]) as usize;
        let flags = bytes[8];
        let raw_len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
        if cols == 0 || rows == 0 {
            return Err(Fault::rule("bedrock grid dimensions must be non-zero").into());
        }
        let expected = cols
            .checked_mul(rows)
            .ok_or_else(|| Fault::rule("bedrock grid size overflow"))?;
        if raw_len != expected {
            return Err(Fault::Length {
                found: raw_len,
                expected,
            }
            .into());
        }
        let payload = &bytes[HEADER_LEN..];
        let cells = match flags {
            0 => payload.to_vec(),
            FLAG_ZSTD => inflated(payload)?,
            _ => return Err(Fault::rule("unsupported bedrock flags").into()),
        };
        if cells.len() != expected {
            return Err(Fault::Length {
                found: cells.len(),
                expected,
            }
            .into());
        }
        Ok(Self { cols, rows, cells })
    }

    fn coords(&self, lat: f64, lon: f64) -> (usize, usize) {
        let lon_w = (lon + 180.0).rem_euclid(360.0) - 180.0;
        let lat_c = lat.clamp(-90.0, 90.0);
        let col = (((lon_w + 180.0) / 360.0) * self.cols as f64)
            .floor()
            .clamp(0.0, (self.cols - 1) as f64) as usize;
        let row = (((90.0 - lat_c) / 180.0) * self.rows as f64)
            .floor()
            .clamp(0.0, (self.rows - 1) as f64) as usize;
        (row, col)
    }

    fn at_rc(&self, row: usize, col: usize) -> Option<BedrockCell> {
        let c = BedrockCell::from_byte(self.cells[row * self.cols + col]);
        (!c.is_empty()).then_some(c)
    }

    /// The mapped bedrock cell at `(lat, lon)` degrees, or `None` over ocean, ice, or missing data.
    pub fn cell(&self, lat: f64, lon: f64) -> Option<BedrockCell> {
        let (row, col) = self.coords(lat, lon);
        self.at_rc(row, col)
    }

    /// Like [`Self::cell`], falling back to the 4 cardinal 1-cell neighbours (preferring
    /// consolidated bedrock over unconsolidated sediment) when the exact cell is empty.
    pub fn cell_or_near(&self, lat: f64, lon: f64) -> Option<BedrockCell> {
        let (row, col) = self.coords(lat, lon);
        if let Some(c) = self.at_rc(row, col) {
            return Some(c);
        }
        let mut fallback = None;
        let north = row.saturating_sub(1);
        let south = (row + 1).min(self.rows - 1);
        let west = (col + self.cols - 1) % self.cols;
        let east = (col + 1) % self.cols;
        for (nr, nc) in [(north, col), (south, col), (row, west), (row, east)] {
            if let Some(c) = self.at_rc(nr, nc) {
                if c.is_consolidated() {
                    return Some(c);
                }
                fallback = fallback.or(Some(c));
            }
        }
        fallback
    }
}

/// The shipped global bedrock grid (`data/terrain/bedrock.bin`), decoded once.
pub fn shipped() -> &'static BedrockGrid {
    static GRID: OnceLock<BedrockGrid> = OnceLock::new();
    GRID.get_or_init(|| {
        let bytes = crate::packed::packed_bytes!("terrain/bedrock.bin");
        BedrockGrid::parse(bytes).expect("the shipped terrain/bedrock.bin parses")
    })
}

/// The shipped bedrock cell at `(lat, lon)` degrees, or `None` if empty.
pub fn at(lat: f64, lon: f64) -> Option<BedrockCell> {
    shipped().cell(lat, lon)
}

/// The shipped bedrock cell at `(lat, lon)` degrees or its nearest cardinal neighbour.
pub fn at_or_near(lat: f64, lon: f64) -> Option<BedrockCell> {
    shipped().cell_or_near(lat, lon)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(cols: u16, rows: u16, cells: &[u8], zstd: bool) -> Vec<u8> {
        let mut out = Vec::from(*MAGIC);
        out.extend_from_slice(&cols.to_le_bytes());
        out.extend_from_slice(&rows.to_le_bytes());
        out.push(if zstd { FLAG_ZSTD } else { 0 });
        out.extend_from_slice(&[0, 0, 0]);
        out.extend_from_slice(&(cells.len() as u32).to_le_bytes());
        if zstd {
            out.extend_from_slice(&ruzstd::encoding::compress_to_vec(
                cells,
                ruzstd::encoding::CompressionLevel::Fastest,
            ));
        } else {
            out.extend_from_slice(cells);
        }
        out
    }

    #[test]
    fn rejects_malformed_headers_and_payloads() {
        assert!(BedrockGrid::parse(b"TFB1").is_err());
        let mut bad_magic = encode(2, 2, &[0, 0, 0, 0], false);
        bad_magic[0] = b'X';
        assert!(BedrockGrid::parse(&bad_magic).is_err());
        let mut bad_flags = encode(2, 2, &[0, 0, 0, 0], false);
        bad_flags[8] = 9;
        assert!(BedrockGrid::parse(&bad_flags).is_err());
        let mut bad_len = encode(2, 2, &[0, 0, 0, 0], false);
        bad_len.pop();
        assert!(BedrockGrid::parse(&bad_len).is_err());
        let mut bad_zstd = encode(2, 2, &[0, 0, 0, 0], true);
        bad_zstd.truncate(HEADER_LEN + 2);
        assert!(BedrockGrid::parse(&bad_zstd).is_err());
    }

    #[test]
    fn roundtrips_raw_and_zstd_and_wraps_coordinates() {
        // 4 cols (90 deg wide), 2 rows (90 deg tall).
        let mut cells = vec![0u8; 8];
        let carb =
            (Lithology::Carbonate as u8) | CARBONATE_BIT | ((AgeBand::JurassicTriassic as u8) << 5);
        let sand = (Lithology::Sandstone as u8) | ((AgeBand::LatePaleozoic as u8) << 5);
        cells[0] = carb; // row 0 (north), col 0 (-180..-90)
        cells[4 + 2] = sand; // row 1 (south), col 2 (0..90)
        for zstd in [false, true] {
            let g = BedrockGrid::parse(&encode(4, 2, &cells, zstd)).unwrap();
            let c0 = g.cell(45.0, -170.0).unwrap();
            assert_eq!(c0.lithology(), Lithology::Carbonate);
            assert!(c0.is_carbonate());
            assert_eq!(c0.age(), AgeBand::JurassicTriassic);
            // Longitude wraps across the antimeridian.
            assert_eq!(g.cell(45.0, 190.0), Some(c0));
            // Empty cell (row 0, col 3) falls back east across the antimeridian to (row 0, col 0).
            assert_eq!(g.cell(45.0, 170.0), None);
            assert_eq!(g.cell_or_near(45.0, 170.0), Some(c0));
            let c1 = g.cell(-90.0, 45.0).unwrap();
            assert_eq!(c1.lithology(), Lithology::Sandstone);
            assert!(!c1.is_carbonate());
            assert_eq!(c1.age(), AgeBand::LatePaleozoic);
        }
    }

    #[test]
    fn shipped_grid_matches_iconic_geology() {
        assert_eq!(at(0.0, -140.0), None, "open Pacific should be empty");
        assert_eq!(at(43.0, 5.0), None, "open Mediterranean should be empty");
        assert_eq!(at(72.0, -40.0), None, "Greenland ice sheet should be empty");

        let dolomites = at(46.54, 11.83).expect("Dolomites mapped");
        assert!(dolomites.is_carbonate(), "Dolomites: {dolomites:?}");

        let verdon = at(43.78, 6.36).expect("Verdon mapped");
        assert!(verdon.is_carbonate(), "Verdon: {verdon:?}");

        let iceland = at(64.9, -18.5).expect("Iceland mapped");
        assert_eq!(iceland.lithology(), Lithology::MaficVolcanic, "{iceland:?}");

        let deccan = at(19.5, 75.5).expect("Deccan mapped");
        assert_eq!(deccan.lithology(), Lithology::MaficVolcanic, "{deccan:?}");

        let shield = at(54.0, -78.0).expect("Canadian Shield mapped");
        assert_eq!(shield.age(), AgeBand::Precambrian, "{shield:?}");
        assert!(shield.is_consolidated(), "{shield:?}");

        let swiss_alps = at(46.50, 8.00).expect("Swiss Alps mapped without sliver holes");
        assert!(swiss_alps.is_consolidated(), "Swiss Alps: {swiss_alps:?}");
        let mont_blanc = at(45.83, 6.86).expect("Mont Blanc mapped without sliver holes");
        assert!(mont_blanc.is_consolidated(), "Mont Blanc: {mont_blanc:?}");
    }
}
