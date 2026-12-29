//! Flowers that stand thickly enough to colour the land for a fly high above it, where no plant is
//! drawn any more: low ones in wide drifts over open ground ([`Spread`]), and the crowns of the
//! planted groves of cherries ([`super::cherries`]). [`in_bloom`] plants the low ones, and the
//! ground's paint shows them all (`bloom_over` in `terrain.wesl`), in the same drifts.
//!
//! The places are in `data/ecology/plants.json`; how high they grow, how wide their drifts are and
//! how many stand in one are the project's own estimates.

use super::cherries;
use super::cultivated::PLANTS;
use super::flowers::drift;
use super::kinds::PlantKind;
use super::mix::MixEntry;
use crate::deep_time::YearsBp;
use crate::geo::{RenderDir, geo_to_latlon, render_to_geo};
use crate::landuse::crops::box_near;
use crate::ranges::{Area, any};
use crate::region::biome::{VegetationEra, vegetation_era};
use crate::region::frame::RegionFrame;

/// What a grove's crowns look like from above (linear), with the shade between them.
const CROWNS: [f32; 3] = [0.74, 0.41, 0.51];
/// How much of a grove's canopy its cherries' colour hides, were all its trees cherries.
const CROWNS_STRENGTH: f32 = 0.85;

/// A low flower that spreads over open ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spread {
    pub kind: PlantKind,
    areas: &'static [Area],
    /// How high above the sea (m) it grows.
    pub height_m: [f32; 2],
    /// How wide (m) its drifts are, and the noise's level at the edge of one.
    pub drift_m: f64,
    pub level: f32,
    /// Its share of the low plants in a drift, and its own height (m).
    share: f32,
    tall_m: [f32; 2],
    /// Its colour from above (linear) with the leaf between the flowers, and how much of the
    /// ground a drift of it hides.
    colour: [f32; 3],
    strength: f32,
}

/// The low flowers that spread.
fn spreads() -> [Spread; 2] {
    let t = &*PLANTS;
    let poppy = Spread {
        kind: PlantKind::GoldenPoppy,
        areas: &t.golden_poppy,
        height_m: [20.0, 1_400.0],
        drift_m: 260.0,
        level: 0.12,
        share: 0.75,
        tall_m: [0.2, 0.42],
        colour: [0.72, 0.235, 0.012],
        strength: 0.8,
    };
    // The grouse moors above the farms and below the bare tops.
    let heather = Spread {
        kind: PlantKind::Heather,
        areas: &t.heather,
        height_m: [220.0, 850.0],
        drift_m: 340.0,
        level: -0.06,
        share: 0.85,
        tall_m: [0.25, 0.55],
        colour: [0.21, 0.078, 0.175],
        strength: 0.82,
    };
    [poppy, heather]
}

/// The flower that stands at `dir`, `height_m` m above the sea, in place of a low plant like
/// `entry` where one of the [`Spread`]s blooms; `roll` (0 to 1) decides.
pub fn in_bloom(
    entry: MixEntry,
    age: YearsBp,
    dir: RenderDir,
    height_m: f32,
    roll: f32,
) -> Option<MixEntry> {
    if !matches!(entry.kind, PlantKind::GrassTuft | PlantKind::Moss)
        || vegetation_era(age) != VegetationEra::Modern
    {
        return None;
    }
    let (lat, lon) = geo_to_latlon(render_to_geo(dir));
    let s = spreads().into_iter().find(|s| {
        roll < s.share
            && (s.height_m[0]..s.height_m[1]).contains(&height_m)
            && any(s.areas, age, lat, lon)
            && drift(dir, s.drift_m) > s.level
    })?;
    Some(MixEntry {
        kind: s.kind,
        height_m: s.tall_m,
        ..entry
    })
}

/// A stretch of land in bloom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bloom {
    pub area: &'static Area,
    /// Its colour from above (linear).
    pub colour: [f32; 3],
    /// How much of what it covers it hides, 0 to 1.
    pub strength: f32,
    /// The low flower that covers the open ground; `None` where the trees' crowns are in flower.
    pub spread: Option<Spread>,
}

/// The land in bloom at `age`.
fn blooms(age: YearsBp) -> impl Iterator<Item = Bloom> {
    let modern = vegetation_era(age) == VegetationEra::Modern;
    let low = spreads()
        .into_iter()
        .filter(move |_| modern)
        .flat_map(|s| s.areas.iter().map(move |area| (s, area)))
        .filter(move |(_, area)| area.dated(age))
        .map(|(s, area)| Bloom {
            area,
            colour: s.colour,
            strength: s.strength,
            spread: Some(s),
        });
    let groves = cherries::from_above(age).map(|g| Bloom {
        area: &g.area,
        colour: CROWNS,
        strength: CROWNS_STRENGTH * g.share,
        spread: None,
    });
    low.chain(groves)
}

/// The land in bloom in the region round `frame`'s centre at `age`, the nearest first, for the
/// ground's paint: each with its box in local metres, `[west, north, east, south]`.
pub fn painted(frame: &RegionFrame, age: YearsBp) -> Vec<([f64; 4], Bloom)> {
    let mut out: Vec<_> = blooms(age)
        .filter_map(|b| box_near(frame, b.area).map(|(local_m, away)| (away, (local_m, b))))
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.into_iter().map(|(_, bloom)| bloom).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{geo_to_render, latlon_to_geo};

    fn over(year: i32, lat: f64, lon: f64) -> Vec<([f64; 4], Bloom)> {
        let frame = RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        };
        painted(&frame, YearsBp::of_year(year))
    }

    /// The share of the grass at `height` m over 2 km of land at `at` that is in bloom.
    fn share(age: YearsBp, at: [f64; 2], height: f32) -> (Option<PlantKind>, f32) {
        let entry = MixEntry {
            kind: PlantKind::GrassTuft,
            share: 1.0,
            height_m: [0.1, 0.5],
        };
        let flowers: Vec<_> = (0..6_400)
            .filter_map(|k: u32| {
                let [i, j] = [k % 80, k / 80].map(f64::from);
                let dir = geo_to_render(latlon_to_geo(at[0] + i * 2.3e-4, at[1] + j * 2.3e-4));
                let roll = (f64::from(k * 7919 % 6_400) + 0.5) / 6_400.0;
                in_bloom(entry, age, dir, height, roll as f32)
            })
            .collect();
        let kind = flowers.first().map(|f| f.kind);
        (kind, flowers.len() as f32 / 6_400.0)
    }

    #[test]
    fn golden_poppies_cover_californias_hills() {
        let (kind, now) = share(YearsBp(0.0), [34.73, -118.4], 850.0);
        assert_eq!(kind, Some(PlantKind::GoldenPoppy));
        assert!((0.1..0.55).contains(&now), "{now}");
        assert!(share(YearsBp(9_000.0), [34.73, -118.4], 850.0).1 > 0.1);
        // Not on the Sierra's heights, on the coast of Spain, nor in deep time.
        assert_eq!(share(YearsBp(0.0), [37.5, -119.0], 2_900.0).1, 0.0);
        assert_eq!(share(YearsBp(0.0), [37.0, -4.0], 850.0).1, 0.0);
        assert_eq!(share(YearsBp(5e7), [34.73, -118.4], 850.0).1, 0.0);
        assert!(
            over(1991, 34.73, -118.4)
                .iter()
                .any(|(_, b)| b.spread.is_some())
        );
    }

    #[test]
    fn heather_covers_the_high_moors() {
        let moor = |year, at, height| share(YearsBp::of_year(year), at, height);
        for at in [[57.13, -3.25], [54.05, -2.0], [54.4, -1.0]] {
            let (kind, now) = moor(1991, at, 400.0);
            assert_eq!(kind, Some(PlantKind::Heather));
            assert!((0.25..0.8).contains(&now), "{at:?}: {now}");
        }
        assert_eq!(moor(1991, [57.13, -3.25], 60.0).1, 0.0);
        assert_eq!(moor(1991, [57.13, -3.25], 1_100.0).1, 0.0);
        assert_eq!(moor(1991, [46.5, 9.0], 500.0).1, 0.0);
    }

    #[test]
    fn a_grove_colours_its_hill() {
        let yoshino = over(1991, 34.355, 135.862);
        let ([w, n, e, s], bloom) = yoshino[0];
        assert!(w < 0.0 && n < 0.0 && e > 0.0 && s > 0.0);
        // It is some 2.5 km across, and pink.
        assert!((2_000.0..3_500.0).contains(&(e - w)));
        assert!(bloom.colour[0] > 1.4 * bloom.colour[1] && bloom.strength > 0.5);
        assert!(over(500, 34.355, 135.862).is_empty());
        assert!(over(1991, 52.5, 13.4).is_empty() && over(-60_000_000, 34.7, -118.4).is_empty());
    }
}
