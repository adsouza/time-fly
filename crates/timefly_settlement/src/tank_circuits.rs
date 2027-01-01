//! A settlement tile's part of the tanks' circuits ([`timefly_core::transport::tanks`]): their
//! dirt, and the ground they keep clear of trees, crops and made-up houses and roads.

use std::sync::Arc;

use crate::prelude::*;
use timefly_core::settlement::city::golf::{Shape, Stroke};
use timefly_core::transport::tanks::courses;

use crate::survey::Survey;
use crate::tile_types::{SettlementSource, SettlementTileKey};

/// Half the width (m) of a circuit's dirt: room for a tank to swing wide.
const DIRT_HALF_M: f32 = 4.5;
/// How far (m) past the dirt everything keeps off.
const CLEAR_M: f64 = 4.0;

/// Lays the circuits driven at the region's date into the tile `key`: the ground of any that comes
/// near it, and the dirt whose pieces' middles it holds.
pub fn lay(source: &SettlementSource, key: SettlementTileKey, survey: &mut Survey) {
    let tile = key.rect();
    let near = DVec2::from(tile.min_m) - crate::reach::SITE_REACH_M;
    let far = DVec2::from(tile.min_m) + tile.size_m + crate::reach::SITE_REACH_M;
    for course in courses(&source.grid.spec) {
        for [a, b] in course.pieces() {
            let dirt = Stroke {
                shape: Shape::Dirt,
                a,
                b,
                half: [DIRT_HALF_M; 2],
            };
            let (lo, hi) = dirt.bounds(CLEAR_M);
            if hi.cmplt(near).any() || lo.cmpgt(far).any() {
                continue;
            }
            let [p, q, r, s] = dirt.quad(CLEAR_M);
            let ground = Arc::make_mut(&mut survey.generated_only);
            ground.insert([p, q, r]);
            ground.insert([p, r, s]);
            let middle = dirt.middle();
            if tile.contains(middle.x, middle.y) {
                Arc::make_mut(&mut survey.golf).push(dirt);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::flat_source_in;
    use timefly_core::deep_time::CalendarYear;
    use timefly_core::settlement::OrientedRect;

    /// The west of Bovington's circuit, at the region's middle.
    const HEATH: [f64; 2] = [50.7126, -2.2473];

    fn laid(year: i32) -> Vec<Survey> {
        let source = flat_source_in(HEATH[0], HEATH[1], 60., CalendarYear(year));
        (-1..=0)
            .flat_map(|ix| (-1..=0).map(move |iz| SettlementTileKey { ix, iz }))
            .map(|key| {
                let mut survey = Survey::default();
                lay(&source, key, &mut survey);
                survey
            })
            .collect()
    }

    #[test]
    fn a_circuits_dirt_is_laid_once_and_kept_clear() {
        let surveys = laid(1929);
        let dirt: Vec<_> = surveys.iter().flat_map(|s| s.golf.iter()).collect();
        assert!(dirt.len() > 20, "{}", dirt.len());
        for (i, s) in dirt.iter().enumerate() {
            assert!(s.shape == Shape::Dirt && !dirt[..i].contains(s));
            let house = OrientedRect {
                centre: s.middle().into(),
                half: [2., 2.],
                yaw: 0.,
            };
            assert!(surveys.iter().all(|t| t.generated_only.overlaps(&house)));
        }
    }

    #[test]
    fn there_is_no_circuit_before_the_tanks() {
        for survey in laid(1900) {
            assert!(survey.golf.is_empty() && survey.generated_only.is_empty());
        }
    }
}
