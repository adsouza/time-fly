//! Survey fixes found by reading every recorded city's caption at the stops of 1820, 1900 and
//! 1974: states for lines the survey leaves blank (the Russian heartland, the Durrani Empire),
//! names it draws too early, too late or too widely (the East
//! India Company over the Sikhs' Punjab, Spain over independent Haiti, the sultan over the
//! principality of Bulgaria), and Austria-Hungary above its crown lands. Dates and sources in
//! data/culture/political/README.md.

use super::empires::inside;
use super::territories::date;
use crate::deep_time::YearCe;

/// West, south, east and north, in degrees.
type Bounds = [f64; 4];

#[derive(Clone, Copy)]
enum Land {
    Box(Bounds),
    Outline(&'static [[f64; 2]]),
}
use Land::{Box, Outline};

impl Land {
    fn covers(self, lon: f64, lat: f64) -> bool {
        match self {
            Box([w, s, e, n]) => w <= lon && lon <= e && s <= lat && lat <= n,
            Outline(ring) => inside(ring, lon, lat),
        }
    }
}

/// From the Bug to the Urals.
const EAST_EUROPE: Land = Box([22.0, 44.3, 60.0, 70.0]);
const HAITI: Land = Box([-74.6, 17.9, -71.7, 20.15]);
/// Upper Peru, the later Bolivia.
const UPPER_PERU: Land = Box([-69.7, -21.9, -57.5, -9.6]);
/// The highlands and the Cauca and Magdalena valleys that Bolívar's army held after Boyacá.
const NEW_GRANADA_INLAND: Land = Box([-76.2, 2.5, -67.0, 8.5]);
const NEW_GRANADA_COAST: Land = Box([-77.0, 8.5, -71.1, 12.5]);
const TARAPACA: Land = Box([-70.5, -21.5, -68.4, -18.3]);
const PALEMBANG: Land = Box([103.0, -4.5, 106.2, -1.6]);
const SUDAN: Land = Box([21.8, 9.5, 38.7, 22.0]);
const KRAKOW: Land = Box([19.35, 50.0, 20.2, 50.25]);
const TRINIDAD: Land = Box([-62.0, 10.0, -60.8, 11.4]);
const TASHKENT: Land = Box([68.8, 40.9, 70.0, 41.8]);
const JIAOZHOU: Land = Box([119.9, 35.8, 120.7, 36.5]);
const KWANGCHOWAN: Land = Box([110.1, 20.8, 110.7, 21.5]);
const MACAU: Land = Box([113.52, 22.1, 113.61, 22.22]);
const UPPER_VOLTA: Land = Box([-5.6, 9.4, 2.4, 15.1]);
const NIGERIA: Land = Box([2.6, 4.2, 14.7, 13.9]);
const BORNU: Land = Box([13.0, 10.8, 14.7, 13.1]);
const BULGARIA: Land = Outline(&[
    [22.36, 44.25],
    [23.0, 43.85],
    [25.4, 43.6],
    [27.0, 44.15],
    [28.6, 43.75],
    [28.05, 42.0],
    [26.6, 41.95],
    [26.3, 41.7],
    [25.0, 41.75],
    [23.9, 41.85],
    [23.0, 42.0],
    [22.4, 42.3],
    [22.5, 42.9],
    [22.95, 43.2],
    [22.36, 43.8],
]);
const BOSNIA: Land = Outline(&[
    [15.75, 45.2],
    [16.9, 45.25],
    [18.5, 45.1],
    [19.05, 44.9],
    [19.35, 44.2],
    [19.5, 43.6],
    [18.7, 43.2],
    [18.45, 42.55],
    [17.6, 42.95],
    [16.2, 44.1],
]);
/// The Punjab north of the Sutlej, east of the Indus, up to the hills of Jammu.
const SIKH_PUNJAB: Land = Outline(&[
    [70.3, 29.35],
    [71.0, 29.35],
    [71.7, 29.55],
    [73.0, 30.1],
    [73.9, 30.5],
    [74.95, 31.12],
    [75.9, 31.0],
    [76.55, 31.2],
    [76.6, 31.9],
    [76.0, 33.2],
    [74.9, 33.2],
    [73.6, 34.3],
    [72.3, 33.95],
    [71.4, 32.6],
    [71.05, 31.8],
    [70.75, 31.2],
    [70.3, 30.2],
]);
/// Afghanistan, Peshawar and the west bank of the Indus.
const DURRANI_LAND: Land = Outline(&[
    [60.6, 35.6],
    [60.6, 29.4],
    [66.3, 29.4],
    [69.5, 29.4],
    [70.75, 31.2],
    [71.4, 32.6],
    [72.3, 33.95],
    [71.6, 35.2],
    [71.6, 36.6],
    [71.0, 38.5],
    [68.0, 37.3],
    [64.5, 37.3],
]);
/// The Transvaal, north of the Vaal.
const TRANSVAAL: Land = Outline(&[
    [25.0, -28.0],
    [26.5, -27.3],
    [27.5, -26.9],
    [28.5, -27.0],
    [29.5, -27.3],
    [30.9, -27.4],
    [31.0, -26.8],
    [31.95, -25.9],
    [31.95, -24.4],
    [31.3, -22.4],
    [29.4, -22.1],
    [27.5, -23.4],
    [26.4, -24.6],
    [25.6, -25.7],
]);
const ORANGE_FREE_STATE: Land = Outline(&[
    [24.4, -28.9],
    [25.0, -28.0],
    [26.5, -27.3],
    [27.5, -26.9],
    [28.5, -27.0],
    [29.5, -27.3],
    [29.6, -27.9],
    [28.6, -28.6],
    [27.6, -29.0],
    [27.0, -29.8],
    [26.9, -30.6],
    [25.0, -30.6],
]);

/// The Compromise that made the dual monarchy.
const COMPROMISE: YearCe = date(1867, 6, 8);
const BERLIN: YearCe = date(1878, 7, 13);
/// Tarnovo's declaration of independence.
const BULGARIA_FREE: YearCe = date(1908, 10, 5);
const HABSBURGS_FALL: YearCe = date(1918, 11, 3);
/// The Russian Republic replaced the empire.
const RUSSIAN_REPUBLIC: YearCe = date(1917, 9, 14);
/// The end of the second Sikh war.
const PUNJAB_ANNEXED: YearCe = date(1849, 3, 29);
const MULTAN: YearCe = date(1818, 6, 2);
/// Egypt's army crossed into Nubia in the summer of 1820 and took Sennar in June 1821.
const SENNAR: YearCe = date(1821, 6, 12);

/// A survey name that is wrong at a place for some years, and what it reads instead (nothing
/// where the line is right without it).
type Fix = (&'static str, Option<&'static str>, Land, YearCe, YearCe);

const FIXES: &[Fix] = &[
    // 1820.
    (
        "Kazakh Khanate",
        Some("Khanate of Kokand"),
        TASHKENT,
        YearCe(1809.),
        date(1865, 6, 29),
    ),
    (
        "Viceroyalty of New Spain",
        None,
        HAITI,
        date(1804, 1, 1),
        YearCe::INFINITY,
    ),
    (
        "Spanish Empire",
        None,
        HAITI,
        date(1804, 1, 1),
        YearCe::INFINITY,
    ),
    (
        "United Provinces of the Río de la Plata",
        None,
        UPPER_PERU,
        date(1811, 6, 20),
        date(1825, 8, 6),
    ),
    (
        "Spanish Empire",
        Some("Gran Colombia"),
        NEW_GRANADA_INLAND,
        date(1819, 12, 17),
        date(1831, 11, 21),
    ),
    (
        "Spanish Empire",
        Some("Spanish occupation"),
        NEW_GRANADA_COAST,
        date(1815, 12, 6),
        date(1821, 10, 10),
    ),
    (
        "Spanish Empire",
        Some("Spanish occupation"),
        TARAPACA,
        date(1810, 9, 18),
        date(1821, 7, 28),
    ),
    (
        "Dutch East Indies",
        Some("Palembang Sultanate"),
        PALEMBANG,
        YearCe(1816.),
        date(1821, 7, 1),
    ),
    ("Turco-Egyptian Sudan", None, SUDAN, YearCe(1820.), SENNAR),
    (
        "Kingdom of Galicia and Lodomeria",
        Some("Free City of Kraków"),
        KRAKOW,
        date(1815, 10, 18),
        date(1846, 11, 16),
    ),
    (
        "Venezuela",
        None,
        TRINIDAD,
        date(1797, 2, 18),
        YearCe::INFINITY,
    ),
    (
        "Company Raj",
        Some("Sikh Empire"),
        SIKH_PUNJAB,
        MULTAN,
        PUNJAB_ANNEXED,
    ),
    // 1900.
    (
        "United States of Venezuela",
        None,
        TRINIDAD,
        date(1797, 2, 18),
        YearCe::INFINITY,
    ),
    ("Ottoman Empire", None, BULGARIA, BERLIN, BULGARIA_FREE),
    ("Ottoman Empire", None, BOSNIA, BERLIN, HABSBURGS_FALL),
    ("Qing", None, JIAOZHOU, date(1898, 3, 6), date(1912, 2, 12)),
    (
        "Qing",
        None,
        KWANGCHOWAN,
        date(1898, 4, 22),
        date(1912, 2, 12),
    ),
    (
        "Luichow Prefecture",
        None,
        KWANGCHOWAN,
        date(1898, 4, 22),
        date(1912, 2, 12),
    ),
    (
        "Canton Prefecture",
        None,
        MACAU,
        date(1887, 12, 1),
        date(1912, 2, 12),
    ),
    (
        "French Upper Volta",
        None,
        UPPER_VOLTA,
        YearCe(1896.),
        date(1919, 3, 1),
    ),
    // Rabih held Bornu from Dikwa until April 1900; the Germans came in 1902.
    (
        "German Cameroon",
        Some("Bornu under Rabih"),
        BORNU,
        YearCe(1893.),
        date(1900, 4, 22),
    ),
    // 1974.
    (
        "First Nigerian Republic",
        Some("Federal Military Government of Nigeria"),
        NIGERIA,
        date(1966, 1, 16),
        date(1979, 10, 1),
    ),
];

/// A state for a line the survey leaves blank.
type Blank = (&'static str, Land, YearCe, YearCe);

const BLANKS: &[Blank] = &[
    ("Sikh Empire", SIKH_PUNJAB, MULTAN, PUNJAB_ANNEXED),
    (
        "Durrani Empire",
        DURRANI_LAND,
        date(1772, 10, 16),
        YearCe(1823.),
    ),
    // Bessarabia north of the Danube's mouths, from the Treaty of Bucharest.
    (
        "Bessarabia",
        Box([28.1, 45.2, 30.7, 46.6]),
        date(1812, 5, 28),
        date(1856, 3, 30),
    ),
    (
        "Kingdom of Croatia",
        Box([15.2, 45.4, 17.0, 46.4]),
        date(1527, 1, 1),
        date(1868, 9, 26),
    ),
    (
        "Omani Empire",
        Box([39.1, -6.5, 39.9, -4.8]),
        date(1698, 12, 13),
        date(1856, 10, 19),
    ),
    (
        "Ottoman Empire",
        Box([9.3, 19.5, 25.2, 33.3]),
        date(1835, 5, 26),
        date(1911, 11, 5),
    ),
    ("Principality of Bulgaria", BULGARIA, BERLIN, BULGARIA_FREE),
    (
        "Emirate of Diriyah",
        Box([44.0, 22.5, 48.3, 26.5]),
        YearCe(1773.),
        date(1818, 9, 15),
    ),
    (
        "Emirate of Nejd",
        Box([44.0, 22.5, 48.3, 26.5]),
        YearCe(1824.),
        date(1891, 1, 21),
    ),
    (
        "Emirate of Jabal Shammar",
        Box([39.5, 22.5, 48.3, 29.5]),
        date(1891, 1, 21),
        date(1902, 1, 13),
    ),
    (
        "Portugal",
        Box([-9.6, 36.9, -6.1, 42.2]),
        date(1910, 10, 5),
        YearCe::INFINITY,
    ),
    // One hole in the survey's Zhejiang, at Shaoxing.
    (
        "Qing",
        Box([120.4, 29.85, 120.8, 30.15]),
        date(1645, 7, 1),
        date(1912, 2, 12),
    ),
    (
        "China",
        Box([120.4, 29.85, 120.8, 30.15]),
        date(1912, 2, 12),
        YearCe::INFINITY,
    ),
];

/// The state of a present-day country's blank lines, for lands too large to outline. East of
/// the Urals the peoples' own lands name themselves (`regional`).
const BLANK_COUNTRIES: &[(&str, &str, Land, YearCe, YearCe)] = &[
    (
        "Russia",
        "Russian Empire",
        EAST_EUROPE,
        date(1721, 11, 2),
        RUSSIAN_REPUBLIC,
    ),
    (
        "Ukraine",
        "Russian Empire",
        EAST_EUROPE,
        date(1795, 10, 24),
        RUSSIAN_REPUBLIC,
    ),
    (
        "Ukraine",
        "Ukrainian SSR",
        EAST_EUROPE,
        date(1922, 12, 30),
        date(1991, 8, 24),
    ),
];

/// A state the survey leaves out above its own towns and districts.
const ABOVE: &[(&str, Land, YearCe, YearCe)] = &[
    (
        "South African Republic",
        TRANSVAAL,
        date(1852, 1, 17),
        date(1877, 4, 12),
    ),
    (
        "South African Republic",
        TRANSVAAL,
        date(1881, 8, 3),
        date(1900, 6, 5),
    ),
    (
        "Orange Free State",
        ORANGE_FREE_STATE,
        date(1854, 2, 23),
        date(1900, 5, 28),
    ),
    ("Principality of Bulgaria", BULGARIA, BERLIN, BULGARIA_FREE),
];

/// The crown lands of Austria-Hungary, as the survey names them.
const CROWN_LANDS: &[&str] = &[
    "Austria above the Enns",
    "Austria below the Enns",
    "Austrian Littoral",
    "Austrian Silesia",
    "Bohemia",
    "Bukovina",
    "County of Tyrol",
    "Duchy of Carinthia",
    "Duchy of Carniola",
    "Duchy of Salzburg",
    "Kingdom of Croatia and Slavonia",
    "Kingdom of Hungary",
    "Moravia",
    "Styria",
    "Vorarlberg",
];

fn during(year: YearCe, from: YearCe, until: YearCe) -> bool {
    from <= year && year < until
}

/// Correct the survey's names.
pub(super) fn correct(labels: Vec<String>, (lon, lat, year): (f64, f64, YearCe)) -> Vec<String> {
    labels
        .into_iter()
        .filter_map(|label| {
            match FIXES.iter().find(|(name, _, land, from, until)| {
                *name == label && during(year, *from, *until) && land.covers(lon, lat)
            }) {
                Some((_, to, ..)) => to.map(str::to_owned),
                None => Some(label),
            }
        })
        .collect()
}

/// Name the state where the survey, and the older tables of fixes, still name none.
/// `country` is the place's present-day country.
pub(super) fn fill<'a>(
    labels: Vec<String>,
    country: impl FnOnce() -> Option<&'a str>,
    (lon, lat, year): (f64, f64, YearCe),
) -> Vec<String> {
    let mut labels = correct(labels, (lon, lat, year));
    let above = ABOVE.iter().find(|(name, land, from, until)| {
        during(year, *from, *until) && land.covers(lon, lat) && !labels.iter().any(|l| l == name)
    });
    if let Some((name, ..)) = above {
        labels.push((*name).to_owned());
    }
    if during(year, COMPROMISE, HABSBURGS_FALL)
        && labels.iter().any(|l| CROWN_LANDS.contains(&l.as_str()))
        && !labels.iter().any(|l| l == "Austria-Hungary")
    {
        labels.push("Austria-Hungary".to_owned());
    }
    if labels.is_empty() {
        let state = BLANKS
            .iter()
            .find(|(_, land, from, until)| during(year, *from, *until) && land.covers(lon, lat))
            .map(|(name, ..)| *name)
            .or_else(|| {
                let country = country()?;
                BLANK_COUNTRIES
                    .iter()
                    .find(|(c, _, land, from, until)| {
                        *c == country && during(year, *from, *until) && land.covers(lon, lat)
                    })
                    .map(|(_, name, ..)| *name)
            });
        labels.extend(state.map(str::to_owned));
    }
    labels
}

/// Whether a survey record is bookkeeping, not a place's name: the atlas's leftover land in no
/// county ("MO NCA 2"), or a boundary dispute between neighbours.
pub(super) fn bookkeeping(name: &str) -> bool {
    let mut words = name.split(' ');
    let no_county = words.next().is_some_and(|w| w.len() == 2)
        && words.next() == Some("NCA")
        && words
            .next()
            .is_none_or(|n| n.bytes().all(|b| b.is_ascii_digit()));
    no_county
        || name.contains("border dispute")
        || matches!(name, "Toledo Strip" | "District of Maine (Massachusetts)")
}

/// A record's name without the years or version some carry: "Heilongjiang (1954-)", "Silistria
/// (1850)", "Klara 1971–1988", "Barcelona -11". A closed range in brackets stays for the tables
/// that match on it (see `asia::without_years`).
pub(super) fn plain(name: &str) -> &str {
    let year = |s: &str| s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit());
    let Some((head, tail)) = name.rsplit_once(' ') else {
        return name;
    };
    let version = tail
        .strip_prefix('-')
        .is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()) && n.parse::<f64>().is_ok());
    let bracketed = tail.strip_prefix('(').is_some_and(|t| {
        let inner = t.strip_suffix(')').unwrap_or(t);
        year(inner)
            || inner
                .split_once('-')
                .is_some_and(|(from, to)| year(from) && (to.is_empty() || to == "present"))
            || (!t.ends_with(')')
                && inner
                    .split_once('-')
                    .is_some_and(|(a, b)| year(a) && year(b)))
    });
    let range = tail
        .split_once('–')
        .is_some_and(|(from, to)| year(from) && year(to));
    if version || bracketed || range {
        head
    } else {
        name
    }
}

/// Every dated row of this module's tables, for the check that a stop shows it: name, from, until.
#[cfg(test)]
pub(super) fn dated_rows() -> Vec<(String, YearCe, YearCe)> {
    let fixes = FIXES.iter().map(|f| (f.0, f.3, f.4));
    let blanks = BLANKS.iter().map(|b| (b.0, b.2, b.3));
    let countries = BLANK_COUNTRIES.iter().map(|b| (b.1, b.3, b.4));
    let above = ABOVE.iter().map(|a| (a.0, a.2, a.3));
    fixes
        .chain(blanks)
        .chain(countries)
        .chain(above)
        .map(|(name, from, until)| (name.to_owned(), from, until))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_lose_their_years_and_versions() {
        for (name, want) in [
            ("Heilongjiang (1954-)", "Heilongjiang"),
            ("Trier (1969-present)", "Trier"),
            ("Stadtkreis Kiel (1939-1958", "Stadtkreis Kiel"),
            ("Silistria (1850)", "Silistria"),
            ("Klara 1971–1988", "Klara"),
            ("Barcelona -3.1", "Barcelona"),
            ("Cochinchina (1558-1653)", "Cochinchina (1558-1653)"),
            ("Stadtkreis Forst (Lausitz)", "Stadtkreis Forst (Lausitz)"),
            ("Rostov-on-Don", "Rostov-on-Don"),
            ("Nord -Pas", "Nord -Pas"),
        ] {
            assert_eq!(plain(name), want);
        }
    }

    #[test]
    fn leftover_land_and_boundary_disputes_are_not_places() {
        for name in [
            "Ga NCA",
            "MO NCA 2",
            "US-Canada Lake Superior border dispute",
        ] {
            assert!(bookkeeping(name), "{name}");
        }
        for name in ["Missouri Territory", "MO NCA lands", "Georgia"] {
            assert!(!bookkeeping(name), "{name}");
        }
    }
}
