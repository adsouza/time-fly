//! Mapped playgrounds (Tony, 2026-12-14: "add real mapped playgrounds for all the featured
//! metros & cities"): OpenStreetMap's `leisure=playground` areas inside the present-day building
//! surveys, which the game draws at the Present stop where it draws those surveys' buildings
//! (the shell's settlement tiles), each as a painted [`Playground`].
//!
//! - **The data** (`data/buildings/modern/playgrounds.bin`, `packaging/bake_metro_playgrounds.py`):
//!   one rectangle per mapped area, its minimum rotated rectangle shrunk until it lies nearly all
//!   inside the area, sorted by latitude. © OpenStreetMap contributors (ODbL 1.0), via Overture.
//! - **The park:** the mapped area is the play area itself, so the lawn round it is narrow
//!   ([`lawn_m`]); the equipment fills it ([`Era::Painted`]: every mapped playground stands
//!   today).

use std::io::Read;
use std::sync::OnceLock;

use super::playgrounds::{Era, Playground};
use crate::geo::{RenderDir, geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use crate::region::frame::FrameBasis;
use crate::settlement::layout::OrientedRect;

const MAGIC: &[u8; 4] = b"TPG1";
const ROW_BYTES: usize = 14;
/// Metres in a degree of latitude.
pub(super) const DEGREE_M: f64 = std::f64::consts::PI * 6_371_000.0 / 180.0;
/// The lawn round a mapped play area: this share of its narrower side, at most [`MAX_LAWN_M`];
/// none under [`MIN_LAWN_M`].
const LAWN_SHARE: f64 = 0.12;
const MAX_LAWN_M: f64 = 4.0;
const MIN_LAWN_M: f64 = 1.5;
/// A mapped play area's largest halves (m, along and across): the rest of a larger mapped area
/// is lawn round it. Its smallest half across, however wide the lawn.
const MAX_PAD_HALF_M: [f64; 2] = [18.0, 12.0];
const MIN_PAD_HALF_M: f64 = 3.0;
/// How far (m) along its long side a playground's bearing is measured in the region's frame.
const BEARING_PROBE_M: f64 = 10.0;

/// One mapped playground: its rectangle's centre, half length and half width (m), and its long
/// side's bearing (radians counter-clockwise from east).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MappedPlayground {
    pub lat: f64,
    pub lon: f64,
    pub half: [f64; 2],
    pub bearing: f64,
}

impl MappedPlayground {
    /// Its seed for the shell's equipment and the play area's tone.
    pub fn seed(&self) -> u32 {
        let lat = (self.lat * 1e7).round() as i64 as u64;
        let lon = (self.lon * 1e7).round() as i64 as u64;
        let h = lat.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ lon.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        (h ^ (h >> 32)) as u32
    }

    /// Its park in the region of `basis` (local metres), or `None` off its frame.
    pub fn in_region(&self, basis: &FrameBasis) -> Option<Playground> {
        Some(Playground {
            park: placed(basis, self.lat, self.lon, self.half, self.bearing)?,
            lawn_m: lawn_m(self.half),
            era: Era::Painted,
            seed: self.seed(),
        })
    }
}

/// A mapped rectangle centred at `(lat, lon)` (degrees), of `half` extents (m) along and across
/// its long side, which runs at `bearing` (radians counter-clockwise from east), in the region
/// of `basis` (local metres), or `None` off its frame.
pub(super) fn placed(
    basis: &FrameBasis,
    lat: f64,
    lon: f64,
    half: [f64; 2],
    bearing: f64,
) -> Option<OrientedRect> {
    let local = |lat: f64, lon: f64| basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon)));
    let (x, z) = local(lat, lon)?;
    // The long side's far end, a few metres along its bearing (east, north), in the frame:
    // the frame's north turns away from the meridians off its centre.
    let (s, c) = bearing.sin_cos();
    let far_lat = lat + BEARING_PROBE_M * s / DEGREE_M;
    let far_lon = lon + BEARING_PROBE_M * c / (DEGREE_M * lat.to_radians().cos());
    let (x1, z1) = local(far_lat, far_lon)?;
    // `OrientedRect`'s yaw turns +x towards −z (north).
    Some(OrientedRect {
        centre: [x, z],
        half,
        yaw: (-(z1 - z)).atan2(x1 - x),
    })
}

/// The rows of `rows` (sorted by latitude, `lat` reads one) in the latitude band `reach_m`
/// either side of the centre of the region of `basis`.
pub(super) fn in_band<'a, T>(
    rows: &'a [T],
    basis: &FrameBasis,
    reach_m: f64,
    lat: impl Fn(&T) -> f64,
) -> &'a [T] {
    let (centre, _) = geo_to_latlon(render_to_geo(RenderDir(basis.center)));
    let band = reach_m / DEGREE_M;
    let from = rows.partition_point(|r| lat(r) < centre - band);
    let to = rows.partition_point(|r| lat(r) <= centre + band);
    &rows[from..to]
}

/// The lawn (m) round a mapped play area of `half` extents: a narrow edge, or, round a large
/// area (a park mapped as a playground: Tokyo's 120 m squares), whatever leaves a play area of
/// at most [`MAX_PAD_HALF_M`].
pub fn lawn_m(half: [f64; 2]) -> f64 {
    let edge = (LAWN_SHARE * 2.0 * half[0].min(half[1])).min(MAX_LAWN_M);
    let edge = if edge < MIN_LAWN_M { 0.0 } else { edge };
    let [long, short] = if half[0] >= half[1] {
        half
    } else {
        [half[1], half[0]]
    };
    edge.max(long - MAX_PAD_HALF_M[0])
        .max(short - MAX_PAD_HALF_M[1])
        .min(short - MIN_PAD_HALF_M)
        .max(0.0)
}

/// The playgrounds in a `TPG1` table (module docs), sorted by latitude.
pub fn parse(bytes: &[u8]) -> Result<Vec<MappedPlayground>, String> {
    let bad = |why: &str| format!("mapped playgrounds: {why}");
    if bytes.len() < 8 || &bytes[..4] != MAGIC {
        return Err(bad("not a TPG1 table"));
    }
    let count = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let mut raw = Vec::with_capacity(count * ROW_BYTES);
    ruzstd::decoding::StreamingDecoder::new(&bytes[8..])
        .map_err(|e| bad(&e.to_string()))?
        .read_to_end(&mut raw)
        .map_err(|e| bad(&e.to_string()))?;
    if raw.len() != count * ROW_BYTES {
        return Err(bad("row count disagrees with the body"));
    }
    let i32_at = |r: &[u8], k: usize| i32::from_le_bytes(r[k..k + 4].try_into().unwrap());
    let u16_at = |r: &[u8], k: usize| u16::from_le_bytes(r[k..k + 2].try_into().unwrap());
    let rows: Vec<_> = raw
        .as_chunks::<ROW_BYTES>()
        .0
        .iter()
        .map(|r| MappedPlayground {
            lat: f64::from(i32_at(r, 0)) * 1e-7,
            lon: f64::from(i32_at(r, 4)) * 1e-7,
            half: [
                f64::from(u16_at(r, 8)) * 0.01,
                f64::from(u16_at(r, 10)) * 0.01,
            ],
            bearing: f64::from(u16_at(r, 12)) / 65536.0 * std::f64::consts::PI,
        })
        .collect();
    if !rows.is_sorted_by(|a, b| a.lat <= b.lat) {
        return Err(bad("rows not sorted by latitude"));
    }
    Ok(rows)
}

/// The shipped table (module docs).
pub fn shipped() -> &'static [MappedPlayground] {
    static ROWS: OnceLock<Vec<MappedPlayground>> = OnceLock::new();
    ROWS.get_or_init(|| {
        parse(crate::packed::packed_bytes!(
            "buildings/modern/playgrounds.bin"
        ))
        .expect("the shipped mapped playgrounds parse")
    })
}

/// The playgrounds of `rows` whose centres lie within `reach_m` of the centre of the region of
/// `basis` (east and north), in its frame.
pub fn region_playgrounds(
    rows: &[MappedPlayground],
    basis: &FrameBasis,
    reach_m: f64,
) -> Vec<Playground> {
    in_band(rows, basis, reach_m, |r| r.lat)
        .iter()
        .filter_map(|r| r.in_region(basis))
        .filter(|p| p.park.centre[0].abs() <= reach_m && p.park.centre[1].abs() <= reach_m)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::frame::RegionFrame;

    fn frame_at(lat: f64, lon: f64) -> FrameBasis {
        RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        }
        .basis()
    }

    fn table(rows: &[(f64, f64, u16, u16, u16)]) -> Vec<u8> {
        let mut body = Vec::new();
        for &(lat, lon, a, b, bearing) in rows {
            body.extend(((lat * 1e7).round() as i32).to_le_bytes());
            body.extend(((lon * 1e7).round() as i32).to_le_bytes());
            body.extend(a.to_le_bytes());
            body.extend(b.to_le_bytes());
            body.extend(bearing.to_le_bytes());
        }
        let mut out = MAGIC.to_vec();
        out.extend((rows.len() as u32).to_le_bytes());
        out.extend(ruzstd::encoding::compress_to_vec(
            body.as_slice(),
            ruzstd::encoding::CompressionLevel::Fastest,
        ));
        out
    }

    /// A table reads back; a playground 100 m north-east of the centre, its long side running
    /// north-east, lands there in the region's frame and keeps its bearing.
    #[test]
    fn a_mapped_playground_lands_where_it_is_mapped() {
        let (lat, lon): (f64, f64) = (51.5, -0.1);
        let dlat = 100.0 * std::f64::consts::FRAC_1_SQRT_2 / DEGREE_M;
        let dlon = dlat / lat.to_radians().cos();
        let rows = parse(&table(&[
            (lat - 2.0, lon, 1000, 800, 0),
            (lat + dlat, lon + dlon, 1500, 900, 16384),
        ]))
        .unwrap();
        assert_eq!(rows.len(), 2);
        assert!((rows[1].half[0] - 15.0).abs() < 1e-9);
        let near = region_playgrounds(&rows, &frame_at(lat, lon), 5_000.0);
        assert_eq!(near.len(), 1, "the far row is left out");
        let p = near[0];
        let [x, z] = p.park.centre;
        assert!((x - 70.7).abs() < 0.5 && (z + 70.7).abs() < 0.5, "{x} {z}");
        assert!(
            (p.park.yaw - std::f64::consts::FRAC_PI_4).abs() < 0.01,
            "{}",
            p.park.yaw
        );
        assert_eq!(p.era, Era::Painted);
        assert!(p.pad().half.iter().all(|&h| h > 0.0));
    }

    #[test]
    fn a_small_play_area_has_no_lawn() {
        assert_eq!(lawn_m([4.0, 3.0]), 0.0);
        assert!((lawn_m([20.0, 10.0]) - 2.4).abs() < 1e-9);
        assert!((lawn_m([12.0, 8.0]) - 1.92).abs() < 1e-9);
        // A park mapped as a playground: a play area of at most 36 by 24 m in a lawn.
        assert_eq!(lawn_m([60.0, 60.0]), 48.0);
        assert_eq!(lawn_m([30.0, 9.0]), 12.0f64.min(9.0 - MIN_PAD_HALF_M));
    }

    #[test]
    fn a_bad_table_is_refused() {
        assert!(parse(b"TPG0\0\0\0\0").is_err());
        let mut t = table(&[(1.0, 1.0, 1, 1, 1)]);
        t[4] = 2;
        assert!(parse(&t).is_err());
        let unsorted = table(&[(2.0, 1.0, 1, 1, 1), (1.0, 1.0, 1, 1, 1)]);
        assert!(parse(&unsorted).is_err());
    }

    /// The shipped table parses and holds playgrounds in the metro surveys (London's approach).
    #[test]
    fn the_shipped_table_has_londons_playgrounds() {
        let rows = shipped();
        assert!(rows.len() > 10_000, "{}", rows.len());
        let london = region_playgrounds(rows, &frame_at(51.51, -0.09), 3_000.0);
        assert!(london.len() > 50, "{}", london.len());
        assert!(
            rows.iter()
                .all(|r| r.half[1] >= 2.5 && r.half[0] >= r.half[1])
        );
    }
}
