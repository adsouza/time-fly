//! Historical documented catalogues that supplement [`super::CityNames`] before
//! [`super::DOCUMENTED_UNTIL_CE`]: curated historical sites, OHM mapped footprints, medieval
//! Franciscan friary market towns, and Pleiades ancient gazetteer points.
//!
//! Pure OHM village points are skipped. Entries are pre-sorted by descending [`Prominence`] so
//! higher-confidence catalogues win spatial and name deduplication over lower-confidence ones.

use std::collections::HashMap;
use std::sync::OnceLock;

use super::{DOCUMENTED_UNTIL_CE, Name, NamedCity, Prominence, SAME_CITY_KM, SAME_SPOT_KM};
use super::{SQUARE_DEG, folded, square};
use crate::culture::political::{GlobeBorders, MapCity};
use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{EARTH_RADIUS_KM, geo_to_latlon};
use crate::settlement::documented::{DocumentedSite, mapped_settlements, shipped_sites};
use crate::settlement::ohm::DatedFootprint;

/// Curated sites of at least this area (ha) count as ancient cities (e.g. Mohenjo-daro, Harappa,
/// Cahokia) and show even without `detail`.
const CURATED_CITY_HA: f32 = 20.0;

#[derive(Clone, Copy)]
enum Source {
    Site(usize),
    Footprint(usize),
}

struct Entry {
    source: Source,
    lat: f64,
    lon: f64,
    city: bool,
    prominence: Prominence,
}

fn classify(site: &DocumentedSite) -> Option<(Prominence, bool)> {
    // Pure OHM village points are excluded; OHM-backed friary towns stay.
    if site.ohm_id.is_some() && site.friary_town.is_none() {
        return None;
    }
    if !site.gazetteer() {
        let is_city = site.layout_area_ha() >= CURATED_CITY_HA;
        let prominence = if is_city {
            Prominence::CuratedCity
        } else {
            Prominence::Site
        };
        return Some((prominence, is_city));
    }
    if site.friary_town.is_some() {
        return Some((Prominence::Site, false));
    }
    if site.pleiades_id.is_some() {
        return Some((Prominence::Gazetteer, false));
    }
    None
}

fn entries() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let mut out = Vec::new();
        for (i, site) in shipped_sites().iter().enumerate() {
            let Some((prominence, city)) = classify(site) else {
                continue;
            };
            let (lat, lon) = geo_to_latlon(site.centre);
            out.push(Entry {
                source: Source::Site(i),
                lat,
                lon,
                city,
                prominence,
            });
        }
        for (i, fp) in mapped_settlements().iter().enumerate() {
            if fp.start >= DOCUMENTED_UNTIL_CE {
                continue;
            }
            out.push(Entry {
                source: Source::Footprint(i),
                lat: fp.at[0],
                lon: fp.at[1],
                city: false,
                prominence: Prominence::Site,
            });
        }
        // Stable sort keeps catalogue order within the same prominence: curated sites before
        // friary towns before OHM mapped footprints.
        out.sort_by_key(|a| std::cmp::Reverse(a.prominence));
        out
    })
}

/// Every OHM mapped footprint name, for font coverage verification.
pub(super) fn footprint_names() -> impl Iterator<Item = &'static str> {
    mapped_settlements().iter().map(|fp| fp.name.as_str())
}

fn contains_ascii_ci(haystack: &str, needle: &str) -> bool {
    let n = needle.len();
    haystack
        .as_bytes()
        .windows(n)
        .any(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
}

fn starts_with_ascii_ci(haystack: &str, prefix: &str) -> bool {
    haystack
        .as_bytes()
        .get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix.as_bytes()))
}

fn is_wikidata_qid(name: &str) -> bool {
    name.strip_prefix('Q')
        .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
}

/// Strips secondary semicolon aliases and drops blank, placeholder, or raw Wikidata QID labels.
pub(super) fn clean_name(raw: &str) -> Option<&str> {
    let name = raw.split(';').next().unwrap_or(raw).trim();
    if name.is_empty()
        || contains_ascii_ci(name, "unnamed")
        || starts_with_ascii_ci(name, "settlement near ")
        || starts_with_ascii_ci(name, "settlement at ")
        || is_wikidata_qid(name)
    {
        return None;
    }
    Some(name)
}

fn active_name<'a>(
    entry: &Entry,
    sites: &'a [DocumentedSite],
    footprints: &'a [DatedFootprint],
    year: YearCe,
    age: YearsBp,
) -> Option<&'a str> {
    match entry.source {
        Source::Site(i) => {
            let site = &sites[i];
            site.occupied(age).then(|| site.name_at(age))
        }
        Source::Footprint(i) => {
            let fp = &footprints[i];
            (fp.start <= year && year < fp.end).then_some(fp.name.as_str())
        }
    }
}

pub(super) fn survey_keys(city: &MapCity) -> Vec<String> {
    city.known_as()
        .filter_map(clean_name)
        .map(folded)
        .filter(|k| !k.is_empty())
        .collect()
}

pub(super) struct EmittedIndex {
    points: Vec<(f64, f64, Vec<String>)>,
    squares: HashMap<(i32, i32), Vec<usize>>,
}

impl EmittedIndex {
    pub(super) fn from_emitted(map: &GlobeBorders, emitted: &[NamedCity]) -> Self {
        let mut index = Self {
            points: Vec::with_capacity(emitted.len()),
            squares: HashMap::new(),
        };
        for city in emitted {
            let keys = match &city.name {
                Name::Survey(i) => survey_keys(&map.cities[*i]),
                Name::Table(name) => {
                    let key = folded(name);
                    if key.is_empty() {
                        Vec::new()
                    } else {
                        vec![key]
                    }
                }
            };
            index.insert(city.lat, city.lon, keys);
        }
        index
    }

    pub(super) fn insert(&mut self, lat: f64, lon: f64, keys: Vec<String>) {
        let id = self.points.len();
        self.points.push((lat, lon, keys));
        self.squares.entry(square(lat, lon)).or_default().push(id);
    }

    pub(super) fn is_duplicate_any(
        &self,
        lat: f64,
        lon: f64,
        keys: &[String],
        spot_km: f64,
    ) -> bool {
        let km_per_deg = EARTH_RADIUS_KM.to_radians();
        let shrink = lat.to_radians().cos();
        let steps = |deg: f64| (deg / SQUARE_DEG).ceil() as i32;
        let down = steps(SAME_CITY_KM / km_per_deg);
        let along = steps(SAME_CITY_KM / km_per_deg / shrink.max(0.05));
        let (row, col) = square(lat, lon);
        let across = (360.0 / SQUARE_DEG) as i32;
        for r in row - down..=row + down {
            for c in col - along..=col + along {
                let Some(ids) = self.squares.get(&(r, c.rem_euclid(across))) else {
                    continue;
                };
                if self.matches_any(ids, (lat, lon), shrink, keys, spot_km) {
                    return true;
                }
            }
        }
        false
    }

    fn matches_any(
        &self,
        ids: &[usize],
        (lat, lon): (f64, f64),
        shrink: f64,
        keys: &[String],
        spot_km: f64,
    ) -> bool {
        let km_per_deg = EARTH_RADIUS_KM.to_radians();
        ids.iter().any(|&id| {
            let (p_lat, p_lon, existing) = &self.points[id];
            let dx = ((p_lon - lon + 180.0).rem_euclid(360.0) - 180.0) * shrink;
            let km = dx.hypot(p_lat - lat) * km_per_deg;
            km <= spot_km
                || (km <= SAME_CITY_KM && existing.iter().any(|k| keys.iter().any(|q| q == k)))
        })
    }
}

/// Appends deduplicated documented historical sites active in `year` to `out`.
pub(super) fn extend(
    year: YearCe,
    detail: bool,
    index: &mut EmittedIndex,
    out: &mut Vec<NamedCity>,
) {
    if year >= DOCUMENTED_UNTIL_CE {
        return;
    }
    let age = YearsBp::of_date(year.0);
    let sites = shipped_sites();
    let footprints = mapped_settlements();
    for entry in entries() {
        if !detail && !entry.city {
            continue;
        }
        let Some(raw) = active_name(entry, sites, footprints, year, age) else {
            continue;
        };
        let Some(name) = clean_name(raw) else {
            continue;
        };
        let key = folded(name);
        if key.is_empty()
            || index.is_duplicate_any(
                entry.lat,
                entry.lon,
                std::slice::from_ref(&key),
                SAME_SPOT_KM,
            )
        {
            continue;
        }
        index.insert(entry.lat, entry.lon, vec![key]);
        out.push(NamedCity {
            lon: entry.lon,
            lat: entry.lat,
            people: 0.0,
            city: entry.city,
            prominence: entry.prominence,
            name: Name::Table(name.to_owned()),
        });
    }
}
