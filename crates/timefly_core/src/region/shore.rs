//! What the sea's shore is made of: sand, shingle (pebbles and cobbles) or bare rock.
//!
//! Today's shores come from OpenStreetMap, on 15″ cells of `data/terrain/shore_ground.bin`
//! (`tools/bakers/bake_shore_ground.py`): the shares of rock and of shingle in what is mapped
//! round a cell, and how far that is known. The map serves the Holocene, as the mangroves' does:
//! the sea has stood near its present level since, and a rock shore outlasts it. A few shores
//! nobody has mapped are named in [`NAMED`].
//!
//! Where the map is silent, and in every other age, a rule decides ([`rule`]): the steeper the
//! land behind the shore, the more of it is rock, and on a cold coast, which ice has scoured and
//! littered with stones, what is not rock is mostly shingle. Planet-fixed noise breaks the shore
//! into headlands and coves by those odds, so a rocky coast still has its beaches.
//!
//! The generator writes a texel's [`ShoreLevels`] beside its continent
//! ([`encode_continent_shore`](super::grid::encode_continent_shore)); the terrain paints from
//! them, boulders gather on the rock, and what lies on sand asks
//! [`spatial::shore_ground`](crate::spatial::shore_ground) first.

use crate::ease::smoothstep;
use std::sync::OnceLock;

use bevy_math::DVec3;

use super::biome::BiomeClass;
use super::frame::EARTH_RADIUS_M;
use super::noise::{gradient_noise3, lattice_split};
use super::tiled::TiledMap;
use crate::deep_time::YearsBp;

/// The file's magic: "Time Fly shores", version 1.
const MAGIC: &[u8; 4] = b"TFS1";
/// The map's layers (the bake's order) and a full level.
const ROCK: usize = 0;
const SHINGLE: usize = 1;
const KNOWN: usize = 2;
const LEVELS: f64 = 15.0;
/// Today's map serves back to this age (years): the Holocene.
pub const SHORE_MAP_MAX_AGE_Y: f64 = 11_700.0;
/// The heights (m) a texel of the coast records its ground at: from the bed the drawn shore can
/// reach to well over the highest ground the paint can take for a shore.
pub const SHORE_GROUND_M: [f64; 2] = [-15.0, 40.0];
/// The full scale of a [`ShoreLevels`] share.
pub const SHORE_STEPS: u8 = 3;
/// How high the land stands within [`RELIEF_REACH_M`] of a shore (m) where rock starts to show,
/// and where nearly all of it is rock.
const RELIEF_M: [f64; 2] = [30.0, 150.0];
/// How far from a texel the generator looks for the land's height (m).
pub const RELIEF_REACH_M: [f64; 2] = [500.0, 1_300.0];
/// The noise that breaks a shore into headlands and coves: its cells (m) and their shares.
const COVES: [(f64, f64); 2] = [(1_700.0, 1.0), (600.0, 0.55)];
const COVES_SEED: u32 = 0x005E_AC0B;
/// How far the odds have to pass the noise for a stretch to be wholly of one ground.
const COVE_EDGE: f64 = 0.12;

/// The shares of the ground at a point of the shore, 0 to 1. They add to 1 on the sea's shore
/// and are all 0 away from it.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct ShoreGround {
    pub sand: f32,
    pub shingle: f32,
    pub rock: f32,
}

/// A texel's shares of rock and shingle in [`SHORE_STEPS`]; the rest is sand.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct ShoreLevels {
    pub rock: u8,
    pub shingle: u8,
}

impl ShoreLevels {
    /// The nearest levels to shares `rock` and `shingle` that together stay within the whole.
    pub fn of(rock: f64, shingle: f64) -> ShoreLevels {
        let step = |x: f64| (x.clamp(0.0, 1.0) * f64::from(SHORE_STEPS)).round() as u8;
        let rock = step(rock);
        ShoreLevels {
            rock,
            shingle: step(shingle).min(SHORE_STEPS - rock),
        }
    }
}

/// A shore the map does not know: `line` (latitude and longitude, degrees), the ground within
/// `reach_m` of it.
struct NamedShore {
    line: &'static [[f64; 2]],
    reach_m: f64,
    rock: f64,
    shingle: f64,
}

/// Shores named by hand.
///
/// - Manhattan's bank of the Hudson from 59th Street to Inwood: the boulders heaped along
///   Riverside and Fort Washington Parks since the 1930s, and ledges of schist with cobbles
///   between them before that. OpenStreetMap has the parks' outcrops but not the bank.
const NAMED: [NamedShore; 1] = [NamedShore {
    line: &[
        [40.7725, -73.9945],
        [40.7850, -73.9850],
        [40.8020, -73.9730],
        [40.8200, -73.9610],
        [40.8360, -73.9510],
        [40.8510, -73.9465],
        [40.8690, -73.9340],
        [40.8790, -73.9270],
    ],
    reach_m: 450.0,
    rock: 0.75,
    shingle: 0.25,
}];

fn bytes() -> &'static [u8] {
    crate::packed::packed_bytes!("terrain/shore_ground.bin")
}

fn map() -> &'static TiledMap {
    static MAP: OnceLock<TiledMap> = OnceLock::new();
    MAP.get_or_init(|| TiledMap::read("shore ground", bytes(), MAGIC, 8, 3))
}

/// Today's shares of rock and shingle at a latitude and longitude (degrees), and how far they
/// are known (0 to 1).
pub fn mapped(lat: f64, lon: f64) -> ([f64; 2], f64) {
    if let Some(shore) = NAMED.iter().find(|s| s.holds(lat, lon)) {
        return ([shore.rock, shore.shingle], 1.0);
    }
    let m = map();
    let (mut rock, mut shingle, mut known) = (0.0, 0.0, 0.0);
    for (i, j, w) in m.round(lat, lon) {
        let k = w * f64::from(m.byte(KNOWN, i, j)) / LEVELS;
        rock += k * f64::from(m.byte(ROCK, i, j)) / LEVELS;
        shingle += k * f64::from(m.byte(SHINGLE, i, j)) / LEVELS;
        known += k;
    }
    if known <= 0.0 {
        return ([0.0; 2], 0.0);
    }
    ([rock / known, shingle / known], known)
}

impl NamedShore {
    fn holds(&self, lat: f64, lon: f64) -> bool {
        let to_m = EARTH_RADIUS_M.to_radians();
        let at = |[la, lo]: [f64; 2]| {
            bevy_math::DVec2::new((lo - lon) * lat.to_radians().cos(), la - lat) * to_m
        };
        self.line.windows(2).any(|ends| {
            let (a, b) = (at(ends[0]), at(ends[1]));
            let along = b - a;
            let t = (-a.dot(along) / along.length_squared()).clamp(0.0, 1.0);
            (a + along * t).length() < self.reach_m
        })
    }
}

/// Whether ice has scoured the coasts of `biome` and littered them with stones.
fn iced(biome: BiomeClass) -> bool {
    matches!(
        biome,
        BiomeClass::Boreal | BiomeClass::Tundra | BiomeClass::IceCap | BiomeClass::Alpine
    )
}

/// Where the shore at `dir` (unit) stands between headland (0) and cove (1).
fn cove(dir: DVec3) -> f64 {
    let p = dir * EARTH_RADIUS_M;
    let sum: f64 = COVES
        .iter()
        .zip(COVES_SEED..)
        .map(|(&(cell_m, share), seed)| {
            let (cell, frac) = lattice_split(p, cell_m);
            share * f64::from(gradient_noise3(cell, frac, seed))
        })
        .sum();
    (0.5 + sum).clamp(COVE_EDGE, 1.0 - COVE_EDGE)
}

/// The shares of rock and shingle on an unmapped shore of `biome` at `dir`, with land `relief_m`
/// high close behind it.
pub fn rule(biome: BiomeClass, relief_m: f64, dir: DVec3) -> [f64; 2] {
    let steep = smoothstep(RELIEF_M[0], RELIEF_M[1], relief_m);
    let (rock, shingle) = if iced(biome) {
        (0.45 + 0.45 * steep, 0.75)
    } else {
        (0.8 * steep, 0.45 * steep)
    };
    // One noise for both: the rock takes the headlands, the shingle the next of the shore and
    // the sand the backs of the coves.
    let n = cove(dir);
    let share = |odds: f64| smoothstep(n - COVE_EDGE, n + COVE_EDGE, odds);
    let bare = share(rock);
    [bare, share(rock + (1.0 - rock) * shingle) - bare]
}

/// The levels a texel of the coast records: in the Holocene, only where OSM/Overture (or a
/// named shore) indicates a beach, shingle, or rock shore; in pre-Holocene deep time (or with no
/// present-day position), the rule's elsewhere. Only the rule asks how high the land stands
/// (`relief_m`).
pub fn texel_levels(
    age: YearsBp,
    present: Option<(f64, f64)>,
    biome: BiomeClass,
    relief_m: impl FnOnce() -> f64,
    dir: DVec3,
) -> Option<ShoreLevels> {
    if let Some((lat, lon)) = present
        && age.0 <= SHORE_MAP_MAX_AGE_Y
    {
        let ([rock, shingle], known) = mapped(lat, lon);
        if known < 0.1 {
            return None;
        }
        return Some(ShoreLevels::of(rock, shingle));
    }
    let [rock, shingle] = rule(biome, relief_m(), dir);
    Some(ShoreLevels::of(rock, shingle))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::region::grid::{
        ecology_continent, ecology_mangrove, ecology_shore, encode_continent_mangrove,
        encode_continent_shore,
    };

    fn at(lat: f64, lon: f64) -> DVec3 {
        geo_to_render(latlon_to_geo(lat, lon)).0
    }

    /// Shores OpenStreetMap maps, each by the ground a visitor finds there.
    #[test]
    fn the_map_knows_famous_shores() {
        for (place, lat, lon) in [
            ("Brighton", 50.8185, -0.1360),
            ("Nice's Promenade des Anglais", 43.6945, 7.2620),
            ("Chesil Beach", 50.6190, -2.5250),
        ] {
            let ([rock, shingle], known) = mapped(lat, lon);
            assert!(shingle > 0.7, "{place}: {rock} rock, {shingle} shingle");
            assert!(known > 0.5, "{place}: {known}");
        }
        let ([rock, _], known) = mapped(64.1785, -51.7500);
        assert!(rock > 0.7 && known > 0.5, "Nuuk: {rock} rock, {known}");
        for (place, lat, lon) in [
            ("Bondi", -33.8915, 151.2767),
            ("Copacabana", -22.9715, -43.1825),
        ] {
            let ([rock, shingle], known) = mapped(lat, lon);
            assert!(rock + shingle < 0.4, "{place}: {rock} rock, {shingle}");
            assert!(known > 0.5, "{place}: {known}");
        }
    }

    /// Manhattan's bank of the Hudson is rock and stones; its East River side is not named.
    #[test]
    fn the_hudsons_bank_is_rocky_along_manhattans_west_side() {
        for (place, lat, lon) in [
            ("72nd Street", 40.7835, -73.9865),
            ("Riverside Park", 40.8020, -73.9740),
            ("the George Washington Bridge", 40.8505, -73.9485),
        ] {
            assert_eq!(mapped(lat, lon), ([0.75, 0.25], 1.0), "{place}");
        }
        assert_ne!(mapped(40.7600, -73.9580).1, 1.0);
        assert_ne!(mapped(40.8200, -73.9800).1, 1.0);
    }

    /// The rule: a flat warm coast is all sand, a steep one mostly rock with some coves, and a
    /// cold flat one stones.
    #[test]
    fn unmapped_shores_follow_their_relief_and_their_ice() {
        let mean = |biome, relief_m| {
            let n = 4_000;
            let sum = (0..n).fold([0.0; 2], |sum: [f64; 2], i| {
                let i = f64::from(i);
                let [rock, shingle] = rule(biome, relief_m, at(-60.0 + i * 0.029, i * 0.077));
                assert!(rock >= 0.0 && shingle >= -1e-12 && rock + shingle <= 1.0 + 1e-12);
                [sum[0] + rock, sum[1] + shingle]
            });
            sum.map(|s| s / f64::from(n))
        };
        assert_eq!(mean(BiomeClass::TemperateBroadleaf, 10.0), [0.0; 2]);
        let [rock, shingle] = mean(BiomeClass::TemperateBroadleaf, 300.0);
        assert!((0.6..0.95).contains(&rock), "{rock}");
        assert!(rock + shingle < 0.99, "{rock} {shingle}");
        let [rock, shingle] = mean(BiomeClass::Tundra, 5.0);
        assert!((0.25..0.6).contains(&rock), "{rock}");
        assert!(shingle > 0.2, "{shingle}");
    }

    /// The map serves the Holocene; before it the same shore goes by the rule.
    #[test]
    fn the_map_serves_the_holocene_only() {
        let (lat, lon) = (50.8185, -0.1360);
        let level = |age: f64| {
            let biome = BiomeClass::TemperateBroadleaf;
            texel_levels(YearsBp(age), Some((lat, lon)), biome, || 0.0, at(lat, lon))
        };
        assert!(level(0.0).unwrap().shingle >= 2, "{:?}", level(0.0));
        assert_eq!(level(5_000.0), level(0.0));
        assert_eq!(level(20_000.0), Some(ShoreLevels::default()));
    }

    /// Unmapped Holocene coasts do not fall back to sandy beaches.
    #[test]
    fn unmapped_holocene_shore_is_not_a_beach() {
        let level = |lat, lon| {
            texel_levels(
                YearsBp(0.0),
                Some((lat, lon)),
                BiomeClass::TemperateBroadleaf,
                || 0.0,
                at(lat, lon),
            )
        };
        assert_eq!(level(39.2645, -76.5776), None, "Fort McHenry");
        assert_eq!(
            level(-33.8915, 151.2767),
            Some(ShoreLevels::default()),
            "Bondi"
        );
        assert_eq!(
            level(-22.9715, -43.1825),
            Some(ShoreLevels::default()),
            "Copacabana"
        );
    }

    #[test]
    fn levels_never_pass_the_whole() {
        assert_eq!(ShoreLevels::of(0.0, 0.0), ShoreLevels::default());
        for (rock, shingle, want) in [
            (1.0, 0.0, (3, 0)),
            (0.0, 1.0, (0, 3)),
            (0.5, 0.5, (2, 1)),
            (0.75, 0.25, (2, 1)),
        ] {
            let got = ShoreLevels::of(rock, shingle);
            assert_eq!((got.rock, got.shingle), want, "{rock} {shingle}");
        }
    }

    /// Ecology byte 1 keeps a shore's ground or a mangrove's level beside the continent, and
    /// never reads one as the other.
    #[test]
    fn the_ecology_byte_holds_a_shore_or_mangroves() {
        for continent in 0..6 {
            for rock in 0..=SHORE_STEPS {
                for shingle in 0..=SHORE_STEPS - rock {
                    let levels = ShoreLevels { rock, shingle };
                    let byte = encode_continent_shore(continent, levels);
                    assert_eq!(ecology_shore(byte), Some(levels));
                    assert_eq!(ecology_continent(byte), continent);
                    assert_eq!(ecology_mangrove(byte), 0.0);
                }
            }
            for level in 0..=15 {
                let byte = encode_continent_mangrove(continent, level);
                assert_eq!(ecology_shore(byte), None);
                assert_eq!(ecology_continent(byte), continent);
                assert_eq!(ecology_mangrove(byte), f32::from(level) / 15.0);
            }
        }
    }
}
