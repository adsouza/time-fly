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
    /// Area reported for the site (ha), when known.
    pub area_ha: Option<f32>,
    pub pleiades_id: Option<u32>,
    /// Period-specific geographic names, narrowest attestation first.
    pub names: Vec<(YearsBp, YearsBp, String)>,
    /// Each occupation phase as `(start, end)`: the start the older age.
    pub phases: Vec<(YearsBp, YearsBp)>,
    /// Its culture, which picks its kit.
    pub culture: String,
}

impl DocumentedSite {
    // Pleiades attests whole calendar years, including the last year of a period.
    fn attestation_age(&self, age: YearsBp) -> YearsBp {
        if self.pleiades_id.is_some() {
            YearsBp(age.0.ceil())
        } else {
            age
        }
    }

    /// Whether one of its phases holds `age` (both ends included).
    pub fn occupied(&self, age: YearsBp) -> bool {
        let age = self.attestation_age(age);
        self.phases
            .iter()
            .any(|&(start, end)| age.0 <= start.0 && age.0 >= end.0)
    }

    /// The name attested at this age, or the catalogue label.
    pub fn name_at(&self, age: YearsBp) -> &str {
        let age = self.attestation_age(age);
        self.names
            .iter()
            .find(|(start, end, _)| age <= *start && age >= *end)
            .map_or(&self.name, |(_, _, name)| name)
    }

    /// One hectare represents a village when Pleiades gives no measured footprint.
    pub fn layout_area_ha(&self) -> f32 {
        self.area_ha.unwrap_or(1.0)
    }

    /// Its tier by area: under 3 ha a village, 3–10 ha a market town, otherwise a town.
    pub fn tier(&self) -> Tier {
        if self.layout_area_ha() < MARKET_TOWN_HA {
            Tier::Village
        } else if self.layout_area_ha() < TOWN_HA {
            Tier::MarketTown
        } else {
            Tier::Town
        }
    }

    /// Whether it is a chosen city (M6, O11): laid out on the Harappan cities' plan
    /// ([`super::city`]) until then.
    pub fn city(&self) -> bool {
        self.pleiades_id.is_none() && self.layout_area_ha() >= CITY_HA
    }

    /// The radius (m) of a disc of its area.
    pub fn radius_m(&self) -> f64 {
        (f64::from(self.layout_area_ha()) * 1e4 / std::f64::consts::PI).sqrt()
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
/// A table may instead give half-open calendar-year intervals in `years_ce`.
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
        if let Some(years) = s.get("years_ce") {
            if s.get("phases").is_some() {
                return Err(refuse("multiple phase calendars"));
            }
            for pair in years.as_array().ok_or_else(|| refuse("years_ce"))? {
                let [start, end]: [i32; 2] =
                    serde_json::from_value(pair.clone()).map_err(|_| refuse("calendar years"))?;
                if start >= end {
                    return Err(refuse("empty or reversed calendar years"));
                }
                // Ages run backwards. Store the first representable age inside the
                // exclusive end so occupied() can use its inclusive interval comparison.
                let age = |year| f64::from(crate::deep_time::PRESENT_YEAR_CE) - f64::from(year);
                phases.push((YearsBp(age(start)), YearsBp(age(end).next_up())));
            }
        } else {
            for p in s["phases"].as_array().ok_or_else(|| refuse("phases"))? {
                let (Some(start), Some(end)) = (p[0].as_f64(), p[1].as_f64()) else {
                    return Err(refuse("phase"));
                };
                if start < end {
                    return Err(refuse("a phase ending before it starts"));
                }
                phases.push((bce_age(start), bce_age(end)));
            }
        }
        if phases.is_empty() {
            return Err(refuse("no phase"));
        }
        if s["source"].as_str().is_none_or(|t| t.trim().is_empty()) {
            return Err(refuse("no source"));
        }
        out.push(DocumentedSite {
            centre: latlon_to_geo(lat, lon),
            area_ha: Some(area_ha),
            pleiades_id: None,
            names: Vec::new(),
            phases,
            culture: s["culture"].as_str().unwrap_or("").to_string(),
            name,
        });
    }
    Ok(out)
}

#[derive(serde::Deserialize)]
struct GazetteerSite {
    pleiades_id: u32,
    name: String,
    lat: f64,
    lon: f64,
    area_ha: Option<f32>,
    phases: Vec<[f64; 2]>,
    names: Vec<(f64, f64, String)>,
}

struct Catalogue {
    sites: Vec<DocumentedSite>,
    curated: usize,
    max_gazetteer_radius_m: f64,
}

static CATALOGUE: std::sync::OnceLock<Catalogue> = std::sync::OnceLock::new();

fn catalogue() -> &'static Catalogue {
    CATALOGUE.get_or_init(|| {
        let mut sites: Vec<_> = [
            include_str!("../../../../data/culture/sites/indus.json"),
            include_str!("../../../../data/culture/sites/precolonial_capitals.json"),
            include_str!("../../../../data/culture/sites/royal_precincts.json"),
            include_str!("../../../../data/culture/sites/americas.json"),
            include_str!("../../../../data/culture/sites/port_quarters.json"),
            include_str!("../../../../data/culture/sites/asian_trade_centres.json"),
            include_str!("../../../../data/culture/sites/jericho.json"),
            include_str!("../../../../data/culture/sites/nile_centres.json"),
            include_str!("../../../../data/culture/sites/neva_estuary.json"),
        ]
        .into_iter()
        .flat_map(|t| sites_from_json(t).expect("the shipped site table"))
        .collect();
        let curated = sites.len();
        #[derive(serde::Deserialize)]
        struct Table {
            sites: Vec<GazetteerSite>,
        }
        let table: Table =
            serde_json::from_str(crate::packed::packed_text!("culture/sites/pleiades.json"))
                .expect("the baked Pleiades catalogue");
        sites.extend(table.sites.into_iter().map(|s| {
            DocumentedSite {
                name: s.name,
                centre: latlon_to_geo(s.lat, s.lon),
                area_ha: s.area_ha,
                phases: s
                    .phases
                    .into_iter()
                    .map(|[a, b]| (bce_age(a), bce_age(b)))
                    .collect(),
                culture: String::new(),
                pleiades_id: Some(s.pleiades_id),
                names: s
                    .names
                    .into_iter()
                    .map(|(a, b, n)| (bce_age(a), bce_age(b), n))
                    .collect(),
            }
        }));
        let max_gazetteer_radius_m = sites[curated..]
            .iter()
            .map(DocumentedSite::radius_m)
            .fold(0., f64::max);
        Catalogue {
            sites,
            curated,
            max_gazetteer_radius_m,
        }
    })
}

pub fn shipped_sites() -> &'static [DocumentedSite] {
    &catalogue().sites
}

/// Curated layouts have priority over the population-derived city footprints.
pub fn curated_sites() -> &'static [DocumentedSite] {
    &catalogue().sites[..catalogue().curated]
}

/// A tile only projects the gazetteer latitude band within its reach. Curated rows
/// and caller-supplied slices retain their original indices and order.
pub(super) fn nearby_indices(
    sites: &[DocumentedSite],
    latitude: f64,
    reach_m: f64,
) -> impl Iterator<Item = usize> {
    let Some(cat) = CATALOGUE
        .get()
        .filter(|c| std::ptr::eq(sites, c.sites.as_slice()))
    else {
        return (0..sites.len()).chain(0..0);
    };
    let rows = &sites[cat.curated..];
    let angle = (reach_m + cat.max_gazetteer_radius_m * std::f64::consts::SQRT_2)
        / (crate::geo::EARTH_RADIUS_KM * 1000.);
    let lower = (latitude - angle).max(-std::f64::consts::FRAC_PI_2).sin();
    let upper = (latitude + angle).min(std::f64::consts::FRAC_PI_2).sin();
    let start = rows.partition_point(|s| s.centre.0.z < lower);
    let end = rows.partition_point(|s| s.centre.0.z <= upper);
    (0..cat.curated).chain(cat.curated + start..cat.curated + end)
}
