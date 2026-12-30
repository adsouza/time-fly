//! Where flowering cherries stand, all of them in blossom: the game has no seasons.
//!
//! - **Wild** ones among the broadleaved trees of Japan's and southern Korea's hills
//!   (`wild_cherry` in `data/ecology/plants.json`, [`WILD_SHARE`] of those trees).
//! - **Planted groves** ([`Grove`], `data/ecology/groves.json`): Mount Yoshino since the Heian
//!   period, the shoguns' in Edo, and Washington's round the Tidal Basin. A grove's trees stand
//!   [`GROVE_PER_HA`] to the hectare however the land round it is cleared or built over, clear of
//!   the houses.
//! - **In Japan's towns** from [`TOWNS_FROM_CE`] on: [`TOWN_SHARE`] of the trees in yards and
//!   cemeteries, besides the streets' ([`crate::settlement::city::street_trees`]).
//!
//! **Jacarandas**, the other tree in flower, are planted the same way: wild in the valleys of Bolivia
//! and Argentina (`wild_jacaranda`), and in the yards of the towns known for them
//! (`garden_jacaranda`).
//!
//! The shares are the project's own estimates.

use std::sync::LazyLock;

use serde::Deserialize;

use super::cultivated::PLANTS;
use super::kinds::PlantKind;
use super::mix::MixEntry;
use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{RenderDir, geo_to_latlon, render_to_geo};
use crate::ranges::{Area, any};
use crate::region::frame::{EARTH_RADIUS_M, RegionFrame};

/// The share of the wild broadleaved trees that are cherries where they grow.
pub const WILD_SHARE: f32 = 0.09;
/// The share of the trees in the yards and cemeteries of Japan's towns that are cherries, from
/// the years Somei-yoshino spread over the country.
const TOWN_SHARE: f32 = 0.3;
const TOWNS_FROM_CE: YearCe = YearCe(1890.0);
/// The share of the broadleaved trees that are jacarandas where they grow wild, and in the yards of
/// the towns that plant them; and those trees' heights (m).
const JACARANDA_SHARES: [f32; 2] = [0.06, 0.4];
const JACARANDA_M: [f32; 2] = [8.0, 15.0];
/// The trees on a hectare of a grove: one about every 7 m.
pub const GROVE_PER_HA: f32 = 200.0;
/// How far (m) from the water a grove along it reaches.
pub const WATERSIDE_M: f64 = 35.0;
/// The heights (m) planted cherries grow to.
pub const PLANTED_M: [f32; 2] = [5.5, 10.5];
/// How far (m) from a region's centre its groves are looked for.
const NEAR_M: f64 = 300_000.0;

/// A grove people planted.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grove {
    pub name: String,
    pub area: Area,
    /// Whether it only follows the water's edge.
    #[serde(default)]
    pub by_water: bool,
    /// The share of its trees that are cherries.
    pub share: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GroveTable {
    #[serde(rename = "about")]
    _about: String,
    groves: Vec<Grove>,
}

static GROVES: LazyLock<Vec<Grove>> = LazyLock::new(|| {
    let table: GroveTable =
        serde_json::from_str(include_str!("../../../../data/ecology/groves.json"))
            .unwrap_or_else(|e| panic!("data/ecology/groves.json: {e}"));
    table.groves
});

/// Whether a grove of `age` may lie in the region of `frame`.
pub fn near(frame: &RegionFrame, age: YearsBp) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(frame.center));
    let reach = (NEAR_M / EARTH_RADIUS_M).to_degrees();
    let wide = reach / lat.to_radians().cos().max(0.2);
    let meets = |[lo, hi]: [f64; 2], at: f64, reach: f64| lo < at + reach && at - reach < hi;
    GROVES
        .iter()
        .any(|g| g.area.dated(age) && meets(g.area.lat, lat, reach) && meets(g.area.lon, lon, wide))
}

/// The groves of `age` that colour the land from high above it: those that do not only line a
/// shore.
pub(super) fn from_above(age: YearsBp) -> impl Iterator<Item = &'static Grove> {
    GROVES
        .iter()
        .filter(move |g| !g.by_water && g.area.dated(age))
}

/// The grove at `dir`, at `age`.
pub fn grove(age: YearsBp, dir: RenderDir) -> Option<&'static Grove> {
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    GROVES.iter().find(|g| g.area.contains(age, lat, lon))
}

/// The tree at `dir` where the mix has `entry`: that, or a cherry or a jacaranda in its place, `roll` (0 to 1)
/// deciding. `town`: it stands in a town's yard or cemetery.
pub fn wild_or_town(
    entry: MixEntry,
    age: YearsBp,
    dir: RenderDir,
    town: bool,
    roll: f32,
) -> MixEntry {
    if entry.kind != PlantKind::BroadleafTree || roll >= JACARANDA_SHARES[1] {
        return entry;
    }
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    let at = [&PLANTS.wild_jacaranda, &PLANTS.garden_jacaranda][usize::from(town)];
    if roll < JACARANDA_SHARES[usize::from(town)] && any(at, age, lat, lon) {
        return MixEntry {
            kind: PlantKind::Jacaranda,
            height_m: JACARANDA_M,
            ..entry
        };
    }
    let planted = town && age.date() >= TOWNS_FROM_CE && any(&PLANTS.garden_cherry, age, lat, lon);
    let share = if planted { TOWN_SHARE } else { WILD_SHARE };
    if roll >= share || !planted && !any(&PLANTS.wild_cherry, age, lat, lon) {
        return entry;
    }
    MixEntry {
        kind: PlantKind::CherryTree,
        height_m: if planted { PLANTED_M } else { entry.height_m },
        ..entry
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};

    fn dir(lat: f64, lon: f64) -> RenderDir {
        geo_to_render(latlon_to_geo(lat, lon))
    }

    #[test]
    fn the_groves_are_well_formed() {
        assert!(!GROVES.is_empty());
        for g in GROVES.iter() {
            g.area
                .check()
                .unwrap_or_else(|e| panic!("{}: {e:?}", g.name));
            assert!((0.0..=1.0).contains(&g.share), "{}", g.name);
        }
    }

    #[test]
    fn groves_stand_from_the_year_they_were_planted() {
        let name =
            |lat, lon, year| grove(YearsBp::of_year(year), dir(lat, lon)).map(|g| g.name.as_str());
        assert_eq!(name(34.355, 135.865, 1526), Some("Mount Yoshino"));
        assert_eq!(name(34.355, 135.865, 500), None);
        assert_eq!(name(35.714, 139.774, 1776), Some("Ueno, Tokyo"));
        assert_eq!(name(35.714, 139.774, 1526), None);
        assert_eq!(name(35.623, 139.738, 1776), Some("Gotenyama, Tokyo"));
        assert_eq!(name(35.623, 139.738, 1857), None);
        assert_eq!(name(38.884, -77.036, 1857), None);
        assert_eq!(
            name(38.884, -77.036, 1929),
            Some("The Tidal Basin, Washington")
        );
        let region = |lat, lon, year| {
            let center = dir(lat, lon);
            near(&RegionFrame { center }, YearsBp::of_year(year))
        };
        // Baltimore's region holds Washington's; London's holds none.
        assert!(region(39.29, -76.61, 1991) && !region(39.29, -76.61, 1857));
        assert!(!region(51.5, -0.1, 1991));
    }

    #[test]
    fn wild_cherries_keep_to_their_hills_and_towns_plant_more() {
        let entry = MixEntry {
            kind: PlantKind::BroadleafTree,
            share: 1.0,
            height_m: [12.0, 30.0],
        };
        let share = |year, at: (f64, f64), town| {
            let rolls = (0..1_000).map(|k| (k as f32 + 0.5) / 1_000.0);
            let cherries = rolls.filter(|&roll| {
                wild_or_town(entry, YearsBp::of_year(year), dir(at.0, at.1), town, roll).kind
                    == PlantKind::CherryTree
            });
            cherries.count() as f32 / 1_000.0
        };
        let (nara, tokyo, kent) = ((34.6, 135.9), (35.7, 139.7), (51.2, 0.7));
        for year in [-8000, 1526, 2020] {
            assert!(
                (share(year, nara, false) - WILD_SHARE).abs() < 0.01,
                "{year}"
            );
        }
        assert!((share(2020, tokyo, true) - TOWN_SHARE).abs() < 0.01);
        assert!((share(1776, tokyo, true) - WILD_SHARE).abs() < 0.01);
        assert_eq!(share(2020, kent, false), 0.0);
        let conifer = MixEntry {
            kind: PlantKind::ConiferTree,
            ..entry
        };
        let nara = dir(nara.0, nara.1);
        assert_eq!(
            wild_or_town(conifer, YearsBp(0.0), nara, true, 0.0),
            conifer
        );
    }

    #[test]
    fn jacarandas_grow_wild_in_the_andes_valleys_and_were_planted_in_pretoria() {
        let share = |year, lat, lon, town| {
            let entry = MixEntry {
                kind: PlantKind::BroadleafTree,
                share: 1.0,
                height_m: [10.0, 25.0],
            };
            let tree = |k: u32| {
                let roll = (k as f32 + 0.5) / 200.0;
                wild_or_town(entry, YearsBp::of_year(year), dir(lat, lon), town, roll).kind
            };
            let found = (0..200).filter(|&k| tree(k) == PlantKind::Jacaranda);
            found.count() as f32 / 200.0
        };
        assert!((share(1526, -23.5, -64.5, false) - 0.06).abs() < 0.01);
        assert_eq!(share(1857, -25.75, 28.2, true), 0.0);
        assert!((share(1991, -25.75, 28.2, true) - 0.4).abs() < 0.01);
        assert_eq!(share(1991, -25.75, 28.2, false), 0.0);
        assert_eq!(share(1991, 51.5, 0.0, true), 0.0);
    }
}
