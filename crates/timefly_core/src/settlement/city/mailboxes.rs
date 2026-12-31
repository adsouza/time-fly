//! Postal mailboxes along the streets (Tony, 2026-12-28: "country-appropriate postal mailboxes
//! along streets").
//!
//! The street data the game carries records no mailboxes, so the country and the year say what
//! stands there ([`Mailboxes`]): the design ([`MailboxDesign`]), its paint, whether one for other
//! mail stands beside it and how much of a city has one near.
//!
//! From sources: Britain's green pillars from 1853 and red ones from 1874, Ireland's green ones
//! from 1922 (Wikipedia, "Pillar box"); the United States' boxes on posts from 1858, aluminium
//! paint from 1897, green from 1905, curved boxes from 1912 and blue (USPS, "Mail Collection
//! Boxes"); Germany's blue, red from 1934 and yellow from 1946 (German Wikipedia,
//! "Postbriefkasten"); France's green, blue from 1912 and yellow from 1962 (La Poste); Switzerland's
//! yellow from 1939 (Swiss Post); Japan's black, then round red ones from 1901 and square ones from
//! 1970; Canada's from 1859, red from the 1880s (Spacing); Soviet blue, and red for local mail from
//! the 1970s; the Netherlands' orange from 2012; Denmark's, all gone since the end of 2025; Hong
//! Kong's green since 1997, Cyprus's yellow since 1960, Uruguay's yellow pillars of 1879, and most
//! countries' paint today (Wikipedia, "Post box"). The other dates and designs, and how many streets
//! have one, are general knowledge, set to the decade.

use crate::deep_time::YearCe;
use crate::geo::{EARTH_RADIUS_KM, GeoDir, latlon_to_geo};
use crate::settlement::city::sign_language::sign_place;

/// The year (CE) from which streets have mailboxes anywhere.
pub const MAILBOXES_FROM_CE: YearCe = YearCe(1850.0);

/// A mailbox's design.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MailboxDesign {
    /// A round cast-iron pillar under a shallow cap, on a black foot (Britain's).
    Pillar,
    /// A small iron box strapped to a post (the United States' first).
    Post,
    /// A box on four short legs, its top curved like a barrel (the United States').
    Barrel,
    /// A slim round pillar under a domed hat with a brim, on a broad foot (Japan's of 1901).
    Domed,
    /// A sheet-steel box under a sloping hood, on a post (most of the Continent's).
    Hooded,
    /// A square box on a narrower pedestal (Japan's since 1970, Canada's, Australia's).
    Square,
}

impl MailboxDesign {
    pub const ALL: [Self; 6] = [
        Self::Pillar,
        Self::Post,
        Self::Barrel,
        Self::Domed,
        Self::Hooded,
        Self::Square,
    ];
}

/// The paint of a mailbox.
#[derive(
    Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum MailPaint {
    Red,
    Green,
    Olive,
    Blue,
    Yellow,
    Orange,
    White,
    Aluminium,
    Black,
}

impl MailPaint {
    pub const ALL: [Self; 9] = [
        Self::Red,
        Self::Green,
        Self::Olive,
        Self::Blue,
        Self::Yellow,
        Self::Orange,
        Self::White,
        Self::Aluminium,
        Self::Black,
    ];

    pub fn colour(self) -> [u8; 3] {
        match self {
            Self::Red => [190, 28, 32],
            Self::Green => [24, 84, 56],
            Self::Olive => [78, 84, 50],
            Self::Blue => [30, 62, 130],
            Self::Yellow => [246, 196, 28],
            Self::Orange => [236, 104, 28],
            Self::White => [232, 232, 228],
            Self::Aluminium => [186, 190, 192],
            Self::Black => [34, 34, 36],
        }
    }
}

/// The mailboxes of a place's streets.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Mailboxes {
    pub design: MailboxDesign,
    pub paint: MailPaint,
    /// The paint of the box beside it for other mail (local, express or by air), where there is
    /// one.
    pub second: Option<MailPaint>,
    /// How much (0 to 1) of a city has a mailbox near.
    pub share: f64,
}

/// What stands from a year on.
type Era = (f64, MailboxDesign, MailPaint);

/// Countries (as `data/culture/cities/cities.json` names them) with the same mailboxes, in the
/// order they changed.
type Look = (&'static [&'static str], &'static [Era]);

const LOOKS: &[Look] = {
    use MailPaint::{Aluminium, Black, Blue, Green, Olive, Orange, Red, White, Yellow};
    use MailboxDesign::{Barrel, Domed, Hooded, Pillar, Post, Square};
    &[
        (
            &["United Kingdom", "Britain", "Wales"],
            &[(1853.0, Pillar, Green), (1874.0, Pillar, Red)],
        ),
        (
            &["Ireland"],
            &[
                (1855.0, Pillar, Green),
                (1874.0, Pillar, Red),
                (1922.0, Pillar, Green),
            ],
        ),
        // Blue under a red top from 1955 to 1970, between two of the slider's stops.
        (
            &["United States of America", "Puerto Rico"],
            &[
                (1858.0, Post, Green),
                (1891.0, Post, Red),
                (1897.0, Post, Aluminium),
                (1905.0, Post, Green),
                (1912.0, Barrel, Olive),
                (1955.0, Barrel, Blue),
            ],
        ),
        (
            &["Canada"],
            &[
                (1859.0, Pillar, Red),
                (1900.0, Barrel, Red),
                (1965.0, Square, Red),
            ],
        ),
        (
            &["Germany"],
            &[
                (1850.0, Hooded, Blue),
                (1934.4, Hooded, Red),
                (1946.0, Hooded, Yellow),
            ],
        ),
        (
            &["France"],
            &[
                (1880.0, Hooded, Green),
                (1912.0, Hooded, Blue),
                (1962.0, Hooded, Yellow),
            ],
        ),
        (
            &[
                "Algeria",
                "Algiers",
                "Benin",
                "Burkina Faso",
                "Cote D'Ivoire",
                "Lebanon",
                "Madagascar",
                "Mali",
                "Morocco",
                "Niger",
                "Senegal",
                "Tunisia",
                "Vietnam",
            ],
            &[(1912.0, Hooded, Blue), (1962.0, Hooded, Yellow)],
        ),
        (
            &["Switzerland"],
            &[(1850.0, Hooded, Green), (1939.0, Hooded, Yellow)],
        ),
        (
            &[
                "Austria",
                "Bosnia and Herzegovina",
                "Bulgaria",
                "Croatia",
                "Greece",
                "Iran",
                "North Macedonia",
                "Serbia",
                "Slovenia",
                "Turkey",
            ],
            &[(1870.0, Hooded, Yellow)],
        ),
        (&["Sweden"], &[(1855.0, Hooded, Yellow)]),
        (
            &["Finland"],
            &[(1860.0, Hooded, Yellow), (1985.0, Hooded, Orange)],
        ),
        (&["Norway", "Denmark"], &[(1855.0, Hooded, Red)]),
        (
            &["Netherlands"],
            &[
                (1850.0, Pillar, Green),
                (1911.0, Pillar, Red),
                (1960.0, Square, Red),
                (2012.0, Square, Orange),
            ],
        ),
        (
            &["Belgium"],
            &[(1850.0, Pillar, Red), (1950.0, Hooded, Red)],
        ),
        (
            &["Italy", "Hungary", "Poland", "Romania"],
            &[(1880.0, Hooded, Red)],
        ),
        (
            &["Czech Republic"],
            &[
                (1870.0, Hooded, Yellow),
                (1919.0, Hooded, Blue),
                (1963.0, Hooded, Orange),
            ],
        ),
        (
            &["Slovakia"],
            &[
                (1880.0, Hooded, Red),
                (1919.0, Hooded, Blue),
                (1963.0, Hooded, Orange),
                (1995.0, Hooded, Yellow),
            ],
        ),
        (
            &["Spain"],
            &[(1880.0, Pillar, Red), (1970.0, Pillar, Yellow)],
        ),
        (
            &["Portugal", "Malta", "Argentina"],
            &[(1880.0, Pillar, Red)],
        ),
        (&["Uraguay"], &[(1879.0, Pillar, Yellow)]),
        (
            &["Brazil"],
            &[(1890.0, Pillar, Red), (1970.0, Hooded, Yellow)],
        ),
        (
            &["Cyprus"],
            &[(1880.0, Pillar, Red), (1960.0, Pillar, Yellow)],
        ),
        (
            &[
                "Armenia",
                "Azerbaijan",
                "Belarus",
                "Crimea",
                "Georgia",
                "Kazakhstan",
                "Kyrgyzstan",
                "Republic of Moldova",
                "Russian Federation",
                "Tajikistan",
                "Turkmenistan",
                "Uzbekistan",
            ],
            &[(1850.0, Hooded, Green), (1922.0, Hooded, Blue)],
        ),
        (
            &["Ukraine"],
            &[
                (1850.0, Hooded, Green),
                (1922.0, Hooded, Blue),
                (1994.0, Hooded, Yellow),
            ],
        ),
        (
            &["Latvia", "Lithuania"],
            &[
                (1870.0, Hooded, Green),
                (1919.0, Hooded, Yellow),
                (1940.0, Hooded, Blue),
                (1991.6, Hooded, Yellow),
            ],
        ),
        (
            &["Estonia"],
            &[
                (1870.0, Hooded, Green),
                (1919.0, Hooded, Yellow),
                (1940.0, Hooded, Blue),
                (1991.6, Hooded, Orange),
            ],
        ),
        (
            &["Japan"],
            &[
                (1872.0, Square, Black),
                (1901.0, Domed, Red),
                (1970.0, Square, Red),
            ],
        ),
        (
            &["Republic of Korea"],
            &[(1905.0, Domed, Red), (1970.0, Square, Red)],
        ),
        (
            &["Taiwan"],
            &[(1905.0, Domed, Red), (1945.8, Square, Green)],
        ),
        (&["China"], &[(1905.0, Pillar, Green)]),
        (
            &["Singapore"],
            &[(1880.0, Pillar, Red), (1999.0, Square, White)],
        ),
        (
            &["Indonesia"],
            &[(1911.0, Pillar, Red), (1960.0, Square, Orange)],
        ),
        (
            &["Australia"],
            &[
                (1856.0, Pillar, Green),
                (1874.0, Pillar, Red),
                (1965.0, Square, Red),
            ],
        ),
        (
            &["New Zealand"],
            &[(1879.0, Pillar, Red), (1965.0, Square, Red)],
        ),
        (
            &[
                "Bangladesh",
                "India",
                "Malaysia",
                "Myanmar",
                "Nepal",
                "Pakistan",
                "Sri Lanka",
            ],
            &[(1874.0, Pillar, Red)],
        ),
        (
            &[
                "Egypt",
                "Ghana",
                "Jamaica",
                "Kenya",
                "Mauritius",
                "Nigeria",
                "Sierra Leone",
                "South Africa",
                "Tanzania",
                "Trinidad and Tobago",
                "Uganda",
                "Zambia",
                "Zimbabwe",
            ],
            &[(1890.0, Pillar, Red)],
        ),
        (
            &["Sudan"],
            &[(1900.0, Pillar, Red), (1956.0, Pillar, Green)],
        ),
        (&["Israel"], &[(1920.0, Pillar, Red), (1960.0, Hooded, Red)]),
        (&["Palestine"], &[(1920.0, Pillar, Red)]),
        (
            &["Mexico", "Thailand", "Chile", "Peru", "Colombia"],
            &[(1890.0, Hooded, Red)],
        ),
    ]
};

/// Hong Kong's, which the city table counts as China's.
const HONG_KONG: &[Era] = &[
    (1890.0, MailboxDesign::Pillar, MailPaint::Red),
    (1997.5, MailboxDesign::Pillar, MailPaint::Green),
];

const ELSEWHERE: &[Era] = &[(1920.0, MailboxDesign::Hooded, MailPaint::Red)];

/// The box beside the usual one: its countries, its first year and the one it was gone by, its
/// paint.
type Second = (&'static [&'static str], f64, f64, MailPaint);

const SECONDS: &[Second] = {
    use MailPaint::{Blue, Red, Yellow};
    const STILL: f64 = f64::INFINITY;
    &[
        (&["Taiwan"], 1960.0, STILL, Red),
        (&["Portugal"], 1984.0, STILL, Blue),
        (&["Sweden"], 1985.0, STILL, Blue),
        (&["Finland"], 1990.0, 2012.0, Blue),
        (&["Norway"], 1985.0, 2018.0, Yellow),
        (&["Greece"], 1985.0, STILL, Red),
        (&["Russian Federation", "Ukraine"], 1970.0, 1993.0, Red),
        (&["Australia"], 1992.0, STILL, Yellow),
        (&["Israel"], 1980.0, STILL, Yellow),
        (&["Egypt"], 1950.0, STILL, Blue),
    ]
};

/// The year Denmark's mail stopped, and its mailboxes were taken away.
const DANISH_MAIL_ENDS_CE: YearCe = YearCe(2026.0);
/// The year from which letters, and with them mailboxes, grew fewer.
const FEWER_FROM_CE: YearCe = YearCe(2005.0);

/// Whether `geo` is in Hong Kong.
fn in_hong_kong(geo: GeoDir) -> bool {
    let city = latlon_to_geo(22.34, 114.15);
    city.0.dot(geo.0) >= (22.0 / EARTH_RADIUS_KM).cos()
}

/// The mailboxes along the streets of the place at `geo` in `year`; none before their time, or
/// after it.
pub fn mailboxes(geo: GeoDir, year: YearCe) -> Option<Mailboxes> {
    let country = sign_place(geo, year)?.country;
    if country == "Denmark" && year >= DANISH_MAIL_ENDS_CE {
        return None;
    }
    let named = LOOKS.iter().find(|l| l.0.contains(&country));
    let eras = match named {
        Some(_) if country == "China" && in_hong_kong(geo) => HONG_KONG,
        Some(look) => look.1,
        None => ELSEWHERE,
    };
    let &(_, design, paint) = eras.iter().rev().find(|e| year >= YearCe(e.0))?;
    let second = SECONDS
        .iter()
        .find(|s| s.0.contains(&country) && year >= YearCe(s.1) && year < YearCe(s.2));
    let share = match named {
        None => 0.25,
        Some(_) if year >= FEWER_FROM_CE => 0.6,
        Some(_) => 0.8,
    };
    Some(Mailboxes {
        design,
        paint,
        second: second.map(|s| s.3),
        share,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use MailPaint::*;
    use MailboxDesign::*;

    const LONDON: (f64, f64) = (51.51, -0.13);
    const DUBLIN: (f64, f64) = (53.35, -6.26);
    const NEW_YORK: (f64, f64) = (40.75, -73.98);
    const TORONTO: (f64, f64) = (43.65, -79.38);
    const BERLIN: (f64, f64) = (52.52, 13.40);
    const PARIS: (f64, f64) = (48.86, 2.35);
    const TOKYO: (f64, f64) = (35.68, 139.69);
    const MOSCOW: (f64, f64) = (55.75, 37.62);
    const COPENHAGEN: (f64, f64) = (55.68, 12.57);
    const HONG_KONG_ISLAND: (f64, f64) = (22.28, 114.16);
    const GUANGZHOU: (f64, f64) = (23.13, 113.26);
    const AMSTERDAM: (f64, f64) = (52.37, 4.90);
    const TAIPEI: (f64, f64) = (25.04, 121.56);

    fn at((lat, lon): (f64, f64), year: f64) -> Option<Mailboxes> {
        mailboxes(latlon_to_geo(lat, lon), YearCe(year))
    }

    fn look(place: (f64, f64), year: f64) -> (MailboxDesign, MailPaint) {
        let m = at(place, year).expect("mailboxes");
        (m.design, m.paint)
    }

    #[test]
    fn each_country_has_its_own_at_each_stop() {
        for (place, year, expected) in [
            (LONDON, 1857.0, (Pillar, Green)),
            (LONDON, 1900.0, (Pillar, Red)),
            (LONDON, 2026.0, (Pillar, Red)),
            (DUBLIN, 1900.0, (Pillar, Red)),
            (DUBLIN, 1929.0, (Pillar, Green)),
            (NEW_YORK, 1900.0, (Post, Aluminium)),
            (NEW_YORK, 1929.0, (Barrel, Olive)),
            (NEW_YORK, 1950.0, (Barrel, Olive)),
            (NEW_YORK, 1974.0, (Barrel, Blue)),
            (TORONTO, 2026.0, (Square, Red)),
            (BERLIN, 1929.0, (Hooded, Blue)),
            (BERLIN, 1950.0, (Hooded, Yellow)),
            (PARIS, 1950.0, (Hooded, Blue)),
            (PARIS, 1974.0, (Hooded, Yellow)),
            (TOKYO, 1900.0, (Square, Black)),
            (TOKYO, 1929.0, (Domed, Red)),
            (TOKYO, 2026.0, (Square, Red)),
            (MOSCOW, 1974.0, (Hooded, Blue)),
            (AMSTERDAM, 1991.0, (Square, Red)),
            (AMSTERDAM, 2026.0, (Square, Orange)),
            (HONG_KONG_ISLAND, 1991.0, (Pillar, Red)),
            (HONG_KONG_ISLAND, 2026.0, (Pillar, Green)),
            (GUANGZHOU, 1991.0, (Pillar, Green)),
        ] {
            assert_eq!(look(place, year), expected, "{place:?} in {year}");
        }
    }

    #[test]
    fn none_stand_before_their_time_or_after_it() {
        assert_eq!(at(LONDON, 1820.0), None);
        assert_eq!(at(NEW_YORK, 1857.0), None);
        assert_eq!(at(COPENHAGEN, 1991.0).unwrap().paint, Red);
        assert_eq!(at(COPENHAGEN, 2026.0), None);
        let share = |year| at(LONDON, year).unwrap().share;
        assert!(share(2026.0) < share(1991.0));
        let lagos = at((9.03, 38.74), 1991.0).unwrap();
        assert!(lagos.share < share(2026.0), "Addis Ababa has few");
    }

    #[test]
    fn a_second_box_stands_by_only_in_its_years() {
        let second = |place, year| at(place, year).unwrap().second;
        assert_eq!(second(TAIPEI, 2026.0), Some(Red));
        assert_eq!(second(MOSCOW, 1950.0), None);
        assert_eq!(second(MOSCOW, 1974.0), Some(Red));
        assert_eq!(second(MOSCOW, 2026.0), None);
        assert_eq!(second(LONDON, 2026.0), None);
    }

    #[test]
    fn the_tables_name_known_countries_once_and_run_in_order() {
        let cities = crate::settlement::recorded::shipped_cities();
        let mut named: Vec<&str> = LOOKS.iter().flat_map(|l| l.0).copied().collect();
        for country in &named {
            assert!(cities.iter().any(|c| c.country == *country), "{country}");
        }
        for second in SECONDS {
            assert!(second.0.iter().all(|c| named.contains(c)));
            assert!(second.1 < second.2);
            for look in LOOKS
                .iter()
                .filter(|l| second.0.iter().any(|c| l.0.contains(c)))
            {
                let alike = |e: &&Era| e.0 >= second.1 && e.0 < second.2 && e.2 == second.3;
                assert!(look.1.iter().find(alike).is_none(), "{:?}", second.0);
            }
        }
        named.sort_unstable();
        let all = named.len();
        named.dedup();
        assert_eq!(named.len(), all, "a country is in two rows");
        for eras in LOOKS.iter().map(|l| l.1).chain([HONG_KONG, ELSEWHERE]) {
            assert!(eras.windows(2).all(|w| w[0].0 < w[1].0));
            assert!(YearCe(eras[0].0) >= MAILBOXES_FROM_CE);
        }
    }
}
