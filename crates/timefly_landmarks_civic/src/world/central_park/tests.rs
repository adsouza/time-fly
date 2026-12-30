use super::super::tests::{at, at_lod};
use super::*;
use crate::interiors::probe::blocked;

/// The first thing in the way from point to point, in a frame whose origin lies at `from`.
fn hit(m: &Model, from: [f32; 2], line: &[[f32; 3]]) -> Option<Vec3> {
    let at = |p: [f32; 3]| Vec3::new(p[0] + from[0], p[1], p[2] + from[1]);
    line.windows(2).find_map(|w| blocked(m, at(w[0]), at(w[1])))
}

#[test]
fn the_fly_goes_from_the_mall_through_bethesda_s_arcade_to_the_angel() {
    const ID: &str = "central-park-bethesda-terrace";
    for year in [1900, 1974, 1991, 2026] {
        for lod in [Lod::Full, Lod::Mid] {
            let m = at_lod(ID, year, lod);
            let way = [
                [-112., 9.5, 0.25],
                [-104., 8.6, 0.25],
                [-83., 2.6, 0.25],
                [-60., 2.6, 0.25],
                [-52., 2.6, 0.5],
                [-20., 2.6, 0.5],
                [-15., 6., 0.5],
            ];
            assert_eq!(hit(&m, bethesda::FOUNTAIN, &way), None, "{year} {lod:?}");
            for (from, to) in [
                // Down on the drive, on the steps, and at the angel.
                ([-75., 12., 0.], [-75., 5., 0.]),
                ([-50., 12., 18.], [-50., 2., 18.]),
                ([-3., 7., 0.], [3., 7., 0.]),
            ] {
                let blocked = hit(&m, bethesda::FOUNTAIN, &[from, to]);
                assert!(blocked.is_some(), "{year} {lod:?} {from:?}");
            }
        }
    }
    let falls = |year| {
        let m = at(ID, year);
        m.looks()
            .iter()
            .any(|(look, _)| look.finish == Finish::Falls)
    };
    assert!(falls(1900) && !falls(1974) && falls(1991));
}

#[test]
fn the_fly_goes_under_the_bridges_and_through_the_clock() {
    for (id, year, under) in [
        ("central-park-bow-bridge", 2026, 3.4),
        ("central-park-bow-bridge", 1929, 3.4),
        ("central-park-gapstow-bridge", 1880, 3.),
        ("central-park-gapstow-bridge", 2026, 3.),
    ] {
        let m = at(id, year);
        let way = [[0., under, -14.], [0., under, 14.]];
        assert_eq!(hit(&m, [0.; 2], &way), None, "{id} {year}");
        let down = [[0., 12., 0.], [0., under, 0.]];
        assert!(hit(&m, [0.; 2], &down).is_some(), "{id} {year}");
    }
    let through = [[46., 2., 36.], [58., 2., 36.]];
    let down = [[52., 14., 36.], [52., 6., 36.]];
    for (year, clock) in [(1950, false), (1974, true), (2026, true)] {
        let m = at("central-park-zoo", year);
        assert_eq!(hit(&m, [0.; 2], &through), None, "{year}");
        assert_eq!(hit(&m, [0.; 2], &down).is_some(), clock, "{year}");
    }
}

#[test]
fn stalls_line_the_mall_today_and_the_fly_goes_up_between_them() {
    const ID: &str = "central-park-the-mall";
    let along = |z: f32| [[317. - 460., 1.2, z], [317. - 236., 1.2, z]];
    for lod in [Lod::Full, Lod::Mid] {
        let [before, now] = [1991, 2026].map(|year| at_lod(ID, year, lod));
        for z in [-4.8, 3.9] {
            assert!(hit(&now, [0.; 2], &along(z)).is_some(), "{lod:?} {z}");
            assert_eq!(hit(&before, [0.; 2], &along(z)), None, "{lod:?} {z}");
        }
        assert_eq!(hit(&now, [0.; 2], &along(-0.45)), None, "{lod:?}");
    }
}
