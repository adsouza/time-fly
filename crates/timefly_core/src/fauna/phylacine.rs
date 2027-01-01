//! PHYLACINE 1.2.1 late-Quaternary and modern mammal range masks baked into
//! `data/ecology/phylacine_ranges.bin` by `tools/bakers/bake_phylacine_ranges.py`.
//!
//! Each mask sits on PHYLACINE's original 142×360 Behrmann cylindrical equal-area
//! grid (`EPSG:6933`: `+proj=cea +lat_ts=30 +lon_0=0 +datum=WGS84`), giving exact
//! cell lookups with closed-form WGS84 projection math and no downsampling loss.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::deep_time::YearsBp;
use crate::table_read::{Fault, inflated};

/// PHYLACINE covers mammals living since the last interglacial (~130 ka).
pub const PHYLACINE_MAX_YEARS: f64 = 130_000.0;
/// Modern stops from 1991 CE (`35 yr BP`) onward switch from `Present_natural`
/// to `Current` (IUCN 2016-3 native extant ranges).
pub const MODERN_CURRENT_MAX_YEARS: f64 = 35.0;

const MAGIC: &[u8; 4] = b"TFP1";
const HEADER_BYTES: usize = 4 + 2 + 2 + 8 * 4 + 2 + 4;
const ABSENT_PLANE: u16 = u16::MAX;
const FLAG_NATURAL: u8 = 1;
const FLAG_CURRENT: u8 = 2;

// WGS84 ellipsoid constants and Behrmann standard parallel (30°).
const WGS84_A: f64 = 6_378_137.0;
const WGS84_F: f64 = 1.0 / 298.257_223_563;
const WGS84_E2: f64 = 2.0 * WGS84_F - WGS84_F * WGS84_F;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    PresentNatural,
    Current,
}

/// Which PHYLACINE layer applies at `age`, or `None` outside 0..=130 ka.
pub fn layer_for(age: YearsBp) -> Option<Layer> {
    if age.0 < 0.0 || age.0 > PHYLACINE_MAX_YEARS {
        None
    } else if age.0 <= MODERN_CURRENT_MAX_YEARS {
        Some(Layer::Current)
    } else {
        Some(Layer::PresentNatural)
    }
}

struct Entry {
    natural: Option<usize>,
    current: Option<usize>,
}

struct Atlas {
    rows: usize,
    cols: usize,
    origin_x: f64,
    origin_y: f64,
    step_x: f64,
    step_y: f64,
    plane_bytes: usize,
    entries: HashMap<String, Entry>,
    planes: Vec<u8>,
}

fn read_u16(bytes: &[u8], pos: &mut usize) -> Result<u16, Fault> {
    let chunk = bytes
        .get(*pos..*pos + 2)
        .ok_or_else(|| Fault::rule("truncated u16"))?;
    *pos += 2;
    Ok(u16::from_le_bytes([chunk[0], chunk[1]]))
}

fn read_u32(bytes: &[u8], pos: &mut usize) -> Result<u32, Fault> {
    let chunk = bytes
        .get(*pos..*pos + 4)
        .ok_or_else(|| Fault::rule("truncated u32"))?;
    *pos += 4;
    Ok(u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
}

fn read_f64(bytes: &[u8], pos: &mut usize) -> Result<f64, Fault> {
    let chunk = bytes
        .get(*pos..*pos + 8)
        .ok_or_else(|| Fault::rule("truncated f64"))?;
    *pos += 8;
    Ok(f64::from_le_bytes(chunk.try_into().unwrap()))
}

struct Header {
    rows: usize,
    cols: usize,
    origin_x: f64,
    origin_y: f64,
    step_x: f64,
    step_y: f64,
    count: usize,
    raw_len: usize,
    plane_bytes: usize,
    plane_count: usize,
}

fn read_header(bytes: &[u8]) -> Result<(Header, usize), Fault> {
    if bytes.len() < HEADER_BYTES || &bytes[..4] != MAGIC {
        return Err(Fault::Header("TFP1"));
    }
    let mut pos = 4;
    let rows = usize::from(read_u16(bytes, &mut pos)?);
    let cols = usize::from(read_u16(bytes, &mut pos)?);
    let origin_x = read_f64(bytes, &mut pos)?;
    let origin_y = read_f64(bytes, &mut pos)?;
    let step_x = read_f64(bytes, &mut pos)?;
    let step_y = read_f64(bytes, &mut pos)?;
    let count = usize::from(read_u16(bytes, &mut pos)?);
    let raw_len = read_u32(bytes, &mut pos)? as usize;

    if rows == 0 || cols == 0 || step_x <= 0.0 || step_y >= 0.0 {
        return Err(Fault::rule("invalid TFP1 grid dimensions"));
    }
    let plane_bytes = (rows * cols).div_ceil(8);
    if plane_bytes == 0 || !raw_len.is_multiple_of(plane_bytes) {
        return Err(Fault::rule("TFP1 payload length not aligned to plane size"));
    }
    let plane_count = raw_len / plane_bytes;
    Ok((
        Header {
            rows,
            cols,
            origin_x,
            origin_y,
            step_x,
            step_y,
            count,
            raw_len,
            plane_bytes,
            plane_count,
        },
        pos,
    ))
}

fn read_plane_index(
    key: &str,
    kind: &str,
    present: bool,
    raw: u16,
    plane_count: usize,
) -> Result<Option<usize>, Fault> {
    if !present {
        return Ok(None);
    }
    let idx = usize::from(raw);
    if raw == ABSENT_PLANE || idx >= plane_count {
        return Err(Fault::rule(format!("{key}: invalid {kind} plane {raw}")));
    }
    Ok(Some(idx))
}

fn read_entry(bytes: &[u8], pos: &mut usize, plane_count: usize) -> Result<(String, Entry), Fault> {
    let klen = usize::from(
        *bytes
            .get(*pos)
            .ok_or_else(|| Fault::rule("truncated key length"))?,
    );
    *pos += 1;
    let key_bytes = bytes
        .get(*pos..*pos + klen)
        .ok_or_else(|| Fault::rule("truncated key"))?;
    let key = std::str::from_utf8(key_bytes)
        .map_err(|e| Fault::rule(format!("invalid UTF-8 key: {e}")))?
        .to_owned();
    *pos += klen;
    let flags = *bytes
        .get(*pos)
        .ok_or_else(|| Fault::rule("truncated flags"))?;
    *pos += 1;
    let nat = read_u16(bytes, pos)?;
    let cur = read_u16(bytes, pos)?;
    let natural = read_plane_index(&key, "natural", flags & FLAG_NATURAL != 0, nat, plane_count)?;
    let current = read_plane_index(&key, "current", flags & FLAG_CURRENT != 0, cur, plane_count)?;
    Ok((key, Entry { natural, current }))
}

impl Atlas {
    fn parse(bytes: &[u8]) -> Result<Self, Fault> {
        let (header, mut pos) = read_header(bytes)?;
        let mut entries = HashMap::with_capacity(header.count);
        for _ in 0..header.count {
            let (key, entry) = read_entry(bytes, &mut pos, header.plane_count)?;
            if entries.insert(key.clone(), entry).is_some() {
                return Err(Fault::rule(format!("duplicate TFP1 key {key}")));
            }
        }
        let planes = inflated(&bytes[pos..])?;
        if planes.len() != header.raw_len {
            return Err(Fault::Length {
                found: planes.len(),
                expected: header.raw_len,
            });
        }
        Ok(Self {
            rows: header.rows,
            cols: header.cols,
            origin_x: header.origin_x,
            origin_y: header.origin_y,
            step_x: header.step_x,
            step_y: header.step_y,
            plane_bytes: header.plane_bytes,
            entries,
            planes,
        })
    }

    fn cell(&self, lat_deg: f64, lon_deg: f64) -> Option<(usize, usize)> {
        if !lat_deg.is_finite() || !lon_deg.is_finite() || !(-90.0..=90.0).contains(&lat_deg) {
            return None;
        }
        let lon = (lon_deg + 180.0).rem_euclid(360.0) - 180.0;
        let (x, y) = wgs84_to_behrmann(lat_deg, lon);
        let col = ((x - self.origin_x) / self.step_x)
            .floor()
            .rem_euclid(self.cols as f64) as usize;
        let row = ((y - self.origin_y) / self.step_y).floor() as isize;
        if row < 0 || row >= self.rows as isize {
            return None;
        }
        Some((row as usize, col))
    }

    fn contains(&self, key: &str, layer: Layer, lat_deg: f64, lon_deg: f64) -> bool {
        let Some(entry) = self.entries.get(key) else {
            return false;
        };
        let Some(plane) = (match layer {
            Layer::PresentNatural => entry.natural,
            Layer::Current => entry.current,
        }) else {
            return false;
        };
        let Some((row, col)) = self.cell(lat_deg, lon_deg) else {
            return false;
        };
        let bit = row * self.cols + col;
        let byte = self.planes[plane * self.plane_bytes + (bit >> 3)];
        (byte >> (7 - (bit & 7))) & 1 != 0
    }
}

/// Forward WGS84 Behrmann cylindrical equal-area projection (`EPSG:6933`, `lat_ts = 30°`).
fn wgs84_to_behrmann(lat_deg: f64, lon_deg: f64) -> (f64, f64) {
    let e = WGS84_E2.sqrt();
    let lat_ts = 30.0_f64.to_radians();
    let k0 = lat_ts.cos() / (1.0 - WGS84_E2 * lat_ts.sin().powi(2)).sqrt();
    let sin_lat = lat_deg.to_radians().sin();
    let q = (1.0 - WGS84_E2)
        * (sin_lat / (1.0 - WGS84_E2 * sin_lat * sin_lat)
            - (1.0 / (2.0 * e)) * ((1.0 - e * sin_lat) / (1.0 + e * sin_lat)).ln());
    let x = WGS84_A * k0 * lon_deg.to_radians();
    let y = WGS84_A * q / (2.0 * k0);
    (x, y)
}

static ATLAS: LazyLock<Atlas> = LazyLock::new(|| {
    Atlas::parse(include_bytes!(
        "../../../../data/ecology/phylacine_ranges.bin"
    ))
    .unwrap_or_else(|e| panic!("data/ecology/phylacine_ranges.bin: {e}"))
});

/// Whether `key` names a baked mask in `data/ecology/phylacine_ranges.bin`.
pub fn has_key(key: &str) -> bool {
    ATLAS.entries.contains_key(key)
}

/// Direct layer query for `(lat_deg, lon_deg)`.
pub fn lookup(key: &str, layer: Layer, lat_deg: f64, lon_deg: f64) -> bool {
    ATLAS.contains(key, layer, lat_deg, lon_deg)
}

/// Whether `key` allows `(lat_deg, lon_deg)` at `age`. Ages beyond PHYLACINE's
/// 130 ka window are left unfiltered (`true`) so pre-last-interglacial box rules stand.
pub fn allows(key: &str, age: YearsBp, lat_deg: f64, lon_deg: f64) -> bool {
    if age.0 > PHYLACINE_MAX_YEARS {
        return true;
    }
    layer_for(age).is_some_and(|layer| ATLAS.contains(key, layer, lat_deg, lon_deg))
}

/// Whether any mask in `keys` allows `(lat_deg, lon_deg)` at `age`.
pub fn allows_any(keys: &[String], age: YearsBp, lat_deg: f64, lon_deg: f64) -> bool {
    if age.0 > PHYLACINE_MAX_YEARS {
        return true;
    }
    let Some(layer) = layer_for(age) else {
        return false;
    };
    keys.iter()
        .any(|key| ATLAS.contains(key, layer, lat_deg, lon_deg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn behrmann_cea_matches_epsg_6933_references() {
        let (x0, y0) = wgs84_to_behrmann(0.0, 0.0);
        assert!(x0.abs() < 1e-6 && y0.abs() < 1e-6);

        let (x90, y90) = wgs84_to_behrmann(90.0, 180.0);
        assert!((x90 - 17_367_530.445).abs() < 0.01);
        assert!((y90 - 7_342_230.136).abs() < 0.01);

        let (xs, ys) = wgs84_to_behrmann(-60.0, -180.0);
        assert!((xs + 17_367_530.445).abs() < 0.01);
        assert!((ys + 6_351_419.997).abs() < 0.01);

        assert!(ATLAS.cell(-65.0, 0.0).is_none());
        assert!(ATLAS.cell(90.0, 180.0).is_some());
        assert_eq!(ATLAS.cell(0.0, 180.0), ATLAS.cell(0.0, -180.0));
    }

    #[test]
    fn layer_switches_at_1991_and_bypasses_beyond_130ka() {
        assert_eq!(layer_for(YearsBp(0.0)), Some(Layer::Current));
        assert_eq!(layer_for(YearsBp(35.0)), Some(Layer::Current));
        assert_eq!(layer_for(YearsBp(35.1)), Some(Layer::PresentNatural));
        assert_eq!(layer_for(YearsBp(130_000.0)), Some(Layer::PresentNatural));
        assert_eq!(layer_for(YearsBp(130_001.0)), None);
        assert_eq!(layer_for(YearsBp(-1.0)), None);

        assert!(allows("lion", YearsBp(500_000.0), 33.0, 44.0));
        assert!(allows("lion", YearsBp(52.0), 33.0, 44.0));
        assert!(!allows("lion", YearsBp(35.0), 33.0, 44.0));
        assert!(allows("lion", YearsBp(0.0), 21.1, 70.8));
    }

    #[test]
    fn atlas_loads_all_expected_contrasts() {
        assert_eq!(ATLAS.rows, 142);
        assert_eq!(ATLAS.cols, 360);
        assert!(ATLAS.entries.len() >= 56);
        assert!(lookup("armadillo", Layer::Current, 31.0, -95.0));
        assert!(!lookup("armadillo", Layer::PresentNatural, 31.0, -95.0));
        assert!(lookup("american_bison", Layer::Current, 44.6, -110.5));
        assert!(!lookup("american_bison", Layer::Current, 40.0, -100.0));
        assert!(lookup(
            "american_bison",
            Layer::PresentNatural,
            40.0,
            -100.0
        ));
        assert!(lookup("indian_rhino", Layer::Current, 26.7, 92.8));
        assert!(lookup("indian_rhino", Layer::Current, 26.75, 91.05));
        assert!(lookup("woolly_mammoth", Layer::PresentNatural, 73.0, 120.0));
        assert!(!lookup("woolly_mammoth", Layer::Current, 73.0, 120.0));
        assert!(lookup("polar_bear", Layer::Current, 78.2, 15.6));
        assert!(lookup("walrus", Layer::Current, 78.2, 15.6));
    }
}
