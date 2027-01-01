//! A settlement tile's golf courses ([`timefly_core::settlement::city::golf`]): the strokes it
//! paints on the ground, the ground they keep clear, and a flag on each green.
//!
//! Trees and crops keep off the mown ground and the hazards; made-up houses and roads keep off
//! the rough beside them too. A wood between two fairways stays, as does every surveyed house and
//! road.

use std::sync::Arc;
use timefly_core::deep_time::YearCe;

use crate::prelude::*;
use timefly_core::settlement::city::golf::{Course, Shape, Stroke};
use timefly_core::settlement::sites::drawn_water;
use timefly_core::terrain::drawn_ground_m;

use crate::reach::SITE_REACH_M;
use crate::survey_types::Piece;
use crate::survey_types::Survey;
use crate::tile_types::{SettlementSource, SettlementTileKey};

/// How far (m) past a course's mown ground and hazards trees and crops keep off.
pub const PLANTS_CLEAR_M: f64 = 7.0;
/// How far (m) past its fairways, greens and tees made-up houses and roads keep off.
pub const HOUSES_CLEAR_M: f64 = 25.0;
/// Two flags stand at least this far (m) apart: a wide green is several strokes.
const FLAG_APART_M: f64 = 30.0;
/// Greens had no flags before the clubs of the mid 19th century marked their holes so.
const FLAGS_FROM_CE: YearCe = YearCe(1850.0);

/// Lays the `courses` that stand at the region's date into the tile `key`: its own strokes for the
/// paint, and the ground every stroke in reach keeps clear.
pub fn lay(
    source: &SettlementSource,
    key: SettlementTileKey,
    survey: &mut Survey,
    courses: &[Course],
) {
    let year = source.grid.spec.snapshot.date();
    let basis = source.grid.spec.frame().basis();
    let tile = key.rect();
    let near = DVec2::from(tile.min_m) - SITE_REACH_M;
    let far = DVec2::from(tile.min_m) + tile.size_m + SITE_REACH_M;
    let mut own = Vec::new();
    for course in courses.iter().filter(|c| c.stands(year)) {
        for stroke in course.place(&basis) {
            let (lo, hi) = stroke.bounds(HOUSES_CLEAR_M);
            if hi.cmplt(near).any() || lo.cmpgt(far).any() || taken(source, &stroke) {
                continue;
            }
            reserve(survey, &stroke);
            let middle = stroke.middle();
            if tile.contains(middle.x, middle.y) {
                own.push(stroke);
            }
        }
    }
    if survey.detail.street() && year >= FLAGS_FROM_CE {
        for at in holes(&own) {
            let y = drawn_ground_m(&source.grid, &source.settings, at.x, at.y, 0);
            survey.lay_street_piece(Piece::Flag {
                at: Vec3::new(at.x as f32, y, at.y as f32),
            });
        }
    }
    if !own.is_empty() {
        Arc::make_mut(&mut survey.golf).extend(own);
    }
}

/// Whether a landmark, an airfield or the drawn water has the stroke's place.
fn taken(source: &SettlementSource, stroke: &Stroke) -> bool {
    let at = stroke.middle();
    source.works.reserved(at.x, at.y) || drawn_water(&source.grid, at.x, at.y).is_some()
}

fn reserve(survey: &mut Survey, stroke: &Stroke) {
    let keep = |ground: &mut Arc<timefly_core::settlement::city::SurveyGround>, past: f64| {
        let [a, b, c, d] = stroke.quad(past);
        let ground = Arc::make_mut(ground);
        ground.insert([a, b, c]);
        ground.insert([a, c, d]);
    };
    keep(&mut survey.generated_only, PLANTS_CLEAR_M);
    if stroke.shape.rough_m() > 0.0 {
        keep(&mut survey.planted_only, HOUSES_CLEAR_M);
    }
}

/// Where the flags of these strokes' greens stand: a little off each green's middle, one to a
/// green.
fn holes(strokes: &[Stroke]) -> Vec<DVec2> {
    let mut out: Vec<DVec2> = Vec::new();
    for s in strokes.iter().filter(|s| s.shape == Shape::Green) {
        let at = s.middle() + (s.b - s.a) * 0.15;
        if out.iter().all(|p| p.distance(at) >= FLAG_APART_M) {
            out.push(at);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reach::TileDetail;
    use crate::test_support::{flat_source_at, flat_source_in};
    use timefly_core::deep_time::CalendarYear;
    use timefly_core::settlement::OrientedRect;
    use timefly_core::settlement::city::golf::decode_frame;

    const KEY: SettlementTileKey = SettlementTileKey { ix: 0, iz: 0 };

    /// A course at the region's middle, open from `year` (0 for undated), with `strokes`: shape,
    /// east and north of the middle (m) to east and north, and half width.
    fn course(year: i16, strokes: &[(u8, [f64; 4], u8)]) -> Vec<Course> {
        let mut raw = b"GC1".to_vec();
        raw.extend(1u32.to_le_bytes());
        raw.extend((strokes.len() as u32).to_le_bytes());
        raw.extend([0; 8]);
        raw.extend(year.to_le_bytes());
        raw.extend([0, 0, 2, 0]);
        raw.extend((strokes.len() as u16).to_le_bytes());
        raw.extend(strokes.iter().map(|s| s.0));
        for column in [
            |[e, _, _, _]: [f64; 4]| e,
            |[_, n, _, _]: [f64; 4]| n,
            |[e, _, f, _]: [f64; 4]| f - e,
            |[_, n, _, m]: [f64; 4]| m - n,
        ] {
            raw.extend(
                strokes
                    .iter()
                    .flat_map(|s| ((column(s.1) * 4.0) as i16).to_le_bytes()),
            );
        }
        for _ in 0..2 {
            raw.extend(strokes.iter().map(|s| s.2 * 2));
        }
        decode_frame(&raw).unwrap()
    }

    /// A hole running east 1 km south of the middle, in the tile south-east of it.
    fn hole(year: i16) -> Vec<Course> {
        course(
            year,
            &[
                (2, [300., -1_000., 310., -1_000.], 5),
                (0, [400., -1_000., 650., -1_000.], 15),
                (1, [700., -1_000., 706., -1_000.], 11),
                (1, [712., -1_000., 716., -1_000.], 9),
                (3, [700., -975., 703., -975.], 4),
            ],
        )
    }

    fn laid(source: &SettlementSource, key: SettlementTileKey, courses: &[Course]) -> Survey {
        let mut survey = Survey {
            detail: TileDetail::Street,
            ..Default::default()
        };
        lay(source, key, &mut survey, courses);
        survey
    }

    fn at(x: f64, z: f64) -> OrientedRect {
        OrientedRect {
            centre: [x, z],
            half: [2., 2.],
            yaw: 0.,
        }
    }

    #[test]
    fn a_tile_paints_its_own_strokes_and_keeps_every_near_one_clear() {
        let source = flat_source_at(0., 0., 30.);
        let own = laid(&source, KEY, &hole(1990));
        assert_eq!(own.golf.len(), 5);
        // Trees stand off the fairway, houses off its rough too, and a wood beyond both stays.
        assert!(own.generated_only.overlaps(&at(500., 1_000.)));
        assert!(!own.generated_only.overlaps(&at(500., 1_030.)));
        assert!(own.planted_only.overlaps(&at(500., 1_030.)));
        assert!(!own.planted_only.overlaps(&at(500., 1_060.)));
        // The tile to the west lays none of it, but its houses keep off.
        let west = laid(&source, SettlementTileKey { ix: -1, iz: 0 }, &hole(1990));
        assert!(west.golf.is_empty());
        assert!(west.generated_only.overlaps(&at(500., 1_000.)));
        let far = laid(&source, SettlementTileKey { ix: -2, iz: 0 }, &hole(1990));
        assert!(far.golf.is_empty() && far.generated_only.is_empty());
    }

    #[test]
    fn a_course_is_laid_only_once_it_has_opened() {
        let then = flat_source_in(0., 0., 30., CalendarYear(1974));
        assert!(laid(&then, KEY, &hole(1990)).golf.is_empty());
        assert_eq!(laid(&then, KEY, &hole(1970)).golf.len(), 5);
        // Undated, in a country whose courses are young.
        assert!(laid(&then, KEY, &hole(0)).golf.is_empty());
        assert_eq!(
            laid(&flat_source_at(0., 0., 30.), KEY, &hole(0)).golf.len(),
            5
        );
    }

    #[test]
    fn no_course_lies_on_open_water() {
        let sea = flat_source_at(0., 0., -20.);
        let survey = laid(&sea, KEY, &hole(1990));
        assert!(survey.golf.is_empty() && survey.generated_only.is_empty());
    }

    #[test]
    fn each_green_has_one_flag_near_the_eye() {
        let source = flat_source_at(0., 0., 30.);
        let flags = |survey: &Survey| -> Vec<Vec3> {
            let pieces = survey.chunks.values().flat_map(|c| c.street.iter());
            pieces.map(Piece::anchor).collect()
        };
        // The last two greens are two strokes of one.
        let near = flags(&laid(&source, KEY, &hole(1990)));
        assert_eq!(near.len(), 1);
        assert!(
            (near[0] - Vec3::new(704., 30., 1_000.)).length() < 3.,
            "{near:?}"
        );
        let mut survey = Survey {
            detail: TileDetail::Chunks,
            ..Default::default()
        };
        lay(&source, KEY, &mut survey, &hole(1990));
        assert!(flags(&survey).is_empty());
        let old = flat_source_in(0., 0., 30., CalendarYear(1600));
        let survey = laid(&old, KEY, &hole(1552));
        assert!(flags(&survey).is_empty() && !survey.golf.is_empty());
    }
}
