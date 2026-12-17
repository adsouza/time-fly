//! Survey fixes in Asia, found by the occupation survey of 17 December 2026:
//! states for lines the survey leaves blank (Konbaung Burma, Mrauk-U, Ahom
//! Assam, the Lao kingdoms, Nepal, Kandy, Kotte, Jaffna, Aceh, the Yemeni imams and
//! present-day Mongolia), names the survey gives too late or too widely
//! (the State of Vietnam under the French, Hyderabad after its annexation,
//! Netherlands New Guinea, Aceh before the Dutch), and the Ming
//! claim the survey draws south of the Himalaya. Dates and sources in
//! data/culture/political/README.md.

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
];

/// A survey name that holds too long or reaches too far: the name, what it
/// reads instead, where, and from when until when.
type Renamed = (&'static str, &'static str, [f64; 4], f64, f64);

const ALL: [f64; 4] = [-180., -90., 180., 90.];
/// Western New Guinea.
const NEW_GUINEA: [f64; 4] = [130.9, -9.2, 141.1, 0.5];
/// Aceh.
const ACEH: [f64; 4] = [94.9, 2.2, 98.3, 6.1];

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
];

/// South of the Himalaya, where the survey's Great Ming reaches but the
/// Ming never ruled: Nepal, Sikkim, Bhutan, Assam and its hills.
const NOT_MING: &[[f64; 4]] = &[[80., 26.3, 88.2, 30.5], [88., 24., 96.2, 28.3]];

pub(super) fn fill(labels: Vec<String>, (lon, lat, year): (f64, f64, f64)) -> Vec<String> {
    let labels: Vec<String> = labels
        .into_iter()
        .filter(|l| l != "Great Ming" || !NOT_MING.iter().any(|b| within(*b, lon, lat)))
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

fn renamed(label: String, (lon, lat, year): (f64, f64, f64)) -> String {
    RENAMED
        .iter()
        .find(|(from, _, area, start, end)| {
            *from == label && *start <= year && year < *end && within(*area, lon, lat)
        })
        .map_or(label, |(_, to, ..)| (*to).to_owned())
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
