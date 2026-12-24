//! The canals' courses (landmark plan Task 11): the separate ODbL database baked from
//! OpenStreetMap (`assets/landmarks/canals.tfc2`, data/README.md "Canal courses"), carried in the
//! binary as the estuary lines are, so a region's water can be graded from the first region on
//! ([`timefly_core::landmarks::canals::grade`]).

use bevy::prelude::*;
use timefly_core::landmarks::canals::{Courses, for_region};
use timefly_core::landmarks::channels::Channels;
use timefly_core::landmarks::pools;
use timefly_core::region::grid::RegionSpec;

use super::ActiveRegion;
use crate::application::view::Canals;

/// The shipped canal courses ([`timefly_core::landmarks::canals::shipped_courses`]).
pub fn courses() -> &'static Courses {
    timefly_core::landmarks::canals::shipped_courses()
}

/// Traces a new region's canals and its parks' pools, for the nymph that dives into them.
pub(crate) fn trace_channels(
    region: Option<Res<ActiveRegion>>,
    mut canals: ResMut<Canals>,
    mut traced: Local<Option<RegionSpec>>,
) {
    let spec = region.map(|r| r.grid.spec);
    if *traced == spec {
        return;
    }
    let pieces = spec.map_or_else(Vec::new, |spec| for_region(courses(), &spec));
    *canals = Canals {
        channels: Channels::new(&pieces)
            .with_pools(spec.as_ref().map(pools::for_region).unwrap_or_default()),
        pieces,
    };
    *traced = spec;
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::landmarks::canals::table;

    #[test]
    fn every_reach_in_the_table_has_a_course() {
        let c = courses();
        for reach in table().reaches() {
            let course = c.get(&reach.id).unwrap_or_else(|| panic!("{}", reach.id));
            assert!(course.points.len() >= 2, "{}", reach.id);
        }
        assert_eq!(c.courses().len(), table().reaches().count());
    }

    /// Venice's Grand Canal runs its surveyed 4.3 km from the Bacino di San Marco round the
    /// Rialto, past the railway station to Santa Chiara.
    #[test]
    fn venices_grand_canal_follows_its_survey() {
        let course = courses()
            .get("venice-canal-grande")
            .expect("a baked course");
        let metres = |a: [f64; 2], b: [f64; 2]| {
            let east = a[0].to_radians().cos() * 111_320.0;
            ((b[1] - a[1]) * east).hypot((b[0] - a[0]) * 110_574.0)
        };
        let km: f64 = course
            .points
            .windows(2)
            .map(|w| metres(w[0], w[1]))
            .sum::<f64>()
            / 1e3;
        assert!((4.0..4.6).contains(&km), "{km} km");
        let (first, last) = (course.points[0], course.points[course.points.len() - 1]);
        assert!(metres(first, [45.4320, 12.3390]) < 400.0, "{first:?}");
        assert!(metres(last, [45.4420, 12.3155]) < 400.0, "{last:?}");
        // Under the Rialto bridge.
        assert!(
            course
                .points
                .iter()
                .any(|&p| metres(p, [45.4381, 12.3359]) < 80.0)
        );
    }

    /// The nymph swims out of a rio, whose water is painted, into the dug Grand Canal.
    #[test]
    fn the_nymph_swims_from_a_rio_into_the_grand_canal() {
        use crate::application::dive::Waters;
        use timefly_core::flight::dive::Water;

        let mut grid = crate::terrain::tests::scene::region(45.4372, 12.3320, 2026, |_, _| 1.25);
        timefly_core::landmarks::canals::grade(
            std::sync::Arc::make_mut(&mut grid),
            courses(),
            &timefly_core::terrain::drawn::sounding,
        );
        let pieces = for_region(courses(), &grid.spec);
        let canals = Canals {
            channels: Channels::new(&pieces),
            pieces: pieces.clone(),
        };
        let grand = pieces
            .iter()
            .find(|p| p.reach == "venice-canal-grande")
            .expect("the Grand Canal");
        let mut swum = 0;
        for rio in pieces.iter().filter(|p| p.reach != grand.reach) {
            let (first, last) = (rio.points[0], rio.points[rio.points.len() - 1]);
            for (end, next) in [
                (first, rio.points[1]),
                (last, rio.points[rio.points.len() - 2]),
            ] {
                // Straight from 20 m up the rio to the middle of the Grand Canal by its mouth.
                let middle = grand
                    .points
                    .windows(2)
                    .map(|w| {
                        let along = w[1] - w[0];
                        let t = (end - w[0]).dot(along) / along.length_squared();
                        w[0] + along * t.clamp(0.0, 1.0)
                    })
                    .min_by(|a, b| a.distance(end).total_cmp(&b.distance(end)))
                    .unwrap();
                if middle.distance(end) > 32.0 || end.distance(next) < 20.0 {
                    continue;
                }
                let waters = Waters::new(&grid, None, end).with_canals(Some(&canals));
                let from = end.move_towards(next, 20.0);
                let to_end = (0..20).map(|m| from.move_towards(end, f64::from(m)));
                let out = (0..middle.distance(end) as i32)
                    .map(|m| end.move_towards(middle, f64::from(m)));
                for p in to_end.chain(out) {
                    let deep = waters.column(p).is_some_and(|c| c.divable());
                    assert!(deep, "{}: {:?} at {p}", rio.reach, waters.column(p));
                    assert_eq!(waters.kind(p), Water::Canal, "{} at {p}", rio.reach);
                }
                swum += 1;
            }
        }
        assert!(swum > 10, "{swum} mouths");
    }
}
