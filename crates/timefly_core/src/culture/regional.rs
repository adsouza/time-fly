//! Local flight captions and the stages of Russian expansion. The outlines
//! describe neighbourhoods of river basins, not borders of Indigenous nations.
//! See data/culture/political/README.md for the date and source conventions.

use super::political::{Ring, within};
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
}

// Reuse the same point-in-polygon convention as the survey tiles.
pub(super) fn outline<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Ring, D::Error> {
    let points = Vec::<[f64; 2]>::deserialize(d)?;
    Ok(points
        .into_iter()
        .map(|p| p.map(|v| (v * 1e7).round() as i32))
        .collect())
}

static SIBERIA: LazyLock<Vec<District>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/political/siberia.json"
    ))
    .expect("Siberian caption districts")
});
static AMERICA: LazyLock<Vec<District>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/culture/political/north-america.json"
    ))
    .expect("North American caption districts")
});

fn district(lon: f64, lat: f64, year: f64) -> Option<&'static District<'static>> {
    let (areas, x) = if (42.0..=77.0).contains(&lat)
        && (60.0..=191.0).contains(&lon.rem_euclid(360.))
        && (700.0..1917.0).contains(&year)
    {
        // Keep both shores of the Chukchi Peninsula together.
        (&*SIBERIA, lon.rem_euclid(360.))
    } else if (-165.0..=-50.0).contains(&lon)
        && (8.0..=64.0).contains(&lat)
        && (1000.0..1784.0).contains(&year)
    {
        (&*AMERICA, lon)
    } else {
        return None;
    };
    areas
        .iter()
        .find(|a| within(std::slice::from_ref(&a.outline), x, lat))
}

pub(super) fn arrival(lon: f64, lat: f64, year: f64) -> Option<&'static str> {
    let area = district(lon, lat, year)?;
    let &(_, text) = area
        .periods
        .iter()
        .rev()
        .find(|&&(start, _)| year >= f64::from(start))?;
    Some(text)
}

pub(super) fn frontier(lon: f64, lat: f64, year: f64) -> Option<Frontier> {
    if !(1495.0..1917.0).contains(&year) {
        return None;
    }
    let frontier = district(lon, lat, year)?.frontier?;
    // The Treaty of Portsmouth transferred southern Sakhalin to Japan.
    if matches!(frontier, Frontier::Special(TreatyArea::Sakhalin))
        && lat < 50.
        && year >= 1905. + 247. / 365.
    {
        return None;
    }
    Some(frontier)
}

impl Frontier {
    /// The early stages represent a regional foothold. A post did not confer
    /// sovereignty over all the communities along a river.
    pub(super) fn jurisdiction(self, year: f64) -> Option<&'static str> {
        use TreatyArea::*;
        let start = match self {
            Self::Post(start) => f64::from(start),
            Self::Special(Sibir) if year < 1582. => return Some("Khanate of Sibir"),
            Self::Special(Sibir) if year < 1598. => {
                return Some("Khanate of Sibir · Russian conquest");
            }
            Self::Special(Sibir) => 1598.,
            Self::Special(Transbaikalia) => 1689.,
            Self::Special(Tuva) => {
                return (year >= 1914.).then_some("Uryankhay Krai · Russian protectorate");
            }
            Self::Special(Chukotka) => return (year >= 1778.).then_some("Russian Empire (claim)"),
            Self::Special(Amur) => 1858. + 147. / 365.,
            Self::Special(Primorye) => 1860. + 318. / 366.,
            Self::Special(Sakhalin) => 1875.,
        };
        match year {
            y if y < start => None,
            ..1721.0 => Some("Tsardom of Russia"),
            _ => Some("Russian Empire"),
        }
    }
}
