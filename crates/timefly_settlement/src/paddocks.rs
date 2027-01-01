//! A settlement tile's part of the paddocks ([`timefly_core::fauna::paddocks`]): their
//! grass, the ground they keep clear of trees and made-up houses and roads, and their fences. The herd inside is the
//! wildlife's.

use std::sync::Arc;

use crate::prelude::*;
use timefly_core::fauna::paddocks::{faces, standing, strips};
use timefly_core::settlement::city::golf::{Shape, Stroke};
use timefly_core::terrain::drawn_ground_m;

use crate::street_detail::Piece;
use crate::survey::Survey;
use crate::tile_types::{SettlementSource, SettlementTileKey};

/// The most (m) between two posts of a fence.
const BAY_M: f64 = 3.0;
/// Half the width (m) of a strip of grass, whose collar covers the ground between it and the next.
const STRIP_HALF_M: f32 = 4.0;

/// Lays the paddocks that stand at the region's date into the tile `key`: the ground of any that
/// comes near it, and the grass and the bays of fence whose middles it holds.
pub fn lay(source: &SettlementSource, key: SettlementTileKey, survey: &mut Survey) {
    let spec = &source.grid.spec;
    let tile = key.rect();
    let near = DVec2::from(tile.min_m) - crate::reach::SITE_REACH_M;
    let far = DVec2::from(tile.min_m) + tile.size_m + crate::reach::SITE_REACH_M;
    for (_, ring) in standing(&spec.frame().basis(), spec.snapshot.date()) {
        let lo = ring.iter().copied().fold(DVec2::INFINITY, DVec2::min);
        let hi = ring.iter().copied().fold(DVec2::NEG_INFINITY, DVec2::max);
        if hi.cmplt(near).any() || lo.cmpgt(far).any() {
            continue;
        }
        let ground = Arc::make_mut(&mut survey.generated_only);
        for face in faces(&ring) {
            ground.insert(face);
        }
        let grass = strips(&ring).into_iter().filter(|[a, b]| {
            let middle = (*a + *b) * 0.5;
            tile.contains(middle.x, middle.y)
        });
        let mut grass = grass
            .map(|[a, b]| Stroke {
                shape: Shape::Meadow,
                a,
                b,
                half: [STRIP_HALF_M; 2],
            })
            .peekable();
        if grass.peek().is_some() {
            Arc::make_mut(&mut survey.golf).extend(grass);
        }
        if !survey.detail.street() {
            continue;
        }
        let stand = |p: DVec2| {
            let y = drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 0);
            Vec3::new(p.x as f32, y, p.y as f32)
        };
        for [a, b] in bays(&ring) {
            let middle = (a + b) * 0.5;
            if tile.contains(middle.x, middle.y) {
                survey.lay_street_piece(Piece::Fence {
                    ends: [stand(a), stand(b)],
                });
            }
        }
    }
}

/// The bays of a fence round `ring`: each side in equal ones.
fn bays(ring: &[DVec2]) -> impl Iterator<Item = [DVec2; 2]> {
    let sides = ring.iter().zip(ring.iter().cycle().skip(1));
    sides.flat_map(|(&a, &b)| {
        let count = (a.distance(b) / BAY_M).ceil().max(1.0) as usize;
        let at = move |k: usize| a.lerp(b, k as f64 / count as f64);
        (0..count).map(move |k| [at(k), at(k + 1)])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reach::TileDetail;
    use crate::test_support::{flat_source_at, flat_source_in};
    use timefly_core::deep_time::CalendarYear;
    use timefly_core::settlement::OrientedRect;

    /// Golden Gate Park's paddock, at the region's middle: a corner of four tiles.
    const PARK: [f64; 2] = [37.7697, -122.4985];

    fn laid(source: &SettlementSource, detail: TileDetail) -> Vec<Survey> {
        [(-1, -1), (0, -1), (-1, 0), (0, 0)]
            .map(|(ix, iz)| {
                let mut survey = Survey {
                    detail,
                    ..Default::default()
                };
                lay(source, SettlementTileKey { ix, iz }, &mut survey);
                survey
            })
            .into()
    }

    fn fence(surveys: &[Survey]) -> Vec<[Vec3; 2]> {
        let pieces = surveys
            .iter()
            .flat_map(|s| s.chunks.values().flat_map(|c| c.street.iter()));
        pieces
            .map(|p| match p {
                Piece::Fence { ends } => *ends,
                _ => panic!("only a fence stands here: {p:?}"),
            })
            .collect()
    }

    #[test]
    fn the_tiles_fences_close_round_the_paddock() {
        let bays = fence(&laid(
            &flat_source_at(PARK[0], PARK[1], 60.),
            TileDetail::Street,
        ));
        assert!((300..360).contains(&bays.len()), "{}", bays.len());
        for [a, b] in &bays {
            assert!(a.distance(*b) as f64 <= BAY_M + 0.01 && a.y == 60.);
            // Each bay runs on to the next one's post, in whichever tile that stands.
            let next = bays.iter().filter(|n| n[0].distance(*b) < 0.01).count();
            assert_eq!(next, 1);
        }
    }

    #[test]
    fn each_strip_of_grass_is_one_tiles() {
        let surveys = laid(&flat_source_at(PARK[0], PARK[1], 60.), TileDetail::Chunks);
        let strips: Vec<_> = surveys.iter().flat_map(|s| s.golf.iter()).collect();
        assert!(strips.len() > 10);
        for (i, s) in strips.iter().enumerate() {
            assert!(s.shape == Shape::Meadow && !strips[..i].contains(s));
        }
    }

    #[test]
    fn made_up_houses_and_trees_keep_off_the_meadow() {
        let yard = |x, z| OrientedRect {
            centre: [x, z],
            half: [2., 2.],
            yaw: 0.,
        };
        for survey in laid(
            &flat_source_in(PARK[0], PARK[1], 60., CalendarYear(1929)),
            TileDetail::Chunks,
        ) {
            assert!(survey.generated_only.overlaps(&yard(20., 10.)));
            assert!(!survey.generated_only.overlaps(&yard(20., 200.)));
            // The grass shows from any height, the fence only from near by.
            assert!(survey.chunks.is_empty());
        }
    }

    #[test]
    fn nothing_is_laid_before_the_paddock_or_far_from_it() {
        let before = flat_source_in(PARK[0], PARK[1], 60., CalendarYear(1857));
        let away = flat_source_at(PARK[0] + 0.1, PARK[1], 60.);
        for source in [before, away] {
            for survey in laid(&source, TileDetail::Street) {
                assert!(survey.generated_only.is_empty() && survey.golf.is_empty());
                assert!(survey.chunks.is_empty());
            }
        }
    }
}
