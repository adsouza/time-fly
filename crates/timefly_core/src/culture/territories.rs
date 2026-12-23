//! Country, occupation and regional identity have different timelines.
//! Display conventions and limits of the historical snapshots are documented
//! in data/culture/political/README.md. These never alter globe linework.

use super::dated::{At, Row, Says::Text, first, since};
use super::political::{Ring, cell, within};
use crate::deep_time::YearCe;
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Area {
    Taiwan,
    Offshore,
    HongKong,
    Macao,
    AksaiChin,
    Shaksgam,
    Siachen,
    Ladakh,
    JammuKashmir,
    Azad,
    Gilgit,
    Tibet,
    Sevastopol,
    Crimea,
    Donbas,
    Ukraine,
    Golan,
    Separation,
    NorthernCyprus,
    CyprusBuffer,
    Abkhazia,
    SouthOssetia,
    SaharaWest,
    SaharaEast,
    Estonia,
    Latvia,
    Lithuania,
    TimorLeste,
    Korea,
    Ryukyu,
    Amami,
    Hawaii,
    Araucania,
    Hokkaido,
    Kurils,
    SouthSakhalin,
    Sapmi,
    Makah,
    HaidaGwaii,
    Nunaat,
    Nunavut,
    Nunavik,
    Inuvialuit,
    Nunatsiavut,
    Northland,
    Waikato,
    Aotearoa,
    Rekohu,
    KwaZuluNatal,
    WesternCape,
    EasternCape,
    Gauteng,
    Lesotho,
    Eswatini,
    SouthAfrica,
    Zimbabwe,
    Botswana,
    Mozambique,
    Malawi,
    Zambia,
    Namibia,
    Asante,
    Kinshasa,
    Kampala,
    Mombasa,
}

#[derive(Deserialize)]
struct Polygon([f64; 4], Vec<Ring>);

impl Polygon {
    fn contains(&self, lon: f64, lat: f64) -> bool {
        let [w, s, e, n] = self.0;
        w <= lon && lon <= e && s <= lat && lat <= n && within(&self.1, lon, lat)
    }
}

static OUTLINES: LazyLock<BTreeMap<Area, Vec<Polygon>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/political/regional-outlines.json"
    ))
    .expect("regional caption footprints")
});

// Only examine polygons intersecting the current 10-degree survey cell.
// Enum order gives smaller overlapping areas priority (e.g. Aksai Chin
// before Tibet and Crimea before the broader Ukraine outline).
type Index = BTreeMap<(u16, u16), Vec<(Area, &'static Polygon)>>;
static INDEX: LazyLock<Index> = LazyLock::new(|| {
    let mut cells = Index::new();
    for (&key, polygons) in OUTLINES.iter() {
        for polygon in polygons {
            let [w, s, e, n] = polygon.0;
            let (x0, y0) = cell(w, s);
            let (x1, y1) = cell(e, n);
            for x in x0..=x1 {
                for y in y0..=y1 {
                    cells.entry((x, y)).or_default().push((key, polygon));
                }
            }
        }
    }
    cells
});

/// Villa Cisneros (Dakhla), on a peninsula the Western Sahara outline
/// misses; Spain held it from 1884.
pub(super) const DAKHLA: [f64; 4] = [-16.1, 23.55, -15.75, 23.95];

pub(super) fn area(lon: f64, lat: f64) -> Option<Area> {
    INDEX
        .get(&cell(lon, lat))
        .and_then(|polygons| {
            polygons
                .iter()
                .find_map(|&(key, polygon)| polygon.contains(lon, lat).then_some(key))
        })
        .or_else(|| in_box(DAKHLA, lon, lat).then_some(Area::SaharaWest))
}

pub(super) fn in_box([w, s, e, n]: [f64; 4], lon: f64, lat: f64) -> bool {
    w <= lon && lon <= e && s <= lat && lat <= n
}

pub(super) const fn date(year: u16, month: usize, day: u16) -> crate::deep_time::YearCe {
    crate::deep_time::YearCe::from_ymd(year, month, day)
}

#[derive(Deserialize)]
#[serde(from = "String")]
struct Date(crate::deep_time::YearCe);

impl From<String> for Date {
    fn from(s: String) -> Self {
        let mut parts = s
            .split('-')
            .map(|n| n.parse::<u16>().expect("date component"));
        Self(date(
            parts.next().unwrap(),
            usize::from(parts.next().unwrap()),
            parts.next().unwrap(),
        ))
    }
}

#[derive(Deserialize)]
struct Period {
    start: Date,
    end: Option<Date>,
    #[serde(deserialize_with = "super::regional::outline")]
    outline: Ring,
}

static PERIODS: LazyLock<Vec<Period>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/political/ukraine-periods.json"
    ))
    .expect("dated Ukrainian occupation areas")
});

#[derive(Deserialize)]
struct Province {
    names: BTreeMap<String, String>,
    polygons: Vec<Polygon>,
}

static PROVINCES: LazyLock<BTreeMap<String, Province>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/political/china-provinces.json"
    ))
    .expect("modern mainland provinces")
});

/// Every name a province can be labelled with, in each map language.
pub fn province_names() -> impl Iterator<Item = &'static str> {
    PROVINCES
        .values()
        .flat_map(|p| p.names.values())
        .map(String::as_str)
}

// Only supplement modern PRC records. Taiwan, Tibet and Kashmir are
// resolved earlier by their own dated jurisdiction selectors.
pub(super) fn province(lon: f64, lat: f64, year: YearCe, lang: &str) -> Option<&'static str> {
    if year < 1991. {
        return None;
    }
    let (code, province) = PROVINCES
        .iter()
        .find(|(_, p)| p.polygons.iter().any(|polygon| polygon.contains(lon, lat)))?;
    let province = if code == "CN-CQ" && year < date(1997, 6, 18) {
        &PROVINCES["CN-SC"]
    } else {
        province
    };
    let language = if lang.split('-').next()?.eq_ignore_ascii_case("zh") {
        if traditional_chinese(lang) {
            "zht"
        } else {
            "zh"
        }
    } else {
        "en"
    };
    Some(&province.names[language])
}

fn traditional_chinese(lang: &str) -> bool {
    lang.split('-').skip(1).any(|tag| {
        ["Hant", "TW", "HK", "MO"]
            .iter()
            .any(|v| tag.eq_ignore_ascii_case(v))
    })
}

// Keep the two components separate in translated jurisdiction lines too.
// As in the historical supplements, use English for missing translations.
fn localized<'a>(text: &'a str, lang: &str) -> &'a str {
    let base = lang
        .split('-')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    TRANSLATIONS
        .iter()
        .find(|&&(b, t, hant, _)| b == base && t == text && (!hant || traditional_chinese(lang)))
        .map_or(text, |&(.., translated)| translated)
}

/// Translations of the jurisdiction labels, read in order: base language, English, whether
/// only for traditional Chinese ([`traditional_chinese`]), and the translation.
const TRANSLATIONS: &[(&str, &str, bool, &str)] = &[
    ("uk", "Ukraine", false, "Україна"),
    ("uk", "Crimea", false, "Крим"),
    ("uk", "Sevastopol", false, "Севастополь"),
    ("uk", "Russian occupation", false, "російська окупація"),
    ("ru", "Ukraine", false, "Украина"),
    ("ru", "Crimea", false, "Крым"),
    ("ru", "Sevastopol", false, "Севастополь"),
    ("ru", "Russian occupation", false, "российская оккупация"),
    ("zh", "Taiwan", true, "臺灣"),
    ("zh", "Taiwan", false, "台湾"),
    ("zh", "Tibet", false, "西藏"),
    ("zh", "Chinese occupation", true, "中國佔領"),
    ("zh", "Chinese occupation", false, "中国占领"),
    ("zh", "Kashmir", true, "克什米爾"),
    ("zh", "Kashmir", false, "克什米尔"),
    ("zh", "Aksai Chin", false, "阿克赛钦"),
    ("zh", "Shaksgam Valley", false, "沙克斯干谷地"),
    ("zh", "Japanese rule", true, "日本統治"),
    ("zh", "Japanese rule", false, "日本统治"),
    ("zh", "Qing", false, "清朝"),
    ("hi", "Kashmir", false, "कश्मीर"),
    ("hi", "Jammu and Kashmir", false, "जम्मू और कश्मीर"),
    ("hi", "Ladakh", false, "लद्दाख"),
    ("hi", "Indian occupation", false, "भारतीय कब्ज़ा"),
    ("hi", "Pakistani occupation", false, "पाकिस्तानी कब्ज़ा"),
    ("hi", "Chinese occupation", false, "चीनी कब्ज़ा"),
    ("ur", "Kashmir", false, "کشمیر"),
    ("ur", "Azad Jammu and Kashmir", false, "آزاد جموں و کشمیر"),
    ("ur", "Gilgit-Baltistan", false, "گلگت بلتستان"),
    ("ur", "Pakistani occupation", false, "پاکستانی قبضہ"),
    ("ur", "Indian occupation", false, "بھارتی قبضہ"),
    ("ur", "Chinese occupation", false, "چینی قبضہ"),
];

/// A Kashmir division's labels: the division in a local view, then Kashmir (unless the division
/// names it), then its status.
fn kashmir_labels(division: &'static str, status: &'static str, local: bool) -> Vec<&'static str> {
    let mut labels = Vec::new();
    if local {
        labels.push(division);
    }
    if !local || !division.ends_with("Kashmir") {
        labels.push("Kashmir");
    }
    labels.push(status);
    labels
}

impl Area {
    fn russian_occupation(self, lon: f64, lat: f64, year: YearCe) -> bool {
        match self {
            Self::Crimea | Self::Sevastopol => year >= date(2014, 2, 27),
            Self::Donbas => year >= date(2014, 5, 11),
            Self::Ukraine if year >= date(2022, 2, 24) && lon >= 30. => PERIODS.iter().any(|p| {
                p.start.0 <= year
                    && p.end.as_ref().is_none_or(|end| year < end.0)
                    && within(std::slice::from_ref(&p.outline), lon, lat)
            }),
            _ => false,
        }
    }

    // The dates are editorial period boundaries. The first and last changes
    // within each subregion were not simultaneous across its entire outline.
    fn kashmir(self, year: YearCe) -> Option<(&'static str, &'static str)> {
        use Area::*;
        match self {
            JammuKashmir if year >= date(1947, 10, 27) => {
                Some(("Jammu and Kashmir", "Indian occupation"))
            }
            Ladakh if year >= date(1947, 10, 27) => Some(("Ladakh", "Indian occupation")),
            Siachen if year >= date(1984, 4, 13) => Some(("Siachen Glacier", "Indian occupation")),
            Azad if year >= date(1947, 10, 24) => {
                Some(("Azad Jammu and Kashmir", "Pakistani occupation"))
            }
            Gilgit if year >= date(1947, 11, 1) => {
                let name = if year < 1972. {
                    "Gilgit and Baltistan"
                } else if year < 2009. {
                    "Northern Areas"
                } else {
                    "Gilgit-Baltistan"
                };
                Some((name, "Pakistani occupation"))
            }
            AksaiChin if year >= date(1962, 11, 21) => Some(("Aksai Chin", "Chinese occupation")),
            Shaksgam if year >= date(1963, 3, 2) => Some(("Shaksgam Valley", "Chinese occupation")),
            _ => None,
        }
    }

    // The valley and Ladakh have separate histories. Do not extend a
    // dynasty from the valley across the whole later princely state.
    fn himalayan_period(self, lon: f64, lat: f64, year: YearCe) -> Option<&'static str> {
        if self == Self::Ladakh && (1000.0..1834.0).contains(&year.0) {
            return Some("Kingdom of Ladakh");
        }
        if self != Self::JammuKashmir
            || !(73.9..=75.65).contains(&lon)
            || !(33.5..=34.6).contains(&lat)
        {
            return None;
        }
        Some(match year.0 {
            1339.0..1586.0 => "Kashmir Sultanate",
            1586.0..1752.0 => "Kashmir · Mughal Empire",
            1752.0..1819.0 => "Kashmir · Afghan rule",
            1819.0..1846.0 => "Kashmir · Sikh Empire",
            _ => return None,
        })
    }

    pub(super) fn jurisdictions(
        self,
        lon: f64,
        lat: f64,
        year: YearCe,
        local: bool,
        lang: &str,
    ) -> Option<Vec<String>> {
        let labels = if let Some(line) = self.historical_line(lon, lat, year, local) {
            line.split(" · ").collect()
        } else if let Some(period) = self.himalayan_period(lon, lat, year) {
            period.split(" · ").collect()
        } else if let Some((division, status)) = self.kashmir(year) {
            kashmir_labels(division, status, local)
        } else {
            self.dated_jurisdictions(lon, lat, year, local)?
        };
        Some(
            labels
                .into_iter()
                .map(|text| localized(text, lang).to_owned())
                .collect(),
        )
    }

    /// The jurisdictions of the areas with no historical line, Himalayan period or Kashmir
    /// status, in English.
    fn dated_jurisdictions(
        self,
        lon: f64,
        lat: f64,
        year: YearCe,
        local: bool,
    ) -> Option<Vec<&'static str>> {
        use Area::*;
        Some(match self {
            Ukraine | Donbas | Sevastopol | Crimea if year >= date(1991, 8, 24) => {
                let mut labels = Vec::new();
                if local && self == Crimea {
                    labels.push("Crimea");
                }
                if local && self == Sevastopol {
                    labels.push("Sevastopol");
                }
                labels.push("Ukraine");
                if self.russian_occupation(lon, lat, year) {
                    labels.push("Russian occupation");
                }
                labels
            }
            Crimea | Sevastopol if (1774.0..1783.0).contains(&year.0) => vec!["Crimean Khanate"],
            Crimea | Sevastopol if (date(1954, 2, 19)..date(1991, 8, 24)).contains(&year) => {
                vec!["Ukrainian SSR", "Soviet Union"]
            }
            Tibet if year >= date(1951, 5, 23) => vec!["Tibet", "Chinese occupation"],
            Tibet if year >= 1912. => vec!["Tibet"],
            // Preserve the regional government alongside Qing rule.
            Tibet if (1720.0..1912.0).contains(&year.0) => vec!["Tibet", "Qing"],
            Tibet if (618.0..842.0).contains(&year.0) => vec!["Tibetan Empire"],
            Tibet if (1368.0..1720.0).contains(&year.0) => vec!["Tibet"],
            Taiwan if year >= date(1945, 10, 25) => vec!["Taiwan"],
            Offshore if year >= date(1949, 10, 1) => vec!["Taiwan"],
            Taiwan if year >= date(1895, 5, 8) => vec!["Taiwan", "Japanese rule"],
            _ => return None,
        })
    }

    pub(super) fn arrival(self, lon: f64, lat: f64, year: YearCe) -> Option<&'static str> {
        if let Some(period) = self.himalayan_period(lon, lat, year) {
            return Some(period);
        }
        let at = At {
            area: self,
            lon,
            lat,
            y: year,
            local: false,
        };
        match first(ARRIVALS, at) {
            Some(label) => label,
            None => self
                .african_culture(lon, lat, year)
                .or_else(|| self.regional_culture(lat, year)),
        }
    }
}

/// The arrival captions of the disputed and occupied areas, read in order
/// ([`Area::arrival`]).
const ARRIVALS: &[Row] = &[
    since(
        &[Area::Tibet],
        YearCe(618.),
        Text("Tibetan Empire · Tibetan Plateau"),
    )
    .until(YearCe(842.)),
    since(
        &[Area::Tibet],
        YearCe(1642.),
        Text("Ganden Phodrang · Tibet"),
    )
    .until(date(1951, 5, 23)),
    since(
        &[Area::Tibet],
        date(1951, 5, 23),
        Text("Tibet · Chinese occupation"),
    ),
    since(
        &[Area::Tibet],
        YearCe(super::captions::bce(3000)),
        Text("Tibetan Plateau communities · Tibet"),
    ),
    since(
        &[Area::Taiwan],
        date(1945, 10, 25),
        Text("Republic of China · Taiwan"),
    ),
    since(
        &[Area::Offshore],
        date(1949, 10, 1),
        Text("Republic of China · Taiwan"),
    ),
    since(
        &[Area::Taiwan],
        date(1895, 5, 8),
        Text("Japanese rule · Taiwan"),
    ),
    since(&[Area::Taiwan], YearCe(1683.), Text("Qing period · Taiwan")),
    since(
        &[Area::Taiwan],
        YearCe(1000.),
        Text("Indigenous peoples · Taiwan"),
    ),
    since(
        &[Area::JammuKashmir],
        YearCe(1846.),
        Text("Jammu and Kashmir · Western Himalayas"),
    ),
    since(
        &[Area::Ladakh],
        YearCe(1000.),
        Text("Ladakhi communities · Ladakh"),
    ),
    since(
        &[Area::Gilgit],
        YearCe(1846.),
        Text("Gilgit and Baltistan · Karakoram"),
    ),
    since(
        &[Area::Azad],
        YearCe(1846.),
        Text("Western Kashmir · Jhelum Valley"),
    ),
    since(
        &[Area::AksaiChin],
        YearCe(1846.),
        Text("Aksai Chin · Kashmir"),
    ),
    since(
        &[Area::Shaksgam],
        YearCe(1846.),
        Text("Shaksgam Valley · Kashmir"),
    ),
    since(
        &[Area::Siachen],
        YearCe(1846.),
        Text("Siachen Glacier · Karakoram"),
    ),
    since(
        &[Area::Crimea, Area::Sevastopol],
        YearCe(1441.),
        Text("Crimean Tatars · Crimean Khanate"),
    )
    .until(YearCe(1783.)),
    since(
        &[Area::Crimea, Area::Sevastopol],
        date(1954, 2, 19),
        Text("Crimea · Ukraine"),
    ),
    since(&[Area::Donbas], date(1991, 8, 24), Text("Donbas · Ukraine")),
    since(
        &[Area::Ukraine],
        date(1991, 8, 24),
        Text("Independence · Ukraine · since 1991 CE"),
    ),
    since(&[Area::Macao], date(1999, 12, 20), Text("Macao · China")),
    since(
        &[Area::HongKong],
        date(1997, 7, 1),
        Text("Hong Kong · China"),
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::culture::political::{CaptionTile, cell};

    fn tile(lon: f64, lat: f64) -> CaptionTile {
        let (x, y) = cell(lon, lat);
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../timefly/assets/ohm-political/{x}-{y}.opm"));
        CaptionTile::decode(&std::fs::read(file).unwrap()).unwrap()
    }

    fn at((lon, lat): (f64, f64), year: YearCe, local: bool) -> String {
        let line = tile(lon, lat)
            .at(lon, lat, year, "en", local)
            .jurisdictions
            .join(" · ");
        crate::culture::since::undated(&line)
    }

    #[test]
    fn localized_occupation_remains_separate_from_the_country() {
        let line = |lon, lat, lang| {
            area(lon, lat)
                .unwrap()
                .jurisdictions(lon, lat, YearCe(2026.), false, lang)
                .unwrap()
        };
        assert_eq!(
            line(34.1, 44.95, "uk-UA"),
            ["Україна", "російська окупація"]
        );
        assert_eq!(line(91.13, 29.65, "zh-Hans"), ["西藏", "中国占领"]);
        assert_eq!(line(121.56, 25.04, "zh-Hant"), ["臺灣"]);
        assert_eq!(line(74.8, 34.08, "hi"), ["कश्मीर", "भारतीय कब्ज़ा"]);
        assert_eq!(line(74.31, 35.92, "ur-PK"), ["کشمیر", "پاکستانی قبضہ"]);
    }

    #[test]
    fn mainland_tibet_and_taiwan_use_distinct_timelines() {
        let harbour = area(114.17, 22.304389).unwrap();
        assert_eq!(harbour.arrival(114.17, 22.304389, date(1997, 6, 30)), None);
        assert_eq!(
            harbour.arrival(114.17, 22.304389, date(1997, 7, 1)),
            Some("Hong Kong · China")
        );
        let lh = (91.13, 29.65);
        let tw = (121.56, 25.04);
        for (point, year, expected) in [
            (lh, 750., "Tibetan Empire"),
            (lh, 1526., "Tibet"),
            (lh, 1776., "Tibet · Qing"),
            (lh, date(1951, 5, 22).0, "Tibet"),
            (lh, date(1951, 5, 23).0, "Tibet · Chinese occupation"),
            ((88.88, 29.27), 2026., "Tibet · Chinese occupation"),
            (tw, 1929., "Taiwan · Japanese occupation"),
            (tw, date(1945, 10, 24).0, "Taiwan · Japanese occupation"),
            (tw, date(1945, 10, 25).0, "Taiwan"),
            (tw, 2026., "Taiwan"),
            ((118.32, 24.43), 2026., "Taiwan"),
            ((119.94, 26.16), 2026., "Taiwan"),
            ((116.4, 39.9), 2026., "China"),
            ((121.47, 31.23), 2026., "China"),
            // East Turkestan reads as held by force (Tony, 17 December 2026).
            ((75.98, 39.47), 2026., "East Turkestan · Chinese occupation"),
            ((118.08, 24.48), 2026., "China"),
            ((110.3, 20.03), date(1949, 12, 1).0, "Republic of China"),
        ] {
            assert_eq!(at(point, YearCe(year), false), expected, "{point:?} {year}");
        }
        assert_eq!(
            at((75.98, 39.47), YearCe(2026.), true),
            "Xinjiang · Chinese occupation"
        );
        // At the city centre "Shanghai" already appears on the place line.
        assert_eq!(at((121.47, 31.23), YearCe(2026.), true), "China");
        assert_eq!(at((121.32, 31.18), YearCe(2026.), true), "Shanghai · China");
        assert!(super::super::political::has_regional_history(
            88.88,
            29.27,
            YearCe(750.)
        ));
        assert!(!at((118.32, 24.43), YearCe(1929.), true).contains("Japanese rule"));
    }

    #[test]
    fn modern_states_and_provinces_precede_the_country() {
        for (point, division, country) in [
            ((72.88, 19.076), "Maharashtra", "India"),
            ((75.86, 22.72), "Madhya Pradesh", "India"),
            ((78.49, 17.38), "Telangana", "India"),
            ((113.26, 23.13), "Guangdong", "China"),
            ((104.06, 30.67), "Sichuan", "China"),
            ((118.80, 32.06), "Jiangsu", "China"),
            ((118.08, 24.48), "Fujian", "China"),
            ((114.17, 22.304), "Hong Kong", "China"),
        ] {
            assert_eq!(
                at(point, YearCe(2026.), true),
                format!("{division} · {country}"),
                "{point:?}"
            );
            assert_eq!(at(point, YearCe(2026.), false), country, "{point:?}");
        }
        // In the United States a treaty cession keeps the country's name in
        // its slot, and from high up the nations' lands lead.
        let chicago = (-87.63, 41.88);
        assert_eq!(
            at(chicago, YearCe(2026.), true),
            "Cook County · Illinois · United States"
        );
        assert_eq!(
            at(chicago, YearCe(2026.), false),
            "Council of Three Fires lands"
        );
        assert_eq!(
            province(113.26, 23.13, YearCe(2026.), "zh-Hans"),
            Some("广东省")
        );
        assert_eq!(
            province(113.26, 23.13, YearCe(2026.), "zh-Hant"),
            Some("廣東省")
        );
        assert_eq!(
            province(106.55, 29.56, YearCe(1991.), "en"),
            Some("Sichuan")
        );
        assert_eq!(
            province(106.55, 29.56, date(1997, 6, 18), "en"),
            Some("Chongqing")
        );
    }

    #[test]
    fn districts_survive_both_survey_and_supplemented_provinces() {
        for (point, expected, country) in [
            ((75.804, 22.709), "Indore · Madhya Pradesh · India", "India"),
            (
                (76.473, 10.789),
                "Palakkad District · Kerala · India",
                "India",
            ),
            (
                (118.535, 32.047),
                "Pukou District · Jiangsu · China",
                "China",
            ),
        ] {
            assert_eq!(at(point, YearCe(2026.), true), expected, "{point:?}");
            assert_eq!(at(point, YearCe(2026.), false), country, "{point:?}");
        }
    }

    #[test]
    fn metro_names_already_on_the_place_line_appear_once() {
        for (lon, lat, place, expected) in [
            (75.86, 22.72, "Indore", "Madhya Pradesh · India"),
            (72.88, 19.076, "Mumbai", "Maharashtra · India"),
            (113.26, 23.13, "Guangzhou", "Guangdong · China"),
        ] {
            let caption = tile(lon, lat).at(lon, lat, YearCe(2026.), "en", true);
            assert_eq!(caption.place.as_deref(), Some(place));
            assert_eq!(caption.jurisdictions.join(" · "), expected);
        }
    }

    #[test]
    fn country_captions_follow_the_dated_republic_records() {
        let delhi = (77.21, 28.61);
        let beijing = (116.4, 39.9);
        for (point, year, expected) in [
            (delhi, 1929., "British Raj · British occupation"),
            (delhi, date(1950, 1, 25).0, "Dominion of India"),
            (delhi, date(1950, 1, 26).0, "India"),
            (
                (73.83, 15.49),
                1951.,
                "Portuguese India · Portuguese occupation",
            ),
            (beijing, date(1949, 9, 30).0, "China"),
            (beijing, date(1949, 10, 1).0, "China"),
            (
                (114.17, 22.304),
                1991.,
                "British Hong Kong · British occupation",
            ),
        ] {
            assert_eq!(at(point, YearCe(year), false), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn modern_russia_keeps_the_federal_subject_and_local_district() {
        for (point, expected) in [
            ((37.617, 55.755), "Tverskoy District · Moscow · Russia"),
            ((37.45, 55.89), "Moscow Oblast · Russia"),
        ] {
            assert_eq!(at(point, YearCe(2026.), true), expected, "{point:?}");
            assert_eq!(at(point, YearCe(2026.), false), "Russia", "{point:?}");
        }
        // In the lands taken from 1551 on (the Volga and Urals, Siberia, the
        // Far East and the North Caucasus) the federal subject stays and the
        // occupation takes the country's slot. From high up the peoples' lands lead.
        for (point, subject, lands) in [
            ((49.12, 55.79), "Republic of Tatarstan", "Tatar lands"),
            (
                (45.69, 43.32),
                "Chechen Republic",
                "Nokhchi and Ghalghai lands",
            ),
            ((129.73, 62.03), "Republic of Sakha", "Sakha lands"),
            ((131.89, 43.12), "Primorsky Krai", "Udege lands"),
            ((132.93, 48.8), "Jewish Autonomous Oblast", "Nanai lands"),
            (
                (-169.81, 66.16),
                "Chukotka Autonomous Okrug",
                "Yupik and Luoravetlan lands",
            ),
            ((53., 67.64), "Nenets Autonomous Okrug", "Nenets lands"),
            (
                (66.6, 66.53),
                "Yamalo-Nenets Autonomous Okrug",
                "Nenets lands",
            ),
            (
                (69.02, 61.),
                "Khanty-Mansi Autonomous Okrug–Yugra",
                "Khanty lands",
            ),
        ] {
            assert_eq!(
                at(point, YearCe(2026.), true),
                format!("{subject} · Russian occupation"),
                "{point:?}"
            );
            assert_eq!(
                at(point, YearCe(2026.), false),
                format!("{lands} · Russian occupation"),
                "{point:?}"
            );
        }
        let moscow = tile(37.617, 55.755);
        assert_eq!(
            moscow
                .at(37.617, 55.755, YearCe(2026.), "ru", true)
                .jurisdictions,
            ["Тверской район", "Москва", "Россия"]
        );
        let petersburg = tile(30.35385, 59.9318).at(30.35385, 59.9318, YearCe(2026.), "en", true);
        assert_eq!(petersburg.place.as_deref(), Some("Saint Petersburg"));
        assert_eq!(petersburg.jurisdictions, ["Russia"]);
    }

    #[test]
    fn russian_hierarchy_follows_the_dated_survey() {
        let moscow = (37.617, 55.755);
        assert_eq!(at(moscow, YearCe(1991.), false), "Soviet Union");
        assert_eq!(
            at(moscow, date(1991, 12, 25), false),
            "Russian Soviet Federative Socialist Republic"
        );
        assert_eq!(at(moscow, date(1991, 12, 26), false), "Russia");
        assert_eq!(
            at(moscow, YearCe(1994.), true),
            "Central Administrative Okrug · Moscow · Russia"
        );
        assert_eq!(
            at((69.02, 61.), YearCe(2002.), true),
            "Khanty-Mansi Autonomous Okrug · Russian occupation"
        );
        assert_eq!(
            at((69.02, 61.), YearCe(1991.), true),
            "Khanty-Mansi Autonomous Okrug · Soviet occupation"
        );
        assert_eq!(
            at((34.1, 44.95), YearCe(2026.), true),
            "Crimea · Ukraine · Russian occupation"
        );
    }

    #[test]
    fn kashmir_keeps_the_region_and_distinguishes_occupation_by_area() {
        for (point, local, status) in [
            ((74.8, 34.08), "Jammu and Kashmir", "Indian occupation"),
            ((74.86, 32.73), "Jammu and Kashmir", "Indian occupation"),
            ((77.58, 34.16), "Ladakh · Kashmir", "Indian occupation"),
            (
                (73.47, 34.37),
                "Azad Jammu and Kashmir",
                "Pakistani occupation",
            ),
            (
                (74.31, 35.92),
                "Gilgit-Baltistan · Kashmir",
                "Pakistani occupation",
            ),
            (
                (77.1, 35.4),
                "Siachen Glacier · Kashmir",
                "Indian occupation",
            ),
            ((79., 35.1), "Aksai Chin · Kashmir", "Chinese occupation"),
            (
                (76.5, 36.15),
                "Shaksgam Valley · Kashmir",
                "Chinese occupation",
            ),
        ] {
            assert_eq!(
                at(point, YearCe(2026.), true),
                format!("{local} · {status}"),
                "{point:?}"
            );
            assert_eq!(
                at(point, YearCe(2026.), false),
                format!("Kashmir · {status}"),
                "{point:?}"
            );
            assert!(!at(point, YearCe(1929.), true).contains("occupation"));
        }
        for (point, start, status) in [
            ((74.8, 34.08), date(1947, 10, 27), "Indian occupation"),
            ((73.47, 34.37), date(1947, 10, 24), "Pakistani occupation"),
            ((74.31, 35.92), date(1947, 11, 1), "Pakistani occupation"),
            ((79., 35.1), date(1962, 11, 21), "Chinese occupation"),
            ((76.5, 36.15), date(1963, 3, 2), "Chinese occupation"),
            ((77.1, 35.4), date(1984, 4, 13), "Indian occupation"),
        ] {
            assert!(
                !at(point, YearCe(start.0 - 1. / 365.), false).contains("occupation"),
                "{point:?}"
            );
            assert_eq!(at(point, start, false), format!("Kashmir · {status}"));
        }
        assert_eq!(at((74.8, 34.08), YearCe(1526.), true), "Kashmir Sultanate");
        assert_eq!(
            at((74.8, 34.08), YearCe(1776.), true),
            "Kashmir · Afghan rule"
        );
        assert_eq!(at((77.58, 34.16), YearCe(1776.), true), "Kingdom of Ladakh");
        assert!(at((74.8, 34.08), YearCe(1947.), true).contains("Princely State"));
        assert!(!at((79., 35.1), YearCe(1961.), true).contains("occupation"));
        assert!(!at((76.5, 36.15), YearCe(1963.), true).contains("occupation"));
        assert!(!at((73.05, 33.69), YearCe(2026.), true).contains("Kashmir"));
    }

    #[test]
    fn ukraine_keeps_its_country_and_occupation_has_start_and_end_dates() {
        let crimea = (34.1, 44.95);
        let occupied = "Ukraine · Russian occupation";
        for (point, start) in [
            (crimea, date(2014, 2, 27)),
            ((33.52, 44.59), date(2014, 2, 27)),
            ((37.8, 48.01), date(2014, 5, 11)),
            ((39.3, 48.57), date(2014, 5, 11)),
            ((37.55, 47.1), date(2022, 5, 20)),
            ((35.37, 46.85), date(2022, 2, 27)),
            ((37.75, 48.14), date(2024, 2, 17)),
            ((33.37, 46.75), date(2022, 3, 5)),
        ] {
            assert_eq!(
                at(point, YearCe(start.0 - 1. / 365.), false),
                "Ukraine",
                "{point:?}"
            );
            assert_eq!(at(point, start, false), occupied, "{point:?}");
            assert_eq!(at(point, YearCe(2026.), false), occupied, "{point:?}");
        }
        for (point, start, end) in [
            ((32.62, 46.63), date(2022, 3, 2), date(2022, 11, 11)),
            ((30.22, 50.55), date(2022, 3, 5), date(2022, 3, 31)),
            ((37.26, 49.21), date(2022, 4, 1), date(2022, 9, 10)),
        ] {
            assert_eq!(at(point, start, true), occupied, "{point:?}");
            assert_eq!(at(point, end, true), "Ukraine", "{point:?}");
        }
        assert_eq!(
            at(crimea, YearCe(2026.), true),
            "Crimea · Ukraine · Russian occupation"
        );
        assert_eq!(
            at((33.52, 44.59), YearCe(2026.), true),
            "Sevastopol · Ukraine · Russian occupation"
        );
        for point in [
            (30.52, 50.45),
            (35.14, 47.84),
            (36.23, 49.98),
            (37.58, 48.73),
            (32.62, 46.63),
        ] {
            assert_eq!(at(point, YearCe(2026.), true), "Ukraine", "{point:?}");
        }
        assert!(at((30.52, 50.45), YearCe(1985.), true).contains("Soviet Union"));
        assert_eq!(at((30.52, 50.45), date(1991, 8, 24), true), "Ukraine");
        assert!(!at((39.72, 47.23), YearCe(2026.), true).contains("Ukraine"));
    }

    #[test]
    fn territories_and_controllers_are_separate_at_the_shipped_locations() {
        for (point, year, expected) in [
            (
                (35.77, 33.27),
                2026.,
                "Golan Heights · Syria · Israeli occupation",
            ),
            (
                (35.82, 33.12),
                1970.,
                "Golan Heights · Syria · Israeli occupation",
            ),
            (
                (35.82, 33.12),
                date(1974, 6, 24).0,
                "Golan Heights · Syria · Israeli occupation",
            ),
            (
                (35.82, 33.12),
                date(1974, 6, 25).0,
                "Syria · UN separation area",
            ),
            (
                (35.82, 33.12),
                2026.,
                "Syria · UN separation area · Israeli military presence",
            ),
            ((33.36, 35.17), 2026., "Cyprus · UN buffer zone"),
            (
                (41.02, 43.),
                1995.,
                "Abkhazia · Georgia · de facto Abkhaz administration",
            ),
            (
                (41.02, 43.),
                2026.,
                "Abkhazia · Georgia · Russian occupation",
            ),
            (
                (43.97, 42.23),
                1995.,
                "South Ossetia · Georgia · de facto South Ossetian administration",
            ),
            (
                (43.97, 42.23),
                2026.,
                "South Ossetia · Georgia · Russian occupation",
            ),
            ((-13.2, 27.15), 1968., "Western Sahara · Spanish occupation"),
            (
                (-13.2, 27.15),
                1978.,
                "Western Sahara · Moroccan occupation",
            ),
            (
                (-15.94, 23.7),
                1978.,
                "Western Sahara · Mauritanian occupation",
            ),
            (
                (-15.94, 23.7),
                2026.,
                "Western Sahara · Moroccan occupation",
            ),
            (
                (-10.56, 26.16),
                2026.,
                "Western Sahara · Polisario administration",
            ),
        ] {
            assert_eq!(at(point, YearCe(year), true), expected, "{point:?} {year}");
        }
        assert_eq!(
            at((35.77, 33.27), YearCe(2026.), false),
            "Syria · Israeli occupation"
        );
        assert!(!at((35.77, 33.27), YearCe(1966.), false).contains("occupation"));
        assert!(at((33.32, 35.34), date(1974, 7, 22), true).contains("Turkish occupation"));
        assert!(!at((33.94, 35.12), date(1974, 7, 22), true).contains("Turkish occupation"));
        let north = at((33.32, 35.34), YearCe(2026.), true);
        assert!(north.starts_with("Cyprus · Turkish occupation"), "{north}");
        assert!(north.contains("Northern Cyprus (disputed)"), "{north}");
        for point in [(33.32, 35.34), (33.94, 35.12)] {
            assert!(!at(point, YearCe(1970.), true).contains("occupation"));
            assert!(at(point, YearCe(2026.), true).contains("Turkish occupation"));
        }
        let south = at((33.36, 35.16), YearCe(2026.), true);
        assert!(
            !south.contains("occupation") && !south.contains("buffer"),
            "{south}"
        );
    }

    #[test]
    fn successive_occupations_have_distinct_local_dates() {
        for (point, country, start, invasion, retake, independence) in [
            (
                (24.75, 59.44),
                "Estonia",
                date(1940, 6, 17),
                date(1941, 8, 28),
                date(1944, 9, 22),
                date(1991, 8, 20),
            ),
            (
                (24.1, 56.95),
                "Latvia",
                date(1940, 6, 17),
                date(1941, 7, 1),
                date(1944, 10, 13),
                date(1991, 8, 21),
            ),
            (
                (25.28, 54.68),
                "Lithuania",
                date(1940, 6, 15),
                date(1941, 6, 24),
                date(1944, 7, 13),
                date(1990, 3, 11),
            ),
        ] {
            let soviet = format!("{country} · Soviet occupation");
            let german = format!("{country} · Nazi German occupation");
            for (year, expected) in [
                (start, &soviet),
                (YearCe(1941.), &soviet),
                (invasion, &german),
                (YearCe(1943.), &german),
                (retake, &soviet),
                (YearCe(1960.), &soviet),
            ] {
                assert_eq!(&at(point, year, true), expected, "{country} {year}");
            }
            assert_eq!(at(point, independence, true), country);
        }
    }

    #[test]
    fn asian_and_pacific_periods_retire_obsolete_imperial_labels() {
        let seoul = (126.98, 37.56);
        let dili = (125.58, -8.56);
        let naha = (127.68, 26.21);
        let honolulu = (-157.86, 21.31);
        for (point, year, expected) in [
            ((141.35, 43.06), 1776., "Ezo · Ainu homelands"),
            (seoul, 1929., "Korea · Japanese occupation"),
            (seoul, date(1945, 8, 15).0, "Korea"),
            (seoul, 1946., "Korea · US military administration"),
            ((125.76, 39.01), 1946., "Korea · Soviet administration"),
            (dili, date(1975, 12, 6).0, "Timor-Leste"),
            (
                dili,
                date(1975, 12, 7).0,
                "Timor-Leste · Indonesian occupation",
            ),
            (dili, 1985., "Timor-Leste · Indonesian occupation"),
            (
                dili,
                date(1999, 10, 25).0,
                "Timor-Leste · UN administration",
            ),
            (dili, date(2002, 5, 20).0, "Timor-Leste"),
            (naha, 1776., "Ryūkyū Kingdom · Satsuma overlordship"),
            (naha, 1929., "Okinawa · Japanese occupation"),
            (naha, 1960., "Ryūkyū Islands · US occupation"),
            ((129.5, 28.38), 1960., "Amami Islands · Japan"),
            (naha, date(1972, 5, 15).0, "Okinawa · Japanese occupation"),
            (honolulu, 1776., "Hawaiian chiefdoms"),
            (honolulu, 1890., "Hawaiian Kingdom"),
            (
                honolulu,
                date(1893, 1, 17).0,
                "Hawaiʻi · Provisional Government",
            ),
            (honolulu, 1896., "Republic of Hawaiʻi"),
            (honolulu, 1899., "Hawaiʻi · US occupation"),
            (
                honolulu,
                1929.,
                "Honolulu County · Territory of Hawaiʻi · US occupation",
            ),
            (honolulu, 2026., "Honolulu County · Hawaiʻi · US occupation"),
            ((-72.59, -38.74), 1776., "Mapuche territory · Spanish claim"),
            ((-72.59, -38.74), 1870., "Araucanía · Chilean occupation"),
        ] {
            assert_eq!(at(point, YearCe(year), true), expected, "{point:?} {year}");
        }
        assert_eq!(at(seoul, YearCe(2026.), false), "South Korea");
        assert!(!at((123.59, -10.17), YearCe(1985.), true).contains("Timor-Leste"));
    }

    #[test]
    fn aotearoa_distinguishes_northern_signatories_and_the_waikato() {
        let waitangi = (174.08, -35.27);
        let christchurch = (172.63, -43.53);
        let waikato = (175.28, -37.79);
        for (point, year, expected) in [
            (waitangi, date(1835, 10, 27), "Aotearoa · iwi and hapū"),
            (
                waitangi,
                date(1835, 10, 28),
                "He Whakaputanga · United Tribes of New Zealand",
            ),
            (christchurch, YearCe(1836.), "Aotearoa · iwi and hapū"),
            ((-176.55, -43.95), date(1835, 11, 16), "Rēkohu · Moriori"),
            (
                (-176.55, -43.95),
                YearCe(1836.),
                "Rēkohu · Ngāti Mutunga and Ngāti Tama occupation",
            ),
            (
                waitangi,
                date(1840, 2, 6),
                "Te Tiriti o Waitangi · Māori authority",
            ),
            (
                waitangi,
                date(1840, 5, 21),
                "Aotearoa · Māori authority · British claim",
            ),
            (
                christchurch,
                YearCe(1841.),
                "Aotearoa · Māori authority · British claim",
            ),
            (
                christchurch,
                date(1841, 5, 3),
                "Aotearoa · Māori authority · British occupation",
            ),
            (
                waikato,
                YearCe(1860.),
                "Waikato · Kīngitanga · British claim",
            ),
            (
                waikato,
                date(1863, 7, 12),
                "Waikato · Kīngitanga · British invasion",
            ),
            (christchurch, YearCe(1929.), "New Zealand occupation"),
            ((-176.56, -43.95), YearCe(2026.), "New Zealand occupation"),
        ] {
            assert_eq!(at(point, year, true), expected, "{point:?} {year}");
        }
        // From high up the iwi's rohe leads, with the Treaty beside it.
        for (point, expected) in [
            (christchurch, "Ngāi Tahu rohe · Te Tiriti o Waitangi"),
            ((174.78, -41.29), "Te Āti Awa rohe · Te Tiriti o Waitangi"),
            (
                (176.91, -39.49),
                "Ngāti Kahungunu rohe · Te Tiriti o Waitangi",
            ),
            ((172.0, -42.5), "Aotearoa · Te Tiriti o Waitangi"),
            ((-176.56, -43.95), "Rēkohu · Te Tiriti o Waitangi"),
        ] {
            assert_eq!(at(point, YearCe(2026.), false), expected, "{point:?}");
        }
    }

    #[test]
    fn australia_is_occupied_country_never_ceded() {
        let sydney = (151.21, -33.87);
        let melbourne = (144.96, -37.81);
        let uluru = (131.04, -25.34);
        for (point, year, expected) in [
            (sydney, 1800., "New South Wales · British occupation"),
            (melbourne, 1830., "New South Wales · British claim"),
            (melbourne, 1857., "Victoria · British occupation"),
            (
                (115.86, -31.95),
                1830.,
                "Swan River Colony · British occupation",
            ),
            (
                (147.33, -42.88),
                1830.,
                "Van Diemen's Land · British occupation",
            ),
            ((133.88, -23.7), 1857., "New South Wales · British claim"),
            (
                (133.88, -23.7),
                1880.,
                "South Australia · British occupation",
            ),
            (uluru, 1929., "Central Australia · Australian claim"),
            (uluru, 1991., "Northern Territory · Australian occupation"),
            (sydney, 2026., "New South Wales · Australian occupation"),
            ((145.94, -30.09), 1830., "New South Wales · British claim"),
        ] {
            assert_eq!(at(point, YearCe(year), true), expected, "{point:?} {year}");
        }
        // From high up the nation's Country leads, in the Uluru Statement's words.
        for (point, expected) in [
            (sydney, "Gadigal Country · never ceded"),
            (melbourne, "Wurundjeri Country · never ceded"),
            (uluru, "Anangu Country · never ceded"),
            ((142.22, -10.58), "Kaurareg Country · never ceded"),
            ((121.47, -30.75), "First Nations Country · never ceded"),
        ] {
            assert_eq!(at(point, YearCe(2026.), false), expected, "{point:?}");
        }
        // Papua was never Australian country, though Queensland once held
        // it: it reads as a British colony (colonies.rs).
        assert!(at((147.18, -9.44), YearCe(1890.), true).ends_with("British occupation"));
    }

    #[test]
    fn canada_is_occupied_and_treaties_date_it() {
        let montreal = (-73.57, 45.5);
        let toronto = (-79.38, 43.65);
        let calgary = (-114.07, 51.05);
        let vancouver = (-123.12, 49.28);
        let iqaluit = (-68.52, 63.75);
        let st_johns = (-52.71, 47.56);
        for (point, year, expected) in [
            (montreal, 1700., "New France · French occupation"),
            (toronto, 1700., "New France · French claim"),
            (toronto, 1776., "Province of Quebec · British claim"),
            (
                toronto,
                1800.,
                "Province of Upper Canada · British occupation",
            ),
            (calgary, 1857., "Rupert's Land · British claim"),
            (
                calgary,
                1880.,
                "North-West Territories · Canadian occupation",
            ),
            (
                (-111.38, 56.73),
                1880.,
                "North-West Territories · Canadian claim",
            ),
            (vancouver, 1857., "Columbia District · British claim"),
            (vancouver, 2026., "Vancouver · Canadian occupation"),
            (iqaluit, 1991., "Northwest Territories · Canadian claim"),
            (iqaluit, 2026., "Nunavut · Canadian occupation"),
            (st_johns, 1650., "Newfoundland Colony · English occupation"),
            (
                st_johns,
                1929.,
                "Dominion of Newfoundland · British occupation",
            ),
            (
                st_johns,
                2026.,
                "Newfoundland and Labrador · Canadian occupation",
            ),
            // The joint occupation with the United States keeps its own line.
            (
                vancouver,
                1830.,
                "Oregon Country · Columbia District · United States",
            ),
        ] {
            assert_eq!(at(point, YearCe(year), true), expected, "{point:?} {year}");
        }
        // Nunavik (James Bay and Northern Québec Agreement, 1975) lists prior claims.
        let nunavik = (-64.876, 58.495);
        assert_eq!(
            tile(nunavik.0, nunavik.1)
                .at(nunavik.0, nunavik.1, YearCe(2026.), "en", true)
                .jurisdictions
                .join(" · "),
            "Quebec · Canadian occupation since 1975 (French claim since 1603, British claim since 1763, Canadian claim since 1870)"
        );
        // From high up the nations' lands lead; "unceded" where no treaty was signed.
        for (point, expected) in [
            (
                vancouver,
                "Musqueam, Squamish and Tsleil-Waututh lands · unceded",
            ),
            (montreal, "Kanien’kehá:ka lands · unceded"),
            (calgary, "Niitsitapi, Tsuut’ina and Stoney Nakoda lands"),
            ((-104.62, 50.45), "Nêhiyaw, Saulteaux and Nakota lands"),
            ((-132.15, 54.01), "Haida Gwaii · unceded"),
            (iqaluit, "Inuit Nunangat"),
        ] {
            assert_eq!(at(point, YearCe(2026.), false), expected, "{point:?}");
        }
    }

    #[test]
    fn the_us_occupies_land_it_took_by_force_and_cessions_date_it() {
        let nyc = (-74.0, 40.71);
        let philadelphia = (-75.16, 39.95);
        let rapid_city = (-103.23, 44.08);
        let pine_ridge = (-102.55, 43.03);
        let los_angeles = (-118.24, 34.05);
        let honolulu = (-157.86, 21.31);
        let hagatna = (144.75, 13.47);
        let san_juan = (-66.1, 18.47);
        for (point, year, expected) in [
            (nyc, 1650., "New Netherland · Dutch occupation"),
            (
                nyc,
                1700.,
                "New York County · New York · English occupation",
            ),
            (
                nyc,
                1776.,
                "New York County · Province of New York · British occupation",
            ),
            // Colonial land and treaty cessions keep the country's own name.
            (nyc, 2026., "New York County · New York · United States"),
            (
                philadelphia,
                1640.,
                "Virginia · New Netherland · New Sweden · Swedish occupation",
            ),
            // Royce's cession 563 (the Black Hills agreement) dates the occupation.
            (
                rapid_city,
                1876.,
                "Lawrence County · Dakota Territory · US claim",
            ),
            (
                rapid_city,
                2026.,
                "Pennington County · South Dakota · US occupation",
            ),
            (pine_ridge, 1857., "Nebraska Territory · US claim"),
            (
                pine_ridge,
                2026.,
                "Oglala Lakota County · South Dakota · US occupation",
            ),
            (
                los_angeles,
                2026.,
                "Los Angeles County · California · US occupation",
            ),
            (honolulu, 1896., "Republic of Hawaiʻi"),
            (honolulu, 2026., "Honolulu County · Hawaiʻi · US occupation"),
            (hagatna, 1929., "Guam · US occupation"),
            (hagatna, 2026., "Guam · US non-self-governing territory"),
            (san_juan, 2026., "Puerto Rico · United States"),
            // Greenville (1795), after the Northwest Indian War.
            (
                (-83.0, 39.96),
                2026.,
                "Franklin County · Ohio · US occupation",
            ),
            // New Echota (1835) and the Trail of Tears.
            (
                (-83.99, 34.53),
                2026.,
                "Lumpkin County · Georgia · US occupation",
            ),
            // Atlanta, on the Creek cession of 1821.
            (
                (-84.39, 33.75),
                2026.,
                "Fulton County · Georgia · United States",
            ),
            // A negotiated cession: St. Louis (1808 and 1816).
            ((-90.2, 38.63), 2026., "Missouri · United States"),
            // Spain held Louisiana, its towns occupied and the rest claimed.
            (
                (-90.07, 29.95),
                1776.,
                "Spanish Louisiana · Spanish occupation",
            ),
            ((-90.2, 38.63), 1776., "Spanish Louisiana · Spanish claim"),
            // The joint occupation with Britain keeps its own line.
            (
                (-122.33, 47.61),
                1830.,
                "Oregon Country · Columbia District · United States",
            ),
        ] {
            assert_eq!(at(point, YearCe(year), true), expected, "{point:?} {year}");
        }
        // From high up the nations' lands lead, with "never ceded" where no
        // ratified treaty took the land.
        for (point, expected) in [
            (nyc, "Lenapehoking"),
            (rapid_city, "He Sápa · taken 1877"),
            (pine_ridge, "Oglala Lakota lands"),
            (los_angeles, "Tovaangar · never ceded"),
            ((-122.42, 37.77), "Ohlone lands · never ceded"),
            ((-96.8, 32.78), "Caddo and Wichita lands · never ceded"),
            ((-109.05, 35.67), "Diné Bikéyah"),
            (honolulu, "Hawaiʻi"),
            (hagatna, "Guåhan"),
        ] {
            assert_eq!(at(point, YearCe(2026.), false), expected, "{point:?}");
        }
        // Georgia in the Caucasus is not a US state.
        assert_eq!(at((44.79, 41.72), YearCe(2026.), true), "Georgia");
    }

    #[test]
    fn zululand_and_port_natal_have_distinct_timelines() {
        let ulundi = (31.42, -28.3);
        let durban = (31.02, -29.86);
        assert!(!at(ulundi, YearCe(1776.), true).contains("Zulu Kingdom"));
        for (point, year, expected) in [
            ((31.29, -29.34), 1827., "Zulu Kingdom"),
            (durban, 1827., "Port Natal · trading settlement"),
            (durban, 1878., "Natal · British occupation"),
            (ulundi, 1878., "Zulu Kingdom"),
            (
                (30.65, -28.36),
                date(1879, 1, 11).0,
                "Zulu Kingdom · British invasion",
            ),
            (ulundi, date(1879, 9, 2).0, "Zululand · British partition"),
            (ulundi, 1885., "Zululand · contested rule"),
            (ulundi, date(1887, 5, 19).0, "Zululand · British occupation"),
            (
                ulundi,
                1929.,
                "Natal · Union of South Africa · South African occupation",
            ),
            (
                ulundi,
                date(1977, 2, 1).0,
                "KwaZulu · apartheid homeland · South African occupation",
            ),
            (ulundi, 2026., "KwaZulu-Natal · South Africa"),
        ] {
            assert_eq!(at(point, YearCe(year), true), expected, "{point:?} {year}");
        }
        assert_eq!(at(ulundi, YearCe(2026.), false), "South Africa");
    }

    #[test]
    fn african_kingdoms_and_colonial_periods_stay_local() {
        for (point, year, expected) in [
            ((28.05, -26.21), 2026., "Gauteng · South Africa"),
            ((28.78, -31.59), 1878., "Thembuland"),
            (
                (28.78, -31.59),
                1980.,
                "Transkei · apartheid homeland · South African occupation",
            ),
            ((27.48, -29.31), 1840., "Basotho Kingdom"),
            ((27.48, -29.31), 1929., "Basutoland · British occupation"),
            ((27.48, -29.31), 2026., "Lesotho"),
            ((18.42, -33.93), 1776., "Cape Colony · Dutch occupation"),
            ((30.93, -20.27), 1300., "Kingdom of Zimbabwe"),
            (
                (30.93, -20.27),
                1929.,
                "Southern Rhodesia · British occupation",
            ),
            ((30.93, -20.27), 2026., "Zimbabwe"),
            ((-1.62, 6.69), 1776., "Asante Kingdom"),
            ((-1.62, 6.69), 1929., "Ashanti Colony · British occupation"),
            ((32.58, 0.32), 1776., "Kingdom of Buganda"),
            (
                (32.58, 0.32),
                1929.,
                "Buganda · Uganda Protectorate · British occupation",
            ),
            ((39.67, -4.05), 1776., "Mombasa · Mazrui dynasty"),
        ] {
            assert_eq!(at(point, YearCe(year), true), expected, "{point:?} {year}");
        }
    }

    /// The occupation names when it began, and who began it where the
    /// occupier changed (Tony, 16 December 2026).
    #[test]
    fn occupations_name_the_year_they_began() {
        let dated = |(lon, lat): (f64, f64), year: YearCe, local: bool| {
            tile(lon, lat)
                .at(lon, lat, year, "en", local)
                .jurisdictions
                .join(" · ")
        };
        for (point, year, local, expected) in [
            (
                (-17.45, 14.69),
                1930.,
                true,
                "French West Africa · French occupation since 1880",
            ),
            (
                (31.24, 30.04),
                1900.,
                true,
                "Khedivate of Egypt · British occupation since 1882",
            ),
            (
                (18.42, -33.92),
                1950.,
                true,
                "Union of South Africa · South African occupation since 1910 (Dutch since 1652, British since 1795)",
            ),
            (
                (31.05, -17.83),
                1970.,
                true,
                "Rhodesia · Rhodesian occupation since 1965 (British since 1890)",
            ),
            (
                (17.08, -22.56),
                1950.,
                true,
                "South West Africa · South African occupation since 1915 (German since 1884)",
            ),
            (
                (106.85, -6.21),
                1930.,
                true,
                "Dutch East Indies · Dutch occupation since 1619 (British since 1811)",
            ),
            (
                (121.56, 25.03),
                1930.,
                true,
                "Taiwan · Japanese occupation since 1895 (Qing since 1683)",
            ),
            (
                (120.98, 14.6),
                1930.,
                false,
                "US Philippines · US occupation since 1898 (Spanish since 1565)",
            ),
            (
                (-99.13, 19.43),
                1776.,
                false,
                "Kingdom of Mexico · Spanish occupation since 1521",
            ),
            (
                (114.17, 22.32),
                1950.,
                true,
                "British Hong Kong · British occupation since 1860 (Japanese since 1941)",
            ),
            (
                (151.21, -33.87),
                1950.,
                true,
                "New South Wales · Australian occupation since 1901 (British since 1788)",
            ),
            (
                (129.73, 62.03),
                1950.,
                false,
                "Sakha lands · Soviet occupation since 1922 (Russian since 1632)",
            ),
            (
                (129.73, 62.03),
                2026.,
                true,
                "Republic of Sakha · Russian occupation since 1632 (Soviet since 1922)",
            ),
            (
                (24.75, 59.44),
                1970.,
                true,
                "Estonia · Soviet occupation since 1940 (Nazi German since 1941)",
            ),
            (
                (35.234, 31.778),
                2026.,
                false,
                "Palestine · Israeli occupation since 1967",
            ),
            // Empires' conquests, from Cliopatria's borders (BCE years too).
            (
                (35.234, 31.778),
                26.,
                true,
                "Province of Judaea · Roman occupation since 63 BCE (Parthian since 40 BCE)",
            ),
            (
                (29.92, 31.2),
                100.,
                true,
                "Province of Egypt · Roman occupation since 27 BCE (Achaemenid since 337 BCE, Macedonian since 331 BCE, Ptolemaic since 307 BCE, Seleucid since 170 BCE)",
            ),
            (
                (2.35, 48.86),
                100.,
                true,
                "Gallia Lugdunensis · Roman occupation since 50 BCE",
            ),
            ((77.21, 28.61), 1600., true, "Mughal occupation since 1556"),
            ((87.62, 43.83), 1776., true, "Qing occupation since 1757"),
            (
                (91.13, 29.65),
                1857.,
                true,
                "Tibet · Qing occupation since 1794",
            ),
            (
                (-78.47, -0.18),
                1600.,
                true,
                "Viceroyalty of Peru · Spanish occupation since 1534 (Inca since 1475)",
            ),
            // Homelands: Rome, the Inca's Cusco, the Yuan's and the Qing's
            // China proper.
            ((116.4, 39.9), 1300., true, "Great Yuan"),
            ((116.4, 39.9), 1700., true, "Qing"),
            (
                (12.48, 41.89),
                100.,
                true,
                "Regio I Latium and Campania · Roman Empire",
            ),
            ((-71.97, -13.53), 1500., true, "Inca Empire"),
            // A kingdom the survey names before any colonial line stays free.
            ((-1.62, 6.69), 1850., true, "Asante Kingdom"),
        ] {
            assert_eq!(
                dated(point, YearCe(year + 0.5), local),
                expected,
                "{point:?} {year}"
            );
        }
    }

    #[test]
    fn spain_and_frances_conquests_read_occupation_to_the_present() {
        let dated = |(lon, lat): (f64, f64), year: YearCe| {
            tile(lon, lat)
                .at(lon, lat, year, "en", false)
                .jurisdictions
                .join(" · ")
        };
        for (point, year, expected) in [
            ((2.17, 41.39), 1526., "Spain"),
            (
                (2.17, 41.39),
                1776.,
                "Catalonia · Spanish occupation since 1714",
            ),
            (
                (2.17, 41.39),
                2026.,
                "Catalonia · Spanish occupation since 1714 · European Union",
            ),
            (
                (-0.38, 39.47),
                1857.,
                "Valencia · Spanish occupation since 1707",
            ),
            (
                (2.65, 39.57),
                1929.,
                "Balearic Islands · Spanish occupation since 1715",
            ),
            (
                (4.27, 39.89),
                1776.,
                "Menorca · British occupation since 1708 (French since 1756)",
            ),
            (
                (4.27, 39.89),
                1857.,
                "Menorca · Spanish occupation since 1782 (British since 1708, French since 1756)",
            ),
            (
                (-1.64, 42.81),
                1526.,
                "Navarre · Spanish occupation since 1512",
            ),
            ((-2.93, 43.26), 1857., "Spain"),
            (
                (-2.93, 43.26),
                1929.,
                "Basque Country · Spanish occupation since 1876",
            ),
            (
                (2.9, 42.7),
                1991.,
                "Northern Catalonia · French occupation since 1659",
            ),
            (
                (8.74, 41.92),
                1776.,
                "Corsica · French occupation since 1769",
            ),
            ((-3.7, 40.42), 1857., "Spain"),
        ] {
            assert_eq!(dated(point, YearCe(year)), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn empires_drop_their_names_at_home_and_vassals_name_their_princes() {
        for (point, year, expected) in [
            ((-3.7, 40.42), 1526., "Spain"),
            ((-9.14, 38.72), 1526., "Kingdom of Portugal"),
            ((9.19, 45.46), 1929., "Italy"),
            ((4.35, 50.85), 1950., "Belgium"),
            (
                (13.19, 32.89),
                1929.,
                "Italian Tripolitania · Italian occupation",
            ),
            (
                (26.1, 44.43),
                1776.,
                "Principality of Wallachia · Ottoman overlordship",
            ),
            (
                (20.46, 44.81),
                1857.,
                "Principality of Serbia · Ottoman overlordship",
            ),
            (
                (28.86, 47.01),
                1776.,
                "Principality of Moldavia · Ottoman overlordship",
            ),
            (
                (-66.1, 18.4),
                1857.,
                "Captaincy General of Puerto Rico · Spanish occupation",
            ),
        ] {
            assert_eq!(at(point, YearCe(year), false), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn colonies_inside_todays_countries_read_their_occupier() {
        for (point, year, expected) in [
            (
                (48.48, 8.4),
                1929.,
                "Italian Somaliland · Italian occupation",
            ),
            (
                (44.06, 9.56),
                1929.,
                "British Somaliland · British occupation",
            ),
            (
                (28.22, 36.43),
                1929.,
                "Italian Islands of the Aegean · Italian occupation",
            ),
            ((36.16, 36.2), 1929., "State of Syria · French occupation"),
            ((36.16, 36.2), 1950., "Turkey"),
            (
                (110.36, 21.27),
                1929.,
                "China · Indochinese Union · Kwangchowan · French occupation",
            ),
            (
                (48.27, -13.33),
                1857.,
                "French Nosy Be · Kingdom of Imerina · French occupation",
            ),
        ] {
            assert_eq!(at(point, YearCe(year), false), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn the_partitions_baltic_and_crimea_read_their_occupiers() {
        for (point, year, expected) in [
            (
                (21.01, 52.23),
                1857.,
                "Kingdom of Poland · Russian occupation",
            ),
            (
                (16.93, 52.41),
                1857.,
                "Greater Poland · Prussian occupation",
            ),
            (
                (22.0, 50.04),
                1776.,
                "Kingdom of Galicia and Lodomeria · Austrian occupation",
            ),
            ((19.94, 50.06), 1776., "Polish–Lithuanian Commonwealth"),
            ((24.03, 49.84), 1929., "Eastern Galicia · Polish occupation"),
            ((24.03, 49.84), 1950., "Eastern Galicia · Soviet occupation"),
            ((25.33, 50.75), 1929., "Volhynia · Polish occupation"),
            ((23.69, 52.1), 1991., "Western Belarus · Soviet occupation"),
            ((27.56, 53.9), 1950., "Soviet Union"),
            (
                (34.1, 44.95),
                1857.,
                "Taurida Governorate · Russian occupation",
            ),
            ((34.1, 44.95), 1929., "Crimea · Soviet occupation"),
            (
                (28.86, 47.01),
                1857.,
                "Bessarabia Governorate · Russian occupation",
            ),
            ((28.86, 47.01), 1950., "Bessarabia · Soviet occupation"),
            (
                (25.28, 54.69),
                1857.,
                "Vilna Governorate · Russian occupation",
            ),
            (
                (24.75, 59.44),
                1776.,
                "Reval Governorate · Russian occupation",
            ),
            ((23.72, 56.65), 1776., "Duchy of Courland and Semigallia"),
            (
                (23.72, 56.65),
                1857.,
                "Courland Governorate · Russian occupation",
            ),
            (
                (24.94, 60.17),
                1857.,
                "Grand Duchy of Finland · Russian occupation",
            ),
            ((24.94, 60.17), 1929., "Finland"),
            (
                (9.19, 45.46),
                1857.,
                "Kingdom of Lombardy-Venetia · Austrian occupation",
            ),
            ((9.19, 45.46), 1929., "Italy"),
            ((21.01, 52.23), 1950., "Poland"),
            ((23.83, 53.68), 2026., "Belarus"),
        ] {
            assert_eq!(at(point, YearCe(year), false), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn overseas_lands_read_occupation_for_their_colonial_years() {
        for (point, year, expected) in [
            (
                (-52.33, 4.94),
                1857.,
                "Colony of French Guiana · French occupation",
            ),
            ((-52.33, 4.94), 1950., "France"),
            ((-61.07, 14.6), 1929., "Martinique · French occupation"),
            ((45.23, -12.78), 1950., "Mayotte · French occupation"),
            ((45.23, -12.78), 1991., "France"),
            ((166.44, -22.27), 1991., "New Caledonia · French occupation"),
            ((166.44, -22.27), 2026., "France"),
            (
                (-149.57, -17.54),
                1950.,
                "French Polynesia · French occupation",
            ),
            ((-66.1, 18.45), 1950., "Puerto Rico · US occupation"),
            ((-66.1, 18.45), 1991., "United States"),
            ((127.68, 26.21), 1950., "Ryūkyū Islands · US occupation"),
            ((127.68, 26.21), 2026., "Okinawa · Japanese occupation"),
            ((141.35, 43.06), 1857., "Tokugawa Shogunate"),
            ((141.35, 43.06), 1991., "Hokkaidō · Japanese occupation"),
        ] {
            assert_eq!(at(point, YearCe(year), false), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn asian_colonies_start_where_the_colonisers_arrived() {
        for (point, year, expected) in [
            ((94.11, 25.67), 1857., ""),
            ((94.11, 25.67), 1929., "British Raj · British occupation"),
            ((92.73, 11.62), 1776., ""),
            ((80.63, 7.29), 1776., "Kingdom of Kandy"),
            ((80.63, 7.29), 1857., "British Ceylon · British occupation"),
            ((79.86, 6.93), 1526., "Kingdom of Kotte"),
            ((95.32, 5.55), 1857., "Sultanate of Aceh"),
            (
                (140.72, -2.53),
                1950.,
                "Netherlands New Guinea · Dutch occupation",
            ),
            ((44.2, 15.35), 1929., "Kingdom of Yemen"),
            ((45.04, 12.79), 1950., "Aden Colony · British occupation"),
            (
                (122.12, 37.51),
                1929.,
                "British Weihaiwei · British occupation",
            ),
            (
                (102.63, 17.97),
                1929.,
                "Indochinese Union · French occupation",
            ),
            (
                (106.7, 10.78),
                1950.,
                "State of Vietnam · French occupation",
            ),
            ((104.92, 11.56), 1950., "Cambodia · French occupation"),
            ((78.47, 17.38), 1950., "Dominion of India"),
            ((106.92, 47.92), 2026., "Mongolia"),
            ((85.32, 27.7), 1526., ""),
        ] {
            assert_eq!(at(point, YearCe(year), false), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn russian_and_soviet_rule_ends_with_independence_in_the_caucasus_and_turkestan() {
        for (point, year, expected) in [
            (
                (44.79, 41.72),
                1857.,
                "Caucasus Viceroyalty · Russian occupation",
            ),
            (
                (44.79, 41.72),
                1929.,
                "Transcaucasian SFSR · Soviet occupation",
            ),
            (
                (44.79, 41.72),
                1991.,
                "Republic of Georgia · Soviet occupation",
            ),
            ((44.79, 41.72), 2026., "Georgia"),
            ((41., 43.), 1857., "Principality of Abkhazia"),
            ((42.7, 42.27), 1776., "Kingdom of Imereti"),
            ((44.51, 40.18), 1950., "Armenian SSR · Soviet occupation"),
            ((49.87, 40.41), 1991., "Azerbaijan SSR · Soviet occupation"),
            ((71.45, 51.17), 1857., "Kazakh lands · Russian occupation"),
            ((76.95, 43.24), 1857., "Kazakh lands · Russian occupation"),
            ((71.45, 51.17), 1929., "Kazak ASSR · Soviet occupation"),
            ((69.24, 41.3), 1857., "Khanate of Kokand"),
            ((69.24, 41.3), 1950., "Uzbek SSR · Soviet occupation"),
            ((64.42, 39.77), 1857., "Emirate of Bukhara"),
            ((58.38, 37.95), 1929., "Turkmen SSR · Soviet occupation"),
            ((74.59, 42.87), 1857., "Khanate of Kokand"),
            (
                (74.59, 42.87),
                1991.,
                "Republic of Kyrgyzstan · Soviet occupation",
            ),
            ((68.78, 38.56), 1929., "Tajik ASSR · Soviet occupation"),
            ((69.24, 41.3), 2026., "Uzbekistan"),
        ] {
            assert_eq!(at(point, YearCe(year), false), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn lands_taken_by_force_read_occupation_to_the_present() {
        for (point, year, expected) in [
            ((87.62, 43.83), 1857., "Qing occupation"),
            ((87.62, 43.83), 2026., "East Turkestan · Chinese occupation"),
            (
                (111.75, 40.84),
                1929.,
                "Southern Mongolia · Chinese occupation",
            ),
            (
                (119.76, 49.21),
                1991.,
                "Southern Mongolia · Chinese occupation",
            ),
            ((101.78, 36.62), 1929., "China"),
            ((101.78, 36.62), 1950., "Amdo · Chinese occupation"),
            ((101.96, 30.05), 1950., "China"),
            ((101.96, 30.05), 2026., "Kham · Chinese occupation"),
            ((91.13, 29.65), 2026., "Tibet · Chinese occupation"),
            ((140.72, -2.53), 1991., "West Papua · Indonesian occupation"),
            ((101.25, 6.87), 1929., "Patani · Siamese occupation"),
            ((101.25, 6.87), 2026., "Patani · Thai occupation"),
            ((100.6, 7.2), 2026., "Thailand"),
            ((108.99, 11.56), 1857., "Panduranga · Vietnamese occupation"),
            ((108.99, 11.56), 1991., "Panduranga · Vietnamese occupation"),
            ((109.19, 12.24), 1991., "Vietnam"),
            ((92.9, 20.15), 1950., "Arakan · Burmese occupation"),
            ((97.63, 16.89), 2026., "Karen State · Burmese occupation"),
            ((93.94, 24.81), 1950., "Manipur · Indian occupation"),
            ((94.11, 25.67), 1991., "Naga Hills · Indian occupation"),
            ((91.88, 25.57), 2026., "India"),
        ] {
            assert_eq!(at(point, YearCe(year), false), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn kurdistan_armenia_and_balochistan_read_occupation() {
        for (point, year, expected) in [
            ((40.22, 37.91), 1776., "Ottoman Empire"),
            (
                (40.22, 37.91),
                1857.,
                "Northern Kurdistan · Ottoman occupation",
            ),
            (
                (43.38, 38.5),
                2026.,
                "Northern Kurdistan · Turkish occupation",
            ),
            (
                (39.49, 39.75),
                1929.,
                "Western Armenia · Turkish occupation",
            ),
            ((43.1, 40.6), 1857., "Western Armenia · Ottoman occupation"),
            ((43.1, 40.6), 2026., "Western Armenia · Turkish occupation"),
            (
                (44.04, 39.92),
                1857.,
                "Western Armenia · Russian occupation",
            ),
            (
                (45.72, 36.76),
                1950.,
                "Eastern Kurdistan · Iranian occupation",
            ),
            ((46.29, 38.08), 2026., "Iran"),
            ((44.01, 36.19), 1991., "Iraqi Kurdistan · Iraqi occupation"),
            ((44.01, 36.19), 2026., "Iraq"),
            ((43.13, 36.34), 1991., "Iraq"),
            ((67., 30.18), 1950., "Balochistan · Pakistani occupation"),
            ((66.59, 29.03), 1929., "British Raj · British occupation"),
            ((62.33, 25.13), 1950., "Sultanate of Muscat and Oman"),
            (
                (62.33, 27.37),
                1929.,
                "Western Baluchestan · Persian occupation",
            ),
            ((48.67, 31.32), 2026., "Khuzestan · Iranian occupation"),
        ] {
            assert_eq!(at(point, YearCe(year), false), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn ended_conquests_read_occupation_at_their_stops() {
        for (point, year, expected) in [
            ((102.63, 17.97), 1857., "Vientiane · Siamese occupation"),
            ((102.13, 19.89), 1857., "Rattanakosin Kingdom Mandala"),
            ((50.58, 26.22), 1526., "Bahrain · Portuguese occupation"),
            ((50.58, 26.22), 1776., "Persia"),
            ((50.58, 26.22), 1857., "Sheikhdom of Bahrain"),
            (
                (56.46, 27.1),
                1526.,
                "Portuguese India · Portuguese occupation",
            ),
            ((47.98, 29.37), 1991., "Kuwait · Iraqi occupation"),
            ((47.98, 29.37), 2026., "Kuwait"),
            ((35.43, 33.12), 1991., "Lebanon · Israeli occupation"),
            ((35.2, 33.27), 1991., "Lebanon"),
            (
                (34.4668, 31.5017),
                1950.,
                "All-Palestine Government · Egyptian occupation",
            ),
        ] {
            assert_eq!(at(point, YearCe(year), false), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn naples_sardinia_venice_gibraltar_and_south_tyrol_read_their_occupiers() {
        for (point, year, expected) in [
            (
                (14.25, 40.85),
                1526.,
                "Kingdom of Naples · Spanish occupation",
            ),
            ((14.25, 40.85), 1776., "Kingdom of Naples"),
            ((13.36, 38.12), 1526., "Kingdom of Sicily · Spain"),
            ((9.11, 39.22), 1526., "Sardinia · Spanish occupation"),
            ((9.11, 39.22), 1776., "Kingdom of Sardinia"),
            ((25.13, 35.34), 1526., "Crete · Venetian occupation"),
            ((33.36, 35.17), 1526., "Venetian occupation"),
            ((-5.35, 36.14), 1526., "Spain"),
            ((-5.35, 36.14), 1857., "Gibraltar · British occupation"),
            ((-5.35, 36.14), 1991., "Gibraltar"),
            ((11.35, 46.5), 1526., "County of Tyrol"),
            ((11.35, 46.5), 1929., "South Tyrol · Italian occupation"),
            ((11.35, 46.5), 1991., "Italy"),
            ((11.12, 46.07), 1929., "Italy"),
        ] {
            assert_eq!(at(point, YearCe(year), false), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn wales_and_ireland_read_english_then_british_occupation() {
        let dated = |(lon, lat): (f64, f64), year: YearCe, local: bool| {
            tile(lon, lat)
                .at(lon, lat, year, "en", local)
                .jurisdictions
                .join(" · ")
        };
        let caernarfon = (-4.27, 53.14);
        let cardiff = (-3.18, 51.48);
        let dublin = (-6.26, 53.35);
        let galway = (-9.05, 53.27);
        let belfast = (-5.93, 54.6);
        let edinburgh = (-3.19, 55.95);
        let british_wales = "British occupation since 1707 (English since 1283)";
        for (point, year, local, expected) in [
            (caernarfon, 1026., true, "Arfon · Kingdom of Gwynedd"),
            (
                caernarfon,
                1526.,
                true,
                "Caernarvonshire · English occupation since 1283",
            ),
            (
                caernarfon,
                1526.,
                false,
                "Wales · English occupation since 1283",
            ),
            (
                cardiff,
                1776.,
                true,
                &format!("Glamorgan · {british_wales}"),
            ),
            (cardiff, 2026., false, &format!("Wales · {british_wales}")),
            (dublin, 1026., true, "Kingdom of Dublin · Kingdom of Meath"),
            (
                dublin,
                1526.,
                true,
                "County Dublin · English occupation since 1171",
            ),
            (
                dublin,
                1857.,
                false,
                "Ireland · British occupation since 1707 (English since 1171)",
            ),
            (dublin, 1929., false, "Irish Free State"),
            (galway, 1526., false, "Connacht"),
            (
                galway,
                1776.,
                true,
                "County Galway · Kingdom of Ireland · British occupation since 1707 (English since 1603)",
            ),
            (
                belfast,
                1991.,
                false,
                "Northern Ireland · British occupation since 1707 (English since 1603)",
            ),
            (belfast, 2026., true, "Northern Ireland · United Kingdom"),
            (edinburgh, 1026., false, "Kingdom of Scotland"),
            (
                edinburgh,
                1776.,
                true,
                "Scotland · Kingdom of Great Britain",
            ),
            ((-0.13, 51.51), 1026., false, "Kingdom of England"),
        ] {
            assert_eq!(
                dated(point, YearCe(year + 0.5), local),
                expected,
                "{point:?} {year}"
            );
        }
    }

    #[test]
    fn africa_and_americas_survey_fixes() {
        let line = |(lon, lat): (f64, f64), year: YearCe| {
            tile(lon, lat)
                .at(lon, lat, year, "en", false)
                .jurisdictions
                .join(" · ")
        };
        for (point, year, expected) in [
            (
                (-15.93, 23.7),
                1929.,
                "Western Sahara · Spanish occupation since 1884",
            ),
            ((-5.8, 35.77), 1929., "Tangier International Zone"),
            ((-0.64, 35.7), 1526., "Spanish occupation since 1509"),
            ((13.19, 32.89), 1526., "Spanish occupation since 1510"),
            ((25.35, 13.63), 1857., "Sultanate of Darfur"),
            (
                (32.53, 15.5),
                1950.,
                "Anglo-Egyptian Sudan · British occupation since 1899",
            ),
            (
                (42.8, 9.35),
                1950.,
                "Ogaden · Ethiopian occupation since 1891 (Italian since 1936, British since 1941)",
            ),
            (
                (43.15, 11.59),
                1950.,
                "French Somaliland · French occupation since 1862",
            ),
            (
                (9.24, 4.16),
                1950.,
                "British Cameroons · British occupation since 1916 (German since 1884)",
            ),
            ((3.38, 6.52), 1857., "Kingdom of Lagos"),
            (
                (-0.84, 9.4),
                1950.,
                "Northern Territories of the Gold Coast · British occupation since 1901",
            ),
            (
                (-16.27, 12.58),
                1950.,
                "French West Africa · French occupation since 1888 (Portuguese since 1645)",
            ),
            (
                (32.57, -25.97),
                1950.,
                "Portuguese East Africa · Portuguese occupation since 1787",
            ),
            (
                (14.5, -22.96),
                1991.,
                "Walvis Bay · South African occupation since 1910 (British since 1878)",
            ),
            ((28.05, -26.2), 1991., "South African occupation since 1910"),
            (
                (-57.85, -51.69),
                1950.,
                "Falkland Islands · British occupation since 1833",
            ),
            ((-83.77, 12.01), 1776., "Miskito Kingdom · Spanish claim"),
            ((-88.3, 18.5), 1857., "Chan Santa Cruz"),
            ((-106.08, 28.63), 1526., ""),
            ((-74.07, 4.71), 1857., "Republic of New Granada"),
            ((-77.03, -12.05), 1950., "Peru"),
            ((-61.52, 10.65), 1526., ""),
            (
                (-64.93, 18.34),
                1857.,
                "Danish West Indies · Danish occupation since 1672",
            ),
            ((-68.06, -38.95), 1776., "Spanish claim"),
        ] {
            assert_eq!(line(point, YearCe(year)), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn africa_held_and_ended_occupations() {
        let line = |(lon, lat): (f64, f64), year: YearCe| {
            tile(lon, lat)
                .at(lon, lat, year, "en", false)
                .jurisdictions
                .join(" · ")
        };
        for (point, year, expected) in [
            // Still held (D1–D3).
            (
                (12.2, -5.55),
                2026.,
                "Cabinda · Angolan occupation since 1975 (Portuguese since 1885)",
            ),
            (
                (42.8, 9.35),
                2026.,
                "Ogaden · Ethiopian occupation since 1891 (Italian since 1936, British since 1941)",
            ),
            (
                (1.41, 18.44),
                2026.,
                "Azawad · Malian occupation since 1960 (French since 1894)",
            ),
            (
                (72.42, -7.31),
                2026.,
                "British Indian Ocean Territory · British occupation since 1814 (French since 1783)",
            ),
            (
                (36.55, 9.08),
                2026.,
                "Oromia · Ethiopian occupation since 1886 (Italian since 1936)",
            ),
            (
                (36.83, 7.67),
                1950.,
                "Oromia · Ethiopian occupation since 1932 (Italian since 1936)",
            ),
            ((36.83, 7.67), 1929., "Ethiopian Empire"),
            ((38.75, 9.03), 2026., "Ethiopia"),
            (
                (7.5, 6.45),
                1991.,
                "Biafra · Nigerian occupation since 1970",
            ),
            ((7.0, 4.82), 2026., "Nigeria"),
            (
                (-16.27, 12.58),
                2026.,
                "Casamance · Senegalese occupation since 1960 (Portuguese since 1645, French since 1888)",
            ),
            ((-17.44, 14.69), 2026., "Senegal"),
            (
                (-5.32, 35.89),
                1950.,
                "Ceuta · Spanish occupation since 1668 (Portuguese since 1415)",
            ),
            (
                (-2.94, 35.29),
                1776.,
                "Melilla · Spanish occupation since 1497",
            ),
            // Ended (D5).
            (
                (38.93, 15.33),
                1991.,
                "Eritrea · Ethiopian occupation since 1962",
            ),
            ((38.93, 15.33), 2026., "Eritrea"),
            (
                (31.58, 4.85),
                1991.,
                "South Sudan · Sudanese occupation since 1956 (British since 1899)",
            ),
            ((31.58, 4.85), 2026., "South Sudan"),
            (
                (32.53, 15.5),
                1857.,
                "Turco-Egyptian Sudan · Egyptian occupation since 1821",
            ),
            // The Mahdist state (1885–98) breaks the run.
            (
                (32.53, 15.5),
                1929.,
                "Anglo-Egyptian Sudan · British occupation since 1899",
            ),
        ] {
            assert_eq!(line(point, YearCe(year)), expected, "{point:?} {year}");
        }
    }

    #[test]
    fn americas_held_and_ended_occupations() {
        let line = |(lon, lat): (f64, f64), year: YearCe| {
            tile(lon, lat)
                .at(lon, lat, year, "en", false)
                .jurisdictions
                .join(" · ")
        };
        for (point, year, expected) in [
            // Still held (D4); Wallmapu's run starts with Chile's push into
            // the Araucanía.
            (
                (-72.6, -38.74),
                2026.,
                "Wallmapu · Chilean occupation since 1862 (Spanish claim since 1536, Chilean claim since 1818)",
            ),
            ((-73.24, -39.81), 2026., "Chile"),
            (
                (-68.06, -38.95),
                2026.,
                "Puelmapu · Argentine occupation since 1879",
            ),
            (
                (-109.43, -27.15),
                2026.,
                "Rapa Nui · Chilean occupation since 1888",
            ),
            (
                (-83.77, 12.01),
                2026.,
                "Mosquitia · Nicaraguan occupation since 1894",
            ),
            (
                (-83.78, 15.27),
                2026.,
                "Mosquitia · Honduran occupation since 1860",
            ),
            (
                (-75.13, 19.9),
                2026.,
                "Guantánamo Bay Naval Base · US occupation since 1898 (Spanish since 1511)",
            ),
            ((-75.21, 20.14), 2026., "Cuba"),
            (
                (-64.93, 18.34),
                2026.,
                "United States Virgin Islands · US occupation since 1917 (Danish since 1672)",
            ),
            // Ended (D5).
            (
                (-79.57, 8.95),
                1950.,
                "Panama Canal Zone · US occupation since 1904",
            ),
            ((-79.57, 8.95), 2026., "Panama"),
            ((-79.9, 9.36), 1950., "Panama"),
            ((-70.3, -18.48), 1857., "Peru"),
            (
                (-70.3, -18.48),
                1929.,
                "Arica · Chilean occupation since 1880",
            ),
            ((-70.3, -18.48), 1950., "Chile"),
            (
                (-70.25, -18.01),
                1929.,
                "Tacna · Chilean occupation since 1880",
            ),
            ((-70.25, -18.01), 1950., "Peru"),
            (
                (-51.72, 64.18),
                1929.,
                "Nunaat · Danish occupation since 1721",
            ),
            ((-51.72, 64.18), 1991., "Nunaat · Danish Realm"),
            (
                (-68.93, 12.11),
                1950.,
                "Netherlands Antilles · Dutch occupation since 1634 (British since 1800)",
            ),
            (
                (-63.05, 18.03),
                1776.,
                "Sint Maarten · Dutch occupation since 1648",
            ),
            (
                (-64.78, 32.29),
                1991.,
                "Bermuda · British occupation since 1612",
            ),
            ((-64.78, 32.29), 2026., "Bermuda"),
            (
                (-57.85, -51.69),
                1991.,
                "Falkland Islands · British occupation since 1833",
            ),
            ((-57.85, -51.69), 2026., "Falkland Islands"),
            (
                (-64.62, 18.43),
                1950.,
                "British Virgin Islands · British occupation since 1672",
            ),
        ] {
            assert_eq!(line(point, YearCe(year)), expected, "{point:?} {year}");
        }
    }
}
