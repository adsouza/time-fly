//! Central Park's sights lay their own paths: the map's ways are left out where one stands, or they
//! would lie over its paving and make a second bridge beside Bow Bridge.
use bevy_math::DVec2;
use timefly_core::{
    landmarks::{Area, park_trees::CENTRAL_PARK_SIGHTS},
    works::Works,
};

/// The Mall, whose own ground takes in its elms, paves only its walk (m across).
const WALK: (&str, f64) = ("central-park-the-mall", 14.);

/// The ground on which the region's sights have paths of their own.
pub(crate) fn paved(works: &Works) -> Vec<Area> {
    let sights = works
        .landmarks()
        .filter(|l| l.entry.group == CENTRAL_PARK_SIGHTS);
    sights
        .map(|l| {
            let footprint = &l.entry.footprint;
            // The bridges level no more than a metre of the bed under them.
            let level = footprint.cleared();
            let [long, wide] = if level[0] > 2. { level } else { footprint.rect };
            let wide = if l.entry.id == WALK.0 { WALK.1 } else { wide };
            Area {
                centre: l.centre,
                axis: l.axis,
                half: 0.5 * DVec2::new(long, wide),
            }
        })
        .collect()
}

/// The part of the way from `a` to `b` inside `area`, as shares of it.
fn inside(a: DVec2, b: DVec2, area: &Area) -> Option<[f64; 2]> {
    let [p, q] = [a, b].map(|p| {
        let d = p - area.centre;
        DVec2::new(d.dot(area.axis), d.dot(area.axis.perp()))
    });
    let mut cut = [0., 1.];
    for (from, to, half) in [(p.x, q.x, area.half.x), (p.y, q.y, area.half.y)] {
        let run = to - from;
        if run.abs() < 1e-9 {
            if from.abs() >= half {
                return None;
            }
            continue;
        }
        let ends = [(-half - from) / run, (half - from) / run];
        cut[0] = f64::max(cut[0], ends[0].min(ends[1]));
        cut[1] = f64::min(cut[1], ends[0].max(ends[1]));
    }
    (cut[0] < cut[1]).then_some(cut)
}

/// What is left of a way's `segments` outside the `paved` ground. The park's drives go too: the map
/// has some of its walks as streets.
pub(super) fn outside(segments: Vec<(DVec2, DVec2)>, paved: &[Area]) -> Vec<(DVec2, DVec2)> {
    paved.iter().fold(segments, |segments, area| {
        let left = |(a, b): (DVec2, DVec2)| {
            let ends = match inside(a, b, area) {
                Some([from, to]) => [
                    (from > 0.).then_some((0., from)),
                    (to < 1.).then_some((to, 1.)),
                ],
                None => [Some((0., 1.)), None],
            };
            let part = move |(from, to)| (a.lerp(b, from), a.lerp(b, to));
            ends.into_iter().flatten().map(part)
        };
        segments.into_iter().flat_map(left).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_stops_at_a_sights_ground_and_goes_on_behind_it() {
        let area = Area {
            centre: DVec2::new(10., 0.),
            axis: DVec2::Y,
            half: DVec2::new(3., 2.),
        };
        let line = |a: [f64; 2], b: [f64; 2]| vec![(DVec2::from(a), DVec2::from(b))];
        let through = outside(line([0., 0.], [20., 0.]), &[area]);
        let want = [line([0., 0.], [8., 0.]), line([12., 0.], [20., 0.])].concat();
        assert_eq!(through.len(), 2);
        for ((a, b), (c, d)) in through.into_iter().zip(want) {
            assert!(a.distance(c) < 1e-9 && b.distance(d) < 1e-9);
        }
        assert!(outside(line([9., 1.], [11., -1.]), &[area]).is_empty());
        let past = line([0., 4.], [20., 4.]);
        assert_eq!(outside(past.clone(), &[area]), past);
    }
}
