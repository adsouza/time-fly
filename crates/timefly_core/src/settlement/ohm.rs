//! Worldwide settlement points and dated, mapped extents from OpenHistoricalMap.
use super::documented::DocumentedSite;
use super::ghsl::ModernCity;
use crate::deep_time::{PRESENT_YEAR_CE, YearsBp};
use crate::geo::latlon_to_geo;
use std::io::Read;

pub(super) struct DatedFootprint {
    pub city: ModernCity,
    pub start: f64,
    pub end: f64,
    pub id: u64,
}

pub(super) fn seed(id: u64) -> u32 {
    crate::region::noise::hash3([id as i32, (id >> 32) as i32, 0], 0x4f484d)
}

#[derive(serde::Deserialize)]
struct Mask(f64, u32, Vec<usize>);

#[derive(serde::Deserialize)]
struct Row(u64, String, f64, f64, f64, f64, Option<Mask>);

pub(super) type Overrides = std::collections::BTreeMap<u32, Vec<[f64; 2]>>;

pub(super) fn load(sites: &mut Vec<DocumentedSite>) -> (Vec<DatedFootprint>, Overrides) {
    let bytes = crate::packed::packed_bytes!("culture/sites/ohm.json.zst");
    let mut json = Vec::new();
    ruzstd::decoding::StreamingDecoder::new(bytes)
        .expect("OHM snapshot header")
        .read_to_end(&mut json)
        .expect("OHM snapshot");
    let (rows, overrides): (Vec<Row>, Overrides) =
        serde_json::from_slice(&json).expect("baked OHM settlements");
    let mut mapped = Vec::new();
    for Row(id, name, lat, lon, start, end, mask) in rows {
        if let Some(Mask(cell_m, half, indices)) = mask {
            let mut cells = vec![0; (2 * half).pow(2) as usize];
            for i in indices {
                cells[i] = 128;
            }
            mapped.push(DatedFootprint {
                city: ModernCity {
                    name,
                    at: [lat, lon],
                    cell_m,
                    half,
                    cells,
                },
                start,
                end,
                id,
            });
        } else {
            let age = |year: f64| f64::from(PRESENT_YEAR_CE) - year;
            sites.push(DocumentedSite {
                name,
                centre: latlon_to_geo(lat, lon),
                area_ha: None,
                ice_free_centre: false,
                ohm_id: Some(id),
                pleiades_id: None,
                culture: String::new(),
                names: Vec::new(),
                phases: vec![(YearsBp(age(start)), YearsBp(age(end).next_up()))],
            });
        }
    }
    (mapped, overrides)
}
