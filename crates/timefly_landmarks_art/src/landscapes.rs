//! Surveyed coastlines, earthworks and street plans. Each layer has its own construction
//! phase and level of detail. Concave shores and ramparts retain their open waterways.
use crate::prelude::*;
use bevy_math::DVec2;
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};
use timefly_core::deep_time::CalendarYear;

use super::models::{Collider, Lod, Model};
use super::parts::prism;
use super::{GroundGrid, Seat};
use crate::geometry::Builder;
use timefly_core::landmarks::params::sites::Landscape;

#[derive(Deserialize)]
struct Layer {
    colour: [u8; 3],
    from: i32,
    #[serde(default)]
    until: Option<i32>,
    #[serde(default)]
    paddy: bool,
    detail: u8,
    floor: f32,
    top: f32,
    solid: bool,
    outlines: Vec<Vec<[f32; 2]>>,
}

static SITES: LazyLock<HashMap<String, Vec<Layer>>> = LazyLock::new(|| {
    serde_json::from_str(timefly_core::landmarks::landscape_sites_json())
        .expect("valid surveyed landscapes")
});

/// Height in metres above the Batad site datum, sampled from Copernicus GLO-30.
static BATAD_GROUND: LazyLock<GroundGrid> = LazyLock::new(|| {
    serde_json::from_str(timefly_core::packed::text(
        "landmarks/sites/batad-ground.json",
    ))
    .expect("valid Batad ground grid")
});

/// Approximate a concave solid with horizontal strips. At each strip's midpoint the
/// even–odd intersections give the occupied spans, including disjoint fronds and bastions.
pub(super) fn solid_spans(outline: &[Vec2], floor: f32, top: f32, out: &mut Vec<Collider>) {
    let min = outline.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let max = outline
        .iter()
        .map(|p| p.y)
        .fold(f32::NEG_INFINITY, f32::max);
    let bands = ((max - min) / 14.0).ceil().max(1.0) as usize;
    let depth = (max - min) / bands as f32;
    let mut xs = Vec::new();
    for band in 0..bands {
        let z = min + (band as f32 + 0.5) * depth;
        xs.clear();
        for (a, b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
            if (a.y > z) != (b.y > z) {
                xs.push(a.x + (b.x - a.x) * (z - a.y) / (b.y - a.y));
            }
        }
        xs.sort_by(f32::total_cmp);
        for &[left, right] in xs.as_chunks::<2>().0 {
            let width = right - left;
            if width > 0.0 {
                out.push(Collider {
                    shell: None,
                    yaw: 0.,
                    centre: Vec3::new((left + right) * 0.5, (top + floor) * 0.5, z),
                    half: Vec3::new(width, top - floor, depth) * 0.5,
                });
            }
        }
    }
}

pub fn landscape(st: &Landscape, seat: &Seat, lod: Lod) -> Option<Model> {
    let name = st.site.as_str();
    let layers = SITES.get(name)?;
    let terrain = seat.ground.as_ref();
    let shift = |x: f32, z: f32| {
        terrain.map_or(0., |grid| {
            let reference = if name == "batad" {
                BATAD_GROUND.at(x, z)
            } else {
                0.
            };
            grid.at(x, z) - reference
        })
    };
    let year = st.phase;
    let detail = match lod {
        Lod::Far => 0,
        Lod::Mid => 1,
        Lod::Full => 2,
    };
    let mut m = Model::default();
    let mut colliders = Vec::new();
    for layer in layers.iter().filter(|l| {
        CalendarYear(l.from) <= year
            && l.until.is_none_or(|end| year < CalendarYear(end))
            && l.detail <= detail
    }) {
        let b = m.part(layer.colour);
        for points in &layer.outlines {
            let outline: Vec<_> = points.iter().copied().map(Vec2::from_array).collect();
            if terrain.is_some() {
                // Carry the sampled survey onto the ground actually drawn at this stop.
                let mut local = Builder::default();
                prism(&mut local, &outline, layer.floor, layer.top, true);
                b.append_with(&local, |p| p + Vec3::Y * shift(p.x, p.z));
            } else {
                prism(b, &outline, layer.floor, layer.top, true);
            }
            if layer.solid {
                solid_spans(&outline, layer.floor, layer.top, &mut colliders);
            }
        }
    }
    for c in &mut colliders {
        c.centre.y += shift(c.centre.x, c.centre.z);
    }
    m.colliders = colliders;
    super::monuments::details(&mut m, name, &st.raised, lod, shift);
    Some(m)
}

/// The same planted tops the landmark draws, indexed for the M5 crop tiles visiting the fly.
/// The coarse ground can run under several steps within a single plant tile.
pub struct PaddySurface {
    pub origin: DVec2,
    pub axis: DVec2,
    bins: HashMap<IVec2, Vec<[Vec3; 3]>>,
}

impl PaddySurface {
    const CELL: f32 = 25.;
    fn bin(xz: Vec2) -> IVec2 {
        (xz / Self::CELL).floor().as_ivec2()
    }

    pub fn at_site(
        placed: &timefly_core::landmarks::Placed,
        seat: &Seat,
        base: f64,
    ) -> Option<Self> {
        if placed.entry.id != "banaue" {
            return None;
        }
        let grid = seat.ground.as_ref()?;
        let mut result = Self {
            origin: placed.centre,
            axis: placed.axis,
            bins: HashMap::new(),
        };
        for layer in SITES.get("batad")?.iter().filter(|l| l.paddy) {
            for ring in &layer.outlines {
                let points: Vec<_> = ring.iter().copied().map(Vec2::from_array).collect();
                for triangle in super::parts::triangulate(&points) {
                    let t = triangle.map(|i| {
                        let q = points[i];
                        let h =
                            base as f32 + layer.top + grid.at(q.x, q.y) - BATAD_GROUND.at(q.x, q.y);
                        Vec3::new(q.x, h, q.y)
                    });
                    let lo = Self::bin(t[0].xz().min(t[1].xz()).min(t[2].xz()));
                    let hi = Self::bin(t[0].xz().max(t[1].xz()).max(t[2].xz()));
                    for x in lo.x..=hi.x {
                        for y in lo.y..=hi.y {
                            result.bins.entry(IVec2::new(x, y)).or_default().push(t);
                        }
                    }
                }
            }
        }
        Some(result)
    }

    fn local(&self, region: DVec2) -> Vec2 {
        let d = region - self.origin;
        Vec2::new(d.dot(self.axis) as f32, d.dot(self.axis.perp()) as f32)
    }

    /// A nearby plant tile may straddle a bin boundary.
    pub fn near(&self, region: DVec2, half: f32) -> bool {
        let q = self.local(region);
        let d = Vec2::splat(half * 1.42);
        let lo = Self::bin(q - d);
        let hi = Self::bin(q + d);
        (lo.x..=hi.x).any(|x| (lo.y..=hi.y).any(|y| self.bins.contains_key(&IVec2::new(x, y))))
    }

    pub fn height(&self, region: DVec2) -> Option<f32> {
        let q = self.local(region);
        self.bins.get(&Self::bin(q))?.iter().find_map(|&[a, b, c]| {
            let u = b.xz() - a.xz();
            let v = c.xz() - a.xz();
            let d = q - a.xz();
            let det = u.perp_dot(v);
            if det.abs() < 1e-6 {
                return None;
            }
            let s = d.perp_dot(v) / det;
            let t = u.perp_dot(d) / det;
            (s >= 0. && t >= 0. && s + t <= 1.).then_some(a.y + (b.y - a.y) * s + (c.y - a.y) * t)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn solid_spans_leave_a_channel_between_two_fronds() {
        let outline = [
            [0., 0.],
            [50., 0.],
            [50., 100.],
            [40., 100.],
            [40., 10.],
            [10., 10.],
            [10., 100.],
            [0., 100.],
        ]
        .map(Vec2::from_array);
        let mut boxes = vec![];
        solid_spans(&outline, -2., 4., &mut boxes);
        let touches = |x| {
            boxes.iter().any(|b| {
                let d = (b.centre - Vec3::new(x, 2., 44.)).abs();
                d.cmple(b.half).all()
            })
        };
        assert!(touches(5.) && touches(45.));
        assert!(!touches(25.));
    }

    /// Banaue's crop surface is Batad's planted paddy tops laid on the drawn ground: on Batad's
    /// own surveyed ground each paddy stands its layer's height above the base. Other
    /// landmarks, and a seat without drawn ground, have none.
    #[test]
    fn banaues_paddy_surface_lies_on_the_planted_terrace_tops() {
        use timefly_core::landmarks::{Entry, Placed};
        let find = |id: &str| -> &'static Entry {
            timefly_core::landmarks::table::shipped()
                .entries
                .iter()
                .find(|e| e.id == id)
                .unwrap()
        };
        let placed = |e: &'static Entry| Placed {
            entry: e,
            stage: &e.stages[0],
            centre: DVec2::new(50., 100.),
            axis: DVec2::Y,
            half: DVec2::splat(200.),
            precinct: None,
            ruins: None,
        };
        let seat = Seat {
            ground: Some(BATAD_GROUND.clone()),
            ..Seat::default()
        };
        let banaue = placed(find("banaue"));
        assert!(PaddySurface::at_site(&placed(find("giza-khufu")), &seat, 0.).is_none());
        assert!(PaddySurface::at_site(&banaue, &Seat::default(), 0.).is_none());
        let surface = PaddySurface::at_site(&banaue, &seat, 300.).unwrap();
        let at =
            |q: Vec2| surface.origin + surface.axis * q.x as f64 + surface.axis.perp() * q.y as f64;
        let mut checked = 0;
        for layer in SITES["batad"].iter().filter(|l| l.paddy) {
            for ring in &layer.outlines {
                let points: Vec<_> = ring.iter().copied().map(Vec2::from_array).collect();
                let Some(t) = super::super::parts::triangulate(&points).into_iter().next() else {
                    continue;
                };
                let inside = t.iter().map(|&i| points[i]).sum::<Vec2>() / 3.;
                assert!(surface.near(at(inside), 1.));
                let h = surface
                    .height(at(inside))
                    .expect("a paddy under its own triangle");
                assert!(
                    (h - (300. + layer.top)).abs() < 0.01,
                    "{h} vs {}",
                    layer.top
                );
                checked += 1;
            }
        }
        assert!(checked > 20, "{checked}");
        assert!(!surface.near(at(Vec2::splat(1.0e5)), 10.));
    }

    #[test]
    fn a_crop_row_sits_on_the_same_graded_paddy_triangle_as_the_landmark() {
        let mut surface = PaddySurface {
            origin: DVec2::new(50., 100.),
            axis: DVec2::Y,
            bins: HashMap::new(),
        };
        surface.bins.insert(
            IVec2::ZERO,
            vec![[
                Vec3::new(0., 10., 0.),
                Vec3::new(10., 11., 0.),
                Vec3::new(0., 12., 10.),
            ]],
        );
        let at = |x, z| surface.origin + surface.axis * x + surface.axis.perp() * z;
        assert!((surface.height(at(2., 3.)).unwrap() - 10.8).abs() < 0.001);
        assert!(surface.height(at(8., 8.)).is_none());
        assert!(surface.near(at(2., 3.), 8.));
    }

    #[test]
    fn the_temple_and_city_stages_keep_open_spaces_and_positive_geometry() {
        for (site, years) in [
            ("karnak", &[-1971, -1450, -1270, 400][..]),
            ("borobudur", &[825, 1000, 1911]),
            ("brasilia", &[1960, 1991]),
            ("bourtange", &[1593, 1742, 1851, 1967, 1992]),
            ("batad", &[1650]),
        ] {
            for &phase in years {
                let p = json!({"site":site,"phase":phase});
                for lod in [Lod::Far, Lod::Mid, Lod::Full] {
                    let model = landscape(
                        &serde_json::from_value(p.clone()).unwrap(),
                        &Seat::default(),
                        lod,
                    )
                    .expect(site);
                    assert!(!model.colliders.is_empty(), "{site} {phase}");
                    assert!(
                        model
                            .colliders
                            .iter()
                            .all(|b| b.half.is_finite() && b.half.cmpgt(Vec3::ZERO).all())
                    );
                    assert!(model.triangles().all(|t| t.iter().all(|v| v.is_finite())));
                }
            }
        }
    }

    #[test]
    fn coastal_and_fort_landscapes_build_at_each_detail() {
        for (site, phase) in [
            ("palm-jumeirah", 2006),
            ("palmanova", 1593),
            ("palmanova", 1809),
            ("delta-works", 1986),
            ("ijssel", 1958),
            ("maeslant", 1997),
            ("buma", 1942),
            ("wortman", 1957),
            ("kuffeler", 1968),
        ] {
            let p = json!({"site":site,"phase":phase});
            for lod in [Lod::Far, Lod::Mid, Lod::Full] {
                let m = landscape(
                    &serde_json::from_value(p.clone()).unwrap(),
                    &Seat::default(),
                    lod,
                )
                .unwrap();
                assert!(!m.colliders.is_empty(), "{site} {lod:?}");
                assert!(
                    m.colliders
                        .iter()
                        .all(|b| b.half.is_finite() && b.half.cmpgt(Vec3::ZERO).all())
                );
                assert!(m.triangles().all(|t| t.iter().all(|p| p.is_finite())));
            }
        }
    }
}
