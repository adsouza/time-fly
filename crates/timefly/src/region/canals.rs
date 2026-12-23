//! The canals' courses (landmark plan Task 11): the separate ODbL database baked from
//! OpenStreetMap (`assets/landmarks/canals.tfc2`, data/README.md "Canal courses"), carried in the
//! binary as the estuary lines are, so a region's water can be graded from the first region on
//! ([`timefly_core::landmarks::canals::grade`]).

use bevy::prelude::*;
use timefly_core::landmarks::canals::{Courses, for_region};
use timefly_core::landmarks::channels::Channels;
use timefly_core::region::grid::RegionSpec;

use super::ActiveRegion;
use crate::application::view::Canals;

/// The shipped canal courses ([`timefly_core::landmarks::canals::shipped_courses`]).
pub fn courses() -> &'static Courses {
    timefly_core::landmarks::canals::shipped_courses()
}

/// Traces a new region's canals, for the nymph that dives into them.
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
        channels: Channels::new(&pieces),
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
}
