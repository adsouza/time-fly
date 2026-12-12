//! Silbury's surveyed turf surface. The flight floor and the mesh read the same DTM cells
//! and the same diagonal, including the flattening toward the edge of the survey.
use super::kofun::{Grid, mound};
use super::models::{Lod, Model};
use bevy::math::DVec2;
use serde_json::{Map, Value};
use std::{cell::RefCell, sync::LazyLock};
use timefly_core::{
    landmarks::{self, Placed},
    region::grid::{RegionGrid, RegionSpec},
    terrain::LodSettings,
};

static SILBURY: LazyLock<Grid> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/landmarks/sites/silbury-dtm.json"
    ))
    .expect("Silbury's surveyed ground")
});
pub(super) fn build(p: &Map<String, Value>, lod: Lod) -> Option<Model> {
    if p.get("site")?.as_str()? != "silbury" {
        return None;
    }
    let mut m = Model::default();
    let step = match lod {
        Lod::Full => 1,
        Lod::Mid => 2,
        Lod::Far => 5,
    };
    mound(&mut m, &SILBURY, [108, 128, 73], [124, 141, 82], step);
    Some(m)
}
/// Linear interpolation over the two triangles used by the full-detail mound renderer.
fn surface(x: f32, z: f32) -> Option<f32> {
    let g = &*SILBURY;
    let col = (x - g.origin_m[0]) / g.step_m;
    let row = (z - g.origin_m[1]) / g.step_m;
    if !(0.0..(g.cols - 1) as f32).contains(&col) || !(0.0..(g.rows - 1) as f32).contains(&row) {
        return None;
    }
    let (i, j) = (col as usize, row as usize);
    let (u, v) = (col.fract(), row.fract());
    let (a, b, c, d) = (
        g.at(i, j),
        g.at(i + 1, j),
        g.at(i, j + 1),
        g.at(i + 1, j + 1),
    );
    let h = if u >= v {
        (1. - u) * a + (u - v) * b + v * d
    } else {
        (1. - v) * a + (v - u) * c + u * d
    };
    (h > 0.).then_some(h)
}
thread_local! {
    static PLACEMENT:RefCell<Option<(RegionSpec,Option<Placed>)>>=const {RefCell::new(None)};
}
pub(crate) fn floor(grid: &RegionGrid, settings: &LodSettings, point: DVec2) -> Option<f64> {
    PLACEMENT.with_borrow_mut(|cache| {
        if cache.as_ref().is_none_or(|(spec, _)| *spec != grid.spec) {
            // Outside southwest England, the only cost is this check once per region.
            static SITE: LazyLock<timefly_core::geo::RenderDir> = LazyLock::new(|| {
                use timefly_core::geo::{geo_to_render, latlon_to_geo};
                geo_to_render(latlon_to_geo(51.41578, -1.85748))
            });
            let near = grid.spec.center.0.distance_squared(SITE.0) < 0.04_f64.powi(2);
            let mound = near
                .then(|| {
                    landmarks::for_region_in(landmarks::table::shipped(), &grid.spec)
                        .into_iter()
                        .find(|p| p.stage.model == "surveyed_mound")
                })
                .flatten();
            *cache = Some((grid.spec, mound));
        }
        let p = cache.as_ref()?.1.as_ref()?;
        let d = point - p.centre;
        let h = surface(d.dot(p.axis) as f32, d.dot(p.axis.perp()) as f32)?;
        Some(super::seat_m(grid, settings, p) + f64::from(h))
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn surveyed_silbury_floor_matches_every_drawn_slope_in_both_halves_of_each_cell() {
        let p = serde_json::json!({"site":"silbury"});
        let m = build(p.as_object().unwrap(), Lod::Full).unwrap();
        assert!(m.colliders.is_empty());
        let mut count = 0;
        for tri in m.triangles() {
            let p = (tri[0] + tri[1] + tri[2]) / 3.;
            assert!((surface(p.x, p.z).unwrap_or(0.) - p.y).abs() < 0.001);
            count += 1;
        }
        assert!(count > 1500);
        assert!((surface(0., 0.).unwrap() + 148.8 - 187.3).abs() < 0.3);
        assert!(surface(99., 99.).is_none());
    }
}
