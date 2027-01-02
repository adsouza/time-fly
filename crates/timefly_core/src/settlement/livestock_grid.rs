//! Modern global livestock share grid baked from ESSD AGLW 1961-2021
//! (`data/ecology/livestock_grid.bin`, `tools/bakers/bake_farmland.py`), calibrated against FAO GLW4.
//!
//! Each epoch of the 0.5-degree global equirectangular WGS84 grid (720 x 360, north to south,
//! west to east) stores seven channel-planar `u8` TLU-weighted percentages summing to 100 in order
//! `[Cattle, Buffalo, Horse, Sheep, Goat, Pig, Chicken]`. All zeros means unmapped (ocean or
//! below 0.05 LU/km^2), so callers fall back to `data/ecology/livestock.json`.
//!
//! Source: Du et al. (2025), *Earth System Science Data* 17:5543-5556
//! (`doi:10.5194/essd-17-5543-2025`, Zenodo `doi:10.5281/zenodo.17128483`), CC BY 4.0, pinned in
//! `data/sources.json` under `dataset_snapshots`.

use crate::deep_time::{YearCe, YearsBp};
use crate::table_read::{Fault, ReadError, inflated};
use std::sync::OnceLock;

/// Magic header of `data/ecology/livestock_grid.bin`.
pub const MAGIC: &[u8; 4] = b"TFLV";
const HEADER_PREFIX_LEN: usize = 16;
const FLAG_ZSTD: u8 = 1;

/// Number of livestock channels stored in each epoch.
pub const CHANNELS: usize = 7;
pub const CH_CATTLE: usize = 0;
pub const CH_BUFFALO: usize = 1;
pub const CH_HORSE: usize = 2;
pub const CH_SHEEP: usize = 3;
pub const CH_GOAT: usize = 4;
pub const CH_PIG: usize = 5;
pub const CH_CHICKEN: usize = 6;

/// First calendar year CE covered by the AGLW series (earlier stops use `livestock.json`).
pub const MODERN_LIVESTOCK_FROM: YearCe = YearCe(1961.0);

/// Parsed multi-epoch 0.5-degree livestock share grid.
pub struct LivestockGrid {
    cols: usize,
    rows: usize,
    years: Vec<u16>,
    data: Vec<u8>,
}

impl LivestockGrid {
    /// Parses a `TFLV` binary blob (raw or zstd-compressed payload).
    pub fn parse(bytes: &[u8]) -> Result<Self, ReadError> {
        if bytes.len() < HEADER_PREFIX_LEN || &bytes[..4] != MAGIC {
            return Err(Fault::Header("TFLV").into());
        }
        let cols = usize::from(u16::from_le_bytes([bytes[4], bytes[5]]));
        let rows = usize::from(u16::from_le_bytes([bytes[6], bytes[7]]));
        let channels = usize::from(bytes[8]);
        let epochs = usize::from(bytes[9]);
        let flags = bytes[10];
        let reserved = bytes[11];
        let raw_len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
        if cols == 0 || rows == 0 || epochs == 0 {
            return Err(Fault::rule("livestock grid dimensions must be non-zero").into());
        }
        if channels != CHANNELS || reserved != 0 {
            return Err(
                Fault::rule("invalid livestock grid channel count or reserved byte").into(),
            );
        }
        let header_len = HEADER_PREFIX_LEN + epochs * 2;
        if bytes.len() < header_len {
            return Err(Fault::Truncated { at: header_len }.into());
        }
        let mut years = Vec::with_capacity(epochs);
        for chunk in bytes[HEADER_PREFIX_LEN..header_len].as_chunks::<2>().0 {
            let y = u16::from_le_bytes(*chunk);
            if years.last().is_some_and(|&prev| y <= prev) {
                return Err(Fault::Order("livestock grid epoch years").into());
            }
            years.push(y);
        }
        let expected = cols
            .checked_mul(rows)
            .and_then(|n| n.checked_mul(CHANNELS))
            .and_then(|n| n.checked_mul(epochs))
            .ok_or_else(|| Fault::rule("livestock grid size overflow"))?;
        if raw_len != expected {
            return Err(Fault::Length {
                found: raw_len,
                expected,
            }
            .into());
        }
        let payload = &bytes[header_len..];
        let data = match flags {
            0 => payload.to_vec(),
            FLAG_ZSTD => inflated(payload)?,
            _ => return Err(Fault::rule("unsupported livestock grid flags").into()),
        };
        if data.len() != expected {
            return Err(Fault::Length {
                found: data.len(),
                expected,
            }
            .into());
        }
        Ok(Self {
            cols,
            rows,
            years,
            data,
        })
    }

    /// Epoch years encoded in the grid, strictly ascending.
    pub fn years(&self) -> &[u16] {
        &self.years
    }

    /// Nearest epoch index for `year`, or `None` before [`MODERN_LIVESTOCK_FROM`].
    /// Ties break toward the newer epoch.
    pub fn epoch_for(&self, year: YearCe) -> Option<usize> {
        if year < MODERN_LIVESTOCK_FROM || !year.0.is_finite() {
            return None;
        }
        let mut best = 0;
        let mut best_dist = (year.0 - f64::from(self.years[0])).abs();
        for (idx, &y) in self.years.iter().enumerate().skip(1) {
            let dist = (year.0 - f64::from(y)).abs();
            if dist <= best_dist {
                best = idx;
                best_dist = dist;
            }
        }
        Some(best)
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

    /// Quantized `[Cattle, Buffalo, Horse, Sheep, Goat, Pig, Chicken]` shares summing to 100 at
    /// `(lat, lon)` and `age`, or `None` before 1961 CE or in an unmapped cell.
    pub fn shares(&self, lat: f64, lon: f64, age: YearsBp) -> Option<[u8; CHANNELS]> {
        if !lat.is_finite() || !lon.is_finite() {
            return None;
        }
        let epoch = self.epoch_for(age.date())?;
        let (row, col) = self.coords(lat, lon);
        let plane_len = self.cols * self.rows;
        let base = epoch * CHANNELS * plane_len + row * self.cols + col;
        let mut out = [0u8; CHANNELS];
        let mut sum = 0u16;
        for (ch, slot) in out.iter_mut().enumerate() {
            let v = self.data[base + ch * plane_len];
            *slot = v;
            sum += u16::from(v);
        }
        (sum > 0).then_some(out)
    }
}

/// The shipped global livestock share grid (`data/ecology/livestock_grid.bin`), decoded once.
pub fn shipped() -> &'static LivestockGrid {
    static GRID: OnceLock<LivestockGrid> = OnceLock::new();
    GRID.get_or_init(|| {
        let bytes = crate::packed::packed_bytes!("ecology/livestock_grid.bin");
        LivestockGrid::parse(bytes).expect("the shipped ecology/livestock_grid.bin parses")
    })
}

/// Quantized `[Cattle, Buffalo, Horse, Sheep, Goat, Pig, Chicken]` shares at `(lat, lon)` and
/// `age` from the shipped grid.
pub fn shares(lat: f64, lon: f64, age: YearsBp) -> Option<[u8; CHANNELS]> {
    shipped().shares(lat, lon, age)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_raw(cols: u16, rows: u16, years: &[u16], payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEADER_PREFIX_LEN + years.len() * 2 + payload.len());
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&cols.to_le_bytes());
        out.extend_from_slice(&rows.to_le_bytes());
        out.push(CHANNELS as u8);
        out.push(years.len() as u8);
        out.push(0);
        out.push(0);
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        for y in years {
            out.extend_from_slice(&y.to_le_bytes());
        }
        out.extend_from_slice(payload);
        out
    }

    #[test]
    fn parses_validates_and_selects_epochs() {
        let mut payload = vec![0u8; 3 * CHANNELS];
        payload[CH_CATTLE] = 100;
        payload[CHANNELS + CH_SHEEP] = 60;
        payload[CHANNELS + CH_CATTLE] = 40;
        payload[2 * CHANNELS + CH_PIG] = 100;
        let raw = encode_raw(1, 1, &[1974, 1991, 2021], &payload);
        let g = LivestockGrid::parse(&raw).unwrap();
        assert_eq!(g.years(), &[1974, 1991, 2021]);
        assert_eq!(g.epoch_for(YearCe(1950.0)), None);
        assert_eq!(g.epoch_for(YearCe(1974.0)), Some(0));
        assert_eq!(g.epoch_for(YearCe(1982.5)), Some(1));
        assert_eq!(g.epoch_for(YearCe(1991.0)), Some(1));
        assert_eq!(g.epoch_for(YearCe(2006.0)), Some(2));
        assert_eq!(g.epoch_for(YearCe(2026.0)), Some(2));
        assert_eq!(
            g.shares(0.0, 0.0, YearsBp::of_year(1974)),
            Some([100, 0, 0, 0, 0, 0, 0])
        );
        assert_eq!(
            g.shares(0.0, 0.0, YearsBp::of_year(1991)),
            Some([40, 0, 0, 60, 0, 0, 0])
        );
        assert_eq!(
            g.shares(0.0, 0.0, YearsBp::of_year(2026)),
            Some([0, 0, 0, 0, 0, 100, 0])
        );
        assert_eq!(g.shares(0.0, 0.0, YearsBp::of_year(1950)), None);

        let unsorted = encode_raw(1, 1, &[1991, 1974, 2021], &payload);
        assert!(LivestockGrid::parse(&unsorted).is_err());
        assert!(LivestockGrid::parse(&raw[..raw.len() - 1]).is_err());
    }

    #[test]
    fn shipped_livestock_grid_matches_regions_and_epochs() {
        let g = shipped();
        assert_eq!(g.years(), &[1974, 1991, 2021]);
        assert_eq!(g.cols, 720);
        assert_eq!(g.rows, 360);

        let now = YearsBp(0.0);
        let tx = shares(31.5, -99.0, now).expect("Texas");
        assert!(tx[CH_CATTLE] >= 70, "Texas={tx:?}");

        let ia = shares(42.0, -93.5, now).expect("Iowa");
        assert!(ia[CH_PIG] >= 50, "Iowa={ia:?}");

        let nsw = shares(-34.0, 146.5, now).expect("NSW");
        assert!(nsw[CH_SHEEP] >= 50, "NSW={nsw:?}");

        let up = shares(26.5, 80.5, now).expect("India UP");
        assert!(up[CH_BUFFALO] >= 40 && up[CH_CATTLE] >= 20, "UP={up:?}");

        let iq = shares(33.0, 44.0, now).expect("Iraq");
        assert_eq!(iq[CH_PIG], 0, "Iraq={iq:?}");

        let mn = shares(47.5, 103.0, now).expect("Mongolia");
        assert!(
            mn[CH_HORSE] >= 10 && mn[CH_SHEEP] >= 15 && mn[CH_GOAT] >= 10,
            "Mongolia={mn:?}"
        );

        let nz74 = shares(-43.5, 171.5, YearsBp::of_year(1974)).expect("NZ 1974");
        let nz21 = shares(-43.5, 171.5, now).expect("NZ 2021");
        assert_ne!(nz74, nz21, "NZ should shift between 1974 and 2021");

        assert_eq!(shares(0.0, -140.0, now), None);
        assert_eq!(shares(31.5, -99.0, YearsBp::of_year(1950)), None);
    }
}
