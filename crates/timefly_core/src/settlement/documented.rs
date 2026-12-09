//! Documented sites (O15, D7): towns placed where they stood, from a cited table compiled by the
//! bake (`timefly-bake sites`, `data/culture/sites/indus.csv`).

use crate::deep_time::{YearsBp, bce_age};
use crate::geo::{GeoDir, latlon_to_geo};
use crate::settlement::Tier;
use crate::settlement::params::{CITY_HA, MARKET_TOWN_HA, TOWN_HA};

/// One documented site.
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentedSite {
    pub name: String,
    pub centre: GeoDir,
    /// The excavated or surveyed area (ha).
    pub area_ha: f32,
    /// Each occupation phase as `(start, end)`: the start the older age.
    pub phases: Vec<(YearsBp, YearsBp)>,
    /// Its culture, which picks its kit.
    pub culture: String,
}

impl DocumentedSite {
    /// Whether one of its phases holds `age` (both ends included).
    pub fn occupied(&self, age: YearsBp) -> bool {
        self.phases
            .iter()
            .any(|&(start, end)| age.0 <= start.0 && age.0 >= end.0)
    }

    /// Its tier by area: under 3 ha a village, 3–10 ha a market town, otherwise a town.
    pub fn tier(&self) -> Tier {
        if self.area_ha < MARKET_TOWN_HA {
            Tier::Village
        } else if self.area_ha < TOWN_HA {
            Tier::MarketTown
        } else {
            Tier::Town
        }
    }

    /// Whether it is a chosen city (M6, O11): laid out on the Harappan cities' plan
    /// ([`super::city`]) until then.
    pub fn city(&self) -> bool {
        self.area_ha >= CITY_HA
    }

    /// The radius (m) of a disc of its area.
    pub fn radius_m(&self) -> f64 {
        (f64::from(self.area_ha) * 1e4 / std::f64::consts::PI).sqrt()
    }
}

/// Why a site table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum SitesError {
    Malformed(String),
    Site(String, &'static str),
}

/// Parses a compiled site table: `{ "sites": [{ "name", "lat", "lon", "area_ha", "phases":
/// [[start_bce, end_bce], ...], "culture", "source" }] }`. Every site needs coordinates in
/// range, a positive area, at least one phase (start before end) and a source.
pub fn sites_from_json(text: &str) -> Result<Vec<DocumentedSite>, SitesError> {
    let bad = |what: &str| SitesError::Malformed(what.to_string());
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| SitesError::Malformed(e.to_string()))?;
    let mut out = Vec::new();
    for s in value["sites"].as_array().ok_or_else(|| bad("sites"))? {
        let name = s["name"].as_str().ok_or_else(|| bad("name"))?.to_string();
        let refuse = |why: &'static str| SitesError::Site(name.clone(), why);
        let lat = s["lat"].as_f64().ok_or_else(|| refuse("latitude"))?;
        let lon = s["lon"].as_f64().ok_or_else(|| refuse("longitude"))?;
        if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
            return Err(refuse("coordinates out of range"));
        }
        let area_ha = s["area_ha"]
            .as_f64()
            .filter(|a| *a > 0.0)
            .ok_or_else(|| refuse("area"))? as f32;
        let mut phases = Vec::new();
        for p in s["phases"].as_array().ok_or_else(|| refuse("phases"))? {
            let (Some(start), Some(end)) = (p[0].as_f64(), p[1].as_f64()) else {
                return Err(refuse("phase"));
            };
            if start < end {
                return Err(refuse("a phase ending before it starts"));
            }
            phases.push((bce_age(start), bce_age(end)));
        }
        if phases.is_empty() {
            return Err(refuse("no phase"));
        }
        if s["source"].as_str().is_none_or(|t| t.trim().is_empty()) {
            return Err(refuse("no source"));
        }
        out.push(DocumentedSite {
            centre: latlon_to_geo(lat, lon),
            area_ha,
            phases,
            culture: s["culture"].as_str().unwrap_or("").to_string(),
            name,
        });
    }
    Ok(out)
}

/// The compiled-in documented sites (`data/culture/sites/indus.json`, baked from `indus.csv`,
/// then `americas.json`: Cahokia and the Lenape villages), parsed once.
pub fn shipped_sites() -> &'static [DocumentedSite] {
    static DATA: std::sync::OnceLock<Vec<DocumentedSite>> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        [
            include_str!("../../../../data/culture/sites/indus.json"),
            include_str!("../../../../data/culture/sites/americas.json"),
        ]
        .into_iter()
        .flat_map(|t| sites_from_json(t).expect("the shipped site table"))
        .collect()
    })
}
