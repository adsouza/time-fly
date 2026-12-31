//! Colonial occupations worldwide, until independence (Tony, 16 December
//! 2026). A colony reads "<power> occupation" in the state's slot, close up
//! and from high up, and the occupation names the year it began. Dates,
//! scope and sources in data/culture/political/README.md.

use super::territories::{Area, date};

/// The present, when the survey's country records name a point's country.
use crate::deep_time::YearCe;

pub(super) const NOW: YearCe = YearCe(2026.5);

/// Who held a colony, from when, until when.
type Rule = (&'static str, YearCe, YearCe);

/// A present-day country, or a box of it, and who held it as a colony.
type Colony = (&'static str, [f64; 4], &'static [Rule]);

const ALL: [f64; 4] = [-180., -90., 180., 90.];

/// The Acts of Union of England and Scotland took effect.
const UNION: YearCe = date(1707, 5, 1);
/// The Treaty of Mellifont ended the Nine Years' War.
const MELLIFONT: YearCe = date(1603, 3, 30);
/// The Irish Free State was founded.
const FREE_STATE: YearCe = date(1922, 12, 6);

/// The first and third partitions of Poland.
const FIRST_PARTITION: YearCe = date(1772, 8, 5);
const THIRD_PARTITION: YearCe = date(1795, 10, 24);
/// The Treaty of Tilsit made the Duchy of Warsaw and free Danzig.
const DUCHY_OF_WARSAW: YearCe = date(1807, 7, 9);
/// The Treaty of Versailles took effect.
const VERSAILLES: YearCe = date(1920, 1, 10);
/// The Peace of Riga ended the Polish–Soviet War.
const RIGA: YearCe = date(1921, 3, 18);
/// The Soviet invasion of Poland.
const SOVIET_INVASION: YearCe = date(1939, 9, 17);
/// The Soviet Union was founded.
const USSR: YearCe = date(1922, 12, 29);
/// The last Qing emperor abdicated.
const QING_ABDICATION: YearCe = date(1912, 2, 12);
/// The Republic of Turkey was proclaimed.
const REPUBLIC_OF_TURKEY: YearCe = date(1923, 10, 29);
/// Persia asked to be called Iran.
const IRAN: YearCe = date(1935, 3, 21);
/// The Khan of Kalat signed accession to Pakistan.
const KALAT_ACCESSION: YearCe = date(1948, 3, 27);
/// Israel's south Lebanon security zone.
const LEBANON_ZONE: &[Rule] = &[
    ("French", date(1920, 9, 1), date(1943, 11, 22)),
    ("Israeli", date(1985, 6, 10), date(2000, 5, 24)),
];
/// Independence days.
const FINLAND_FREE: YearCe = date(1917, 12, 6);
const LATVIA_FREE: YearCe = date(1918, 11, 18);
const UKRAINE_FREE: YearCe = date(1991, 8, 24);
/// The law of 19 March 1946 made France's old colonies departments.
const DEPARTMENTS: YearCe = date(1946, 3, 19);
/// Ferdinand II's accession in Aragon joined its crown to Castile's.
const ARAGON_CASTILE: YearCe = date(1479, 1, 20);

const fn y(year: u16) -> YearCe {
    YearCe(year as f64)
}

/// Independence days in Africa.
const SENEGAL_FREE: YearCe = date(1960, 8, 20);
const MALI_FREE: YearCe = date(1960, 9, 22);
const NIGERIA_FREE: YearCe = date(1960, 10, 1);
const ANGOLA_FREE: YearCe = date(1975, 11, 11);
/// Biafra surrendered to Nigeria.
const BIAFRA_SURRENDER: YearCe = date(1970, 1, 15);

/// Oromia: Ethiopian from Menelik's conquest of each area, Italian from the
/// fall of Addis Ababa until its liberation.
const fn oromia(from: YearCe) -> [Rule; 3] {
    [
        ("Ethiopian", from, ITALIAN_ETHIOPIA),
        ("Italian", ITALIAN_ETHIOPIA, ETHIOPIA_FREED),
        ("Ethiopian", ETHIOPIA_FREED, YearCe::INFINITY),
    ]
}
const ITALIAN_ETHIOPIA: YearCe = date(1936, 5, 5);
const ETHIOPIA_FREED: YearCe = date(1941, 5, 5);
const OROMIA_JIMMA: &[Rule] = &oromia(y(1932));
const OROMIA_WEST: &[Rule] = &oromia(y(1886));
const OROMIA_SOUTH: &[Rule] = &oromia(y(1897));
const OROMIA_BALE: &[Rule] = &oromia(y(1893));
const OROMIA_HARAR: &[Rule] = &oromia(date(1887, 1, 6));
const OROMIA_ARSI: &[Rule] = &oromia(y(1887));
const OROMIA_SHEWA: &[Rule] = &oromia(y(1881));

/// The Dutch East Indies, from when the Company took each part of them.
const fn indies(from: YearCe) -> [Rule; 5] {
    [
        ("Dutch", from, date(1811, 8, 26)),
        ("British", date(1811, 8, 26), date(1816, 8, 19)),
        ("Dutch", date(1816, 8, 19), date(1942, 3, 8)),
        ("Japanese", date(1942, 3, 8), date(1945, 8, 17)),
        ("Dutch", date(1945, 8, 17), date(1949, 12, 27)),
    ]
}

/// Read in order: a box inside a country comes before the whole country.
const COLONIES: &[Colony] = &[
    // The British Isles (see `isles`): England's conquests, British from
    // the union with Scotland.
    (
        "Wales",
        ALL,
        &[
            ("English", date(1283, 6, 22), UNION),
            ("British", UNION, YearCe::INFINITY),
        ],
    ),
    (
        "the Pale",
        ALL,
        &[
            ("English", date(1171, 10, 17), UNION),
            ("British", UNION, FREE_STATE),
        ],
    ),
    (
        "Ireland",
        ALL,
        &[
            ("English", MELLIFONT, UNION),
            ("British", UNION, FREE_STATE),
        ],
    ),
    (
        "Northern Ireland",
        ALL,
        &[
            ("English", MELLIFONT, UNION),
            ("British", UNION, date(1998, 5, 22)),
        ],
    ),
    // Spain's and France's conquests in Europe (see `parts`), still held.
    (
        "Catalonia",
        ALL,
        &[("Spanish", date(1714, 9, 11), YearCe::INFINITY)],
    ),
    (
        "Valencia",
        ALL,
        &[("Spanish", date(1707, 6, 29), YearCe::INFINITY)],
    ),
    (
        "Majorca",
        ALL,
        &[("Spanish", date(1715, 7, 2), YearCe::INFINITY)],
    ),
    // Menorca changed hands five times in the 18th century's wars.
    (
        "Menorca",
        ALL,
        &[
            ("British", date(1708, 9, 29), date(1756, 6, 29)),
            ("French", date(1756, 6, 29), date(1763, 2, 10)),
            ("British", date(1763, 2, 10), date(1782, 2, 5)),
            ("Spanish", date(1782, 2, 5), date(1798, 11, 16)),
            ("British", date(1798, 11, 16), date(1802, 3, 25)),
            ("Spanish", date(1802, 3, 25), YearCe::INFINITY),
        ],
    ),
    (
        "Navarre",
        ALL,
        &[("Spanish", date(1512, 7, 25), YearCe::INFINITY)],
    ),
    (
        "Basque Country",
        ALL,
        &[("Spanish", date(1876, 7, 21), YearCe::INFINITY)],
    ),
    (
        "Northern Catalonia",
        ALL,
        &[("French", date(1659, 11, 7), YearCe::INFINITY)],
    ),
    (
        "Corsica",
        ALL,
        &[("French", date(1769, 5, 8), YearCe::INFINITY)],
    ),
    // Eastern Europe (see `parts`): the partitions of Poland, the Russian
    // Baltic and Finland, Crimea, Bessarabia, Lombardy–Venetia, and the
    // lands Poland and then the Soviet Union took from Ukrainians and
    // Belarusians.
    (
        "Crimea",
        ALL,
        &[
            ("Russian", date(1783, 4, 19), USSR),
            ("Soviet", USSR, UKRAINE_FREE),
        ],
    ),
    (
        "Eastern Galicia",
        ALL,
        &[
            ("Austrian", FIRST_PARTITION, date(1918, 11, 1)),
            ("Polish", date(1919, 7, 17), SOVIET_INVASION),
            ("Soviet", SOVIET_INVASION, date(1941, 6, 30)),
            ("German", date(1941, 6, 30), date(1944, 7, 27)),
            ("Soviet", date(1944, 7, 27), UKRAINE_FREE),
        ],
    ),
    (
        "Volhynia",
        ALL,
        &[
            ("Russian", THIRD_PARTITION, date(1915, 9, 1)),
            ("Polish", RIGA, SOVIET_INVASION),
            ("Soviet", SOVIET_INVASION, date(1941, 6, 25)),
            ("German", date(1941, 6, 25), date(1944, 2, 2)),
            ("Soviet", date(1944, 2, 2), UKRAINE_FREE),
        ],
    ),
    (
        "Western Belarus",
        ALL,
        &[
            ("Russian", THIRD_PARTITION, date(1915, 9, 1)),
            ("Polish", RIGA, SOVIET_INVASION),
            ("Soviet", SOVIET_INVASION, date(1941, 6, 22)),
            ("German", date(1941, 6, 22), date(1944, 7, 16)),
            ("Soviet", date(1944, 7, 16), date(1991, 8, 25)),
        ],
    ),
    // Kraków was Austrian north of the Vistula only from the third
    // partition, then in the Duchy of Warsaw and a free city until 1846.
    (
        "Kraków",
        ALL,
        &[
            ("Austrian", THIRD_PARTITION, date(1809, 10, 14)),
            ("Austrian", date(1846, 11, 16), date(1918, 10, 31)),
        ],
    ),
    (
        "Galicia",
        ALL,
        &[("Austrian", FIRST_PARTITION, date(1918, 10, 31))],
    ),
    (
        "Congress Poland",
        ALL,
        &[("Russian", date(1815, 6, 9), date(1915, 8, 5))],
    ),
    (
        "Gdańsk",
        ALL,
        &[
            ("Prussian", date(1793, 4, 4), DUCHY_OF_WARSAW),
            ("Prussian", date(1814, 1, 2), VERSAILLES),
        ],
    ),
    (
        "Pomerelia",
        ALL,
        &[("Prussian", FIRST_PARTITION, VERSAILLES)],
    ),
    (
        "Greater Poland",
        ALL,
        &[
            ("Prussian", date(1793, 1, 23), DUCHY_OF_WARSAW),
            ("Prussian", date(1815, 6, 9), date(1919, 2, 16)),
        ],
    ),
    (
        "Bessarabia",
        ALL,
        &[
            ("Russian", date(1812, 5, 28), date(1918, 4, 9)),
            ("Soviet", date(1940, 6, 28), date(1941, 7, 16)),
            ("Soviet", date(1944, 8, 24), date(1991, 8, 27)),
        ],
    ),
    (
        "Lithuania",
        ALL,
        &[("Russian", THIRD_PARTITION, date(1915, 9, 19))],
    ),
    (
        "Courland",
        ALL,
        &[("Russian", date(1795, 3, 28), LATVIA_FREE)],
    ),
    (
        "Livonia",
        ALL,
        &[("Russian", date(1710, 7, 4), LATVIA_FREE)],
    ),
    ("Latgale", ALL, &[("Russian", FIRST_PARTITION, LATVIA_FREE)]),
    (
        "Estonia",
        ALL,
        &[("Russian", date(1710, 9, 29), date(1918, 2, 24))],
    ),
    (
        "Old Finland",
        ALL,
        &[("Russian", date(1743, 8, 18), FINLAND_FREE)],
    ),
    (
        "Finland",
        ALL,
        &[("Russian", date(1809, 9, 17), FINLAND_FREE)],
    ),
    (
        "Lombardy",
        ALL,
        &[("Austrian", date(1815, 6, 9), date(1859, 7, 12))],
    ),
    (
        "Venetia",
        ALL,
        &[("Austrian", date(1815, 6, 9), date(1866, 10, 19))],
    ),
    // Southern Europe (see `parts`): Spanish Naples, Aragonese and Spanish
    // Sardinia, Venetian Crete (Cyprus is with the British rows), British
    // Gibraltar until its referendum and Italian South Tyrol until its
    // autonomy statute.
    (
        "Naples",
        ALL,
        &[("Spanish", date(1503, 5, 16), date(1707, 7, 7))],
    ),
    // Austria took Sardinia in the War of the Spanish Succession and Spain
    // took it back before it passed to Savoy.
    (
        "Sardinia",
        ALL,
        &[
            ("Aragonese", date(1323, 6, 13), ARAGON_CASTILE),
            ("Spanish", ARAGON_CASTILE, y(1708)),
            ("Austrian", y(1708), y(1717)),
            ("Spanish", y(1717), date(1720, 8, 8)),
        ],
    ),
    ("Crete", ALL, &[("Venetian", y(1211), date(1669, 9, 27))]),
    (
        "Gibraltar",
        ALL,
        &[("British", date(1704, 8, 4), date(1967, 9, 10))],
    ),
    (
        "South Tyrol",
        ALL,
        &[("Italian", date(1919, 9, 10), date(1972, 1, 20))],
    ),
    // Overseas lands France and the United States still hold (see
    // `parts`), until the settlement their own people accepted: the 1946
    // departments, Mayotte's 1976 vote, New Caledonia's 1998 vote on the
    // Nouméa Accord, French Polynesia's 1958 vote and Puerto Rico's 1952
    // commonwealth. Portugal held French Guiana from 1809 to 1817.
    (
        "French Guiana",
        ALL,
        &[
            ("French", y(1664), date(1809, 1, 12)),
            ("Portuguese", date(1809, 1, 12), date(1817, 11, 8)),
            ("French", date(1817, 11, 8), DEPARTMENTS),
        ],
    ),
    (
        "Guadeloupe",
        ALL,
        &[("French", date(1635, 6, 28), DEPARTMENTS)],
    ),
    (
        "Martinique",
        ALL,
        &[("French", date(1635, 9, 15), DEPARTMENTS)],
    ),
    ("Réunion", ALL, &[("French", y(1665), DEPARTMENTS)]),
    (
        "Mayotte",
        ALL,
        &[("French", date(1841, 4, 25), date(1976, 2, 8))],
    ),
    (
        "New Caledonia",
        ALL,
        &[("French", date(1853, 9, 24), date(1998, 11, 8))],
    ),
    (
        "French Polynesia",
        ALL,
        &[("French", date(1842, 9, 9), date(1958, 9, 28))],
    ),
    (
        "Puerto Rico",
        ALL,
        &[
            ("Spanish", date(1508, 8, 12), date(1898, 10, 18)),
            ("US", date(1898, 10, 18), date(1952, 7, 25)),
        ],
    ),
    // The Italian Dodecanese, German after Italy's armistice, then under
    // British administration until Greece took it over.
    (
        "Dodecanese",
        ALL,
        &[
            ("Italian", date(1912, 5, 4), date(1943, 9, 11)),
            ("German", date(1943, 9, 11), date(1945, 5, 9)),
            ("British", date(1945, 5, 9), date(1947, 3, 31)),
        ],
    ),
    // North Africa and the Horn.
    // Spanish Oran and Mers-el-Kébir; the Sahara from the French conquest
    // of In Salah and the Hoggar.
    (
        "Algeria",
        [-0.8, 35.6, -0.5, 35.8],
        &[
            ("Spanish", date(1509, 5, 17), date(1708, 1, 20)),
            ("Spanish", date(1732, 7, 1), date(1792, 2, 29)),
            ("French", date(1830, 7, 5), date(1962, 7, 5)),
        ],
    ),
    (
        "Algeria",
        [-9., 18.9, 12., 27.],
        &[("French", date(1902, 5, 7), date(1962, 7, 5))],
    ),
    (
        "Algeria",
        [-9., 27., 12., 29.5],
        &[("French", date(1900, 1, 5), date(1962, 7, 5))],
    ),
    (
        "Algeria",
        ALL,
        &[("French", date(1830, 7, 5), date(1962, 7, 5))],
    ),
    (
        "Tunisia",
        ALL,
        &[("French", date(1881, 5, 12), date(1956, 3, 20))],
    ),
    // Ceuta, Portuguese from its conquest and Spanish from the Treaty of
    // Lisbon; Melilla, Spanish since 1497. Both still held.
    (
        "Ceuta",
        ALL,
        &[
            ("Portuguese", date(1415, 8, 21), date(1668, 2, 13)),
            ("Spanish", date(1668, 2, 13), YearCe::INFINITY),
        ],
    ),
    (
        "Melilla",
        ALL,
        &[("Spanish", date(1497, 9, 17), YearCe::INFINITY)],
    ),
    // The Tangier International Zone, which Spain held during the war;
    // the Spanish protectorate's northern zone, then the French one.
    (
        "Morocco",
        [-6., 35.55, -5.6, 35.85],
        &[("Spanish", date(1940, 6, 14), date(1945, 10, 11))],
    ),
    (
        "Morocco",
        [-6.1, 34.75, -1.9, 35.95],
        &[("Spanish", date(1912, 11, 27), date(1956, 4, 7))],
    ),
    (
        "Morocco",
        ALL,
        &[("French", date(1912, 3, 30), date(1956, 3, 2))],
    ),
    // Spanish Tripoli, until Charles V gave it to the Knights of St John.
    (
        "Libya",
        [13., 32.7, 13.4, 33.],
        &[
            ("Spanish", date(1510, 7, 25), date(1530, 3, 24)),
            ("Italian", date(1911, 10, 5), date(1943, 1, 23)),
            ("British", date(1943, 1, 23), date(1951, 12, 24)),
        ],
    ),
    (
        "Libya",
        ALL,
        &[
            ("Italian", date(1911, 10, 5), date(1943, 1, 23)),
            ("British", date(1943, 1, 23), date(1951, 12, 24)),
        ],
    ),
    (
        "Egypt",
        ALL,
        &[("British", date(1882, 9, 13), date(1922, 2, 28))],
    ),
    // Egypt's Sudan from the Funj surrender at Sennar until the fall of
    // Khartoum to the Mahdi; Darfur from Manawashi until Slatin's
    // surrender, and British only after Ali Dinar's fall.
    (
        "Sudan",
        [21.8, 9.5, 27.9, 20.],
        &[
            ("Egyptian", date(1874, 10, 24), date(1883, 12, 23)),
            ("British", date(1916, 11, 6), date(1956, 1, 1)),
        ],
    ),
    (
        "Sudan",
        ALL,
        &[
            ("Egyptian", date(1821, 6, 14), date(1885, 1, 26)),
            ("British", date(1899, 1, 19), date(1956, 1, 1)),
        ],
    ),
    // The south under Khartoum from independence to its own in 2011.
    (
        "South Sudan",
        ALL,
        &[
            ("British", date(1899, 1, 19), date(1956, 1, 1)),
            ("Sudanese", date(1956, 1, 1), date(2011, 7, 9)),
        ],
    ),
    // Ethiopia ended the UN federation and annexed Eritrea; the EPLF took
    // Asmara on 24 May 1991.
    (
        "Eritrea",
        ALL,
        &[
            ("Italian", date(1890, 1, 1), date(1941, 4, 1)),
            ("British", date(1941, 4, 1), date(1952, 9, 15)),
            ("Ethiopian", date(1962, 11, 14), date(1991, 5, 24)),
        ],
    ),
    // Menelik's raids took the Ogaden in the 1890s; it stayed under British
    // military administration until 1948, and Ethiopia has held it since.
    (
        "Ogaden",
        ALL,
        &[
            ("Ethiopian", y(1891), date(1936, 5, 5)),
            ("Italian", date(1936, 5, 5), date(1941, 3, 17)),
            ("British", date(1941, 3, 17), date(1948, 9, 23)),
            ("Ethiopian", date(1948, 9, 23), YearCe::INFINITY),
        ],
    ),
    // Menelik's conquest of the Oromo, by area: Jimma, a tributary from
    // 1882, until its annexation; Wellega and Illubabor (Gobana's
    // campaigns); Borana and Guji; Bale; Hararghe from Chelenqo; Arsi;
    // the Shewan lands from Menelik's first southern campaign.
    ("Oromia", [36.2, 7.3, 37.3, 8.2], OROMIA_JIMMA),
    ("Oromia", [34., 7., 37.3, 10.5], OROMIA_WEST),
    ("Oromia", [36.5, 3.4, 42.5, 6.], OROMIA_SOUTH),
    ("Oromia", [39., 6., 42.5, 7.6], OROMIA_BALE),
    ("Oromia", [40.3, 7.6, 43.5, 10.5], OROMIA_HARAR),
    ("Oromia", [38.3, 6., 40.3, 8.6], OROMIA_ARSI),
    ("Oromia", ALL, OROMIA_SHEWA),
    (
        "Ethiopia (1993-)",
        ALL,
        &[("Italian", date(1936, 5, 5), date(1941, 5, 5))],
    ),
    // British Somaliland in the north (see `parts`), Italian Somaliland in
    // the south.
    (
        "British Somaliland",
        ALL,
        &[("British", date(1884, 7, 20), date(1960, 6, 26))],
    ),
    (
        "Somalia",
        ALL,
        &[
            ("Italian", date(1889, 2, 9), date(1941, 2, 25)),
            ("British", date(1941, 2, 25), date(1950, 4, 1)),
            ("Italian", date(1950, 4, 1), date(1960, 7, 1)),
        ],
    ),
    (
        "Djibouti",
        ALL,
        &[("French", date(1862, 3, 11), date(1977, 6, 27))],
    ),
    // West Africa.
    (
        "Mauritania",
        ALL,
        &[("French", date(1903, 12, 27), date(1960, 11, 28))],
    ),
    // The Casamance, held by Senegal since independence.
    (
        "Casamance",
        ALL,
        &[
            ("Portuguese", y(1645), date(1888, 4, 22)),
            ("French", date(1888, 4, 22), SENEGAL_FREE),
            ("Senegalese", SENEGAL_FREE, YearCe::INFINITY),
        ],
    ),
    // Portuguese Ziguinchor until the convention of 1886 took effect.
    (
        "Senegal",
        [-16.8, 12.3, -13.6, 13.05],
        &[
            ("Portuguese", y(1645), date(1888, 4, 22)),
            ("French", date(1888, 4, 22), SENEGAL_FREE),
        ],
    ),
    ("Senegal", ALL, &[("French", y(1659), SENEGAL_FREE)]),
    (
        "The Gambia",
        ALL,
        &[("British", date(1816, 4, 23), date(1965, 2, 18))],
    ),
    (
        "Guinea-Bissau",
        ALL,
        &[("Portuguese", y(1588), date(1974, 9, 10))],
    ),
    ("Guinea", ALL, &[("French", y(1882), date(1958, 10, 2))]),
    (
        "Sierra Leone",
        ALL,
        &[("British", date(1808, 1, 1), date(1961, 4, 27))],
    ),
    (
        "Ivory Coast",
        ALL,
        &[("French", date(1893, 3, 10), date(1960, 8, 7))],
    ),
    // The Northern Territories protectorate from 1901.
    (
        "Ghana",
        [-3.3, 8.2, 0.6, 11.2],
        &[("British", date(1901, 1, 1), date(1957, 3, 6))],
    ),
    ("Ghana", ALL, &[("British", y(1821), date(1957, 3, 6))]),
    (
        "Togo",
        ALL,
        &[
            ("German", date(1884, 7, 5), date(1914, 8, 26)),
            ("French", date(1914, 8, 26), date(1960, 4, 27)),
        ],
    ),
    (
        "Benin",
        ALL,
        &[("French", date(1894, 1, 15), date(1960, 8, 1))],
    ),
    (
        "Burkina Faso",
        ALL,
        &[("French", y(1896), date(1960, 8, 5))],
    ),
    // Azawad from the French arrival at Timbuktu, held by Mali since.
    (
        "Azawad",
        ALL,
        &[
            ("French", date(1894, 1, 10), MALI_FREE),
            ("Malian", MALI_FREE, YearCe::INFINITY),
        ],
    ),
    ("Mali", ALL, &[("French", date(1892, 8, 18), MALI_FREE)]),
    ("Niger", ALL, &[("French", y(1900), date(1960, 8, 3))]),
    // Lagos from its annexation, the Oil Rivers from 1885, Yorubaland
    // from 1893, the rest from the protectorates of 1900.
    // Biafra surrendered on 15 January 1970.
    (
        "Biafra",
        [5., 4.2, 9., 5.5],
        &[
            ("British", date(1885, 6, 5), NIGERIA_FREE),
            ("Nigerian", BIAFRA_SURRENDER, YearCe::INFINITY),
        ],
    ),
    (
        "Biafra",
        ALL,
        &[
            ("British", date(1900, 1, 1), NIGERIA_FREE),
            ("Nigerian", BIAFRA_SURRENDER, YearCe::INFINITY),
        ],
    ),
    // Dikwa's Bornu, German Kamerun until the war.
    (
        "Nigeria",
        [13.6, 11., 14.7, 12.6],
        &[
            ("German", date(1902, 2, 1), date(1916, 2, 18)),
            ("British", date(1916, 2, 18), NIGERIA_FREE),
        ],
    ),
    (
        "Nigeria",
        [3.2, 6.35, 3.6, 6.65],
        &[("British", date(1861, 8, 6), NIGERIA_FREE)],
    ),
    (
        "Nigeria",
        [5., 4.2, 9., 5.5],
        &[("British", date(1885, 6, 5), NIGERIA_FREE)],
    ),
    (
        "Nigeria",
        [2.6, 6.3, 6., 9.],
        &[("British", y(1893), NIGERIA_FREE)],
    ),
    (
        "Nigeria",
        ALL,
        &[("British", date(1900, 1, 1), NIGERIA_FREE)],
    ),
    // Central Africa. The British Southern Cameroons joined Cameroon in 1961.
    (
        "Southern Cameroons",
        ALL,
        &[
            ("German", date(1884, 7, 14), date(1916, 2, 18)),
            ("British", date(1916, 2, 18), date(1961, 10, 1)),
        ],
    ),
    (
        "Cameroon",
        ALL,
        &[
            ("German", date(1884, 7, 14), date(1916, 2, 18)),
            ("French", date(1916, 2, 18), date(1960, 1, 1)),
        ],
    ),
    (
        "Chad",
        ALL,
        &[("French", date(1900, 4, 22), date(1960, 8, 11))],
    ),
    (
        "Central African Republic",
        ALL,
        &[("French", y(1889), date(1960, 8, 13))],
    ),
    (
        "Gabon",
        ALL,
        &[("French", date(1839, 2, 9), date(1960, 8, 17))],
    ),
    (
        "Republic of the Congo",
        ALL,
        &[("French", date(1880, 9, 10), date(1960, 8, 15))],
    ),
    // Leopold II's Congo Free State, then the Belgian Congo.
    (
        "Democratic Republic of the Congo",
        ALL,
        &[("Belgian", date(1885, 7, 1), date(1960, 6, 30))],
    ),
    // Río Muni from the Treaty of Paris.
    (
        "Equatorial Guinea",
        [9.3, 0.9, 11.4, 2.4],
        &[("Spanish", date(1900, 6, 27), date(1968, 10, 12))],
    ),
    (
        "Equatorial Guinea",
        ALL,
        &[("Spanish", y(1778), date(1968, 10, 12))],
    ),
    (
        "São Tomé and Príncipe",
        ALL,
        &[("Portuguese", y(1493), date(1975, 7, 12))],
    ),
    (
        "Cape Verde",
        ALL,
        &[("Portuguese", y(1462), date(1975, 7, 5))],
    ),
    // Cabinda, a protectorate of its own under the Treaty of Simulambuco,
    // held by Angola since independence.
    (
        "Cabinda",
        ALL,
        &[
            ("Portuguese", date(1885, 2, 1), ANGOLA_FREE),
            ("Angolan", ANGOLA_FREE, YearCe::INFINITY),
        ],
    ),
    // Kongo's own kingdom, and Ndongo's until its capital fell; then the rest from Luanda.
    (
        "Angola",
        [13.4, -7.2, 16.6, -5.7],
        &[("Portuguese", y(1888), ANGOLA_FREE)],
    ),
    (
        "Angola",
        [15.0, -10.3, 16.4, -8.8],
        &[("Portuguese", y(1671), ANGOLA_FREE)],
    ),
    ("Angola", ALL, &[("Portuguese", y(1575), ANGOLA_FREE)]),
    // East Africa.
    (
        "Kenya",
        [39.55, -4.15, 39.75, -3.95],
        &[
            ("Portuguese", y(1593), date(1698, 12, 13)),
            ("Portuguese", date(1728, 3, 12), date(1729, 11, 26)),
            ("British", date(1888, 9, 3), date(1963, 12, 12)),
        ],
    ),
    (
        "Kenya",
        ALL,
        &[("British", date(1888, 9, 3), date(1963, 12, 12))],
    ),
    (
        "Uganda",
        ALL,
        &[("British", date(1894, 6, 18), date(1962, 10, 9))],
    ),
    (
        "Tanzania",
        [39., -6.6, 40., -4.8],
        &[("British", date(1890, 11, 4), date(1963, 12, 10))],
    ),
    (
        "Tanzania",
        ALL,
        &[
            ("German", date(1885, 2, 27), date(1916, 9, 4)),
            ("British", date(1916, 9, 4), date(1961, 12, 9)),
        ],
    ),
    (
        "Rwanda",
        ALL,
        &[
            ("German", y(1897), date(1916, 5, 6)),
            ("Belgian", date(1916, 5, 6), date(1962, 7, 1)),
        ],
    ),
    (
        "Burundi",
        ALL,
        &[
            ("German", y(1897), date(1916, 6, 17)),
            ("Belgian", date(1916, 6, 17), date(1962, 7, 1)),
        ],
    ),
    (
        "Nosy Be",
        ALL,
        &[("French", date(1841, 3, 5), date(1960, 6, 26))],
    ),
    (
        "Madagascar",
        ALL,
        &[("French", date(1895, 9, 30), date(1960, 6, 26))],
    ),
    (
        "Comoros",
        ALL,
        &[("French", date(1886, 1, 6), date(1975, 7, 6))],
    ),
    (
        "Mauritius",
        ALL,
        &[
            ("Dutch", y(1638), y(1710)),
            ("French", y(1715), date(1810, 12, 3)),
            ("British", date(1810, 12, 3), date(1968, 3, 12)),
        ],
    ),
    // The Chagos, French from the first plantations, British from the
    // Treaty of Paris; Britain still holds them.
    (
        "Chagos",
        ALL,
        &[
            ("French", y(1783), date(1814, 5, 30)),
            ("British", date(1814, 5, 30), YearCe::INFINITY),
        ],
    ),
    (
        "Seychelles",
        ALL,
        &[
            ("French", y(1770), date(1814, 5, 30)),
            ("British", date(1814, 5, 30), date(1976, 6, 29)),
        ],
    ),
    // Southern Africa.
    ("Zambia", ALL, &[("British", y(1891), date(1964, 10, 24))]),
    (
        "Malawi",
        ALL,
        &[("British", date(1891, 5, 14), date(1964, 7, 6))],
    ),
    (
        "Zimbabwe",
        ALL,
        &[
            ("British", date(1890, 9, 12), date(1965, 11, 11)),
            ("Rhodesian", date(1965, 11, 11), date(1980, 4, 18)),
        ],
    ),
    // Lourenço Marques from 1787; the Gaza kingdom from Gungunhana's
    // capture.
    (
        "Mozambique",
        [32.3, -26.2, 32.8, -25.7],
        &[("Portuguese", y(1787), date(1975, 6, 25))],
    ),
    (
        "Mozambique",
        [30., -27., 34.9, -21.],
        &[("Portuguese", date(1895, 12, 28), date(1975, 6, 25))],
    ),
    (
        "Mozambique",
        ALL,
        &[("Portuguese", y(1505), date(1975, 6, 25))],
    ),
    (
        "Botswana",
        ALL,
        &[("British", date(1885, 3, 31), date(1966, 9, 30))],
    ),
    (
        "Lesotho",
        ALL,
        &[("British", date(1868, 3, 12), date(1966, 10, 4))],
    ),
    ("Eswatini", ALL, &[("British", y(1903), date(1968, 9, 6))]),
    // British Walvis Bay, handed to Namibia in 1994.
    (
        "Namibia",
        [14.35, -23.2, 14.7, -22.75],
        &[
            ("British", date(1878, 3, 12), date(1910, 5, 31)),
            ("South African", date(1910, 5, 31), date(1994, 3, 1)),
        ],
    ),
    (
        "Namibia",
        ALL,
        &[
            ("German", date(1884, 8, 7), date(1915, 7, 9)),
            ("South African", date(1915, 7, 9), date(1990, 3, 21)),
        ],
    ),
    // The western Cape from 1652; the Batavian Republic's Cape (1803–06)
    // reads Dutch with the VOC's. Natal from 1843, the Boer republics from
    // the British conquest of 1900, the rest of the Cape from 1806.
    (
        "South Africa",
        [17.5, -34.9, 21., -31.5],
        &[
            ("Dutch", date(1652, 4, 6), date(1795, 9, 16)),
            ("British", date(1795, 9, 16), date(1803, 2, 21)),
            ("Dutch", date(1803, 2, 21), date(1806, 1, 18)),
            ("British", date(1806, 1, 18), date(1910, 5, 31)),
            ("South African", date(1910, 5, 31), date(1994, 4, 27)),
        ],
    ),
    (
        "South Africa",
        [29., -31.1, 32.95, -26.8],
        &[
            ("British", date(1843, 5, 12), date(1910, 5, 31)),
            ("South African", date(1910, 5, 31), date(1994, 4, 27)),
        ],
    ),
    (
        "South Africa",
        [24.5, -30.7, 32.1, -22.1],
        &[
            ("British", date(1900, 6, 5), date(1910, 5, 31)),
            ("South African", date(1910, 5, 31), date(1994, 4, 27)),
        ],
    ),
    (
        "South Africa",
        ALL,
        &[
            ("British", date(1806, 1, 18), date(1910, 5, 31)),
            ("South African", date(1910, 5, 31), date(1994, 4, 27)),
        ],
    ),
    // West and South Asia.
    (
        "Palestine",
        ALL,
        &[("British", date(1917, 12, 9), date(1948, 5, 14))],
    ),
    (
        "Israel",
        ALL,
        &[("British", date(1917, 12, 9), date(1948, 5, 14))],
    ),
    (
        "Cyprus",
        ALL,
        &[
            ("Venetian", date(1489, 2, 26), date(1571, 8, 5)),
            ("British", date(1878, 7, 4), date(1960, 8, 16)),
        ],
    ),
    (
        "Malta",
        ALL,
        &[
            ("French", date(1798, 6, 12), date(1800, 9, 5)),
            ("British", date(1800, 9, 5), date(1964, 9, 21)),
        ],
    ),
    (
        "Syria",
        ALL,
        &[("French", date(1920, 7, 24), date(1946, 4, 17))],
    ),
    // The Sanjak of Alexandretta, French with Syria until it joined Turkey.
    (
        "Hatay",
        ALL,
        &[("French", date(1920, 7, 24), date(1939, 7, 23))],
    ),
    // Israel's security zone in the south, from the 1985 withdrawal to the
    // pull-out of May 2000: the Naqoura strip, Bint Jbeil and Marjayoun, and
    // Jezzine.
    ("Lebanon", [35.1, 33.05, 35.35, 33.2], LEBANON_ZONE),
    ("Lebanon", [35.35, 33.05, 35.85, 33.45], LEBANON_ZONE),
    ("Lebanon", [35.5, 33.45, 35.7, 33.6], LEBANON_ZONE),
    (
        "Lebanon",
        ALL,
        &[("French", date(1920, 9, 1), date(1943, 11, 22))],
    ),
    (
        "Iraq",
        ALL,
        &[("British", date(1917, 3, 11), date(1932, 10, 3))],
    ),
    (
        "Jordan",
        ALL,
        &[("British", date(1921, 4, 11), date(1946, 5, 25))],
    ),
    // Russian and then Soviet rule in the Caucasus: Kartli-Kakheti annexed
    // in 1801, Imereti in 1810, Abkhazia in 1864 and Adjara in 1878; Erivan
    // and Nakhchivan by the Treaty of Turkmenchay; Baku in 1806. The Red
    // Army ended the three republics in 1920 and 1921; each declared
    // independence again in 1991.
    (
        "Georgia",
        [41.5, 41.3, 42.6, 41.9],
        &[
            ("Russian", date(1878, 8, 25), date(1918, 5, 26)),
            ("Soviet", date(1921, 3, 19), date(1991, 4, 9)),
        ],
    ),
    (
        "Georgia",
        [40., 42.4, 42.2, 43.6],
        &[
            ("Russian", y(1864), date(1918, 5, 26)),
            ("Soviet", date(1921, 3, 4), date(1991, 4, 9)),
        ],
    ),
    (
        "Georgia",
        [41.5, 41.9, 43.6, 43.],
        &[
            ("Russian", y(1810), date(1918, 5, 26)),
            ("Soviet", date(1921, 3, 10), date(1991, 4, 9)),
        ],
    ),
    (
        "Georgia",
        ALL,
        &[
            ("Russian", date(1801, 9, 12), date(1918, 5, 26)),
            ("Soviet", date(1921, 2, 25), date(1991, 4, 9)),
        ],
    ),
    (
        "Armenia",
        ALL,
        &[
            ("Russian", date(1828, 2, 22), date(1918, 5, 28)),
            ("Soviet", date(1920, 12, 2), date(1991, 9, 21)),
        ],
    ),
    (
        "Azerbaijan",
        [44.7, 38.8, 46.7, 39.8],
        &[
            ("Russian", date(1828, 2, 22), date(1918, 5, 28)),
            ("Soviet", date(1920, 7, 28), date(1991, 10, 18)),
        ],
    ),
    (
        "Azerbaijan",
        ALL,
        &[
            ("Russian", date(1806, 10, 3), date(1918, 5, 28)),
            ("Soviet", date(1920, 4, 28), date(1991, 10, 18)),
        ],
    ),
    // The Kazakh steppe from the abolition of the khans (the Middle Zhuz in
    // 1822, the Junior in 1824, the Senior in 1848) and the Syr Darya forts
    // taken from Kokand in 1864; Turkestan from the fall of Tashkent (1865),
    // Samarkand (1868), Kokand (1876) and Geok Tepe (1881). Khiva and
    // Bukhara kept their rulers under Russian protection until the Red Army
    // took them in 1920. Soviet from the Union treaty to independence.
    (
        "Kazakhstan",
        [65.5, 40.5, 71.5, 44.2],
        &[
            ("Russian", date(1864, 9, 22), USSR),
            ("Soviet", USSR, date(1991, 12, 16)),
        ],
    ),
    (
        "Kazakhstan",
        [74., 42., 85.5, 46.5],
        &[
            ("Russian", y(1848), USSR),
            ("Soviet", USSR, date(1991, 12, 16)),
        ],
    ),
    (
        "Kazakhstan",
        [46.5, 40.5, 61., 52.],
        &[
            ("Russian", y(1824), USSR),
            ("Soviet", USSR, date(1991, 12, 16)),
        ],
    ),
    (
        "Kazakhstan",
        ALL,
        &[
            ("Russian", date(1822, 7, 22), USSR),
            ("Soviet", USSR, date(1991, 12, 16)),
        ],
    ),
    (
        "Uzbekistan",
        [55.9, 40.6, 62.3, 45.6],
        &[("Soviet", date(1920, 2, 2), date(1991, 8, 31))],
    ),
    (
        "Uzbekistan",
        [68.5, 40.4, 71., 42.],
        &[
            ("Russian", date(1865, 6, 29), USSR),
            ("Soviet", USSR, date(1991, 8, 31)),
        ],
    ),
    (
        "Uzbekistan",
        [65.5, 39., 68.3, 40.2],
        &[
            ("Russian", date(1868, 5, 14), USSR),
            ("Soviet", USSR, date(1991, 8, 31)),
        ],
    ),
    (
        "Uzbekistan",
        [70.5, 40., 73.2, 41.6],
        &[
            ("Russian", date(1876, 2, 19), USSR),
            ("Soviet", USSR, date(1991, 8, 31)),
        ],
    ),
    (
        "Uzbekistan",
        ALL,
        &[("Soviet", date(1920, 9, 2), date(1991, 8, 31))],
    ),
    (
        "Turkmenistan",
        [52.5, 39., 54.5, 41.],
        &[
            ("Russian", y(1869), USSR),
            ("Soviet", USSR, date(1991, 10, 27)),
        ],
    ),
    (
        "Turkmenistan",
        [57.5, 40.8, 61.5, 42.8],
        &[("Soviet", date(1920, 2, 2), date(1991, 10, 27))],
    ),
    (
        "Turkmenistan",
        [60.5, 35.5, 64.5, 38.8],
        &[
            ("Russian", date(1884, 1, 31), USSR),
            ("Soviet", USSR, date(1991, 10, 27)),
        ],
    ),
    (
        "Turkmenistan",
        ALL,
        &[
            ("Russian", date(1881, 1, 24), USSR),
            ("Soviet", USSR, date(1991, 10, 27)),
        ],
    ),
    (
        "Kyrgyzstan",
        [73., 42.2, 76.5, 43.3],
        &[
            ("Russian", y(1862), USSR),
            ("Soviet", USSR, date(1991, 8, 31)),
        ],
    ),
    (
        "Kyrgyzstan",
        [76.5, 41.5, 80.3, 43.3],
        &[
            ("Russian", y(1855), USSR),
            ("Soviet", USSR, date(1991, 8, 31)),
        ],
    ),
    (
        "Kyrgyzstan",
        ALL,
        &[
            ("Russian", date(1876, 2, 19), USSR),
            ("Soviet", USSR, date(1991, 8, 31)),
        ],
    ),
    (
        "Tajikistan",
        [68.5, 39.8, 71., 41.1],
        &[
            ("Russian", date(1866, 5, 24), USSR),
            ("Soviet", USSR, date(1991, 9, 9)),
        ],
    ),
    (
        "Tajikistan",
        [70., 36.6, 75.2, 39.5],
        &[
            ("Russian", date(1895, 3, 11), USSR),
            ("Soviet", USSR, date(1991, 9, 9)),
        ],
    ),
    (
        "Tajikistan",
        ALL,
        &[("Soviet", date(1920, 9, 2), date(1991, 9, 9))],
    ),
    // Aden from its capture; the western protectorate from 1872 and the
    // Hadhramaut from the Qu'aiti treaty of 1888. Sana'a, Ta'izz and Marib
    // were the imams' and the Ottomans', never British.
    (
        "Yemen",
        [44.8, 12.6, 45.25, 12.95],
        &[("British", date(1839, 1, 19), date(1967, 11, 30))],
    ),
    (
        "Yemen",
        [43.3, 12., 46., 13.4],
        &[("British", y(1872), date(1967, 11, 30))],
    ),
    (
        "Yemen",
        [46., 12., 53.2, 16.5],
        &[("British", date(1888, 5, 1), date(1967, 11, 30))],
    ),
    (
        "Kuwait",
        ALL,
        &[
            ("British", date(1899, 1, 23), date(1961, 6, 19)),
            ("Iraqi", date(1990, 8, 2), date(1991, 2, 26)),
        ],
    ),
    // Portuguese Bahrain from the conquest of 1521 until Persia took it in
    // 1602; Hormuz from Albuquerque's second siege to the Anglo-Persian
    // capture; Muscat and Sohar until the Ya'rubid imams retook them.
    (
        "Bahrain",
        ALL,
        &[
            ("Portuguese", y(1521), y(1602)),
            ("British", y(1861), date(1971, 8, 15)),
        ],
    ),
    (
        "Iran",
        [56.2, 26.9, 56.6, 27.2],
        &[("Portuguese", y(1515), date(1622, 5, 3))],
    ),
    (
        "Oman",
        [58.2, 23.3, 59., 23.8],
        &[("Portuguese", y(1507), date(1650, 1, 26))],
    ),
    (
        "Oman",
        [56.5, 24.2, 56.9, 24.5],
        &[("Portuguese", y(1507), y(1643))],
    ),
    (
        "Qatar",
        ALL,
        &[("British", date(1916, 11, 3), date(1971, 9, 3))],
    ),
    (
        "United Arab Emirates",
        ALL,
        &[("British", y(1820), date(1971, 12, 2))],
    ),
    // Portuguese and French India, Bombay and Madras, then British India; the Sikhs' Punjab
    // only from its annexation.
    (
        "India",
        [73.6, 31., 76.6, 33.2],
        &[("British", date(1849, 3, 29), date(1947, 8, 15))],
    ),
    (
        "India",
        [73.6, 14.85, 74.4, 15.85],
        &[("Portuguese", date(1510, 11, 25), date(1961, 12, 19))],
    ),
    (
        "India",
        [72.75, 20.3, 72.95, 20.5],
        &[("Portuguese", y(1559), date(1961, 12, 19))],
    ),
    (
        "India",
        [70.8, 20.65, 71.05, 20.78],
        &[("Portuguese", y(1535), date(1961, 12, 19))],
    ),
    (
        "India",
        [79.7, 11.8, 79.9, 12.08],
        &[("French", date(1674, 2, 4), date(1954, 11, 1))],
    ),
    (
        "India",
        [79.75, 10.85, 79.9, 11.],
        &[("French", y(1739), date(1954, 11, 1))],
    ),
    (
        "India",
        [88.33, 22.83, 88.4, 22.89],
        &[("French", y(1696), date(1950, 5, 2))],
    ),
    (
        "India",
        [75.5, 11.68, 75.57, 11.73],
        &[("French", y(1721), date(1954, 11, 1))],
    ),
    (
        "India",
        [82.18, 16.7, 82.25, 16.76],
        &[("French", y(1731), date(1954, 11, 1))],
    ),
    // Bombay island, then Salsette and Bassein to its north.
    (
        "India",
        [72.78, 18.88, 72.95, 19.1],
        &[
            ("Portuguese", date(1534, 12, 23), date(1665, 2, 18)),
            ("British", date(1665, 2, 18), date(1947, 8, 15)),
        ],
    ),
    (
        "India",
        [72.75, 19.1, 73.1, 19.5],
        &[
            ("Portuguese", date(1534, 12, 23), date(1739, 5, 16)),
            ("British", date(1774, 12, 28), date(1947, 8, 15)),
        ],
    ),
    (
        "India",
        [80.1, 12.9, 80.35, 13.25],
        &[("British", date(1639, 8, 22), date(1947, 8, 15))],
    ),
    // The north-east and the islands came later than Plassey: the Naga
    // Hills district in 1866, the Khasi Hills after the 1829–33 war, Assam
    // and the princely state of Tripura by the Treaty of Yandabo, the Lushai Hills in 1890, and the Andaman
    // penal settlement in 1858, held by Japan from 1942 to 1945.
    (
        "India",
        [93.3, 25.4, 95.3, 27.],
        &[("British", y(1866), date(1947, 8, 15))],
    ),
    (
        "India",
        [90., 25., 92.8, 26.1],
        &[("British", y(1833), date(1947, 8, 15))],
    ),
    (
        "India",
        [89.7, 25.9, 96.2, 28.],
        &[("British", date(1826, 2, 24), date(1947, 8, 15))],
    ),
    (
        "India",
        [91.1, 22.9, 92.2, 24.6],
        &[("British", date(1826, 2, 24), date(1947, 8, 15))],
    ),
    (
        "India",
        [92.2, 21.9, 93.5, 24.6],
        &[("British", y(1890), date(1947, 8, 15))],
    ),
    (
        "India",
        [92., 6.5, 94.2, 14.],
        &[
            ("British", date(1858, 3, 10), date(1942, 3, 23)),
            ("Japanese", date(1942, 3, 23), date(1945, 10, 7)),
            ("British", date(1945, 10, 7), date(1947, 8, 15)),
        ],
    ),
    (
        "India",
        ALL,
        &[("British", date(1757, 6, 23), date(1947, 8, 15))],
    ),
    (
        "Pakistan",
        ALL,
        &[("British", date(1843, 2, 17), date(1947, 8, 14))],
    ),
    (
        "Bangladesh",
        ALL,
        &[("British", date(1757, 6, 23), date(1947, 8, 14))],
    ),
    // The Kingdom of Kandy until the Kandyan Convention; Jaffna from the
    // Portuguese conquest of 1619; the south-west from Dharmapala's bequest
    // of Kotte in 1597 (the 1518 Colombo fort was given up in 1524).
    (
        "Sri Lanka",
        [80.35, 6.75, 81.3, 7.95],
        &[("British", date(1815, 3, 2), date(1948, 2, 4))],
    ),
    (
        "Sri Lanka",
        [79.6, 8.9, 80.6, 9.9],
        &[
            ("Portuguese", y(1619), date(1658, 6, 24)),
            ("Dutch", date(1658, 6, 24), date(1796, 2, 16)),
            ("British", date(1796, 2, 16), date(1948, 2, 4)),
        ],
    ),
    (
        "Sri Lanka",
        ALL,
        &[
            ("Portuguese", date(1597, 5, 27), date(1658, 6, 24)),
            ("Dutch", date(1658, 6, 24), date(1796, 2, 16)),
            ("British", date(1796, 2, 16), date(1948, 2, 4)),
        ],
    ),
    // East and Southeast Asia.
    // Arakan and Tenasserim in 1826, Lower Burma in 1852, the rest in 1885.
    (
        "Myanmar",
        [92.2, 17., 94.8, 21.5],
        &[
            ("British", date(1826, 2, 24), date(1942, 3, 8)),
            ("Japanese", date(1942, 3, 8), date(1945, 5, 3)),
            ("British", date(1945, 5, 3), date(1948, 1, 4)),
        ],
    ),
    (
        "Myanmar",
        [97.3, 9.5, 99.7, 16.6],
        &[
            ("British", date(1826, 2, 24), date(1942, 3, 8)),
            ("Japanese", date(1942, 3, 8), date(1945, 5, 3)),
            ("British", date(1945, 5, 3), date(1948, 1, 4)),
        ],
    ),
    (
        "Myanmar",
        [94., 15.5, 97.8, 19.5],
        &[
            ("British", date(1852, 12, 20), date(1942, 3, 8)),
            ("Japanese", date(1942, 3, 8), date(1945, 5, 3)),
            ("British", date(1945, 5, 3), date(1948, 1, 4)),
        ],
    ),
    (
        "Myanmar",
        ALL,
        &[
            ("British", date(1885, 11, 28), date(1942, 3, 8)),
            ("Japanese", date(1942, 3, 8), date(1945, 5, 3)),
            ("British", date(1945, 5, 3), date(1948, 1, 4)),
        ],
    ),
    (
        "Malaysia",
        [101.9, 1.9, 102.7, 2.6],
        &[
            ("Portuguese", date(1511, 8, 24), date(1641, 1, 14)),
            ("Dutch", date(1641, 1, 14), date(1824, 3, 17)),
            ("British", date(1824, 3, 17), date(1941, 12, 8)),
            ("Japanese", date(1941, 12, 8), date(1945, 9, 12)),
            ("British", date(1945, 9, 12), date(1957, 8, 31)),
        ],
    ),
    // Sabah and Sarawak joined Malaysia in 1963.
    (
        "Malaysia",
        [109., 0., 120., 8.],
        &[
            ("British", y(1841), date(1941, 12, 16)),
            ("Japanese", date(1941, 12, 16), date(1945, 9, 12)),
            ("British", date(1945, 9, 12), date(1963, 9, 16)),
        ],
    ),
    (
        "Malaysia",
        ALL,
        &[
            ("British", date(1786, 8, 11), date(1941, 12, 8)),
            ("Japanese", date(1941, 12, 8), date(1945, 9, 12)),
            ("British", date(1945, 9, 12), date(1957, 8, 31)),
        ],
    ),
    (
        "Singapore",
        ALL,
        &[
            ("British", date(1819, 2, 6), date(1942, 2, 15)),
            ("Japanese", date(1942, 2, 15), date(1945, 9, 12)),
            ("British", date(1945, 9, 12), date(1963, 9, 16)),
        ],
    ),
    (
        "Brunei",
        ALL,
        &[
            ("British", date(1888, 9, 17), date(1941, 12, 16)),
            ("Japanese", date(1941, 12, 16), date(1945, 6, 10)),
            ("British", date(1945, 6, 10), date(1984, 1, 1)),
        ],
    ),
    // Aceh from the fall of its capital in the Aceh War; Deli and the east
    // Sumatran sultanates from the 1862 Deli contract; south Bali from
    // the 1906 puputan; western New Guinea from the first posts in 1898
    // until the UN took over in 1962. Japan held all three in the war.
    (
        "Indonesia",
        [94.9, 2.2, 98.3, 6.1],
        &[
            ("Dutch", date(1874, 1, 24), date(1942, 3, 12)),
            ("Japanese", date(1942, 3, 12), date(1945, 8, 17)),
        ],
    ),
    (
        "Indonesia",
        [97., 0.9, 100.5, 4.4],
        &[
            ("Dutch", date(1862, 8, 22), date(1942, 3, 12)),
            ("Japanese", date(1942, 3, 12), date(1945, 8, 17)),
            ("Dutch", date(1945, 8, 17), date(1949, 12, 27)),
        ],
    ),
    (
        "Indonesia",
        [114.4, -8.9, 115.75, -8.05],
        &[
            ("Dutch", date(1906, 9, 20), date(1942, 2, 19)),
            ("Japanese", date(1942, 2, 19), date(1945, 8, 17)),
            ("Dutch", date(1945, 8, 17), date(1949, 12, 27)),
        ],
    ),
    (
        "Indonesia",
        [130.9, -9.2, 141.1, 0.5],
        &[
            ("Dutch", y(1898), date(1942, 4, 19)),
            ("Japanese", date(1942, 4, 19), date(1944, 4, 22)),
            ("Dutch", date(1944, 4, 22), date(1962, 10, 1)),
        ],
    ),
    // The Company held Batavia from 1619 and grew from there: the Priangan
    // from Mataram's cession, south Sulawesi from the Treaty of Bongaya,
    // the rest of Java from the Treaty of Giyanti; Borneo from Banjar's
    // cession, and southern Sumatra from the fall of Palembang.
    (
        "Indonesia",
        [106.4, -6.6, 107.2, -5.8],
        &indies(date(1619, 5, 30)),
    ),
    (
        "Indonesia",
        [106.3, -7.9, 108.8, -5.8],
        &indies(date(1677, 10, 20)),
    ),
    (
        "Indonesia",
        [105., -8.9, 114.4, -5.8],
        &indies(date(1755, 2, 13)),
    ),
    (
        "Indonesia",
        [118.7, -6.2, 120.8, -3.],
        &indies(date(1667, 11, 18)),
    ),
    (
        "Indonesia",
        [108.4, -4.4, 119.2, 4.5],
        &indies(date(1787, 8, 13)),
    ),
    ("Indonesia", [99.8, -2.5, 100.7, 0.2], &indies(y(1663))),
    (
        "Indonesia",
        [95., -6., 106.3, 2.2],
        &[
            ("Dutch", date(1821, 7, 1), date(1942, 2, 14)),
            ("Japanese", date(1942, 2, 14), date(1945, 8, 17)),
            ("Dutch", date(1945, 8, 17), date(1949, 12, 27)),
        ],
    ),
    (
        "Indonesia",
        ALL,
        &[
            ("Dutch", date(1619, 5, 30), date(1811, 8, 26)),
            ("British", date(1811, 8, 26), date(1816, 8, 19)),
            ("Dutch", date(1816, 8, 19), date(1942, 3, 8)),
            ("Japanese", date(1942, 3, 8), date(1945, 8, 17)),
            ("Dutch", date(1945, 8, 17), date(1949, 12, 27)),
        ],
    ),
    (
        "East Timor",
        ALL,
        &[
            ("Portuguese", y(1702), date(1942, 2, 20)),
            ("Japanese", date(1942, 2, 20), date(1945, 9, 11)),
            ("Portuguese", date(1945, 9, 11), date(1975, 11, 28)),
        ],
    ),
    (
        "Philippines",
        ALL,
        &[
            ("Spanish", date(1565, 4, 27), date(1898, 8, 13)),
            ("US", date(1898, 8, 13), date(1942, 1, 2)),
            ("Japanese", date(1942, 1, 2), date(1945, 3, 3)),
            ("US", date(1945, 3, 3), date(1946, 7, 4)),
        ],
    ),
    // Cochinchina first, then Tonkin (reoccupied Dec 19, 1946), then Annam.
    (
        "Vietnam",
        [104.3, 8., 107.7, 11.5],
        &[
            ("French", date(1862, 6, 5), date(1945, 3, 9)),
            ("Japanese", date(1945, 3, 9), date(1945, 9, 23)),
            ("French", date(1945, 9, 23), date(1954, 7, 21)),
        ],
    ),
    (
        "Vietnam",
        [102.0, 17.0, 108.5, 23.5],
        &[
            ("French", date(1883, 8, 25), date(1945, 3, 9)),
            ("Japanese", date(1945, 3, 9), date(1945, 9, 2)),
            ("French", date(1946, 12, 19), date(1954, 7, 21)),
        ],
    ),
    (
        "Vietnam",
        ALL,
        &[
            ("French", date(1883, 8, 25), date(1945, 3, 9)),
            ("Japanese", date(1945, 3, 9), date(1945, 9, 23)),
            ("French", date(1945, 9, 23), date(1954, 7, 21)),
        ],
    ),
    (
        "Cambodia",
        ALL,
        &[("French", date(1863, 8, 11), date(1953, 11, 9))],
    ),
    // Siam sacked Vientiane in 1828 and ruled it directly until the
    // Franco-Siamese treaty; Luang Phrabang and Champasak kept their kings.
    (
        "Laos",
        [101., 15., 105., 19.3],
        &[
            ("Siamese", y(1828), date(1893, 10, 3)),
            ("French", date(1893, 10, 3), date(1953, 10, 22)),
        ],
    ),
    (
        "Laos",
        ALL,
        &[("French", date(1893, 10, 3), date(1953, 10, 22))],
    ),
    // Spanish Keelung and Tamsui, Dutch Formosa, then Japanese Taiwan.
    (
        "Republic of China",
        [121.2, 24.9, 122.1, 25.4],
        &[
            ("Spanish", date(1626, 5, 12), date(1642, 8, 26)),
            ("Japanese", date(1895, 6, 17), date(1945, 10, 25)),
        ],
    ),
    (
        "Republic of China",
        [119.2, 21.8, 121., 23.7],
        &[
            ("Dutch", y(1624), date(1662, 2, 1)),
            ("Japanese", date(1895, 6, 17), date(1945, 10, 25)),
        ],
    ),
    (
        "Republic of China",
        ALL,
        &[("Japanese", date(1895, 6, 17), date(1945, 10, 25))],
    ),
    (
        "Hong Kong",
        ALL,
        &[
            ("British", date(1841, 1, 26), date(1941, 12, 25)),
            ("Japanese", date(1941, 12, 25), date(1945, 8, 30)),
            ("British", date(1945, 8, 30), date(1997, 7, 1)),
        ],
    ),
    ("Macao", ALL, &[("Portuguese", y(1557), date(1999, 12, 20))]),
    // Kwangchowan, leased to France, then held by Japan.
    (
        "Kwangchowan",
        ALL,
        &[
            ("French", date(1898, 4, 22), date(1943, 2, 21)),
            ("Japanese", date(1943, 2, 21), date(1945, 9, 2)),
        ],
    ),
    // Bosnia and Herzegovina, from the Congress of Berlin's mandate to the fall of the monarchy.
    (
        "Bosnia and Herzegovina",
        ALL,
        &[("Austro-Hungarian", date(1878, 7, 29), date(1918, 10, 29))],
    ),
    // Kiautschou Bay, leased to Germany, taken by Japan in the war and
    // returned after the Washington conference.
    (
        "People's Republic of China",
        [119.9, 35.8, 120.7, 36.5],
        &[
            ("German", date(1898, 3, 6), date(1914, 11, 7)),
            ("Japanese", date(1914, 11, 7), date(1922, 12, 10)),
        ],
    ),
    // Weihaiwei, leased to Britain until its return on 1 October 1930.
    (
        "People's Republic of China",
        [121.6, 36.9, 122.7, 37.6],
        &[("British", date(1898, 7, 1), date(1930, 10, 1))],
    ),
    // The Kwantung Leased Territory, then Manchukuo.
    (
        "People's Republic of China",
        [120.9, 38.7, 122.4, 39.6],
        &[
            ("Russian", date(1898, 3, 27), date(1905, 9, 5)),
            ("Japanese", date(1905, 9, 5), date(1945, 8, 22)),
        ],
    ),
    (
        "People's Republic of China",
        [119., 38.7, 135.1, 53.6],
        &[("Japanese", date(1931, 9, 18), date(1945, 8, 20))],
    ),
    // Lands the new states of Asia (and Siam, Vietnam and China before
    // them) took by force and still hold against a national movement.
    // East Turkestan and Southern Mongolia from the Qing abdication (the
    // empire's own conquest reads before it); Japan held the Manchukuo
    // banners and Mengjiang in the war, and Hulunbuir broke away until 1920.
    // Amdo from the fall of Xining, Kham from the PLA's entry to Kangding.
    (
        "East Turkestan",
        ALL,
        &[("Chinese", QING_ABDICATION, YearCe::INFINITY)],
    ),
    (
        "Southern Mongolia",
        [115., 47., 126.5, 53.5],
        &[
            ("Chinese", date(1920, 1, 28), date(1932, 12, 5)),
            ("Japanese", date(1932, 12, 5), date(1945, 8, 20)),
            ("Chinese", date(1945, 8, 20), YearCe::INFINITY),
        ],
    ),
    (
        "Southern Mongolia",
        [117.5, 37., 127., 47.],
        &[
            ("Chinese", QING_ABDICATION, date(1932, 3, 1)),
            ("Japanese", date(1932, 3, 1), date(1945, 8, 20)),
            ("Chinese", date(1945, 8, 20), YearCe::INFINITY),
        ],
    ),
    (
        "Southern Mongolia",
        ALL,
        &[
            ("Chinese", QING_ABDICATION, date(1937, 10, 14)),
            ("Japanese", date(1937, 10, 14), date(1945, 8, 20)),
            ("Chinese", date(1945, 8, 20), YearCe::INFINITY),
        ],
    ),
    (
        "Amdo",
        ALL,
        &[("Chinese", date(1949, 9, 5), YearCe::INFINITY)],
    ),
    (
        "Kham",
        ALL,
        &[("Chinese", date(1950, 3, 24), YearCe::INFINITY)],
    ),
    // West Papua from the first Dutch posts, under the UN from October
    // 1962, Indonesian from the handover of 1 May 1963.
    (
        "West Papua",
        ALL,
        &[
            ("Dutch", y(1898), date(1942, 4, 19)),
            ("Japanese", date(1942, 4, 19), date(1944, 4, 22)),
            ("Dutch", date(1944, 4, 22), date(1962, 10, 1)),
            ("Indonesian", date(1963, 5, 1), YearCe::INFINITY),
        ],
    ),
    // Siam annexed Patani when it deposed the last raja; Siam became
    // Thailand on 24 June 1939.
    (
        "Patani",
        ALL,
        &[
            ("Siamese", y(1902), date(1939, 6, 24)),
            ("Thai", date(1939, 6, 24), YearCe::INFINITY),
        ],
    ),
    // Minh Mạng abolished Panduranga, the last Cham principality, in 1832.
    (
        "Panduranga",
        ALL,
        &[
            ("Vietnamese", y(1832), date(1883, 8, 25)),
            ("French", date(1883, 8, 25), date(1945, 3, 9)),
            ("Japanese", date(1945, 3, 9), date(1945, 9, 23)),
            ("French", date(1945, 9, 23), date(1954, 7, 21)),
            ("Vietnamese", date(1954, 7, 21), YearCe::INFINITY),
        ],
    ),
    // Arakan from the Konbaung conquest of Mrauk-U; Karen State from the
    // Treaty of Yandabo. Both Burmese from independence, held by war against
    // the Arakanese and Karen movements.
    (
        "Arakan",
        ALL,
        &[
            ("Burmese", date(1785, 1, 2), date(1826, 2, 24)),
            ("British", date(1826, 2, 24), date(1942, 3, 8)),
            ("Japanese", date(1942, 3, 8), date(1945, 5, 3)),
            ("British", date(1945, 5, 3), date(1948, 1, 4)),
            ("Burmese", date(1948, 1, 4), YearCe::INFINITY),
        ],
    ),
    (
        "Karen State",
        ALL,
        &[
            ("British", date(1826, 2, 24), date(1942, 3, 8)),
            ("Japanese", date(1942, 3, 8), date(1945, 5, 3)),
            ("British", date(1945, 5, 3), date(1948, 1, 4)),
            ("Burmese", date(1948, 1, 4), YearCe::INFINITY),
        ],
    ),
    // Manipur from the Anglo-Manipur War; the maharaja signed the merger
    // under guard on 21 September 1949. The Naga Hills from Kohima's
    // founding as district headquarters, Indian from the transfer of power
    // the day after the Naga National Council declared independence.
    (
        "Manipur",
        ALL,
        &[
            ("British", date(1891, 4, 27), date(1947, 8, 15)),
            ("Indian", date(1949, 9, 21), YearCe::INFINITY),
        ],
    ),
    (
        "Naga Hills",
        ALL,
        &[
            ("British", y(1878), date(1947, 8, 15)),
            ("Indian", date(1947, 8, 15), YearCe::INFINITY),
        ],
    ),
    // Kurdistan from the end of its emirates: in the Ottoman east from the
    // fall of Bohtan (1847), Turkish from the republic; in Persia from the
    // end of Ardalan (1867), Iranian from the 1935 renaming; in Iraq from
    // the end of the Baban emirate (1850), British from the occupation of
    // Mosul and Iraqi from independence, until the 2005 constitution vote
    // settled the Kurdistan Region.
    (
        "Northern Kurdistan",
        ALL,
        &[
            ("Ottoman", y(1847), REPUBLIC_OF_TURKEY),
            ("Turkish", REPUBLIC_OF_TURKEY, YearCe::INFINITY),
        ],
    ),
    (
        "Eastern Kurdistan",
        ALL,
        &[
            ("Persian", y(1867), IRAN),
            ("Iranian", IRAN, YearCe::INFINITY),
        ],
    ),
    (
        "Iraqi Kurdistan",
        ALL,
        &[
            ("Ottoman", y(1850), date(1918, 11, 15)),
            ("British", date(1918, 11, 15), date(1932, 10, 3)),
            ("Iraqi", date(1932, 10, 3), date(2005, 10, 15)),
        ],
    ),
    // Western Armenia, whose Armenians the 1915 genocide killed or drove
    // out, Ottoman from Chaldiran and Turkish from the republic (Russian
    // in the war, 1916–18). Kars and Ardahan Ottoman from 1534, Russian
    // from 1877, and Iğdır Russian from Turkmenchay; Turkey took all three
    // from the Republic of Armenia in 1920.
    (
        "Western Armenia",
        [43.4, 39.6, 44.9, 40.25],
        &[
            ("Russian", date(1828, 2, 22), date(1918, 5, 20)),
            ("Ottoman", date(1918, 5, 20), date(1918, 12, 1)),
            ("Turkish", date(1920, 11, 14), YearCe::INFINITY),
        ],
    ),
    (
        "Western Armenia",
        [41.5, 40.25, 44., 41.6],
        &[
            ("Ottoman", y(1534), date(1877, 11, 18)),
            ("Russian", date(1877, 11, 18), date(1918, 4, 25)),
            ("Ottoman", date(1918, 4, 25), date(1919, 4, 19)),
            ("Turkish", date(1920, 10, 30), YearCe::INFINITY),
        ],
    ),
    (
        "Western Armenia",
        ALL,
        &[
            ("Ottoman", date(1514, 8, 23), date(1916, 2, 16)),
            ("Russian", date(1916, 2, 16), date(1918, 3, 12)),
            ("Ottoman", date(1918, 3, 12), REPUBLIC_OF_TURKEY),
            ("Turkish", REPUBLIC_OF_TURKEY, YearCe::INFINITY),
        ],
    ),
    // Balochistan: British from the Jacobabad treaty that bound Kalat and
    // put Quetta under an agent, Pakistani from the accession the Khan
    // signed after the army moved in;
    // Gwadar Omani until Pakistan bought it. Western Baluchestan from Reza
    // Shah's defeat of Dost Mohammad Khan; Khuzestan from the arrest of
    // Sheikh Khazal of Mohammerah.
    (
        "Balochistan",
        [61.6, 24.9, 62.6, 25.4],
        &[("Pakistani", date(1958, 9, 8), YearCe::INFINITY)],
    ),
    (
        "Balochistan",
        ALL,
        &[
            ("British", date(1876, 12, 8), date(1947, 8, 15)),
            ("Pakistani", KALAT_ACCESSION, YearCe::INFINITY),
        ],
    ),
    (
        "Western Baluchestan",
        ALL,
        &[
            ("Persian", y(1928), IRAN),
            ("Iranian", IRAN, YearCe::INFINITY),
        ],
    ),
    (
        "Khuzestan",
        ALL,
        &[
            ("Persian", date(1925, 4, 20), IRAN),
            ("Iranian", IRAN, YearCe::INFINITY),
        ],
    ),
    // The Americas.
    // Baja California from the Loreto mission, the north from Nueva
    // Vizcaya.
    (
        "Mexico",
        [-117.2, 22.8, -109.3, 32.8],
        &[("Spanish", date(1697, 10, 19), date(1821, 9, 27))],
    ),
    (
        "Mexico",
        [-117.2, 23.5, -97., 32.8],
        &[("Spanish", date(1563, 7, 8), date(1821, 9, 27))],
    ),
    (
        "Mexico",
        ALL,
        &[("Spanish", date(1521, 8, 13), date(1821, 9, 27))],
    ),
    (
        "Guatemala",
        ALL,
        &[("Spanish", date(1524, 7, 25), date(1821, 9, 15))],
    ),
    (
        "El Salvador",
        ALL,
        &[("Spanish", y(1525), date(1821, 9, 15))],
    ),
    // The Mosquito Coast from Nicaragua's reincorporation of the Mosquito
    // Reserve and from the Wyke–Cruz Treaty's handover to Honduras; Spain
    // claimed it but never held it.
    (
        "Mosquitia",
        ALL,
        &[("Nicaraguan", date(1894, 11, 20), YearCe::INFINITY)],
    ),
    (
        "Honduran Mosquitia",
        ALL,
        &[("Honduran", date(1860, 11, 28), YearCe::INFINITY)],
    ),
    // Guantánamo Bay, Spanish with Cuba and held by the US since the war of
    // 1898.
    (
        "Guantánamo Bay Naval Base",
        ALL,
        &[
            ("Spanish", y(1511), date(1898, 12, 10)),
            ("US", date(1898, 12, 10), YearCe::INFINITY),
        ],
    ),
    // The Canal Zone from the US takeover of the canal works until the
    // Torrijos–Carter Treaties came into force.
    (
        "Panama Canal Zone",
        ALL,
        &[
            ("Spanish", y(1510), date(1821, 11, 28)),
            ("US", date(1904, 5, 4), date(1979, 10, 1)),
        ],
    ),
    ("Honduras", ALL, &[("Spanish", y(1524), date(1821, 9, 15))]),
    ("Nicaragua", ALL, &[("Spanish", y(1524), date(1821, 9, 15))]),
    (
        "Costa Rica",
        ALL,
        &[("Spanish", y(1561), date(1821, 9, 15))],
    ),
    ("Panama", ALL, &[("Spanish", y(1510), date(1821, 11, 28))]),
    (
        "Belize",
        ALL,
        &[("British", date(1862, 5, 12), date(1981, 9, 21))],
    ),
    (
        "Cuba",
        ALL,
        &[
            ("Spanish", y(1511), date(1898, 12, 10)),
            ("US", date(1898, 12, 10), date(1902, 5, 20)),
        ],
    ),
    (
        "Dominican Republic",
        ALL,
        &[
            ("Spanish", y(1493), date(1795, 7, 22)),
            ("French", date(1795, 7, 22), date(1809, 7, 9)),
            ("Spanish", date(1809, 7, 9), date(1821, 12, 1)),
            ("Haitian", date(1822, 2, 9), date(1844, 2, 27)),
            ("Spanish", date(1861, 3, 18), date(1865, 7, 11)),
            ("US", date(1916, 5, 15), date(1924, 7, 12)),
        ],
    ),
    (
        "Haiti",
        ALL,
        &[
            ("Spanish", y(1493), date(1697, 9, 20)),
            ("French", date(1697, 9, 20), date(1804, 1, 1)),
            ("US", date(1915, 7, 28), date(1934, 8, 1)),
        ],
    ),
    (
        "Jamaica",
        ALL,
        &[
            ("Spanish", y(1509), date(1655, 5, 10)),
            ("British", date(1655, 5, 10), date(1962, 8, 6)),
        ],
    ),
    (
        "The Bahamas",
        ALL,
        &[("British", y(1718), date(1973, 7, 10))],
    ),
    (
        "Barbados",
        ALL,
        &[("British", date(1627, 2, 17), date(1966, 11, 30))],
    ),
    (
        "Trinidad and Tobago",
        ALL,
        &[
            ("Spanish", y(1592), date(1797, 2, 18)),
            ("British", date(1797, 2, 18), date(1962, 8, 31)),
        ],
    ),
    (
        "Grenada",
        ALL,
        &[
            ("French", y(1649), date(1763, 2, 10)),
            ("British", date(1763, 2, 10), date(1974, 2, 7)),
        ],
    ),
    (
        "Saint Lucia",
        ALL,
        &[
            ("French", y(1651), date(1814, 5, 30)),
            ("British", date(1814, 5, 30), date(1979, 2, 22)),
        ],
    ),
    (
        "Dominica",
        ALL,
        &[
            ("French", y(1715), date(1763, 2, 10)),
            ("British", date(1763, 2, 10), date(1978, 11, 3)),
        ],
    ),
    (
        "St Vincent and the Grenadines",
        ALL,
        &[("British", date(1763, 2, 10), date(1979, 10, 27))],
    ),
    (
        "Antigua and Barbuda",
        ALL,
        &[("British", y(1632), date(1981, 11, 1))],
    ),
    (
        "Saint Kitts and Nevis",
        ALL,
        &[("British", date(1623, 1, 28), date(1983, 9, 19))],
    ),
    (
        "Guyana",
        ALL,
        &[
            ("Dutch", y(1616), date(1814, 8, 13)),
            ("British", date(1814, 8, 13), date(1966, 5, 26)),
        ],
    ),
    (
        "Suriname",
        ALL,
        &[("Dutch", date(1667, 2, 26), date(1975, 11, 25))],
    ),
    ("Venezuela", ALL, &[("Spanish", y(1522), date(1821, 6, 24))]),
    // The interior from the founding of Bogotá.
    (
        "Colombia",
        [-79.1, -4.3, -66.8, 10.],
        &[("Spanish", date(1538, 8, 6), date(1819, 8, 7))],
    ),
    ("Colombia", ALL, &[("Spanish", y(1525), date(1819, 8, 7))]),
    // Spain never settled the Galápagos.
    ("Ecuador", [-92.1, -1.6, -89., 0.8], &[]),
    (
        "Ecuador",
        ALL,
        &[("Spanish", date(1534, 12, 6), date(1822, 5, 24))],
    ),
    (
        "Peru",
        ALL,
        &[("Spanish", date(1532, 11, 16), date(1821, 7, 28))],
    ),
    ("Bolivia", ALL, &[("Spanish", y(1538), date(1825, 8, 6))]),
    // Arica and Tacna, Peruvian until the War of the Pacific and Chilean
    // until the Treaty of Lima, which left Arica to Chile and returned
    // Tacna.
    (
        "Arica",
        ALL,
        &[
            ("Spanish", date(1532, 11, 16), date(1821, 7, 28)),
            ("Chilean", date(1880, 6, 7), date(1929, 8, 28)),
        ],
    ),
    (
        "Tacna",
        ALL,
        &[
            ("Spanish", date(1532, 11, 16), date(1821, 7, 28)),
            ("Chilean", date(1880, 5, 26), date(1929, 8, 28)),
        ],
    ),
    // Wallmapu from the end of Chile's occupation of the Araucanía, and
    // Puelmapu from Roca's campaign reaching the Río Negro; Valdivia was a
    // Spanish fort before either.
    ("Wallmapu", [-73.5, -40.05, -73.1, -39.7], &[]),
    (
        "Wallmapu",
        ALL,
        &[("Chilean", date(1883, 1, 1), YearCe::INFINITY)],
    ),
    (
        "Puelmapu",
        ALL,
        &[("Argentine", date(1879, 5, 25), YearCe::INFINITY)],
    ),
    // Rapa Nui from Chile's annexation.
    (
        "Rapa Nui",
        ALL,
        &[("Chilean", date(1888, 9, 9), YearCe::INFINITY)],
    ),
    // The Danish West Indies from the first settlement on St Thomas, the
    // US Virgin Islands from their purchase.
    (
        "United States Virgin Islands",
        ALL,
        &[
            ("Danish", date(1672, 5, 25), date(1917, 3, 31)),
            ("US", date(1917, 3, 31), YearCe::INFINITY),
        ],
    ),
    // Greenland from Hans Egede's mission until the Danish constitution
    // of 1953 made it a county of Denmark.
    (
        "Greenland",
        ALL,
        &[("Danish", date(1721, 7, 3), date(1953, 6, 5))],
    ),
    // The Dutch Caribbean until the Charter for the Kingdom of the
    // Netherlands, with Britain's wartime occupations.
    (
        "Dutch Leeward Islands",
        ALL,
        &[
            ("Dutch", date(1634, 7, 28), date(1800, 9, 13)),
            ("British", date(1800, 9, 13), y(1803)),
            ("Dutch", y(1803), date(1807, 1, 1)),
            ("British", date(1807, 1, 1), date(1816, 1, 27)),
            ("Dutch", date(1816, 1, 27), date(1954, 12, 15)),
        ],
    ),
    // Sint Maarten from the Treaty of Concordia, Sint Eustatius and Saba
    // from their first settlement.
    (
        "Sint Maarten",
        ALL,
        &[
            ("Dutch", date(1648, 3, 23), y(1810)),
            ("British", y(1810), date(1816, 1, 27)),
            ("Dutch", date(1816, 1, 27), date(1954, 12, 15)),
        ],
    ),
    (
        "Dutch Windward Islands",
        ALL,
        &[
            ("Dutch", y(1636), y(1810)),
            ("British", y(1810), date(1816, 1, 27)),
            ("Dutch", date(1816, 1, 27), date(1954, 12, 15)),
        ],
    ),
    // Britain's island territories: Bermuda until its independence vote,
    // the rest until the British Overseas Territories Act gave their people
    // British citizenship.
    (
        "Bermuda",
        ALL,
        &[("British", date(1612, 7, 11), date(1995, 8, 16))],
    ),
    (
        "Cayman Islands",
        ALL,
        &[("British", y(1734), BRITISH_OVERSEAS_TERRITORIES_ACT)],
    ),
    (
        "British Virgin Islands",
        ALL,
        &[("British", y(1672), BRITISH_OVERSEAS_TERRITORIES_ACT)],
    ),
    (
        "Turks and Caicos Islands",
        ALL,
        &[("British", y(1681), BRITISH_OVERSEAS_TERRITORIES_ACT)],
    ),
    (
        "Montserrat",
        ALL,
        &[("British", y(1632), BRITISH_OVERSEAS_TERRITORIES_ACT)],
    ),
    (
        "Anguilla",
        ALL,
        &[("British", y(1650), BRITISH_OVERSEAS_TERRITORIES_ACT)],
    ),
    (
        "Falkland Islands",
        ALL,
        &[
            ("British", date(1833, 1, 3), date(1982, 4, 2)),
            ("Argentine", date(1982, 4, 2), date(1982, 6, 14)),
            (
                "British",
                date(1982, 6, 14),
                BRITISH_OVERSEAS_TERRITORIES_ACT,
            ),
        ],
    ),
    (
        "Saint Helena",
        ALL,
        &[(
            "British",
            date(1659, 5, 5),
            BRITISH_OVERSEAS_TERRITORIES_ACT,
        )],
    ),
    // Spain claimed but never held Patagonia, the Chaco, Acre, Rapa Nui
    // or the Mosquito Coast.
    ("Chile", [-76., -56., -66., -43.6], &[]),
    ("Chile", [-109.5, -27.3, -109.2, -27.], &[]),
    (
        "Chile",
        ALL,
        &[("Spanish", date(1541, 2, 12), date(1818, 2, 12))],
    ),
    ("Argentina", [-76., -56., -50., -35.6], &[]),
    ("Argentina", [-63.5, -28., -58.9, -22.], &[]),
    ("Argentina", ALL, &[("Spanish", y(1536), date(1810, 5, 25))]),
    (
        "Paraguay",
        ALL,
        &[("Spanish", date(1537, 8, 15), date(1811, 5, 15))],
    ),
    // Colônia do Sacramento, Portugal's fort across the river from Buenos Aires.
    (
        "Uruguay",
        [-57.95, -34.55, -57.7, -34.35],
        &[
            ("Portuguese", YearCe(1681.), YearCe(1705.)),
            ("Spanish", YearCe(1705.), YearCe(1714.)),
            ("Portuguese", YearCe(1714.), date(1777, 6, 3)),
            ("Spanish", date(1777, 6, 3), date(1814, 6, 23)),
            ("Portuguese", date(1817, 1, 20), date(1822, 9, 7)),
            ("Brazilian", date(1822, 9, 7), date(1828, 8, 27)),
        ],
    ),
    (
        "Uruguay",
        ALL,
        &[
            ("Spanish", date(1726, 12, 24), date(1814, 6, 23)),
            ("Portuguese", date(1817, 1, 20), date(1822, 9, 7)),
            ("Brazilian", date(1822, 9, 7), date(1828, 8, 27)),
        ],
    ),
    ("Brazil", [-74., -11.2, -66.6, -7.1], &[]),
    // Dutch Brazil in the northeast.
    (
        "Brazil",
        [-41., -11., -34.5, -3.],
        &[
            ("Portuguese", date(1532, 1, 22), date(1630, 2, 15)),
            ("Dutch", date(1630, 2, 15), date(1654, 1, 26)),
            ("Portuguese", date(1654, 1, 26), date(1822, 9, 7)),
        ],
    ),
    (
        "Brazil",
        ALL,
        &[("Portuguese", date(1532, 1, 22), date(1822, 9, 7))],
    ),
    // The Pacific.
    (
        "Fiji",
        ALL,
        &[("British", date(1874, 10, 10), date(1970, 10, 10))],
    ),
    (
        "Samoa",
        ALL,
        &[
            ("German", date(1900, 3, 1), date(1914, 8, 29)),
            ("New Zealand", date(1914, 8, 29), date(1962, 1, 1)),
        ],
    ),
    (
        "Kingdom of Tonga",
        ALL,
        &[("British", date(1900, 5, 18), date(1970, 6, 4))],
    ),
    // German New Guinea in the north, British New Guinea in the south.
    (
        "Papua New Guinea",
        [140.8, -8., 160., 0.],
        &[
            ("German", date(1884, 11, 3), date(1914, 9, 17)),
            ("Australian", date(1914, 9, 17), date(1975, 9, 16)),
        ],
    ),
    (
        "Papua New Guinea",
        ALL,
        &[
            ("British", date(1884, 11, 6), date(1906, 9, 1)),
            ("Australian", date(1906, 9, 1), date(1975, 9, 16)),
        ],
    ),
    (
        "Vanuatu",
        ALL,
        &[("British and French", date(1906, 10, 20), date(1980, 7, 30))],
    ),
    ("Kiribati", ALL, &[("British", y(1892), date(1979, 7, 12))]),
    ("Tuvalu", ALL, &[("British", y(1892), date(1978, 10, 1))]),
    (
        "Naoero",
        ALL,
        &[
            ("German", y(1888), date(1914, 11, 6)),
            ("Australian", date(1914, 11, 6), date(1968, 1, 31)),
        ],
    ),
    (
        "Marshall Islands",
        ALL,
        &[
            ("German", y(1885), date(1914, 9, 29)),
            ("Japanese", date(1914, 9, 29), date(1944, 2, 4)),
            ("US", date(1944, 2, 4), date(1986, 10, 21)),
        ],
    ),
    (
        "Micronesia",
        ALL,
        &[
            ("Spanish", y(1886), date(1899, 6, 30)),
            ("German", date(1899, 6, 30), date(1914, 10, 7)),
            ("Japanese", date(1914, 10, 7), date(1945, 9, 2)),
            ("US", date(1945, 9, 2), date(1986, 11, 3)),
        ],
    ),
    (
        "Palau",
        ALL,
        &[
            ("Spanish", y(1886), date(1899, 6, 30)),
            ("German", date(1899, 6, 30), date(1914, 10, 7)),
            ("Japanese", date(1914, 10, 7), date(1944, 11, 25)),
            ("US", date(1944, 11, 25), date(1994, 10, 1)),
        ],
    ),
];

/// The country a regional outline belongs to, where the area is a province, a city or a
/// disputed part of a country.
const OUTLINE_COUNTRIES: [(Area, &str); 27] = [
    (Area::SouthAfrica, "South Africa"),
    (Area::WesternCape, "South Africa"),
    (Area::EasternCape, "South Africa"),
    (Area::Gauteng, "South Africa"),
    (Area::KwaZuluNatal, "South Africa"),
    (Area::Lesotho, "Lesotho"),
    (Area::Eswatini, "Eswatini"),
    (Area::Zimbabwe, "Zimbabwe"),
    (Area::Botswana, "Botswana"),
    (Area::Mozambique, "Mozambique"),
    (Area::Malawi, "Malawi"),
    (Area::Zambia, "Zambia"),
    (Area::Namibia, "Namibia"),
    (Area::Kinshasa, "Democratic Republic of the Congo"),
    (Area::Kampala, "Uganda"),
    (Area::Mombasa, "Kenya"),
    (Area::Asante, "Ghana"),
    (Area::HongKong, "Hong Kong"),
    (Area::Macao, "Macao"),
    (Area::TimorLeste, "East Timor"),
    // The princely state of Jammu and Kashmir was not under direct
    // British rule; its regional lines name the later occupations.
    (Area::JammuKashmir, "Kashmir"),
    (Area::Ladakh, "Kashmir"),
    (Area::Azad, "Kashmir"),
    (Area::Gilgit, "Kashmir"),
    (Area::Siachen, "Kashmir"),
    (Area::Shaksgam, "Kashmir"),
    (Area::AksaiChin, "Kashmir"),
];

/// Where the survey has no present-day country record: the regional
/// outlines, then boxes. Neighbours in a box share their colonial dates.
fn outline_country(area: Option<Area>) -> Option<&'static str> {
    let area = area?;
    OUTLINE_COUNTRIES
        .iter()
        .find(|(a, _)| *a == area)
        .map(|(_, name)| *name)
}

const BOXES: &[(&str, [f64; 4])] = &[
    ("Ecuador", [-92.1, -5.1, -75.2, 1.5]),
    ("Colombia", [-79.1, -4.3, -66.8, 12.6]),
    ("Peru", [-81.4, -18.4, -68.6, -0.03]),
    ("Honduras", [-89.4, 12.9, -83.1, 16.6]),
    ("Nicaragua", [-87.7, 10.7, -82.7, 15.1]),
];

fn inside([w, s, e, n]: [f64; 4], lon: f64, lat: f64) -> bool {
    w <= lon && lon <= e && s <= lat && lat <= n
}

/// The colonial rule over a point at a year, if any.
fn rule(country: &str, (lon, lat, year): (f64, f64, YearCe)) -> Option<&'static Rule> {
    COLONIES
        .iter()
        .find(|(name, area, _)| *name == country && inside(*area, lon, lat))
        .and_then(|(_, _, rules)| {
            rules
                .iter()
                .find(|(_, from, until)| *from <= year && year < *until)
        })
}

/// The British Overseas Territories Act 2002 came into force.
const BRITISH_OVERSEAS_TERRITORIES_ACT: YearCe = date(2002, 5, 21);

/// Protectorates the survey names by their own rulers' states.
const FIRM: &[&str] = &[
    "Egypt",
    "Iraq",
    "Jordan",
    "Kuwait",
    "Bahrain",
    "Qatar",
    "United Arab Emirates",
    "Kingdom of Tonga",
    "Wales",
    "the Pale",
    "Ireland",
    "Northern Ireland",
    "Catalonia",
    "Valencia",
    "Majorca",
    "Menorca",
    "Navarre",
    "Basque Country",
    "Northern Catalonia",
    "Corsica",
    "Crimea",
    "Eastern Galicia",
    "Volhynia",
    "Western Belarus",
    "Kraków",
    "Galicia",
    "Congress Poland",
    "Gdańsk",
    "Pomerelia",
    "Greater Poland",
    "Bessarabia",
    "Lithuania",
    "Courland",
    "Livonia",
    "Latgale",
    "Estonia",
    "Old Finland",
    "Finland",
    "Lombardy",
    "Venetia",
    "Naples",
    "Sardinia",
    "Crete",
    "Cyprus",
    "Gibraltar",
    "South Tyrol",
    "French Guiana",
    "Guadeloupe",
    "Martinique",
    "Réunion",
    "Mayotte",
    "New Caledonia",
    "French Polynesia",
    "Puerto Rico",
    "Vietnam",
    "Laos",
    "Cambodia",
    "Lebanon",
    "Georgia",
    "Armenia",
    "Azerbaijan",
    "Kazakhstan",
    "Uzbekistan",
    "Turkmenistan",
    "Kyrgyzstan",
    "Tajikistan",
    "Oman",
    "East Turkestan",
    "Southern Mongolia",
    "Amdo",
    "Kham",
    "West Papua",
    "Patani",
    "Panduranga",
    "Arakan",
    "Karen State",
    "Manipur",
    "Naga Hills",
    "Northern Kurdistan",
    "Western Armenia",
    "Eastern Kurdistan",
    "Iraqi Kurdistan",
    "Balochistan",
    "Western Baluchestan",
    "Khuzestan",
    "Sudan",
    "Namibia",
    "Eswatini",
    "South Sudan",
    "Eritrea",
    "Ogaden",
    "Oromia",
    "Ceuta",
    "Melilla",
    "Cabinda",
    "Azawad",
    "Biafra",
    "Casamance",
    "Chagos",
    "Mosquitia",
    "Honduran Mosquitia",
    "Guantánamo Bay Naval Base",
    "Panama Canal Zone",
    "Arica",
    "Tacna",
    "Wallmapu",
    "Puelmapu",
    "Rapa Nui",
    "United States Virgin Islands",
    "Greenland",
    "Dutch Leeward Islands",
    "Sint Maarten",
    "Dutch Windward Islands",
    "Bermuda",
    "Cayman Islands",
    "British Virgin Islands",
    "Turks and Caicos Islands",
    "Montserrat",
    "Anguilla",
    "Falkland Islands",
    "Saint Helena",
];

/// Words that mark a colonial administration in the survey's names.
const COLONIAL: &[&str] = &[
    "Colon",
    "colonial",
    "Protectorate",
    "protectorate",
    "Raj",
    "Overseas",
    "Viceroyalty",
    "Captaincy",
    "Governorate",
    "Company",
    "Mandate",
    "British",
    "English",
    "French",
    "Spanish",
    "Portuguese",
    "Dutch",
    "Batavian",
    "Belgian",
    "Congo Free State",
    "German",
    "Italian",
    "Japanese",
    "Danish",
    "Swedish",
    "Indies",
    "Spain",
    "Portugal",
    "Algarves",
    "South Africa",
    "Gold Coast",
    "Rhodesia",
    "US Philippines",
    "United States",
    "Karafuto",
    "Manchukuo",
    "Kwantung",
    "Indochin",
    "Kvantun",
    "Leased Territory",
    "Occupied",
    "Occupation",
];

pub(super) fn colonial(name: &str) -> bool {
    COLONIAL.iter().any(|word| name.contains(word))
}

/// The powers' own names above a colony, which the occupation replaces.
const METROPOLES: &[&str] = &[
    "British Empire",
    "United Kingdom",
    "United Kingdom of Great Britain and Ireland",
    "Kingdom of Great Britain",
    "Kingdom of England",
    "English Empire",
    "French Colonial Empire",
    "France",
    "Kingdom of France",
    "French Republic",
    "Second French Empire",
    "French State",
    "Spanish Empire",
    "Spain",
    "Portuguese Empire",
    "Portugal",
    "Kingdom of the Netherlands",
    "Dutch Empire",
    "Belgian colonial empire",
    "Belgium",
    "German colonial empire",
    "German Empire",
    "Italian Empire",
    "Italian colonial empire",
    "Kingdom of Italy",
    "Empire of Japan",
    "Japan",
    "United States",
    "Dutch East India Company",
    "Batavian Republic",
    "unrecognised government",
    "Russian Empire",
    "Russian Soviet Federative Socialist Republic",
    "Soviet Union",
    "Kingdom of Prussia",
    "German Confederation",
    "Austrian Empire",
    "Austria-Hungary",
    "Poland",
    "Republic of Venice",
    "Italy",
    "Rattanakosin Kingdom Mandala",
    "South Africa",
];

fn replaced(label: &str, power: &str) -> bool {
    METROPOLES.contains(&label)
        || (label.ends_with(" rule") && colonial(label))
        || (label.starts_with(power) && label.ends_with(" administration"))
}

/// Name a colony's occupier in its line, from the survey's first colonial
/// line at the point until independence. `country` names the present-day
/// country; `surveyed` says whether a colonial survey record covered the
/// point at some time from the given year.
pub(super) fn with_power<'a>(
    labels: Vec<String>,
    country: impl FnOnce() -> Option<&'a str>,
    area: Option<Area>,
    (lon, lat, year): (f64, f64, YearCe),
    surveyed: impl FnOnce(YearCe) -> bool,
) -> Vec<String> {
    let labels = at_home(labels);
    if super::settler::says_who_holds(&labels) || labels.iter().any(|l| l.ends_with(" partition")) {
        return labels;
    }
    let country = outline_country(area)
        .or_else(|| super::atlantic::region(lon, lat))
        .or_else(|| super::isles::region(lon, lat))
        .or_else(|| super::parts::region(lon, lat))
        .or_else(|| super::asia::region(lon, lat))
        .or_else(country)
        .or_else(|| {
            BOXES
                .iter()
                .find(|(_, area)| inside(*area, lon, lat))
                .map(|(name, _)| *name)
        });
    let Some(&(power, from, _)) = country.and_then(|c| rule(c, (lon, lat, year))) else {
        return labels;
    };
    // A local state the survey still names, such as the Zulu Kingdom, is not
    // yet occupied until a colonial line has covered the point.
    let held = FIRM.contains(&country.unwrap_or_default())
        || labels.is_empty()
        || labels.iter().any(|l| colonial(l))
        || surveyed(from);
    if !held {
        return labels;
    }
    let holder = |l: &str| {
        country.is_some_and(|c| super::asia::holder(c, l) || super::atlantic::holder(c, l))
    };
    let mut labels: Vec<String> = labels
        .into_iter()
        .filter(|l| !replaced(l, power) && !holder(l))
        .collect();
    let (union, mut labels): (Vec<String>, Vec<String>) =
        labels.drain(..).partition(|l| l == EUROPEAN_UNION);
    if labels.is_empty() {
        labels.extend(
            country
                .and_then(|c| {
                    super::isles::own_name(c, year)
                        .or_else(|| super::parts::own_name(c))
                        .or_else(|| super::asia::own_name(c, year))
                        .or_else(|| super::atlantic::own_name(c, year))
                })
                .or_else(|| super::atlantic::blank((lon, lat, year)))
                .map(str::to_owned),
        );
    }
    labels.push(format!("{power} occupation"));
    labels.extend(union);
    labels
}

const EUROPEAN_UNION: &str = "European Union";

/// Colonial empires and the states at their heart, where the survey names
/// both: at home the empire's name goes, as Milan's "Italy · Italian
/// colonial empire" at 1929 reads "Italy".
const HOME_EMPIRES: &[(&str, &[&str])] = &[
    ("Spanish Empire", &["Spain"]),
    ("Portuguese Empire", &["Kingdom of Portugal", "Portugal"]),
    ("Italian colonial empire", &["Italy", "Kingdom of Italy"]),
    ("Belgian colonial empire", &["Belgium"]),
    (
        "French Colonial Empire",
        &[
            "France",
            "Kingdom of France",
            "French Republic",
            "Second French Empire",
        ],
    ),
    ("Dutch Empire", &["Kingdom of the Netherlands"]),
    ("German colonial empire", &["German Empire", "German Reich"]),
    (
        "British Empire",
        &[
            "United Kingdom",
            "United Kingdom of Great Britain and Ireland",
        ],
    ),
];

fn at_home(labels: Vec<String>) -> Vec<String> {
    let home = |empire: &str| {
        HOME_EMPIRES
            .iter()
            .find(|(name, _)| *name == empire)
            .is_some_and(|(_, states)| labels.iter().any(|l| states.contains(&l.as_str())))
    };
    let drop: Vec<bool> = labels.iter().map(|l| home(l)).collect();
    labels
        .into_iter()
        .zip(drop)
        .filter(|(_, d)| !d)
        .map(|(l, _)| l)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regional_outlines_name_their_country_once_each() {
        assert_eq!(outline_country(None), None);
        assert_eq!(outline_country(Some(Area::Gauteng)), Some("South Africa"));
        assert_eq!(outline_country(Some(Area::AksaiChin)), Some("Kashmir"));
        assert_eq!(outline_country(Some(Area::Mombasa)), Some("Kenya"));
        let mut areas: Vec<_> = OUTLINE_COUNTRIES.iter().map(|(a, _)| *a).collect();
        areas.sort();
        areas.dedup();
        assert_eq!(areas.len(), OUTLINE_COUNTRIES.len());
    }

    #[test]
    fn every_rule_ends_after_it_begins_and_rules_follow_in_order() {
        for (country, _, rules) in COLONIES {
            for (power, from, until) in *rules {
                assert!(from < until, "{country} {power}");
            }
            for pair in rules.windows(2) {
                assert!(
                    pair[0].2 <= pair[1].1,
                    "{country}: {} then {}",
                    pair[0].0,
                    pair[1].0
                );
            }
        }
    }

    /// Two forts across from their own empires at the 1728 stop: Portugal's Colônia in Spanish
    /// country and France's Louisbourg beside British Nova Scotia.
    #[test]
    fn colonia_is_portuguese_and_louisbourg_french_in_1728() {
        let line = |labels: &[&str], country, place| {
            let labels = labels.iter().map(|s| s.to_string()).collect();
            let labels = super::super::atlantic::fill(labels, place);
            with_power(labels, || Some(country), None, place, |_| false).join(" · ")
        };
        let colonia = &["Sacramento Colony", "Viceroyalty of Peru"];
        let louisbourg = &["Acadia", "Nova Scotia", "British occupation"];
        for (labels, country, (lon, lat), year, want) in [
            (
                &colonia[..],
                "Uruguay",
                (-57.84, -34.47),
                1728.,
                "Sacramento Colony · Portuguese occupation",
            ),
            (
                &colonia[..1],
                "Uruguay",
                (-57.84, -34.47),
                1791.,
                "Sacramento Colony · Spanish occupation",
            ),
            (
                louisbourg,
                "Canada",
                (-59.99, 45.89),
                1728.,
                "Île-Royale · New France · French occupation",
            ),
            (
                &louisbourg[1..],
                "Canada",
                (-59.99, 45.89),
                1776.,
                "Nova Scotia · British occupation",
            ),
        ] {
            assert_eq!(line(labels, country, (lon, lat, YearCe(year))), want);
        }
    }

    #[test]
    fn a_colony_reads_its_occupier_in_the_states_slot() {
        let line = |labels: &[&str], country, place| {
            with_power(
                labels.iter().map(|s| s.to_string()).collect(),
                || Some(country),
                None,
                place,
                |_| false,
            )
        };
        assert_eq!(
            line(
                &["French West Africa", "French Colonial Empire"],
                "Senegal",
                (-17.45, 14.69, YearCe(1910.))
            ),
            ["French West Africa", "French occupation"]
        );
        assert_eq!(
            line(&["Senegal"], "Senegal", (-17.45, 14.69, YearCe(1970.))),
            ["Senegal"]
        );
        // Empty survey years between colonial records still read occupied.
        assert_eq!(
            line(&[], "Colombia", (-74.07, 4.71, YearCe(1750.))),
            ["Spanish occupation"]
        );
        // A kingdom the survey names before any colonial line is not occupied.
        assert_eq!(
            line(&["Asante Kingdom"], "Ghana", (-1.62, 6.69, YearCe(1850.))),
            ["Asante Kingdom"]
        );
        assert_eq!(
            line(&["Goa"], "India", (73.9, 15.5, YearCe(1700.))),
            ["Goa"],
            "a named place with no colonial word or record stays as it is"
        );
    }
}
