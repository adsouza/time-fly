//! Where and when flowers grow outside the fields: daisies and red poppies in meadows, wild tulips on the steppes,
//! wild roses among the shrubs, bougainvillea in South America's woods; and the roses and
//! bougainvillea people grow up their houses' walls ([`on_walls`]).
//!
//! The places and dates are in `data/ecology/plants.json` ([`super::cultivated::PLANTS`]). A wild
//! flower takes the place of some of the plants the mix would grow there ([`in_flower`]), so the
//! land stays as thickly grown as it was; the low ones keep together in drifts. How many
//! there are is the project's own estimate.

use bevy_math::DVec3;

use super::cultivated::PLANTS;
use super::kinds::PlantKind;
use super::mix::MixEntry;
use crate::deep_time::YearsBp;
use crate::geo::{RenderDir, geo_to_latlon, render_to_geo};
use crate::ranges::{Area, any};
use crate::region::biome::{BiomeClass, VegetationEra, vegetation_era};
use crate::region::frame::EARTH_RADIUS_M;
use crate::region::noise::gradient_noise3;

/// How wide (m) the drifts of the meadow's flowers are, and the noise's level inside one.
const DRIFT_M: f64 = 22.0;
const IN_DRIFT: f32 = 0.08;
/// The share of the low plants that are flowers inside a drift and outside one.
const DRIFT_SHARES: [f32; 2] = [0.7, 0.03];
/// The share of the shrubs that are wild roses, and bougainvillea.
const ROSE_SHARE: f32 = 0.14;
const BOUGAINVILLEA_SHARE: f32 = 0.08;

/// How wide (m) the drifts of corn poppies are, the noise's level inside one, and their share of
/// the low plants there. They take the place of the other flowers.
const POPPY_DRIFT_M: f64 = 34.0;
const IN_POPPIES: f32 = 0.2;
const POPPY_SHARE: f32 = 0.6;

/// The noise the drifts are cut from: `SEED_DRIFT` in `terrain.wesl`.
pub const SEED_DRIFT: u32 = 0xda15;

/// The flower that may grow in place of a `kind` in `biome`, with its boxes and its heights (m).
fn flower_for(
    kind: PlantKind,
    biome: BiomeClass,
) -> Option<(PlantKind, &'static [Area], [f32; 2])> {
    use BiomeClass::*;
    let t = &*PLANTS;
    let low = matches!(kind, PlantKind::GrassTuft | PlantKind::Moss);
    Some(match (kind, biome) {
        (_, TemperateBroadleaf | TemperateRainforest | Boreal) if low => {
            (PlantKind::Daisy, &t.daisy, [0.3, 0.65])
        }
        (PlantKind::GrassTuft, Alpine) => (PlantKind::Daisy, &t.daisy, [0.15, 0.35]),
        (PlantKind::GrassTuft, Steppe | ColdDesert | Mediterranean) => {
            (PlantKind::WildTulip, &t.wild_tulip, [0.18, 0.4])
        }
        (PlantKind::Shrub, TemperateBroadleaf | Mediterranean | Boreal | Steppe) => {
            (PlantKind::WildRose, &t.wild_rose, [1.0, 2.6])
        }
        // Rainy western Europe counts as one, with ferns for its shrubs.
        (PlantKind::Fern, TemperateRainforest) => (PlantKind::WildRose, &t.wild_rose, [1.0, 2.6]),
        (PlantKind::Shrub, TropicalRainforest | MonsoonSavanna) => {
            (PlantKind::Bougainvillea, &t.bougainvillea, [1.8, 4.5])
        }
        _ => return None,
    })
}

/// The noise (-1 to 1) of drifts `wide_m` m across at `dir`: high in the middle of one.
pub(super) fn drift(dir: RenderDir, wide_m: f64) -> f32 {
    let q = dir.0.normalize() * (EARTH_RADIUS_M / wide_m);
    let c: DVec3 = q.floor();
    let cell = c.as_ivec3().to_array();
    gradient_noise3(cell, (q - c).as_vec3().to_array(), SEED_DRIFT)
}

/// The corn poppy that stands among low plants like `entry` at `dir`, if one does.
fn corn_poppy(
    entry: MixEntry,
    age: YearsBp,
    biome: BiomeClass,
    dir: RenderDir,
    roll: f32,
) -> Option<MixEntry> {
    use BiomeClass::*;
    let meadow = matches!(entry.kind, PlantKind::GrassTuft | PlantKind::Moss)
        && matches!(
            biome,
            TemperateBroadleaf | TemperateRainforest | Mediterranean | Steppe
        );
    if !meadow || roll >= POPPY_SHARE || drift(dir, POPPY_DRIFT_M) <= IN_POPPIES {
        return None;
    }
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    any(&PLANTS.corn_poppy, age, lat, lon).then_some(MixEntry {
        kind: PlantKind::CornPoppy,
        height_m: [0.35, 0.7],
        ..entry
    })
}

/// The plant that grows at `dir` in `biome` at `age` where the mix has `entry`: that, or the
/// flower that grows among such plants there, `roll` (0 to 1) deciding.
pub fn in_flower(
    entry: MixEntry,
    age: YearsBp,
    biome: BiomeClass,
    dir: RenderDir,
    roll: f32,
) -> MixEntry {
    if vegetation_era(age) != VegetationEra::Modern || roll >= DRIFT_SHARES[0] {
        return entry;
    }
    if let Some(poppy) = corn_poppy(entry, age, biome, dir, roll) {
        return poppy;
    }
    let Some((kind, areas, height_m)) = flower_for(entry.kind, biome) else {
        return entry;
    };
    let share = match kind {
        PlantKind::WildRose => ROSE_SHARE,
        PlantKind::Bougainvillea => BOUGAINVILLEA_SHARE,
        _ if drift(dir, DRIFT_M) > IN_DRIFT => DRIFT_SHARES[0],
        _ => DRIFT_SHARES[1],
    };
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    if roll >= share || !any(areas, age, lat, lon) {
        return entry;
    }
    MixEntry {
        kind,
        height_m,
        ..entry
    }
}

/// A climber grown up a house's wall.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Climber {
    Rose,
    Bougainvillea,
}

/// The share of the houses that have one where both, or either, are grown.
const ON_WALLS: f64 = 0.16;
/// The greatest height (m) above the sea bougainvillea is grown at: the frost kills it.
const FROST_M: [f64; 2] = [2_200.0, 500.0];
/// The latitude (degrees) past which the lower of [`FROST_M`] holds.
const WARM_LAT: f64 = 28.0;

/// The climber on the walls of a house at `lat`, `lon`, `height` m above the sea, at `age`; `roll`
/// (0 to 1) says whether it has one.
pub fn on_walls(age: YearsBp, lat: f64, lon: f64, height: f64, roll: f64) -> Option<Climber> {
    if roll >= ON_WALLS {
        return None;
    }
    let t = &*PLANTS;
    let frost_m = FROST_M[usize::from(lat.abs() > WARM_LAT)];
    let warm = height < frost_m && any(&t.garden_bougainvillea, age, lat, lon);
    let roses = any(&t.climbing_rose, age, lat, lon);
    match (warm, roses) {
        // A third of them roses where both do well.
        (true, true) if roll < ON_WALLS / 3.0 => Some(Climber::Rose),
        (true, _) => Some(Climber::Bougainvillea),
        (false, true) => Some(Climber::Rose),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use BiomeClass::*;

    const PRESENT: YearsBp = YearsBp(0.0);

    /// The kinds that grow in place of `kind` over a 200 m square at `lat`, `lon`, and their
    /// share of it.
    fn share(kind: PlantKind, age: YearsBp, biome: BiomeClass, at: [f64; 2]) -> f32 {
        let entry = MixEntry {
            kind,
            share: 1.0,
            height_m: [0.1, 0.5],
        };
        let side = 60;
        let flowers = (0..side * side)
            .filter(|k| {
                let [i, j] = [k % side, k / side].map(f64::from);
                let dir = latlon_to_geo(at[0] + i * 3e-5, at[1] + j * 3e-5);
                let roll = (f64::from(k * 7919 % 3600) + 0.5) / 3600.0;
                in_flower(entry, age, biome, geo_to_render(dir), roll as f32) != entry
            })
            .count();
        flowers as f32 / (side * side) as f32
    }

    #[test]
    fn daisies_came_to_america_with_the_settlers() {
        let meadow = |year, at| {
            share(
                PlantKind::GrassTuft,
                YearsBp::of_year(year),
                TemperateBroadleaf,
                at,
            )
        };
        for year in [-9000, 1526, 1991] {
            let kent = meadow(year, [51.2, 0.7]);
            assert!((0.1..0.6).contains(&kent), "{year}: {kent}");
        }
        assert_eq!(meadow(1776, [42.0, -73.5]), 0.0);
        assert!(meadow(1857, [42.0, -73.5]) > 0.1);
        assert_eq!(meadow(1991, [36.0, 128.0]), 0.0);
        assert_eq!(
            share(
                PlantKind::GrassTuft,
                YearsBp(5e7),
                TemperateBroadleaf,
                [51.2, 0.7]
            ),
            0.0
        );
    }

    #[test]
    fn wild_flowers_keep_to_their_homes() {
        use PlantKind::{Fern, GrassTuft, Moss, Mushroom, Shrub};
        assert!(share(GrassTuft, PRESENT, Steppe, [43.0, 70.0]) > 0.1);
        // Kent's rainy meadows, and the ferns by them.
        let wet = |kind| share(kind, PRESENT, TemperateRainforest, [51.2, 0.7]);
        assert!(wet(Moss) > 0.1 && wet(Fern) > 0.1);
        assert_eq!(share(GrassTuft, PRESENT, Steppe, [43.0, -100.0]), 0.0);
        let roses = share(Shrub, PRESENT, TemperateBroadleaf, [51.2, 0.7]);
        assert!((roses - ROSE_SHARE).abs() < 0.01, "{roses}");
        assert_eq!(
            share(Shrub, PRESENT, TemperateBroadleaf, [-37.0, 146.0]),
            0.0
        );
        assert!(share(Shrub, YearsBp(9_000.0), MonsoonSavanna, [-15.0, -47.0]) > 0.05);
        assert_eq!(share(Shrub, PRESENT, MonsoonSavanna, [10.0, 78.0]), 0.0);
        assert_eq!(
            share(Mushroom, PRESENT, TemperateBroadleaf, [51.2, 0.7]),
            0.0
        );
    }

    #[test]
    fn poppies_redden_the_old_worlds_meadows() {
        let poppies = |year, biome, at: [f64; 2]| {
            let entry = MixEntry {
                kind: PlantKind::GrassTuft,
                share: 1.0,
                height_m: [0.1, 0.5],
            };
            let found = (0..3_600).filter(|k| {
                let [i, j] = [k % 60, k / 60].map(f64::from);
                let dir = geo_to_render(latlon_to_geo(at[0] + i * 5e-5, at[1] + j * 5e-5));
                let roll = (f64::from(k * 7919 % 3600) + 0.5) / 3600.0;
                let age = YearsBp::of_year(year);
                in_flower(entry, age, biome, dir, roll as f32).kind == PlantKind::CornPoppy
            });
            found.count() as f32 / 3_600.0
        };
        for (biome, at) in [
            (TemperateRainforest, [50.0, 2.7]),
            (Mediterranean, [43.0, 12.6]),
        ] {
            let share = poppies(1857, biome, at);
            assert!((0.03..0.35).contains(&share), "{at:?}: {share}");
        }
        assert_eq!(poppies(1857, TemperateBroadleaf, [40.0, -85.0]), 0.0);
    }

    #[test]
    fn climbers_grow_on_houses_where_and_when_they_were_planted() {
        use Climber::*;
        let houses = |year, lat, lon, height| {
            let rolls = (0..100).map(|k| (f64::from(k) + 0.5) / 100.0);
            rolls
                .filter_map(|roll| on_walls(YearsBp::of_year(year), lat, lon, height, roll))
                .collect::<Vec<_>>()
        };
        let all = |found: Vec<Climber>, of| found.len() == 16 && found.iter().all(|&c| c == of);
        assert!(all(houses(1929, 51.7, -1.7, 120.0), Rose), "the Cotswolds");
        assert!(
            all(houses(1991, 13.7, 100.5, 5.0), Bougainvillea),
            "Bangkok"
        );
        assert!(all(houses(1857, -22.9, -43.2, 5.0), Bougainvillea), "Rio");
        let ravello = houses(1991, 40.65, 14.6, 300.0);
        assert!(ravello.contains(&Rose) && ravello.contains(&Bougainvillea));
        // Before their time, too high and too cold.
        assert!(houses(1776, 51.7, -1.7, 120.0).is_empty());
        assert!(houses(1776, 13.7, 100.5, 5.0).is_empty());
        assert!(houses(1991, -16.5, -68.1, 3_600.0).is_empty(), "La Paz");
        assert!(houses(1991, 64.1, -21.9, 20.0).is_empty(), "Reykjavik");
    }
}
