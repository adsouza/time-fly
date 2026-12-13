//! A chronology entry can end while the people and place continue.
//! These arrivals leave historical spans, settlement dates and borders alone.

use super::political::{Ring, within};
use super::territories::{Area, date};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Community<'a> {
    from: u16,
    #[serde(default)]
    land_only: bool,
    caption: &'a str,
    #[serde(deserialize_with = "super::regional::outline")]
    outline: Ring,
}

static COMMUNITIES: LazyLock<Vec<Community>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/political/homelands.json"
    ))
    .expect("community captions")
});

// An area may support several communities. Keep each matching caption in
// reading order. In Aotearoa the wider Māori arrival gives context to
// the local iwi and hapū. Elsewhere a broad label can fill gaps.
pub(super) fn communities(
    lon: f64,
    lat: f64,
    year: f64,
    nunaat: bool,
    area: Option<Area>,
    in_region: impl Fn(&str) -> bool,
) -> Vec<&'static str> {
    if year < 1280. {
        return Vec::new();
    }
    let mut lines = Vec::new();
    if area == Some(Area::Rekohu) {
        if year >= 1500. {
            lines.push("Moriori · Rēkohu");
        }
        if year >= date(1835, 11, 17) {
            lines.push("Ngāti Mutunga and Ngāti Tama · Wharekauri");
        }
    } else if matches!(area, Some(Area::Northland | Area::Waikato | Area::Aotearoa))
        || in_region("new-zealand")
    {
        lines.push(if year < 1840. {
            "Māori · Aotearoa · since 1280 CE"
        } else {
            "Māori · Aotearoa"
        });
    }
    if year >= 1950. && nunaat {
        lines.push("Inuit · Nunaat");
    }
    for community in COMMUNITIES.iter() {
        if year >= f64::from(community.from)
            && within(std::slice::from_ref(&community.outline), lon, lat)
            && (!community.land_only || crate::hydrology::coastmask::land_at(lat, lon))
        {
            lines.push(community.caption);
        }
    }
    if lines.is_empty() && year >= 1788. && in_region("australia") {
        lines.push("Aboriginal and Torres Strait Islander peoples · Australia");
    }
    if lines.is_empty()
        && year >= 1883.
        && area != Some(Area::Araucania)
        && in_region("southern-chile")
    {
        lines.push("Mapuche · Southern Chile");
    }
    // The chronology's broad Iroquoia box also reaches Toronto. Keep
    // the general fallback on the New York side, away from Lake Ontario.
    if lines.is_empty()
        && year >= 1790.
        && (-79.1..=-74.1).contains(&lon)
        && (42.0..=43.25).contains(&lat)
        && in_region("iroquoia")
        && crate::hydrology::coastmask::land_at(lat, lon)
    {
        lines.push("Haudenosaunee homelands · New York");
    }
    if year >= 1950. && in_region("swahili-coast") {
        lines.push("Swahili communities · East African coast");
    }
    if year >= 1950. && in_region("buganda") {
        lines.push("Baganda · Buganda");
    }
    if year >= 1914. && in_region("kongo") && area != Some(Area::Kinshasa) {
        lines.push("Bakongo · Lower Congo");
    }
    if year >= 1836. && in_region("oyo") {
        lines.push("Yoruba communities · Oyo region");
    }
    lines
}

impl Area {
    pub(super) fn regional_culture(self, lat: f64, year: f64) -> Option<&'static str> {
        use Area::*;
        Some(match self {
            HaidaGwaii if year >= 1785. => "Haida Nation · Haida Gwaii",
            Makah if year >= 1785. => "Makah · Cape Flattery and Neah Bay",
            Hawaii if year >= 1795. => "Kānaka Maoli · Hawaiʻi",
            Araucania if year >= 1100. => "Mapuche · Araucanía",
            Nunavut if year >= 1950. => "Inuit · Nunavut · Inuit Nunangat",
            Inuvialuit if year >= 1950. => {
                "Inuvialuit · Inuvialuit Settlement Region · Inuit Nunangat"
            }
            Nunavik if year >= 1950. => "Inuit · Nunavik · Inuit Nunangat",
            Nunatsiavut if year >= 1950. => "Inuit · Nunatsiavut · Inuit Nunangat",
            Sapmi if year >= 1000. => "Sámi · Sápmi",
            Hokkaido if year >= 1869. => "Ainu · Hokkaidō",
            Hokkaido if year >= 1300. => "Ainu · Ezo",
            Kurils if year >= 1945. || (lat >= 47. && year >= 1884.) => {
                "Ainu heritage · Kuril Islands"
            }
            Kurils if year >= 1500. => "Ainu · Kuril Islands",
            SouthSakhalin if year >= 1945. => "Ainu heritage · Southern Sakhalin",
            SouthSakhalin if year >= 1500. => "Ainu · Southern Sakhalin",
            Ryukyu if year >= 1429. => "Ryūkyūan peoples · Okinawa and the southern islands",
            Amami if year >= 1429. => "Ryūkyūan peoples · Amami Islands",
            Korea if year >= 1897. => "Korean people · Korean Peninsula",
            TimorLeste if year >= 1859. => "Timorese communities · Timor-Leste",
            SaharaWest | SaharaEast if year >= 1800. => "Sahrawi people · Western Sahara",
            Golan | Separation if year >= 1946. => "Golan Heights · Syria",
            NorthernCyprus | CyprusBuffer if year >= 1960. => "Cypriot communities · Cyprus",
            Abkhazia if year >= 1991. => "Abkhazia · Caucasus",
            SouthOssetia if year >= 1991. => "South Ossetia · Caucasus",
            Estonia if year >= 1918. => "Estonia · Baltic states",
            Latvia if year >= 1918. => "Latvia · Baltic states",
            Lithuania if year >= 1918. => "Lithuania · Baltic states",
            _ => return None,
        })
    }
}
