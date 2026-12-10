//! The recorded cities' modern footprints (city fabric step 7): their real built-up outlines
//! from the European Commission JRC's Global Human Settlement Layer (GHS-BUILT-S R2023A,
//! CC BY 4.0), baked by `packaging/bake_ghsl_cities.py` for the epochs 1990 and 2020.
//!
//! - **The data** (`data/culture/cities/ghsl_E<epoch>.bin`): per recorded city still recorded
//!   from 1800 on, and per modern metro anchor (`modern_anchors.json`, from the JRC's Urban
//!   Centre Database: every urban centre of 500,000 people or more within 20 km of a city or an
//!   anchor, so San Jose, Dubai and Tokyo's far suburbs draw as city too), its point and a
//!   footprint grid in its own frame (cell side, half-width, each cell's coreness), laid out as
//!   [`super::footprint::CityFootprint`]'s cells.
//! - **Which epoch:** from [`super::footprint::FOOTPRINTS_UNTIL_CE`] (1950), where the
//!   population tables' footprints stop, [`epoch_for`] picks 1990 until [`LATER_EPOCH_FROM_CE`],
//!   then 2020: the game's stops 1991 and Present draw each city as it stood.

use std::io::Read;

/// From this year (CE) the 2020 epoch stands; before it, the 1990 one.
pub const LATER_EPOCH_FROM_CE: f64 = 2005.0;

/// One city's baked modern footprint.
#[derive(Clone, Debug, PartialEq)]
pub struct ModernCity {
    pub name: String,
    /// Its point in `cities.json` or `modern_anchors.json`, as `[lat, lon]` (degrees).
    pub at: [f64; 2],
    pub cell_m: f64,
    pub half: u32,
    /// Each cell's coreness, row by row (`j × 2 half + i`, `j` south, `i` east): 0 unbuilt.
    pub cells: Vec<u8>,
}

/// A baked epoch: its year and its cities.
#[derive(Clone, Debug, PartialEq)]
pub struct Epoch {
    pub year: u16,
    pub cities: Vec<ModernCity>,
}

/// Why a baked epoch could not be read.
#[derive(Debug, PartialEq)]
pub struct GhslError(pub String);

/// Parses a baked epoch (the layout in `packaging/bake_ghsl_cities.py`).
pub fn parse(bytes: &[u8]) -> Result<Epoch, GhslError> {
    let bad = |what: &str| GhslError(what.to_owned());
    if bytes.len() < 14 || &bytes[..4] != b"TFG1" {
        return Err(bad("not a TFG1 file"));
    }
    let year = u16::from_le_bytes([bytes[4], bytes[5]]);
    let count = u32::from_le_bytes(bytes[6..10].try_into().expect("4 bytes")) as usize;
    let len = u32::from_le_bytes(bytes[10..14].try_into().expect("4 bytes")) as usize;
    let packed = bytes.get(14..14 + len).ok_or_else(|| bad("short"))?;
    let mut body = Vec::new();
    ruzstd::decoding::StreamingDecoder::new(packed)
        .map_err(|e| GhslError(e.to_string()))?
        .read_to_end(&mut body)
        .map_err(|e| GhslError(e.to_string()))?;
    let mut at = 0usize;
    let mut take = |n: usize| -> Result<&[u8], GhslError> {
        let s = body.get(at..at + n).ok_or_else(|| bad("truncated"))?;
        at += n;
        Ok(s)
    };
    let mut cities = Vec::with_capacity(count);
    for _ in 0..count {
        let n = take(1)?[0] as usize;
        let name = String::from_utf8(take(n)?.to_vec()).map_err(|_| bad("name"))?;
        let f64_of = |b: &[u8]| f64::from_le_bytes(b.try_into().expect("8 bytes"));
        let lat = f64_of(take(8)?);
        let lon = f64_of(take(8)?);
        let cell_m = f64::from(u16::from_le_bytes(take(2)?.try_into().expect("2 bytes")));
        let half = u32::from(u16::from_le_bytes(take(2)?.try_into().expect("2 bytes")));
        let side = (half * 2) as usize;
        let cells = take(side * side)?.to_vec();
        cities.push(ModernCity {
            name,
            at: [lat, lon],
            cell_m,
            half,
            cells,
        });
    }
    if at != body.len() {
        return Err(bad("trailing bytes"));
    }
    Ok(Epoch { year, cities })
}

/// The shipped epochs, 1990 and 2020.
pub fn shipped() -> &'static [Epoch; 2] {
    static DATA: std::sync::OnceLock<[Epoch; 2]> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        [
            parse(include_bytes!(
                "../../../../data/culture/cities/ghsl_E1990.bin"
            ))
            .expect("the shipped 1990 footprints"),
            parse(include_bytes!(
                "../../../../data/culture/cities/ghsl_E2020.bin"
            ))
            .expect("the shipped 2020 footprints"),
        ]
    })
}

/// The epoch standing in calendar `year`, or `None` before
/// [`super::footprint::FOOTPRINTS_UNTIL_CE`].
pub fn epoch_for(year: f64) -> Option<&'static Epoch> {
    if year < super::footprint::FOOTPRINTS_UNTIL_CE {
        return None;
    }
    let [early, late] = shipped();
    Some(if year < LATER_EPOCH_FROM_CE {
        early
    } else {
        late
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stops_take_their_epochs() {
        assert!(epoch_for(1929.0).is_none());
        assert_eq!(epoch_for(1991.0).map(|e| e.year), Some(1990));
        assert_eq!(epoch_for(2026.0).map(|e| e.year), Some(2020));
    }

    #[test]
    fn the_shipped_epochs_parse_with_their_grids_whole() {
        for e in shipped() {
            assert!(!e.cities.is_empty(), "{}", e.year);
            for c in &e.cities {
                assert_eq!(
                    c.cells.len(),
                    (c.half * 2 * c.half * 2) as usize,
                    "{}",
                    c.name
                );
                assert!(c.cells.iter().any(|v| *v > 0), "{} built", c.name);
                assert!(c.cell_m >= super::super::footprint::CELL_M, "{}", c.name);
            }
        }
    }

    /// A dry, flat region at `[lat, lon]` in calendar `year`.
    fn flat_grid(lat: f64, lon: f64, year: i32) -> crate::region::grid::RegionGrid {
        use crate::geo::{geo_to_render, latlon_to_geo};
        use crate::region::grid::{Field, RegionGrid, RegionSpec};
        use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
        let spec = RegionSpec {
            inner_res: 129,
            apron_res: 65,
            ..RegionSpec::new(
                geo_to_render(latlon_to_geo(lat, lon)),
                crate::deep_time::YearsBp::of_year(year),
                1,
            )
        };
        let field = |res: u32, size: f64| {
            let n = (res * res) as usize;
            Field::dry(res, size, vec![100.0; n], vec![[0; 4]; n])
        };
        RegionGrid {
            spec,
            inner: field(129, REGION_SIZE_M),
            apron: field(65, APRON_SIZE_M),
            boulders: vec![],
        }
    }

    #[test]
    fn the_modern_stops_lay_the_real_outline_and_1929_the_grown_one() {
        use super::super::footprint::footprints;
        use super::super::recorded::shipped_cities;
        let area = |year| {
            let grid = flat_grid(48.857, 2.35, year);
            footprints(&grid, shipped_cities())
                .iter()
                .find(|f| f.name == "Paris")
                .map(|f| f.area_ha())
        };
        let (old, now) = (
            area(1929).expect("Paris 1929"),
            area(2026).expect("Paris now"),
        );
        // Paris's agglomeration covers some 1,000 km² of dense built-up ground today.
        assert!(now > 50_000.0, "{now} ha now");
        assert!(now > old * 1.5, "{old} ha in 1929, {now} ha now");
    }

    #[test]
    fn san_jose_and_dubai_draw_as_city_though_no_recorded_city_is_there() {
        use super::super::footprint::footprints;
        use super::super::recorded::shipped_cities;
        // Built-up hectares within 10 km of the point.
        let built_near = |lat: f64, lon: f64, year| {
            let grid = flat_grid(lat, lon, year);
            let here = crate::geo::geo_to_render(crate::geo::latlon_to_geo(lat, lon));
            footprints(&grid, shipped_cities())
                .iter()
                .map(|f| {
                    f.built()
                        .filter(|&(i, j, _)| {
                            let (x, z) = f.cell_centre(i, j);
                            let at = f.frame.local_to_dir(x, z);
                            at.0.distance(here.0) * crate::geo::EARTH_RADIUS_KM < 10.0
                        })
                        .count() as f64
                        * f.cell_m
                        * f.cell_m
                        / 1e4
                })
                .sum::<f64>()
        };
        for (lat, lon, what) in [(37.34, -121.89, "San Jose"), (25.2, 55.27, "Dubai")] {
            let now = built_near(lat, lon, 2026);
            assert!(now > 5_000.0, "{what}: {now} ha built within 10 km");
        }
        // Silicon Valley was already built up in 1991.
        let then = built_near(37.34, -121.89, 1991);
        assert!(then > 5_000.0, "San Jose 1991: {then} ha");
    }

    #[test]
    fn a_bad_file_is_refused() {
        assert!(parse(b"nope").is_err());
        assert!(parse(b"TFG1\xc6\x07\x01\x00\x00\x00\x05\x00\x00\x00abcde").is_err());
    }
}
