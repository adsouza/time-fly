//! The culture regions (M5 plan, D3): spherical polygons per region, compiled in from
//! `data/culture/regions.json` (baked by `timefly-bake regions` from Natural Earth borders and the
//! reviewed `data/culture/region_outlines.json`).
//!
//! - **Edges are great-circle arcs** between consecutive vertices; the bake densifies long edges so
//!   they follow the drawn line.
//! - **Point in polygon** counts how often the arc from the point to an outside point crosses the
//!   polygon's edges. The outside point lies just beyond the polygon's bounding cap, on the great
//!   circle from the cap's centre through the point, so the arc stays short; the bake keeps every
//!   cap under 90° in radius. A point outside the cap is rejected first. Points exactly on an edge
//!   or a vertex may fall either way.
//! - **Overlaps are allowed**: a region is inside wherever any of its polygons is.
//! - **Coasts have slack** ([`Regions::containing_by_coast`]): the outlines are simplified (0.15°
//!   and more), so a harbour city on a jagged coast often falls just outside its region's polygon
//!   (Istanbul, Venice, Mumbai, Sydney). A point within [`COAST_SLACK_KM`] of a region's coastal
//!   edge counts as in it there. An edge is coastal where the coast mask (Natural Earth 1:10m
//!   land) has sea within the slack beyond it, so land borders, and the gaps the simplification
//!   leaves between neighbours, never stretch into a neighbour.

use std::sync::OnceLock;

use bevy_math::DVec3;

use crate::geo::{GeoDir, geo_to_latlon, latlon_to_geo};
use crate::globe::EARTH_RADIUS_KM;
use crate::hydrology::coastmask::land_at;

/// How far beyond the bounding cap the crossing test's outside point lies (radians, about 0.6°).
const OUTSIDE_MARGIN_RAD: f64 = 0.01;
/// A point this close (km) to a region's coastal edge counts as in the region (module notes):
/// past the outlines' simplification (0.15°, about 17 km, and up to twice that where a ring was
/// too long).
pub const COAST_SLACK_KM: f64 = 30.0;
/// Coasts within this much (km) of a point's nearest coast rank by their region's size
/// ([`Regions::containing_by_coast`]).
pub const COAST_TIE_KM: f64 = 10.0;
/// How far (km) past an edge's midpoint the coastal test looks for sea: a simplified coast cuts
/// corners up to about the slack inland.
const COAST_PROBE_KM: [f64; 4] = [3.0, 10.0, 20.0, COAST_SLACK_KM];

/// A region's index in [`Regions`].
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RegionId(pub usize);

/// One spherical polygon: its vertices as unit vectors and its bounding cap.
#[derive(Clone, Debug)]
pub struct SphericalPolygon {
    vertices: Vec<DVec3>,
    cap_centre: DVec3,
    cap_cos: f64,
    /// Whether each edge (vertex `i` to `i + 1`) is coastal (module notes); none until the
    /// region table marks them.
    coastal: Vec<bool>,
}

/// Why a polygon or a region table was refused.
#[derive(Clone, Debug, PartialEq)]
pub enum RegionError {
    TooFewVertices,
    CapTooWide,
    Malformed(String),
    Duplicate(String),
}

impl SphericalPolygon {
    /// A polygon from `(lat, lon)` vertices in degrees, open (the first vertex isn't repeated).
    /// Refused with fewer than three vertices or a bounding cap of 90° or more.
    pub fn new(latlon: &[(f64, f64)]) -> Result<SphericalPolygon, RegionError> {
        let vertices: Vec<DVec3> = latlon
            .iter()
            .map(|&(lat, lon)| latlon_to_geo(lat, lon).0)
            .collect();
        if vertices.len() < 3 {
            return Err(RegionError::TooFewVertices);
        }
        let sum: DVec3 = vertices.iter().copied().sum();
        let cap_centre = sum.try_normalize().ok_or(RegionError::CapTooWide)?;
        let cap_cos = vertices
            .iter()
            .map(|v| v.dot(cap_centre))
            .fold(f64::INFINITY, f64::min);
        if cap_cos <= 0.0 {
            return Err(RegionError::CapTooWide);
        }
        let coastal = vec![false; vertices.len()];
        Ok(SphericalPolygon {
            vertices,
            cap_centre,
            cap_cos,
            coastal,
        })
    }

    /// The vertices, as unit vectors.
    pub fn vertices(&self) -> &[DVec3] {
        &self.vertices
    }

    /// Whether `geo` lies inside (see the module notes).
    pub fn contains(&self, geo: GeoDir) -> bool {
        let p = geo.0;
        // A hair of slack so a vertex on the cap's rim still counts as inside the cap.
        if p.dot(self.cap_centre) < self.cap_cos - 1e-12 {
            return false;
        }
        let q = self.outside_from(p);
        let n = self.vertices.len();
        let mut inside = false;
        for i in 0..n {
            let (a, b) = (self.vertices[i], self.vertices[(i + 1) % n]);
            if arcs_cross(p, q, a, b) {
                inside = !inside;
            }
        }
        inside
    }

    /// A point just outside the bounding cap, on the great circle from the cap centre through
    /// `p`, on `p`'s side: outside the polygon, and less than a quarter turn from `p`.
    fn outside_from(&self, p: DVec3) -> DVec3 {
        let c = self.cap_centre;
        let d = (p - c * p.dot(c))
            .try_normalize()
            .unwrap_or_else(|| c.any_orthonormal_vector());
        let theta = self.cap_cos.clamp(-1.0, 1.0).acos() + OUTSIDE_MARGIN_RAD;
        c * theta.cos() + d * theta.sin()
    }

    /// The points `km` either side of edge `i`'s midpoint.
    fn edge_probes(&self, i: usize, km: f64) -> Option<[DVec3; 2]> {
        let n = self.vertices.len();
        let (a, b) = (self.vertices[i], self.vertices[(i + 1) % n]);
        let mid = (a + b).try_normalize()?;
        let normal = a.cross(b).try_normalize()?;
        let step = km / EARTH_RADIUS_KM;
        Some([
            (mid * step.cos() + normal * step.sin()).normalize(),
            (mid * step.cos() - normal * step.sin()).normalize(),
        ])
    }

    /// The angle (radians) from `p` to the nearest coastal edge, if under `slack_rad`.
    fn coast_distance_rad(&self, p: DVec3, slack_rad: f64) -> Option<f64> {
        let cap = self.cap_cos.clamp(-1.0, 1.0).acos() + slack_rad;
        if cap < std::f64::consts::PI && p.dot(self.cap_centre) < cap.cos() {
            return None;
        }
        let n = self.vertices.len();
        (0..n)
            .filter(|&i| self.coastal[i])
            .map(|i| arc_distance_rad(p, self.vertices[i], self.vertices[(i + 1) % n]))
            .filter(|&d| d < slack_rad)
            .min_by(f64::total_cmp)
    }

    /// The polygon's spherical area (km²): its edges fanned from the first vertex, each triangle by
    /// Van Oosterom and Strackee's formula.
    pub fn area_km2(&self) -> f64 {
        let v = &self.vertices;
        let a = v[0];
        let mut total = 0.0;
        for i in 1..v.len() - 1 {
            let (b, c) = (v[i], v[i + 1]);
            let num = a.dot(b.cross(c));
            let den = 1.0 + a.dot(b) + b.dot(c) + c.dot(a);
            total += 2.0 * num.atan2(den);
        }
        total.abs() * EARTH_RADIUS_KM * EARTH_RADIUS_KM
    }
}

/// Whether the minor arcs `p`–`q` and `a`–`b` cross. The great circles meet at `±x`; the sign is
/// taken toward `a`–`b`'s midpoint, and `x` must lie within both arcs.
pub(crate) fn arcs_cross(p: DVec3, q: DVec3, a: DVec3, b: DVec3) -> bool {
    let n1 = p.cross(q);
    let n2 = a.cross(b);
    // Quick reject: a and b on the same side of p–q's circle, or p and q on the same side of a–b's.
    let (sa, sb) = (n1.dot(a), n1.dot(b));
    let (sp, sq) = (n2.dot(p), n2.dot(q));
    if sa * sb > 0.0 || sp * sq > 0.0 {
        return false;
    }
    let mut x = n1.cross(n2);
    if x.length_squared() == 0.0 {
        return false;
    }
    if x.dot(a + b) < 0.0 {
        x = -x;
    }
    let within =
        |s: DVec3, e: DVec3, n: DVec3| s.cross(x).dot(n) >= 0.0 && x.cross(e).dot(n) >= 0.0;
    within(a, b, n2) && within(p, q, n1)
}

/// The angle (radians) from `p` to the minor arc `a`–`b`.
fn arc_distance_rad(p: DVec3, a: DVec3, b: DVec3) -> f64 {
    let angle = |u: DVec3, v: DVec3| u.cross(v).length().atan2(u.dot(v));
    let ends = angle(p, a).min(angle(p, b));
    let Some(n) = a.cross(b).try_normalize() else {
        return ends;
    };
    // The foot of p on the arc's great circle lies within the arc when it is on a's far side
    // from b's normal and b's far side from a's.
    let foot = p - n * p.dot(n);
    if a.cross(foot).dot(n) >= 0.0 && foot.cross(b).dot(n) >= 0.0 {
        p.dot(n).abs().clamp(0.0, 1.0).asin()
    } else {
        ends
    }
}

/// One region: its id, display name and polygons.
#[derive(Clone, Debug)]
pub struct Region {
    pub id: String,
    pub name: String,
    pub polygons: Vec<SphericalPolygon>,
    area_km2: f64,
}

/// The culture regions, in the table's order.
#[derive(Clone, Debug)]
pub struct Regions {
    regions: Vec<Region>,
}

impl Regions {
    /// Parses a `regions.json` table: `{ "regions": [{ "id", "name", "polygons": [[[lat, lon],
    /// ...], ...] }] }`. Ids must be unique and every polygon valid.
    pub fn from_json(text: &str) -> Result<Regions, RegionError> {
        let bad = |what: &str| RegionError::Malformed(what.to_string());
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| RegionError::Malformed(e.to_string()))?;
        let mut regions: Vec<Region> = Vec::new();
        for r in value["regions"].as_array().ok_or_else(|| bad("regions"))? {
            let id = r["id"].as_str().ok_or_else(|| bad("id"))?.to_string();
            if regions.iter().any(|x| x.id == id) {
                return Err(RegionError::Duplicate(id));
            }
            let name = r["name"].as_str().ok_or_else(|| bad("name"))?.to_string();
            let mut polygons = Vec::new();
            for poly in r["polygons"].as_array().ok_or_else(|| bad("polygons"))? {
                let pts: Option<Vec<(f64, f64)>> = poly
                    .as_array()
                    .ok_or_else(|| bad("polygon"))?
                    .iter()
                    .map(|p| Some((p[0].as_f64()?, p[1].as_f64()?)))
                    .collect();
                polygons.push(SphericalPolygon::new(&pts.ok_or_else(|| bad("vertex"))?)?);
            }
            if polygons.is_empty() {
                return Err(bad("a region without polygons"));
            }
            let area_km2 = polygons.iter().map(SphericalPolygon::area_km2).sum();
            regions.push(Region {
                id,
                name,
                polygons,
                area_km2,
            });
        }
        let mut table = Regions { regions };
        table.mark_coasts();
        Ok(table)
    }

    /// Marks each polygon edge coastal where the ground just beyond it is sea (module notes).
    fn mark_coasts(&mut self) {
        let mut marks = Vec::with_capacity(self.regions.len());
        for region in &self.regions {
            let mut per_polygon = Vec::with_capacity(region.polygons.len());
            for poly in &region.polygons {
                let flags: Vec<bool> = (0..poly.vertices.len())
                    .map(|i| {
                        let Some(probes) = poly.edge_probes(i, COAST_PROBE_KM[0]) else {
                            return false;
                        };
                        // The side outside this polygon; an edge with both probes outside (a
                        // sliver) or both inside (an edge inside another of the region's rings)
                        // isn't a coast.
                        let [a, b] = probes;
                        let side = match (poly.contains(GeoDir(a)), poly.contains(GeoDir(b))) {
                            (false, true) => 0,
                            (true, false) => 1,
                            _ => return false,
                        };
                        // Sea a little way beyond the edge (the coast mask's land, Natural Earth
                        // 1:10m); a gap between two simplified neighbours is land all the way.
                        COAST_PROBE_KM.iter().any(|&km| {
                            poly.edge_probes(i, km).is_some_and(|q| {
                                let (lat, lon) = geo_to_latlon(GeoDir(q[side]));
                                !land_at(lat, lon)
                            })
                        })
                    })
                    .collect();
                per_polygon.push(flags);
            }
            marks.push(per_polygon);
        }
        for (region, flags) in self.regions.iter_mut().zip(marks) {
            for (poly, f) in region.polygons.iter_mut().zip(flags) {
                poly.coastal = f;
            }
        }
    }

    /// The compiled-in table, parsed once.
    pub fn shipped() -> &'static Regions {
        static DATA: OnceLock<Regions> = OnceLock::new();
        DATA.get_or_init(|| {
            Regions::from_json(crate::packed::packed_text!("culture/regions.json"))
                .expect("the shipped regions table")
        })
    }

    /// Every region, in the table's order.
    pub fn all(&self) -> &[Region] {
        &self.regions
    }

    /// The region with this id.
    pub fn id(&self, id: &str) -> Option<RegionId> {
        self.regions.iter().position(|r| r.id == id).map(RegionId)
    }

    /// The region at `region`.
    pub fn get(&self, region: RegionId) -> &Region {
        &self.regions[region.0]
    }

    /// Whether any of the region's polygons contains `geo`.
    pub fn contains(&self, region: RegionId, geo: GeoDir) -> bool {
        self.regions[region.0]
            .polygons
            .iter()
            .any(|p| p.contains(geo))
    }

    /// The region's area (km²): the sum of its polygons' areas.
    pub fn area_km2(&self, region: RegionId) -> f64 {
        self.regions[region.0].area_km2
    }

    /// The regions containing `geo`, smallest first, then those holding it within
    /// [`COAST_SLACK_KM`] of their coast (module notes): the nearest coasts first, and among
    /// coasts within [`COAST_TIE_KM`] of the nearest the smallest region first. A region that
    /// holds the point outranks a nearby coast across a strait (Calais stays French), and a region
    /// under twice the slack across reaches only half its own width.
    pub fn containing_by_coast(&self, geo: GeoDir) -> Vec<RegionId> {
        let mut held = Vec::new();
        let mut coasts: Vec<(RegionId, f64)> = Vec::new();
        for (i, region) in self.regions.iter().enumerate() {
            let r = RegionId(i);
            if self.contains(r, geo) {
                held.push(r);
                continue;
            }
            // A region the size of a town keeps its slack within its own width: Pondicherry's
            // box is exact, and must not name Cuddalore 17 km down the coast.
            let slack_km = COAST_SLACK_KM.min(0.5 * region.area_km2.sqrt());
            let slack = slack_km / EARTH_RADIUS_KM;
            let near = region
                .polygons
                .iter()
                .filter_map(|p| p.coast_distance_rad(geo.0, slack))
                .fold(f64::INFINITY, f64::min);
            if near.is_finite() {
                coasts.push((r, near * EARTH_RADIUS_KM));
            }
        }
        let mut out = self.sorted(held);
        let nearest = coasts.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
        coasts.sort_by(|a, b| {
            let bin = |d: f64| ((d - nearest) / COAST_TIE_KM).floor();
            bin(a.1)
                .total_cmp(&bin(b.1))
                .then(self.area_km2(a.0).total_cmp(&self.area_km2(b.0)))
                .then(a.0.cmp(&b.0))
        });
        out.extend(coasts.into_iter().map(|c| c.0));
        out
    }

    fn sorted(&self, mut out: Vec<RegionId>) -> Vec<RegionId> {
        out.sort_by(|a, b| {
            self.area_km2(*a)
                .total_cmp(&self.area_km2(*b))
                .then(a.cmp(b))
        });
        out
    }

    /// The regions containing `geo`, smallest first (ties in table order).
    pub fn containing(&self, geo: GeoDir) -> Vec<RegionId> {
        let mut out: Vec<RegionId> = (0..self.regions.len())
            .map(RegionId)
            .filter(|&r| self.contains(r, geo))
            .collect();
        out.sort_by(|a, b| {
            self.area_km2(*a)
                .total_cmp(&self.area_km2(*b))
                .then(a.cmp(b))
        });
        out
    }
}
