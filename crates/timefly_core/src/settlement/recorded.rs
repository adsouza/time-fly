//! Recorded cities: every city with a population on record, and how many people lived in it in
//! any year (the dense city fabric's first step). The table is Chandler's (1987) and Modelski's
//! (2003) as Reba, Reitsma and Seto (2016) digitised them, compiled by the bake
//! (`timefly-bake cities`, `data/culture/cities/cities.json`).
//!
//! - **Between two records** the population runs on a log scale from one figure to the next, or
//!   straight where one of them is 0 (the city stood empty). Records farther apart than
//!   [`MAX_GAP_YEARS`] are not joined: each holds for [`HOLD_YEARS`] toward the other, and
//!   between those the record is silent. A documented occupation can opt into interpolation
//!   across a longer gap within its own historical bounds.
//! - **Before the first record** the city grows in: over [`LEAD_YEARS`] back from it the
//!   population falls on a log scale to [`LEAD_FLOOR_PEOPLE`], and before that the record is
//!   silent. A sourced growth phase uses its own span from the documented start to the first
//!   observation. A town first listed in 1900 (Chandler lists only the larger towns of each year, and
//!   Bournemouth was founded in 1810) is no city in 1776. **After the last record** the last figure
//!   holds for [`HOLD_YEARS`], except that a city recorded from [`LIVING_FROM_YEAR`] on holds to
//!   the present (the tables stop at 1975 and 2000; the modern stops take their outlines from
//!   GHSL).
//! - Where the record is silent the city is not a recorded city: the lattice draws whatever
//!   HYDE's density puts there.

use crate::deep_time::{CalendarYear, YearsBp};
use crate::geo::{EARTH_RADIUS_KM, GeoDir, latlon_to_geo};

/// Records at most this many years apart are joined.
pub const MAX_GAP_YEARS: f64 = 300.0;
/// A record stands this many years beyond itself where no other record is near.
pub const HOLD_YEARS: f64 = 150.0;
/// A city grows in over this many years before its first record...
pub const LEAD_YEARS: f64 = 100.0;
/// ...from this many people.
pub const LEAD_FLOOR_PEOPLE: f64 = 2_000.0;
/// A city whose last record is from this year (CE) or later holds to the present.
pub const LIVING_FROM_YEAR: f64 = 1900.0;

/// A historically bounded occupation. Within it a documented town can have a footprint
/// below the general population threshold. The end year is exclusive.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Occupation {
    pub from: CalendarYear,
    pub until: Option<CalendarYear>,
    pub style: Option<super::Style>,
    pub wall: Option<String>,
    /// A surveyed urban extent can justify a density different from the regional norm.
    pub people_per_ha: Option<f64>,
    /// The year a second urban centre began sharing this city's population.
    pub secondary_centre: Option<SecondaryCentre>,
    /// A dated population estimate still needs to clear the era's cutoff. The older
    /// occupation records explicitly reconstruct a town even during its smaller phases.
    #[serde(default)]
    pub apply_population_threshold: bool,
    /// Independent historical evidence places the town here between sparse observations.
    #[serde(default)]
    pub interpolate_gaps: bool,
}

#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecondaryCentre {
    pub from: CalendarYear,
    pub at: [f64; 2],
}

/// A historical display name and the calendar-year instant it gave way to the next.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
struct FormerName {
    name: String,
    until: f64,
}

/// An earlier representative centre in a continuous metropolitan population series.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct EarlierCentre {
    at: [f64; 2],
    until: CalendarYear,
}

/// One recorded city.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordedCity {
    pub name: String,
    former_names: Vec<FormerName>,
    pub centre: GeoDir,
    pub lat_deg: f64,
    pub lon_deg: f64,
    /// The tables' certainty of its location: 1 sure, 2 likely, 3 approximate.
    pub certainty: u8,
    pub occupation: Option<Occupation>,
    /// Its populations as `(astronomical year, people)`, in year order, each year once.
    pub pop: Vec<(f64, f64)>,
    /// Modeled growth before the first observation, normally [`LEAD_YEARS`].
    lead_years: f64,
    /// Known span of the recorded settlement at this location, in calendar years.
    pub years: std::ops::Range<f64>,
}

impl RecordedCity {
    /// The name to display in the given calendar year. The catalog name still identifies
    /// the city for wall lookups, modern outlines and district layout seeds.
    pub fn name_in(&self, year: f64) -> &str {
        self.former_names
            .iter()
            .find(|former| year < former.until)
            .map_or(&self.name, |former| &former.name)
    }

    /// How many people lived in it in `year` (astronomical, CE), or `None` where the record is
    /// silent. A city standing empty is `Some(0.0)`.
    pub fn people_in(&self, year: f64) -> Option<f64> {
        if !self.years.contains(&year) {
            return None;
        }
        let pop = &self.pop;
        let (first, last) = (pop.first()?, pop.last()?);
        if year < first.0 {
            let t = (first.0 - year) / self.lead_years;
            if t > 1.0 {
                return None;
            }
            let floor = LEAD_FLOOR_PEOPLE.min(first.1);
            return Some(if floor > 0.0 {
                (first.1.ln() + t * (floor.ln() - first.1.ln())).exp()
            } else {
                first.1 * (1.0 - t)
            });
        }
        if year >= last.0 {
            let living = last.0 >= LIVING_FROM_YEAR;
            return (living || year - last.0 <= HOLD_YEARS).then_some(last.1);
        }
        let i = pop.partition_point(|&(y, _)| y <= year) - 1;
        let ((y0, p0), (y1, p1)) = (pop[i], pop[i + 1]);
        if year == y0 {
            return Some(p0);
        }
        if y1 - y0 > MAX_GAP_YEARS && !self.occupation.as_ref().is_some_and(|o| o.interpolate_gaps)
        {
            return if year - y0 <= HOLD_YEARS {
                Some(p0)
            } else if y1 - year <= HOLD_YEARS {
                Some(p1)
            } else {
                None
            };
        }
        let t = (year - y0) / (y1 - y0);
        if p0 == p1 {
            return Some(p0);
        }
        Some(if p0 > 0.0 && p1 > 0.0 {
            (p0.ln() + t * (p1.ln() - p0.ln())).exp()
        } else {
            p0 + t * (p1 - p0)
        })
    }

    /// How many people lived in it at `age`.
    pub fn people_at(&self, age: YearsBp) -> Option<f64> {
        self.people_in(age.calendar_year())
    }
}

/// Why a city table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum CitiesError {
    Malformed(String),
    City(String, &'static str),
}

/// Parses a compiled city table: `{ "cities": [{ "name", "lat", "lon", "certainty", "pop":
/// [[year, people], ...] }] }`. Every city needs coordinates in range and at least one figure,
/// none negative, its years rising.
pub fn cities_from_json(text: &str) -> Result<Vec<RecordedCity>, CitiesError> {
    let bad = |what: &str| CitiesError::Malformed(what.to_string());
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| CitiesError::Malformed(e.to_string()))?;
    let mut out = Vec::new();
    for c in value["cities"].as_array().ok_or_else(|| bad("cities"))? {
        let name = c["name"].as_str().ok_or_else(|| bad("name"))?.to_string();
        let refuse = |why: &'static str| CitiesError::City(name.clone(), why);
        let lat = c["lat"].as_f64().ok_or_else(|| refuse("latitude"))?;
        let lon = c["lon"].as_f64().ok_or_else(|| refuse("longitude"))?;
        if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
            return Err(refuse("coordinates out of range"));
        }
        // Modern GHSL grids keep their baked frames. Historical districts can instead grow
        // around the old town centre when the source point describes the later metropolis.
        let [lat, lon] = match c.get("historical_at") {
            Some(point) => serde_json::from_value::<[f64; 2]>(point.clone())
                .ok()
                .filter(|[lat, lon]| (-90.0..=90.0).contains(lat) && (-180.0..=180.0).contains(lon))
                .ok_or_else(|| refuse("historical coordinates"))?,
            None => [lat, lon],
        };
        let certainty = c["certainty"].as_u64().unwrap_or(1).clamp(1, 3) as u8;
        let mut pop: Vec<(f64, f64)> = Vec::new();
        for p in c["pop"].as_array().ok_or_else(|| refuse("pop"))? {
            let (Some(year), Some(people)) = (p[0].as_f64(), p[1].as_f64()) else {
                return Err(refuse("a figure"));
            };
            if people < 0.0 || !people.is_finite() {
                return Err(refuse("a negative figure"));
            }
            if pop.last().is_some_and(|&(y, _)| y >= year) {
                return Err(refuse("years out of order"));
            }
            pop.push((year, people));
        }
        if pop.is_empty() {
            return Err(refuse("no figure"));
        }
        let mut years = f64::NEG_INFINITY..f64::INFINITY;
        if let Some(bounds) = c.get("years") {
            let bounds = bounds
                .as_array()
                .filter(|v| v.len() == 2)
                .ok_or_else(|| refuse("years"))?;
            for (value, bound) in bounds.iter().zip([&mut years.start, &mut years.end]) {
                if !value.is_null() {
                    *bound = value.as_f64().ok_or_else(|| refuse("year boundary"))?;
                }
            }
        }
        let occupation = c
            .get("occupation")
            .map(|o| serde_json::from_value::<Occupation>(o.clone()))
            .transpose()
            .map_err(|_| refuse("occupation"))?;
        if let Some(o) = &occupation {
            if o.people_per_ha.is_some_and(|v| !v.is_finite() || v < 1.0) {
                return Err(refuse("invalid occupation density"));
            }
            if let Some(core) = &o.secondary_centre {
                let [lat, lon] = core.at;
                if !(-90.0..=90.0).contains(&lat)
                    || !(-180.0..=180.0).contains(&lon)
                    || core.from < o.from
                    || o.until.is_some_and(|end| core.from >= end)
                {
                    return Err(refuse("invalid secondary centre"));
                }
            }
            years.start = years.start.max(f64::from(o.from));
            if let Some(end) = o.until {
                years.end = years.end.min(f64::from(end));
            }
        }
        if !pop.iter().all(|(year, _)| years.contains(year)) {
            return Err(refuse("observation outside the settlement span"));
        }
        let lead_years = match c.get("grow_from_start").map(|v| v.as_bool()) {
            Some(Some(true)) if years.start.is_finite() && years.start < pop[0].0 => {
                pop[0].0 - years.start
            }
            None | Some(Some(false)) => LEAD_YEARS,
            _ => return Err(refuse("growth must start before the first observation")),
        };
        let former_names: Vec<FormerName> = match (c.get("former_name"), c.get("former_names")) {
            (Some(one), None) => {
                vec![serde_json::from_value(one.clone()).map_err(|_| refuse("former name"))?]
            }
            (None, Some(many)) => {
                serde_json::from_value(many.clone()).map_err(|_| refuse("former names"))?
            }
            (None, None) => Vec::new(),
            _ => return Err(refuse("duplicate name histories")),
        };
        if former_names
            .iter()
            .any(|n| n.name.trim().is_empty() || !n.until.is_finite())
            || former_names.windows(2).any(|w| w[0].until >= w[1].until)
        {
            return Err(refuse("invalid name history"));
        }
        let mut current = RecordedCity {
            lead_years,
            former_names,
            years,
            occupation,
            centre: latlon_to_geo(lat, lon),
            lat_deg: lat,
            lon_deg: lon,
            certainty,
            pop,
            name,
        };
        if let Some(earlier) = c.get("earlier_centres") {
            let centres: Vec<EarlierCentre> = serde_json::from_value(earlier.clone())
                .map_err(|_| CitiesError::City(current.name.clone(), "earlier centres"))?;
            for EarlierCentre {
                at: [lat, lon],
                until,
            } in centres
            {
                let until = f64::from(until);
                if !(-90.0..=90.0).contains(&lat)
                    || !(-180.0..=180.0).contains(&lon)
                    || until <= current.years.start
                    || until >= current.years.end
                {
                    return Err(CitiesError::City(
                        current.name.clone(),
                        "earlier centre span or location",
                    ));
                }
                // Each location sees the whole population series. The exclusive span selects
                // one footprint and preserves interpolation across a move between observations.
                out.push(RecordedCity {
                    centre: latlon_to_geo(lat, lon),
                    lat_deg: lat,
                    lon_deg: lon,
                    years: current.years.start..until,
                    ..current.clone()
                });
                current.years.start = until;
            }
        }
        out.push(current);
    }
    Ok(out)
}

/// The compiled-in recorded cities (`data/culture/cities/cities.json`), parsed once.
pub fn shipped_cities() -> &'static [RecordedCity] {
    static DATA: std::sync::OnceLock<Vec<RecordedCity>> = std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        cities_from_json(crate::packed::packed_text!("culture/cities/cities.json"))
            .expect("the shipped city table")
    })
}

/// The recorded cities of at least `min_people` at `age` whose centre lies within `radius_m`
/// of `dir` along the ground, with their people, nearest first.
pub fn cities_near(
    cities: &[RecordedCity],
    dir: GeoDir,
    radius_m: f64,
    age: YearsBp,
    min_people: f64,
) -> Vec<(&RecordedCity, f64)> {
    let mut near: Vec<(&RecordedCity, f64, f64)> = cities
        .iter()
        .filter_map(|c| {
            let angle = c.centre.0.dot(dir.0).clamp(-1.0, 1.0).acos();
            let d = angle * EARTH_RADIUS_KM * 1_000.0;
            if d > radius_m {
                return None;
            }
            let people = c.people_at(age)?;
            (people >= min_people).then_some((c, people, d))
        })
        .collect();
    near.sort_by(|a, b| a.2.total_cmp(&b.2));
    near.into_iter().map(|(c, p, _)| (c, p)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn city(pop: &[(f64, f64)]) -> RecordedCity {
        RecordedCity {
            lead_years: LEAD_YEARS,
            name: "Test".into(),
            former_names: Vec::new(),
            years: f64::NEG_INFINITY..f64::INFINITY,
            centre: latlon_to_geo(0.0, 0.0),
            lat_deg: 0.0,
            lon_deg: 0.0,
            certainty: 1,
            occupation: None,
            pop: pop.to_vec(),
        }
    }

    #[test]
    fn byzantion_and_constantinople_share_a_continuous_urban_history() {
        let places = shipped_cities();
        let early = places.iter().find(|c| c.name == "Byzantion").unwrap();
        let capital = places.iter().find(|c| c.name == "Istanbul").unwrap();
        assert!(early.people_in(-657.0).is_none());
        for year in -656..330 {
            assert!(early.people_in(f64::from(year)).is_some(), "{year}");
            assert!(capital.people_in(f64::from(year)).is_none(), "{year}");
        }
        assert!(early.people_in(330.0).is_none());
        for (year, people) in [
            (200, 36_000.0),
            (329, 25_000.0),
            (330, 25_000.0),
            (400, 150_000.0),
            (541, 500_000.0),
            (700, 70_000.0),
        ] {
            let city = if year < 330 { early } else { capital };
            assert_eq!(city.people_in(f64::from(year)), Some(people), "{year}");
        }
        assert_eq!(capital.name_in(330.0), "Constantinople");
        assert_eq!(capital.name_in(1929.99), "Constantinople");
        assert_eq!(capital.name_in(1930.0), "Istanbul");
    }

    #[test]
    fn petersburg_changes_its_name_without_splitting_its_population() {
        let city = shipped_cities()
            .iter()
            .find(|city| city.name == "Saint Petersburg")
            .unwrap();
        assert!(city.people_in(1702.99).is_none());
        assert!(city.people_in(1703.).is_some());
        assert_eq!(city.name_in(1776.), "Saint Petersburg");
        assert_eq!(city.name_in(1915.), "Petrograd");
        assert_eq!(city.name_in(1929.), "Leningrad");
        assert_eq!(city.name_in(1991.), "Leningrad");
        assert_eq!(city.name_in(1991.8), "Saint Petersburg");
        assert!(city.people_in(1923.99).is_some() && city.people_in(1924.01).is_some());
    }

    #[test]
    fn carthage_changes_plan_and_leaves_a_break_after_the_siege() {
        use crate::settlement::Style;
        use crate::settlement::city::footprint::eligible_record;
        use crate::settlement::documented::shipped_sites;
        let city = |year: i32| {
            let age = YearsBp::of_year(year);
            let mut records = shipped_cities()
                .iter()
                .filter(|c| c.name == "Carthage")
                .filter_map(|c| {
                    let people = c.people_at(age)?;
                    assert!(eligible_record(c, people, age));
                    Some(c.occupation.as_ref().unwrap().style.unwrap())
                });
            let first = records.next();
            assert_eq!(records.next(), None);
            first
        };
        let site = shipped_sites()
            .iter()
            .find(|s| s.pleiades_id == Some(314921))
            .unwrap();
        assert_eq!(city(-814), None);
        assert_eq!(city(-813), Some(Style::Hippodamian));
        assert_eq!(city(-146), Some(Style::Hippodamian));
        for year in [-145, -99, -29] {
            assert_eq!(city(year), None);
            assert!(!site.occupied(YearsBp::of_year(year)));
        }
        for year in [-28, 200, 697] {
            assert_eq!(city(year), Some(Style::Castrum));
        }
        assert_eq!(city(698), None);
        assert_eq!(city(2026), None);
    }

    #[test]
    fn jerusalem_contracts_in_the_year_of_each_destruction() {
        let people = |year: i32| {
            let mut cities = shipped_cities()
                .iter()
                .filter(|c| c.name == "Jerusalem")
                .filter_map(|c| c.people_in(f64::from(year)));
            let p = cities.next().unwrap();
            assert!(
                cities.next().is_none(),
                "overlapping Jerusalem records in {year}"
            );
            p
        };
        assert_eq!((people(-586), people(-585)), (6000., 500.));
        assert_eq!((people(69), people(70)), (20000., 3000.));
    }

    #[test]
    fn successive_centres_keep_the_population_series_across_moves() {
        let at = |name: &str, year: f64| {
            let mut active = shipped_cities()
                .iter()
                .filter(|c| c.name == name && c.people_in(year).is_some());
            let city = active.next().unwrap();
            assert!(
                active.next().is_none(),
                "{name} has overlapping centres in {year}"
            );
            city
        };
        let old = at("Kobe", 1867.99);
        let new = at("Kobe", 1868.0);
        assert_eq!(old.name_in(1776.0), "Hyōgo-no-tsu");
        assert_eq!([old.lat_deg, old.lon_deg], [34.6641, 135.1751]);
        assert_eq!(new.name_in(1868.0), "Kobe");
        assert_eq!(old.pop, new.pop);
        assert!(
            (old.people_in(1867.99).unwrap() / new.people_in(1868.0).unwrap() - 1.0).abs() < 0.001
        );
        let delhi = at("Delhi", 1526.0);
        assert_eq!(delhi.people_in(1526.0), Some(90_000.0));
        assert_eq!([delhi.lat_deg, delhi.lon_deg], [28.636, 77.245]);
        assert_eq!(at("Delhi", 1776.0).lat_deg, 28.6515);
        let mexico = at("Mexico City", 1520.0);
        assert_eq!(mexico.name_in(1520.0), "Tenochtitlan");
        assert_eq!(mexico.name_in(1526.0), "Mexico City");
        assert_eq!(mexico.people_in(1324.0), None);
    }

    #[test]
    fn neighbouring_records_join_on_a_log_scale() {
        let c = city(&[(1700.0, 100_000.0), (1800.0, 400_000.0)]);
        assert_eq!(c.people_in(1700.0), Some(100_000.0));
        let mid = c.people_in(1750.0).unwrap();
        assert!((mid - 200_000.0).abs() < 1.0, "{mid}");
        assert_eq!(c.people_in(1800.0), Some(400_000.0));
    }

    #[test]
    fn a_constant_population_at_the_cutoff_stays_exact() {
        let c = city(&[(700.0, 5_000.0), (900.0, 5_000.0)]);
        assert_eq!(c.people_in(800.0), Some(5_000.0));
    }

    #[test]
    fn an_empty_city_joins_straight() {
        let c = city(&[(1200.0, 100_000.0), (1300.0, 0.0), (1400.0, 50_000.0)]);
        assert_eq!(c.people_in(1250.0), Some(50_000.0));
        assert_eq!(c.people_in(1300.0), Some(0.0));
        assert_eq!(c.people_in(1350.0), Some(25_000.0));
    }

    #[test]
    fn far_apart_records_each_hold_then_the_record_is_silent() {
        let c = city(&[(-100.0, 30_000.0), (1200.0, 40_000.0)]);
        assert_eq!(c.people_in(0.0), Some(30_000.0));
        assert_eq!(c.people_in(600.0), None);
        assert_eq!(c.people_in(1100.0), Some(40_000.0));
    }

    #[test]
    fn a_city_grows_in_before_its_record_and_holds_after_it() {
        let ancient = city(&[
            (-1700.0, 60_000.0),
            (-1500.0, 100_000.0),
            (-300.0, 100_000.0),
        ]);
        let lead = ancient.people_in(-1750.0).unwrap();
        assert!(
            (lead - (60_000.0f64 * 2_000.0).sqrt()).abs() < 1.0,
            "{lead}"
        );
        assert_eq!(ancient.people_in(-1850.0), None);
        assert_eq!(ancient.people_in(-200.0), Some(100_000.0));
        assert_eq!(ancient.people_in(0.0), None);
        let living = city(&[(1900.0, 50_000.0)]);
        assert_eq!(living.people_in(2026.0), Some(50_000.0));
        assert_eq!(living.people_in(1776.0), None);
        assert!(living.people_in(1850.0).unwrap() < 20_000.0);
    }

    #[test]
    fn bad_tables_are_refused_by_city() {
        let one = |body: &str| cities_from_json(&format!("{{\"cities\": [{body}]}}"));
        assert!(matches!(
            one(r#"{"name":"A","lat":91,"lon":0,"pop":[[1,1]]}"#),
            Err(CitiesError::City(_, "coordinates out of range"))
        ));
        assert!(matches!(
            one(r#"{"name":"A","lat":1,"lon":0,"pop":[]}"#),
            Err(CitiesError::City(_, "no figure"))
        ));
        assert!(matches!(
            one(r#"{"name":"A","lat":1,"lon":0,"pop":[[5,1],[1,1]]}"#),
            Err(CitiesError::City(_, "years out of order"))
        ));
        assert!(matches!(
            one(r#"{"name":"A","lat":1,"lon":0,"pop":[[5,-1]]}"#),
            Err(CitiesError::City(_, "a negative figure"))
        ));
    }

    #[test]
    fn the_shipped_table_has_london_and_beijing_in_1776() {
        let all = shipped_cities();
        assert!(all.len() > 1_500);
        let at = |name: &str, lon_min: f64| {
            all.iter()
                .find(|c| c.name == name && c.lon_deg > lon_min)
                .and_then(|c| c.people_at(YearsBp::of_year(1776)))
                .unwrap()
        };
        let london = at("London", -10.0);
        let beijing = at("Beijing", 100.0);
        assert!((700_000.0..800_000.0).contains(&london), "{london}");
        assert!((900_000.0..1_100_000.0).contains(&beijing), "{beijing}");
    }

    #[test]
    fn big_cities_are_found_round_london_in_1776() {
        let london = latlon_to_geo(51.51, -0.12);
        let near = cities_near(
            shipped_cities(),
            london,
            50_000.0,
            YearsBp::of_year(1776),
            20_000.0,
        );
        assert_eq!(near.first().map(|(c, _)| c.name.as_str()), Some("London"));
        assert!(near.iter().all(|(c, _)| c.name != "Paris"));
    }

    #[test]
    fn planned_capitals_grow_from_construction_to_the_first_supported_estimate() {
        for (name, lon, start, first, population) in [
            ("Brasilia", -47.93, 1956.0, 1975.0, 763_000.0),
            ("Hyderabad", 78.47, 1591.0, 1600.0, 80_000.0),
        ] {
            let city = shipped_cities()
                .iter()
                .find(|c| c.name == name && (c.lon_deg - lon).abs() < 0.01)
                .unwrap();
            assert_eq!(city.people_in(start - 1.0), None);
            assert!((city.people_in(start).unwrap() - LEAD_FLOOR_PEOPLE).abs() < 1e-6);
            let halfway = city.people_in((start + first) / 2.0).unwrap();
            assert!((halfway - (LEAD_FLOOR_PEOPLE * population).sqrt()).abs() < 1e-6);
            assert_eq!(city.people_in(first), Some(population));
        }
        let sindh = shipped_cities()
            .iter()
            .find(|c| c.name == "Hyderabad" && c.lon_deg < 70.0)
            .unwrap();
        assert_eq!(sindh.pop, [(2000.0, 1_167_000.0)]);
    }

    #[test]
    fn american_records_hold_only_at_their_documented_places_and_dates() {
        let find = |name: &str| shipped_cities().iter().find(|c| c.name == name).unwrap();
        for name in ["Caracol", "Tikal", "Teotihuacan", "Tollan", "Tiahuanaco"] {
            assert_eq!(find(name).people_in(-499.0), None, "{name}");
        }
        let caracol = find("Caracol");
        assert!((caracol.lat_deg - 16.76).abs() < 0.01 && (caracol.lon_deg + 89.12).abs() < 0.01);
        assert!(caracol.people_in(750.0).unwrap() > 20_000.0);
        for (name, year) in [
            ("Cajamarquilla", 1526.),
            ("Teotihuacan", 750.),
            ("Teotihuacan", 850.),
            ("Guatemala City", 1526.),
            ("Gumarcaj", 1526.),
            ("Iximché", 1526.),
            ("Santiago de Almolonga", 1526.),
        ] {
            assert_eq!(find(name).people_in(year), None, "{name} in {year}");
        }
        assert!(find("Santiago de Almolonga").people_in(1527.).is_some());
        let cahokia = crate::settlement::shipped_sites()
            .iter()
            .find(|s| s.name == "Cahokia")
            .unwrap();
        assert!(cahokia.occupied(YearsBp::of_year(1026)));
    }
}
