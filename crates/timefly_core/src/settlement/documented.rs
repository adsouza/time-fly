//! Documented sites (O15, D7): towns placed where they stood, from a cited table compiled by the
//! bake (`timefly-bake sites`, `data/culture/sites/indus.csv`).

use crate::deep_time::{YearCe, YearsBp, bce_age};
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
    /// Excavated dwellings establish ice-free ground at the centre during these phases.
    pub ice_free_centre: bool,
    pub pleiades_id: Option<u32>,
    /// Stable OHM identity shared by dated versions of the same settlement.
    pub ohm_id: Option<u64>,
    /// Which of the Franciscans' towns it is, if any ([`super::friaries`]).
    pub friary_town: Option<u16>,
    /// Period-specific geographic names, narrowest attestation first.
    pub names: Vec<(YearsBp, YearsBp, String)>,
    /// Each occupation phase as `(start, end)`: the start the older age.
    pub phases: Vec<(YearsBp, YearsBp)>,
    /// Its culture, which picks its kit.
    pub culture: String,
}

impl DocumentedSite {
    pub(super) fn gazetteer(&self) -> bool {
        self.pleiades_id.is_some() || self.ohm_id.is_some() || self.friary_town.is_some()
    }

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
        // OHM node 8372709808 (蓟城/幽州/燕京) places pre-Ming Beijing at Tiananmen,
        // ~4.1 km northeast of Guang'anmen. Superseded by the relocated recorded city series.
        if self.ohm_id == Some(8_372_709_808) && age.date() < YearCe(1368.0) {
            return false;
        }
        if let Some(intervals) = self
            .pleiades_id
            .and_then(|id| CATALOGUE.get()?.overrides.get(&id))
        {
            let year = age.date();
            if intervals
                .iter()
                .any(|&[start, end]| year >= YearCe(start) && year < YearCe(end))
            {
                return false;
            }
        }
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

    /// One hectare represents a village when the gazetteer gives no measured footprint.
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
    /// ([`super::city::harappan`]) until then.
    pub fn city(&self) -> bool {
        !self.gazetteer() && self.layout_area_ha() >= CITY_HA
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
                let age = |year| crate::deep_time::YearsBp::of_year(year).0;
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
            ice_free_centre: match s.get("ice_free_centre") {
                Some(value) => value.as_bool().ok_or_else(|| refuse("ice_free_centre"))?,
                None => false,
            },
            pleiades_id: None,
            ohm_id: None,
            friary_town: None,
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
    mapped: Vec<super::ohm::DatedFootprint>,
    overrides: super::ohm::Overrides,
    max_gazetteer_radius_m: f64,
    bins: crate::cell_map::CellMap<(i32, i32), Vec<usize>>,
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
            include_str!("../../../../data/culture/sites/historical_centres.json"),
            include_str!("../../../../data/culture/sites/beirut.json"),
            include_str!("../../../../data/culture/sites/plovdiv.json"),
            include_str!("../../../../data/culture/sites/nile_centres.json"),
            include_str!("../../../../data/culture/sites/neva_estuary.json"),
            include_str!("../../../../data/culture/sites/frontier_towns.json"),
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
                ice_free_centre: false,
                phases: s
                    .phases
                    .into_iter()
                    .map(|[a, b]| (bce_age(a), bce_age(b)))
                    .collect(),
                culture: String::new(),
                pleiades_id: Some(s.pleiades_id),
                ohm_id: None,
                friary_town: None,
                names: s
                    .names
                    .into_iter()
                    .map(|(a, b, n)| (bce_age(a), bce_age(b), n))
                    .collect(),
            }
        }));
        let (mapped, mut overrides) = super::ohm::load(&mut sites);
        // Pleiades 314921 spans several broad periods. Don't put a fallback
        // village back on Byrsa between the two phases in cities/histories.json.
        overrides.entry(314921).or_default().push([-145., -28.]);
        let mut gazetteers = sites.split_off(curated);
        super::friaries::settle(&mut gazetteers);
        sites.append(&mut gazetteers);
        sites[curated..].sort_by(|a, b| a.centre.0.z.total_cmp(&b.centre.0.z));
        let max_gazetteer_radius_m = sites[curated..]
            .iter()
            .map(DocumentedSite::radius_m)
            .fold(0., f64::max);
        let mut bins = crate::cell_map::CellMap::<_, Vec<_>>::default();
        for (i, site) in sites.iter().enumerate().skip(curated) {
            let (lat, lon) = crate::geo::geo_to_latlon(site.centre);
            bins.entry((lat.floor() as i32, (lon.floor() as i32).rem_euclid(360)))
                .or_default()
                .push(i);
        }
        Catalogue {
            sites,
            curated,
            mapped,
            overrides,
            max_gazetteer_radius_m,
            bins,
        }
    })
}

pub(super) fn mapped_settlements() -> &'static [super::ohm::DatedFootprint] {
    &catalogue().mapped
}

pub fn shipped_sites() -> &'static [DocumentedSite] {
    &catalogue().sites
}

/// One historical settlement marker candidate on the globe or in a region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HistoricalMarker {
    pub centre: GeoDir,
    /// Cartographic priority: 0 for an ordinary site, >= 1 for a documented city or its
    /// recorded population at the requested age.
    pub priority: u32,
    /// True when the settlement has high-fidelity historic representation standing at this
    /// instant (traced city walls, surveyed painted canals, custom rooftop fabric such as
    /// Yazd's badgirs, Harappan planned cities, or urban architectural landmarks).
    pub detailed: bool,
}

const DETAILED_ANCHOR_MAX_M: f64 = 12_000.0;

fn nearest_active_city(
    active: &[(&super::recorded::RecordedCity, u32)],
    anchor: [f64; 2],
    max_m: f64,
) -> Option<usize> {
    let mut best: Option<(f64, usize)> = None;
    for (i, &(city, _)) in active.iter().enumerate() {
        let mid_lat = 0.5 * (city.lat_deg + anchor[0]);
        let dy = (city.lat_deg - anchor[0]) * 111_195.0;
        let dx = (city.lon_deg - anchor[1]) * 111_195.0 * mid_lat.to_radians().cos();
        let d = dy.hypot(dx);
        if d <= max_m && best.is_none_or(|(best_d, _)| d < best_d) {
            best = Some((d, i));
        }
    }
    best.map(|(_, i)| i)
}

fn mark_nearest_landmarks(
    active: &[(&super::recorded::RecordedCity, u32)],
    age: YearsBp,
    detailed: &mut [bool],
) {
    for entry in &crate::landmarks::table::shipped().entries {
        if entry.outside_city || crate::landmarks::standing_at(entry, age).is_none() {
            continue;
        }
        if let Some(i) = nearest_active_city(active, entry.anchor, DETAILED_ANCHOR_MAX_M) {
            detailed[i] = true;
        }
    }
}

fn mark_nearest_canals(
    active: &[(&super::recorded::RecordedCity, u32)],
    year: crate::deep_time::CalendarYear,
    detailed: &mut [bool],
) {
    let courses = crate::landmarks::canals::shipped_courses();
    for reach in crate::landmarks::canals::table().reaches() {
        if !reach.painted || crate::landmarks::canals::look_at(reach, year).is_none() {
            continue;
        }
        let Some(course) = courses.get(&reach.id) else {
            continue;
        };
        let mid = course.points[course.points.len() / 2];
        if let Some(i) = nearest_active_city(active, mid, DETAILED_ANCHOR_MAX_M) {
            detailed[i] = true;
        }
    }
}

// Keep one marker for Mesa Verde, using the main dwelling until it falls
// into ruin. The models supply the houses without a city on top of the mesa.
fn cliff_village(age: YearsBp) -> Option<GeoDir> {
    crate::landmarks::table::shipped()
        .entries
        .iter()
        .filter(|e| e.inhabited_cliff_dwelling_at(age))
        .min_by_key(|e| e.rank)
        .map(|e| latlon_to_geo(e.anchor[0], e.anchor[1]))
}

/// What marks a settlement at an instant.
enum Evidence {
    Site(&'static DocumentedSite),
    Mapped(&'static super::ohm::DatedFootprint),
    CliffVillage(GeoDir),
    /// A recorded city and its people.
    City(&'static super::recorded::RecordedCity, u32),
}

impl Evidence {
    fn centre(&self) -> GeoDir {
        match self {
            Evidence::Site(site) => site.centre,
            Evidence::Mapped(fp) => latlon_to_geo(fp.at[0], fp.at[1]),
            Evidence::CliffVillage(centre) => *centre,
            Evidence::City(city, _) => city.centre,
        }
    }

    /// Cartographic priority only: an ordinary site scores zero, a documented city at least
    /// one, and a city with a population record its population at the requested age.
    fn priority(&self) -> u32 {
        match self {
            Evidence::Site(site) => u32::from(site.city()),
            Evidence::Mapped(_) => 0,
            Evidence::CliffVillage(_) => 1,
            Evidence::City(_, people) => *people,
        }
    }
}

/// Every settlement with evidence at `age`: the one list the markers are made from. OHM
/// polygons live outside the point catalogue, and recorded population series can also supply a
/// centre during years when the archaeological gazetteers have no entry.
fn evidence(age: YearsBp) -> impl Iterator<Item = Evidence> {
    let year = age.date();
    let sites = shipped_sites()
        .iter()
        .filter(move |site| site.occupied(age))
        .map(Evidence::Site);
    let mapped = mapped_settlements()
        .iter()
        .filter(move |fp| fp.start <= year && year < fp.end)
        .map(Evidence::Mapped);
    let cities = super::recorded::shipped_cities()
        .iter()
        .filter_map(move |city| {
            let people = city.people_at(age)?;
            (people >= 1.0).then_some(Evidence::City(city, people as u32))
        });
    sites
        .chain(mapped)
        .chain(cliff_village(age).map(Evidence::CliffVillage))
        .chain(cities)
}

/// Historical settlement markers with cartographic priority and high-fidelity status at `age`.
pub fn historical_markers(age: YearsBp) -> Vec<HistoricalMarker> {
    let year = age.date();
    let found: Vec<Evidence> = evidence(age).collect();
    let active: Vec<_> = found
        .iter()
        .filter_map(|e| match e {
            Evidence::City(city, people) => Some((*city, *people)),
            _ => None,
        })
        .collect();
    let mut detailed_city: Vec<bool> = active
        .iter()
        .map(|&(city, _)| {
            super::city::has_traced_wall_at(city, year)
                || super::city::has_historic_quarter_at(year, city.lat_deg, city.lon_deg)
                || super::city::badgir_chance(city.lat_deg, city.lon_deg, year) > 0.0
        })
        .collect();
    mark_nearest_landmarks(&active, age, &mut detailed_city);
    mark_nearest_canals(&active, age.year(), &mut detailed_city);
    let mut detailed_city = detailed_city.into_iter();

    found
        .iter()
        .map(|e| {
            let walled = |lat, lon| super::city::standalone_traced_wall_holds(lat, lon, year);
            HistoricalMarker {
                centre: e.centre(),
                priority: e.priority(),
                detailed: match e {
                    Evidence::Site(site) => {
                        let (lat, lon) = crate::geo::geo_to_latlon(site.centre);
                        site.city() || walled(lat, lon)
                    }
                    Evidence::Mapped(fp) => walled(fp.at[0], fp.at[1]),
                    Evidence::CliffVillage(_) => true,
                    Evidence::City(..) => detailed_city.next().unwrap_or(false),
                },
            }
        })
        .collect()
}

/// Centres with settlement evidence at this instant, for the historical flight markers.
pub fn historical_centres(age: YearsBp) -> impl Iterator<Item = GeoDir> {
    evidence(age).map(|e| e.centre())
}

/// The markers' centres and cartographic priorities, without the costlier high-fidelity status.
pub fn historical_marker_sites(age: YearsBp) -> impl Iterator<Item = (GeoDir, u32)> {
    evidence(age).map(|e| (e.centre(), e.priority()))
}

/// Curated layouts have priority over the population-derived city footprints.
pub fn curated_sites() -> &'static [DocumentedSite] {
    &catalogue().sites[..catalogue().curated]
}

/// A spherical cap intersects a few one-degree bins. Wrap their longitudes at the
/// antimeridian and include every longitude if the cap reaches a pole.
pub(super) fn nearby_indices(
    sites: &[DocumentedSite],
    centre: GeoDir,
    reach_m: f64,
) -> impl Iterator<Item = usize> {
    let Some(cat) = CATALOGUE
        .get()
        .filter(|c| std::ptr::eq(sites, c.sites.as_slice()))
    else {
        return (0..sites.len()).chain(Vec::new());
    };
    let angle = (reach_m + cat.max_gazetteer_radius_m * std::f64::consts::SQRT_2)
        / (crate::geo::EARTH_RADIUS_KM * 1000.);
    let (lat, lon) = crate::geo::geo_to_latlon(centre);
    let lower = (lat - angle.to_degrees()).max(-90.).floor() as i32;
    let upper = (lat + angle.to_degrees()).min(90.).floor() as i32;
    let (left, right) = if lat.abs() + angle.to_degrees() >= 90. {
        (0, 359)
    } else {
        let delta = (angle.sin() / lat.to_radians().cos())
            .clamp(-1., 1.)
            .asin()
            .to_degrees();
        ((lon - delta).floor() as i32, (lon + delta).floor() as i32)
    };
    let mut near = Vec::new();
    for row in lower..=upper {
        for col in left..=right {
            if let Some(indices) = cat.bins.get(&(row, col.rem_euclid(360))) {
                near.extend_from_slice(indices);
            }
        }
    }
    near.sort_unstable();
    (0..cat.curated).chain(near)
}
