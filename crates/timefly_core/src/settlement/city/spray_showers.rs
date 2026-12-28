//! The sprinklers of New York City's playgrounds (Tony, 2026-12-28: "Many of the playgrounds also
//! feature sprinklers").
//!
//! - **Today:** NYC Parks maps each of its spray showers
//!   (`data/buildings/modern/spray_showers.bin`, `tools/bakers/bake_spray_showers.py`; NYC Open
//!   Data, dataset ckaz-6gaa). A mapped playground has one if a shower stands in it or within
//!   [`BESIDE_M`] of its edge: OpenStreetMap often leaves the wet corner of a playground out.
//! - **In 1974 and 1991:** no map says which had one, so the seed picks [`EARLIER_SHARE`] of them,
//!   a little under today's.
//! - **Water:** the city turns them on when it is 80 °F or warmer; the game's weather is always
//!   that of a warm day, so they always run.

use std::sync::OnceLock;

use super::mapped_playgrounds::DEGREE_M;
use super::play_statues::in_the_city;
use super::playgrounds::{Era, Playground};
use crate::deep_time::{CalendarYear, YearCe};
use crate::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use crate::region::frame::FrameBasis;
use crate::settlement::sites::seed_unit_at;
use crate::table_read::{Fault, ReadError, packed_rows};

const MAGIC: &str = "TSP1";
/// A shower belongs to a playground this near (m) or less.
const BESIDE_M: f64 = 12.0;
/// The share of playgrounds with a sprinkler before the city's map.
const EARLIER_SHARE: f64 = 0.25;

const SEED: u32 = 0x5911_A5ED;
const STREAM_HAS: u32 = 1;
const STREAM_KIND: u32 = 2;
const STREAM_SPOT: u32 = 3;

/// How a sprinkler sends out its water.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Spray {
    /// A post with a ring of nozzles at its head, raining all round.
    Post,
    /// A painted hoop to run under.
    Hoop,
    /// Jets out of the ground.
    Jets,
}

/// A playground's sprinkler: its kind, and where the city's map has it (m, along and across the
/// park from its centre).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Sprinkler {
    pub spray: Spray,
    pub towards: [f32; 2],
}

/// The showers of a `TSP1` table: latitudes and longitudes (degrees), sorted by latitude.
fn parse(bytes: &[u8]) -> Result<Vec<(f64, f64)>, ReadError> {
    let degrees = |b: &[u8]| f64::from(i32::from_le_bytes(b.try_into().unwrap())) * 1e-7;
    let rows: Vec<_> = packed_rows::<8>(bytes, MAGIC)?
        .iter()
        .map(|r| (degrees(&r[..4]), degrees(&r[4..])))
        .collect();
    if !rows.is_sorted_by(|a, b| a.0 <= b.0) {
        return Err(Fault::Order("the rows (latitude)").into());
    }
    Ok(rows)
}

fn shipped() -> &'static [(f64, f64)] {
    static ROWS: OnceLock<Vec<(f64, f64)>> = OnceLock::new();
    ROWS.get_or_init(|| {
        parse(include_bytes!(
            "../../../../../data/buildings/modern/spray_showers.bin"
        ))
        .expect("the shipped spray showers parse")
    })
}

/// The mapped shower nearest `p` (in the region of `basis`), if one belongs to it: where it is in
/// the park's own axes.
fn mapped(basis: &FrameBasis, p: &Playground) -> Option<[f64; 2]> {
    let [x, z] = p.park.centre;
    let (lat, _) = geo_to_latlon(render_to_geo(basis.local_to_dir(x, z)));
    let band = (p.park.half[0].hypot(p.park.half[1]) + BESIDE_M) / DEGREE_M;
    let rows = shipped();
    let from = rows.partition_point(|r| r.0 < lat - band);
    let to = rows.partition_point(|r| r.0 <= lat + band);
    let (s, c) = p.park.yaw.sin_cos();
    rows[from..to]
        .iter()
        .filter_map(|&(lat, lon)| basis.dir_to_local(geo_to_render(latlon_to_geo(lat, lon))))
        .map(|(a, b)| {
            let (dx, dz) = (a - x, b - z);
            [dx * c - dz * s, dx * s + dz * c]
        })
        .map(|at| {
            let past = |k: usize| (at[k].abs() - p.park.half[k]).max(0.0);
            (past(0).hypot(past(1)), at)
        })
        .filter(|(off, _)| *off <= BESIDE_M)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, at)| at)
}

/// The sprinkler of playground `p` (region-local, in the region of `basis`) in `year`, if it has
/// one.
pub fn sprinkler(basis: &FrameBasis, p: &Playground, year: YearCe) -> Option<Sprinkler> {
    let [x, z] = p.park.centre;
    if p.era != Era::Painted || !in_the_city(render_to_geo(basis.local_to_dir(x, z))) {
        return None;
    }
    let unit = |stream: u32, k: u64| seed_unit_at(p.seed ^ SEED, stream, k);
    let at = if year >= f64::from(CalendarYear::PRESENT) {
        mapped(basis, p)?
    } else if unit(STREAM_HAS, 0) < EARLIER_SHARE {
        [0, 1].map(|k| (2.0 * unit(STREAM_SPOT, k as u64) - 1.0) * p.park.half[k])
    } else {
        return None;
    };
    let kinds = [Spray::Post, Spray::Hoop, Spray::Jets];
    Some(Sprinkler {
        spray: kinds[(unit(STREAM_KIND, 0) * 3.0) as usize % 3],
        towards: at.map(|v| v as f32),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::frame::RegionFrame;
    use crate::settlement::city::mapped_playgrounds::{region_playgrounds, shipped as playgrounds};

    fn frame_at(lat: f64, lon: f64) -> FrameBasis {
        RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        }
        .basis()
    }

    #[test]
    fn the_citys_map_reads_back_and_lies_in_the_city() {
        let rows = shipped();
        assert!(rows.len() > 1000, "{}", rows.len());
        let inside = rows
            .iter()
            .filter(|r| in_the_city(latlon_to_geo(r.0, r.1)))
            .count();
        assert!(
            inside * 100 >= rows.len() * 99,
            "{inside} of {}",
            rows.len()
        );
        assert!(parse(b"TSP0\0\0\0\0").is_err());
    }

    /// A third or so of Manhattan's mapped playgrounds have a sprinkler, in or just beside them;
    /// Jersey City's have none.
    #[test]
    fn a_mapped_playground_has_the_shower_that_stands_in_it() {
        let share = |lat, lon, reach_m, year| {
            let basis = frame_at(lat, lon);
            let near = region_playgrounds(playgrounds(), &basis, reach_m);
            let mut with = 0;
            for p in &near {
                let Some(s) = sprinkler(&basis, p, YearCe(year)) else {
                    continue;
                };
                with += 1;
                for k in 0..2 {
                    let past = f64::from(s.towards[k].abs()) - p.park.half[k];
                    assert!(past <= BESIDE_M, "{s:?} of {p:?}");
                }
            }
            assert!(near.len() > 5, "{lat}, {lon}: {}", near.len());
            with as f64 / near.len() as f64
        };
        let now = share(40.7265, -73.9818, 2_500.0, 2026.0);
        assert!((0.2..0.7).contains(&now), "{now}");
        assert!(share(40.7265, -73.9818, 4_000.0, 1991.0) > 0.1);
        assert_eq!(share(40.7300, -74.0600, 1_500.0, 2026.0), 0.0);
    }
}
