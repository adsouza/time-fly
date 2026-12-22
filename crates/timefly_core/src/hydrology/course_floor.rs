//! Course floors: the lowest 60″ ground along today's burnt courses, node by node.
//!
//! **Why.** Where the terrain is today's, the pass reads a node's elevation from the 5′
//! overview at its centre, and burns each mapped course at the running minimum of those
//! elevations ([`super::today_rivers`]). Where a river runs in a valley narrower than the
//! 10 km lattice, its nodes stand on the valley's sides, so one such node downstream holds
//! the whole reach above it up like a dam. The Ohio at Portsmouth (38.75 N, 83.0 W) stood at
//! 196 m over ground at 165 m for tens of kilometres, too far for the regions' fine floor
//! (water-fit Task 4) to bring down.
//!
//! **The rule.** A course node's *floor* is the lowest 60″ ground on its course: the course's
//! polyline sampled every [`FLOOR_SAMPLE_M`], each sample with points
//! [`FLOOR_ACROSS_M`] to either side of it, every sample going to its nearest lattice node.
//! Burning a course, the pass reads a node at the lower of its own elevation and its floor.
//! Only floors at least [`FLOOR_MIN_DROP_M`] under the node's unburnt elevation (the overview at
//! its centre) are kept, and a node on land is never floored below sea level.
//!
//! **The data.** The pass reads no 60″ terrain, so the floors are baked:
//! `timefly --bake-ridged-steps` (native, from the region tiles: ETOPO 2022 60″) also writes
//! `data/hydrology/course_floors.bin`, compiled in here. Like the ridged steps
//! ([`super::ridged`]), it is stamped with the course table's hash and the lattice size, and a
//! test fails when the stamp does not match the shipped table. Format, little-endian:
//! `"TFFLOOR1"`, `n: u32`, `table_hash: u64`, `count: u32`, then the `count` node indices,
//! ascending, each as its gap from the one before (the first from 0) in unsigned LEB128, then
//! their floors (`i16`, whole metres rounded down).

use std::collections::HashMap;
use std::sync::OnceLock;

use bevy_math::DVec3;

use super::CubeLattice;
use super::today_rivers::TodayRiver;
use crate::geo::{RenderDir, geo_to_render, latlon_to_geo};
use crate::region::frame::EARTH_RADIUS_M;
use crate::table_read::{Fault, ReadError};

/// The shipped floors' bytes.
pub fn course_floors_bytes() -> &'static [u8] {
    crate::packed::packed_bytes!("hydrology/course_floors.bin")
}

const MAGIC: &[u8; 8] = b"TFFLOOR1";
const HEADER_BYTES: usize = 24;
/// The course is sampled this often (m): a quarter of a minute of arc at the equator.
pub const FLOOR_SAMPLE_M: f64 = 250.0;
/// Each sample also reads the ground this far to either side (m), for a centreline a little
/// off the 60″ valley's lowest cells.
pub const FLOOR_ACROSS_M: f64 = 500.0;
/// A floor is kept only this far (m) or more under its node's unburnt elevation.
pub const FLOOR_MIN_DROP_M: f64 = 2.0;

/// The floors for one lattice and course table.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CourseFloors {
    /// The lattice's face size.
    pub n: u32,
    /// The hash ([`super::ridged::table_hash`]) of the course table they were baked from.
    pub table_hash: u64,
    /// `(node, floor m)`, ascending by node.
    pub floors: Vec<(u32, f32)>,
}

impl CourseFloors {
    /// Decodes a file, checking its structure.
    pub fn parse(bytes: &[u8]) -> Result<CourseFloors, ReadError> {
        if bytes.len() < HEADER_BYTES || &bytes[..8] != MAGIC {
            return Err(Fault::Header("course-floors").into());
        }
        let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().expect("4"));
        let n = u32_at(8);
        let table_hash = u64::from_le_bytes(bytes[12..20].try_into().expect("eight bytes"));
        let count = u32_at(20) as usize;
        let mut at = HEADER_BYTES;
        let mut nodes = Vec::with_capacity(count);
        let mut node = 0u64;
        for k in 0..count {
            let (mut gap, mut shift) = (0u64, 0);
            loop {
                let &b = bytes.get(at).ok_or(Fault::Truncated { at })?;
                at += 1;
                gap |= u64::from(b & 0x7f) << shift;
                shift += 7;
                if b & 0x80 == 0 {
                    break;
                }
                if shift > 35 {
                    return Err(Fault::rule("a node gap is too long").into());
                }
            }
            if k > 0 && gap == 0 {
                return Err(Fault::Order("the floors' nodes").into());
            }
            node += gap;
            nodes.push(u32::try_from(node).map_err(|_| Fault::rule("a node index passes u32"))?);
        }
        if bytes.len() != at + 2 * count {
            return Err(Fault::Length {
                found: bytes.len(),
                expected: at + 2 * count,
            }
            .into());
        }
        let floors: Vec<(u32, f32)> = nodes
            .into_iter()
            .enumerate()
            .map(|(k, v)| {
                let p = at + 2 * k;
                let m = i16::from_le_bytes(bytes[p..p + 2].try_into().expect("two bytes"));
                (v, f32::from(m))
            })
            .collect();
        Ok(CourseFloors {
            n,
            table_hash,
            floors,
        })
    }

    /// The file's bytes: each floor rounded down to whole metres.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(HEADER_BYTES + 4 * self.floors.len());
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&self.n.to_le_bytes());
        out.extend_from_slice(&self.table_hash.to_le_bytes());
        out.extend_from_slice(&(self.floors.len() as u32).to_le_bytes());
        let mut last = 0;
        for &(v, _) in &self.floors {
            let mut gap = v - last;
            last = v;
            loop {
                let b = (gap & 0x7f) as u8;
                gap >>= 7;
                if gap == 0 {
                    out.push(b);
                    break;
                }
                out.push(b | 0x80);
            }
        }
        for &(_, m) in &self.floors {
            let m = m.floor().clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
            out.extend_from_slice(&m.to_le_bytes());
        }
        out
    }

    /// Node `v`'s floor, if it has one.
    pub fn get(&self, v: u32) -> Option<f32> {
        self.floors
            .binary_search_by_key(&v, |&(u, _)| u)
            .ok()
            .map(|k| self.floors[k].1)
    }

    /// `e`, node `v`'s elevation, read at its floor where that is lower.
    pub fn floored(&self, v: u32, e: f32) -> f32 {
        self.get(v).map_or(e, |f| e.min(f))
    }
}

/// The shipped floors, decoded once. Its tests guarantee it decodes and matches the shipped
/// course table.
pub fn shipped_course_floors() -> &'static CourseFloors {
    static FLOORS: OnceLock<CourseFloors> = OnceLock::new();
    FLOORS.get_or_init(|| {
        CourseFloors::parse(course_floors_bytes()).expect("the shipped course floors decode")
    })
}

/// Historical terrain stamps belong to the curated baseline, before the modern survey.
pub(super) fn historical_course_floors() -> &'static CourseFloors {
    static TABLE: OnceLock<CourseFloors> = OnceLock::new();
    TABLE.get_or_init(|| {
        CourseFloors::parse(include_bytes!(
            "../../../../data/hydrology/historical_course_floors.bin"
        ))
        .expect("historical course_floors")
    })
}

/// The floors of `rivers`' courses on `lattice` ([module docs](self)) at `course`, their nodes
/// (sorted; a sample nearest another node is dropped): `unburnt` is a node's unburnt elevation,
/// `fine_at` the 60″ ground at a point. Ascending by node.
pub fn course_floors(
    lattice: &CubeLattice,
    rivers: &[TodayRiver],
    course: &[u32],
    unburnt: &impl Fn(u32) -> f64,
    fine_at: &impl Fn(DVec3) -> f64,
) -> Vec<(u32, f32)> {
    let mut low: HashMap<u32, f64> = HashMap::new();
    let across = FLOOR_ACROSS_M / EARTH_RADIUS_M;
    for river in rivers {
        let dirs: Vec<DVec3> = river
            .points
            .iter()
            .map(|&(lat, lon)| geo_to_render(latlon_to_geo(lat, lon)).0.normalize())
            .collect();
        for w in dirs.windows(2) {
            let (a, b) = (w[0], w[1]);
            let len = a.angle_between(b) * EARTH_RADIUS_M;
            let k = (len / FLOOR_SAMPLE_M).ceil().max(1.0) as u32;
            let side = a.cross(b).try_normalize();
            for i in 0..=k {
                let p = a.lerp(b, f64::from(i) / f64::from(k)).normalize();
                let mut m = fine_at(p);
                if let Some(s) = side {
                    let s = (s - p * s.dot(p)).normalize_or_zero();
                    for sign in [-1.0, 1.0] {
                        m = m.min(fine_at((p + s * (sign * across)).normalize()));
                    }
                }
                let v = lattice.nearest(RenderDir(p));
                if course.binary_search(&v).is_err() {
                    continue;
                }
                let e = low.entry(v).or_insert(f64::INFINITY);
                *e = e.min(m);
            }
        }
    }
    let mut out: Vec<(u32, f32)> = low
        .into_iter()
        .filter_map(|(v, m)| {
            let own = unburnt(v);
            // A node on land never reads below sea level: a sample beside a coast or a delta
            // reaches the sea's cells.
            let m = if own >= 0.0 { m.max(0.0) } else { m };
            (m.is_finite() && m <= own - FLOOR_MIN_DROP_M).then(|| (v, m.floor() as f32))
        })
        .collect();
    out.sort_unstable_by_key(|&(v, _)| v);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hydrology::params::HYDRO_RECENT_N;
    use crate::hydrology::ridged::shipped_table_hash;

    #[test]
    fn the_shipped_floors_match_the_course_table() {
        let f = shipped_course_floors();
        assert_eq!(f.n, HYDRO_RECENT_N);
        assert_eq!(
            f.table_hash,
            shipped_table_hash(),
            "the course table changed: re-bake with `timefly --bake-ridged-steps`"
        );
        assert_eq!(&CourseFloors::parse(&f.to_bytes()).unwrap(), f);
        assert!(course_floors_bytes().len() <= 320 * 1024);
    }

    #[test]
    fn a_floor_is_the_lowest_ground_on_the_course_near_its_node() {
        let lattice = CubeLattice { n: 64 };
        let river = TodayRiver {
            name: "test".into(),
            scalerank: 1,
            points: vec![(10.0, 20.0), (10.0, 23.0)],
        };
        // A valley 100 m deep along the course, cut from ground at 300 m; nothing off it.
        let course_lat = 10.0;
        let fine_at = |d: DVec3| {
            let (lat, _) = crate::geo::geo_to_latlon(crate::geo::render_to_geo(RenderDir(d)));
            if (lat - course_lat).abs() < 0.002 {
                200.0
            } else {
                300.0
            }
        };
        let course = crate::hydrology::ridged::course_nodes(&lattice, std::slice::from_ref(&river));
        let floors = course_floors(&lattice, &[river], &course, &|_| 300.0, &fine_at);
        assert!(!floors.is_empty());
        assert!(floors.iter().all(|&(_, m)| m == 200.0), "{floors:?}");
        assert!(floors.windows(2).all(|w| w[0].0 < w[1].0));
        // A node whose own elevation is already as low keeps none.
        let none = course_floors(
            &lattice,
            &[TodayRiver {
                name: "test".into(),
                scalerank: 1,
                points: vec![(10.0, 20.0), (10.0, 23.0)],
            }],
            &course,
            &|_| 201.0,
            &fine_at,
        );
        assert!(none.is_empty(), "{none:?}");
        let table = CourseFloors {
            n: 64,
            table_hash: 7,
            floors,
        };
        let v = table.floors[0].0;
        assert_eq!(table.floored(v, 300.0), 200.0);
        assert_eq!(table.floored(v, 150.0), 150.0);
        assert_eq!(table.floored(u32::MAX, 300.0), 300.0);
        assert_eq!(CourseFloors::parse(&table.to_bytes()).unwrap(), table);
        // Unsorted or truncated files are refused.
        let mut swapped = table.clone();
        swapped.floors.swap(0, 1);
        swapped.floors[1].0 = swapped.floors[0].0;
        assert!(CourseFloors::parse(&swapped.to_bytes()).is_err());
        let bytes = table.to_bytes();
        assert!(CourseFloors::parse(&bytes[..bytes.len() - 1]).is_err());
    }
}
