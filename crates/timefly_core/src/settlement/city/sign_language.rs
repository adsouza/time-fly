//! The language of a street's signs, by where it is and the calendar year, never by the user's locale,
//! and the recorded city and country that a street belongs to. The words are in `timefly_wording`.

use crate::deep_time::YearCe;
use crate::geo::{EARTH_RADIUS_KM, GeoDir, geo_to_latlon};
use crate::settlement::contact::native_area;
use crate::settlement::languages::{in_australia, in_dravidian_india, indigenous_americas};
use crate::settlement::recorded::{RecordedCity, shipped_cities};

/// First calendar year (CE) at which procedural urban commercial storefronts appear (3500 BCE).
pub const SHOPFRONTS_FROM_CE: YearCe = YearCe(-3500.0);
/// Boundary calendar year (CE) between the ancient/early-medieval shops and those with names of
/// their own; when they were glazed depends on where they are.
pub const MODERN_SHOPFRONTS_FROM_CE: YearCe = YearCe(1200.0);

/// Whether a storefront bay has no commercial presence, an emblem-only stall, or a signboard
/// written in a specific [`SignLanguage`].
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ShopfrontSign {
    Disabled,
    EmblemOnly,
    Text(SignLanguage),
}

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
    Latin,
    Sanskrit,
}

impl SignLanguage {
    /// Every supported signboard language.
    pub const ALL: [SignLanguage; 25] = [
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
        Self::Latin,
        Self::Sanskrit,
    ];

    /// Whether the script is written right-to-left.
    pub const fn is_rtl(self) -> bool {
        matches!(self, Self::Arabic | Self::Persian)
    }

    /// Whether this language only provides names for ancient/early-medieval shop entries
    /// .
    pub const fn is_classical(self) -> bool {
        matches!(self, Self::Latin | Self::Sanskrit)
    }

    /// Whether the paired *Sole Mates* fishmonger + cobbler wordplay works in this language
    /// (exact homonym in English; flatfish/shoe-sole cognates or near-homophones in German,
    /// Dutch, Italian, and Portuguese).
    pub const fn has_sole_mates_pun(self) -> bool {
        matches!(
            self,
            Self::English | Self::German | Self::Dutch | Self::Italian | Self::Portuguese
        )
    }
}

const COUNTRY_LANGS: &[(&str, SignLanguage)] = &[
    // Spanish
    ("Argentina", SignLanguage::Spanish),
    ("Bolivia", SignLanguage::Spanish),
    ("Chile", SignLanguage::Spanish),
    ("Colombia", SignLanguage::Spanish),
    ("Costa Rica", SignLanguage::Spanish),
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
        return Some(if year < YearCe(1788.0) {
            None
        } else {
            Some(SignLanguage::English)
        });
    }
    if (-48.0..=-33.0).contains(&lat) && (165.0..=180.0).contains(&lon) {
        if year < YearCe(1840.0) || native_area(geo, age).is_some() {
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
        "China" if year < YearCe(1956.0) => Some(SignLanguage::ChineseTraditional),
        "China" => Some(SignLanguage::ChineseSimplified),
        "Republic of Korea" | "Dem. People's Republic of Korea" if year < YearCe(1446.0) => {
            Some(SignLanguage::ChineseTraditional)
        }
        "Vietnam" if year < YearCe(1900.0) => Some(SignLanguage::ChineseTraditional),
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
        return Some(if in_quebec || year < YearCe(1763.0) {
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
        } else if (new_spain && year < YearCe(1848.0)) || (spanish_fl && year < YearCe(1821.0)) {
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
    if matches!(country, "Turkey" | "Syria/Turkey" | "Turkey/Syria")
        && year < YearCe(1453.0)
        && lon < 31.0
    {
        return Some(SignLanguage::Greek);
    }
    if country == "Spain" {
        let granada = lat < 37.6 && (-5.5..=-1.5).contains(&lon) && year < YearCe(1492.0);
        let cordoba = lat < 38.2 && (-6.5..=-4.0).contains(&lon) && year < YearCe(1248.0);
        if granada || cordoba {
            return Some(SignLanguage::Arabic);
        }
    }
    if country == "Philippines" {
        return Some(if year < YearCe(1898.0) {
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
        return Some(if year < YearCe(1945.0) {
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
        "Israel" => Some(if year < YearCe(1948.0) {
            SignLanguage::Arabic
        } else {
            SignLanguage::English
        }),
        "Tajikistan" => Some(if year < YearCe(1929.0) {
            SignLanguage::Persian
        } else {
            SignLanguage::Russian
        }),
        "Uzbekistan" if year < YearCe(1922.0) => Some(SignLanguage::Persian),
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
        "Mali" | "Niger" if year < YearCe(1890.0) && lat > 15.0 => Some(SignLanguage::Arabic),
        _ => None,
    }
}

fn country_language(country: &str) -> SignLanguage {
    COUNTRY_LANGS
        .iter()
        .find(|&&(name, _)| name == country)
        .map_or(SignLanguage::English, |&(_, lang)| lang)
}

/// Whose signs stand at a place: their language, and the present-day country of the
/// nearest recorded city.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SignPlace {
    pub lang: SignLanguage,
    pub country: &'static str,
}

fn ancient_east_asia(country: &str, year: YearCe) -> Option<ShopfrontSign> {
    use SignLanguage::{ChineseTraditional, Japanese};
    match country {
        "China" | "Taiwan" => Some(ShopfrontSign::Text(ChineseTraditional)),
        "Republic of Korea" | "Dem. People's Republic of Korea" | "Vietnam" => {
            Some(if year >= YearCe(-200.0) {
                ShopfrontSign::Text(ChineseTraditional)
            } else {
                ShopfrontSign::EmblemOnly
            })
        }
        "Japan" => Some(if year >= YearCe(900.0) {
            ShopfrontSign::Text(Japanese)
        } else if year >= YearCe(600.0) {
            ShopfrontSign::Text(ChineseTraditional)
        } else {
            ShopfrontSign::EmblemOnly
        }),
        _ => None,
    }
}

fn ancient_mediterranean_mena(country: &str, lon: f64, year: YearCe) -> Option<ShopfrontSign> {
    use SignLanguage::{Arabic, Greek, Latin, Persian};
    let sign = match country {
        "Greece" | "Cyprus" => ShopfrontSign::Text(Greek),
        "Turkey" | "Syria/Turkey" | "Turkey/Syria" => {
            if year < YearCe(1071.0) || lon < 31.0 {
                ShopfrontSign::Text(Greek)
            } else {
                ShopfrontSign::Text(Persian)
            }
        }
        "Egypt" | "Syria" | "Lebanon" | "Israel" | "Palestine" | "Jordan" => {
            if year >= YearCe(650.0) {
                ShopfrontSign::Text(Arabic)
            } else if year >= YearCe(-332.0) {
                ShopfrontSign::Text(Greek)
            } else {
                ShopfrontSign::EmblemOnly
            }
        }
        "Iraq" | "Sumer" => {
            if year >= YearCe(650.0) {
                ShopfrontSign::Text(Arabic)
            } else if (YearCe(-331.0)..YearCe(224.0)).contains(&year) {
                ShopfrontSign::Text(Greek)
            } else {
                ShopfrontSign::EmblemOnly
            }
        }
        "Saudi Arabia" | "Yemen" | "Oman" | "Kuwait" => {
            if year >= YearCe(650.0) {
                ShopfrontSign::Text(Arabic)
            } else {
                ShopfrontSign::EmblemOnly
            }
        }
        "Tunisia" | "Libya" | "Algeria" | "Algiers" | "Morocco" | "Mauritania" => {
            if year >= YearCe(700.0) {
                ShopfrontSign::Text(Arabic)
            } else if year >= YearCe(-146.0) {
                ShopfrontSign::Text(if lon > 19.0 { Greek } else { Latin })
            } else {
                ShopfrontSign::EmblemOnly
            }
        }
        "Iran" | "Afghanistan" | "Tajikistan" | "Uzbekistan" | "Turkmenistan" => {
            if year >= YearCe(700.0) {
                ShopfrontSign::Text(Persian)
            } else {
                ShopfrontSign::EmblemOnly
            }
        }
        _ => return None,
    };
    Some(sign)
}

const ANCIENT_SINCE: &[(&[&str], f64, SignLanguage)] = &[
    (&["Italy", "Malta"], -500.0, SignLanguage::Latin),
    (
        &["France", "Portugal", "Belgium"],
        -120.0,
        SignLanguage::Latin,
    ),
    (
        &["Bulgaria", "North Macedonia", "Albania", "Crimea"],
        -300.0,
        SignLanguage::Greek,
    ),
    (
        &["Russian Federation", "Ukraine", "Belarus"],
        988.0,
        SignLanguage::Russian,
    ),
];

type AncientWindow = (&'static [&'static str], &'static [(f64, f64)], SignLanguage);

const ANCIENT_WINDOWS: &[AncientWindow] = &[
    (
        &["United Kingdom", "Britain", "Wales"],
        &[(43.0, 450.0), (800.0, 1200.0)],
        SignLanguage::Latin,
    ),
    (
        &[
            "Germany",
            "Austria",
            "Switzerland",
            "Netherlands",
            "Croatia",
            "Slovenia",
        ],
        &[(-15.0, 450.0), (800.0, 1200.0)],
        SignLanguage::Latin,
    ),
    (
        &["Hungary", "Romania", "Serbia", "Bosnia and Herzegovina"],
        &[(-15.0, 450.0)],
        SignLanguage::Latin,
    ),
];

fn ancient_spain(lat: f64, year: YearCe) -> Option<ShopfrontSign> {
    if year >= YearCe(711.0) && (lat < 39.5 || (lat < 41.0 && year < YearCe(1085.0))) {
        Some(ShopfrontSign::Text(SignLanguage::Arabic))
    } else if year >= YearCe(-200.0) {
        Some(ShopfrontSign::Text(SignLanguage::Latin))
    } else {
        None
    }
}

fn ancient_frangistan_eurasia(country: &str, lat: f64, year: YearCe) -> Option<ShopfrontSign> {
    if country == "Spain" {
        return ancient_spain(lat, year);
    }
    if let Some(&(_, since, lang)) = ANCIENT_SINCE
        .iter()
        .find(|(names, _, _)| names.contains(&country))
    {
        return (year >= YearCe(since)).then_some(ShopfrontSign::Text(lang));
    }
    let &(_, windows, lang) = ANCIENT_WINDOWS
        .iter()
        .find(|(names, _, _)| names.contains(&country))?;
    windows
        .iter()
        .any(|&(from, to)| (YearCe(from)..YearCe(to)).contains(&year))
        .then_some(ShopfrontSign::Text(lang))
}

fn ancient_shopfront_sign(country: &str, lat: f64, lon: f64, year: YearCe) -> ShopfrontSign {
    if year < YearCe(-800.0) {
        return ShopfrontSign::EmblemOnly;
    }
    if matches!(
        country,
        "India" | "Pakistan" | "Bangladesh" | "Nepal" | "Sri Lanka"
    ) {
        return if year >= YearCe(600.0) {
            ShopfrontSign::Text(SignLanguage::Sanskrit)
        } else {
            ShopfrontSign::EmblemOnly
        };
    }
    ancient_east_asia(country, year)
        .or_else(|| ancient_mediterranean_mena(country, lon, year))
        .or_else(|| ancient_frangistan_eurasia(country, lat, year))
        .unwrap_or(ShopfrontSign::EmblemOnly)
}

/// Picks whether a storefront appears at `geo` in calendar `year`, and whether it carries an
/// emblem-only stall or a signboard written in a specific [`SignLanguage`].
pub fn shopfront_sign(geo: GeoDir, year: YearCe) -> ShopfrontSign {
    if year < SHOPFRONTS_FROM_CE {
        return ShopfrontSign::Disabled;
    }
    let (lat, lon) = geo_to_latlon(geo);
    if let Some(decision) = pre_contact_language(geo, lat, lon, year) {
        return decision.map_or(ShopfrontSign::Disabled, ShopfrontSign::Text);
    }
    let Some(city) = nearest_recorded_city(geo, year) else {
        return ShopfrontSign::Disabled;
    };
    let (name, country) = (city.name.as_str(), city.country.as_str());
    if year < MODERN_SHOPFRONTS_FROM_CE {
        return ancient_shopfront_sign(country, lat, lon, year);
    }
    let lang = historical_override(name, country, lat, lon, year)
        .or_else(|| regional_override(name, country, lat, lon, year))
        .unwrap_or_else(|| country_language(country));
    ShopfrontSign::Text(lang)
}

/// Picks the signboard language appropriate to `geo` in calendar `year`, or `None` when
/// procedural commercial fascia signboards should not carry text (pre-contact Americas,
/// Australia, New Zealand, or emblem-only ancient/early-medieval market stalls).
pub fn sign_language(geo: GeoDir, year: YearCe) -> Option<SignLanguage> {
    match shopfront_sign(geo, year) {
        ShopfrontSign::Text(lang) => Some(lang),
        ShopfrontSign::Disabled | ShopfrontSign::EmblemOnly => None,
    }
}

/// [`sign_language`] at `geo` in `year`, with the country it is spoken in.
pub fn sign_place(geo: GeoDir, year: YearCe) -> Option<SignPlace> {
    let lang = sign_language(geo, year)?;
    let city = nearest_recorded_city(geo, year)?;
    let country = todays_country(&city.name).unwrap_or(&city.country);
    Some(SignPlace { lang, country })
}

/// The recorded city nearest to `geo` in `year`, and the country it lies in today.
pub fn nearest_city(geo: GeoDir, year: YearCe) -> Option<(&'static str, &'static str)> {
    nearest_city_km(geo, year).map(|(city, country, _)| (city, country))
}

/// [`nearest_city`], and how far (km) from its middle `geo` is.
pub fn nearest_city_km(geo: GeoDir, year: YearCe) -> Option<(&'static str, &'static str, f64)> {
    let city = nearest_recorded_city(geo, year)?;
    let country = todays_country(&city.name).unwrap_or(&city.country);
    let away_km = city.centre.0.dot(geo.0).clamp(-1.0, 1.0).acos() * EARTH_RADIUS_KM;
    Some((&city.name, country, away_km))
}

/// The country of the cities the table lists under an older one's name.
fn todays_country(city: &str) -> Option<&'static str> {
    match city {
        "Prague" | "Brunn" => Some("Czech Republic"),
        "Lvov" => Some("Ukraine"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::latlon_to_geo;

    fn lang_at(lat: f64, lon: f64, year: f64) -> Option<SignLanguage> {
        sign_language(latlon_to_geo(lat, lon), YearCe(year))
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

    #[test]
    fn the_soviet_union_wrote_its_republics_signs_in_russian() {
        use SignLanguage::*;
        for (country, year, want) in [
            ("Palestine", 1974.0, Some(Arabic)),
            ("Israel", 1929.0, Some(Arabic)),
            ("Israel", 1974.0, Some(English)),
            ("Tajikistan", 1857.0, Some(Persian)),
            ("Tajikistan", 1974.0, Some(Russian)),
            ("Uzbekistan", 1857.0, Some(Persian)),
            ("Uzbekistan", 1974.0, Some(Russian)),
            ("Uzbekistan", 2026.0, Some(English)),
            ("Kazakhstan", 2026.0, Some(Russian)),
            ("Kyrgyzstan", 1974.0, Some(Russian)),
            ("Azerbaijan", 1857.0, Some(Turkish)),
            ("Azerbaijan", 1974.0, Some(Russian)),
            ("Azerbaijan", 2026.0, Some(Turkish)),
            ("Estonia", 1857.0, Some(English)),
            ("Estonia", 1974.0, Some(Russian)),
            ("Estonia", 2026.0, Some(English)),
            ("France", 1974.0, None),
        ] {
            assert_eq!(
                eurasia_override(country, YearCe(year)),
                want,
                "{country} {year}"
            );
        }
    }

    #[test]
    fn ancient_shopfront_sign_follows_classical_history() {
        use ShopfrontSign::{Disabled, EmblemOnly, Text};
        use SignLanguage::*;
        let sign_at =
            |lat: f64, lon: f64, year: f64| shopfront_sign(latlon_to_geo(lat, lon), YearCe(year));
        for (label, lat, lon, year, want) in [
            ("Uruk -2500", 31.32, 45.64, -2500.0, EmblemOnly),
            ("Memphis -1500", 29.85, 31.25, -1500.0, EmblemOnly),
            ("Babylon -1000", 32.54, 44.42, -1000.0, EmblemOnly),
            ("Athens -500", 37.98, 23.73, -500.0, Text(Greek)),
            ("Alexandria 1", 31.20, 29.92, 1.0, Text(Greek)),
            ("Rome 1", 41.90, 12.50, 1.0, Text(Latin)),
            ("Carthage -200", 36.85, 10.33, -200.0, EmblemOnly),
            ("Carthage 300", 36.85, 10.33, 300.0, Text(Latin)),
            ("Tunis 1026", 36.80, 10.18, 1026.0, Text(Arabic)),
            ("London 300", 51.51, -0.13, 300.0, Text(Latin)),
            ("Constantinople 500", 41.01, 28.98, 500.0, Text(Greek)),
            ("Constantinople 1026", 41.01, 28.98, 1026.0, Text(Greek)),
            ("Chang'an 1", 34.27, 108.94, 1.0, Text(ChineseTraditional)),
            (
                "Chang'an 700",
                34.27,
                108.94,
                700.0,
                Text(ChineseTraditional),
            ),
            (
                "Kaifeng 1026",
                34.80,
                114.31,
                1026.0,
                Text(ChineseTraditional),
            ),
            ("Baghdad 700", 33.31, 44.36, 700.0, Text(Arabic)),
            ("Baghdad 1026", 33.31, 44.36, 1026.0, Text(Arabic)),
            ("Cairo 1026", 30.04, 31.24, 1026.0, Text(Arabic)),
            ("Cordoba 1026", 37.88, -4.78, 1026.0, Text(Arabic)),
            ("Samarkand 1026", 39.65, 66.96, 1026.0, Text(Persian)),
            ("Patna -200", 25.59, 85.14, -200.0, EmblemOnly),
            ("Varanasi 1026", 25.32, 83.00, 1026.0, Text(Sanskrit)),
            ("Madurai 1026", 9.92, 78.12, 1026.0, Text(Sanskrit)),
            ("Kyoto 1026", 35.01, 135.77, 1026.0, Text(Japanese)),
            (
                "Hanoi 1026",
                21.03,
                105.85,
                1026.0,
                Text(ChineseTraditional),
            ),
            ("Angkor Thom 1026", 13.44, 103.86, 1026.0, EmblemOnly),
            ("Kyiv 1026", 50.45, 30.52, 1026.0, Text(Russian)),
            ("Teotihuacan 300", 19.69, -98.84, 300.0, Disabled),
            ("Tikal 700", 17.22, -89.62, 700.0, Disabled),
            ("Cahokia 1026", 38.66, -90.06, 1026.0, Disabled),
        ] {
            assert_eq!(sign_at(lat, lon, year), want, "{label}");
        }
        // Pre-3500 BCE disabled everywhere
        assert_eq!(sign_at(31.32, 45.64, -3600.0), Disabled);
        // Modern era (1200+) never returns classical Latin or Sanskrit
        for (lat, lon) in [
            (41.90, 12.50),
            (51.51, -0.13),
            (25.32, 83.00),
            (9.92, 78.12),
            (37.98, 23.73),
        ] {
            for year in [1200.0, 1450.0, 1857.0, 2026.0] {
                if let Text(lang) = sign_at(lat, lon, year) {
                    assert!(
                        !lang.is_classical(),
                        "unexpected classical language {lang:?} at ({lat}, {lon}) in {year}"
                    );
                }
            }
        }
    }

    #[test]
    fn ancient_signs_change_with_whoever_ruled() {
        use ShopfrontSign::{EmblemOnly, Text};
        use SignLanguage::*;
        // The country, a latitude and longitude in it, the year.
        for (country, lat, lon, year, want) in [
            ("Greece", 38.0, 23.7, -900.0, EmblemOnly),
            ("Cyprus", 35.0, 33.0, 100.0, Text(Greek)),
            // Anatolia after Manzikert, but for its west.
            ("Turkey", 37.9, 32.5, 1000.0, Text(Greek)),
            ("Turkey", 37.9, 32.5, 1100.0, Text(Persian)),
            ("Turkey", 41.0, 29.0, 1100.0, Text(Greek)),
            // Alexander's heirs and Rome, then the caliphs.
            ("Egypt", 30.0, 31.2, -400.0, EmblemOnly),
            ("Syria", 33.5, 36.3, 100.0, Text(Greek)),
            ("Jordan", 32.0, 35.9, 700.0, Text(Arabic)),
            ("Iraq", 33.3, 44.4, 100.0, Text(Greek)),
            ("Iraq", 33.3, 44.4, 400.0, EmblemOnly),
            ("Iraq", 33.3, 44.4, 700.0, Text(Arabic)),
            ("Yemen", 15.4, 44.2, 400.0, EmblemOnly),
            ("Yemen", 15.4, 44.2, 700.0, Text(Arabic)),
            // Cyrene spoke Greek and Carthage, once Roman, Latin.
            ("Libya", 32.8, 21.9, 100.0, Text(Greek)),
            ("Libya", 32.6, 14.3, 100.0, Text(Latin)),
            ("Tunisia", 36.8, 10.2, -300.0, EmblemOnly),
            ("Morocco", 34.0, -5.0, 900.0, Text(Arabic)),
            ("Iran", 29.6, 52.5, 400.0, EmblemOnly),
            ("Iran", 29.6, 52.5, 900.0, Text(Persian)),
            ("Italy", 41.9, 12.5, -600.0, EmblemOnly),
            ("Italy", 41.9, 12.5, -400.0, Text(Latin)),
            // Toledo fell in 1085, Córdoba not before the shops turn modern.
            ("Spain", 40.0, -4.0, -300.0, EmblemOnly),
            ("Spain", 40.0, -4.0, 100.0, Text(Latin)),
            ("Spain", 40.0, -4.0, 1000.0, Text(Arabic)),
            ("Spain", 40.0, -4.0, 1100.0, Text(Latin)),
            ("Spain", 37.9, -4.8, 1100.0, Text(Arabic)),
            ("Spain", 42.9, -8.5, 1000.0, Text(Latin)),
            ("France", 48.9, 2.4, -200.0, EmblemOnly),
            ("France", 48.9, 2.4, 100.0, Text(Latin)),
            // Britain and the German lands wrote little between Rome and Charlemagne.
            ("United Kingdom", 51.5, -0.1, 1.0, EmblemOnly),
            ("United Kingdom", 51.5, -0.1, 300.0, Text(Latin)),
            ("United Kingdom", 51.5, -0.1, 600.0, EmblemOnly),
            ("United Kingdom", 51.5, -0.1, 1000.0, Text(Latin)),
            ("Germany", 50.9, 7.0, 300.0, Text(Latin)),
            ("Germany", 50.9, 7.0, 600.0, EmblemOnly),
            ("Germany", 50.9, 7.0, 1000.0, Text(Latin)),
            ("Bulgaria", 42.1, 24.7, -400.0, EmblemOnly),
            ("Bulgaria", 42.1, 24.7, 100.0, Text(Greek)),
            ("Hungary", 47.5, 19.0, 300.0, Text(Latin)),
            ("Hungary", 47.5, 19.0, 1000.0, EmblemOnly),
            ("Ukraine", 50.5, 30.5, 900.0, EmblemOnly),
            ("Ukraine", 50.5, 30.5, 1000.0, Text(Russian)),
            ("Belarus", 53.9, 27.6, 1000.0, Text(Russian)),
            ("Malta", 35.9, 14.5, -400.0, Text(Latin)),
            ("Portugal", 38.7, -9.1, 100.0, Text(Latin)),
            ("Wales", 51.5, -3.2, 300.0, Text(Latin)),
            ("Austria", 48.2, 16.4, 300.0, Text(Latin)),
            ("Romania", 44.4, 26.1, 300.0, Text(Latin)),
            ("Norway", 59.9, 10.8, 1000.0, EmblemOnly),
        ] {
            assert_eq!(
                ancient_shopfront_sign(country, lat, lon, YearCe(year)),
                want,
                "{country} ({lat}, {lon}) {year}"
            );
        }
    }
}
