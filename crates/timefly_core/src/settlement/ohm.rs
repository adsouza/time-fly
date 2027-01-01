//! Worldwide settlement points and dated, mapped extents from OpenHistoricalMap.
use super::documented::DocumentedSite;
use super::model::ModernCity;
use crate::deep_time::{YearCe, YearsBp};
use crate::geo::latlon_to_geo;
use std::io::Read;

/// A mapped extent, kept as a bit per cell: the game holds every one of them for the whole
/// session (and the web's region worker again), but a region reads only the few near it, as a
/// [`ModernCity`] ([`DatedFootprint::city`]). Byte-per-cell copies of all of them came to ~30 MB.
pub(super) struct DatedFootprint {
    pub name: String,
    pub at: [f64; 2],
    pub cell_m: f64,
    pub half: u32,
    /// Built cells, row by row as [`ModernCity::cells`], one bit each.
    built: Vec<u64>,
    pub start: YearCe,
    pub end: YearCe,
    pub id: u64,
}

impl DatedFootprint {
    /// Its cells as a city map (built cells 128, the rest 0).
    pub fn city(&self) -> ModernCity {
        let n = (2 * self.half as usize).pow(2);
        let cells = (0..n)
            .map(|i| {
                if self.built[i / 64] >> (i % 64) & 1 == 1 {
                    128
                } else {
                    0
                }
            })
            .collect();
        ModernCity {
            name: self.name.clone(),
            at: self.at,
            cell_m: self.cell_m,
            half: self.half,
            cells,
        }
    }

    /// How many cells are built.
    pub fn built_cells(&self) -> usize {
        self.built.iter().map(|w| w.count_ones() as usize).sum()
    }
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
        let (name, end) = fixup_row(id, name, end);
        if let Some(Mask(cell_m, half, indices)) = mask {
            let mut built = vec![0u64; (2 * half as usize).pow(2).div_ceil(64)];
            for i in indices {
                built[i / 64] |= 1 << (i % 64);
            }
            mapped.push(DatedFootprint {
                name,
                at: [lat, lon],
                cell_m,
                half,
                built,
                start: YearCe(start),
                end: YearCe(end),
                id,
            });
        } else {
            let age = |year_ce| YearsBp::of_date(year_ce).0;
            sites.push(DocumentedSite {
                name,
                centre: latlon_to_geo(lat, lon),
                area_ha: None,
                ice_free_centre: false,
                ohm_id: Some(id),
                pleiades_id: None,
                friary_town: None,
                culture: String::new(),
                names: Vec::new(),
                phases: vec![(YearsBp(age(start)), YearsBp(age(end).next_up()))],
            });
        }
    }
    // Both grew by doubling and are kept for the whole game: give back the slack.
    mapped.shrink_to_fit();
    sites.shrink_to_fit();
    (mapped, overrides)
}

/// Curated fixes for known OpenHistoricalMap snapshot anomalies (raw Wikidata QIDs used as names
/// or premature end dates on continuously inhabited settlements).
fn fixup_row(id: u64, name: String, end: f64) -> (String, f64) {
    match id {
        // Raw Wikidata QID in OHM for Tlayacapan, Morelos.
        8_564_720_284 if name == "Q2604992" => ("Tlayacapan".to_owned(), end),
        // Tlatelolco was annexed by Tenochtitlan in 1473, but remained densely inhabited as
        // Santiago Tlatelolco through the conquest and colonial era.
        8_564_720_296 => (name, end.max(1850.0)),
        // Tláhuac (Cuitláhuac) remained continuously inhabited after 1521 as San Pedro Tláhuac.
        8_538_835_964 => (name, end.max(2027.0)),
        // Butrint's unnamed town, open-ended in OHM: Venice left the city for its castle in 1572,
        // and only the ruins stand there today.
        8_541_315_400 => (name, end.min(1572.0)),
        _ => (name, end),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_lives_in_the_ruins_of_butrint() {
        let mut sites = Vec::new();
        load(&mut sites);
        let town = sites.iter().find(|s| s.ohm_id == Some(8_541_315_400));
        let (_, end) = town.expect("Butrint").phases[0];
        assert!((end.0 - YearsBp::of_date(1572.0).0).abs() < 1.0);
    }

    #[test]
    fn mexico_basin_ohm_anomalies_are_fixed() {
        let mut sites = Vec::new();
        let (_mapped, _overrides) = load(&mut sites);
        let tlayacapan = sites
            .iter()
            .find(|s| s.ohm_id == Some(8_564_720_284))
            .expect("Tlayacapan");
        assert_eq!(tlayacapan.name, "Tlayacapan");

        let tlatelolco = sites
            .iter()
            .find(|s| s.ohm_id == Some(8_564_720_296))
            .expect("Tlatelolco");
        assert!(tlatelolco.occupied(YearsBp::of_year(1526)));
        assert!(tlatelolco.occupied(YearsBp::of_year(1776)));

        let tlahuac = sites
            .iter()
            .find(|s| s.ohm_id == Some(8_538_835_964))
            .expect("Tláhuac");
        assert!(tlahuac.occupied(YearsBp::of_year(1526)));
        assert!(tlahuac.occupied(YearsBp::of_year(1776)));
        assert!(tlahuac.occupied(YearsBp::of_year(1929)));
    }
}
