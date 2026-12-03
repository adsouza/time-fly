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

use std::sync::OnceLock;

use bevy_math::DVec3;

use crate::geo::{GeoDir, latlon_to_geo};
use crate::globe::EARTH_RADIUS_KM;

/// How far beyond the bounding cap the crossing test's outside point lies (radians, about 0.6°).
const OUTSIDE_MARGIN_RAD: f64 = 0.01;

/// A region's index in [`Regions`].
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RegionId(pub usize);

/// One spherical polygon: its vertices as unit vectors and its bounding cap.
#[derive(Clone, Debug)]
pub struct SphericalPolygon {
    vertices: Vec<DVec3>,
    cap_centre: DVec3,
    cap_cos: f64,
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
        Ok(SphericalPolygon {
            vertices,
            cap_centre,
            cap_cos,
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
        Ok(Regions { regions })
    }

    /// The compiled-in table, parsed once.
    pub fn shipped() -> &'static Regions {
        static DATA: OnceLock<Regions> = OnceLock::new();
        DATA.get_or_init(|| {
            Regions::from_json(include_str!("../../../../data/culture/regions.json"))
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
