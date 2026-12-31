//! The recorded cities' modern footprints (city fabric step 7): their real built-up outlines
//! from the European Commission JRC's Global Human Settlement Layer (GHS-BUILT-S R2023A,
//! CC BY 4.0), baked by `tools/bakers/bake_ghsl_cities.py` for the epochs 1975, 1990 and
//! 2020.
//!
//! - **The data** (`data/culture/cities/ghsl_E<epoch>.bin`): per recorded city still recorded
//!   from 1800 on, and per modern metro anchor (`modern_anchors.json`, from the JRC's Urban
//!   Centre Database: every urban centre of 500,000 people or more within 20 km of a city or an
//!   anchor, so San Jose, Dubai and Tokyo's far suburbs draw as city too), its point and a
//!   footprint grid in its own frame (cell side, half-width, each cell's coreness), laid out as
//!   [`super::footprint::CityFootprint`]'s cells.
//! - **Which epoch:** from [`super::footprint::FOOTPRINTS_UNTIL_CE`] (1960), where the
//!   population tables' footprints stop, [`epoch_for`] picks 1975 until [`MIDDLE_EPOCH_FROM_CE`],
//!   1990 until [`LATER_EPOCH_FROM_CE`], then 2020: the game's stops 1974, 1991 and Present draw
//!   each city as it stood.
//! - **In memory:** a decoded epoch keeps each city's grid run-length packed ([`PackedCity`]):
//!   about 95% of the cells are unbuilt, so the 2020 epoch takes about 15 MB instead of the
//!   230 MB of its whole grids. A region unpacks only the cities that reach it.

use crate::deep_time::YearCe;
use crate::table_read::{Fault, ReadError};
use crate::work::Checkpoint;
use ruzstd::decoding::{BlockDecodingStrategy, FrameDecoder};
use std::{io::Read, sync::OnceLock};

/// From this year (CE) the 1990 epoch stands; before it, the 1975 one.
pub const MIDDLE_EPOCH_FROM_CE: YearCe = YearCe(1983.0);
/// From this year (CE) the 2020 epoch stands; before it, the 1990 one.
pub const LATER_EPOCH_FROM_CE: YearCe = YearCe(2005.0);

/// One city's baked modern footprint.
#[derive(Clone, Debug, PartialEq)]
pub struct ModernCity {
    pub name: String,
    /// Its recorded, regional or metro anchor, as `[lat, lon]` (degrees).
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
    pub cities: Vec<PackedCity>,
}

/// One city's baked modern footprint with its grid run-length packed: from the first cell,
/// repeated (unbuilt cells, built cells, the built cells' values), each count a LEB128 varint;
/// the cells after the last run are unbuilt. [`PackedCity::unpack`] gives the whole grid.
#[derive(Clone, Debug, PartialEq)]
pub struct PackedCity {
    pub name: String,
    /// As [`ModernCity::at`].
    pub at: [f64; 2],
    pub cell_m: f64,
    pub half: u32,
    runs: Box<[u8]>,
}

/// How many of `cells` are empty before the first built one: most of a grid is, so a block at a
/// time.
fn leading_zeros(cells: &[u8]) -> usize {
    let (blocks, _) = cells.as_chunks::<64>();
    let skipped = blocks.iter().take_while(|b| **b == [0; 64]).count() * 64;
    skipped + cells[skipped..].iter().take_while(|&&v| v == 0).count()
}

impl PackedCity {
    /// Packs `city`'s grid.
    pub fn pack(city: &ModernCity) -> Self {
        Self::from_cells(
            city.name.clone(),
            city.at,
            city.cell_m,
            city.half,
            &city.cells,
        )
    }

    fn from_cells(name: String, at: [f64; 2], cell_m: f64, half: u32, cells: &[u8]) -> Self {
        let mut runs = Vec::new();
        let mut k = 0;
        while k < cells.len() {
            let zeros = leading_zeros(&cells[k..]);
            if k + zeros == cells.len() {
                break;
            }
            let start = k + zeros;
            let built = cells[start..].iter().take_while(|&&v| v != 0).count();
            push_varint(&mut runs, zeros);
            push_varint(&mut runs, built);
            runs.extend_from_slice(&cells[start..start + built]);
            k = start + built;
        }
        Self {
            name,
            at,
            cell_m,
            half,
            runs: runs.into_boxed_slice(),
        }
    }

    /// The grid's side in cells.
    pub fn side(&self) -> u32 {
        self.half * 2
    }

    /// Each cell's coreness, laid out as [`ModernCity::cells`].
    pub fn cells(&self) -> Vec<u8> {
        let side = self.side() as usize;
        let mut cells = vec![0; side * side];
        let mut runs = &self.runs[..];
        let mut k = 0;
        while !runs.is_empty() {
            k += take_varint(&mut runs);
            let built = take_varint(&mut runs);
            cells[k..k + built].copy_from_slice(&runs[..built]);
            runs = &runs[built..];
            k += built;
        }
        cells
    }

    /// The number of built (non-zero) cells.
    pub fn built_cells(&self) -> usize {
        let mut runs = &self.runs[..];
        let mut count = 0;
        while !runs.is_empty() {
            take_varint(&mut runs);
            let built = take_varint(&mut runs);
            runs = &runs[built..];
            count += built;
        }
        count
    }

    /// The whole footprint.
    pub fn unpack(&self) -> ModernCity {
        ModernCity {
            name: self.name.clone(),
            at: self.at,
            cell_m: self.cell_m,
            half: self.half,
            cells: self.cells(),
        }
    }

    /// The packed grid's size in bytes.
    pub fn packed_bytes(&self) -> usize {
        self.runs.len()
    }
}

fn push_varint(out: &mut Vec<u8>, mut n: usize) {
    while n >= 0x80 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

fn take_varint(bytes: &mut &[u8]) -> usize {
    let mut n = 0;
    let mut shift = 0;
    loop {
        let byte = bytes[0];
        *bytes = &bytes[1..];
        n |= usize::from(byte & 0x7f) << shift;
        if byte < 0x80 {
            return n;
        }
        shift += 7;
    }
}

/// Parses a baked epoch (the layout in `tools/bakers/bake_ghsl_cities.py`).
pub fn parse(bytes: &[u8]) -> Result<Epoch, ReadError> {
    futures_lite::future::block_on(parse_sliced(bytes, &mut ()))
}

/// Decodes one zstd block at a time. Completed city grids go straight into the epoch;
/// only an unfinished record and the decoder's history window carry over between blocks.
async fn parse_sliced(bytes: &[u8], checkpoint: &mut impl Checkpoint) -> Result<Epoch, ReadError> {
    if bytes.len() < 14 || &bytes[..4] != b"TFG1" {
        return Err(Fault::Header("TFG1").into());
    }
    let year = u16::from_le_bytes(bytes[4..6].try_into().unwrap());
    let count = u32::from_le_bytes(bytes[6..10].try_into().unwrap()) as usize;
    let len = u32::from_le_bytes(bytes[10..14].try_into().unwrap()) as usize;
    let mut packed = bytes[14..]
        .get(..len)
        .ok_or(Fault::Truncated { at: bytes.len() })?;
    let mut decoder = FrameDecoder::new();
    decoder
        .init(&mut packed)
        .map_err(|e| Fault::inflate(e.to_string()))?;
    let mut cities = Vec::new();
    let mut pending = Vec::new();
    while !decoder.is_finished() || decoder.can_collect() > 0 {
        if decoder.can_collect() == 0 {
            decoder
                .decode_blocks(&mut packed, BlockDecodingStrategy::UptoBlocks(1))
                .map_err(|e| Fault::inflate(e.to_string()))?;
        }
        // The last block releases the entire zstd history window. Drain it in slices too.
        std::io::Read::by_ref(&mut decoder)
            .take(128 * 1024)
            .read_to_end(&mut pending)
            .map_err(Fault::Inflate)?;
        let mut at = 0;
        while cities.len() < count {
            let Some((city, size)) = city_record(&pending[at..])? else {
                break;
            };
            cities.push(city);
            at += size;
        }
        pending.drain(..at);
        if cities.len() == count && !pending.is_empty() {
            return Err(Fault::rule("bytes after the last city").into());
        }
        checkpoint.checkpoint().await;
    }
    if cities.len() != count {
        return Err(Fault::Mismatch(format!(
            "{} cities, the header promises {count}",
            cities.len()
        ))
        .into());
    }
    Ok(Epoch { year, cities })
}

/// A name length, its UTF-8 bytes, two coordinates, cell size and half-width, then the grid.
fn city_record(bytes: &[u8]) -> Result<Option<(PackedCity, usize)>, Fault> {
    let Some(&name_len) = bytes.first() else {
        return Ok(None);
    };
    let name_end = 1 + usize::from(name_len);
    let Some(header) = bytes.get(name_end..name_end + 20) else {
        return Ok(None);
    };
    let lat = f64::from_le_bytes(header[..8].try_into().unwrap());
    let lon = f64::from_le_bytes(header[8..16].try_into().unwrap());
    let cell_m = f64::from(u16::from_le_bytes(header[16..18].try_into().unwrap()));
    let half = u16::from_le_bytes(header[18..20].try_into().unwrap());
    let side = usize::from(half) * 2;
    let start = name_end + header.len();
    let size = side
        .checked_mul(side)
        .and_then(|n| n.checked_add(start))
        .ok_or(Fault::rule("grid size overflow"))?;
    let Some(cells) = bytes.get(start..size) else {
        return Ok(None);
    };
    let name = std::str::from_utf8(&bytes[1..name_end]).map_err(|_| Fault::Missing("name"))?;
    Ok(Some((
        PackedCity::from_cells(name.to_owned(), [lat, lon], cell_m, u32::from(half), cells),
        size,
    )))
}

struct Source {
    cache: &'static OnceLock<Epoch>,
    bytes: &'static [u8],
}

fn source(year: YearCe) -> Option<Source> {
    static EARLY: OnceLock<Epoch> = OnceLock::new();
    static MIDDLE: OnceLock<Epoch> = OnceLock::new();
    static LATE: OnceLock<Epoch> = OnceLock::new();
    if year < super::footprint::FOOTPRINTS_UNTIL_CE {
        None
    } else if year < MIDDLE_EPOCH_FROM_CE {
        Some(Source {
            cache: &EARLY,
            bytes: crate::packed::packed_bytes!("culture/cities/ghsl_E1975.bin"),
        })
    } else if year < LATER_EPOCH_FROM_CE {
        Some(Source {
            cache: &MIDDLE,
            bytes: crate::packed::packed_bytes!("culture/cities/ghsl_E1990.bin"),
        })
    } else {
        Some(Source {
            cache: &LATE,
            bytes: crate::packed::packed_bytes!("culture/cities/ghsl_E2020.bin"),
        })
    }
}

/// Prepare only the requested epoch on the region job's frame budget. Dropping the job
/// drops its partial decode. Other callers can only see a complete epoch.
pub async fn prepare_epoch(year: YearCe, checkpoint: &mut impl Checkpoint) -> Option<u16> {
    if let Some(source) = source(year)
        && source.cache.get().is_none()
    {
        let epoch = parse_sliced(source.bytes, checkpoint)
            .await
            .expect("the shipped city footprints");
        let year = epoch.year;
        source.cache.set(epoch).ok()?;
        return Some(year);
    }
    None
}

/// The epoch standing in calendar `year`, or `None` before the first modern footprints.
pub fn epoch_for(year: YearCe) -> Option<&'static Epoch> {
    let source = source(year)?;
    Some(
        source
            .cache
            .get_or_init(|| parse(source.bytes).expect("the shipped city footprints")),
    )
}

/// The people living in the built cells of a baked footprint (`data/culture/cities/
/// ghsl_people.json`, `tools/bakers/bake_ghsl_people.py`): the JRC's GHS-POP R2023A (CC BY 4.0)
/// summed over them, the 1975 and 1990 footprints at their own year and the 2020 ones at 2025. `None` for a city
/// the table doesn't hold.
pub fn people(epoch: u16, name: &str, at: [f64; 2]) -> Option<f64> {
    type Key = (u16, String, u64, u64);
    #[derive(serde::Deserialize)]
    struct Table {
        epochs: std::collections::HashMap<String, Baked>,
    }
    #[derive(serde::Deserialize)]
    struct Baked {
        cities: Vec<(String, f64, f64, f64)>,
    }
    static PEOPLE: OnceLock<std::collections::HashMap<Key, f64>> = OnceLock::new();
    let table = PEOPLE.get_or_init(|| {
        let table: Table = serde_json::from_str(crate::packed::packed_text!(
            "culture/cities/ghsl_people.json"
        ))
        .expect("the shipped footprints' people");
        table
            .epochs
            .into_iter()
            .flat_map(|(year, baked)| {
                let year: u16 = year.parse().expect("an epoch year");
                baked
                    .cities
                    .into_iter()
                    .map(move |(name, lat, lon, n)| ((year, name, lat.to_bits(), lon.to_bits()), n))
            })
            .collect()
    });
    table
        .get(&(epoch, name.to_owned(), at[0].to_bits(), at[1].to_bits()))
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every shipped footprint has its people, and Karachi's built cells hold millions more
    /// than a Western metro's 100 a hectare would give them.
    #[test]
    fn every_footprint_has_its_people() {
        for year in [1974., 1991., 2026.] {
            let epoch = epoch_for(YearCe(year)).unwrap();
            for city in &epoch.cities {
                assert!(
                    people(epoch.year, &city.name, city.at).is_some(),
                    "{} at {}",
                    city.name,
                    epoch.year
                );
            }
            let karachi = epoch.cities.iter().find(|c| c.name == "Karachi").unwrap();
            let ha = karachi.built_cells() as f64 * karachi.cell_m.powi(2) / 1e4;
            let per_ha = people(epoch.year, &karachi.name, karachi.at).unwrap() / ha;
            // 4.4 million in 1975, before its densest decades.
            let least = if year < 1983. { 130. } else { 200. };
            assert!(per_ha > least, "Karachi {per_ha:.0} a hectare at {year}");
        }
    }

    #[test]
    fn the_stops_take_their_epochs() {
        assert!(epoch_for(YearCe(1929.0)).is_none());
        assert_eq!(epoch_for(YearCe(1974.0)).map(|e| e.year), Some(1975));
        assert_eq!(epoch_for(YearCe(1991.0)).map(|e| e.year), Some(1990));
        assert_eq!(epoch_for(YearCe(2026.0)).map(|e| e.year), Some(2020));
    }

    /// The boom towns of the next fifteen years are smaller at 1974 than at 1991, and the old
    /// industrial cities, which hardly grew, keep nearly all their ground.
    #[test]
    fn cities_grow_from_1974_to_1991() {
        let early = epoch_for(YearCe(1974.)).unwrap();
        let later = epoch_for(YearCe(1991.)).unwrap();
        let ha = |c: &PackedCity| c.built_cells() as f64 * c.cell_m.powi(2) / 1e4;
        let grown = |name: &str| {
            let of = |e: &Epoch| ha(e.cities.iter().find(|c| c.name == name).unwrap());
            of(early) / of(later)
        };
        for name in ["Bangkok", "Nairobi", "Atlanta", "Orlando"] {
            assert!(grown(name) < 0.8, "{name} {:.2}", grown(name));
        }
        for name in ["Chicago", "Detroit", "Paris", "New York"] {
            let share = grown(name);
            assert!((0.94..=1.0).contains(&share), "{name} {share:.2}");
        }
        let total = |e: &Epoch| e.cities.iter().map(ha).sum::<f64>();
        let share = total(early) / total(later);
        assert!((0.75..0.95).contains(&share), "{share:.2}");
    }

    /// La Paz and El Alto covered 5,800 ha in 1976, with the plateau west of the airport still
    /// open (`data/culture/cities/early_extents.json`); by 1991 the city stood there.
    #[test]
    fn el_altos_plateau_is_mostly_open_in_1974() {
        let built = |year: f64, lat: f64, lon: f64| {
            let epoch = epoch_for(YearCe(year)).unwrap();
            let city = epoch.cities.iter().find(|c| c.name == "La Paz").unwrap();
            let cell = |m: f64| (m / city.cell_m + f64::from(city.half)).floor() as usize;
            let east = (lon - city.at[1]) * city.at[0].to_radians().cos() * 111_195.;
            let south = (city.at[0] - lat) * 111_195.;
            city.cells()[cell(south) * city.side() as usize + cell(east)] > 0
        };
        let early = epoch_for(YearCe(1974.)).unwrap();
        let la_paz = early.cities.iter().find(|c| c.name == "La Paz").unwrap();
        let ha = la_paz.built_cells() as f64 * la_paz.cell_m.powi(2) / 1e4;
        assert!((5_300. ..6_200.).contains(&ha), "{ha:.0} ha");
        // Villa Dolores and 16 de Julio stood by the rim.
        assert!(built(1974., -16.5138, -68.1582) && built(1974., -16.4999, -68.1686));
        // Villa Mercedes and Cosmos 79, south and west of the runway, came later.
        for (lat, lon) in [(-16.5581, -68.2073), (-16.5315, -68.2177)] {
            assert!(
                !built(1974., lat, lon) && built(1991., lat, lon),
                "{lat}, {lon}"
            );
        }
    }

    #[test]
    fn regional_towns_have_independently_named_satellite_grids() {
        for epoch in [
            epoch_for(YearCe(1974.)).unwrap(),
            epoch_for(YearCe(1991.)).unwrap(),
            epoch_for(YearCe(2026.)).unwrap(),
        ] {
            for name in [
                "Anuradhapura",
                "Byblos",
                "Hebron",
                "Kerch",
                "Kitchener",
                "Sidon",
                "Siem Reap",
                "Yanshi",
                "Zadar",
                "Zhengzhou",
                "Diyarbakır",
            ] {
                assert_eq!(
                    epoch.cities.iter().filter(|c| c.name == name).count(),
                    1,
                    "{name} in {}",
                    epoch.year
                );
            }
            assert!(epoch.cities.iter().all(|c| c.name != "Ao"));
        }
    }

    #[test]
    fn the_shipped_epochs_parse_with_their_grids_whole() {
        for e in [
            epoch_for(YearCe(1974.)).unwrap(),
            epoch_for(YearCe(1991.)).unwrap(),
            epoch_for(YearCe(2026.)).unwrap(),
        ] {
            assert!(!e.cities.is_empty(), "{}", e.year);
            for c in &e.cities {
                let cells = c.cells();
                assert_eq!(
                    cells.len(),
                    (c.half * 2 * c.half * 2) as usize,
                    "{}",
                    c.name
                );
                assert!(cells.iter().any(|v| *v > 0), "{} built", c.name);
                assert_eq!(c.built_cells(), cells.iter().filter(|v| **v > 0).count());
                assert!(
                    c.cell_m >= crate::settlement::city::footprint::CELL_M,
                    "{}",
                    c.name
                );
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
    fn modern_paris_is_larger_than_the_1929_atlas_footprint() {
        use crate::settlement::city::footprint::footprints;
        use crate::settlement::recorded::shipped_cities;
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

    /// The hectares built within 10 km of a point in calendar `year`.
    fn built_near(lat: f64, lon: f64, year: i32) -> f64 {
        use crate::settlement::city::footprint::footprints;
        use crate::settlement::recorded::shipped_cities;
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
            .sum()
    }

    /// Tony, 2026-12-28: Murmansk, Norilsk and Tromsø stand as cities in the polar night. Murmansk
    /// was one by 1950; Norilsk's present town was begun in 1951, and Tromsø had 11,000 people.
    #[test]
    fn cities_stand_beyond_the_arctic_circle() {
        for (name, lat, lon, least) in [
            ("Murmansk", 68.9707, 33.075, 1_500.0),
            ("Norilsk", 69.3498, 88.201, 900.0),
            ("Tromsø", 69.6496, 18.956, 500.0),
        ] {
            assert!(lat > crate::heavens::polar::POLAR_CIRCLE_DEG);
            for year in [1974, 1991, 2026] {
                let ha = built_near(lat, lon, year);
                assert!(ha > least, "{name} in {year}: {ha:.0} ha");
            }
            let early = built_near(lat, lon, 1950);
            assert_eq!(
                early > 0.0,
                name == "Murmansk",
                "{name} in 1950: {early:.0} ha"
            );
        }
    }

    #[test]
    fn san_jose_and_dubai_draw_as_city_though_no_recorded_city_is_there() {
        for (lat, lon, what) in [(37.34, -121.89, "San Jose"), (25.2, 55.27, "Dubai")] {
            let now = built_near(lat, lon, 2026);
            assert!(now > 5_000.0, "{what}: {now} ha built within 10 km");
        }
        // Silicon Valley was already built up in 1991.
        let then = built_near(37.34, -121.89, 1991);
        assert!(then > 5_000.0, "San Jose 1991: {then} ha");
    }

    #[test]
    fn a_city_crossing_block_boundaries_survives_yields() {
        use ruzstd::encoding::{CompressionLevel, compress_to_vec};
        let cells: Vec<_> = (0..512 * 512).map(|i| (i % 251) as u8).collect();
        let mut body = vec![1, b'A'];
        body.extend(22.3f64.to_le_bytes());
        body.extend(114.2f64.to_le_bytes());
        body.extend(300u16.to_le_bytes());
        body.extend(256u16.to_le_bytes());
        body.extend(&cells);
        let packed = compress_to_vec(body.as_slice(), CompressionLevel::Uncompressed);
        let mut file = b"TFG1".to_vec();
        file.extend(2020u16.to_le_bytes());
        file.extend(1u32.to_le_bytes());
        file.extend((packed.len() as u32).to_le_bytes());
        file.extend(packed);
        struct Steps(usize);
        impl Checkpoint for Steps {
            async fn checkpoint(&mut self) {
                self.0 += 1;
                futures_lite::future::yield_now().await;
            }
        }
        let mut steps = Steps(0);
        let epoch = futures_lite::future::block_on(parse_sliced(&file, &mut steps)).unwrap();
        assert!(steps.0 > 1);
        assert_eq!(epoch.cities.len(), 1);
        assert_eq!(epoch.cities[0].cells(), cells);
        assert_eq!(epoch.cities[0].at, [22.3, 114.2]);
    }

    #[test]
    fn packing_keeps_every_cell() {
        let grids: [Vec<u8>; 5] = [
            vec![0; 16],
            vec![7; 16],
            [0, 0, 3, 4, 0, 0, 0, 0, 0, 9, 9, 0, 0, 0, 0, 1].to_vec(),
            [5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0].to_vec(),
            // Runs past one varint byte.
            (0..400 * 400)
                .map(|k| {
                    if k % 1000 < 300 {
                        0
                    } else {
                        (k % 255 + 1) as u8
                    }
                })
                .collect(),
        ];
        for cells in grids {
            let half = (cells.len() as f64).sqrt() as u32 / 2;
            let city = ModernCity {
                name: "X".into(),
                at: [1.0, 2.0],
                cell_m: 300.0,
                half,
                cells: cells.clone(),
            };
            let packed = PackedCity::pack(&city);
            assert_eq!(packed.unpack(), city);
            assert_eq!(
                packed.built_cells(),
                cells.iter().filter(|v| **v > 0).count()
            );
        }
    }

    /// The shipped epochs stay small in memory once decoded (the 2020 grids are 230 MB whole).
    #[test]
    fn the_decoded_epochs_are_small() {
        for e in [
            epoch_for(YearCe(1974.)).unwrap(),
            epoch_for(YearCe(1991.)).unwrap(),
            epoch_for(YearCe(2026.)).unwrap(),
        ] {
            let bytes: usize = e.cities.iter().map(PackedCity::packed_bytes).sum();
            assert!(bytes < 32 << 20, "{}: {bytes} bytes packed", e.year);
        }
    }

    #[test]
    fn a_bad_file_is_refused() {
        assert!(parse(b"nope").is_err());
        assert!(parse(b"TFG1\xc6\x07\x01\x00\x00\x00\x05\x00\x00\x00abcde").is_err());
    }
}
