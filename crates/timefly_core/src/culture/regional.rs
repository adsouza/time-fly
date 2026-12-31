//! Local flight captions and the stages of Russian expansion. The outlines
//! describe neighbourhoods of river basins, not borders of Indigenous nations.
//! In the lands Russia took (the Volga and Urals, Siberia, the Far East and the
//! North Caucasus) the peoples' captions run on to the present, and the political
//! line reads as an occupation from each area's takeover.
//! See data/culture/political/README.md for the date and source conventions.

use super::political::{Ring, within};
use super::territories::date;
use crate::deep_time::YearCe;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize, Clone, Copy)]
pub(super) enum TreatyArea {
    Sibir,
    Transbaikalia,
    Tuva,
    Chukotka,
    Amur,
    Primorye,
    Sakhalin,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(untagged)]
pub(super) enum Frontier {
    Post(u16),
    Special(TreatyArea),
}

#[derive(Deserialize)]
struct District<'a> {
    #[serde(deserialize_with = "outline")]
    outline: Ring,
    #[serde(borrow)]
    periods: Vec<(u16, &'a str)>,
    frontier: Option<Frontier>,
    /// The peoples' lands, for the political line seen from high up.
    #[serde(default)]
    land: Option<&'a str>,
}

// Reuse the same point-in-polygon convention as the survey tiles.
pub(super) fn outline<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Ring, D::Error> {
    let points = Vec::<[f64; 2]>::deserialize(d)?;
    Ok(points
        .into_iter()
        .map(|p| p.map(|v| (v * 1e7).round() as i32))
        .collect())
}

/// Siberia and the Far East, then the Volga, Ural and North Caucasus lands
/// taken from 1551 to 1864.
static SIBERIA: LazyLock<Vec<District>> = LazyLock::new(|| {
    let mut districts: Vec<District> = serde_json::from_str(include_str!(
        "../../../../data/culture/political/siberia.json"
    ))
    .expect("Siberian caption districts");
    districts.extend(
        serde_json::from_str::<Vec<District>>(include_str!(
            "../../../../data/culture/political/volga-ural.json"
        ))
        .expect("Volga and Ural caption districts"),
    );
    districts
});
static AMERICA: LazyLock<Vec<District>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/political/north-america.json"
    ))
    .expect("North American caption districts")
});

fn district(lon: f64, lat: f64, year: YearCe) -> Option<&'static District<'static>> {
    let (areas, x) = if (41.0..=77.0).contains(&lat)
        && (36.5..=191.0).contains(&lon.rem_euclid(360.))
        && year >= YearCe(700.0)
    {
        // Keep both shores of the Chukchi Peninsula together.
        (&*SIBERIA, lon.rem_euclid(360.))
    } else if (-165.0..=-50.0).contains(&lon)
        && (8.0..=64.0).contains(&lat)
        && (YearCe(1000.0)..YearCe(1784.0)).contains(&year)
    {
        (&*AMERICA, lon)
    } else {
        return None;
    };
    areas
        .iter()
        .find(|a| within(std::slice::from_ref(&a.outline), x, lat))
}

pub(super) fn arrival(lon: f64, lat: f64, year: YearCe) -> Option<&'static str> {
    let area = district(lon, lat, year)?;
    let &(_, text) = area
        .periods
        .iter()
        .rev()
        .find(|&&(start, _)| year >= YearCe(f64::from(start)))?;
    Some(text)
}

/// The peoples' lands around a Siberian place, as the political line names them.
pub(super) fn land(lon: f64, lat: f64, year: YearCe) -> Option<&'static str> {
    district(lon, lat, year)?.land
}

pub(super) fn frontier(lon: f64, lat: f64, year: YearCe) -> Option<Frontier> {
    if year < YearCe(1495.0) {
        return None;
    }
    let frontier = district(lon, lat, year)?.frontier?;
    // The Treaty of Portsmouth transferred southern Sakhalin to Japan.
    if matches!(frontier, Frontier::Special(TreatyArea::Sakhalin))
        && lat < 50.
        && year >= YearCe(1905. + 247. / 365.)
    {
        return None;
    }
    Some(frontier)
}

impl Frontier {
    /// The early stages represent a regional foothold. A post did not confer
    /// sovereignty over all the communities along a river. From the foothold
    /// on, the line reads as an occupation: Russian under the tsars and since
    /// the Soviet Union's end, Soviet in between.
    pub(super) fn jurisdiction(self, year: YearCe) -> Option<&'static str> {
        use TreatyArea::*;
        let start = match self {
            Self::Post(start) => YearCe(f64::from(start)),
            Self::Special(Sibir) if year < YearCe(1582.0) => return Some("Khanate of Sibir"),
            Self::Special(Sibir) if year < YearCe(1598.0) => {
                return Some("Khanate of Sibir · Russian conquest");
            }
            Self::Special(Sibir) => YearCe(1598.),
            Self::Special(Transbaikalia) => YearCe(1689.),
            Self::Special(Tuva) if year < YearCe(1914.0) => return None,
            Self::Special(Tuva) if year < date(1921, 8, 14) => {
                return Some("Uryankhay Krai · Russian protectorate");
            }
            // The Tuvan People's Republic keeps its survey record until annexation.
            Self::Special(Tuva) => date(1944, 10, 11),
            Self::Special(Chukotka) if year < YearCe(1778.0) => return None,
            Self::Special(Chukotka) if year < SOVIET => return Some("Russian claim"),
            Self::Special(Chukotka) => SOVIET,
            Self::Special(Amur) => YearCe(1858. + 147. / 365.),
            Self::Special(Primorye) => YearCe(1860. + 318. / 366.),
            Self::Special(Sakhalin) => YearCe(1875.),
        };
        match year {
            y if y < start => None,
            y if y < SOVIET => Some("Russian occupation"),
            y if y < RUSSIA => Some("Soviet occupation"),
            _ => Some("Russian occupation"),
        }
    }
}

/// The Soviet Union's founding treaty, and the day after its dissolution
/// (the date the survey's modern Russia record starts).
const SOVIET: YearCe = date(1922, 12, 30);
const RUSSIA: YearCe = date(1991, 12, 26);
