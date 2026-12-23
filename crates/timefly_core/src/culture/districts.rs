//! Today's districts, for the places where the historical survey names no local division (Tony,
//! 23 December 2026): without them the line there opens with the country. The borders are the
//! present's, so no earlier stop shows them (`data/culture/districts/README.md`).

use super::political::{Bounds, LocationCaption, Pack, Ring, english, invalid, unpack, within};
use crate::deep_time::YearCe;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io;
use std::sync::LazyLock;

/// The cells (`y * 36 + x`) with a pack, which is named by its place in this list.
static CELLS: LazyLock<Vec<u16>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/districts/index.json"
    ))
    .expect("the shipped district directory")
});

/// Each country code's label in the caption line, as the rest of the caption writes it.
static COUNTRIES: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/districts/countries.json"
    ))
    .expect("the shipped district countries")
});

/// The districts' borders are this recent.
const SINCE: YearCe = YearCe(2020.);
/// The union some lines end with, above the country.
const UNION: &str = "European Union";
/// The words for a kind of division, which don't tell two names apart.
const KINDS: [&str; 8] = [
    " County",
    " Department",
    " District",
    " Governorate",
    " Municipality",
    " Prefecture",
    " Province",
    " Region",
];

/// The pack that a close caption reads at this cell of the survey, if it reads one.
pub fn pack((x, y): (u16, u16), year: YearCe, lang: &str) -> Option<usize> {
    (year >= SINCE && english(lang)).then_some(())?;
    CELLS.binary_search(&(y * 36 + x)).ok()
}

#[derive(Deserialize)]
struct Division {
    name: String,
    /// A state or province, not a district.
    region: bool,
    country: String,
}

#[derive(Deserialize)]
struct Area {
    bounds: Bounds,
    division: usize,
}

/// One ten-degree cell of today's districts, and of the states and provinces above them.
pub struct DistrictTile {
    divisions: Vec<Division>,
    areas: Vec<Area>,
    polygons: Vec<Vec<Ring>>,
}

impl DistrictTile {
    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        let Pack {
            header: (divisions, areas),
            polygons,
        } = unpack::<(Vec<Division>, Vec<Area>)>(bytes)?;
        if areas.len() != polygons.len() || areas.iter().any(|a| a.division >= divisions.len()) {
            return Err(invalid());
        }
        Ok(Self {
            divisions,
            areas,
            polygons,
        })
    }

    /// Every name a line can show from this cell.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.divisions.iter().map(|d| d.name.as_str())
    }

    /// The caption of a close view, with the district in front where the survey names no local
    /// division, and the state or province where it names none of those either. Land that a line
    /// calls disputed or occupied keeps its line, as does a line for another country.
    pub fn fill(&self, mut caption: LocationCaption, lon: f64, lat: f64) -> LocationCaption {
        let line = &caption.jurisdictions;
        // The country ends the line, but for the union some belong to. An occupier's line ends
        // with the occupation.
        let Some(holder) = line.iter().rfind(|l| *l != UNION) else {
            return caption;
        };
        let disputed = |l: &String| l.contains("(disputed)") || l.contains("(claimed by");
        if caption.names_local_division || line.iter().any(disputed) {
            return caption;
        }
        let district = self.smallest(holder, lon, lat, false);
        let country_only = line.iter().all(|l| l == UNION || l == holder);
        let region = country_only
            .then(|| self.smallest(holder, lon, lat, true))
            .flatten();
        let mut front: Vec<String> = Vec::new();
        for name in [region, district].into_iter().flatten().map(|d| &d.name) {
            let repeats = front
                .iter()
                .chain(line)
                .chain(&caption.place)
                .any(|l| l == name)
                || front.iter().chain(line).any(|l| stem(l) == stem(name));
            if !repeats {
                front.insert(0, name.clone());
            }
        }
        caption.jurisdictions.splice(0..0, front);
        caption
    }

    /// The smallest district, or state or province, over a point in a country.
    fn smallest(&self, country: &str, lon: f64, lat: f64, region: bool) -> Option<&Division> {
        let lon = (lon + 180.).rem_euclid(360.) - 180.;
        self.areas
            .iter()
            .zip(&self.polygons)
            .filter(|(area, rings)| {
                let [w, s, e, n] = area.bounds;
                let d = &self.divisions[area.division];
                (w..=e).contains(&lon)
                    && (s..=n).contains(&lat)
                    && d.region == region
                    && names(&d.country, country)
                    && within(rings, lon, lat)
            })
            .min_by(|(a, _), (b, _)| extent(a.bounds).total_cmp(&extent(b.bounds)))
            .map(|(area, _)| &self.divisions[area.division])
    }
}

/// Whether a label is this country's. A country founded by settlers reads "Australian occupation
/// since 1901" everywhere; elsewhere an occupation is not the country's own land.
fn names(code: &str, label: &str) -> bool {
    COUNTRIES.get(code).is_some_and(|country| {
        label == country || (country.ends_with(" occupation") && label.starts_with(country))
    })
}

fn extent([w, s, e, n]: Bounds) -> f64 {
    (e - w) * (n - s)
}

fn stem(name: &str) -> &str {
    KINDS
        .iter()
        .find_map(|kind| name.strip_suffix(kind))
        .unwrap_or(name)
}

#[cfg(test)]
mod tests {
    use super::super::political::{CaptionTile, cell};
    use super::*;

    const TODAY: YearCe = YearCe(2026.);

    /// The close caption at a point of the shipped survey and districts.
    fn line(lon: f64, lat: f64, year: YearCe) -> String {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets");
        let read = |file: String| {
            std::fs::read(assets.join(file))
                .expect("fetch packs with packaging/fetch_historical.py")
        };
        let at = cell(lon, lat);
        let survey = CaptionTile::decode(&read(format!("ohm-political/{}-{}.opm", at.0, at.1)));
        let caption = survey.unwrap().at(lon, lat, year, "en", true);
        let caption = match pack(at, year, "en") {
            Some(n) => DistrictTile::decode(&read(format!("today-districts/{n}.tdp")))
                .unwrap()
                .fill(caption, lon, lat),
            None => caption,
        };
        caption.lines().0
    }

    #[test]
    fn todays_lines_open_with_the_district() {
        for (lon, lat, expected) in [
            (120.62, 31.31, "Suzhou · Jiangsu · China"),
            (121.47, 31.23, "Huangpu District · China"),
            (72.83, 18.94, "Mumbai City District · Maharashtra · India"),
            (135.77, 35.01, "Kyoto Prefecture · Japan"),
            (
                -121.89,
                36.60,
                "Monterey County · California · US occupation since 1848",
            ),
        ] {
            assert_eq!(line(lon, lat, TODAY), expected);
        }
    }

    /// Lhasa, Ürümqi, Srinagar, Simferopol, Hebron and Laâyoune.
    #[test]
    fn occupied_and_disputed_land_keeps_its_line() {
        for (lon, lat) in [
            (91.13, 29.65),
            (87.60, 43.80),
            (74.80, 34.08),
            (34.10, 44.95),
            (35.10, 31.53),
            (-13.20, 27.15),
        ] {
            let at = cell(lon, lat);
            let caption = || {
                let file = format!("ohm-political/{}-{}.opm", at.0, at.1);
                let assets =
                    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../timefly/assets");
                CaptionTile::decode(&std::fs::read(assets.join(file)).unwrap())
                    .unwrap()
                    .at(lon, lat, TODAY, "en", true)
            };
            assert_eq!(line(lon, lat, TODAY), caption().lines().0);
        }
    }

    #[test]
    fn only_todays_english_captions_read_the_districts() {
        let suzhou = cell(120.62, 31.31);
        assert!(pack(suzhou, TODAY, "en-GB").is_some());
        assert!(pack(suzhou, TODAY, "zh").is_none());
        assert!(pack(suzhou, YearCe(1991.), "en").is_none());
        assert_eq!(line(120.62, 31.31, YearCe(1991.)), "Jiangsu · China");
    }

    fn square(country: &str) -> DistrictTile {
        let division = |name: &str, region| Division {
            name: name.to_owned(),
            region,
            country: country.to_owned(),
        };
        let area = |division, half: f64| Area {
            bounds: [-half, -half, half, half],
            division,
        };
        let ring = |half: i32| {
            let h = half * 10_000_000;
            vec![vec![[-h, -h], [h, -h], [h, h], [-h, h]]]
        };
        DistrictTile {
            divisions: vec![
                division("Upper", false),
                division("Upper Town District", false),
                division("Vale Province", true),
            ],
            areas: vec![area(0, 2.), area(1, 1.), area(2, 3.)],
            polygons: vec![ring(2), ring(1), ring(3)],
        }
    }

    fn filled(line: &[&str], place: Option<&str>, local: bool, lon: f64) -> Vec<String> {
        let caption = LocationCaption {
            place: place.map(str::to_owned),
            jurisdictions: line.iter().map(|l| (*l).to_owned()).collect(),
            names_local_division: local,
        };
        square("FR").fill(caption, lon, 0.).jurisdictions
    }

    #[test]
    fn a_line_gains_only_what_it_lacks() {
        let country = &["France", UNION][..];
        // The smallest district, then the province where the line names none.
        assert_eq!(
            filled(country, None, false, 0.),
            ["Upper Town District", "Vale Province", "France", UNION]
        );
        assert_eq!(
            filled(&["Vale", "France"], None, false, 0.),
            ["Upper Town District", "Vale", "France"]
        );
        assert_eq!(
            filled(country, None, false, 2.5),
            ["Vale Province", "France", UNION]
        );
        // The place line already has the district's name, or the line a local division.
        assert_eq!(
            filled(country, Some("Upper"), false, 1.5),
            ["Vale Province", "France", UNION]
        );
        assert_eq!(filled(country, None, true, 0.), country);
        // Another country's land, a dispute, open sea.
        assert_eq!(filled(&["Spain"], None, false, 0.), ["Spain"]);
        assert_eq!(
            filled(&["France", "Vale (disputed)"], None, false, 0.),
            ["France", "Vale (disputed)"]
        );
        assert_eq!(filled(&[], None, false, 0.), [""; 0]);
        assert_eq!(filled(country, None, false, 5.), country);
    }

    #[test]
    fn a_settler_country_is_named_by_its_occupation() {
        assert!(names("AU", "Australian occupation since 1901"));
        assert!(!names("CN", "Chinese occupation since 1951"));
        assert!(names("CN", "China"));
        assert!(!names("??", "China"));
    }
}
