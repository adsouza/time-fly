//! When a city's streets came to follow today's map. A past stop from
//! [`TODAYS_STREETS_FROM_CE`] lays today's mapped streets on the ground its cities had built by
//! then (Tony, 2026-12-23: "use the same street layout as the present but without the area that
//! wasn't built up back then"). Streets seldom move once a district is built: a fire or a siege
//! mostly left the plots, and so the streets, where they were. The towns in [`REPLANNED`] are the
//! exceptions: razed or cut through on a new plan, they keep made-up streets until it was built.
//! The towns in [`KEPT`] are exceptions the other way: old maps show today's streets there
//! centuries before 1800. An avenue cut through an old town later waits for its own year
//! ([`opened_by`]).

use std::collections::BTreeMap;
use std::sync::LazyLock;

use crate::deep_time::YearCe;

/// The first year whose cities take today's streets, outside the [`KEPT`] towns.
pub const TODAYS_STREETS_FROM_CE: YearCe = YearCe(1800.0);

/// The year from which a stop takes today's motorways' feeders and service lanes and its long
/// bridges too, and a satellite outline says what was built.
pub const CAR_STREETS_FROM_CE: YearCe = YearCe(1960.0);

/// Ground laid out on a new plan: its middle (degrees north and east), its radius (km), and the
/// year by which today's streets stood there.
struct Replanned {
    at: [f64; 2],
    km: f64,
    from: YearCe,
}

const fn replanned(lat: f64, lon: f64, km: f64, from: f64) -> Replanned {
    Replanned {
        at: [lat, lon],
        km,
        from: YearCe(from),
    }
}

const REPLANNED: [Replanned; 56] = [
    // Rebuilt by decree in peacetime.
    replanned(51.5140, -0.1180, 0.35, 1905.0), // London: Aldwych and Kingsway.
    replanned(48.8566, 2.3522, 5.0, 1870.0),   // Paris: Haussmann's boulevards, 1853-1870.
    replanned(50.8480, 4.3500, 0.8, 1872.0),   // Brussels: the Senne covered, 1867-1871.
    replanned(37.9780, 23.7270, 1.5, 1840.0),  // Athens: the plan of 1833.
    replanned(37.0740, 22.4300, 1.5, 1840.0),  // Sparta: refounded 1834.
    replanned(44.4270, 26.1000, 1.2, 1989.0),  // Bucharest: the Civic Centre, 1984-1989.
    replanned(39.0300, 125.7530, 4.0, 1960.0), // Pyongyang: bombed flat, rebuilt 1953-1960.
    // Xi'an: the walled Manchu city in its north-east, pulled down after 1911 and laid out afresh
    // in 1927-1929. Five rounds cover its quarter and leave out the streets on its edge.
    replanned(34.2694, 108.9552, 0.87, 1929.0),
    replanned(34.2745, 108.9474, 0.33, 1929.0),
    replanned(34.2745, 108.9630, 0.33, 1929.0),
    replanned(34.2643, 108.9474, 0.33, 1929.0),
    replanned(34.2643, 108.9630, 0.33, 1929.0),
    // Rome: the quarters of the new capital, over the meadows of Prati and the Villa Ludovisi.
    replanned(41.9095, 12.4620, 0.65, 1890.0),
    replanned(41.9065, 12.4690, 0.40, 1890.0),
    replanned(41.9085, 12.4905, 0.45, 1890.0),
    // Cairo: Ismail's new quarters over the gardens and pools in the west, the new Hilmiyya over
    // the Pool of the Elephant, and the rubbish hills east and south of the city.
    replanned(30.0500, 31.2400, 0.65, 1870.0),
    replanned(30.0523, 31.2483, 0.25, 1870.0),
    replanned(30.0438, 31.2440, 0.30, 1870.0),
    replanned(30.0388, 31.2425, 0.30, 1880.0),
    replanned(30.0365, 31.2515, 0.28, 1895.0),
    replanned(30.0502, 31.2685, 0.40, 1960.0),
    replanned(30.0252, 31.2497, 0.40, 1930.0),
    // Delhi: the ground cleared round the fort and up to the Jama Masjid after 1857, the station of
    // 1867, and Daryaganj's river side, laid out for the garrison and built over from about 1930.
    replanned(28.6520, 77.2360, 0.25, 1870.0),
    replanned(28.6561, 77.2357, 0.17, 1950.0),
    replanned(28.6614, 77.2270, 0.22, 1870.0),
    replanned(28.6457, 77.2437, 0.30, 1930.0),
    // Damascus: al-Hariqa, shelled and burned in October 1925.
    replanned(33.5096, 36.3019, 0.14, 1927.0),
    // Fez: the empty ground within the eastern walls, built over under the French, and the road
    // to the R'cif.
    replanned(34.0694, -4.9672, 0.30, 1930.0),
    replanned(34.0649, -4.9660, 0.20, 1930.0),
    replanned(34.0606, -4.9677, 0.25, 1930.0),
    replanned(34.0586, -4.9736, 0.17, 1960.0),
    // Burned, shaken down or drowned, then laid out afresh.
    replanned(53.5500, 9.9950, 0.7, 1846.0), // Hamburg: the fire of 1842.
    replanned(40.6360, 22.9430, 0.9, 1925.0), // Thessaloniki: the fire of 1917.
    replanned(38.4250, 27.1400, 1.0, 1935.0), // Izmir: the fire of 1922.
    replanned(35.6950, 139.7850, 3.0, 1930.0), // Tokyo: the low city, after 1923's earthquake.
    replanned(42.0000, 21.4300, 1.5, 1970.0), // Skopje: the earthquake of 1963.
    replanned(41.3110, 69.2700, 2.5, 1973.0), // Tashkent: the earthquake of 1966.
    replanned(39.6300, 118.1800, 4.0, 1986.0), // Tangshan: the earthquake of 1976.
    replanned(12.1500, -86.2700, 2.5, 1980.0), // Managua: the earthquake of 1972.
    // Destroyed in the Second World War.
    replanned(52.5190, 13.4080, 1.3, 1969.0), // Berlin: the old town and Alexanderplatz.
    replanned(51.9220, 4.4800, 1.2, 1955.0),  // Rotterdam.
    replanned(52.2450, 20.9950, 2.2, 1958.0), // Warsaw: Muranow and the MDM.
    replanned(51.0500, 13.7400, 1.2, 1969.0), // Dresden.
    replanned(52.1300, 11.6350, 1.2, 1965.0), // Magdeburg.
    replanned(50.8330, 12.9220, 0.9, 1969.0), // Chemnitz.
    replanned(54.7100, 20.5100, 1.8, 1970.0), // Kaliningrad.
    replanned(53.9000, 27.5600, 2.0, 1957.0), // Minsk.
    replanned(48.7070, 44.5150, 2.5, 1957.0), // Volgograd.
    replanned(49.4930, 0.1080, 1.2, 1957.0),  // Le Havre.
    replanned(48.3880, -4.4880, 1.0, 1957.0), // Brest.
    replanned(47.7480, -3.3660, 0.9, 1957.0), // Lorient.
    replanned(50.3710, -4.1430, 0.9, 1957.0), // Plymouth.
    replanned(52.4080, -1.5100, 0.6, 1957.0), // Coventry.
    replanned(34.3950, 132.4550, 2.0, 1957.0), // Hiroshima.
    replanned(35.1700, 136.9000, 2.5, 1957.0), // Nagoya.
    replanned(47.9200, 106.9170, 3.0, 1960.0), // Ulaanbaatar: felt town to Soviet plan.
];

/// An old town whose streets an old map or a study shows to be today's: its middle (degrees north
/// and east), its radius (km), and the year from which its plan stood.
struct Kept {
    at: [f64; 2],
    km: f64,
    from: YearCe,
}

const KEPT: [Kept; 15] = [
    // Suzhou, within its moat. The stone map of 1229 shows today's grid of streets and canals,
    // laid out again after the sack of 1130.
    Kept {
        at: [31.3105, 120.6210],
        km: 2.8,
        from: YearCe(1150.0),
    },
    // Nanjing: the city of the Southern Tang, which the Song and Yuan kept.
    Kept {
        at: [32.0290, 118.7820],
        km: 2.0,
        from: YearCe(940.0),
    },
    // And the west and middle of the Ming city, whose streets changed little up to 1910
    // (doi.org/10.1186/s40494-024-01400-4). Not the palace in its east, a ruin built over since.
    Kept {
        at: [32.0450, 118.7700],
        km: 3.2,
        from: YearCe(1393.0),
    },
    // Xi'an, within its Ming wall. The survey of 1893 (Library of Congress, g7824x.ct003298) shows
    // today's streets west and south of the Bell Tower.
    Kept {
        at: [34.2655, 108.9435],
        km: 2.6,
        from: YearCe(1378.0),
    },
    // Rome, the city within the bends of the Tiber, with Trastevere and the Borgo. Today's streets
    // lie within some 15 m of Nolli's plan of 1748; Sixtus V cut the last of its long ones by 1590.
    Kept {
        at: [41.8995, 12.4765],
        km: 1.5,
        from: YearCe(1590.0),
    },
    // Cairo, the old city from the Husayniyya to Ibn Tulun's mosque. Today's lanes lie within some
    // 15 m of the French survey of 1798. Al-Maqrizi described its streets and quarters, many of
    // them by the names they still have, in the early 15th century.
    Kept {
        at: [30.0430, 31.2565],
        km: 1.8,
        from: YearCe(1400.0),
    },
    // Seoul, within its wall. The city found 620 of its streets still on the course they had on the
    // Great Map of the Capital, of the 18th century (mediahub.seoul.go.kr/archives/1144445). Its
    // plan stood once the arcades along Jongno did, in 1414. OpenHistoricalMap dates what was cut
    // since.
    Kept {
        at: [37.5710, 126.9880],
        km: 2.4,
        from: YearCe(1414.0),
    },
    // Kyoto, within the rampart of 1591. Hideyoshi had cut a street through each block outside the
    // old middle the year before, and the blocks he made are still there.
    Kept {
        at: [35.0100, 135.7570],
        km: 2.3,
        from: YearCe(1591.0),
    },
    // Delhi: Shah Jahan's city, and its north end within the Kashmiri Gate.
    Kept {
        at: [28.6500, 77.2310],
        km: 1.35,
        from: YearCe(1650.0),
    },
    Kept {
        at: [28.6645, 77.2310],
        km: 0.55,
        from: YearCe(1650.0),
    },
    // Damascus, within its wall and the suburbs against it. Its streets keep to the Roman plan
    // (whc.unesco.org/en/list/20); the year by which today's lanes stood is a guess.
    Kept {
        at: [33.5110, 36.3085],
        km: 0.75,
        from: YearCe(1400.0),
    },
    // Fez el-Bali and Fez el-Jdid, whose fabric has stayed whole over the centuries
    // (whc.unesco.org/en/list/170), from the height of the Marinids.
    Kept {
        at: [34.0630, -4.9760],
        km: 1.1,
        from: YearCe(1350.0),
    },
    // Istanbul, where fire did not make room for a new plan: the Grand Bazaar and Mahmutpaşa, the
    // slopes north of the Süleymaniye, and Zeyrek. Until 1845 a burned quarter was built again on its
    // old streets.
    Kept {
        at: [41.0137, 28.9707],
        km: 0.42,
        from: YearCe(1560.0),
    },
    Kept {
        at: [41.0182, 28.9618],
        km: 0.42,
        from: YearCe(1560.0),
    },
    Kept {
        at: [41.0223, 28.9560],
        km: 0.32,
        from: YearCe(1560.0),
    },
];

/// How far (km) `lat`, `lon` lies from `at` (degrees north and east).
fn km_from(at: [f64; 2], lat: f64, lon: f64) -> f64 {
    const KM_PER_DEGREE: f64 = 111.2;
    let north = (lat - at[0]) * KM_PER_DEGREE;
    let east = (lon - at[1]) * KM_PER_DEGREE * lat.to_radians().cos();
    north.hypot(east)
}

/// Whether `lat`, `lon` (degrees) lies in or within `reach_km` of a [`KEPT`] town, its plan laid
/// by calendar `year`.
pub fn kept_town(lat: f64, lon: f64, reach_km: f64, year: YearCe) -> bool {
    KEPT.iter()
        .any(|k| year >= k.from && km_from(k.at, lat, lon) < k.km + reach_km)
}

/// Old towns still closed to cars, whose lanes the map has as footways: the middle (degrees north
/// and east) and radius (km) of the ground where a footway is a street.
const ON_FOOT: [([f64; 2], f64); 1] = [([34.0630, -4.9760], 1.1)]; // Fez.

/// Whether the footways at `lat`, `lon` (degrees) were an old town's streets in calendar `year`.
pub fn lanes_on_foot(lat: f64, lon: f64, year: YearCe) -> bool {
    ON_FOOT.iter().any(|&(at, km)| km_from(at, lat, lon) < km) && todays_plan(lat, lon, year)
}

/// Whether any city within `reach_km` of `lat`, `lon` (degrees) takes today's streets in calendar
/// `year`: everywhere from [`TODAYS_STREETS_FROM_CE`], and earlier in a [`KEPT`] town.
pub fn todays_streets(lat: f64, lon: f64, reach_km: f64, year: YearCe) -> bool {
    year >= TODAYS_STREETS_FROM_CE || kept_town(lat, lon, reach_km, year)
}

/// Whether the streets at `lat`, `lon` (degrees) lay in calendar `year` where today's do, where
/// a city had built there by then.
pub fn todays_plan(lat: f64, lon: f64, year: YearCe) -> bool {
    todays_streets(lat, lon, 0.0, year)
        && !REPLANNED
            .iter()
            .any(|r| year < r.from && km_from(r.at, lat, lon) < r.km)
}

/// Whether the ground at `lat`, `lon` (degrees) was laid out afresh after calendar `since` and by
/// `year`.
pub fn rebuilt_since(lat: f64, lon: f64, since: YearCe, year: YearCe) -> bool {
    REPLANNED
        .iter()
        .any(|r| since < r.from && year >= r.from && km_from(r.at, lat, lon) < r.km)
}

/// Today's streets that were cut through or beside an old town and the year each stood by
/// (`tools/bakers/bake_street_openings.py`): by survey id, or, where one id gathers many short
/// streets, by the id and first point of a piece.
#[derive(serde::Deserialize)]
struct Openings {
    streets: BTreeMap<String, Vec<u64>>,
    pieces: BTreeMap<String, Vec<Piece>>,
}

/// A street's id and the longitude and latitude of a piece's first point.
type Piece = (u64, i32, i32);
type Dated<K> = Vec<(K, YearCe)>;

/// Each key of `years` with its year, in the keys' order.
fn dated<K: Ord + Copy>(years: BTreeMap<String, Vec<K>>) -> Dated<K> {
    let mut dated: Vec<_> = years
        .into_iter()
        .flat_map(|(year, keys)| {
            let year = YearCe(year.parse().expect("a year"));
            keys.into_iter().map(move |key| (key, year))
        })
        .collect();
    dated.sort_unstable_by_key(|&(key, _)| key);
    dated
}

static OPENED: LazyLock<(Dated<u64>, Dated<Piece>)> = LazyLock::new(|| {
    let of: Openings = serde_json::from_str(include_str!(
        "../../../../../data/roads/modern/openings.json"
    ))
    .expect("street openings");
    (dated(of.streets), dated(of.pieces))
});

/// Whether today's street `id`, in the piece that starts at `first` (longitude and latitude in
/// ten-millionths of a degree), had been cut by calendar `year`, where its city had built.
pub fn opened_by(id: u64, first: [i32; 2], year: YearCe) -> bool {
    let (streets, pieces) = &*OPENED;
    let cut = streets
        .binary_search_by_key(&id, |s| s.0)
        .map(|i| streets[i].1)
        .or_else(|_| {
            pieces
                .binary_search_by_key(&(id, first[0], first[1]), |p| p.0)
                .map(|i| pieces[i].1)
        });
    cut.map_or(true, |cut| year >= cut)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rebuilt_centre_takes_todays_streets_only_once_rebuilt() {
        let plan = |lat, lon, year| todays_plan(lat, lon, YearCe(year));
        for year in [1820., 1857., 1900., 1974.] {
            assert!(plan(19.4326, -99.1332, year), "Mexico City {year}");
            assert!(plan(28.6562, 77.2410, year), "Delhi {year}");
        }
        assert!(!plan(19.4326, -99.1332, 1776.));
        let paris = [1820., 1857., 1900.].map(|y| plan(48.8606, 2.3376, y));
        assert_eq!(paris, [false, false, true]);
        // Berlin's old town went; Kreuzberg's streets are the ones it was built with.
        assert!(!plan(52.5190, 13.4080, 1929.) && plan(52.4990, 13.4180, 1929.));
    }

    #[test]
    fn a_kept_town_takes_todays_streets_from_its_own_year() {
        let plan = |lat, lon, year| todays_plan(lat, lon, YearCe(year));
        // Suzhou's Guanqian Street, the south of Nanjing, and the north of its Ming city.
        let (suzhou, south, north) = (
            (31.3130, 120.6230),
            (32.0200, 118.7830),
            (32.0600, 118.7750),
        );
        for (at, before, from) in [
            (suzhou, 1100., 1200.),
            (south, 850., 1200.),
            (north, 1350., 1450.),
        ] {
            assert!(
                !plan(at.0, at.1, before) && plan(at.0, at.1, from),
                "{at:?}"
            );
            assert!(plan(at.0, at.1, 1776.), "{at:?}");
        }
        // Xi'an's Muslim quarter; its north-east was the Manchu city until 1911.
        assert!(!plan(34.2640, 108.9370, 1300.) && plan(34.2640, 108.9370, 1450.));
        assert!(!plan(34.2700, 108.9560, 1776.) && !plan(34.2700, 108.9560, 1900.));
        assert!(plan(34.2700, 108.9560, 1929.));
        // Rome's Campo Marzio; the meadows of Prati were built over from 1883.
        assert!(!plan(41.9035, 12.4780, 1500.) && plan(41.9035, 12.4780, 1776.));
        assert!(!plan(41.9075, 12.4660, 1776.) && plan(41.9075, 12.4660, 1900.));
        // Cairo's Qasaba; the Hilmiyya was still the Pool of the Elephant.
        assert!(!plan(30.0480, 31.2612, 1200.) && plan(30.0480, 31.2612, 1450.));
        assert!(!plan(30.0365, 31.2515, 1857.) && plan(30.0365, 31.2515, 1900.));
        // Seoul's Jongno, and Yongsan, far outside its wall.
        assert!(!plan(37.5702, 126.9910, 1392.) && plan(37.5702, 126.9910, 1450.));
        assert!(!plan(37.5300, 126.9650, 1776.));
        // Kyoto's Karasuma, Delhi's Chawri Bazar and the ground cleared by its fort, Damascus's
        // Straight Street and al-Hariqa, Fez's Talaa Kebira, and Istanbul's Grand Bazaar and Fatih.
        for (at, before, from) in [
            ((35.0050, 135.7595), 1550., 1600.),
            ((28.6506, 77.2300), 1600., 1700.),
            ((28.6520, 77.2360), 1857., 1900.),
            ((33.5092, 36.3110), 1200., 1450.),
            ((33.5096, 36.3019), 1900., 1929.),
            ((34.0640, -4.9790), 1200., 1400.),
            ((41.0107, 28.9681), 1500., 1600.),
            ((41.0190, 28.9480), 1776., 1857.),
        ] {
            assert!(
                !plan(at.0, at.1, before) && plan(at.0, at.1, from),
                "{at:?}"
            );
        }
        assert!(lanes_on_foot(34.0640, -4.9790, YearCe(1776.)));
        assert!(!lanes_on_foot(34.0640, -4.9790, YearCe(1200.)));
        assert!(!lanes_on_foot(33.5092, 36.3110, YearCe(1776.)));
        // Not the Ming palace, nor Hangzhou.
        assert!(!plan(32.0400, 118.8150, 1776.) && !plan(30.2500, 120.1700, 1776.));
        // The streets around a kept town load with it.
        assert!(todays_streets(31.3450, 120.6210, 1.5, YearCe(1450.)));
    }

    #[test]
    fn an_avenue_waits_for_its_year() {
        let (streets, pieces) = &*OPENED;
        assert!(streets.windows(2).all(|w| w[0].0 < w[1].0), "an id twice");
        assert!(pieces.windows(2).all(|w| w[0].0 < w[1].0), "a piece twice");
        // Nanjing's Zhongshan Road.
        let mut of_1929 = streets.iter().filter(|s| s.1 == YearCe(1929.0)).peekable();
        assert!(of_1929.peek().is_some());
        for &(id, _) in of_1929 {
            let cut = |year| opened_by(id, [0, 0], YearCe(year));
            assert!(!cut(1900.) && cut(1929.));
        }
        // Rome's Via dei Fori Imperiali shares its id with older lanes.
        let mut of_1932 = pieces.iter().filter(|p| p.1 == YearCe(1932.0)).peekable();
        assert!(of_1932.peek().is_some());
        for &((id, lon, lat), _) in of_1932 {
            let cut = |year| opened_by(id, [lon, lat], YearCe(year));
            assert!(!cut(1929.) && cut(1932.) && opened_by(id, [0, 0], YearCe(1776.)));
        }
        assert!(opened_by(1, [0, 0], YearCe(1200.)));
    }

    #[test]
    fn every_replanned_town_is_a_recorded_city() {
        let towns = REPLANNED.iter().map(|r| r.at);
        for at in towns.chain(KEPT.iter().map(|k| k.at)) {
            let near = crate::settlement::recorded::shipped_cities()
                .iter()
                .any(|c| {
                    let here = crate::geo::latlon_to_geo(at[0], at[1]).0;
                    c.centre.0.dot(here) > (12.0_f64 / 6371.0).cos()
                });
            assert!(near, "{at:?}");
        }
    }
}
