//! A chronology entry can end while the people and place continue.
//! These arrivals leave historical spans, settlement dates and borders alone.

use super::political::{Ring, within};
use super::territories::{Area, date};
use crate::deep_time::{CalendarYear, YearCe};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Community<'a> {
    from: CalendarYear,
    #[serde(default)]
    land_only: bool,
    caption: &'a str,
    /// The people's lands as the political line names them from high up.
    #[serde(default)]
    land: Option<&'a str>,
    #[serde(deserialize_with = "super::regional::outline")]
    outline: Ring,
}

static COMMUNITIES: LazyLock<Vec<Community>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/political/homelands.json"
    ))
    .expect("community captions")
});

fn here(lon: f64, lat: f64, year: YearCe) -> impl Iterator<Item = &'static Community<'static>> {
    COMMUNITIES.iter().filter(move |community| {
        year >= YearCe::from(community.from)
            && within(std::slice::from_ref(&community.outline), lon, lat)
            && (!community.land_only || crate::hydrology::coastmask::land_at(lat, lon))
    })
}

/// The first local community's lands, for the political line seen from high up.
pub(super) fn land(lon: f64, lat: f64, year: YearCe) -> Option<&'static str> {
    here(lon, lat, year).find_map(|community| community.land)
}

// An area may support several communities. Keep each matching caption in
// reading order. In Aotearoa the wider Māori arrival gives context to
// the local iwi and hapū. Elsewhere a broad label can fill gaps.
pub(super) fn communities(
    lon: f64,
    lat: f64,
    year: YearCe,
    area: Option<Area>,
    in_region: impl Fn(&str) -> bool,
) -> Vec<&'static str> {
    if year < YearCe(1280.0) {
        return Vec::new();
    }
    let mut lines = polynesian(year, area, &in_region);
    lines.extend(here(lon, lat, year).map(|community| community.caption));
    if lines.is_empty() {
        lines.extend(settler_state_fallback(lon, lat, year, area, &in_region));
    }
    lines.extend(african(year, area, &in_region));
    lines
}

/// Aotearoa's and Rēkohu's peoples.
fn polynesian(
    year: YearCe,
    area: Option<Area>,
    in_region: &dyn Fn(&str) -> bool,
) -> Vec<&'static str> {
    let mut lines = Vec::new();
    if area == Some(Area::Rekohu) {
        if year >= YearCe(1500.0) {
            lines.push("Moriori · Rēkohu");
        }
        if year >= date(1835, 11, 17) {
            lines.push("Ngāti Mutunga and Ngāti Tama · Wharekauri");
        }
    } else if matches!(area, Some(Area::Northland | Area::Waikato | Area::Aotearoa))
        || in_region("new-zealand")
    {
        lines.push(if year < YearCe(1840.0) {
            "Māori · Aotearoa · since 1280 CE"
        } else {
            "Māori · Aotearoa"
        });
    }
    lines
}

/// The broad line for a settler state's Indigenous peoples where nothing finer names them.
fn settler_state_fallback(
    lon: f64,
    lat: f64,
    year: YearCe,
    area: Option<Area>,
    in_region: &dyn Fn(&str) -> bool,
) -> Option<&'static str> {
    if year >= YearCe(1788.0) && in_region("australia") {
        return Some("Aboriginal and Torres Strait Islander peoples · Australia");
    }
    if year >= YearCe(1883.0) && area != Some(Area::Araucania) && in_region("southern-chile") {
        return Some("Mapuche · Southern Chile");
    }
    // The chronology's broad Iroquoia box also reaches Toronto. Keep
    // the general fallback on the New York side, away from Lake Ontario.
    (year >= YearCe(1790.0)
        && (-79.1..=-74.1).contains(&lon)
        && (42.0..=43.25).contains(&lat)
        && in_region("iroquoia")
        && crate::hydrology::coastmask::land_at(lat, lon))
    .then_some("Haudenosaunee homelands · New York")
}

/// African communities the chronology's regions name.
fn african(
    year: YearCe,
    area: Option<Area>,
    in_region: &dyn Fn(&str) -> bool,
) -> Vec<&'static str> {
    let mut lines = Vec::new();
    if year >= YearCe(1965.0) && in_region("swahili-coast") {
        lines.push("Swahili communities · East African coast");
    }
    if year >= YearCe(1965.0) && in_region("buganda") {
        lines.push("Baganda · Buganda");
    }
    if year >= YearCe(1914.0) && in_region("kongo") && area != Some(Area::Kinshasa) {
        lines.push("Bakongo · Lower Congo");
    }
    if year >= YearCe(1836.0) && in_region("oyo") {
        lines.push("Yoruba communities · Oyo region");
    }
    lines
}

use super::dated::{At, Row, Says::Text, first, since};
use Area::*;

/// The peoples of an area, when no caption of the chronology names them (read in order).
const REGIONAL: &[Row] = &[
    since(
        &[HaidaGwaii],
        YearCe(1785.),
        Text("Haida Nation · Haida Gwaii"),
    ),
    since(
        &[Makah],
        YearCe(1785.),
        Text("Makah · Cape Flattery and Neah Bay"),
    ),
    since(&[Hawaii], YearCe(1795.), Text("Kānaka Maoli · Hawaiʻi")),
    since(&[Araucania], YearCe(1100.), Text("Mapuche · Araucanía")),
    since(&[Nunaat], YearCe(1950.), Text("Inuit · Nunaat")),
    since(
        &[Nunavut],
        YearCe(1950.),
        Text("Inuit · Nunavut · Inuit Nunangat"),
    ),
    since(
        &[Inuvialuit],
        YearCe(1950.),
        Text("Inuvialuit · Inuvialuit Settlement Region · Inuit Nunangat"),
    ),
    since(
        &[Nunavik],
        YearCe(1950.),
        Text("Inuit · Nunavik · Inuit Nunangat"),
    ),
    since(
        &[Nunatsiavut],
        YearCe(1950.),
        Text("Inuit · Nunatsiavut · Inuit Nunangat"),
    ),
    since(&[Sapmi], YearCe(1000.), Text("Sámi · Sápmi")),
    since(&[Hokkaido], YearCe(1869.), Text("Ainu · Hokkaidō")),
    since(&[Hokkaido], YearCe(1300.), Text("Ainu · Ezo")),
    since(
        &[Kurils],
        YearCe(1945.),
        Text("Ainu heritage · Kuril Islands"),
    ),
    since(
        &[Kurils],
        YearCe(1884.),
        Text("Ainu heritage · Kuril Islands"),
    )
    .lat(47., super::dated::NO),
    since(&[Kurils], YearCe(1500.), Text("Ainu · Kuril Islands")),
    since(
        &[SouthSakhalin],
        YearCe(1945.),
        Text("Ainu heritage · Southern Sakhalin"),
    ),
    since(
        &[SouthSakhalin],
        YearCe(1500.),
        Text("Ainu · Southern Sakhalin"),
    ),
    since(
        &[Ryukyu],
        YearCe(1429.),
        Text("Ryūkyūan peoples · Okinawa and the southern islands"),
    ),
    since(
        &[Amami],
        YearCe(1429.),
        Text("Ryūkyūan peoples · Amami Islands"),
    ),
    since(
        &[Korea],
        YearCe(1897.),
        Text("Korean people · Korean Peninsula"),
    ),
    since(
        &[TimorLeste],
        YearCe(1859.),
        Text("Timorese communities · Timor-Leste"),
    ),
    since(
        &[SaharaWest, SaharaEast],
        YearCe(1800.),
        Text("Sahrawi people · Western Sahara"),
    ),
    since(
        &[Golan, Separation],
        YearCe(1946.),
        Text("Golan Heights · Syria"),
    ),
    since(
        &[NorthernCyprus, CyprusBuffer],
        YearCe(1960.),
        Text("Cypriot communities · Cyprus"),
    ),
    since(&[Abkhazia], YearCe(1991.), Text("Abkhazia · Caucasus")),
    since(
        &[SouthOssetia],
        YearCe(1991.),
        Text("South Ossetia · Caucasus"),
    ),
    since(&[Estonia], YearCe(1918.), Text("Estonia · Baltic states")),
    since(&[Latvia], YearCe(1918.), Text("Latvia · Baltic states")),
    since(
        &[Lithuania],
        YearCe(1918.),
        Text("Lithuania · Baltic states"),
    ),
];

impl Area {
    pub(super) fn regional_culture(self, lat: f64, year: YearCe) -> Option<&'static str> {
        let at = At {
            area: self,
            lon: 0.,
            lat,
            y: year,
            local: false,
        };
        first(REGIONAL, at).flatten()
    }
}

#[cfg(test)]
pub(super) const REGIONAL_ROWS: &[Row] = REGIONAL;
