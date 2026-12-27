//! Location- and era-appropriate languages and translated names for procedural streetfront
//! commercial signs. Languages are chosen from the storefront's coordinates and calendar year,
//! never from the user's locale.

mod ar;
mod bn;
mod de;
mod el;
mod es;
mod fa;
mod fr;
mod hi;
mod id;
mod it;
mod ja;
mod ko;
mod nl;
mod pl;
mod pt;
mod ru;
mod sw;
mod th;
mod tr;
mod vi;
mod zh_hans;
mod zh_hant;

use crate::deep_time::YearCe;
use crate::geo::{EARTH_RADIUS_KM, GeoDir, geo_to_latlon};
use crate::settlement::contact::native_area;
use crate::settlement::languages::{in_australia, in_dravidian_india, indigenous_americas};
use crate::settlement::recorded::{RecordedCity, shipped_cities};

use super::SHOP_COUNT;

/// Language used on a storefront's fascia signboard.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum SignLanguage {
    English,
    Spanish,
    French,
    Portuguese,
    German,
    Italian,
    Dutch,
    Polish,
    Turkish,
    Indonesian,
    Vietnamese,
    Swahili,
    Russian,
    Greek,
    Arabic,
    Persian,
    Hindi,
    Bengali,
    ChineseSimplified,
    ChineseTraditional,
    Japanese,
    Korean,
    Thai,
}

impl SignLanguage {
    /// Every supported signboard language.
    pub const ALL: [SignLanguage; 23] = [
        Self::English,
        Self::Spanish,
        Self::French,
        Self::Portuguese,
        Self::German,
        Self::Italian,
        Self::Dutch,
        Self::Polish,
        Self::Turkish,
        Self::Indonesian,
        Self::Vietnamese,
        Self::Swahili,
        Self::Russian,
        Self::Greek,
        Self::Arabic,
        Self::Persian,
        Self::Hindi,
        Self::Bengali,
        Self::ChineseSimplified,
        Self::ChineseTraditional,
        Self::Japanese,
        Self::Korean,
        Self::Thai,
    ];

    /// Whether the script is written right-to-left.
    pub const fn is_rtl(self) -> bool {
        matches!(self, Self::Arabic | Self::Persian)
    }
}

const TABLES: [&[&str; SHOP_COUNT]; 22] = [
    &es::NAMES,
    &fr::NAMES,
    &pt::NAMES,
    &de::NAMES,
    &it::NAMES,
    &nl::NAMES,
    &pl::NAMES,
    &tr::NAMES,
    &id::NAMES,
    &vi::NAMES,
    &sw::NAMES,
    &ru::NAMES,
    &el::NAMES,
    &ar::NAMES,
    &fa::NAMES,
    &hi::NAMES,
    &bn::NAMES,
    &zh_hans::NAMES,
    &zh_hant::NAMES,
    &ja::NAMES,
    &ko::NAMES,
    &th::NAMES,
];

/// Returns the translated signboard name for shop `id` in `lang`.
pub fn shop_name(id: u16, lang: SignLanguage) -> &'static str {
    let idx = usize::from(id) % SHOP_COUNT;
    if lang == SignLanguage::English {
        super::SHOPS[idx].name
    } else {
        TABLES[lang as usize - 1][idx]
    }
}

const COUNTRY_LANGS: &[(&str, SignLanguage)] = &[
    // Spanish
    ("Argentina", SignLanguage::Spanish),
    ("Bolivia", SignLanguage::Spanish),
    ("Chile", SignLanguage::Spanish),
    ("Colombia", SignLanguage::Spanish),
    ("Cuba", SignLanguage::Spanish),
    ("Dominican Republic", SignLanguage::Spanish),
    ("Ecuador", SignLanguage::Spanish),
    ("El Salvador", SignLanguage::Spanish),
    ("Guatemala", SignLanguage::Spanish),
    ("Honduras", SignLanguage::Spanish),
    ("Mexico", SignLanguage::Spanish),
    ("Nicaragua", SignLanguage::Spanish),
    ("Panama", SignLanguage::Spanish),
    ("Paraguay", SignLanguage::Spanish),
    ("Peru", SignLanguage::Spanish),
    ("Puerto Rico", SignLanguage::Spanish),
    ("Spain", SignLanguage::Spanish),
    ("Uraguay", SignLanguage::Spanish),
    ("Venezuela", SignLanguage::Spanish),
    // French
    ("Benin", SignLanguage::French),
    ("Burkina Faso", SignLanguage::French),
    ("Chad", SignLanguage::French),
    ("Congo", SignLanguage::French),
    ("Cote D'Ivoire", SignLanguage::French),
    ("Democratic Republic of the Congo", SignLanguage::French),
    ("France", SignLanguage::French),
    ("Guinea", SignLanguage::French),
    ("Haiti", SignLanguage::French),
    ("Madagascar", SignLanguage::French),
    ("Mali", SignLanguage::French),
    ("Mauritius", SignLanguage::French),
    ("Niger", SignLanguage::French),
    ("Senegal", SignLanguage::French),
    // Portuguese
    ("Angola", SignLanguage::Portuguese),
    ("Brazil", SignLanguage::Portuguese),
    ("Mozambique", SignLanguage::Portuguese),
    ("Portugal", SignLanguage::Portuguese),
    // German
    ("Austria", SignLanguage::German),
    ("Germany", SignLanguage::German),
    // Italian
    ("Italy", SignLanguage::Italian),
    ("Malta", SignLanguage::Italian),
    // Dutch
    ("Netherlands", SignLanguage::Dutch),
    ("Suriname", SignLanguage::Dutch),
    // Polish
    ("Poland", SignLanguage::Polish),
    // Turkish
    ("Turkey", SignLanguage::Turkish),
    ("Syria/Turkey", SignLanguage::Turkish),
    ("Turkey/Syria", SignLanguage::Turkish),
    // Greek
    ("Cyprus", SignLanguage::Greek),
    ("Greece", SignLanguage::Greek),
    // Russian
    ("Belarus", SignLanguage::Russian),
    ("Crimea", SignLanguage::Russian),
    ("Russian Federation", SignLanguage::Russian),
    ("Ukraine", SignLanguage::Russian),
    // Arabic
    ("Algeria", SignLanguage::Arabic),
    ("Algiers", SignLanguage::Arabic),
    ("Egypt", SignLanguage::Arabic),
    ("Iraq", SignLanguage::Arabic),
    ("Jordan", SignLanguage::Arabic),
    ("Kuwait", SignLanguage::Arabic),
    ("Lebanon", SignLanguage::Arabic),
    ("Libya", SignLanguage::Arabic),
    ("Mauritania", SignLanguage::Arabic),
    ("Morocco", SignLanguage::Arabic),
    ("Oman", SignLanguage::Arabic),
    ("Palestine", SignLanguage::Arabic),
    ("Saudi Arabia", SignLanguage::Arabic),
    ("Sudan", SignLanguage::Arabic),
    ("Syria", SignLanguage::Arabic),
    ("Tunisia", SignLanguage::Arabic),
    ("Yemen", SignLanguage::Arabic),
    // Persian
    ("Afghanistan", SignLanguage::Persian),
    ("Iran", SignLanguage::Persian),
    // South Asia
    ("India", SignLanguage::Hindi),
    ("Nepal", SignLanguage::Hindi),
    ("Bangladesh", SignLanguage::Bengali),
    // East Asia
    ("Japan", SignLanguage::Japanese),
    ("Dem. People's Republic of Korea", SignLanguage::Korean),
    ("Republic of Korea", SignLanguage::Korean),
    // Southeast Asia
    ("Brunei", SignLanguage::Indonesian),
    ("Indonesia", SignLanguage::Indonesian),
    ("Malaysia", SignLanguage::Indonesian),
    ("Vietnam", SignLanguage::Vietnamese),
    ("Lao People's Democratic Republic", SignLanguage::Thai),
    ("Thailand", SignLanguage::Thai),
    // East Africa
    ("Kenya", SignLanguage::Swahili),
    ("Tanzania", SignLanguage::Swahili),
    ("Uganda", SignLanguage::Swahili),
];

const SOVIET_LINGUA_FRANCA: &[&str] = &[
    "Estonia",
    "Latvia",
    "Lithuania",
    "Georgia",
    "Armenia",
    "Republic of Moldova",
    "Uzbekistan",
    "Turkmenistan",
];

fn nearest_recorded_city(geo: GeoDir, year: YearCe) -> Option<&'static RecordedCity> {
    let age = year.age();
    let cities = shipped_cities();
    let inhabited = cities
        .iter()
        .filter(|c| c.people_at(age).is_some_and(|p| p > 0.0))
        .max_by(|a, b| a.centre.0.dot(geo.0).total_cmp(&b.centre.0.dot(geo.0)));
    if let Some(city) = inhabited
        && city.centre.0.dot(geo.0) >= (350.0 / EARTH_RADIUS_KM).cos()
    {
        return Some(city);
    }
    cities
        .iter()
        .max_by(|a, b| a.centre.0.dot(geo.0).total_cmp(&b.centre.0.dot(geo.0)))
}

fn pre_contact_language(
    geo: GeoDir,
    lat: f64,
    lon: f64,
    year: YearCe,
) -> Option<Option<SignLanguage>> {
    let age = year.age();
    if indigenous_americas(geo, age) {
        return Some(None);
    }
    if in_australia(geo) {
        return Some(if year < 1788.0 {
            None
        } else {
            Some(SignLanguage::English)
        });
    }
    if (-48.0..=-33.0).contains(&lat) && (165.0..=180.0).contains(&lon) {
        if year < 1840.0 || native_area(geo, age).is_some() {
            return Some(None);
        }
        return Some(Some(SignLanguage::English));
    }
    None
}

fn east_asia_override(
    city: &str,
    country: &str,
    lat: f64,
    lon: f64,
    year: YearCe,
) -> Option<SignLanguage> {
    let is_hk_macau = matches!(city, "Hong Kong" | "Macao")
        || ((22.0..=22.6).contains(&lat) && (113.4..=114.5).contains(&lon));
    if country == "Taiwan" || is_hk_macau {
        return Some(SignLanguage::ChineseTraditional);
    }
    match country {
        "China" if year < 1956.0 => Some(SignLanguage::ChineseTraditional),
        "China" => Some(SignLanguage::ChineseSimplified),
        "Republic of Korea" | "Dem. People's Republic of Korea" if year < 1446.0 => {
            Some(SignLanguage::ChineseTraditional)
        }
        "Vietnam" if year < 1900.0 => Some(SignLanguage::ChineseTraditional),
        _ => None,
    }
}

fn us_canada_override(
    city: &str,
    country: &str,
    lat: f64,
    lon: f64,
    year: YearCe,
) -> Option<SignLanguage> {
    if country == "Canada" {
        let in_quebec = matches!(city, "Montreal" | "Quebec")
            || ((45.0..=52.0).contains(&lat) && (-79.5..=-64.0).contains(&lon));
        return Some(if in_quebec || year < 1763.0 {
            SignLanguage::French
        } else {
            SignLanguage::English
        });
    }
    if country != "United States of America" {
        return None;
    }
    let new_amsterdam = (40.4..=42.8).contains(&lat) && (-74.5..=-73.5).contains(&lon);
    let lower_la = (28.5..=33.0).contains(&lat) && (-94.0..=-88.5).contains(&lon);
    let upper_la = (37.5..=43.0).contains(&lat) && (-91.5..=-82.5).contains(&lon);
    let new_spain = lat < 38.5 && (-125.0..=-94.0).contains(&lon);
    let spanish_fl = lat < 31.0 && (-87.5..=-80.0).contains(&lon);
    Some(
        if new_amsterdam && (YearCe(1624.0)..YearCe(1664.0)).contains(&year) {
            SignLanguage::Dutch
        } else if (lower_la && (YearCe(1699.0)..YearCe(1803.0)).contains(&year))
            || (upper_la && (YearCe(1701.0)..YearCe(1763.0)).contains(&year))
        {
            SignLanguage::French
        } else if (new_spain && year < 1848.0) || (spanish_fl && year < 1821.0) {
            SignLanguage::Spanish
        } else {
            SignLanguage::English
        },
    )
}

fn historical_override(
    city: &str,
    country: &str,
    lat: f64,
    lon: f64,
    year: YearCe,
) -> Option<SignLanguage> {
    if let Some(lang) = east_asia_override(city, country, lat, lon, year) {
        return Some(lang);
    }
    if let Some(lang) = us_canada_override(city, country, lat, lon, year) {
        return Some(lang);
    }
    if matches!(country, "Turkey" | "Syria/Turkey" | "Turkey/Syria") && year < 1453.0 && lon < 31.0
    {
        return Some(SignLanguage::Greek);
    }
    if country == "Spain" {
        let granada = lat < 37.6 && (-5.5..=-1.5).contains(&lon) && year < 1492.0;
        let cordoba = lat < 38.2 && (-6.5..=-4.0).contains(&lon) && year < 1248.0;
        if granada || cordoba {
            return Some(SignLanguage::Arabic);
        }
    }
    if country == "Philippines" {
        return Some(if year < 1898.0 {
            SignLanguage::Spanish
        } else {
            SignLanguage::English
        });
    }
    if country == "South Africa"
        && lat < -32.0
        && lon < 21.0
        && (YearCe(1652.0)..YearCe(1806.0)).contains(&year)
    {
        return Some(SignLanguage::Dutch);
    }
    if matches!(city, "Wroclaw" | "Gdansk" | "Elblag" | "Szczecin") {
        return Some(if year < 1945.0 {
            SignLanguage::German
        } else {
            SignLanguage::Polish
        });
    }
    eurasia_override(country, year)
}

fn eurasia_override(country: &str, year: YearCe) -> Option<SignLanguage> {
    match country {
        "Palestine" => Some(SignLanguage::Arabic),
        "Israel" => Some(if year < 1948.0 {
            SignLanguage::Arabic
        } else {
            SignLanguage::English
        }),
        "Tajikistan" => Some(if year < 1929.0 {
            SignLanguage::Persian
        } else {
            SignLanguage::Russian
        }),
        "Uzbekistan" if year < 1922.0 => Some(SignLanguage::Persian),
        "Kazakhstan" | "Kyrgyzstan" => Some(SignLanguage::Russian),
        "Azerbaijan" => Some(if (YearCe(1920.0)..YearCe(1991.0)).contains(&year) {
            SignLanguage::Russian
        } else {
            SignLanguage::Turkish
        }),
        _ if SOVIET_LINGUA_FRANCA.contains(&country) => {
            Some(if (YearCe(1922.0)..YearCe(1991.0)).contains(&year) {
                SignLanguage::Russian
            } else {
                SignLanguage::English
            })
        }
        _ => None,
    }
}

fn regional_override(
    city: &str,
    country: &str,
    lat: f64,
    lon: f64,
    year: YearCe,
) -> Option<SignLanguage> {
    let bengal = country == "Bangladesh"
        || matches!(city, "Calcutta" | "Dhaka" | "Chittagong" | "Dinajpur")
        || ((21.0..=27.0).contains(&lat) && (86.5..=92.7).contains(&lon));
    if bengal && matches!(country, "India" | "Bangladesh") {
        return Some(SignLanguage::Bengali);
    }
    if country == "India" && in_dravidian_india(lat, lon) {
        return Some(SignLanguage::English);
    }
    match country {
        "Belgium" => {
            let brussels = city == "Brussel"
                || ((50.78..=50.92).contains(&lat) && (4.24..=4.50).contains(&lon));
            Some(if brussels || lat < 50.82 {
                SignLanguage::French
            } else {
                SignLanguage::Dutch
            })
        }
        "Switzerland" if lon < 7.15 => Some(SignLanguage::French),
        "Switzerland" if lat < 46.4 && lon > 8.4 => Some(SignLanguage::Italian),
        "Switzerland" => Some(SignLanguage::German),
        "Sudan" if lat < 10.0 => Some(SignLanguage::English),
        "Mali" | "Niger" if year < 1890.0 && lat > 15.0 => Some(SignLanguage::Arabic),
        _ => None,
    }
}

fn country_language(country: &str) -> SignLanguage {
    COUNTRY_LANGS
        .iter()
        .find(|&&(name, _)| name == country)
        .map_or(SignLanguage::English, |&(_, lang)| lang)
}

/// Picks the signboard language appropriate to `geo` in calendar `year`, or `None` when
/// procedural commercial fascia signboards should not appear (pre-contact Americas, Australia,
/// or New Zealand).
pub fn sign_language(geo: GeoDir, year: YearCe) -> Option<SignLanguage> {
    let (lat, lon) = geo_to_latlon(geo);
    if let Some(decision) = pre_contact_language(geo, lat, lon, year) {
        return decision;
    }
    let city = nearest_recorded_city(geo, year)?;
    let (name, country) = (city.name.as_str(), city.country.as_str());
    historical_override(name, country, lat, lon, year)
        .or_else(|| regional_override(name, country, lat, lon, year))
        .or_else(|| Some(country_language(country)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;
    use crate::settlement::city::shopfronts::{SHOPS, SOLE_MATES_COBBLER, SOLE_MATES_FISH};

    fn lang_at(lat: f64, lon: f64, year: f64) -> Option<SignLanguage> {
        sign_language(latlon_to_geo(lat, lon), YearCe(year))
    }

    #[test]
    fn every_language_table_is_complete_clean_and_preserves_sole_mates() {
        assert_eq!(TABLES.len() + 1, SignLanguage::ALL.len());
        assert_eq!(
            shop_name(SOLE_MATES_FISH, SignLanguage::English),
            shop_name(SOLE_MATES_COBBLER, SignLanguage::English),
            "English Sole Mates pair mismatch"
        );
        for lang in SignLanguage::ALL {
            for id in 0..SHOP_COUNT as u16 {
                let s = shop_name(id, lang);
                assert!(!s.is_empty(), "empty name in {lang:?} at {id}");
                assert_eq!(s.trim(), s, "untrimmed name {s:?} in {lang:?} at {id}");
                assert!(
                    !s.chars().any(char::is_control),
                    "control char in {s:?} ({lang:?} at {id})"
                );
            }
        }
    }

    #[test]
    fn translations_use_expected_scripts_and_differ_from_english() {
        let has_range = |s: &str, f: fn(char) -> bool| s.chars().any(f);
        let is_cyrillic = |c: char| ('\u{0400}'..='\u{04FF}').contains(&c);
        let is_greek = |c: char| ('\u{0370}'..='\u{03FF}').contains(&c);
        let is_arabic = |c: char| ('\u{0600}'..='\u{06FF}').contains(&c);
        let is_devanagari = |c: char| ('\u{0900}'..='\u{097F}').contains(&c);
        let is_bengali = |c: char| ('\u{0980}'..='\u{09FF}').contains(&c);
        let is_thai = |c: char| ('\u{0E00}'..='\u{0E7F}').contains(&c);
        let is_han = |c: char| ('\u{4E00}'..='\u{9FFF}').contains(&c);
        let is_ja = |c: char| {
            ('\u{3040}'..='\u{30FF}').contains(&c) || ('\u{4E00}'..='\u{9FFF}').contains(&c)
        };
        let is_hangul = |c: char| ('\u{AC00}'..='\u{D7AF}').contains(&c);

        type ScriptCheck = (SignLanguage, fn(char) -> bool);
        let checks: &[ScriptCheck] = &[
            (SignLanguage::Russian, is_cyrillic),
            (SignLanguage::Greek, is_greek),
            (SignLanguage::Arabic, is_arabic),
            (SignLanguage::Persian, is_arabic),
            (SignLanguage::Hindi, is_devanagari),
            (SignLanguage::Bengali, is_bengali),
            (SignLanguage::Thai, is_thai),
            (SignLanguage::ChineseSimplified, is_han),
            (SignLanguage::ChineseTraditional, is_han),
            (SignLanguage::Japanese, is_ja),
            (SignLanguage::Korean, is_hangul),
        ];
        for &(lang, pred) in checks {
            for id in 0..SHOP_COUNT as u16 {
                let s = shop_name(id, lang);
                assert!(has_range(s, pred), "{lang:?}[{id}] = {s:?} missing script");
            }
        }
        for lang in SignLanguage::ALL {
            if lang == SignLanguage::English {
                continue;
            }
            let same = (0..SHOP_COUNT)
                .filter(|&i| shop_name(i as u16, lang) == SHOPS[i].name)
                .count();
            assert!(
                same <= SHOP_COUNT / 20,
                "{lang:?} has too many untranslated entries: {same}"
            );
        }
    }

    #[test]
    fn sign_language_follows_geography_and_history() {
        use SignLanguage::*;
        // Pre-contact Americas, Australia, New Zealand
        assert_eq!(lang_at(19.43, -99.13, 1450.0), None);
        assert_eq!(lang_at(-13.52, -71.98, 1450.0), None);
        assert_eq!(lang_at(38.66, -90.06, 1200.0), None);
        assert_eq!(lang_at(-33.87, 151.21, 1776.0), None);
        assert_eq!(lang_at(-36.85, 174.76, 1820.0), None);

        // Modern world coverage (all 23 languages)
        for (city, lat, lon, want) in [
            ("London", 51.51, -0.13, English),
            ("Sydney", -33.87, 151.21, English),
            ("New York", 40.71, -74.01, English),
            ("Toronto", 43.65, -79.38, English),
            ("Montreal", 45.50, -73.57, French),
            ("Paris", 48.86, 2.35, French),
            ("Brussels", 50.85, 4.35, French),
            ("Antwerp", 51.22, 4.40, Dutch),
            ("Liege", 50.63, 5.57, French),
            ("Geneva", 46.20, 6.14, French),
            ("Zurich", 47.37, 8.54, German),
            ("Lugano", 46.00, 8.95, Italian),
            ("Madrid", 40.42, -3.70, Spanish),
            ("Mexico City", 19.43, -99.13, Spanish),
            ("Sao Paulo", -23.55, -46.63, Portuguese),
            ("Lisbon", 38.72, -9.14, Portuguese),
            ("Berlin", 52.52, 13.40, German),
            ("Rome", 41.90, 12.50, Italian),
            ("Amsterdam", 52.37, 4.90, Dutch),
            ("Warsaw", 52.23, 21.01, Polish),
            ("Istanbul", 41.01, 28.98, Turkish),
            ("Jakarta", -6.21, 106.85, Indonesian),
            ("Hanoi", 21.03, 105.85, Vietnamese),
            ("Nairobi", -1.29, 36.82, Swahili),
            ("Moscow", 55.75, 37.62, Russian),
            ("Athens", 37.98, 23.73, Greek),
            ("Cairo", 30.04, 31.24, Arabic),
            ("Tehran", 35.69, 51.39, Persian),
            ("Delhi", 28.65, 77.23, Hindi),
            ("Kolkata", 22.57, 88.36, Bengali),
            ("Dhaka", 23.71, 90.41, Bengali),
            ("Chennai", 13.08, 80.27, English),
            ("Bengaluru", 12.97, 77.59, English),
            ("Beijing", 39.90, 116.41, ChineseSimplified),
            ("Taipei", 25.05, 121.53, ChineseTraditional),
            ("Hong Kong", 22.29, 114.16, ChineseTraditional),
            ("Tokyo", 35.68, 139.76, Japanese),
            ("Seoul", 37.57, 126.98, Korean),
            ("Bangkok", 13.75, 100.50, Thai),
        ] {
            assert_eq!(lang_at(lat, lon, 2026.0), Some(want), "{city} 2026");
        }

        // Historical transitions
        assert_eq!(lang_at(41.01, 28.98, 1450.0), Some(Greek));
        assert_eq!(lang_at(41.01, 28.98, 1600.0), Some(Turkish));
        assert_eq!(lang_at(37.18, -3.60, 1450.0), Some(Arabic));
        assert_eq!(lang_at(37.18, -3.60, 1600.0), Some(Spanish));
        assert_eq!(lang_at(40.71, -74.01, 1655.0), Some(Dutch));
        assert_eq!(lang_at(40.71, -74.01, 1728.0), Some(English));
        assert_eq!(lang_at(29.95, -90.08, 1776.0), Some(French));
        assert_eq!(lang_at(29.95, -90.08, 1820.0), Some(English));
        assert_eq!(lang_at(34.05, -118.24, 1820.0), Some(Spanish));
        assert_eq!(lang_at(34.05, -118.24, 1857.0), Some(English));
        assert_eq!(lang_at(14.58, 121.00, 1857.0), Some(Spanish));
        assert_eq!(lang_at(14.58, 121.00, 1929.0), Some(English));
        assert_eq!(lang_at(-33.92, 18.42, 1776.0), Some(Dutch));
        assert_eq!(lang_at(-33.92, 18.42, 1820.0), Some(English));
        assert_eq!(lang_at(51.11, 17.03, 1929.0), Some(German));
        assert_eq!(lang_at(51.11, 17.03, 1950.0), Some(Polish));
        assert_eq!(lang_at(54.35, 18.65, 1929.0), Some(German));
        assert_eq!(lang_at(54.35, 18.65, 1950.0), Some(Polish));
        assert_eq!(lang_at(39.90, 116.41, 1929.0), Some(ChineseTraditional));
        assert_eq!(lang_at(39.90, 116.41, 1950.0), Some(ChineseTraditional));
        assert_eq!(lang_at(39.90, 116.41, 1974.0), Some(ChineseSimplified));
        assert_eq!(lang_at(37.57, 126.98, 1350.0), Some(ChineseTraditional));
        assert_eq!(lang_at(37.57, 126.98, 1600.0), Some(Korean));
        assert_eq!(lang_at(21.03, 105.85, 1857.0), Some(ChineseTraditional));
        assert_eq!(lang_at(21.03, 105.85, 1929.0), Some(Vietnamese));
        assert_eq!(lang_at(57.05, -135.33, 1820.0), None);
        assert_eq!(lang_at(57.05, -135.33, 1929.0), Some(English));
        assert_eq!(lang_at(31.77, 35.21, 1929.0), Some(Arabic));
        assert_eq!(lang_at(38.56, 68.78, 1857.0), Some(Persian));
        assert_eq!(lang_at(38.56, 68.78, 1950.0), Some(Russian));
    }
}
