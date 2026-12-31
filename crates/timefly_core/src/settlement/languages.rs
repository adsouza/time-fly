//! Which language is heard in a modern town's streets, for the recordings the game plays there
//! (`timefly::audio::beds`), and where the towns are the Americas' own peoples'.
//!
//! Countries are grouped by the language family most of their people speak in public (Tony,
//! 2026-12-21). A town takes the country of the nearest recorded city lived in at the age
//! ([`super::recorded`]), except in Australia, whose north lies closer to Indonesia's recorded
//! cities than to its own and is told by its outline. Countries split between families (India,
//! Sri Lanka, Nigeria, Mali, Sudan, Uganda) are divided where their people are ([`of_place`]). Languages
//! too far from any family here go with a neighbour that is also widely spoken there;
//! [`of_country`] says where.

use crate::culture::regions::Regions;
use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{GeoDir, geo_to_latlon};

use super::contact::native_area;
use super::recorded::shipped_cities;

/// A family, or a group of neighbouring ones, of languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LanguageGroup {
    /// Australia's and New Zealand's English.
    AustralianEnglish,
    /// English elsewhere.
    English,
    /// Germanic languages other than English.
    Germanic,
    /// Spanish, and all of Latin America.
    Spanish,
    /// Romance languages other than Spanish.
    Romance,
    BaltoSlavic,
    /// Arabic and Hebrew.
    Semitic,
    /// Amharic, Oromo, Tigrinya and Somali: the Horn's Semitic and Cushitic languages.
    Ethiopian,
    /// Hausa.
    Chadic,
    /// Kanuri, Songhay, Dinka, Nuer and their kin.
    NiloSaharan,
    /// West Africa's Niger–Congo languages.
    NigerCongo,
    /// Swahili, Zulu, Lingala and their kin: the Niger–Congo languages of central, eastern and
    /// southern Africa.
    Bantu,
    /// Persian, Dari, Pashto and Tajik.
    Iranian,
    Turkic,
    /// Hindi, Bengali, Marathi, Punjabi, Sinhala and their kin.
    IndoAryan,
    /// Tamil, Telugu, Kannada and Malayalam.
    Dravidian,
    Chinese,
    Japanese,
    Korean,
    Burmese,
    /// Thai and Lao.
    Tai,
    /// Vietnamese and Khmer.
    Austroasiatic,
    /// Malay, Javanese, Tagalog, Malagasy and their kin.
    Austronesian,
}

/// The language group of most of a country, as the recorded cities name it, or `None` for one this
/// table doesn't know.
pub fn of_country(country: &str) -> Option<LanguageGroup> {
    use LanguageGroup::*;
    Some(match country {
        "Australia" | "New Zealand" => AustralianEnglish,
        "Belize"
        | "Britain"
        | "Canada"
        | "Guyana"
        | "Ireland"
        | "Jamaica"
        | "Trinidad and Tobago"
        | "United Kingdom"
        | "United States of America"
        | "Wales" => English,
        // Finland with Swedish, its other national language.
        "Austria" | "Belgium" | "Denmark" | "Finland" | "Germany" | "Netherlands" | "Norway"
        | "Suriname" | "Sweden" | "Switzerland" => Germanic,
        // All of Latin America shares one voice, Brazil too (Tony, 2026-12-21).
        "Argentina" | "Bolivia" | "Brazil" | "Chile" | "Colombia" | "Costa Rica" | "Cuba"
        | "Dominican Republic" | "Ecuador" | "El Salvador" | "Guatemala" | "Honduras"
        | "Mexico" | "Nicaragua" | "Panama" | "Paraguay" | "Peru" | "Puerto Rico" | "Spain"
        | "Uraguay" | "Venezuela" => Spanish,
        // Greece, Cyprus and Albania with Italy across the sea; Haiti and Mauritius for their
        // French creoles.
        "Albania"
        | "Cyprus"
        | "France"
        | "Greece"
        | "Haiti"
        | "Italy"
        | "Mauritius"
        | "Portugal"
        | "Republic of Moldova"
        | "Romania" => Romance,
        // Hungary and Estonia with their neighbours; Armenia and Georgia with Russian, their
        // common second language.
        "Armenia"
        | "Belarus"
        | "Bosnia and Herzegovina"
        | "Bulgaria"
        | "Crimea"
        | "Croatia"
        | "Czech Republic"
        | "Estonia"
        | "Georgia"
        | "Hungary"
        | "Latvia"
        | "Lithuania"
        | "North Macedonia"
        | "Poland"
        | "Russian Federation"
        | "Serbia"
        | "Slovakia"
        | "Slovenia"
        | "Ukraine" => BaltoSlavic,
        "Algeria" | "Algiers" | "Egypt" | "Iraq" | "Israel" | "Jordan" | "Kuwait" | "Lebanon"
        | "Libya" | "Malta" | "Mauritania" | "Morocco" | "Oman" | "Palestine" | "Saudi Arabia"
        | "Sudan" | "Syria" | "Tunisia" | "Yemen" => Semitic,
        "Afghanistan" | "Iran" | "Tajikistan" => Iranian,
        // Mongolia with Central Asia; "Syria/Turkey" is Antioch.
        "Azerbaijan" | "Kazakhstan" | "Kyrgyzstan" | "Mongolia" | "Syria/Turkey" | "Turkey"
        | "Turkmenistan" | "Uzbekistan" => Turkic,
        "Bangladesh" | "India" | "Nepal" | "Pakistan" | "Sri Lanka" => IndoAryan,
        "China" | "Singapore" | "Taiwan" => Chinese,
        "Japan" => Japanese,
        "Dem. People's Republic of Korea" | "Republic of Korea" => Korean,
        "Cambodia" | "Vietnam" => Austroasiatic,
        "Lao People's Democratic Republic" | "Thailand" => Tai,
        "Myanmar" => Burmese,
        "Brunei" | "Indonesia" | "Madagascar" | "Malaysia" | "Philippines" => Austronesian,
        "Ethiopia" => Ethiopian,
        "Niger" => Chadic,
        "Chad" => NiloSaharan,
        "Benin" | "Burkina Faso" | "Cote D'Ivoire" | "Ghana" | "Guinea" | "Mali" | "Nigeria"
        | "Senegal" | "Sierra Leone" => NigerCongo,
        "Angola"
        | "Congo"
        | "Democratic Republic of the Congo"
        | "Kenya"
        | "Mozambique"
        | "South Africa"
        | "Tanzania"
        | "Uganda"
        | "Zambia"
        | "Zimbabwe" => Bantu,
        _ => return None,
    })
}

/// The northern edge of the Dravidian languages in India, as (longitude, latitude) from the west
/// coast to the east: the states of Karnataka and Telangana, then Andhra Pradesh.
const DRAVIDIAN_NORTH: [(f64, f64); 11] = [
    (73.5, 14.7),
    (74.3, 15.0),
    (74.4, 15.6),
    (74.7, 16.6),
    (75.8, 17.4),
    (77.3, 18.5),
    (77.8, 19.5),
    (79.9, 19.0),
    (81.0, 17.8),
    (82.5, 18.2),
    (84.7, 19.1),
];

/// Whether an Indian town is south of [`DRAVIDIAN_NORTH`].
pub(crate) fn in_dravidian_india(lat: f64, lon: f64) -> bool {
    let (first, last) = (
        DRAVIDIAN_NORTH[0],
        DRAVIDIAN_NORTH[DRAVIDIAN_NORTH.len() - 1],
    );
    let lon = lon.clamp(first.0, last.0);
    DRAVIDIAN_NORTH.windows(2).any(|w| {
        let ((west, a), (east, b)) = (w[0], w[1]);
        (west..=east).contains(&lon) && lat < a + (b - a) * (lon - west) / (east - west)
    })
}

/// The language group of a town at `(lat, lon)` in `country`: the country's ([`of_country`]), or
/// its own part's where the country is split.
fn of_place(country: &str, lat: f64, lon: f64) -> Option<LanguageGroup> {
    use LanguageGroup::*;
    Some(match country {
        "India" if in_dravidian_india(lat, lon) => Dravidian,
        // The Tamil north.
        "Sri Lanka" if lat > 8.6 => Dravidian,
        // Borno's Kanuri, and the Hausa north.
        "Nigeria" if lat > 10.5 && lon > 11.5 => NiloSaharan,
        "Nigeria" if lat > 10.0 => Chadic,
        // The Songhay along the Niger's bend.
        "Mali" if lat > 15.5 => NiloSaharan,
        // South Sudan, and the Nilotic north of Uganda.
        "Sudan" if lat < 10.0 => NiloSaharan,
        "Uganda" if lat > 2.0 => NiloSaharan,
        _ => return of_country(country),
    })
}

/// The languages of the streets at `geo` at `age`, or `None` before any recorded city.
pub fn street_language(geo: GeoDir, age: YearsBp) -> Option<LanguageGroup> {
    if in_australia(geo) {
        return Some(LanguageGroup::AustralianEnglish);
    }
    let city = shipped_cities()
        .iter()
        .filter(|c| c.people_at(age).is_some_and(|people| people > 0.0))
        .max_by(|a, b| a.centre.0.dot(geo.0).total_cmp(&b.centre.0.dot(geo.0)))?;
    // French in Quebec.
    if matches!(city.name.as_str(), "Montreal" | "Quebec") {
        return Some(LanguageGroup::Romance);
    }
    let (lat, lon) = geo_to_latlon(geo);
    of_place(&city.country, lat, lon)
}

/// Latitudes and longitudes that hold Australia and its outline's coastal slack.
const AUSTRALIA: [std::ops::RangeInclusive<f64>; 2] = [-45.0..=-9.5, 112.0..=155.0];

/// Whether `geo` lies in Australia, or within the outline's coastal slack of it.
pub(crate) fn in_australia(geo: GeoDir) -> bool {
    // Every shop front asks, and the regions' outlines take long to search.
    let (lat, lon) = geo_to_latlon(geo);
    if !AUSTRALIA[0].contains(&lat) || !AUSTRALIA[1].contains(&lon) {
        return false;
    }
    let regions = Regions::shipped();
    regions
        .containing_by_coast(geo)
        .first()
        .is_some_and(|&r| regions.get(r).id == "australia")
}

/// The Americas' longitudes, Greenland and the Aleutians left out.
const AMERICAS_LON: std::ops::RangeInclusive<f64> = -170.0..=-30.0;

/// Whether a town at `geo` and `age` is one of the Americas' own peoples': all of them before
/// 1492, and after it where [`native_area`] still has them building.
pub fn indigenous_americas(geo: GeoDir, age: YearsBp) -> bool {
    AMERICAS_LON.contains(&geo_to_latlon(geo).1)
        && (age.date() < YearCe(1492.0) || native_area(geo, age).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::culture::regions::COAST_SLACK_KM;
    use crate::geo::latlon_to_geo;

    #[test]
    fn australias_box_holds_its_outline_and_the_slack() {
        let regions = Regions::shipped();
        let land = regions.all().iter().find(|r| r.id == "australia").unwrap();
        let slack = COAST_SLACK_KM / 111.0;
        for &corner in land.polygons.iter().flat_map(|p| p.vertices()) {
            let (lat, lon) = geo_to_latlon(GeoDir(corner));
            for by in [-slack, slack] {
                assert!(AUSTRALIA[0].contains(&(lat + by)), "{lat} {lon}");
                let by = by / lat.to_radians().cos();
                assert!(AUSTRALIA[1].contains(&(lon + by)), "{lat} {lon}");
            }
        }
    }

    fn language(lat: f64, lon: f64, year: i32) -> Option<LanguageGroup> {
        street_language(latlon_to_geo(lat, lon), YearsBp::of_year(year))
    }

    #[test]
    fn every_modern_citys_country_has_a_language_group() {
        let mut missing = std::collections::BTreeSet::new();
        for year in [1929, 1950, 1991, 2026] {
            let age = YearsBp::of_year(year);
            missing.extend(
                shipped_cities()
                    .iter()
                    .filter(|c| c.people_at(age).is_some_and(|p| p > 0.0))
                    .filter(|c| of_country(&c.country).is_none())
                    .map(|c| (c.country.as_str(), c.name.as_str())),
            );
        }
        assert!(missing.is_empty(), "no language group for {missing:?}");
    }

    #[test]
    fn towns_speak_their_countrys_languages() {
        use LanguageGroup::*;
        for (place, lat, lon, want) in [
            ("Melbourne", -37.81, 144.96, AustralianEnglish),
            // Nearer to Makassar than to any recorded Australian city.
            ("Darwin", -12.46, 130.84, AustralianEnglish),
            ("Kupang", -10.17, 123.6, Austronesian),
            ("Auckland", -36.85, 174.76, AustralianEnglish),
            ("New York", 40.75, -73.98, English),
            ("London", 51.5, -0.12, English),
            ("Montreal", 45.5, -73.57, Romance),
            ("Toronto", 43.65, -79.38, English),
            ("Berlin", 52.52, 13.4, Germanic),
            ("Paris", 48.86, 2.35, Romance),
            ("Madrid", 40.42, -3.7, Spanish),
            ("Mexico City", 19.43, -99.13, Spanish),
            ("São Paulo", -23.55, -46.63, Spanish),
            ("Moscow", 55.75, 37.62, BaltoSlavic),
            ("Istanbul", 41.01, 28.97, Turkic),
            ("Tehran", 35.69, 51.39, Iranian),
            ("Cairo", 30.04, 31.24, Semitic),
            ("Marrakesh", 31.63, -7.99, Semitic),
            ("Delhi", 28.65, 77.23, IndoAryan),
            ("Mumbai", 19.08, 72.88, IndoAryan),
            ("Kolkata", 22.57, 88.36, IndoAryan),
            ("Goa", 15.3, 74.1, IndoAryan),
            ("Solapur", 17.66, 75.91, IndoAryan),
            ("Karachi", 24.86, 67.01, IndoAryan),
            ("Colombo", 6.93, 79.85, IndoAryan),
            ("Jaffna", 9.67, 80.01, Dravidian),
            ("Chennai", 13.08, 80.27, Dravidian),
            ("Hyderabad", 17.39, 78.49, Dravidian),
            ("Bengaluru", 12.97, 77.59, Dravidian),
            ("Kochi", 9.93, 76.27, Dravidian),
            ("Visakhapatnam", 17.69, 83.22, Dravidian),
            ("Beijing", 39.9, 116.4, Chinese),
            ("Hong Kong", 22.3, 114.17, Chinese),
            ("Tokyo", 35.68, 139.76, Japanese),
            ("Seoul", 37.57, 126.98, Korean),
            ("Bangkok", 13.75, 100.5, Tai),
            ("Vientiane", 17.97, 102.63, Tai),
            ("Yangon", 16.8, 96.16, Burmese),
            ("Hanoi", 21.03, 105.85, Austroasiatic),
            ("Phnom Penh", 11.56, 104.92, Austroasiatic),
            ("Manila", 14.6, 120.98, Austronesian),
            ("Kuala Lumpur", 3.15, 101.7, Austronesian),
            ("Jakarta", -6.2, 106.85, Austronesian),
            ("Lagos", 6.45, 3.4, NigerCongo),
            ("Nairobi", -1.29, 36.82, Bantu),
            ("Johannesburg", -26.2, 28.05, Bantu),
            ("Kano", 12.0, 8.52, Chadic),
            ("Maiduguri", 11.85, 13.15, NiloSaharan),
            ("Timbuktu", 16.77, -3.01, NiloSaharan),
            ("Addis Ababa", 9.03, 38.74, Ethiopian),
            ("Khartoum", 15.5, 32.56, Semitic),
            ("Juba", 4.85, 31.6, NiloSaharan),
        ] {
            assert_eq!(language(lat, lon, 2026), Some(want), "{place}");
            assert_eq!(language(lat, lon, 1929), Some(want), "{place} in 1929");
        }
    }

    #[test]
    fn the_americas_towns_are_their_own_peoples_until_contact() {
        for (place, lat, lon, year, want) in [
            ("Tenochtitlan", 19.43, -99.13, 1450, true),
            ("Cahokia", 38.66, -90.06, 1200, true),
            ("Cusco", -13.52, -71.98, 1450, true),
            ("Cusco under the Inca", -13.52, -71.98, 1526, true),
            ("Cusco under Spain", -13.52, -71.98, 1776, false),
            ("Mexico City", 19.43, -99.13, 1776, false),
            ("Mexico City", 19.43, -99.13, 2026, false),
            ("London", 51.5, -0.12, 1200, false),
            ("Kyoto", 35.01, 135.77, 1200, false),
        ] {
            let geo = latlon_to_geo(lat, lon);
            assert_eq!(
                indigenous_americas(geo, YearsBp::of_year(year)),
                want,
                "{place} in {year}"
            );
        }
    }
}
