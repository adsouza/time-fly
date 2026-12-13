//! Country, occupation and regional identity have different timelines.
//! Display conventions and limits of the historical snapshots are documented
//! in data/culture/political/README.md. These never alter globe linework.

use super::political::{Ring, within};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Area {
    Tibet,
    Taiwan,
    Offshore,
    HongKong,
    Macao,
    JammuKashmir,
    Ladakh,
    Siachen,
    Azad,
    Gilgit,
    AksaiChin,
    Shaksgam,
    Ukraine,
    Donbas,
    Crimea,
    Sevastopol,
}

#[derive(Deserialize)]
struct Polygon([f64; 4], Vec<Ring>);

static OUTLINES: LazyLock<BTreeMap<Area, Vec<Polygon>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/political/regional-outlines.json"
    ))
    .expect("regional caption footprints")
});

pub(super) fn area(lon: f64, lat: f64) -> Option<Area> {
    use Area::*;
    let candidates: &[Area] = if (22.0..=40.2).contains(&lon) && (44.3..=52.5).contains(&lat) {
        &[Sevastopol, Crimea, Donbas, Ukraine]
    } else if (72.4..=99.2).contains(&lon) && (27.2..=37.2).contains(&lat) {
        // Aksai Chin overlaps two Chinese administrative polygons.
        &[
            AksaiChin,
            Shaksgam,
            Siachen,
            Ladakh,
            JammuKashmir,
            Azad,
            Gilgit,
            Tibet,
        ]
    } else if (113.4..=122.1).contains(&lon) && (21.8..=26.5).contains(&lat) {
        &[Offshore, Taiwan, HongKong, Macao]
    } else {
        return None;
    };
    candidates.iter().copied().find(|key| {
        OUTLINES[key].iter().any(|Polygon([w, s, e, n], rings)| {
            *w <= lon && lon <= *e && *s <= lat && lat <= *n && within(rings, lon, lat)
        })
    })
}

pub(super) fn date(year: u16, month: usize, day: u16) -> f64 {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let first = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334][month - 1];
    let offset = first + day - 1 + u16::from(leap && month > 2);
    f64::from(year) + f64::from(offset) / if leap { 366. } else { 365. }
}

#[derive(Deserialize)]
#[serde(from = "String")]
struct Date(f64);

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

// Keep the two components separate in translated jurisdiction lines too.
// As in the historical supplements, use English for missing translations.
fn localized<'a>(text: &'a str, lang: &str) -> &'a str {
    let mut tags = lang.split('-');
    let base = tags.next().unwrap_or_default().to_ascii_lowercase();
    let traditional = || {
        tags.clone().any(|t| {
            ["Hant", "TW", "HK", "MO"]
                .iter()
                .any(|v| t.eq_ignore_ascii_case(v))
        })
    };
    match (base.as_str(), text) {
        ("uk", "Ukraine") => "Україна",
        ("uk", "Crimea") => "Крим",
        ("uk", "Sevastopol") => "Севастополь",
        ("uk", "Russian occupation") => "російська окупація",
        ("ru", "Ukraine") => "Украина",
        ("ru", "Crimea") => "Крым",
        ("ru", "Sevastopol") => "Севастополь",
        ("ru", "Russian occupation") => "российская оккупация",
        ("zh", "Taiwan") if traditional() => "臺灣",
        ("zh", "Taiwan") => "台湾",
        ("zh", "Tibet") => "西藏",
        ("zh", "Chinese occupation") if traditional() => "中國佔領",
        ("zh", "Chinese occupation") => "中国占领",
        ("zh", "Kashmir") if traditional() => "克什米爾",
        ("zh", "Kashmir") => "克什米尔",
        ("zh", "Aksai Chin") => "阿克赛钦",
        ("zh", "Shaksgam Valley") => "沙克斯干谷地",
        ("zh", "Japanese rule") if traditional() => "日本統治",
        ("zh", "Japanese rule") => "日本统治",
        ("zh", "Qing") => "清朝",
        ("hi", "Kashmir") => "कश्मीर",
        ("hi", "Jammu and Kashmir") => "जम्मू और कश्मीर",
        ("hi", "Ladakh") => "लद्दाख",
        ("hi", "Indian occupation") => "भारतीय कब्ज़ा",
        ("hi", "Pakistani occupation") => "पाकिस्तानी कब्ज़ा",
        ("hi", "Chinese occupation") => "चीनी कब्ज़ा",
        ("ur", "Kashmir") => "کشمیر",
        ("ur", "Azad Jammu and Kashmir") => "آزاد جموں و کشمیر",
        ("ur", "Gilgit-Baltistan") => "گلگت بلتستان",
        ("ur", "Pakistani occupation") => "پاکستانی قبضہ",
        ("ur", "Indian occupation") => "بھارتی قبضہ",
        ("ur", "Chinese occupation") => "چینی قبضہ",
        _ => text,
    }
}

impl Area {
    fn russian_occupation(self, lon: f64, lat: f64, year: f64) -> bool {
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
    fn kashmir(self, year: f64) -> Option<(&'static str, &'static str)> {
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
    fn himalayan_period(self, lon: f64, lat: f64, year: f64) -> Option<&'static str> {
        if self == Self::Ladakh && (1000.0..1834.0).contains(&year) {
            return Some("Kingdom of Ladakh");
        }
        if self != Self::JammuKashmir
            || !(73.9..=75.65).contains(&lon)
            || !(33.5..=34.6).contains(&lat)
        {
            return None;
        }
        Some(match year {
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
        year: f64,
        local: bool,
        lang: &str,
    ) -> Option<Vec<String>> {
        use Area::*;
        let mut labels = Vec::new();
        if let Some(period) = self.himalayan_period(lon, lat, year) {
            labels.extend(period.split(" · "));
        } else if let Some((division, status)) = self.kashmir(year) {
            if local {
                labels.push(division);
            }
            if !local || !division.ends_with("Kashmir") {
                labels.push("Kashmir");
            }
            labels.push(status);
        } else {
            match self {
                Ukraine | Donbas | Sevastopol | Crimea if year >= date(1991, 8, 24) => {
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
                }
                Crimea | Sevastopol if (1774.0..1783.0).contains(&year) => {
                    labels.push("Crimean Khanate")
                }
                Crimea | Sevastopol if (date(1954, 2, 19)..date(1991, 8, 24)).contains(&year) => {
                    labels.extend(["Ukrainian SSR", "Soviet Union"]);
                }
                Tibet if year >= date(1951, 5, 23) => {
                    labels.extend(["Tibet", "Chinese occupation"])
                }
                Tibet if year >= 1912. => labels.push("Tibet"),
                // Preserve the regional government alongside Qing rule.
                Tibet if (1720.0..1912.0).contains(&year) => labels.extend(["Tibet", "Qing"]),
                Tibet if (618.0..842.0).contains(&year) => labels.push("Tibetan Empire"),
                Tibet if (1368.0..1720.0).contains(&year) => labels.push("Tibet"),
                Taiwan if year >= date(1945, 10, 25) => labels.push("Taiwan"),
                Offshore if year >= date(1949, 10, 1) => labels.push("Taiwan"),
                Taiwan if year >= date(1895, 5, 8) => labels.extend(["Taiwan", "Japanese rule"]),
                _ => return None,
            }
        }
        Some(
            labels
                .into_iter()
                .map(|text| localized(text, lang).to_owned())
                .collect(),
        )
    }

    pub(super) fn arrival(self, lon: f64, lat: f64, year: f64) -> Option<&'static str> {
        use Area::*;
        if let Some(period) = self.himalayan_period(lon, lat, year) {
            return Some(period);
        }
        let label = match self {
            Tibet if (618.0..842.0).contains(&year) => "Tibetan Empire · Tibetan Plateau",
            Tibet if (1642.0..date(1951, 5, 23)).contains(&year) => "Ganden Phodrang · Tibet",
            Tibet if year >= date(1951, 5, 23) => "Tibet · Chinese occupation",
            Tibet if year >= -3000. => "Tibetan Plateau communities · Tibet",
            Taiwan if year >= date(1945, 10, 25) => "Republic of China · Taiwan",
            Offshore if year >= date(1949, 10, 1) => "Republic of China · Taiwan",
            Taiwan if year >= date(1895, 5, 8) => "Japanese rule · Taiwan",
            Taiwan if year >= 1683. => "Qing period · Taiwan",
            Taiwan if year >= 1000. => "Indigenous peoples · Taiwan",
            JammuKashmir if year >= 1846. => "Jammu and Kashmir · Western Himalayas",
            Ladakh if year >= 1000. => "Ladakhi communities · Ladakh",
            Gilgit if year >= 1846. => "Gilgit and Baltistan · Karakoram",
            Azad if year >= 1846. => "Western Kashmir · Jhelum Valley",
            AksaiChin if year >= 1846. => "Aksai Chin · Kashmir",
            Shaksgam if year >= 1846. => "Shaksgam Valley · Kashmir",
            Siachen if year >= 1846. => "Siachen Glacier · Karakoram",
            Crimea | Sevastopol if (1441.0..1783.0).contains(&year) => {
                "Crimean Tatars · Crimean Khanate"
            }
            Crimea | Sevastopol if year >= date(1954, 2, 19) => "Crimea · Ukraine",
            Donbas if year >= date(1991, 8, 24) => "Donbas · Ukraine",
            Ukraine if year >= date(1991, 8, 24) => "Independence · Ukraine · since 1991 CE",
            Macao if year >= date(1999, 12, 20) => "Macao · China",
            HongKong if year >= date(1997, 7, 1) => "Hong Kong · China",
            _ => return None,
        };
        Some(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::culture::political::{CaptionTile, cell};

    fn at((lon, lat): (f64, f64), year: f64, local: bool) -> String {
        let (x, y) = cell(lon, lat);
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../timefly/assets/ohm-political/{x}-{y}.opm"));
        CaptionTile::decode(&std::fs::read(file).unwrap())
            .unwrap()
            .at(lon, lat, year, "en", local)
            .jurisdictions
            .join(" · ")
    }

    #[test]
    fn localized_occupation_remains_separate_from_the_country() {
        let line = |lon, lat, lang| {
            area(lon, lat)
                .unwrap()
                .jurisdictions(lon, lat, 2026., false, lang)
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
            (lh, date(1951, 5, 22), "Tibet"),
            (lh, date(1951, 5, 23), "Tibet · Chinese occupation"),
            ((88.88, 29.27), 2026., "Tibet · Chinese occupation"),
            (tw, 1929., "Taiwan · Japanese rule"),
            (tw, date(1945, 10, 24), "Taiwan · Japanese rule"),
            (tw, date(1945, 10, 25), "Taiwan"),
            (tw, 2026., "Taiwan"),
            ((118.32, 24.43), 2026., "Taiwan"),
            ((119.94, 26.16), 2026., "Taiwan"),
            ((116.4, 39.9), 2026., "China"),
            ((121.47, 31.23), 2026., "China"),
            ((75.98, 39.47), 2026., "China"),
            ((118.08, 24.48), 2026., "China"),
            ((110.3, 20.03), date(1949, 12, 1), "Republic of China"),
        ] {
            assert_eq!(at(point, year, false), expected, "{point:?} {year}");
        }
        // At the city centre "Shanghai" already appears on the place line.
        assert_eq!(at((121.47, 31.23), 2026., true), "China");
        assert_eq!(at((121.32, 31.18), 2026., true), "Shanghai · China");
        assert!(super::super::political::has_regional_history(
            88.88, 29.27, 750.
        ));
        assert!(!at((118.32, 24.43), 1929., true).contains("Japanese rule"));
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
                at(point, 2026., true),
                format!("{local} · {status}"),
                "{point:?}"
            );
            assert_eq!(
                at(point, 2026., false),
                format!("Kashmir · {status}"),
                "{point:?}"
            );
            assert!(!at(point, 1929., true).contains("occupation"));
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
                !at(point, start - 1. / 365., false).contains("occupation"),
                "{point:?}"
            );
            assert_eq!(at(point, start, false), format!("Kashmir · {status}"));
        }
        assert_eq!(at((74.8, 34.08), 1526., true), "Kashmir Sultanate");
        assert_eq!(at((74.8, 34.08), 1776., true), "Kashmir · Afghan rule");
        assert_eq!(at((77.58, 34.16), 1776., true), "Kingdom of Ladakh");
        assert!(at((74.8, 34.08), 1947., true).contains("Princely State"));
        assert!(!at((79., 35.1), 1961., true).contains("occupation"));
        assert!(!at((76.5, 36.15), 1963., true).contains("occupation"));
        assert!(!at((73.05, 33.69), 2026., true).contains("Kashmir"));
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
            assert_eq!(at(point, start - 1. / 365., false), "Ukraine", "{point:?}");
            assert_eq!(at(point, start, false), occupied, "{point:?}");
            assert_eq!(at(point, 2026., false), occupied, "{point:?}");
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
            at(crimea, 2026., true),
            "Crimea · Ukraine · Russian occupation"
        );
        assert_eq!(
            at((33.52, 44.59), 2026., true),
            "Sevastopol · Ukraine · Russian occupation"
        );
        for point in [
            (30.52, 50.45),
            (35.14, 47.84),
            (36.23, 49.98),
            (37.58, 48.73),
            (32.62, 46.63),
        ] {
            assert_eq!(at(point, 2026., true), "Ukraine", "{point:?}");
        }
        assert!(at((30.52, 50.45), 1985., true).contains("Soviet Union"));
        assert_eq!(at((30.52, 50.45), date(1991, 8, 24), true), "Ukraine");
        assert!(!at((39.72, 47.23), 2026., true).contains("Ukraine"));
    }
}
