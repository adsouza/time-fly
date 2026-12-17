//! Survey fixes in Asia, found by the occupation survey of 17 December 2026:
//! states for lines the survey leaves blank (Konbaung Burma, Mrauk-U, Ahom
//! Assam, the Lao kingdoms, Nepal, Kandy, Kotte, Jaffna, Aceh, the Yemeni imams,
//! Abkhazia, Imereti, Kokand and present-day Mongolia), names the survey gives too
//! late or too widely (the State of Vietnam under the French, Hyderabad after
//! its annexation, Netherlands New Guinea, Aceh before the Dutch, Bahrain's
//! sheikhs, Kokand's Pishpek, Israel in Lebanon), claims it draws where they
//! never ruled (the Ming south of the Himalaya, the Qing on the Kazakh and
//! Kyrgyz steppe after Russia took it, the Ottomans in Bahrain), and the
//! peoples' own names under Russian and Soviet rule in the Caucasus and
//! Central Asia. Dates and sources in data/culture/political/README.md.

mod outlines;

use super::empires::inside;
use super::territories::date;
use outlines::*;

/// The state a blank line names, where, and from when until when.
type Blank = (&'static str, &'static [&'static [[f64; 2]]], f64, f64);

/// In order: the first that covers the point and year names it.
const BLANKS: &[Blank] = &[
    // Mrauk-U fell to the Konbaung army on 2 January 1785.
    ("Kingdom of Mrauk-U", &[ARAKAN], 1429., date(1785, 1, 2)),
    // From Alaungpaya's founding to Thibaw's surrender at Mandalay.
    (
        "Konbaung Kingdom",
        &[MYANMAR],
        date(1752, 2, 29),
        date(1885, 11, 29),
    ),
    // The three Lao kingdoms after Lan Xang split, until Siam took
    // Vientiane in 1779 and made all three its vassals.
    (
        "Kingdom of Luang Phrabang",
        &[LUANG_PHRABANG],
        1707.,
        date(1779, 6, 1),
    ),
    (
        "Kingdom of Vientiane",
        &[VIENTIANE],
        1707.,
        date(1779, 6, 1),
    ),
    (
        "Kingdom of Champasak",
        &[CHAMPASAK],
        1713.,
        date(1779, 6, 1),
    ),
    // The Ahom kingdom until the Treaty of Yandabo.
    ("Ahom Kingdom", &[ASSAM], 1228., date(1826, 2, 24)),
    // Prithvi Narayan Shah took Kathmandu on 25 September 1768.
    (
        "Kingdom of Nepal",
        &[NEPAL],
        date(1768, 9, 25),
        f64::INFINITY,
    ),
    // The 1992 constitution renamed the Mongolian People's Republic.
    ("Mongolia", &[MONGOLIA], date(1992, 2, 12), f64::INFINITY),
    // Kandy until the Kandyan Convention, Kotte until Dharmapala left it
    // to the Portuguese crown, Jaffna until the Portuguese took it.
    ("Kingdom of Kandy", &[KANDY], 1469., date(1815, 3, 2)),
    ("Kingdom of Kotte", &[KOTTE], 1412., date(1597, 5, 27)),
    ("Jaffna Kingdom", &[JAFFNA_0, JAFFNA_1], 1350., 1619.),
    // Aceh until its sultan surrendered to the Dutch.
    (
        "Sultanate of Aceh",
        &[ACEH_0, ACEH_1, ACEH_2],
        1496.,
        date(1903, 1, 10),
    ),
    // The Qasimid imams from the first Ottoman withdrawal to the second
    // conquest of Sana'a; the Mutawakkilite kingdom from the Ottoman
    // withdrawal after Mudros to the 1962 revolution.
    ("Imamate of Yemen", &[NORTH_YEMEN], 1635., date(1872, 4, 1)),
    (
        "Kingdom of Yemen",
        &[NORTH_YEMEN],
        date(1918, 11, 1),
        date(1962, 9, 26),
    ),
    // Abkhazia's princes under Russian protection until Russia abolished
    // the principality; Kokand's Tashkent and Syr Darya towns until the
    // fall of Tashkent.
    (
        "Principality of Abkhazia",
        &[ABKHAZIA],
        date(1810, 2, 17),
        1864.,
    ),
    ("Khanate of Kokand", &[KOKAND], 1809., date(1865, 6, 29)),
    // Imereti from the split of Georgia until Russia deposed Solomon II.
    ("Kingdom of Imereti", &[IMERETI], 1490., date(1810, 2, 20)),
];

/// A survey name that holds too long or reaches too far: the name, what it
/// reads instead, where, and from when until when.
type Renamed = (&'static str, &'static str, [f64; 4], f64, f64);

const ALL: [f64; 4] = [-180., -90., 180., 90.];
/// Western New Guinea.
const NEW_GUINEA: [f64; 4] = [130.9, -9.2, 141.1, 0.5];
/// Aceh.
const ACEH: [f64; 4] = [94.9, 2.2, 98.3, 6.1];
/// Bahrain's islands.
const BAHRAIN: [f64; 4] = [50.3, 25.5, 50.9, 26.4];
/// The Chüy valley round Pishpek (Bishkek).
const CHUY: [f64; 4] = [73., 42.2, 76.5, 43.3];

/// India annexed Hyderabad on 18 September 1948 and became a republic on
/// 26 January 1950; the survey keeps the princely state through 1950. The
/// survey reads all of Vietnam as the Democratic Republic from 1945, but
/// from the Élysée Accords to Geneva the French held the cities and the
/// south as the State of Vietnam. The Netherlands kept western New Guinea
/// after Indonesia's independence, and the survey draws Aceh in the Dutch
/// East Indies before the Dutch took Banda Aceh in 1874.
const RENAMED: &[Renamed] = &[
    (
        "Princely State of Hyderabad",
        "Dominion of India",
        ALL,
        date(1948, 9, 18),
        date(1950, 1, 26),
    ),
    (
        "Princely State of Hyderabad",
        "India",
        ALL,
        date(1950, 1, 26),
        f64::INFINITY,
    ),
    (
        "North Vietnam",
        "State of Vietnam",
        ALL,
        date(1949, 6, 14),
        date(1954, 7, 21),
    ),
    (
        "Kingdom of the Netherlands",
        "Netherlands New Guinea",
        NEW_GUINEA,
        date(1949, 12, 27),
        date(1962, 10, 1),
    ),
    (
        "Dutch East Indies",
        "Sultanate of Aceh",
        ACEH,
        1496.,
        date(1874, 1, 24),
    ),
    // Persia took Bahrain from the Portuguese in 1602 and the Al Khalifa
    // took it from Persia's governor in 1783; the Ottomans never held it. Kokand built Pishpek in 1825 and held the
    // Chüy valley until Russia took the fort in 1862.
    (
        "Ottoman Empire",
        "Persia",
        BAHRAIN,
        1602.,
        date(1783, 7, 28),
    ),
    (
        "Ottoman Empire",
        "Sheikhdom of Bahrain",
        BAHRAIN,
        date(1783, 7, 28),
        f64::INFINITY,
    ),
    ("Qing", "Khanate of Kokand", CHUY, 1825., 1862.),
];

/// The survey draws Israel over all of Lebanon from the 1982 invasion until
/// the withdrawal of May 2000; after 1985 Israel held only the south.
const ISRAEL_IN_LEBANON: (f64, f64) = (date(1982, 6, 6), date(2000, 5, 24));

/// A claim the survey draws where the claimant did not rule: the name,
/// where, and from when until when.
type Dropped = (&'static str, [f64; 4], f64, f64);

/// The Ming south of the Himalaya (Nepal, Sikkim, Bhutan, Assam and its
/// hills); the Qing on the steppe Russia took (Semirechye from 1848,
/// Issyk-Kul from 1855, the Chüy valley from 1862); and the Ottomans in
/// Bahrain before the Persians.
const DROPPED: &[Dropped] = &[
    ("Great Ming", [80., 26.3, 88.2, 30.5], 1368., 1644.),
    ("Great Ming", [88., 24., 96.2, 28.3], 1368., 1644.),
    ("Qing", [74., 42.9, 80.2, 46.5], 1848., f64::INFINITY),
    ("Qing", [76.5, 41.9, 79.6, 43.3], 1855., f64::INFINITY),
    ("Qing", CHUY, 1862., f64::INFINITY),
    ("Ottoman Empire", BAHRAIN, 1500., 1602.),
];

pub(super) fn fill(labels: Vec<String>, (lon, lat, year): (f64, f64, f64)) -> Vec<String> {
    let labels: Vec<String> = labels
        .into_iter()
        .filter(|l| !dropped(l, (lon, lat, year)))
        .map(|l| renamed(l, (lon, lat, year)))
        .collect();
    if !labels.is_empty() {
        return labels;
    }
    BLANKS
        .iter()
        .find(|(_, outlines, from, until)| {
            *from <= year && year < *until && outlines.iter().any(|o| inside(o, lon, lat))
        })
        .map(|(name, ..)| vec![(*name).to_owned()])
        .unwrap_or_default()
}

fn within([w, s, e, n]: [f64; 4], lon: f64, lat: f64) -> bool {
    w <= lon && lon <= e && s <= lat && lat <= n
}

fn dropped(label: &str, (lon, lat, year): (f64, f64, f64)) -> bool {
    DROPPED.iter().any(|(name, area, from, until)| {
        *name == label && *from <= year && year < *until && within(*area, lon, lat)
    })
}

fn renamed(label: String, (lon, lat, year): (f64, f64, f64)) -> String {
    let (start, end) = ISRAEL_IN_LEBANON;
    if label == "Israel" && start <= year && year < end && inside(LEBANON, lon, lat) {
        return "Lebanon".to_owned();
    }
    RENAMED
        .iter()
        .find(|(from, _, area, start, end)| {
            *from == label && *start <= year && year < *end && within(*area, lon, lat)
        })
        .map_or(label, |(_, to, ..)| (*to).to_owned())
}

/// A land the survey's present-day country does not tell apart, held
/// against its people: the colony-table name (also the name it reads by),
/// its outlines, and the survey's names for the holding state, which the
/// occupation replaces there.
type Region = (
    &'static str,
    &'static [&'static [[f64; 2]]],
    &'static [&'static str],
);

const CHINA: &[&str] = &["China", "People's Republic of China", "Republic of China"];
const BURMA: &[&str] = &["Burma", "Union of Burma", "Myanmar"];
const INDIA: &[&str] = &["Dominion of India", "India"];
const TURKEY: &[&str] = &["Ottoman Empire", "Turkey", "Türkiye"];
const PERSIA: &[&str] = &["Persia", "Iran"];
const IRAQ: &[&str] = &[
    "Ottoman Empire",
    "Hashemite Kingdom of Iraq",
    "Kingdom of Iraq",
    "Republic of Iraq",
    "Iraq",
];
const PAKISTAN: &[&str] = &["Dominion of Pakistan", "Pakistan"];

const REGIONS: &[Region] = &[
    ("East Turkestan", &[EAST_TURKESTAN], CHINA),
    ("Southern Mongolia", &[SOUTHERN_MONGOLIA], CHINA),
    ("Amdo", &[AMDO], CHINA),
    ("Kham", &[KHAM], CHINA),
    (
        "West Papua",
        &[
            WEST_PAPUA_0,
            WEST_PAPUA_1,
            WEST_PAPUA_2,
            WEST_PAPUA_3,
            WEST_PAPUA_4,
            WEST_PAPUA_5,
            WEST_PAPUA_6,
        ],
        &["Indonesia"],
    ),
    ("Patani", &[PATANI], &["Siam", "Thailand"]),
    ("Panduranga", &[PANDURANGA], &["Đại Nam", "Vietnam"]),
    ("Arakan", &[ARAKAN], BURMA),
    ("Karen State", &[KAREN], BURMA),
    ("Manipur", &[MANIPUR], INDIA),
    ("Naga Hills", &[NAGA_HILLS], INDIA),
    ("Northern Kurdistan", &[NORTHERN_KURDISTAN], TURKEY),
    ("Western Armenia", &[WESTERN_ARMENIA, KARS], TURKEY),
    ("Eastern Kurdistan", &[EASTERN_KURDISTAN], PERSIA),
    ("Iraqi Kurdistan", &[IRAQI_KURDISTAN], IRAQ),
    ("Balochistan", &[BALOCHISTAN], PAKISTAN),
    ("Western Baluchestan", &[WESTERN_BALUCHESTAN], PERSIA),
    ("Khuzestan", &[KHUZESTAN], PERSIA),
];

/// The colony-table name for a held land the survey's country does not
/// tell apart.
pub(super) fn region(lon: f64, lat: f64) -> Option<&'static str> {
    REGIONS
        .iter()
        .find(|(_, outlines, _)| outlines.iter().any(|o| inside(o, lon, lat)))
        .map(|(name, ..)| *name)
}

/// Whether a label names the state holding one of those lands, which its
/// occupation line replaces.
pub(super) fn holder(country: &str, label: &str) -> bool {
    REGIONS
        .iter()
        .any(|(name, _, states)| *name == country && states.contains(&label))
}

/// The name a land Russia and then the Soviet Union held reads under the
/// occupation, when the survey names only the Russian or Soviet state:
/// the Caucasus Viceroyalty, the Kazakh and Kyrgyz lands, then each
/// people's republic by its name of the day. Vientiane under Siam, and
/// Bahrain under the Portuguese.
pub(super) fn own_name(country: &str, year: f64) -> Option<&'static str> {
    let names: &[(f64, &'static str)] = match country {
        "Georgia" => &[
            (1844., "Caucasus Viceroyalty"),
            (1883., ""),
            (date(1936, 12, 5), "Georgian SSR"),
            (date(1990, 11, 14), "Republic of Georgia"),
        ],
        "Armenia" => &[
            (1844., "Caucasus Viceroyalty"),
            (1883., ""),
            (date(1936, 12, 5), "Armenian SSR"),
            (date(1990, 8, 23), "Republic of Armenia"),
        ],
        "Azerbaijan" => &[
            (1844., "Caucasus Viceroyalty"),
            (1883., ""),
            (date(1936, 12, 5), "Azerbaijan SSR"),
        ],
        "Kazakhstan" => &[
            (0., "Kazakh lands"),
            (date(1920, 8, 26), "Kirghiz ASSR"),
            (date(1925, 4, 19), "Kazak ASSR"),
            (date(1936, 12, 5), "Kazakh SSR"),
        ],
        "Uzbekistan" => &[(0., ""), (date(1924, 10, 27), "Uzbek SSR")],
        "Turkmenistan" => &[(0., ""), (date(1924, 10, 27), "Turkmen SSR")],
        "Kyrgyzstan" => &[
            (0., "Kyrgyz lands"),
            (date(1924, 10, 14), "Kara-Kirghiz AO"),
            (date(1926, 2, 1), "Kirghiz ASSR"),
            (date(1936, 12, 5), "Kirghiz SSR"),
            (date(1990, 12, 15), "Republic of Kyrgyzstan"),
        ],
        "Tajikistan" => &[
            (0., ""),
            (date(1924, 10, 14), "Tajik ASSR"),
            (date(1929, 10, 16), "Tajik SSR"),
        ],
        "Laos" => &[(1828., "Vientiane"), (date(1893, 10, 3), "")],
        "Bahrain" => &[(0., "Bahrain")],
        _ => {
            return REGIONS
                .iter()
                .find(|(name, ..)| *name == country)
                .map(|(name, ..)| *name);
        }
    };
    names
        .iter()
        .rev()
        .find(|(from, _)| *from <= year)
        .map(|(_, name)| *name)
        .filter(|name| !name.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(labels: &[&str], lon: f64, lat: f64, year: f64) -> String {
        let labels = labels.iter().map(|l| (*l).to_owned()).collect();
        fill(labels, (lon, lat, year)).join(" · ")
    }

    #[test]
    fn blank_lines_name_the_asian_state_of_the_day() {
        assert_eq!(
            line(&[], 96.08, 21.97, 1776.),
            "Konbaung Kingdom",
            "Mandalay"
        );
        assert_eq!(line(&[], 96.08, 21.97, 1929.), "");
        assert_eq!(line(&[], 93.19, 20.59, 1776.), "Kingdom of Mrauk-U");
        assert_eq!(
            line(&[], 92.9, 20.15, 1776.),
            "Kingdom of Mrauk-U",
            "Sittwe"
        );
        assert_eq!(line(&[], 91.74, 26.14, 1776.), "Ahom Kingdom", "Guwahati");
        assert_eq!(line(&[], 102.63, 17.97, 1776.), "Kingdom of Vientiane");
        assert_eq!(line(&[], 102.13, 19.89, 1776.), "Kingdom of Luang Phrabang");
        assert_eq!(
            line(&[], 105.78, 15.12, 1776.),
            "Kingdom of Champasak",
            "Pakse"
        );
        assert_eq!(
            line(&[], 85.32, 27.7, 1776.),
            "Kingdom of Nepal",
            "Kathmandu"
        );
        assert_eq!(line(&[], 106.92, 47.92, 2026.), "Mongolia", "Ulaanbaatar");
        assert_eq!(line(&[], 80.63, 7.29, 1776.), "Kingdom of Kandy");
        assert_eq!(line(&[], 79.86, 6.93, 1526.), "Kingdom of Kotte", "Colombo");
        assert_eq!(line(&[], 80.02, 9.66, 1526.), "Jaffna Kingdom");
        assert_eq!(
            line(&[], 95.32, 5.55, 1857.),
            "Sultanate of Aceh",
            "Banda Aceh"
        );
        assert_eq!(line(&[], 44.2, 15.35, 1857.), "Imamate of Yemen", "Sana'a");
        assert_eq!(line(&[], 44.2, 15.35, 1929.), "Kingdom of Yemen");
        assert_eq!(line(&[], 45.04, 12.79, 1929.), "", "Aden was British");
    }

    #[test]
    fn late_survey_names_read_the_state_of_the_day() {
        let hyderabad = (78.47, 17.38);
        let named = |year| {
            line(
                &["Princely State of Hyderabad"],
                hyderabad.0,
                hyderabad.1,
                year,
            )
        };
        assert_eq!(named(1776.), "Princely State of Hyderabad");
        assert_eq!(named(1950.), "Dominion of India");
        assert_eq!(named(1951.), "India");
        assert_eq!(
            line(&["North Vietnam"], 106.7, 10.78, 1950.),
            "State of Vietnam",
            "Saigon"
        );
        assert_eq!(
            line(&["North Vietnam"], 105.85, 21.03, 1960.),
            "North Vietnam"
        );
        assert_eq!(
            line(&["Kingdom of the Netherlands"], 140.72, -2.53, 1950.),
            "Netherlands New Guinea",
            "Hollandia"
        );
        assert_eq!(
            line(&["Kingdom of the Netherlands"], 4.9, 52.37, 1950.),
            "Kingdom of the Netherlands",
            "Amsterdam"
        );
        assert_eq!(
            line(&["Dutch East Indies"], 95.32, 5.55, 1857.),
            "Sultanate of Aceh"
        );
        assert_eq!(
            line(&["Dutch East Indies"], 95.32, 5.55, 1880.),
            "Dutch East Indies"
        );
    }

    #[test]
    fn the_ming_stop_at_the_himalaya() {
        assert_eq!(line(&["Great Ming"], 85.32, 27.7, 1526.), "", "Kathmandu");
        assert_eq!(line(&["Great Ming"], 89.64, 27.47, 1526.), "", "Thimphu");
        assert_eq!(line(&["Great Ming"], 91.88, 25.57, 1526.), "", "Shillong");
        assert_eq!(
            line(&["Great Ming"], 116.4, 39.9, 1526.),
            "Great Ming",
            "Beijing"
        );
        assert_eq!(
            line(&["Great Ming"], 97.4, 25.38, 1526.),
            "Great Ming",
            "Myitkyina"
        );
    }
}
