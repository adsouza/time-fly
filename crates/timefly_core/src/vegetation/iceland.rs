//! Iceland's woods by date. Birch (*Betula pubescens*) is the one tree that has made forests there
//! since the last pines died out about 1.1 million years ago; settlers from about 870 CE cleared
//! nearly all of it, and the only conifers are plantations of the last 75 years.
//!
//! Neither the climate's tables nor the satellites' forest map say so: the lowlands' mild wet
//! climate is the one that grows giant conifers elsewhere, and the map (`vegetation::forests`) has
//! about the right cover today but calls most of the native birch needleleaved. So the island
//! keeps its own history, read at every stop as the map is at its own two
//! ([`forests::texel`](super::forests::texel)):
//!
//! - **How much** ([`WOODS_KM2`]): none until birch arrived, about 25,000 km² from the
//!   mid-Holocene to the settlement, 1,200 km² at the least, and 2,000 km² today.
//! - **Where.** The woods that stand today ([`SURVIVORS_KM2`] of them at each date) are where the
//!   map sees them. The rest stood in patches over the land warm enough for birch ([`fitness`]),
//!   and as the area falls the patches shrink toward their hearts.
//! - **What** ([`PLANTED_CONIFERS`]): birch, but for stands of planted spruce, pine and larch
//!   after 1950.
//! - **How tall** ([`stand_height_m`]): birch is mostly scrub of a man's height, with real trees
//!   to about 11 m in the best places.
//!
//! No river is lined with trees there but where a wood stands on it. Sources and what is our own
//! estimate: `data/README.md`, "Iceland's woods".

use crate::deep_time::{YearCe, YearsBp};
use crate::geo::{RenderDir, geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use crate::region::biome::BiomeClass;
use crate::region::frame::EARTH_RADIUS_M;
use crate::region::noise::fbm;
use crate::vegetation::forests::{self, CLOSED_COVER, Forest};
use crate::vegetation::kinds::PlantKind;

/// The island and its islets (degrees): no other land lies in the box.
pub const LAT: [f64; 2] = [63.2, 66.7];
pub const LON: [f64; 2] = [-24.7, -13.3];
/// How far outside the box (degrees) a region's centre may lie with the island in its inner field.
const REGION_MARGIN_DEG: [f64; 2] = [1.4, 3.3];
/// The last pines died out this long ago (years); before that the climate's tables hold.
pub const PINES_GONE_Y: f64 = 1.1e6;
/// From here on (years) the history below is read: the last ice age, when no tree grew there,
/// and all since.
pub const HISTORY_FROM_Y: f64 = 115_000.0;

/// The woods' area (km²) at dates (years CE), straight between them.
pub const WOODS_KM2: [(f64, f64); 11] = [
    (-7550.0, 0.0),
    (-5050.0, 25_000.0),
    (870.0, 25_000.0),
    (1077.0, 9_000.0),
    (1300.0, 4_000.0),
    (1700.0, 2_000.0),
    (1900.0, 1_200.0),
    (1950.0, 1_200.0),
    (1990.0, 1_450.0),
    (2016.0, 1_900.0),
    (2026.0, 2_000.0),
];
/// The part of [`WOODS_KM2`] (km²) that stands where woods stand today.
pub const SURVIVORS_KM2: [(f64, f64); 4] = [
    (1950.0, 1_200.0),
    (1990.0, 1_450.0),
    (2016.0, 1_900.0),
    (2026.0, 2_000.0),
];
/// The conifers' share of the woods: all planted.
pub const PLANTED_CONIFERS: [(f64, f64); 4] = [
    (1950.0, 0.0),
    (1990.0, 0.04),
    (2016.0, 0.13),
    (2026.0, 0.14),
];
/// The planted conifers' stands' height (m).
const CONIFER_STAND_M: [(f64, f64); 3] = [(1950.0, 1.5), (1990.0, 7.0), (2026.0, 12.0)];
/// How far grazing and cutting have worn the old tall woods down to scrub (0..1).
const WORN_DOWN: [(f64, f64); 2] = [(870.0, 0.0), (1300.0, 1.0)];

/// The tree cover of the forest map over the island, summed (km²).
const MAP_COVER_KM2: f64 = 1_600.0;
/// Birch grows in full up to the first height (m) and not above the second.
pub const BIRCH_LIMIT_M: [f64; 2] = [100.0, 350.0];
/// The land under [`fitness`], summed (km²): the climate's limit for birch woods.
pub const BIRCH_LAND_KM2: f64 = 29_000.0;

/// The patches of the old woods, and of the plantations and the taller stands (m): their largest
/// noise cell.
const WOODS_CELL_M: f64 = 9_000.0;
const PLANTED_CELL_M: f64 = 5_000.0;
const TALL_CELL_M: f64 = 4_000.0;
/// A patch's edge, as a share of the ranks.
const EDGE: f64 = 0.15;
/// A birch stand's height (m) at its lowest, and what the best places add.
const BIRCH_STAND_M: [f64; 2] = [1.8, 9.2];
/// The map's cover where today's birches stand tallest.
const TALL_COVER: f64 = 0.55;

/// A table's value at a year, straight between its rows and level past its ends.
fn at_year(rows: &[(f64, f64)], YearCe(year): YearCe) -> f64 {
    let after = rows.partition_point(|r| r.0 <= year);
    match (after.checked_sub(1).map(|i| rows[i]), rows.get(after)) {
        (Some((y0, a)), Some(&(y1, b))) => a + (b - a) * (year - y0) / (y1 - y0),
        (Some((_, a)), None) => a,
        (None, first) => first.map_or(0.0, |r| r.1),
    }
}

fn in_box(lat: f64, lon: f64, [dlat, dlon]: [f64; 2]) -> bool {
    (LAT[0] - dlat..=LAT[1] + dlat).contains(&lat) && (LON[0] - dlon..=LON[1] + dlon).contains(&lon)
}

/// Whether `dir` is Iceland's in the age of its birch woods ([`PINES_GONE_Y`]).
pub fn holds(age: YearsBp, dir: RenderDir) -> bool {
    /// Under the sine of its southernmost latitude: turns nearly all other land away cheaply.
    const NORTH: f64 = 0.89;
    age.0 < PINES_GONE_Y && dir.0.y > NORTH * dir.0.length() && {
        let (lat, lon) = geo_to_latlon(render_to_geo(dir));
        in_box(lat, lon, [0.0; 2])
    }
}

/// Whether a region centred on `centre` draws the island's rivers, whose banks grow no wood of
/// their own.
pub fn region_holds(age: YearsBp, centre: RenderDir) -> bool {
    let (lat, lon) = geo_to_latlon(render_to_geo(centre));
    age.0 < PINES_GONE_Y && in_box(lat, lon, REGION_MARGIN_DEG)
}

/// The biome the globe paints a texel (tens of km) of `biome` as, by its height above the sea: on
/// Iceland a forest climate is broadleaved wood where woods took at least half of such ground, and
/// open land since.
pub fn from_afar(
    age: YearsBp,
    dir: RenderDir,
    height_m: impl Fn(RenderDir) -> f64,
    biome: BiomeClass,
) -> BiomeClass {
    if age.0 > HISTORY_FROM_Y || !forests::forest_biome(biome) || !holds(age, dir) {
        return biome;
    }
    let share = at_year(&WOODS_KM2, age.date()) / BIRCH_LAND_KM2 * fitness(height_m(dir));
    if share >= 0.5 {
        BiomeClass::TemperateBroadleaf
    } else {
        BiomeClass::Tundra
    }
}

/// How far (0..1) the land at `height_m` above the sea is warm enough for birch woods.
pub fn fitness(height_m: f64) -> f64 {
    let [full, none] = BIRCH_LIMIT_M;
    let t = ((height_m - full) / (none - full)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// Where a place ranks (0..1, evenly spread over the land) in a field of soft patches.
fn rank(lat: f64, lon: f64, cell_m: f64, seed: u32) -> f64 {
    /// The noise's spread, for a normal curve's running share.
    const SPREAD: f64 = 0.155;
    let at = geo_to_render(latlon_to_geo(lat, lon)).0 * EARTH_RADIUS_M;
    let n = f64::from(fbm(at, cell_m, 3, 2.1, 0.5, seed));
    1.0 / (1.0 + (-1.702 * n / SPREAD).exp())
}

/// How much of the ground (0..1) at a place `rank`ed so lies in the patches that take up `share`
/// of the land: all below a threshold rank and none above it, over a soft edge [`EDGE`] wide. The
/// threshold is where the evenly spread ranks' mean is `share`, which near either end lies off
/// `share` itself, as the edge is cut short there.
fn in_patches(share: f64, rank: f64) -> f64 {
    let end = |s: f64| (2.0 * EDGE * s.max(0.0)).sqrt() - EDGE / 2.0;
    let threshold = if share < EDGE / 2.0 {
        end(share)
    } else if share > 1.0 - EDGE / 2.0 {
        1.0 - end(1.0 - share)
    } else {
        share
    };
    ((threshold - rank) / EDGE + 0.5).clamp(0.0, 1.0)
}

/// The woods at a place `height_m` above the sea, as the forest map would show them (a closed
/// wood has [`CLOSED_COVER`]); `None` off the island and before [`HISTORY_FROM_Y`].
pub fn forest(age: YearsBp, lat: f64, lon: f64, height_m: f64) -> Option<Forest> {
    if age.0 > HISTORY_FROM_Y || !in_box(lat, lon, [0.0; 2]) {
        return None;
    }
    let year = age.date();
    let woods = at_year(&WOODS_KM2, year);
    if woods <= 0.0 {
        return Some(Forest::default());
    }
    let survivors = at_year(&SURVIVORS_KM2, year);
    let standing = today(lat, lon).cover * survivors / MAP_COVER_KM2;
    let share = (woods - survivors).max(0.0) / BIRCH_LAND_KM2 * fitness(height_m);
    let old = if share > 0.0 {
        in_patches(share, rank(lat, lon, WOODS_CELL_M, 0x1CE1))
    } else {
        0.0
    };
    let conifers = at_year(&PLANTED_CONIFERS, year);
    let planted = if conifers > 0.0 {
        in_patches(conifers, rank(lat, lon, PLANTED_CELL_M, 0x1CE2))
    } else {
        0.0
    };
    Some(Forest {
        cover: standing.max(old).min(1.0) * CLOSED_COVER,
        needle: planted,
        // Two planted conifers in five are larches.
        deciduous: 1.0 - 0.6 * planted,
    })
}

/// The forest map's latest view of a place.
fn today(lat: f64, lon: f64) -> Forest {
    let years = forests::map_years();
    forests::at(years[years.len() - 1], lat, lon)
}

/// How high (m) the taller trees of a stand of `kind` reach at a place on the island.
pub fn stand_height_m(kind: PlantKind, age: YearsBp, lat: f64, lon: f64) -> f32 {
    let year = age.date();
    if matches!(kind, PlantKind::ConiferTree | PlantKind::Larch) {
        return at_year(&CONIFER_STAND_M, year) as f32;
    }
    let refuge = (today(lat, lon).cover / TALL_COVER).min(1.0);
    let unworn = 1.0 - at_year(&WORN_DOWN, year);
    let sheltered = if unworn > 0.0 {
        rank(lat, lon, TALL_CELL_M, 0x1CE3).powi(2) * unworn
    } else {
        0.0
    };
    let [scrub, tall] = BIRCH_STAND_M;
    (scrub + tall * sheltered.max(refuge * refuge)) as f32
}

#[cfg(test)]
mod tests;
