//! Which cities the globe names, and how big each was, so the biggest in view are named first.
//!
//! The names come from the OpenHistoricalMap survey ([`GlobeBorders`]), which has a population
//! for one city in fifteen, and that is today's at every date. The sizes come from two tables
//! of ours:
//!
//! - **Before [`WORLD_FROM_CE`]** the recorded cities ([`super::recorded`]), each at its own
//!   figure for the year.
//! - **From then on** the world's cities (`data/culture/cities/world_cities.json`, baked by
//!   `tools/bakers/bake_world_cities.py` from Natural Earth): the United Nations' figures for the
//!   metropolises and estimates for smaller places.
//! - **Before [`DOCUMENTED_UNTIL_CE`]** the higher-confidence documented catalogues (curated
//!   historical sites, medieval Franciscan friary market towns, OHM mapped footprints, and
//!   Pleiades ancient sites, skipping pure OHM village points) fill gaps below the survey's
//!   cities and towns.
//!
//! A city of either sized table is matched to the survey's records that share one of its names
//! within [`SAME_CITY_KM`] (or, before [`WORLD_FROM_CE`], stand on its very spot), and the
//! survey's name for the year stands, unless our table says it was given up by then. Where the
//! survey has no record of it then (Delhi, Bangkok and Jakarta have none at all), it is named by
//! its own table.

mod documented;

use super::recorded::{RecordedCity, shipped_cities};
use crate::culture::political::{GlobeBorders, MapCity};
use crate::deep_time::YearCe;
use crate::geo::EARTH_RADIUS_KM;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// From this year (CE) a city's size is the world table's.
pub const WORLD_FROM_CE: YearCe = YearCe(1950.0);
/// Historical documented sites (curated tables, OHM footprints, friary towns, and Pleiades)
/// supplement `CityNames` before this year, matching when historical settlement dots are drawn.
pub const DOCUMENTED_UNTIL_CE: YearCe = YearCe(1820.0);
/// A survey record this near a sized city is of the same city if they share a name.
pub const SAME_CITY_KM: f64 = 25.0;

/// A survey city this near a recorded one is that city under the name of the day.
pub(super) const SAME_SPOT_KM: f64 = 2.0;
/// Two survey records this close (km) stand on the same spot even under different spellings
/// (e.g. Forum Popilii / Forlimpopoli, Edison / Raritan Township), without merging distinct
/// neighbouring villages > 1 km apart.
const SAME_SURVEY_SPOT_KM: f64 = 0.5;
/// The one survey city that is only a part of the recorded city on its spot.
const A_PART: &str = "City of London";
/// A survey record this near one of a sized city's, taking over in the year that one stops, is
/// the same city renamed: Saigon and Ho Chi Minh City.
const RENAMED_WITHIN_KM: f64 = 3.0;
const RENAMED_WITHIN_YEARS: f64 = 2.0;

/// One city of the world table: its name today, latitude and longitude (degrees), people in each
/// of the table's years, other names, former names with the year each gave way, and the year a
/// planned city was founded.
#[derive(serde::Deserialize)]
struct WorldCity(
    String,
    f64,
    f64,
    Vec<f64>,
    Vec<String>,
    Vec<(String, Option<f64>)>,
    Option<f64>,
);

impl WorldCity {
    fn name_in(&self, year: YearCe) -> &str {
        let former = self
            .5
            .iter()
            .find(|&&(_, until)| until.is_some_and(|until| year < YearCe(until)));
        former.map_or(&self.0, |(name, _)| name)
    }

    fn names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(&self.0).chain(&self.4).map(String::as_str)
    }
}

#[derive(serde::Deserialize)]
struct World {
    years: Vec<f64>,
    cities: Vec<WorldCity>,
    /// The names to show for some recorded cities before [`WORLD_FROM_CE`], by their name in that
    /// table: each with the year it gave way, the last with none.
    recorded: HashMap<String, Vec<(String, Option<f64>)>>,
}

fn world() -> &'static World {
    static DATA: OnceLock<World> = OnceLock::new();
    DATA.get_or_init(|| {
        let text = crate::packed::packed_text!("culture/cities/world_cities.json");
        let world: World = serde_json::from_str(text).expect("the shipped world cities");
        let whole = |c: &WorldCity| c.3.len() == world.years.len();
        assert!(world.cities.iter().all(whole), "a figure for each year");
        world
    })
}

/// Every name our own tables can put on the globe, of any year.
pub fn table_names() -> impl Iterator<Item = &'static str> {
    let world = world();
    let former = world.cities.iter().flat_map(|c| &c.5).map(|(name, _)| name);
    let today = world.cities.iter().map(|c| &c.0);
    let recorded = world.recorded.values().flatten().map(|(name, _)| name);
    today
        .chain(former)
        .chain(recorded)
        .map(String::as_str)
        .chain(documented::footprint_names())
}

impl World {
    /// The name of a recorded city in `year`.
    fn early_name<'a>(&'a self, city: &'a RecordedCity, year: YearCe) -> &'a str {
        let names = self.recorded.get(&city.name).into_iter().flatten();
        let stands = |until: Option<f64>| until.is_none_or(|until| year < YearCe(until));
        let name = names.into_iter().find(|&&(_, until)| stands(until));
        name.map_or_else(|| city.name_in(year), |(name, _)| name)
    }

    /// A city's people in `year`: on a log scale between two of the table's years, and the
    /// first or last figure outside them. `None` before its founding.
    fn people_in(&self, city: &WorldCity, year: YearCe) -> Option<f64> {
        if city.6.is_some_and(|founded| year < YearCe(founded)) {
            return None;
        }
        let people = &city.3;
        let next = self.years.partition_point(|&y| YearCe(y) <= year);
        if next == 0 {
            return people.first().copied();
        }
        let Some(&after) = people.get(next) else {
            return people.last().copied();
        };
        let (from, to) = (self.years[next - 1], self.years[next]);
        let before = people[next - 1];
        Some(before * (after / before).powf((year.0 - from) / (to - from)))
    }
}

/// Ranking tier for tie-breaking unsized entries in [`CityNames`], ordered lowest to highest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Prominence {
    /// Ancient gazetteer point (Pleiades).
    Gazetteer,
    /// Curated historical site, OHM mapped footprint, or medieval Franciscan friary market town.
    Site,
    /// Unsized town from the OHM political survey (`globe.opg`).
    SurveyTown,
    /// Large curated historical city (area >= 20 ha, e.g. Mohenjo-daro, Harappa, Cahokia).
    CuratedCity,
    /// Sized city or unsized city from the OHM political survey (`globe.opg`).
    City,
}

/// A city the globe can name in some year.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedCity {
    pub lon: f64,
    pub lat: f64,
    /// How many people lived in it, or 0 where no table says.
    pub people: f64,
    /// Whether the survey calls it a city and not a town, or it has a size.
    pub city: bool,
    /// Source prominence for ordering unsized entries.
    pub prominence: Prominence,
    name: Name,
}

#[derive(Clone, Debug, PartialEq)]
enum Name {
    /// The survey's record, by its place in [`GlobeBorders::cities`].
    Survey(usize),
    /// A name from our own tables, where the survey has none.
    Table(String),
}

impl NamedCity {
    /// Its name on a map in language `lang`. Our own tables' names are English.
    pub fn label(&self, map: &GlobeBorders, lang: &str) -> Option<String> {
        match &self.name {
            Name::Survey(i) => {
                let raw = map.cities[*i].label(lang)?;
                documented::clean_name(&raw).map(str::to_owned)
            }
            Name::Table(name) => Some(name.clone()),
        }
    }
}

/// Which survey records are of which sized city, found once for a survey.
pub struct CityNames {
    /// For each recorded city, the survey's records of it, the likeliest first.
    recorded: Vec<Vec<usize>>,
    /// The same for each city of the world table.
    world: Vec<Vec<usize>>,
}

impl CityNames {
    pub fn new(map: &GlobeBorders) -> Self {
        let survey = SurveyIndex::new(&map.cities);
        let recorded = shipped_cities()
            .iter()
            .map(|c| {
                let shown = world().recorded.get(&c.name).into_iter().flatten();
                let names = c.names().chain(shown.map(|(name, _)| name.as_str()));
                let mut records = survey.records_of(c.lat_deg, c.lon_deg, names);
                // The survey often has only the name of the day (Heian-kyō, Ishbiliya).
                let near = survey.near(c.lat_deg, c.lon_deg, SAME_SPOT_KM);
                let same_spot = near.into_iter().filter(|(_, i)| {
                    let other = &map.cities[*i];
                    other.city && !other.known_as().any(|name| name == A_PART)
                });
                records.extend(same_spot.map(|(_, i)| i));
                records
            })
            .collect();
        let world = world()
            .cities
            .iter()
            .map(|c| survey.records_of(c.1, c.2, c.names()))
            .collect();
        Self { recorded, world }
    }

    /// The cities to name in `year`, biggest first and those of unknown size last. Without
    /// `detail` the survey's towns of unknown size are left out.
    pub fn at(&self, map: &GlobeBorders, year: YearCe, detail: bool) -> Vec<NamedCity> {
        let mut sized = if year < WORLD_FROM_CE {
            self.recorded_in(year)
        } else {
            self.world_in(year)
        };
        sized.sort_by(|a, b| b.people.total_cmp(&a.people));
        let mut taken = HashSet::new();
        let mut out: Vec<NamedCity> = Vec::new();
        for city in sized {
            let record = city.records.iter().copied().find(|&i| {
                map.cities[i].stands_in(year)
                    && !taken.contains(&i)
                    && map.cities[i]
                        .label("en")
                        .as_deref()
                        .and_then(documented::clean_name)
                        .is_some()
            });
            for &i in city.records {
                if map.cities[i].stands_in(year) {
                    taken.insert(i);
                }
            }
            let (lon, lat, name) = match record {
                Some(i) => {
                    let record = &map.cities[i];
                    let name = if city.outdates(record, year) {
                        Name::Table(city.name.to_owned())
                    } else {
                        Name::Survey(i)
                    };
                    // A recorded city is drawn where our table has it, up to kilometres from there.
                    if year < WORLD_FROM_CE {
                        (city.lon, city.lat, name)
                    } else {
                        (record.lon, record.lat, name)
                    }
                }
                None => (city.lon, city.lat, Name::Table(city.name.to_owned())),
            };
            out.push(NamedCity {
                lon,
                lat,
                people: city.people,
                city: true,
                prominence: Prominence::City,
                name,
            });
        }
        let mut index = documented::EmittedIndex::from_emitted(map, &out);
        extend_unsized_survey(map, year, detail, &taken, &mut index, &mut out);
        documented::extend(year, detail, &mut index, &mut out);
        out
    }

    fn recorded_in(&self, year: YearCe) -> Vec<Sized<'_>> {
        let cities = shipped_cities().iter().zip(&self.recorded);
        cities
            .filter_map(|(c, records)| {
                let people = c.likely_people_in(year).filter(|&people| people > 0.0)?;
                Some(Sized {
                    lat: c.lat_deg,
                    lon: c.lon_deg,
                    people,
                    name: world().early_name(c, year),
                    dated: world().recorded.get(&c.name).map_or(&[], |names| names),
                    records,
                })
            })
            .collect()
    }

    fn world_in(&self, year: YearCe) -> Vec<Sized<'_>> {
        let world = world();
        let cities = world.cities.iter().zip(&self.world);
        cities
            .filter_map(|(c, records)| {
                Some(Sized {
                    lat: c.1,
                    lon: c.2,
                    people: world.people_in(c, year)?,
                    name: c.name_in(year),
                    dated: &c.5,
                    records,
                })
            })
            .collect()
    }
}

fn extend_unsized_survey(
    map: &GlobeBorders,
    year: YearCe,
    detail: bool,
    taken: &HashSet<usize>,
    index: &mut documented::EmittedIndex,
    out: &mut Vec<NamedCity>,
) {
    let mut unsized_records: Vec<_> = map
        .cities
        .iter()
        .enumerate()
        .filter(|(i, c)| c.stands_in(year) && (c.city || detail) && !taken.contains(i))
        .collect();
    // Stable sort puts survey cities before towns while preserving table order on ties.
    unsized_records.sort_by_key(|(_, c)| !c.city);
    for (i, c) in unsized_records {
        let Some(label) = c.label("en") else {
            continue;
        };
        if documented::clean_name(&label).is_none() {
            continue;
        }
        let keys = documented::survey_keys(c);
        if keys.is_empty() || index.is_duplicate_any(c.lat, c.lon, &keys, SAME_SURVEY_SPOT_KM) {
            continue;
        }
        index.insert(c.lat, c.lon, keys);
        out.push(NamedCity {
            lon: c.lon,
            lat: c.lat,
            people: 0.0,
            city: c.city,
            prominence: if c.city {
                Prominence::City
            } else {
                Prominence::SurveyTown
            },
            name: Name::Survey(i),
        });
    }
}

/// A city of either table in one year.
struct Sized<'a> {
    lat: f64,
    lon: f64,
    people: f64,
    name: &'a str,
    /// Its dated names, each with the year it gave way.
    dated: &'a [(String, Option<f64>)],
    records: &'a [usize],
}

impl Sized<'_> {
    /// Whether the survey's record goes by a name this city had given up by `year`: it calls
    /// Kolkata Calcutta to this day.
    fn outdates(&self, record: &MapCity, year: YearCe) -> bool {
        let gone = |until: Option<f64>| until.is_some_and(|until| year >= YearCe(until));
        let mut given_up = self.dated.iter().filter(|&&(_, until)| gone(until));
        given_up.any(|(name, _)| {
            name != self.name
                && record
                    .label("en")
                    .is_some_and(|l| folded(&l) == folded(name))
        })
    }
}

/// The survey's records by the half degree they lie in, with their names ready to compare.
struct SurveyIndex<'a> {
    cities: &'a [MapCity],
    keys: Vec<Vec<String>>,
    squares: HashMap<(i32, i32), Vec<usize>>,
}

pub(super) const SQUARE_DEG: f64 = 0.5;

pub(super) fn square(lat: f64, lon: f64) -> (i32, i32) {
    let across = (360.0 / SQUARE_DEG) as i32;
    (
        (lat / SQUARE_DEG).floor() as i32,
        ((lon / SQUARE_DEG).floor() as i32).rem_euclid(across),
    )
}

impl<'a> SurveyIndex<'a> {
    fn new(cities: &'a [MapCity]) -> Self {
        let mut squares: HashMap<_, Vec<usize>> = HashMap::new();
        for (i, c) in cities.iter().enumerate() {
            squares.entry(square(c.lat, c.lon)).or_default().push(i);
        }
        Self {
            cities,
            keys: cities
                .iter()
                .map(|c| c.known_as().map(folded).collect())
                .collect(),
            squares,
        }
    }

    /// The records within `reach_km` of a point, with their distances (km).
    fn near(&self, lat: f64, lon: f64, reach_km: f64) -> Vec<(f64, usize)> {
        let km_per_deg = EARTH_RADIUS_KM.to_radians();
        let shrink = lat.to_radians().cos();
        let steps = |deg: f64| (deg / SQUARE_DEG).ceil() as i32;
        let down = steps(reach_km / km_per_deg);
        let along = steps(reach_km / km_per_deg / shrink.max(0.05));
        let (row, col) = square(lat, lon);
        let across = (360.0 / SQUARE_DEG) as i32;
        let squares = (row - down..=row + down)
            .flat_map(|r| (col - along..=col + along).map(move |c| (r, c.rem_euclid(across))));
        squares
            .filter_map(|key| self.squares.get(&key))
            .flatten()
            .filter_map(|&i| {
                let city = &self.cities[i];
                let dx = ((city.lon - lon + 180.0).rem_euclid(360.0) - 180.0) * shrink;
                let km = dx.hypot(city.lat - lat) * km_per_deg;
                (km <= reach_km).then_some((km, i))
            })
            .collect()
    }

    /// The records within [`SAME_CITY_KM`] of a point that share one of `names`, cities before
    /// towns and then the nearest, followed by the same city's under its earlier and later names.
    fn records_of<'n>(
        &self,
        lat: f64,
        lon: f64,
        names: impl Iterator<Item = &'n str>,
    ) -> Vec<usize> {
        let names: Vec<String> = names.map(folded).filter(|n| !n.is_empty()).collect();
        let mut found = self.near(lat, lon, SAME_CITY_KM);
        found.retain(|&(_, i)| self.keys[i].iter().any(|key| names.contains(key)));
        found.sort_by(|a, b| {
            let town = |i: usize| !self.cities[i].city;
            town(a.1).cmp(&town(b.1)).then(a.0.total_cmp(&b.0))
        });
        let mut records: Vec<usize> = found.into_iter().map(|(_, i)| i).collect();
        let mut next = 0;
        while let Some(&i) = records.get(next) {
            next += 1;
            let city = &self.cities[i];
            if !city.city {
                continue;
            }
            for (_, j) in self.near(city.lat, city.lon, RENAMED_WITHIN_KM) {
                let other = &self.cities[j];
                if other.city && other.adjoins(city, RENAMED_WITHIN_YEARS) && !records.contains(&j)
                {
                    records.push(j);
                }
            }
        }
        records
    }
}

/// Latin letters with marks, and the plain letters each group is compared as.
const MARKED: [(&str, &str); 17] = [
    ("àáâãäåāăąǎạảấầẩẫậắằẳẵặ", "a"),
    ("çćĉċč", "c"),
    ("ďđḍ", "d"),
    ("èéêëēĕėęěẹẻẽếềểễệə", "e"),
    ("ĝğġģǧ", "g"),
    ("ĥħḥḩ", "h"),
    ("ìíîïĩīĭįıỉị", "i"),
    ("ĺļľŀł", "l"),
    ("ñńņňṇ", "n"),
    ("òóôõöøōŏőọỏốồổỗộớờởỡợơ", "o"),
    ("ŕŗř", "r"),
    ("śŝşšșṣ", "s"),
    ("ţťŧțṭ", "t"),
    ("ùúûüũūŭůűųụủứừửữựư", "u"),
    ("ýÿŷỳỵỷỹ", "y"),
    ("źżžẓ", "z"),
    ("æ", "ae"),
];

/// A name's letters and digits alone, in lower case and without marks, so "São Paulo" and
/// "Sao Paulo" are one.
pub(super) fn folded(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if c.is_alphanumeric() {
            match MARKED.iter().find(|(marked, _)| marked.contains(c)) {
                Some((_, plain)) => out.push_str(plain),
                None => out.push(c),
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
