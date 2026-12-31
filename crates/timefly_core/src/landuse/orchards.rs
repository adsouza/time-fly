//! Orchards: farm fields planted with fruit trees in rows. Where and since when each region grew
//! which fruit is in `data/ecology/fruit_trees.json` (lat/lon boxes with dates, [`crate::ranges`]).
//!
//! An orchard is a parcel ([`super::parcels`]) of the regional cropland whose crop roll
//! ([`super::crops::SEED_CROP`]) falls in its region's `share`: whatever a field's own tilth, it is
//! grass with a tree every [`ROW_M`] along and across. Close to the fly the trees stand there
//! ([`crate::vegetation::fruit_trees`]); farther off the ground's paint shows their crowns
//! (`orchard_colour` in `terrain.wesl`). The fields round villages and the surveyed ones keep to
//! crops sown in rows.

use std::sync::LazyLock;

use bevy_math::{DVec2, Vec2};
use serde::Deserialize;

use super::crops::box_near;
use super::parcels::{self, block_coords, parcel_at, row_angle, unit_hash};
use crate::deep_time::YearsBp;
use crate::ranges::Area;
use crate::region::frame::RegionFrame;

/// A tree grown for its fruit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum FruitTree {
    /// Oranges, mandarins and lemons.
    Citrus,
    Pomegranate,
    /// Bare in the autumn, its fruit still on it.
    Persimmon,
    /// Whose pods grow from its trunk.
    Cacao,
    /// *Opuntia*, which grows wild or as a hedge, and in no orchard.
    PricklyPear,
    /// A climbing cactus, trained over posts.
    DragonFruit,
    /// The date palm.
    Date,
    Jackfruit,
    Durian,
    Apple,
    Pear,
    Peach,
    Mango,
    Papaya,
}

impl FruitTree {
    pub const ALL: [FruitTree; 14] = [
        FruitTree::Citrus,
        FruitTree::Pomegranate,
        FruitTree::Persimmon,
        FruitTree::Cacao,
        FruitTree::PricklyPear,
        FruitTree::DragonFruit,
        FruitTree::Date,
        FruitTree::Jackfruit,
        FruitTree::Durian,
        FruitTree::Apple,
        FruitTree::Pear,
        FruitTree::Peach,
        FruitTree::Mango,
        FruitTree::Papaya,
    ];

    /// Its crown's colour from high above (linear), fruit and all.
    pub fn crown(self) -> [f32; 3] {
        match self {
            FruitTree::Citrus => [0.075, 0.105, 0.016],
            FruitTree::Pomegranate => [0.11, 0.115, 0.03],
            FruitTree::Persimmon => [0.3, 0.12, 0.022],
            FruitTree::Cacao => [0.035, 0.075, 0.018],
            FruitTree::PricklyPear | FruitTree::DragonFruit => [0.085, 0.13, 0.045],
            FruitTree::Date => [0.1, 0.105, 0.04],
            FruitTree::Jackfruit | FruitTree::Durian => [0.035, 0.085, 0.018],
            FruitTree::Apple | FruitTree::Pear => [0.095, 0.135, 0.035],
            FruitTree::Peach => [0.12, 0.135, 0.035],
            FruitTree::Mango => [0.035, 0.085, 0.018],
            FruitTree::Papaya => [0.095, 0.15, 0.035],
        }
    }
}

/// A region that plants orchards.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Orchards {
    pub name: String,
    pub area: Area,
    /// The share of its fields that are orchards.
    pub share: f32,
    /// What they grow, each field one of these: repeat a tree to make it commoner.
    pub trees: Vec<FruitTree>,
}

/// Fruit trees that stand singly among a region's others.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scattered {
    pub tree: FruitTree,
    /// In the yards of its towns, rather than wild or by the farms.
    #[serde(default)]
    pub in_towns: bool,
    /// The share of the broadleaved trees that it takes.
    pub share: f32,
    pub areas: Vec<Area>,
}

/// `data/ecology/fruit_trees.json`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FruitTable {
    #[serde(rename = "about")]
    _about: String,
    pub orchards: Vec<Orchards>,
    pub scattered: Vec<Scattered>,
}

/// The shipped table, parsed once (a compiled-in table; its test checks it).
pub static FRUIT: LazyLock<FruitTable> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../data/ecology/fruit_trees.json"))
        .unwrap_or_else(|e| panic!("data/ecology/fruit_trees.json: {e}"))
});

/// How far (m) from tree to tree in an orchard, along its rows and from row to row.
pub const ROW_M: f64 = 6.0;
/// How far (m) an orchard's trees stand from its parcel's edges and from the track along the
/// block's.
const EDGE_M: f32 = 2.6;
const TRACK_M: f32 = 5.0;
const SEED_TREE: u32 = 0x0a7e55;

impl Orchards {
    /// The tree the orchard of this parcel `key` grows.
    pub fn tree(&self, key: [i32; 2]) -> FruitTree {
        let n = self.trees.len();
        self.trees[((unit_hash(key, SEED_TREE) * n as f32) as usize).min(n - 1)]
    }

    /// The mean colour of its crowns from above (linear).
    pub fn crown(&self) -> [f32; 3] {
        let n = self.trees.len() as f32;
        std::array::from_fn(|c| self.trees.iter().map(|t| t.crown()[c]).sum::<f32>() / n)
    }
}

/// Whether the region of `frame` may hold orchards at `age`.
pub fn near(frame: &RegionFrame, age: YearsBp) -> bool {
    let mut dated = FRUIT.orchards.iter().filter(|o| o.area.dated(age));
    dated.any(|o| box_near(frame, &o.area).is_some())
}

/// The orchards that cover `lat`, `lon` at `age`.
pub fn at(age: YearsBp, lat: f64, lon: f64) -> Option<&'static Orchards> {
    FRUIT
        .orchards
        .iter()
        .find(|o| o.area.contains(age, lat, lon))
}

/// A place in an orchard's rows, if the parcel there is one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// Region-local metres.
    pub at: DVec2,
    /// Its parcel's key ([`parcels::Parcel::key`]).
    pub key: [i32; 2],
    /// Which it is along and across its block's rows.
    pub ij: [i32; 2],
}

/// The places for trees in the square of side `size_m` from `min`, clear of the parcels' edges
/// and tracks, in a fixed order.
pub fn spots(min: DVec2, size_m: f64) -> impl Iterator<Item = Spot> {
    let max = min + size_m;
    let mut blocks: Vec<[i32; 2]> = Vec::new();
    // The square is far smaller than a block, so its corners and middle find every block in it but
    // for slivers of a wandering edge.
    for p in [
        min,
        max,
        DVec2::new(min.x, max.y),
        DVec2::new(max.x, min.y),
        (min + max) / 2.0,
    ] {
        let block = parcel_at(p.as_vec2().to_array()).block;
        if !blocks.contains(&block) {
            blocks.push(block);
        }
    }
    blocks.into_iter().flat_map(move |block| {
        let axis = Vec2::from_angle(row_angle(block)).as_dvec2();
        let (mid, side) = ((min + max) / 2.0, axis.perp());
        let reach = size_m / 2.0 * (axis.x.abs() + axis.y.abs());
        let range = |v: f64| {
            let at = |v: f64| (v / ROW_M).floor() as i32;
            at(v - reach)..=at(v + reach)
        };
        let across = range(mid.dot(side));
        range(mid.dot(axis)).flat_map(move |i| {
            across.clone().filter_map(move |j| {
                let [u, v] = [i, j].map(|k| (f64::from(k) + 0.5) * ROW_M);
                let at = axis * u + side * v;
                let inside = at.cmpge(min).all() && at.cmplt(max).all();
                let key = inside.then(|| spot_key(at, block)).flatten()?;
                Some(Spot {
                    at,
                    key,
                    ij: [i, j],
                })
            })
        })
    })
}

/// The key of the parcel of `block` at `at`, where a tree stands clear of its edges and tracks.
fn spot_key(at: DVec2, block: [i32; 2]) -> Option<[i32; 2]> {
    let xz = at.as_vec2().to_array();
    let parcel = parcel_at(xz);
    if parcel.block != block {
        return None;
    }
    let (centre, axis, half) = parcels::footprint(xz);
    let off = at - centre;
    let inside = half - DVec2::new(off.dot(axis), off.dot(axis.perp())).abs();
    let by_track = block_coords(xz)
        .map(|b| b - b.floor())
        .map(|f| f.min(1.0 - f) * parcels::PARCEL_BLOCK_M)
        .into_iter()
        .any(|d| d < TRACK_M);
    (inside.min_element() >= f64::from(EDGE_M) && !by_track).then(|| parcel.key())
}

/// `colour` (linear) in one number, for the ground's paint: eight bits of each one's square root
/// (`unpacked` in `terrain.wesl`).
pub fn packed(colour: [f32; 3]) -> f32 {
    let bits = colour.map(|c| (c.clamp(0.0, 1.0).sqrt() * 255.0).round());
    bits[0] * 65_536.0 + bits[1] * 256.0 + bits[2]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearCe;
    use crate::landuse::crops::CROPS;

    fn at_once(a: &Area, b: &Area) -> bool {
        let apart = |a: [f64; 2], b: [f64; 2]| a[1] <= b[0] || b[1] <= a[0];
        let since = |a: &Area| {
            let years = a.since.map(|y| YearsBp(y).date());
            a.since_ce.or(years).unwrap_or(YearCe::NEG_INFINITY)
        };
        let until = |a: &Area| a.until_ce.unwrap_or(YearCe::INFINITY);
        !apart(a.lat, b.lat) && !apart(a.lon, b.lon) && since(a) <= until(b) && since(b) <= until(a)
    }

    #[test]
    fn the_fruit_table_is_well_formed() {
        for o in &FRUIT.orchards {
            o.area
                .check()
                .unwrap_or_else(|e| panic!("{}: {e:?}", o.name));
            assert!((0.01..=0.8).contains(&o.share), "{}", o.name);
            assert!(!o.trees.is_empty(), "{}", o.name);
        }
        for s in &FRUIT.scattered {
            crate::ranges::check_all("scattered", &s.areas).unwrap();
            assert!(!s.areas.is_empty(), "{:?}", s.tree);
            // The cherries and jacarandas have the rest (`vegetation::cherries`).
            // The date palms leave none.
            let most = if s.tree == FruitTree::Date { 1.0 } else { 0.5 };
            assert!((0.0..=most).contains(&s.share), "{:?}", s.tree);
        }
        let used = |tree| {
            FRUIT.orchards.iter().any(|o| o.trees.contains(&tree))
                || FRUIT.scattered.iter().any(|s| s.tree == tree)
        };
        assert!(FruitTree::ALL.into_iter().all(used));
    }

    /// One region's orchards at a time, and none where the first rolls go to tulips, roses or
    /// lavender: the paint and the trees would not agree.
    #[test]
    fn orchards_keep_clear_of_each_other_and_of_the_flower_fields() {
        for (i, a) in FRUIT.orchards.iter().enumerate() {
            for b in &FRUIT.orchards[..i] {
                assert!(!at_once(&a.area, &b.area), "{} meets {}", a.name, b.name);
            }
            for f in CROPS.tulip.iter().chain(&CROPS.rose).chain(&CROPS.lavender) {
                assert!(!at_once(&a.area, f), "{} meets {f:?}", a.name);
            }
        }
    }

    /// What a region's fields grow, of a hundred.
    fn fruits(year: i32, lat: f64, lon: f64) -> std::collections::HashSet<FruitTree> {
        let there = at(YearsBp::of_year(year), lat, lon);
        there.map_or_else(Default::default, |o| {
            (0..100).map(|k| o.tree([k, 7])).collect()
        })
    }

    #[test]
    fn citrus_spread_from_china_to_the_mediterranean_and_overseas() {
        let grown = |year, lat, lon| fruits(year, lat, lon).contains(&FruitTree::Citrus);
        // Jiangxi in the Han; Valencia's groves from the end of the eighteenth century.
        assert!(grown(-100, 26., 115.5) && !grown(-1000, 26., 115.5));
        assert!(!grown(1526, 39.2, -0.45) && grown(1857, 39.2, -0.45));
        // Florida's and Riverside's after the 1870s.
        assert!(!grown(1857, 28.3, -81.6) && grown(1929, 28.3, -81.6));
        assert!(!grown(1857, 33.95, -117.4) && grown(1929, 33.95, -117.4));
        // Never in Kent.
        assert!(!grown(1991, 51.2, 0.7));
    }

    #[test]
    fn each_fruit_grows_where_and_since_when_it_was_planted() {
        use FruitTree::*;
        // The fruit, a place that is known for it, and a stop before it came and one after.
        let known = [
            (Pomegranate, (35.0, 52.0), -8000, -2500),
            (Persimmon, (34.5, 136.0), 500, 1000),
            (Cacao, (15.0, -92.3), -2500, -1500),
            (Cacao, (6.7, -1.6), 1857, 1929),
            (DragonFruit, (11.0, 108.0), 1929, 1991),
            (Date, (30.5, 47.8), -5000, -2500),
            (Date, (33.6, -116.2), 1857, 1929),
            (Durian, (12.6, 102.1), 1526, 1776),
            (Jackfruit, (10.0, 76.5), -2500, 1526),
            (Apple, (47.4, -120.3), 1857, 1929),
            (Pear, (42.3, -122.9), 1857, 1929),
            (Peach, (32.6, -83.9), 1776, 1929),
            (Mango, (26.9, 80.7), -2500, 1526),
            (Papaya, (-19.0, -40.0), 1929, 1991),
        ];
        for (tree, (lat, lon), before, since) in known {
            assert!(
                !fruits(before, lat, lon).contains(&tree),
                "{tree:?} {before}"
            );
            assert!(fruits(since, lat, lon).contains(&tree), "{tree:?} {since}");
        }
    }

    #[test]
    fn spots_stand_in_rows_inside_their_parcels() {
        let all: Vec<Spot> = spots(DVec2::new(-256.0, 512.0), 256.0).collect();
        // Most of a square's places are clear of the edges.
        let full = (256.0 / ROW_M).powi(2);
        assert!(all.len() as f64 > 0.7 * full && (all.len() as f64) < full);
        for (n, s) in all.iter().enumerate() {
            assert_eq!(parcel_at(s.at.as_vec2().to_array()).key(), s.key);
            let near = all[..n]
                .iter()
                .filter(|o| o.key == s.key)
                .map(|o| o.at.distance(s.at));
            assert!(near.fold(f64::INFINITY, f64::min) > ROW_M - 1e-6);
        }
        // Neighbouring squares share no place and leave none out.
        let halves: usize = [
            [-256.0, 512.0],
            [-128.0, 512.0],
            [-256.0, 640.0],
            [-128.0, 640.0],
        ]
        .map(|m| spots(DVec2::from_array(m), 128.0).count())
        .iter()
        .sum();
        assert!(halves.abs_diff(all.len()) <= 2);
    }
}
