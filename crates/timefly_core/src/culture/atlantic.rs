//! Survey fixes in Africa and the Americas, found by the occupation survey of
//! 17 December 2026: states for lines the survey leaves blank (the Funj and
//! Darfur sultanates, Lagos, Portuguese East Africa, the southern African
//! protectorates, Ceuta and Melilla, the Miskito Kingdom, Rapa Nui), country
//! names it leaves out under its provinces (Colombia, Ecuador, Peru,
//! Nicaragua, Honduras), names it gives too widely or with years attached
//! (Ethiopia's governments, Namibia over Walvis Bay), claims it draws where they never ruled (Argentina over the
//! Falklands, Spain on the Kalinago islands, Mexico over Chan Santa Cruz,
//! consulates shown as states), and Spain's claims beyond its frontier.
//! Dates and sources in data/culture/political/README.md.

mod outlines;

use super::rings::inside;
use super::rings::{Area, date};
use super::territories::area;
use crate::deep_time::YearCe;
use outlines::*;

/// Where a fix applies: a box (west, south, east, north) or outlines.
#[derive(Clone, Copy)]
enum Where {
    Box([f64; 4]),
    Outlines(&'static [&'static [[f64; 2]]]),
    /// The box, without the neighbours' regional outlines.
    Except([f64; 4], &'static [Area]),
    /// Any of these.
    Any(&'static [Where]),
    /// The first, outside the second.
    Minus(&'static Where, &'static Where),
}
use Where::*;

impl Where {
    fn covers(self, lon: f64, lat: f64) -> bool {
        match self {
            Box([w, s, e, n]) => w <= lon && lon <= e && s <= lat && lat <= n,
            Outlines(rings) => rings.iter().any(|r| inside(r, lon, lat)),
            Except(bounds, others) => {
                Box(bounds).covers(lon, lat) && area(lon, lat).is_none_or(|a| !others.contains(&a))
            }
            Any(places) => places.iter().any(|p| p.covers(lon, lat)),
            Minus(land, hole) => land.covers(lon, lat) && !hole.covers(lon, lat),
        }
    }
}

const ALL: Where = Box([-180., -90., 180., 90.]);
const CEUTA: Where = Box([-5.42, 35.86, -5.27, 35.92]);
const MELILLA: Where = Box([-2.97, 35.26, -2.92, 35.32]);
const ORAN: Where = Box([-0.8, 35.6, -0.5, 35.8]);
const TRIPOLI: Where = Box([13., 32.7, 13.4, 33.]);
/// The Funj heartland on the Blue and White Niles.
const SENNAR: Where = Box([31.5, 11.5, 36.5, 17.5]);
const DARFUR: Where = Box([21.8, 9.5, 27.9, 20.]);
const ZANZIBAR: Where = Box([39.1, -6.5, 39.9, -4.8]);
const LAGOS: Where = Box([3.2, 6.35, 3.6, 6.65]);
const WALVIS_BAY: Where = Box([14.35, -23.2, 14.7, -22.75]);
/// Grande Comore, Anjouan and Mohéli, without Mayotte.
const COMOROS: Where = Box([43.1, -12.6, 44.6, -11.3]);
/// Lourenço Marques (Maputo).
const MAPUTO: Where = Box([32.3, -26.2, 32.8, -25.7]);
/// Mozambique south of the Save and west of Inhambane, the Gaza kingdom's
/// land; and Mozambique north of the Save.
const GAZA: Where = Except(
    [30., -27., 34.9, -21.],
    &[Area::SouthAfrica, Area::Eswatini, Area::Zimbabwe],
);
/// Mozambique, with the Island of Mozambique, the colony's first capital.
const MOZAMBIQUE_ALL: Where = Any(&[Outlines(&[MOZAMBIQUE]), Box([40.6, -15.1, 40.8, -14.95])]);
const NORTH_OF_SAVE: Where = Except(
    [30., -21., 41., -10.],
    &[Area::Zimbabwe, Area::Malawi, Area::Zambia],
);
/// Tacna, which Chile held from the Battle of Tacna until the Treaty of
/// Lima took effect.
const TACNA: Where = Box([-71.1, -18.4, -69.4, -16.6]);
const FALKLANDS: Where = Box([-61.6, -52.5, -57.6, -50.9]);
const SOUTH_GEORGIA: Where = Box([-38.5, -55.2, -26., -53.5]);
const TRINIDAD: Where = Box([-62., 10., -60.8, 11.4]);
/// The Lesser Antilles from Anguilla to Grenada.
const LESSER_ANTILLES: Where = Box([-63.2, 11.9, -59.4, 18.6]);
/// The Bahamas, in two boxes that miss Cuba.
const BAHAMAS_NORTH: Where = Box([-79.5, 23.4, -74., 27.3]);
const BAHAMAS_SOUTH: Where = Box([-74.5, 20.9, -72.7, 23.4]);
/// Eastern Yucatán, where the Maya of Chan Santa Cruz held out.
const CHAN_SANTA_CRUZ: Where = Box([-89.3, 17.8, -86.7, 20.6]);
const RAPA_NUI: Where = Box([-109.5, -27.3, -109.2, -27.]);
/// Patagonia and the pampas beyond the Río Salado frontier of 1776, in two
/// boxes that miss the Falklands, where Spain kept Puerto Soledad.
const PATAGONIA_WEST: Where = Box([-76., -56., -62., -35.6]);
const PATAGONIA_EAST: Where = Box([-62., -42., -56., -35.6]);
/// Colonia del Sacramento, across the river from Buenos Aires.
const COLONIA: Where = Box([-57.95, -34.55, -57.7, -34.35]);
/// Cape Breton, the French Île-Royale.
const CAPE_BRETON: Where = Box([-61.35, 45.5, -59.6, 47.15]);
/// The Treaty of Utrecht left France Cape Breton, and Louisbourg fell for good in 1758.
const ILE_ROYALE: (YearCe, YearCe) = (date(1713, 4, 11), date(1758, 7, 26));
/// The Tangier International Zone.
const TANGIER: Where = Box([-6., 35.55, -5.6, 35.85]);
/// The Gran Chaco west of the Paraná.
const CHACO: Where = Box([-63.5, -28., -58.9, -22.]);
const ACRE: Where = Box([-74., -11.2, -66.6, -7.1]);
const GALAPAGOS: Where = Box([-92.1, -1.6, -89., 0.8]);
const MOSQUITIA: Where = Outlines(&[MOSQUITIA_NI_0, MOSQUITIA_NI_1, MOSQUITIA_NI_2, MOSQUITIA_HN]);
const MOSQUITIA_NICARAGUA: Where = Outlines(&[MOSQUITIA_NI_0, MOSQUITIA_NI_1, MOSQUITIA_NI_2]);
const MOSQUITIA_HONDURAS: Where = Outlines(&[MOSQUITIA_HN]);
/// Oromia, without Addis Ababa, Harar and Dire Dawa inside it.
const OROMIA_LAND: Where = Minus(
    &Outlines(&[OROMIA]),
    &Outlines(&[
        ETHIOPIA_ENCLAVES_0,
        ETHIOPIA_ENCLAVES_1,
        ETHIOPIA_ENCLAVES_2,
    ]),
);
/// The Chagos Archipelago.
const CHAGOS: Where = Box([70.8, -7.6, 72.7, -4.9]);
/// The US naval base at Guantánamo Bay.
const GUANTANAMO_BASE: Where = Box([-75.25, 19.85, -75.05, 19.99]);
/// The Canal Zone, without Colón inside it.
const CANAL_ZONE_LAND: Where = Minus(&Outlines(&[CANAL_ZONE]), &Outlines(&[COLON]));
/// St Thomas, St John and St Croix, clear of the British Virgin Islands.
const US_VIRGIN_ISLANDS: Where = Any(&[
    Box([-65.1, 18.27, -64.82, 18.42]),
    Box([-64.81, 18.29, -64.66, 18.37]),
    Box([-64.92, 17.66, -64.55, 17.8]),
]);
/// The Dutch Caribbean: Aruba, Curaçao and Bonaire; Sint Maarten's Dutch
/// side, Sint Eustatius and Saba.
const DUTCH_LEEWARD: Where = Any(&[
    Box([-70.1, 12.38, -69.84, 12.65]),
    Box([-69.2, 12.0, -68.7, 12.42]),
    Box([-68.45, 11.98, -68.18, 12.33]),
]);
const SINT_MAARTEN: Where = Box([-63.15, 18.0, -62.99, 18.06]);
const DUTCH_WINDWARD: Where = Any(&[
    Box([-63.0, 17.46, -62.94, 17.53]),
    Box([-63.26, 17.6, -63.2, 17.66]),
]);
/// Britain's island territories in the Atlantic.
const BERMUDA: Where = Box([-64.95, 32.2, -64.6, 32.45]);
const CAYMAN: Where = Box([-81.45, 19.25, -79.7, 19.8]);
const BRITISH_VIRGIN_ISLANDS: Where = Box([-64.85, 18.38, -64.25, 18.78]);
const TURKS_AND_CAICOS: Where = Box([-72.5, 21.15, -71.05, 22.0]);
const MONTSERRAT: Where = Box([-62.25, 16.66, -62.13, 16.83]);
const ANGUILLA: Where = Box([-63.2, 18.15, -62.95, 18.3]);
const ST_HELENA: Where = Box([-5.8, -16.05, -5.6, -15.85]);

/// Spain's independence-era neighbours: Mexico from the Treaty of Córdoba.
const MEXICO_FREE: YearCe = date(1821, 9, 27);
/// The Treaty of Managua (Nicaragua's Mosquito Reserve) and the Wyke–Cruz
/// Treaty's ratification (Honduras's Mosquitia).
const MANAGUA: YearCe = date(1860, 1, 28);
const WYKE_CRUZ: YearCe = date(1860, 11, 28);
/// Nicaragua's "reincorporation" of the Mosquito Reserve.
const REINCORPORATION: YearCe = date(1894, 11, 20);

/// The state a blank line names, where, and from when until when.
type Blank = (&'static str, Where, YearCe, YearCe);

/// In order: the first that covers the point and year names it.
const BLANKS: &[Blank] = &[
    // Spain held Ceuta from the Portuguese Restoration (confirmed by the
    // Treaty of Lisbon) and Melilla from 1497.
    ("Spain", CEUTA, date(1668, 2, 13), YearCe::INFINITY),
    ("Spain", MELILLA, date(1497, 9, 17), YearCe::INFINITY),
    // The Funj sultanate until Sennar surrendered to Ismail Pasha; Darfur
    // until Zubayr's victory at Manawashi, and again under Ali Dinar.
    ("Funj Sultanate", SENNAR, YearCe(1504.), date(1821, 6, 14)),
    (
        "Sultanate of Darfur",
        DARFUR,
        YearCe(1603.),
        date(1874, 10, 24),
    ),
    (
        "Sultanate of Darfur",
        DARFUR,
        YearCe(1898.),
        date(1916, 11, 6),
    ),
    // French Djibouti, which the survey leaves blank: Obock from its
    // purchase, French Somaliland, then the Afars and the Issas.
    (
        "Obock",
        Outlines(&[DJIBOUTI]),
        date(1862, 3, 11),
        date(1896, 5, 20),
    ),
    (
        "French Somaliland",
        Outlines(&[DJIBOUTI]),
        date(1896, 5, 20),
        date(1967, 7, 5),
    ),
    (
        "French Territory of the Afars and the Issas",
        Outlines(&[DJIBOUTI]),
        date(1967, 7, 5),
        date(1977, 6, 27),
    ),
    // Britain annexed Lagos on 6 August 1861.
    ("Kingdom of Lagos", LAGOS, YearCe(1600.), date(1861, 8, 6)),
    // Walvis Bay: annexed by Britain on 12 March 1878, handed to Namibia on
    // 1 March 1994.
    (
        "Walvis Bay",
        WALVIS_BAY,
        date(1878, 3, 12),
        date(1994, 3, 1),
    ),
    (
        "German South West Africa",
        Outlines(&[NAMIBIA]),
        date(1884, 8, 7),
        date(1915, 7, 9),
    ),
    (
        "South West Africa",
        Outlines(&[NAMIBIA]),
        date(1915, 7, 9),
        date(1990, 3, 21),
    ),
    (
        "Bechuanaland Protectorate",
        Outlines(&[BOTSWANA]),
        date(1885, 3, 31),
        date(1966, 9, 30),
    ),
    (
        "Swaziland",
        Outlines(&[ESWATINI]),
        YearCe(1903.),
        date(1968, 9, 6),
    ),
    // The Comoros as a French territory of their own, after Madagascar.
    ("Comoros", COMOROS, date(1946, 5, 9), date(1975, 7, 6)),
    // Portugal's fort at Lourenço Marques from 1787; Soshangane's Gaza
    // kingdom held the south until Gungunhana's capture.
    (
        "Portuguese East Africa",
        MAPUTO,
        YearCe(1787.),
        date(1975, 6, 25),
    ),
    ("Gaza Empire", GAZA, YearCe(1828.), date(1895, 12, 28)),
    (
        "Captaincy of Mozambique",
        NORTH_OF_SAVE,
        YearCe(1505.),
        YearCe(1752.),
    ),
    (
        "Portuguese East Africa",
        NORTH_OF_SAVE,
        YearCe(1752.),
        date(1895, 12, 28),
    ),
    (
        "Portuguese East Africa",
        MOZAMBIQUE_ALL,
        date(1895, 12, 28),
        date(1975, 6, 25),
    ),
    (
        "People's Republic of Mozambique",
        MOZAMBIQUE_ALL,
        date(1975, 6, 25),
        date(1990, 11, 30),
    ),
    (
        "Mozambique",
        MOZAMBIQUE_ALL,
        date(1990, 11, 30),
        YearCe::INFINITY,
    ),
    // The Miskito kings, under British protection from the 1650s; the
    // Mosquito Reserve after the Treaty of Managua.
    (
        "Miskito Kingdom",
        MOSQUITIA_NICARAGUA,
        YearCe(1655.),
        MANAGUA,
    ),
    (
        "Miskito Kingdom",
        MOSQUITIA_HONDURAS,
        YearCe(1655.),
        WYKE_CRUZ,
    ),
    (
        "Mosquito Reserve",
        MOSQUITIA_NICARAGUA,
        MANAGUA,
        REINCORPORATION,
    ),
    // British since 1833; the survey reads Argentina's claim.
    (
        "Falkland Islands",
        FALKLANDS,
        date(1833, 1, 3),
        YearCe::INFINITY,
    ),
    // Arica was Peru's from independence until the War of the Pacific.
    (
        "Peru",
        Outlines(&[ARICA]),
        date(1821, 7, 28),
        date(1880, 6, 7),
    ),
    // Chile annexed Rapa Nui on 9 September 1888.
    ("Rapa Nui", RAPA_NUI, YearCe(1000.), date(1888, 9, 9)),
];

/// A survey name that holds too long or reaches too far: the name, what it
/// reads instead, where, and from when until when.
type Renamed = (&'static str, &'static str, Where, YearCe, YearCe);

const RENAMED: &[Renamed] = &[
    // Namibia took Walvis Bay only in 1994.
    (
        "Namibia",
        "Walvis Bay",
        WALVIS_BAY,
        date(1990, 3, 21),
        date(1994, 3, 1),
    ),
    (
        "Turco-Egyptian Sudan",
        "Sultanate of Darfur",
        DARFUR,
        YearCe(1603.),
        date(1874, 10, 24),
    ),
    (
        "Anglo-Egyptian Sudan",
        "Sultanate of Darfur",
        DARFUR,
        YearCe(1898.),
        date(1916, 11, 6),
    ),
    (
        "Northern Territories",
        "Northern Territories of the Gold Coast",
        ALL,
        YearCe(1897.),
        date(1957, 3, 6),
    ),
    (
        "Danish Colonial Empire (1733-1917)",
        "Danish West Indies",
        ALL,
        YearCe(1672.),
        date(1917, 3, 31),
    ),
    (
        "Acadia",
        "Île-Royale",
        CAPE_BRETON,
        ILE_ROYALE.0,
        ILE_ROYALE.1,
    ),
    (
        "British occupation",
        "French occupation",
        CAPE_BRETON,
        ILE_ROYALE.0,
        ILE_ROYALE.1,
    ),
    (
        "Nova Scotia",
        "New France",
        CAPE_BRETON,
        ILE_ROYALE.0,
        ILE_ROYALE.1,
    ),
];

/// A claim the survey draws where the claimant did not rule: the name,
/// where, and from when until when.
type Dropped = (&'static str, Where, YearCe, YearCe);

const DROPPED: &[Dropped] = &[
    // Colônia was Portugal's fort in Spanish country (`colonies`).
    (
        "Viceroyalty of Peru",
        COLONIA,
        YearCe(1681.),
        date(1777, 6, 3),
    ),
    // Belgium was one of the Tangier zone's eight powers, not its ruler.
    (
        "Belgian colonial empire",
        TANGIER,
        YearCe(0.),
        YearCe::INFINITY,
    ),
    // Zanzibar was never part of Tanganyika Territory.
    (
        "Tanganyika Territory",
        ZANZIBAR,
        YearCe(0.),
        YearCe::INFINITY,
    ),
    // British consular districts, not states.
    ("Bight of Benin", ALL, YearCe(0.), YearCe::INFINITY),
    ("Bight of Biafra", ALL, YearCe(0.), YearCe::INFINITY),
    // Spanish Oran and Tripoli.
    (
        "Regency of Algiers",
        ORAN,
        date(1509, 5, 17),
        date(1708, 1, 20),
    ),
    (
        "Regency of Algiers",
        ORAN,
        date(1732, 7, 1),
        date(1792, 2, 29),
    ),
    (
        "Ottoman Empire",
        TRIPOLI,
        date(1510, 7, 25),
        date(1551, 8, 15),
    ),
    // Argentina has claimed the Falklands since Britain took them in 1833;
    // it never ruled South Georgia.
    ("Argentina", FALKLANDS, date(1833, 1, 3), YearCe::INFINITY),
    (
        "Argentine Confederation",
        FALKLANDS,
        date(1833, 1, 3),
        YearCe::INFINITY,
    ),
    (
        "Tierra del Fuego",
        SOUTH_GEORGIA,
        YearCe(0.),
        YearCe::INFINITY,
    ),
    (
        "Territorio Nacional de la Tierra del Fuego",
        SOUTH_GEORGIA,
        YearCe(0.),
        YearCe::INFINITY,
    ),
    (
        "Viceroyalty of New Spain",
        ALL,
        MEXICO_FREE,
        YearCe::INFINITY,
    ),
    (
        "State of Venezuela",
        TRINIDAD,
        YearCe(1797.),
        YearCe::INFINITY,
    ),
    (
        "British Guiana",
        LESSER_ANTILLES,
        YearCe(0.),
        YearCe::INFINITY,
    ),
    (
        "British Guiana",
        BRITISH_VIRGIN_ISLANDS,
        YearCe(0.),
        YearCe::INFINITY,
    ),
    // Spain never settled the Kalinago islands, Trinidad before 1592, or
    // the Bahamas after it carried off the Lucayans.
    (
        "Spanish Empire",
        LESSER_ANTILLES,
        YearCe(0.),
        YearCe::INFINITY,
    ),
    ("Spanish Empire", TRINIDAD, YearCe(0.), YearCe(1592.)),
    ("Spanish Empire", BAHAMAS_NORTH, YearCe(0.), YearCe(1648.)),
    ("Spanish Empire", BAHAMAS_SOUTH, YearCe(0.), YearCe(1648.)),
    ("Spanish Empire", MOSQUITIA, YearCe(0.), YearCe::INFINITY),
    // The Maya of Chan Santa Cruz until Mexico took their capital.
    ("Mexico", CHAN_SANTA_CRUZ, YearCe(1850.), date(1901, 5, 4)),
];

/// Lands Spain claimed beyond its frontier, where the colonial table gives
/// no occupation: where, and from when until independence.
const SPANISH_CLAIMS: &[(Where, YearCe, YearCe)] = &[
    (PATAGONIA_WEST, YearCe(1536.), date(1810, 5, 25)),
    (PATAGONIA_EAST, YearCe(1536.), date(1810, 5, 25)),
    (CHACO, YearCe(1536.), date(1810, 5, 25)),
    (ACRE, YearCe(1538.), date(1825, 8, 6)),
    (GALAPAGOS, YearCe(1535.), date(1822, 5, 24)),
    (RAPA_NUI, date(1770, 11, 20), date(1818, 2, 12)),
    (MOSQUITIA, YearCe(1524.), date(1821, 9, 15)),
];

/// The survey's provinces with no country above them: the country's names
/// from independence, where, and a land inside it that another state held
/// from one date until another.
type Country = (
    &'static [(YearCe, &'static str)],
    Where,
    Option<(Where, YearCe, YearCe)>,
);

const COUNTRIES: &[Country] = &[
    (
        &[
            (date(1831, 11, 21), "Republic of New Granada"),
            (date(1858, 5, 22), "Granadine Confederation"),
            (date(1863, 5, 8), "United States of Colombia"),
            (date(1886, 8, 7), "Colombia"),
        ],
        Outlines(&[COLOMBIA]),
        None,
    ),
    (
        &[(date(1830, 5, 13), "Ecuador")],
        Outlines(&[
            ECUADOR_0, ECUADOR_1, ECUADOR_2, ECUADOR_3, ECUADOR_4, ECUADOR_5, ECUADOR_6, ECUADOR_7,
        ]),
        None,
    ),
    (
        &[(date(1821, 7, 28), "Peru")],
        Outlines(&[PERU]),
        Some((TACNA, date(1880, 5, 26), date(1929, 8, 28))),
    ),
    (
        &[(date(1838, 4, 30), "Nicaragua")],
        Outlines(&[NICARAGUA]),
        Some((MOSQUITIA_NICARAGUA, YearCe(0.), REINCORPORATION)),
    ),
    (
        &[(date(1838, 11, 5), "Honduras")],
        Outlines(&[HONDURAS_0, HONDURAS_1]),
        Some((MOSQUITIA_HONDURAS, YearCe(0.), WYKE_CRUZ)),
    ),
];

pub(super) fn fill(survey: Vec<String>, (lon, lat, year): (f64, f64, YearCe)) -> Vec<String> {
    let at = (lon, lat, year);
    let mut labels: Vec<String> = Vec::new();
    for label in survey.into_iter().filter(|l| !dropped(l, at)) {
        let label = renamed(ethiopia(label, year), at);
        if !labels.contains(&label) {
            labels.push(label);
        }
    }
    if labels.is_empty() {
        labels.extend(blank(at).map(str::to_owned));
    }
    labels.extend(country(&labels, at).map(str::to_owned));
    if claimed(at) && !labels.iter().any(|l| l.ends_with("Spanish claim")) {
        labels.push("Spanish claim".to_owned());
    }
    labels
}

/// The state of the day where the survey names none, or only the power
/// above a colony.
pub(super) fn blank((lon, lat, year): (f64, f64, YearCe)) -> Option<&'static str> {
    BLANKS
        .iter()
        .find(|(_, area, from, until)| *from <= year && year < *until && area.covers(lon, lat))
        .map(|(name, ..)| *name)
}

fn dropped(label: &str, (lon, lat, year): (f64, f64, YearCe)) -> bool {
    DROPPED.iter().any(|(name, area, from, until)| {
        *name == label && *from <= year && year < *until && area.covers(lon, lat)
    })
}

fn renamed(label: String, (lon, lat, year): (f64, f64, YearCe)) -> String {
    RENAMED
        .iter()
        .find(|(from, _, area, start, end)| {
            *from == label && *start <= year && year < *end && area.covers(lon, lat)
        })
        .map_or(label, |(_, to, ..)| (*to).to_owned())
}

/// The survey names Ethiopia's records by their years ("Ethiopia
/// (1962-1991)"); they read by the government of the day.
fn ethiopia(label: String, year: YearCe) -> String {
    if !label.starts_with("Ethiopia (") {
        return label;
    }
    const ERAS: [(YearCe, &str); 5] = [
        (date(1974, 9, 12), "Ethiopian Empire"),
        (
            date(1987, 9, 10),
            "Provisional Military Government of Socialist Ethiopia",
        ),
        (
            date(1991, 5, 28),
            "People's Democratic Republic of Ethiopia",
        ),
        (date(1995, 8, 21), "Transitional Government of Ethiopia"),
        (YearCe::INFINITY, "Ethiopia"),
    ];
    ERAS.iter()
        .find(|(until, _)| year < *until)
        .map_or(label, |(_, name)| (*name).to_owned())
}

/// The country the survey leaves out under its provinces, unless a label
/// already names it or a land inside it still read its own state.
fn country(labels: &[String], (lon, lat, year): (f64, f64, YearCe)) -> Option<&'static str> {
    let (names, ..) = COUNTRIES.iter().find(|(names, area, own)| {
        area.covers(lon, lat)
            && names.first().is_some_and(|(from, _)| *from <= year)
            && !own.is_some_and(|(land, from, until)| {
                from <= year && year < until && land.covers(lon, lat)
            })
    })?;
    if labels.iter().any(|l| names.iter().any(|(_, n)| n == l)) {
        return None;
    }
    names
        .iter()
        .rev()
        .find(|(from, _)| *from <= year)
        .map(|(_, n)| *n)
}

fn claimed((lon, lat, year): (f64, f64, YearCe)) -> bool {
    SPANISH_CLAIMS
        .iter()
        .any(|(area, from, until)| *from <= year && year < *until && area.covers(lon, lat))
}

/// The colony-table name for a land the survey's country records miss or
/// get wrong: Djibouti under the survey's British Somaliland, the British
/// Southern Cameroons, the Mosquito Coast, the lands held against their
/// people (Ethiopia's Ogaden and Oromia, Ceuta and Melilla, Cabinda,
/// Azawad, Biafra, the Casamance, the Chagos; Wallmapu, Puelmapu, Rapa
/// Nui, Arica and Tacna, Guantánamo Bay, the Canal Zone and the island
/// territories), and the countries whose records are missing.
pub(super) fn region(lon: f64, lat: f64) -> Option<&'static str> {
    const REGIONS: [(&str, Where); 38] = [
        ("Djibouti", Outlines(&[DJIBOUTI])),
        ("Southern Cameroons", Outlines(&[SOUTHERN_CAMEROONS])),
        ("Ogaden", Outlines(&[OGADEN])),
        ("Ceuta", CEUTA),
        ("Melilla", MELILLA),
        ("Cabinda", Outlines(&[CABINDA])),
        ("Azawad", Outlines(&[AZAWAD])),
        ("Oromia", OROMIA_LAND),
        ("Biafra", Outlines(&[BIAFRA])),
        ("Casamance", Outlines(&[CASAMANCE])),
        ("Chagos", CHAGOS),
        ("Wallmapu", Outlines(&[WALLMAPU_0, WALLMAPU_1])),
        ("Puelmapu", Outlines(&[PUELMAPU])),
        ("Rapa Nui", RAPA_NUI),
        ("Arica", Outlines(&[ARICA])),
        ("Tacna", TACNA),
        ("Guantánamo Bay Naval Base", GUANTANAMO_BASE),
        ("Panama Canal Zone", CANAL_ZONE_LAND),
        ("United States Virgin Islands", US_VIRGIN_ISLANDS),
        ("Dutch Leeward Islands", DUTCH_LEEWARD),
        ("Sint Maarten", SINT_MAARTEN),
        ("Dutch Windward Islands", DUTCH_WINDWARD),
        ("Bermuda", BERMUDA),
        ("Cayman Islands", CAYMAN),
        ("British Virgin Islands", BRITISH_VIRGIN_ISLANDS),
        ("Turks and Caicos Islands", TURKS_AND_CAICOS),
        ("Montserrat", MONTSERRAT),
        ("Anguilla", ANGUILLA),
        ("Falkland Islands", FALKLANDS),
        ("Saint Helena", ST_HELENA),
        ("Mosquitia", MOSQUITIA_NICARAGUA),
        ("Honduran Mosquitia", MOSQUITIA_HONDURAS),
        ("Mozambique", MOZAMBIQUE_ALL),
        ("Colombia", Outlines(&[COLOMBIA])),
        (
            "Ecuador",
            Outlines(&[
                ECUADOR_0, ECUADOR_1, ECUADOR_2, ECUADOR_3, ECUADOR_4, ECUADOR_5, ECUADOR_6,
                ECUADOR_7,
            ]),
        ),
        ("Peru", Outlines(&[PERU])),
        ("Nicaragua", Outlines(&[NICARAGUA])),
        ("Honduras", Outlines(&[HONDURAS_0, HONDURAS_1])),
    ];
    REGIONS
        .iter()
        .find(|(_, area)| area.covers(lon, lat))
        .map(|(name, _)| *name)
}

const ETHIOPIA: &[&str] = &[
    "Ethiopian Empire",
    "Provisional Military Government of Socialist Ethiopia",
    "People's Democratic Republic of Ethiopia",
    "Transitional Government of Ethiopia",
    "Ethiopia",
];

/// A held land's own names, each from a year.
type Names = &'static [(YearCe, &'static str)];

/// Lands held against their people that read by their own name in place
/// of the holding state's: the colony-table name, its own names, and the
/// survey's names for the holding state, which the occupation replaces
/// there.
const HELD: &[(&str, Names, &[&str])] = &[
    ("Ceuta", &[(YearCe(0.), "Ceuta")], &[]),
    ("Melilla", &[(YearCe(0.), "Melilla")], &[]),
    (
        "Cabinda",
        &[(YearCe(0.), "Cabinda")],
        &["Angola", "People's Republic of Angola"],
    ),
    ("Ogaden", &[(YearCe(0.), "Ogaden")], ETHIOPIA),
    ("Oromia", &[(YearCe(0.), "Oromia")], ETHIOPIA),
    ("Eritrea", &[(YearCe(0.), "Eritrea")], ETHIOPIA),
    (
        "Azawad",
        &[(YearCe(0.), "Azawad")],
        &["Mali", "Republic of Mali"],
    ),
    (
        "Biafra",
        &[(YearCe(0.), "Biafra")],
        &[
            "Nigeria",
            "Federal Military Government of Nigeria",
            "Federal Republic of Nigeria",
        ],
    ),
    (
        "Casamance",
        &[(YearCe(0.), "Casamance")],
        &["Senegal", "Republic of Senegal"],
    ),
    (
        "South Sudan",
        &[(YearCe(0.), "South Sudan")],
        &["Sudan", "Republic of the Sudan"],
    ),
    ("Wallmapu", &[(YearCe(0.), "Wallmapu")], CHILE),
    (
        "Puelmapu",
        &[(YearCe(0.), "Puelmapu")],
        &["Argentina", "Argentine Republic"],
    ),
    ("Rapa Nui", &[(YearCe(0.), "Rapa Nui")], CHILE),
    ("Arica", &[(YearCe(0.), "Arica")], TACNA_ARICA),
    ("Tacna", &[(YearCe(0.), "Tacna")], TACNA_ARICA),
    (
        "Mosquitia",
        &[(YearCe(0.), "Mosquitia")],
        &["Nicaragua", "Republic of Nicaragua"],
    ),
    (
        "Honduran Mosquitia",
        &[(YearCe(0.), "Mosquitia")],
        &["Honduras", "Republic of Honduras"],
    ),
    (
        "Guantánamo Bay Naval Base",
        &[
            (YearCe(0.), "Guantánamo"),
            (date(1903, 12, 10), "Guantánamo Bay Naval Base"),
        ],
        &["Cuba", "Republic of Cuba"],
    ),
    (
        "Panama Canal Zone",
        &[
            (YearCe(0.), "Panamá"),
            (date(1904, 5, 4), "Panama Canal Zone"),
        ],
        &["Panama", "Republic of Panama", "United States"],
    ),
    (
        "United States Virgin Islands",
        &[
            (YearCe(0.), "Danish West Indies"),
            (date(1917, 3, 31), "United States Virgin Islands"),
        ],
        &[],
    ),
    (
        "Greenland",
        &[(YearCe(0.), "Nunaat")],
        &["Denmark–Norway", "Denmark", "Danish Realm"],
    ),
    (
        "Dutch Leeward Islands",
        &[
            (YearCe(0.), "Curaçao"),
            (YearCe(1845.), "Curaçao and Dependencies"),
            (YearCe(1948.), "Netherlands Antilles"),
        ],
        &[],
    ),
    (
        "Sint Maarten",
        &[
            (YearCe(0.), "Sint Maarten"),
            (YearCe(1845.), "Curaçao and Dependencies"),
            (YearCe(1948.), "Netherlands Antilles"),
        ],
        &[],
    ),
    (
        "Dutch Windward Islands",
        &[
            (YearCe(0.), "Sint Eustatius and Saba"),
            (YearCe(1845.), "Curaçao and Dependencies"),
            (YearCe(1948.), "Netherlands Antilles"),
        ],
        &[],
    ),
    ("Bermuda", &[(YearCe(0.), "Bermuda")], &[]),
    ("Cayman Islands", &[(YearCe(0.), "Cayman Islands")], &[]),
    (
        "British Virgin Islands",
        &[(YearCe(0.), "British Virgin Islands")],
        &[],
    ),
    (
        "Turks and Caicos Islands",
        &[(YearCe(0.), "Turks and Caicos Islands")],
        &[],
    ),
    ("Montserrat", &[(YearCe(0.), "Montserrat")], &[]),
    ("Anguilla", &[(YearCe(0.), "Anguilla")], &[]),
    ("Falkland Islands", &[(YearCe(0.), "Falkland Islands")], &[]),
    ("Saint Helena", &[(YearCe(0.), "Saint Helena")], &[]),
];

const CHILE: &[&str] = &["Chile", "Republic of Chile"];
const TACNA_ARICA: &[&str] = &[
    "Chile",
    "Tacna-Arica territorial dispute (claimed by CL;PE)",
];

/// Whether a label names the state holding one of those lands, which its
/// occupation line replaces.
pub(super) fn holder(country: &str, label: &str) -> bool {
    HELD.iter()
        .any(|(name, _, states)| *name == country && states.contains(&label))
}

/// The name one of those lands reads by under its occupation.
pub(super) fn own_name(country: &str, year: YearCe) -> Option<&'static str> {
    let (_, names, _) = HELD.iter().find(|(name, ..)| *name == country)?;
    names
        .iter()
        .rev()
        .find(|(from, _)| *from <= year)
        .map(|(_, name)| *name)
}

/// Every dated row of this module's tables, for the check that a stop shows it: name, from, until.
#[cfg(test)]
pub(super) fn dated_rows() -> Vec<(String, YearCe, YearCe)> {
    let blanks = BLANKS.iter().map(|b| (b.0, b.2, b.3));
    let renamed = RENAMED.iter().map(|r| (r.0, r.3, r.4));
    let dropped = DROPPED.iter().map(|d| (d.0, d.2, d.3));
    blanks
        .chain(renamed)
        .chain(dropped)
        .map(|(name, from, until)| (name.to_owned(), from, until))
        .collect()
}
