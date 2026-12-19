//! Canada: New France, the British colonies and Rupert's Land, then the
//! Dominion. Treaties and agreements only date when the occupation reached
//! an area; where none was signed the peoples' lands are unceded.

use super::super::territories::date;
use super::{Hold, Settler, Start, boxed};
use crate::deep_time::YearCe;

const UNCEDED: &str = "unceded";

const INUIT: &str = "Inuit Nunangat";

/// Where the colonists held the land rather than only claiming it: the treaty
/// or agreement that reached each area, or where none was signed the first
/// lasting settlement or post of government. First box first.
const FRONTIER: &[Hold] = &[
    // Haida Gwaii: the first mission at Masset. The Haida never ceded it.
    (
        [-133.3, 51.8, -131.0, 54.3],
        YearCe(1876.),
        UNCEDED,
        "Haida Gwaii",
    ),
    // The Douglas Treaties around Fort Victoria and Nanaimo, 1850–54.
    ([-124.5, 48.2, -123.2, 49.3], YearCe(1850.), "", ""),
    // Nunatsiavut: the Labrador Inuit Land Claims Agreement.
    ([-64.5, 54.6, -58.0, 60.4], date(2005, 12, 1), "", INUIT),
    // Nunavik and Eeyou Istchee: the James Bay and Northern Québec Agreement.
    ([-80.0, 55.0, -63.5, 62.6], date(1975, 11, 11), "", INUIT),
    ([-80.0, 49.0, -70.0, 55.0], date(1975, 11, 11), "", ""),
    // The Inuvialuit Final Agreement.
    ([-141.0, 68.6, -110.0, 78.0], date(1984, 6, 5), "", INUIT),
    // Nunavut: the Nunavut Land Claims Agreement.
    ([-102.0, 60.0, -60.0, 84.0], date(1993, 5, 25), "", INUIT),
    ([-120.0, 67.5, -102.0, 84.0], date(1993, 5, 25), "", INUIT),
    // The Yukon: the North-West Mounted Police posts of the Klondike rush.
    ([-141.0, 60.0, -123.8, 69.7], YearCe(1898.), "", ""),
    // Treaty 10 in northern Saskatchewan.
    ([-110.0, 54.5, -102.0, 60.0], YearCe(1906.), "", ""),
    // Treaty 8, from Lesser Slave Lake to Great Slave Lake.
    ([-125.0, 54.5, -102.0, 62.6], YearCe(1899.), "", ""),
    // Treaty 11 on the Mackenzie.
    ([-136.0, 60.0, -102.0, 69.0], YearCe(1921.), "", ""),
    // Treaty 9 in northern Ontario.
    ([-89.0, 49.0, -79.5, 57.0], YearCe(1905.), "", ""),
    // Treaty 3 at Lake of the Woods.
    ([-95.2, 48.5, -90.0, 50.5], YearCe(1873.), "", ""),
    // The Robinson Treaties on Lakes Huron and Superior.
    ([-90.0, 45.8, -79.5, 49.0], YearCe(1850.), "", ""),
    // Red River: the Selkirk Treaty with Peguis.
    ([-97.6, 49.6, -96.6, 50.3], YearCe(1817.), "", ""),
    // Treaties 1 and 2 in Manitoba.
    ([-102.0, 49.0, -95.2, 52.0], YearCe(1871.), "", ""),
    // Treaty 5 around Lake Winnipeg and on Hudson Bay.
    ([-102.0, 50.5, -89.0, 60.0], YearCe(1875.), "", ""),
    // Treaty 4 in southern Saskatchewan.
    ([-110.0, 49.0, -102.0, 51.0], YearCe(1874.), "", ""),
    // Treaty 7 in southern Alberta.
    ([-117.0, 49.0, -110.0, 51.3], YearCe(1877.), "", ""),
    // Treaty 6 across the parklands.
    ([-117.0, 51.0, -102.0, 54.5], YearCe(1876.), "", ""),
    // British Columbia: the gold-rush colony of 1858. Almost no treaties.
    ([-139.1, 48.2, -114.0, 60.0], YearCe(1858.), UNCEDED, ""),
    // The Ottawa valley, Algonquin land never ceded: Wright's Town.
    ([-78.0, 45.0, -74.3, 47.0], YearCe(1800.), UNCEDED, ""),
    // Southern Ontario: the Crawford purchases and the Upper Canada surrenders.
    ([-83.5, 41.6, -74.3, 45.8], YearCe(1783.), "", ""),
    // Montréal (Ville-Marie).
    ([-74.5, 45.0, -72.5, 46.3], YearCe(1642.), UNCEDED, ""),
    // The Eastern Townships.
    ([-72.5, 45.0, -70.0, 46.0], YearCe(1792.), UNCEDED, ""),
    // Québec and the lower St Lawrence.
    ([-72.5, 46.0, -70.0, 47.5], YearCe(1608.), UNCEDED, ""),
    // The Saguenay and Lac Saint-Jean.
    ([-73.5, 47.5, -69.5, 49.5], YearCe(1838.), UNCEDED, ""),
    // The Gaspé.
    ([-67.5, 48.0, -64.0, 49.3], YearCe(1763.), UNCEDED, ""),
    // The Côte-Nord of Nitassinan.
    ([-70.0, 48.0, -57.0, 52.0], YearCe(1860.), UNCEDED, ""),
    // Labrador's interior: the air base at Goose Bay.
    ([-67.8, 51.4, -55.5, 60.4], YearCe(1941.), UNCEDED, ""),
    // Mi'kma'ki and Wolastokuk: Port-Royal. The Peace and Friendship Treaties
    // ceded no land.
    ([-67.5, 43.3, -59.6, 48.1], YearCe(1605.), UNCEDED, ""),
    // Ktaqmkuk (Newfoundland): Cupids.
    ([-59.5, 46.5, -52.5, 51.7], YearCe(1610.), UNCEDED, ""),
    // Elsewhere: the Dominion's first years.
    ([-180.0, -90.0, 180.0, 90.0], YearCe(1871.), "", ""),
];

fn start(lon: f64, lat: f64) -> Start {
    boxed(FRONTIER, lon, lat)
}

pub(super) const CANADA: Settler = Settler {
    names: &[
        "Canada",
        "Dominion of Canada",
        "New France",
        "Acadia",
        "Isle Saint-Jean",
        "Province of Quebec",
        "Province of Upper Canada",
        "Province of Lower Canada",
        "United Province of Canada",
        "Nova Scotia",
        "New Brunswick",
        "St. John's Island",
        "St. John's Island Colony",
        "Prince Edward Island Colony",
        "Newfoundland Colony",
        "Province of Avalon",
        "Crown Colony of Newfoundland",
        "Dominion of Newfoundland",
        "Commission Government of Newfoundland",
        "Rupert's Land",
        "Red River Colony",
        "North-West Territories",
        "Northwest Territories",
        "District of Keewatin",
        "British Arctic Territories",
        "Columbia District",
        "Vancouver Island",
        "the Queen Charlotte Islands",
        "British Columbia",
        "Yukon Territory",
        "Yukon",
        "Nunavut",
        "Ontario",
        "Quebec",
        "Manitoba",
        "Saskatchewan",
        "Alberta",
        "Prince Edward Island",
        "Newfoundland",
        "Newfoundland and Labrador",
    ],
    // New France's Louisiana and the Illinois Country, and the joint
    // occupation of the Oregon Country, lie south of today's border.
    foreign: &[
        "United States",
        "United States (disputed)",
        "Oregon Country",
        "OR NCA 1",
        "Louisiana",
        "French Louisiana",
        "Upper Louisiana",
        "Illinois Country",
        "Illinois County",
    ],
    states: &[
        "Canada",
        "Dominion of Canada",
        "Commission Government of Newfoundland",
    ],
    occupiers: &[
        ("French Colonial Empire", "French"),
        ("New France", "French"),
        ("English Empire", "English"),
        ("Dominion of Canada", "Canadian"),
        ("Canada", "Canadian"),
    ],
    occupier: "British",
    start,
    lands: "First Nations lands",
    own: None,
};
