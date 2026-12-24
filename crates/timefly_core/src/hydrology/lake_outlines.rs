//! The shorelines of the lake map's lakes (`data/hydrology/lake_outlines.bin`, baked from
//! OpenStreetMap by `tools/bakers/bake_lake_outlines.py`; ODbL 1.0, a separate database, see
//! data/README.md "Lake outlines").
//!
//! The hydrology holds a lake as lattice nodes 10 km apart. Drawn from them alone, a lake's shore
//! fell wherever the ground's bumps crossed its level between the last wet node and the first dry
//! one: on Qinghai Lake's flat shore that made ponds, shoals and right-angled teeth a texel wide
//! (Tony, 2026-12-24). Each lake of [`shipped_lake_map`]
//! has a box here holding the signed distance (m) to its shore on a grid 15 arc-seconds apart,
//! positive on land, in the harbour shores' layout ([`super::coastmask`]). A box reaches 22 km
//! past its lake: farther than the lake's nodes lay water.
//!
//! The pass still decides whether a lake holds water in an era and at what level; an outline
//! only shapes the lake the pass put there.

use std::sync::OnceLock;

use super::coastmask::harbours::{Harbour, parse_boxes};
use super::lakemap::shipped_lake_map;
use crate::lookup::examined;

/// The file's magic: "Time Fly lake outlines", version 1.
const MAGIC: &[u8; 4] = b"TFO1";

/// The farthest from a shore (m) the outlines tell distances apart: past it, on land or on
/// water, they give this much or a little more.
pub const FAR_M: f64 = 1_000.0;

fn bytes() -> &'static [u8] {
    crate::packed::packed_bytes!("hydrology/lake_outlines.bin")
}

/// A mapped lake's shore near a point.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shore {
    /// The lake's id in the lake map (1-based).
    pub lake: u16,
    /// The lake map's level for it (m above present sea level).
    pub level_m: f32,
    /// The distance (m) to its shore, positive on land.
    pub distance_m: f64,
}

struct Outlines {
    /// Box `k` is lake `k + 1`'s.
    boxes: Vec<Harbour>,
    /// The boxes meeting each whole-degree square, row by row from the south-west: square
    /// `s`'s are `filed[starts[s]..starts[s + 1]]`.
    starts: Vec<u32>,
    filed: Vec<u16>,
}

/// The whole-degree square (column, row) holding a point.
fn square(lat: f64, lon: f64) -> (usize, usize) {
    let at = |v: f64, last: usize| (v.floor().max(0.0) as usize).min(last);
    (at(lon + 180.0, 359), at(lat + 90.0, 179))
}

impl Outlines {
    fn new(boxes: Vec<Harbour>) -> Self {
        let mut squares: Vec<Vec<u16>> = vec![Vec::new(); 360 * 180];
        for (k, b) in boxes.iter().enumerate() {
            let [west, south, east, north] = b.bbox();
            let ((c0, r0), (c1, r1)) = (square(south, west), square(north, east));
            for r in r0..=r1 {
                for c in c0..=c1 {
                    squares[r * 360 + c].push(k as u16);
                }
            }
        }
        let mut starts = vec![0];
        let mut filed = Vec::new();
        for s in squares {
            filed.extend(s);
            starts.push(filed.len() as u32);
        }
        Self {
            boxes,
            starts,
            filed,
        }
    }

    fn near(&self, lat: f64, lon: f64) -> impl Iterator<Item = Shore> + '_ {
        let (c, r) = square(lat, lon);
        let s = r * 360 + c;
        let filed = &self.filed[self.starts[s] as usize..self.starts[s + 1] as usize];
        examined("lake outlines", filed).filter_map(move |&k| {
            let (distance_m, _) = self.boxes[usize::from(k)].at(lat, lon)?;
            Some(Shore {
                lake: k + 1,
                level_m: shipped_lake_map().level(k + 1),
                distance_m,
            })
        })
    }
}

fn shipped() -> &'static Outlines {
    static SHIPPED: OnceLock<Outlines> = OnceLock::new();
    SHIPPED.get_or_init(|| {
        let boxes = parse_boxes(bytes(), MAGIC);
        assert_eq!(boxes.len(), shipped_lake_map().lakes(), "a box per lake");
        Outlines::new(boxes.into_iter().map(|b| b.1).collect())
    })
}

/// The shores of the mapped lakes whose boxes hold the point: each lake within 22 km.
pub fn near(lat: f64, lon: f64) -> impl Iterator<Item = Shore> {
    let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
    shipped().near(lat, lon)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The nearest shore's distance (m) among the lakes at a level.
    fn distance(lat: f64, lon: f64, level_m: f32) -> Option<f64> {
        near(lat, lon)
            .filter(|s| (s.level_m - level_m).abs() < 1.0)
            .map(|s| s.distance_m)
            .min_by(f64::total_cmp)
    }

    #[test]
    fn qinghai_lake_ends_at_its_real_shore() {
        let lake = |lat, lon| distance(lat, lon, 3194.0);
        assert!(
            lake(36.9, 100.1).unwrap() < -FAR_M,
            "the middle of the lake"
        );
        // Tony's shot (2026-12-24) hung over the lake some 300 m off this shore, looking east.
        let camera = lake(37.134, 100.347).unwrap();
        assert!((-500.0..-200.0).contains(&camera), "{camera}");
        assert!(lake(37.134, 100.38).unwrap() > FAR_M, "the plain ahead");
        assert_eq!(lake(36.0, 100.1), None, "far to the south");
    }

    #[test]
    fn every_mapped_lake_has_its_outline_round_it() {
        let map = shipped_lake_map();
        let mut astray = Vec::new();
        for ring in map.rings() {
            let b = &shipped().boxes[usize::from(ring.id) - 1];
            // The box holds every cell of the lake and 0.1 degree round it.
            for (lat, lon) in map.cells(ring.id) {
                assert!(
                    [-0.1, 0.1].iter().all(|d| b.holds(lat + d, lon)),
                    "lake {} at ({lat}, {lon})",
                    ring.id
                );
            }
            // Its middle cells are its water, islands aside.
            let wet = map
                .cells(ring.id)
                .filter(|&(lat, lon)| b.at(lat, lon).is_some_and(|(d, _)| d < 0.0))
                .count();
            if 10 * wet < 3 * ring.cells as usize {
                astray.push((ring.id, ring.centre, wet, ring.cells));
            }
        }
        assert!(astray.len() < 40, "{} astray: {astray:?}", astray.len());
    }
}
