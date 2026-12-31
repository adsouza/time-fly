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

use crate::deep_time::{CalendarYear, YearCe, YearsBp};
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
pub const LIVING_FROM_YEAR: YearCe = YearCe(1900.0);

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
    until: YearCe,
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
    /// The tables' other names for it.
    other_names: Vec<String>,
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
    pub years: std::ops::Range<YearCe>,
    /// The country the tables place it in (today's, as they name it), for its streets' style
    /// ([`super::city::street_detail::country_style`]).
    pub country: String,
}

impl RecordedCity {
    /// The name to display in the given calendar year. The catalog name still identifies
    /// the city for wall lookups, modern outlines and district layout seeds.
    pub fn name_in(&self, year: YearCe) -> &str {
        self.former_names
            .iter()
            .find(|former| year < former.until)
            .map_or(&self.name, |former| &former.name)
    }

    /// Every name on its record, of any year.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        let former = self.former_names.iter().map(|former| &former.name);
        std::iter::once(&self.name)
            .chain(&self.other_names)
            .chain(former)
            .map(String::as_str)
    }

    /// How many people lived in it in `year` (astronomical, CE), or `None` where the record is
    /// silent. A city standing empty is `Some(0.0)`.
    pub fn people_in(&self, year: YearCe) -> Option<f64> {
        if !self.years.contains(&year) {
            return None;
        }
        let pop = &self.pop;
        let (first, last) = (pop.first()?, pop.last()?);
        if year < YearCe(first.0) {
            let t = (first.0 - year.0) / self.lead_years;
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
        if year >= YearCe(last.0) {
            let living = YearCe(last.0) >= LIVING_FROM_YEAR;
            return (living || year.0 - last.0 <= HOLD_YEARS).then_some(last.1);
        }
        let i = pop.partition_point(|&(y, _)| YearCe(y) <= year) - 1;
        let ((y0, p0), (y1, p1)) = (pop[i], pop[i + 1]);
        if year == YearCe(y0) {
            return Some(p0);
        }
        if y1 - y0 > MAX_GAP_YEARS && !self.occupation.as_ref().is_some_and(|o| o.interpolate_gaps)
        {
            return if year.0 - y0 <= HOLD_YEARS {
                Some(p0)
            } else if y1 - year.0 <= HOLD_YEARS {
                Some(p1)
            } else {
                None
            };
        }
        let t = (year.0 - y0) / (y1 - y0);
        if p0 == p1 {
            return Some(p0);
        }
        Some(if p0 > 0.0 && p1 > 0.0 {
            (p0.ln() + t * (p1.ln() - p0.ln())).exp()
        } else {
            p0 + t * (p1 - p0)
        })
    }

    /// [`Self::people_in`], but growing in over [`HOLD_YEARS`] before a record that follows a
    /// silence, as before a first record, and not at that record's figure all the while. Handan's
    /// 615,000 of 1975 are no measure of the town of 1857.
    pub fn likely_people_in(&self, year: YearCe) -> Option<f64> {
        let people = self.people_in(year)?;
        let next = self.pop.partition_point(|&(y, _)| YearCe(y) <= year);
        let (Some(&(y1, p1)), Some(&(y0, _))) = (self.pop.get(next), self.pop[..next].last())
        else {
            return Some(people);
        };
        let interpolated = self.occupation.as_ref().is_some_and(|o| o.interpolate_gaps);
        if interpolated || y1 - y0 <= MAX_GAP_YEARS || year.0 - y0 <= HOLD_YEARS {
            return Some(people);
        }
        let floor = LEAD_FLOOR_PEOPLE.min(p1);
        if floor <= 0.0 {
            return Some(people);
        }
        Some(p1 * (floor / p1).powf((y1 - year.0) / HOLD_YEARS))
    }

    /// How many people lived in it at `age`.
    pub fn people_at(&self, age: YearsBp) -> Option<f64> {
        self.people_in(age.date())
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
        let entry = Entry { c, name };
        let city = entry.city()?;
        entry.split_by_centre(city, &mut out)?;
    }
    Ok(out)
}

/// Whether a latitude and longitude lie on the globe.
fn on_globe(lat: f64, lon: f64) -> bool {
    (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)
}

/// One city of a table being read, refusing by its name.
struct Entry<'a> {
    c: &'a serde_json::Value,
    name: String,
}

impl Entry<'_> {
    fn refuse(&self, why: &'static str) -> CitiesError {
        CitiesError::City(self.name.clone(), why)
    }

    /// The whole record, checked part by part in the order a reader meets them.
    fn city(&self) -> Result<RecordedCity, CitiesError> {
        let [lat, lon] = self.centre()?;
        let certainty = self.c["certainty"].as_u64().unwrap_or(1).clamp(1, 3) as u8;
        let pop = self.pop()?;
        let mut years = self.bounds()?;
        let occupation = self.occupation(&mut years)?;
        if !pop.iter().all(|(year, _)| years.contains(year)) {
            return Err(self.refuse("observation outside the settlement span"));
        }
        Ok(RecordedCity {
            lead_years: self.lead_years(&years, pop[0].0)?,
            other_names: self.other_names()?,
            former_names: self.former_names()?,
            years: YearCe(years.start)..YearCe(years.end),
            occupation,
            centre: latlon_to_geo(lat, lon),
            lat_deg: lat,
            lon_deg: lon,
            certainty,
            pop,
            name: self.name.clone(),
            country: self.c["country"].as_str().unwrap_or_default().to_owned(),
        })
    }

    fn centre(&self) -> Result<[f64; 2], CitiesError> {
        let lat = self.c["lat"]
            .as_f64()
            .ok_or_else(|| self.refuse("latitude"))?;
        let lon = self.c["lon"]
            .as_f64()
            .ok_or_else(|| self.refuse("longitude"))?;
        if !on_globe(lat, lon) {
            return Err(self.refuse("coordinates out of range"));
        }
        // Modern GHSL grids keep their baked frames. Historical districts can instead grow
        // around the old town centre when the source point describes the later metropolis.
        match self.c.get("historical_at") {
            Some(point) => serde_json::from_value::<[f64; 2]>(point.clone())
                .ok()
                .filter(|&[lat, lon]| on_globe(lat, lon))
                .ok_or_else(|| self.refuse("historical coordinates")),
            None => Ok([lat, lon]),
        }
    }

    fn pop(&self) -> Result<Vec<(f64, f64)>, CitiesError> {
        let mut pop: Vec<(f64, f64)> = Vec::new();
        for p in self.c["pop"].as_array().ok_or_else(|| self.refuse("pop"))? {
            let (Some(year), Some(people)) = (p[0].as_f64(), p[1].as_f64()) else {
                return Err(self.refuse("a figure"));
            };
            if people < 0.0 || !people.is_finite() {
                return Err(self.refuse("a negative figure"));
            }
            if pop.last().is_some_and(|&(y, _)| y >= year) {
                return Err(self.refuse("years out of order"));
            }
            pop.push((year, people));
        }
        if pop.is_empty() {
            return Err(self.refuse("no figure"));
        }
        Ok(pop)
    }

    /// The `years` field: a `[from, until]` pair, either end null for open.
    fn bounds(&self) -> Result<std::ops::Range<f64>, CitiesError> {
        let mut years = f64::NEG_INFINITY..f64::INFINITY;
        let Some(bounds) = self.c.get("years") else {
            return Ok(years);
        };
        let bounds = bounds
            .as_array()
            .filter(|v| v.len() == 2)
            .ok_or_else(|| self.refuse("years"))?;
        for (value, bound) in bounds.iter().zip([&mut years.start, &mut years.end]) {
            if !value.is_null() {
                *bound = value.as_f64().ok_or_else(|| self.refuse("year boundary"))?;
            }
        }
        Ok(years)
    }

    /// The occupation, which also narrows `years` to its own span.
    fn occupation(
        &self,
        years: &mut std::ops::Range<f64>,
    ) -> Result<Option<Occupation>, CitiesError> {
        let Some(o) = self.c.get("occupation") else {
            return Ok(None);
        };
        let o: Occupation =
            serde_json::from_value(o.clone()).map_err(|_| self.refuse("occupation"))?;
        if o.people_per_ha.is_some_and(|v| !v.is_finite() || v < 1.0) {
            return Err(self.refuse("invalid occupation density"));
        }
        if o.secondary_centre.as_ref().is_some_and(|core| {
            let [lat, lon] = core.at;
            !on_globe(lat, lon) || core.from < o.from || o.until.is_some_and(|end| core.from >= end)
        }) {
            return Err(self.refuse("invalid secondary centre"));
        }
        years.start = years.start.max(f64::from(o.from));
        if let Some(end) = o.until {
            years.end = years.end.min(f64::from(end));
        }
        Ok(Some(o))
    }

    fn lead_years(&self, years: &std::ops::Range<f64>, first: f64) -> Result<f64, CitiesError> {
        match self.c.get("grow_from_start").map(|v| v.as_bool()) {
            Some(Some(true)) if years.start.is_finite() && years.start < first => {
                Ok(first - years.start)
            }
            None | Some(Some(false)) => Ok(LEAD_YEARS),
            _ => Err(self.refuse("growth must start before the first observation")),
        }
    }

    fn other_names(&self) -> Result<Vec<String>, CitiesError> {
        match self.c.get("other") {
            Some(names) => {
                serde_json::from_value(names.clone()).map_err(|_| self.refuse("other names"))
            }
            None => Ok(Vec::new()),
        }
    }

    fn former_names(&self) -> Result<Vec<FormerName>, CitiesError> {
        let names: Vec<FormerName> = match (self.c.get("former_name"), self.c.get("former_names")) {
            (Some(one), None) => {
                vec![serde_json::from_value(one.clone()).map_err(|_| self.refuse("former name"))?]
            }
            (None, Some(many)) => {
                serde_json::from_value(many.clone()).map_err(|_| self.refuse("former names"))?
            }
            (None, None) => Vec::new(),
            _ => return Err(self.refuse("duplicate name histories")),
        };
        if names
            .iter()
            .any(|n| n.name.trim().is_empty() || !n.until.0.is_finite())
            || names.windows(2).any(|w| w[0].until >= w[1].until)
        {
            return Err(self.refuse("invalid name history"));
        }
        Ok(names)
    }

    /// Pushes the city, first split into one record per `earlier_centres` location.
    fn split_by_centre(
        &self,
        mut current: RecordedCity,
        out: &mut Vec<RecordedCity>,
    ) -> Result<(), CitiesError> {
        if let Some(earlier) = self.c.get("earlier_centres") {
            let centres: Vec<EarlierCentre> = serde_json::from_value(earlier.clone())
                .map_err(|_| self.refuse("earlier centres"))?;
            for EarlierCentre {
                at: [lat, lon],
                until,
            } in centres
            {
                let until = YearCe(f64::from(until));
                if !on_globe(lat, lon) || until <= current.years.start || until >= current.years.end
                {
                    return Err(self.refuse("earlier centre span or location"));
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
        Ok(())
    }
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

    #[test]
    fn a_figure_after_a_silence_is_grown_into() {
        let handan = city(&[(500.0, 200_000.0), (1975.0, 615_000.0)]);
        let likely = |y| handan.likely_people_in(YearCe(y));
        assert_eq!(handan.people_in(YearCe(1857.0)), Some(615_000.0));
        assert!(likely(1857.0) < Some(10_000.0), "{:?}", likely(1857.0));
        assert!((likely(1825.0).unwrap() - LEAD_FLOOR_PEOPLE).abs() < 1.0);
        for year in [500.0, 600.0, 1000.0, 1975.0, 2000.0] {
            assert_eq!(likely(year), handan.people_in(YearCe(year)), "{year}");
        }
    }

    fn city(pop: &[(f64, f64)]) -> RecordedCity {
        RecordedCity {
            lead_years: LEAD_YEARS,
            name: "Test".into(),
            other_names: Vec::new(),
            former_names: Vec::new(),
            years: YearCe::NEG_INFINITY..YearCe::INFINITY,
            centre: latlon_to_geo(0.0, 0.0),
            lat_deg: 0.0,
            lon_deg: 0.0,
            certainty: 1,
            occupation: None,
            pop: pop.to_vec(),
            country: String::new(),
        }
    }

    #[test]
    fn byzantion_and_constantinople_share_a_continuous_urban_history() {
        let places = shipped_cities();
        let early = places.iter().find(|c| c.name == "Byzantion").unwrap();
        let capital = places.iter().find(|c| c.name == "Istanbul").unwrap();
        assert!(early.people_in(YearCe(-657.0)).is_none());
        for year in -656..330 {
            assert!(early.people_in(YearCe::year(year)).is_some(), "{year}");
            assert!(capital.people_in(YearCe::year(year)).is_none(), "{year}");
        }
        assert!(early.people_in(YearCe(330.0)).is_none());
        for (year, people) in [
            (200, 36_000.0),
            (329, 25_000.0),
            (330, 25_000.0),
            (400, 150_000.0),
            (541, 500_000.0),
            (700, 70_000.0),
            (1203, 150_000.0),
            (1205, 65_000.0),
        ] {
            let city = if year < 330 { early } else { capital };
            assert_eq!(city.people_in(YearCe::year(year)), Some(people), "{year}");
        }
        assert_eq!(capital.name_in(YearCe(330.0)), "Constantinople");
        assert_eq!(capital.name_in(YearCe(1929.99)), "Constantinople");
        assert_eq!(capital.name_in(YearCe(1930.0)), "Istanbul");
    }

    #[test]
    fn petersburg_changes_its_name_without_splitting_its_population() {
        let city = shipped_cities()
            .iter()
            .find(|city| city.name == "Saint Petersburg")
            .unwrap();
        assert!(city.people_in(YearCe(1702.99)).is_none());
        assert!(city.people_in(YearCe(1703.)).is_some());
        assert_eq!(city.name_in(YearCe(1776.)), "Saint Petersburg");
        assert_eq!(city.name_in(YearCe(1915.)), "Petrograd");
        assert_eq!(city.name_in(YearCe(1929.)), "Leningrad");
        assert_eq!(city.name_in(YearCe(1991.)), "Leningrad");
        assert_eq!(city.name_in(YearCe(1991.8)), "Saint Petersburg");
        assert!(
            city.people_in(YearCe(1923.99)).is_some() && city.people_in(YearCe(1924.01)).is_some()
        );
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
                .filter_map(|c| c.people_in(YearCe::year(year)));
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
                .filter(|c| c.name == name && c.people_in(YearCe(year)).is_some());
            let city = active.next().unwrap();
            assert!(
                active.next().is_none(),
                "{name} has overlapping centres in {year}"
            );
            city
        };
        let old = at("Kobe", 1867.99);
        let new = at("Kobe", 1868.0);
        assert_eq!(old.name_in(YearCe(1776.0)), "Hyōgo-no-tsu");
        assert_eq!([old.lat_deg, old.lon_deg], [34.6641, 135.1751]);
        assert_eq!(new.name_in(YearCe(1868.0)), "Kobe");
        assert_eq!(old.pop, new.pop);
        assert!(
            (old.people_in(YearCe(1867.99)).unwrap() / new.people_in(YearCe(1868.0)).unwrap()
                - 1.0)
                .abs()
                < 0.001
        );
        let delhi = at("Delhi", 1526.0);
        assert_eq!(delhi.people_in(YearCe(1526.0)), Some(90_000.0));
        assert_eq!([delhi.lat_deg, delhi.lon_deg], [28.636, 77.245]);
        assert_eq!(at("Delhi", 1776.0).lat_deg, 28.6515);
        assert_eq!(
            at("Delhi", 1375.0).people_in(YearCe(1375.0)),
            Some(250_000.0)
        );
        assert_eq!(
            at("Delhi", 1596.0).people_in(YearCe(1596.0)),
            Some(80_000.0)
        );
        let indraprastha = at("Delhi", -250.0);
        assert_eq!(indraprastha.people_in(YearCe(-250.0)), Some(20_000.0));
        assert_eq!(
            [indraprastha.lat_deg, indraprastha.lon_deg],
            [28.61, 77.244]
        );
        let garhgaon = at("Garhgaon", 1662.0);
        assert!(garhgaon.lon_deg > 94.0);
        assert!(
            shipped_cities().iter().all(
                |c| !((c.lat_deg - 28.4595).abs() < 0.05 && (c.lon_deg - 77.0266).abs() < 0.05)
            )
        );
        let mexico = at("Mexico City", 1520.0);
        assert_eq!(mexico.name_in(YearCe(1520.0)), "Tenochtitlan");
        assert_eq!(mexico.name_in(YearCe(1526.0)), "Mexico City");
        assert_eq!(mexico.people_in(YearCe(1324.0)), None);
    }

    #[test]
    fn neighbouring_records_join_on_a_log_scale() {
        let c = city(&[(1700.0, 100_000.0), (1800.0, 400_000.0)]);
        assert_eq!(c.people_in(YearCe(1700.0)), Some(100_000.0));
        let mid = c.people_in(YearCe(1750.0)).unwrap();
        assert!((mid - 200_000.0).abs() < 1.0, "{mid}");
        assert_eq!(c.people_in(YearCe(1800.0)), Some(400_000.0));
    }

    #[test]
    fn a_constant_population_at_the_cutoff_stays_exact() {
        let c = city(&[(700.0, 5_000.0), (900.0, 5_000.0)]);
        assert_eq!(c.people_in(YearCe(800.0)), Some(5_000.0));
    }

    #[test]
    fn an_empty_city_joins_straight() {
        let c = city(&[(1200.0, 100_000.0), (1300.0, 0.0), (1400.0, 50_000.0)]);
        assert_eq!(c.people_in(YearCe(1250.0)), Some(50_000.0));
        assert_eq!(c.people_in(YearCe(1300.0)), Some(0.0));
        assert_eq!(c.people_in(YearCe(1350.0)), Some(25_000.0));
    }

    #[test]
    fn far_apart_records_each_hold_then_the_record_is_silent() {
        let c = city(&[(-100.0, 30_000.0), (1200.0, 40_000.0)]);
        assert_eq!(c.people_in(YearCe(0.0)), Some(30_000.0));
        assert_eq!(c.people_in(YearCe(600.0)), None);
        assert_eq!(c.people_in(YearCe(1100.0)), Some(40_000.0));
    }

    #[test]
    fn a_city_grows_in_before_its_record_and_holds_after_it() {
        let ancient = city(&[
            (-1700.0, 60_000.0),
            (-1500.0, 100_000.0),
            (-300.0, 100_000.0),
        ]);
        let lead = ancient.people_in(YearCe(-1750.0)).unwrap();
        assert!(
            (lead - (60_000.0f64 * 2_000.0).sqrt()).abs() < 1.0,
            "{lead}"
        );
        assert_eq!(ancient.people_in(YearCe(-1850.0)), None);
        assert_eq!(ancient.people_in(YearCe(-200.0)), Some(100_000.0));
        assert_eq!(ancient.people_in(YearCe(0.0)), None);
        let living = city(&[(1900.0, 50_000.0)]);
        assert_eq!(living.people_in(YearCe(2026.0)), Some(50_000.0));
        assert_eq!(living.people_in(YearCe(1776.0)), None);
        assert!(living.people_in(YearCe(1850.0)).unwrap() < 20_000.0);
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
    fn the_1600_and_1655_stops_hold_the_towns_of_the_day() {
        let at = |name: &str, country: &str, year: f64| {
            shipped_cities()
                .iter()
                .filter(|c| c.name == name && c.country == country)
                .find_map(|c| {
                    Some((
                        c.name_in(YearCe(year)).to_owned(),
                        c.people_in(YearCe(year))?,
                    ))
                })
        };
        const US: &str = "United States of America";
        // Founded or ended between the 1526 and 1776 stops.
        for (name, country, year, stands) in [
            ("Boston", US, 1600., false),
            ("Boston", US, 1655., true),
            ("New York", US, 1600., false),
            ("Philadelphia", US, 1655., false),
            ("Calcutta", "India", 1655., false),
            ("Calcutta", "India", 1776., true),
            ("Gondar", "Ethiopia", 1600., false),
            ("Versailles", "France", 1655., false),
            ("Nagoya", "Japan", 1600., false),
            ("Nagoya", "Japan", 1655., true),
            ("Vijayanagar", "India", 1526., true),
            ("Vijayanagar", "India", 1600., false),
            ("Zempoala", "Mexico", 1600., false),
            ("Hormuz", "Iran", 1600., true),
            ("Hormuz", "Iran", 1655., false),
            ("Kaifeng", "China", 1600., true),
            ("Kaifeng", "China", 1655., false),
            ("Kaifeng", "China", 1776., true),
        ] {
            assert_eq!(
                at(name, country, year).is_some(),
                stands,
                "{name} in {year}"
            );
        }
        let (name, people) = at("New York", US, 1655.).expect("New Amsterdam");
        assert_eq!((name.as_str(), people), ("New Amsterdam", 1_500.0));
        assert_eq!(at("New York", US, 1776.).unwrap().0, "New York");
        assert_eq!(at("Jakarta", "Indonesia", 1600.).unwrap().0, "Jayakarta");
        assert_eq!(at("Jakarta", "Indonesia", 1655.).unwrap().0, "Batavia");
        // The sieges and sacks of the 1630s to 1660s.
        assert!(at("Magdeburg", "Germany", 1600.).unwrap().1 > 20_000.0);
        assert!(at("Magdeburg", "Germany", 1655.).unwrap().1 < 3_000.0);
        assert!(at("Chengdu", "China", 1655.).unwrap().1 < 3_000.0);
        assert!(at("Makassar", "Indonesia", 1655.).unwrap().1 > 90_000.0);
        assert!(at("Makassar", "Indonesia", 1776.).unwrap().1 < 10_000.0);
        assert!(at("Malacca", "Malaysia", 1655.).unwrap().1 < 4_000.0);
    }

    #[test]
    fn the_1728_stop_holds_the_towns_of_the_day() {
        let at = |name: &str, year: f64| {
            shipped_cities()
                .iter()
                .filter(|c| c.name == name)
                .find_map(|c| c.people_in(YearCe(year)))
        };
        // Founded between the 1728 and 1776 stops, or after both.
        for (name, founded) in [
            ("Baltimore", 1729),
            ("Port Louis", 1735),
            ("Bahawalpur", 1748),
            ("Yogyakarta", 1755),
            ("Pittsburgh", 1758),
            ("Yining", 1762),
            ("Urumqi", 1763),
            ("Real de Catorce", 1772),
            ("Rampur", 1774),
            ("Louisville", 1778),
            ("Amarapura", 1783),
            ("Cincinnati", 1788),
            ("Odessa", 1794),
            ("Sokoto", 1809),
        ] {
            for year in [1728, 1776] {
                assert_eq!(
                    at(name, f64::from(year)).is_some(),
                    year >= founded,
                    "{name} in {year}"
                );
            }
        }
        // New Orleans is ten years old, Jaipur one; Peter's capital is a city and Nader has not
        // made Mashhad his.
        assert!(at("New Orleans", 1655.).is_none());
        assert!((500.0..893.0).contains(&at("New Orleans", 1728.).unwrap()));
        assert!(at("Jaipur", 1655.).is_none());
        let jaipur = at("Jaipur", 1728.).unwrap();
        assert!((1_000.0..40_000.0).contains(&jaipur), "{jaipur}");
        assert!(at("Saint Petersburg", 1728.).unwrap() > 40_000.0);
        assert!(at("Mashhad", 1728.).unwrap() < 100_000.0);
        assert!(at("Mashhad", 1739.).unwrap() > 250_000.0);
    }

    #[test]
    fn colonial_towns_of_a_few_thousand_people_are_drawn_as_towns_in_1728() {
        use crate::settlement::city::footprint::eligible_record;
        for (name, near) in [
            ("Boston", [42.3605, -71.057]),
            ("Philadelphia", [39.9495, -75.1435]),
            ("New York", [40.7068, -74.0103]),
            ("Quebec", [46.812, -71.215]),
            ("New Orleans", [29.9572, -90.0628]),
            ("Santa Fe", [4.598, -74.076]),
            ("Buenos Aires", [-34.6083, -58.3713]),
        ] {
            let city = shipped_cities()
                .iter()
                .find(|c| {
                    c.name_in(YearCe(1728.)) == name
                        && c.years.contains(&YearCe(1728.))
                        && (c.lat_deg - near[0]).hypot(c.lon_deg - near[1]) < 0.01
                })
                .unwrap_or_else(|| panic!("no {name} there in 1728"));
            let people = city.people_in(YearCe(1728.)).unwrap();
            assert!((500.0..20_000.0).contains(&people), "{name}: {people}");
            assert!(
                eligible_record(city, people, YearsBp::of_year(1728)),
                "{name}"
            );
        }
    }

    /// Strasbourg passed 20,000 people only about 1470, but was a walled city long before: it is
    /// drawn round its cathedral, and round the later town's middle once the Neustadt stands.
    #[test]
    fn strasbourg_is_a_city_round_its_cathedral_before_the_neustadt() {
        use crate::settlement::city::footprint::eligible_record;
        let at = |year: i32| {
            let age = YearsBp::of_year(year);
            shipped_cities()
                .iter()
                .find(|c| c.name == "Strasbourg" && c.people_at(age).is_some())
                .filter(|c| eligible_record(c, c.people_at(age).unwrap(), age))
                .map(|c| (c.lat_deg, c.lon_deg))
        };
        assert_eq!(at(1200), Some((48.5818, 7.7482)));
        assert_eq!(at(1450), Some((48.5818, 7.7482)));
        assert_eq!(at(1900), Some((48.58342, 7.74296)));
    }

    #[test]
    fn the_shipped_table_has_london_and_beijing_in_1776() {
        let all = shipped_cities();
        assert!(all.len() > 1_500);
        let at = |name: &str, lon_min: f64| {
            all.iter()
                .find_map(|c| {
                    (c.name == name && c.lon_deg > lon_min)
                        .then(|| c.people_at(YearsBp::of_year(1776)))
                        .flatten()
                })
                .unwrap()
        };
        let london = at("London", -10.0);
        let beijing = at("Beijing", 100.0);
        assert!((700_000.0..800_000.0).contains(&london), "{london}");
        assert!((900_000.0..1_100_000.0).contains(&beijing), "{beijing}");
    }

    #[test]
    fn beijing_tracks_successive_centres_names_sack_and_ancient_sites() {
        let active = |year: f64| {
            shipped_cities()
                .iter()
                .find(|c| c.name == "Beijing" && c.people_in(YearCe(year)).is_some())
                .unwrap_or_else(|| panic!("no active Beijing in {year}"))
        };
        for (year, expected_name, lat, lon) in [
            (-419.0, "Ji", 39.8894, 116.3500),
            (26.0, "Youzhou", 39.8894, 116.3500),
            (1026.0, "Nanjing (Yanjing)", 39.8894, 116.3500),
            (1200.0, "Zhongdu", 39.8805, 116.3480),
            (1300.0, "Dadu", 39.9405, 116.3910),
            (1526.0, "Beijing", 39.9075, 116.39723),
            (1935.0, "Beiping", 39.9075, 116.39723),
            (1991.0, "Beijing", 39.9075, 116.39723),
        ] {
            let c = active(year);
            assert_eq!(c.name_in(YearCe(year)), expected_name, "{year}");
            assert!(
                (c.lat_deg - lat).abs() < 1e-4 && (c.lon_deg - lon).abs() < 1e-4,
                "{year}: ({}, {})",
                c.lat_deg,
                c.lon_deg
            );
        }
        let pre_sack = active(1214.0).people_in(YearCe(1214.0)).unwrap();
        let post_sack = active(1216.0).people_in(YearCe(1216.0)).unwrap();
        assert!(
            post_sack < pre_sack / 5.0,
            "1215 sack: {pre_sack} -> {post_sack}"
        );

        let sites = crate::settlement::shipped_sites();
        let liulihe = sites
            .iter()
            .find(|s| s.name == "Liulihe (Yan capital)")
            .unwrap();
        assert!(liulihe.occupied(YearsBp::of_year(-900)));
        assert!(!liulihe.occupied(YearsBp::of_year(-400)));

        let old_ohm: Vec<_> = sites
            .iter()
            .filter(|s| s.ohm_id == Some(8_372_709_808))
            .collect();
        assert!(!old_ohm.is_empty());
        for s in old_ohm {
            assert!(!s.occupied(YearsBp::of_year(26)), "{}", s.name);
            assert!(!s.occupied(YearsBp::of_year(1026)), "{}", s.name);
        }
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
            assert_eq!(city.people_in(YearCe(start - 1.0)), None);
            assert!((city.people_in(YearCe(start)).unwrap() - LEAD_FLOOR_PEOPLE).abs() < 1e-6);
            let halfway = city.people_in(YearCe((start + first) / 2.0)).unwrap();
            assert!((halfway - (LEAD_FLOOR_PEOPLE * population).sqrt()).abs() < 1e-6);
            assert_eq!(city.people_in(YearCe(first)), Some(population));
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
            assert_eq!(find(name).people_in(YearCe(-499.0)), None, "{name}");
        }
        let caracol = find("Caracol");
        assert!((caracol.lat_deg - 16.76).abs() < 0.01 && (caracol.lon_deg + 89.12).abs() < 0.01);
        assert!(caracol.people_in(YearCe(750.0)).unwrap() > 20_000.0);
        for (name, year) in [
            ("Cajamarquilla", 1526.),
            ("Teotihuacan", 750.),
            ("Teotihuacan", 850.),
            ("Guatemala City", 1526.),
            ("Gumarcaj", 1526.),
            ("Iximché", 1526.),
            ("Santiago de Almolonga", 1526.),
        ] {
            assert_eq!(find(name).people_in(YearCe(year)), None, "{name} in {year}");
        }
        assert!(
            find("Santiago de Almolonga")
                .people_in(YearCe(1527.))
                .is_some()
        );
        let cahokia = crate::settlement::shipped_sites()
            .iter()
            .find(|s| s.name == "Cahokia")
            .unwrap();
        assert!(cahokia.occupied(YearsBp::of_year(1026)));
    }

    #[test]
    fn hanoi_tracks_thang_long_names_population_and_ancient_precursors() {
        let hanoi = shipped_cities()
            .iter()
            .find(|c| c.name == "Hanoi")
            .expect("Hanoi record");
        assert_eq!(hanoi.name_in(YearCe(1026.0)), "Thăng Long");
        assert_eq!(hanoi.name_in(YearCe(1526.0)), "Đông Kinh");
        assert_eq!(hanoi.name_in(YearCe(1776.0)), "Đông Kinh");
        assert_eq!(hanoi.name_in(YearCe(1929.0)), "Hà Nội");
        assert!(hanoi.people_in(YearCe(1026.0)).unwrap() >= 20_000.0);
        assert!(
            hanoi.people_in(YearCe(1285.0)).unwrap() < hanoi.people_in(YearCe(1200.0)).unwrap()
        );
        assert!(
            hanoi.people_in(YearCe(1415.0)).unwrap() < hanoi.people_in(YearCe(1350.0)).unwrap()
        );

        let sites = crate::settlement::shipped_sites();
        let co_loa = sites.iter().find(|s| s.name == "Cổ Loa").expect("Cổ Loa");
        assert!(co_loa.occupied(YearsBp::of_year(-200)));
        assert!(co_loa.occupied(YearsBp::of_year(940)));
        assert!(!co_loa.occupied(YearsBp::of_year(400)));
        let long_bien = sites
            .iter()
            .find(|s| s.name == "Long Biên (Tống Bình)")
            .expect("Long Biên");
        assert!(long_bien.occupied(YearsBp::of_year(400)));
        assert!(!long_bien.occupied(YearsBp::of_year(900)));
        let dai_la = sites.iter().find(|s| s.name == "Đại La").expect("Đại La");
        assert!(dai_la.occupied(YearsBp::of_year(900)));
    }

    #[test]
    fn xian_tracks_changan_centre_shift_names_sacks_and_zhou_precursors() {
        let places = shipped_cities();
        let active = |name: &str, year: f64| {
            let mut hits = places
                .iter()
                .filter(|c| c.name == name && c.people_in(YearCe(year)).is_some());
            let city = hits.next().unwrap_or_else(|| panic!("{name} in {year}"));
            assert!(hits.next().is_none(), "overlapping {name} in {year}");
            city
        };
        let han = active("Xian", 100.0);
        assert_eq!([han.lat_deg, han.lon_deg], [34.315, 108.875]);
        assert_eq!(han.name_in(YearCe(100.0)), "Chang'an");
        assert_eq!(han.people_in(YearCe(25.0)), Some(60_000.0));
        let sui = active("Xian", 582.0);
        assert_eq!([sui.lat_deg, sui.lon_deg], [34.261, 108.9423]);
        assert_eq!(sui.name_in(YearCe(600.0)), "Daxing");
        assert_eq!(sui.name_in(YearCe(700.0)), "Chang'an");
        assert_eq!(sui.people_in(YearCe(700.0)), Some(1_000_000.0));
        assert_eq!(sui.people_in(YearCe(905.0)), Some(45_000.0));
        assert_eq!(sui.name_in(YearCe(1100.0)), "Jingzhao");
        assert_eq!(sui.name_in(YearCe(1300.0)), "Fengyuan");
        assert_eq!(sui.name_in(YearCe(1500.0)), "Xi'an");
        assert_eq!(sui.name_in(YearCe(1940.0)), "Xijing");
        assert_eq!(han.pop, sui.pop);

        let xianyang = active("Xianyang", -221.0);
        assert_eq!(xianyang.people_in(YearCe(-350.0)), Some(40_000.0));
        assert_eq!(xianyang.people_in(YearCe(-221.0)), Some(250_000.0));
        assert_eq!(xianyang.people_in(YearCe(-206.0)), Some(20_000.0));
        assert!(
            places
                .iter()
                .filter(|c| c.name == "Xianyang")
                .all(|c| c.people_in(YearCe(-199.0)).is_none())
        );

        let sites = crate::settlement::shipped_sites();
        let banpo = sites.iter().find(|s| s.name == "Banpo").unwrap();
        assert!(banpo.occupied(YearsBp::of_year(-4000)));
        assert!(!banpo.occupied(YearsBp::of_year(-3000)));
        let fenghao = sites
            .iter()
            .find(|s| s.name == "Feng-Hao (Western Zhou)")
            .unwrap();
        assert!(fenghao.occupied(YearsBp::of_year(-900)));
        assert!(!fenghao.occupied(YearsBp::of_year(-700)));
    }
}
