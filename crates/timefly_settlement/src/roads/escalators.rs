//! Today's map draws an outdoor escalator as a footpath, often as a bridge. The path is left out
//! where the escalator itself stands, or its paving would lie over the steps.
use bevy_math::DVec2;
use timefly_core::{
    region::grid::RegionGrid,
    settlement::city::in_building_window,
    terrain::{LodSettings, drawn_ground_m},
    transport::{aerial::Footprint, escalator},
};

/// A mapped path this near an escalator's middle (m), and as straight along it, is the
/// escalator: a pair mapped nearly on one line stands up to this far off it. Stairs beside one
/// are farther.
const BESIDE_M: f64 = 1.1;
const ALONG: f64 = 0.97;
/// A piece of path left over shorter than this (m) is dropped.
const SCRAP_M: f64 = 1.5;
/// A footbridge comes down to the ground this near an escalator's end (m).
const LANDING_M: f64 = 8.;
/// Lamps and poles keep this far off an escalator (m).
const POLE_CLEAR_M: f64 = 0.5;

/// The region's flights of escalators on ground that climbs enough to carry them.
pub(crate) fn standing(grid: &RegionGrid, settings: &LodSettings) -> Vec<Footprint> {
    let mut flights = escalator::supports(&grid.spec, in_building_window);
    flights.retain(|f| {
        let half = f.axis.perp() * f.half.y;
        let [foot, top] = [-half, half]
            .map(|d| drawn_ground_m(grid, settings, f.centre.x + d.x, f.centre.y + d.y, 0));
        escalator::CLIMBS.contains(&((top - foot).abs() / (2. * f.half.y) as f32))
    });
    flights
}

/// What is left of a path from `a` to `b` beside the `flights`: all of it (`None`) where it runs
/// along none.
pub(super) fn path_beside(
    a: DVec2,
    b: DVec2,
    flights: &[Footprint],
) -> Option<Vec<(DVec2, DVec2)>> {
    let length = a.distance(b);
    let way = (b - a) / length;
    let mut cuts: Vec<[f64; 2]> = flights
        .iter()
        .filter_map(|f| {
            let off = f.centre - a;
            if way.perp_dot(off).abs() > BESIDE_M || way.dot(f.axis.perp()).abs() < ALONG {
                return None;
            }
            let middle = way.dot(off);
            let cut = [(middle - f.half.y).max(0.), (middle + f.half.y).min(length)];
            (cut[0] < cut[1]).then_some(cut)
        })
        .collect();
    if cuts.is_empty() {
        return None;
    }
    cuts.sort_unstable_by(|p, q| p[0].total_cmp(&q[0]));
    let mut left = Vec::new();
    let mut from = 0.;
    for [start, end] in cuts.into_iter().chain([[length; 2]]) {
        if start - from >= SCRAP_M {
            left.push((a + way * from, a + way * start));
        }
        from = f64::max(from, end);
    }
    Some(left)
}

/// What is left of a way's `segments` beside the `flights` ([`path_beside`]): all of them where
/// it is a street, not a `path` ([`super::Road::path`]).
pub(super) fn beside(
    path: u8,
    segments: Vec<(DVec2, DVec2)>,
    flights: &[Footprint],
) -> Vec<(DVec2, DVec2)> {
    if path == 0 || flights.is_empty() {
        return segments;
    }
    segments
        .into_iter()
        .flat_map(|(a, b)| path_beside(a, b, flights).unwrap_or_else(|| vec![(a, b)]))
        .collect()
}

/// Whether one of the `flights` stands at `p`, or so near that a pole there would be in the way.
pub(crate) fn under(p: DVec2, flights: &[Footprint]) -> bool {
    flights.iter().any(|f| {
        let off = p - f.centre;
        off.dot(f.axis).abs() < f.half.x + POLE_CLEAR_M
            && off.perp_dot(f.axis).abs() < f.half.y + POLE_CLEAR_M
    })
}

/// Whether people step on or off one of the `flights` by `p`.
pub(super) fn landing(p: DVec2, flights: &[Footprint]) -> bool {
    flights.iter().any(|f| {
        let half = f.axis.perp() * f.half.y;
        [-half, half]
            .iter()
            .any(|&d| (f.centre + d).distance_squared(p) < LANDING_M * LANDING_M)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flight(from: f64, to: f64, across: f64) -> Footprint {
        Footprint {
            centre: DVec2::new((from + to) / 2., across),
            axis: DVec2::Y,
            half: DVec2::new(0.8, (to - from) / 2.),
        }
    }

    #[test]
    fn a_path_is_cut_where_an_escalator_runs_along_it() {
        let (a, b) = (DVec2::ZERO, DVec2::X * 100.);
        let flights = [flight(60., 80., 0.9), flight(20., 50., 0.)];
        let left = path_beside(a, b, &flights).unwrap();
        let spans = |(p, q): (DVec2, DVec2)| [p.x, q.x];
        let left: Vec<_> = left.into_iter().map(spans).collect();
        assert_eq!(left, [[0., 20.], [50., 60.], [80., 100.]]);

        // Mapped a little longer than the flight, the whole path is the escalator.
        let left = path_beside(a, b, &[flight(1., 99.4, 0.)]).unwrap();
        assert!(left.is_empty());
    }

    #[test]
    fn poles_keep_off_an_escalator_and_stand_beside_it() {
        let flights = [flight(20., 50., 0.)];
        for (x, z, over) in [
            (30., 1., true),
            (30., -1.5, false),
            (50.4, 0., true),
            (52., 0., false),
        ] {
            assert_eq!(under(DVec2::new(x, z), &flights), over, "{x}, {z}");
        }
    }

    /// Signs, shops and trees ask different grounds of the same region: all know its escalators.
    #[test]
    fn every_ground_knows_the_escalators() {
        use crate::street_detail::Ground;
        let mut source = crate::test_support::flat_source_at(43.463, -3.808, 100.);
        source.escalators = [flight(20., 50., 0.)].into();
        for (x, over) in [(30., true), (60., false)] {
            let p = DVec2::new(x, 0.);
            let painted = crate::tiles::PaintedGround(&source);
            assert_eq!(painted.escalator_at(p), over);
            assert_eq!(
                crate::roads::grades::SourceGround(&source).escalator_at(p),
                over
            );
        }
    }

    #[test]
    fn stairs_beside_an_escalator_and_paths_across_it_stay() {
        let flights = [flight(20., 50., 0.)];
        let beside = path_beside(DVec2::new(0., 1.5), DVec2::new(100., 1.5), &flights);
        assert_eq!(beside, None);
        let across = path_beside(DVec2::new(30., -9.), DVec2::new(30., 9.), &flights);
        assert_eq!(across, None);
        let before = path_beside(DVec2::new(-9., 0.), DVec2::new(19., 0.), &flights);
        assert_eq!(before, None);
    }
}
