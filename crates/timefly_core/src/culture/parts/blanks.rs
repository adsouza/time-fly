//! Names for lines the survey leaves blank: in eastern Europe the
//! partitioned Commonwealth, the Baltic governorates, Crimea, and Poland
//! and Belarus in the 20th century; in the Alps Tyrol and Trent. A name
//! fills only an empty line; the occupation rules then read it like any
//! survey line.

use super::super::empires::inside;
use super::super::territories::date;
use super::outlines::*;
use crate::deep_time::YearCe;

/// The state a blank line names, where, and from when until when.
type Blank = (&'static str, &'static [&'static [[f64; 2]]], YearCe, YearCe);

/// The Union of Lublin made the Polish–Lithuanian Commonwealth.
const LUBLIN: YearCe = date(1569, 7, 1);
/// The third partition ended it.
const THIRD_PARTITION: YearCe = date(1795, 10, 24);
/// The first partition.
const FIRST_PARTITION: YearCe = date(1772, 8, 5);
/// The Congress of Vienna's final act made the Kingdom of Poland.
const VIENNA: YearCe = date(1815, 6, 9);
/// Poland's independence.
const INDEPENDENCE: YearCe = date(1918, 11, 11);
/// Germany's surrender.
const SURRENDER: YearCe = date(1945, 5, 8);
/// The Bolshevik revolution ended the governorates.
const OCTOBER: YearCe = date(1917, 11, 7);
/// The Russian governorates of 1783 replaced Reval's and Riga's.
const VICEROYALTIES: YearCe = date(1783, 7, 3);

/// In order: the first that covers the point and year names it.
const BLANKS: &[Blank] = &[
    ("Taurida Governorate", &[CRIMEA], date(1802, 10, 8), OCTOBER),
    (
        "Polish–Lithuanian Commonwealth",
        &[KRAKOW, GDANSK],
        LUBLIN,
        THIRD_PARTITION,
    ),
    (
        "Kingdom of Prussia",
        &[POMERELIA],
        FIRST_PARTITION,
        date(1807, 7, 9),
    ),
    (
        "Kingdom of Galicia and Lodomeria",
        &[GALICIA, EAST_GALICIA],
        FIRST_PARTITION,
        date(1918, 11, 1),
    ),
    ("Kingdom of Poland", &[EAST_GALICIA], YearCe(1387.), LUBLIN),
    (
        "Kingdom of Poland",
        &[CONGRESS_POLAND],
        VIENNA,
        date(1915, 8, 5),
    ),
    ("Volhynian Governorate", &[VOLHYNIA], YearCe(1797.), OCTOBER),
    (
        "Vilna Governorate",
        &[VILNA],
        THIRD_PARTITION,
        date(1915, 9, 19),
    ),
    (
        "Russian Empire",
        &[LATGALE],
        FIRST_PARTITION,
        date(1802, 2, 27),
    ),
    (
        "Vitebsk Governorate",
        &[LATGALE],
        date(1802, 2, 27),
        OCTOBER,
    ),
    (
        "Reval Governorate",
        &[REVAL_0, REVAL_1, REVAL_2],
        date(1719, 5, 29),
        VICEROYALTIES,
    ),
    (
        "Riga Governorate",
        &[
            LIVONIA_LV,
            LIVONIA_EE_0,
            LIVONIA_EE_1,
            LIVONIA_EE_2,
            LIVONIA_EE_3,
        ],
        date(1713, 12, 29),
        VICEROYALTIES,
    ),
    (
        "Duchy of Courland and Semigallia",
        &[COURLAND],
        date(1561, 11, 28),
        date(1795, 3, 28),
    ),
    (
        "Polish–Lithuanian Commonwealth",
        &[
            CONGRESS_POLAND,
            GREATER_POLAND,
            POMERELIA,
            GALICIA,
            EAST_GALICIA,
            VOLHYNIA,
            WESTERN_BELARUS,
            LITHUANIA_RUSSIAN,
        ],
        LUBLIN,
        THIRD_PARTITION,
    ),
    (
        "Poland",
        &[EAST_GALICIA, VOLHYNIA],
        date(1919, 7, 17),
        date(1939, 9, 17),
    ),
    (
        "Poland",
        &[CONGRESS_POLAND, GALICIA, GREATER_POLAND, POMERELIA],
        INDEPENDENCE,
        SURRENDER,
    ),
    ("Poland", &[POLAND], SURRENDER, YearCe::INFINITY),
    ("Russian Empire", &[BELARUS], THIRD_PARTITION, OCTOBER),
    (
        "Byelorussian SSR",
        &[BELARUS],
        date(1922, 12, 30),
        BELARUS_FREE,
    ),
    ("Belarus", &[BELARUS], BELARUS_FREE, YearCe::INFINITY),
    // The Habsburgs' County of Tyrol, from Margaret's cession to the
    // Peace of Pressburg, and the Prince-Bishopric of Trent from Conrad II's
    // grant to its secularisation.
    (
        "County of Tyrol",
        &[SOUTH_TYROL],
        date(1363, 1, 26),
        date(1805, 12, 26),
    ),
    (
        "Prince-Bishopric of Trent",
        &[TRENTINO],
        YearCe(1027.),
        date(1803, 2, 25),
    ),
];

/// Belarus declared independence.
const BELARUS_FREE: YearCe = date(1991, 8, 25);

pub(super) fn fill(labels: Vec<String>, (lon, lat, year): (f64, f64, YearCe)) -> Vec<String> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_lines_name_the_state_of_the_day() {
        let named = |lon, lat, year| fill(vec![], (lon, lat, year)).join(" · ");
        assert_eq!(
            named(34.1, 44.95, YearCe(1857.)),
            "Taurida Governorate",
            "Simferopol"
        );
        assert_eq!(
            named(21.01, 52.23, YearCe(1857.)),
            "Kingdom of Poland",
            "Warsaw"
        );
        assert_eq!(named(21.01, 52.23, YearCe(1950.)), "Poland");
        assert_eq!(named(22.57, 51.25, YearCe(1929.)), "Poland", "Lublin");
        assert_eq!(
            named(25.28, 54.69, YearCe(1857.)),
            "Vilna Governorate",
            "Vilnius"
        );
        assert_eq!(
            named(24.03, 49.84, YearCe(1526.)),
            "Kingdom of Poland",
            "Lviv"
        );
        assert_eq!(
            named(24.03, 49.84, YearCe(1776.)),
            "Kingdom of Galicia and Lodomeria"
        );
        assert_eq!(named(24.03, 49.84, YearCe(1929.)), "Poland");
        assert_eq!(
            named(19.94, 50.06, YearCe(1776.)),
            "Polish–Lithuanian Commonwealth",
            "Kraków"
        );
        assert_eq!(
            named(18.65, 54.35, YearCe(1776.)),
            "Polish–Lithuanian Commonwealth",
            "Gdańsk"
        );
        assert_eq!(
            named(24.75, 59.44, YearCe(1776.)),
            "Reval Governorate",
            "Tallinn"
        );
        assert_eq!(
            named(24.11, 56.95, YearCe(1776.)),
            "Riga Governorate",
            "Riga"
        );
        assert_eq!(
            named(23.72, 56.65, YearCe(1776.)),
            "Duchy of Courland and Semigallia"
        );
        assert_eq!(
            named(26.53, 55.87, YearCe(1857.)),
            "Vitebsk Governorate",
            "Daugavpils"
        );
        assert_eq!(
            named(25.33, 50.75, YearCe(1857.)),
            "Volhynian Governorate",
            "Lutsk"
        );
        assert_eq!(
            named(27.56, 53.9, YearCe(1929.)),
            "Byelorussian SSR",
            "Minsk"
        );
        assert_eq!(named(23.83, 53.68, YearCe(2026.)), "Belarus", "Hrodna");
        assert_eq!(
            named(11.35, 46.5, YearCe(1526.)),
            "County of Tyrol",
            "Bolzano"
        );
        assert_eq!(
            named(11.12, 46.07, YearCe(1526.)),
            "Prince-Bishopric of Trent",
            "Trento"
        );
        assert_eq!(
            named(13.4, 52.5, YearCe(1857.)),
            "",
            "Berlin stays as the survey has it"
        );
        assert_eq!(
            fill(
                vec!["Kovno Governorate".into()],
                (23.9, 54.9, YearCe(1857.))
            ),
            ["Kovno Governorate"]
        );
    }
}
