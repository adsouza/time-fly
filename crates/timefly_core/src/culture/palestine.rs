//! Time Fly's caption choices for Palestine. See data/culture/political/README.md
//! for sources, date conventions and the scope of these display-only corrections.

use super::political::{Ring, within};
use crate::deep_time::YearCe;
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
struct Footprints {
    mandate: Vec<Ring>,
    gaza: Vec<Ring>,
    west_bank: Vec<Ring>,
    east_jerusalem: Vec<Ring>,
}

static OUTLINES: LazyLock<Footprints> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/political/palestine.json"
    ))
    .expect("the shipped Palestine caption outlines")
});

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Area {
    Gaza,
    WestBank,
    EastJerusalem,
    RestOfMandate,
}

// The mandate outline scopes the regional history. It is not a reconstruction
// of any ancient border. Keep the precise local outlines on both sides of 1967.
pub(super) fn area(lon: f64, lat: f64) -> Option<Area> {
    if !(34.2..=35.7).contains(&lon) || !(29.4..=33.3).contains(&lat) {
        return None;
    }
    let p = &*OUTLINES;
    if within(&p.gaza, lon, lat) {
        Some(Area::Gaza)
    } else if within(&p.east_jerusalem, lon, lat) {
        Some(Area::EastJerusalem)
    } else if within(&p.west_bank, lon, lat) {
        Some(Area::WestBank)
    } else if within(&p.mandate, lon, lat) {
        Some(Area::RestOfMandate)
    } else {
        None
    }
}

const MAY_14_1948: YearCe = YearCe(1948. + 134. / 366.);
const SEP_22_1948: YearCe = YearCe(1948. + 265. / 366.);
const NOV_3_1956: YearCe = YearCe(1956. + 307. / 366.);
const MAR_7_1957: YearCe = YearCe(1957. + 65. / 365.);
const JUN_6_1967: YearCe = YearCe(1967. + 156. / 365.);
const JUN_7_1967: YearCe = YearCe(1967. + 157. / 365.);
const JUN_10_1967: YearCe = YearCe(1967. + 160. / 365.);

fn localized(lang: &str, [en, ar, he]: [&'static str; 3]) -> &'static str {
    let base = lang.split('-').next().unwrap_or_default();
    if base.eq_ignore_ascii_case("ar") {
        ar
    } else if base.eq_ignore_ascii_case("he") {
        he
    } else {
        en
    }
}

impl Area {
    /// Only the modern country entry receives the editorial name. Districts,
    /// settlement names and the ancient kingdom retain their own wording.
    pub(super) fn country(self, year: YearCe, lang: &str) -> Option<&'static str> {
        (self == Self::RestOfMandate && year >= MAY_14_1948).then(|| {
            localized(
                lang,
                ["Occupied Palestine", "فلسطين المحتلة", "פלסטין הכבושה"],
            )
        })
    }

    /// Egypt held Gaza by force from its May 1948 invasion to June 1967,
    /// apart from Israel's months there in 1956–57.
    fn egyptian(self, year: YearCe) -> bool {
        self == Self::Gaza && (year < NOV_3_1956 || (MAR_7_1957..JUN_6_1967).contains(&year))
    }

    fn administration(self, year: YearCe, lang: &str) -> &'static str {
        let label = match self {
            _ if self.egyptian(year) => ["Egyptian occupation", "الاحتلال المصري", "כיבוש מצרי"],
            Self::EastJerusalem if year < JUN_7_1967 => {
                ["Jordanian administration", "الإدارة الأردنية", "ממשל ירדני"]
            }
            Self::WestBank if year < JUN_10_1967 => {
                ["Jordanian administration", "الإدارة الأردنية", "ממשל ירדני"]
            }
            _ => ["Israeli occupation", "الاحتلال الإسرائيلي", "כיבוש ישראלי"],
        };
        localized(lang, label)
    }

    /// Replace only the jurisdiction line. Place names and globe linework stay independent.
    pub(super) fn jurisdictions(
        self,
        year: YearCe,
        lang: &str,
        local: bool,
        gap: bool,
        kingdom: bool,
    ) -> Option<Vec<String>> {
        if year < MAY_14_1948 {
            return historical(year, gap, kingdom)
                .map(|s| s.split(" · ").map(str::to_owned).collect());
        }
        let division = match self {
            Self::Gaza => ["Gaza Strip", "قطاع غزة", "רצועת עזה"],
            Self::WestBank => ["West Bank", "الضفة الغربية", "הגדה המערבית"],
            Self::EastJerusalem => ["East Jerusalem", "القدس الشرقية", "מזרח ירושלים"],
            Self::RestOfMandate => return None,
        };
        let mut labels = Vec::new();
        if local {
            labels.push(localized(lang, division).to_owned());
        }
        // The All-Palestine Government's own name stands for Palestine
        // while it sat in Gaza under the Egyptians.
        if self == Self::Gaza && (SEP_22_1948..NOV_3_1956).contains(&year) {
            labels.push(
                localized(
                    lang,
                    [
                        "All-Palestine Government",
                        "حكومة عموم فلسطين",
                        "ממשלת כל פלסטין",
                    ],
                )
                .to_owned(),
            );
        } else {
            labels.push(localized(lang, ["Palestine", "فلسطين", "פלסטין"]).to_owned());
        }
        labels.push(self.administration(year, lang).to_owned());
        Some(labels)
    }
}

// Use regional periods where the survey has a gap or simultaneous, incompatible
// empire outlines. Retain the more specific province and dynasty names elsewhere.
fn historical(year: YearCe, gap: bool, kingdom: bool) -> Option<&'static str> {
    const FALL_OF_JERUSALEM: f64 = 1187. + 274. / 365.;
    const FALL_OF_ACRE: f64 = 1291. + 137. / 365.;
    const CIVIL_ADMINISTRATION: f64 = 1920. + 182. / 366.;
    const MANDATE_IN_FORCE: f64 = 1923. + 271. / 365.;
    let label = match year.0 {
        -538.0..-331.0 if gap => "Achaemenid Empire",
        -331.0..-139.0 if gap => "Palestine · Hellenistic period",
        -139.0..-62.0 if gap => "Hasmonean Kingdom",
        -62.0..6.0 if gap => "Palestine · Roman period",
        632.0..637.0 => "Palestine · Early Islamic conquests",
        868.0..878.0 => "Abbasid Caliphate",
        970.0..983.0 | 1037.0..1071.0 => "Fatimid Caliphate",
        1071.0..1099.0 => "Palestine · Seljuk and Fatimid period",
        1099.0..FALL_OF_JERUSALEM if kingdom => "Kingdom of Jerusalem",
        1099.0..FALL_OF_JERUSALEM => "Palestine · Crusader period",
        FALL_OF_JERUSALEM..1250.0 => "Palestine · Ayyubid and Crusader period",
        1250.0..FALL_OF_ACRE => "Palestine · Mamluk and Crusader period",
        1517.0..1917.0 if gap => "Ottoman Empire",
        1917.0..1919.0 => "Palestine · Ottoman–British transition",
        1919.0..CIVIL_ADMINISTRATION => "Palestine · British military administration",
        CIVIL_ADMINISTRATION..MANDATE_IN_FORCE => "Palestine · British civil administration",
        _ => return None,
    };
    Some(label)
}

/// Regional arrivals fill gaps between Levant entries and prevent a single
/// city or coastal culture from labelling the entire hinterland.
pub(super) fn arrival(lon: f64, lat: f64, year: YearCe) -> Option<&'static str> {
    let region = area(lon, lat)?;
    // Describe the vicinity of the ancient sites without projecting one
    // kingdom's borders over every community in the southern Levant.
    let near = |x: f64, y: f64| ((lon - x) * 0.85).hypot(lat - y) < 0.10;
    let period = match year.0.floor() as i32 {
        // Astronomical years: 1 BCE is zero.
        -8999..=-3800 if near(35.444, 31.871) => return None, // Jericho's own entry
        -9499..=-4500 => "Neolithic · Southern Levant",
        -4499..=-3800 => "Chalcolithic · Southern Levant",
        -1199..=-586 if region == Area::Gaza => "Philistines · Southern coastal plain",
        -899..=-722 if near(35.19, 32.28) => "Kingdom of Israel · Samaria",
        -899..=-586 if near(35.23, 31.78) => "Kingdom of Judah · Jerusalem",
        -1199..=-586 => "Iron Age · Southern Levant",
        -585..=-539 => "Babylonian period · Southern Levant",
        -538..=-332 => "Persian period · Southern Levant",
        -331..=-63 => "Hellenistic period · Palestine",
        -62..=323 => "Roman period · Palestine",
        324..=637 => "Byzantine period · Palestine",
        638..=969 => "Early Islamic period · Palestine",
        1918..=1947 => "British rule · Palestine",
        1948.. => match region {
            Area::Gaza => "Palestinian communities · Gaza Strip",
            Area::WestBank => "Palestinian communities · West Bank",
            Area::EastJerusalem => "Palestinian communities · East Jerusalem",
            Area::RestOfMandate => "Modern era · Occupied Palestine",
        },
        _ => return None,
    };
    Some(period)
}

#[cfg(test)]
mod tests {
    use super::historical;
    use crate::deep_time::YearCe;

    #[test]
    fn historical_periods_follow_the_dated_rows() {
        let cases: [(f64, bool, bool, Option<&str>); 20] = [
            (-400.0, true, false, Some("Achaemenid Empire")),
            (-400.0, false, false, None),
            (-200.0, true, false, Some("Palestine · Hellenistic period")),
            (-10.0, true, false, Some("Palestine · Roman period")),
            (
                634.0,
                false,
                false,
                Some("Palestine · Early Islamic conquests"),
            ),
            (870.0, false, false, Some("Abbasid Caliphate")),
            (975.0, false, false, Some("Fatimid Caliphate")),
            (1050.0, false, false, Some("Fatimid Caliphate")),
            (
                1080.0,
                false,
                false,
                Some("Palestine · Seljuk and Fatimid period"),
            ),
            (1150.0, false, true, Some("Kingdom of Jerusalem")),
            (1150.0, false, false, Some("Palestine · Crusader period")),
            (
                1188.0,
                false,
                true,
                Some("Palestine · Ayyubid and Crusader period"),
            ),
            (
                1260.0,
                false,
                false,
                Some("Palestine · Mamluk and Crusader period"),
            ),
            (1300.0, false, false, None),
            (1600.0, true, false, Some("Ottoman Empire")),
            (1600.0, false, false, None),
            (
                1918.0,
                false,
                false,
                Some("Palestine · Ottoman–British transition"),
            ),
            (
                1920.0,
                false,
                false,
                Some("Palestine · British military administration"),
            ),
            (
                1922.0,
                false,
                false,
                Some("Palestine · British civil administration"),
            ),
            (1924.0, false, false, None),
        ];
        for (year, gap, kingdom, label) in cases {
            assert_eq!(
                historical(YearCe(year), gap, kingdom),
                label,
                "{year} gap {gap} kingdom {kingdom}"
            );
        }
    }
}
