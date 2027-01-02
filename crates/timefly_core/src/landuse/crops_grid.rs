//! Modern global crop share grid baked from FAO CROPGRIDS 2020 (`data/ecology/crops_grid.bin`,
//! `tools/bakers/bake_farmland.py`).
//!
//! Each cell of the 0.5-degree global equirectangular WGS84 grid (720 x 360, north to south,
//! west to east) stores three channel-planar `u8` integer percentages summing to 100 in order
//! `[Wheat, Corn, Rice]`, where `Wheat` sums wheat, barley, oats, rye, triticale, millet, and
//! sorghum. All zeros means unmapped (ocean, non-cropland, or below 5 km^2), so callers fall back
//! to the regional boxes in `data/ecology/crops.json`.
//!
//! Source: Tang et al. (2024), *Scientific Data* 11:413 (`doi:10.1038/s41597-024-03247-7`) and
//! FAO (2025, `doi:10.4060/cd6325en`), CC BY 4.0, pinned in `data/sources.json` under
//! `dataset_snapshots`.

use crate::deep_time::YearCe;
use crate::table_read::{Fault, ReadError, inflated};
use std::sync::OnceLock;

/// Magic header of `data/ecology/crops_grid.bin`.
pub const MAGIC: &[u8; 4] = b"TFCR";
/// Header length in bytes (`magic[4] + cols:u16 + rows:u16 + channels:u8 + flags:u8 + year:u16 + raw_len:u32`).
const HEADER_LEN: usize = 16;
const CHANNELS: usize = 3;
const FLAG_ZSTD: u8 = 1;

/// First calendar year CE at which `crops_grid.bin` governs staple field crops (covering the 1991
/// and Present stops while keeping 1974 and earlier stops on `data/ecology/crops.json`).
pub const MODERN_CROPS_FROM: YearCe = YearCe(1980.0);

/// Integer sum of quantized channel shares for any mapped cell.
pub const SHARE_SUM: u16 = 100;

/// Parsed 0.5-degree crop share grid (`[Wheat, Corn, Rice]` planar percentages).
pub struct CropGrid {
    cols: usize,
    rows: usize,
    year: u16,
    wheat: Vec<u8>,
    corn: Vec<u8>,
    rice: Vec<u8>,
}

impl CropGrid {
    /// Parses a `TFCR` binary blob (raw or zstd-compressed payload).
    pub fn parse(bytes: &[u8]) -> Result<Self, ReadError> {
        if bytes.len() < HEADER_LEN || &bytes[..4] != MAGIC {
            return Err(Fault::Header("TFCR").into());
        }
        let cols = usize::from(u16::from_le_bytes([bytes[4], bytes[5]]));
        let rows = usize::from(u16::from_le_bytes([bytes[6], bytes[7]]));
        let channels = usize::from(bytes[8]);
        let flags = bytes[9];
        let year = u16::from_le_bytes([bytes[10], bytes[11]]);
        let raw_len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
        if cols == 0 || rows == 0 {
            return Err(Fault::rule("crop grid dimensions must be non-zero").into());
        }
        if channels != CHANNELS {
            return Err(Fault::rule("crop grid must have exactly 3 channels").into());
        }
        let plane_len = cols
            .checked_mul(rows)
            .ok_or_else(|| Fault::rule("crop grid plane size overflow"))?;
        let expected = plane_len
            .checked_mul(CHANNELS)
            .ok_or_else(|| Fault::rule("crop grid size overflow"))?;
        if raw_len != expected {
            return Err(Fault::Length {
                found: raw_len,
                expected,
            }
            .into());
        }
        let payload = &bytes[HEADER_LEN..];
        let raw = match flags {
            0 => payload.to_vec(),
            FLAG_ZSTD => inflated(payload)?,
            _ => return Err(Fault::rule("unsupported crop grid flags").into()),
        };
        if raw.len() != expected {
            return Err(Fault::Length {
                found: raw.len(),
                expected,
            }
            .into());
        }
        let wheat = raw[..plane_len].to_vec();
        let corn = raw[plane_len..plane_len * 2].to_vec();
        let rice = raw[plane_len * 2..].to_vec();
        Ok(Self {
            cols,
            rows,
            year,
            wheat,
            corn,
            rice,
        })
    }

    /// Reference year of the baked crop distribution (2020).
    pub fn year(&self) -> u16 {
        self.year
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

    /// Quantized `[wheat, corn, rice]` percentages summing to 100 at `(lat, lon)`, or `None` if
    /// unmapped.
    pub fn shares(&self, lat: f64, lon: f64) -> Option<[u8; 3]> {
        if !lat.is_finite() || !lon.is_finite() {
            return None;
        }
        let (row, col) = self.coords(lat, lon);
        let idx = row * self.cols + col;
        let w = self.wheat[idx];
        let c = self.corn[idx];
        let r = self.rice[idx];
        (u16::from(w) + u16::from(c) + u16::from(r) > 0).then_some([w, c, r])
    }
}

/// The shipped global crop share grid (`data/ecology/crops_grid.bin`), decoded once.
pub fn shipped() -> &'static CropGrid {
    static GRID: OnceLock<CropGrid> = OnceLock::new();
    GRID.get_or_init(|| {
        let bytes = crate::packed::packed_bytes!("ecology/crops_grid.bin");
        CropGrid::parse(bytes).expect("the shipped ecology/crops_grid.bin parses")
    })
}

/// Quantized `[wheat, corn, rice]` percentages at `(lat, lon)` degrees from the shipped grid.
pub fn shares(lat: f64, lon: f64) -> Option<[u8; 3]> {
    shipped().shares(lat, lon)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_raw(cols: u16, rows: u16, year: u16, planes: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEADER_LEN + planes.len());
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&cols.to_le_bytes());
        out.extend_from_slice(&rows.to_le_bytes());
        out.push(CHANNELS as u8);
        out.push(0);
        out.extend_from_slice(&year.to_le_bytes());
        out.extend_from_slice(&(planes.len() as u32).to_le_bytes());
        out.extend_from_slice(planes);
        out
    }

    #[test]
    fn parses_and_validates_tfcr_headers() {
        let raw = encode_raw(2, 2, 2020, &[100, 0, 20, 0, 0, 0, 80, 0, 0, 0, 0, 0]);
        let g = CropGrid::parse(&raw).unwrap();
        assert_eq!(g.year(), 2020);
        assert_eq!(g.shares(45.0, -90.0), Some([100, 0, 0]));
        assert_eq!(g.shares(45.0, 90.0), None);
        assert_eq!(g.shares(-45.0, -90.0), Some([20, 80, 0]));
        assert_eq!(g.shares(f64::NAN, 0.0), None);

        let mut bad_magic = raw.clone();
        bad_magic[0] = b'X';
        assert!(CropGrid::parse(&bad_magic).is_err());

        let mut bad_ch = raw.clone();
        bad_ch[8] = 4;
        assert!(CropGrid::parse(&bad_ch).is_err());

        let mut bad_flags = raw.clone();
        bad_flags[9] = 2;
        assert!(CropGrid::parse(&bad_flags).is_err());

        assert!(CropGrid::parse(&raw[..raw.len() - 1]).is_err());
    }

    #[test]
    fn shipped_crop_grid_distinguishes_major_belts() {
        let g = shipped();
        assert_eq!(g.year(), 2020);
        assert_eq!(g.cols, 720);
        assert_eq!(g.rows, 360);

        let [_, iowa_c, _] = shares(42.0, -93.5).expect("Iowa");
        assert!(iowa_c >= 80, "Iowa corn={iowa_c}");

        let [ks_w, _, _] = shares(38.5, -98.5).expect("Kansas");
        assert!(ks_w >= 60, "Kansas wheat={ks_w}");

        let [_, _, mk_r] = shares(10.0, 105.5).expect("Mekong");
        assert!(mk_r >= 85, "Mekong rice={mk_r}");

        let [pb_w, _, pb_r] = shares(30.5, 75.5).expect("Punjab");
        assert!(pb_w >= 40 && pb_r >= 20, "Punjab w={pb_w} r={pb_r}");

        let [fr_w, _, _] = shares(48.5, 1.5).expect("France");
        assert!(fr_w >= 55, "France wheat={fr_w}");

        assert_eq!(shares(0.0, -140.0), None);
    }
}
