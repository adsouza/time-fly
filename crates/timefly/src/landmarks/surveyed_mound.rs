//! The survey supplies the same cells to the turf mesh and the flight floor.
use super::kofun::mound;
use super::models::{Lod, Model};
use timefly_core::landmarks::params::sites::SiteYear;
use timefly_core::landmarks::surveyed_mound::SILBURY;
pub(super) fn build(p: &SiteYear, lod: Lod) -> Option<Model> {
    if p.site != "silbury" {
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
#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::landmarks::surveyed_mound::surface;
    #[test]
    fn surveyed_silbury_floor_matches_every_drawn_slope_in_both_halves_of_each_cell() {
        let p = serde_json::json!({"site": "silbury", "year": 2000});
        let m = build(&serde_json::from_value(p).unwrap(), Lod::Full).unwrap();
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
