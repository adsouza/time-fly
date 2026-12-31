use super::*;
use crate::interiors::probe::{blocked, hits, open_sky, top_near};
use crate::models::Lod;

fn building(lod: Lod) -> Model {
    let mut s = Site::new(lod, Some("cross"), false);
    draw(&mut s).expect("a stage of the church");
    std::mem::take(&mut s.m)
}

#[test]
fn the_way_leads_from_the_square_to_the_pulpit_and_the_organ() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = building(lod);
        for d in DOORWAYS {
            let [out, hall] = [35., 21.].map(|z| v(AXIS + d, 3., z));
            assert_eq!(blocked(&m, out, hall), None, "{lod:?} {d}: the door");
            let nave = v(AXIS + d, 3., 17.8);
            assert_eq!(blocked(&m, hall, nave), None, "{lod:?} {d}: the hall");
        }
        let ways = [
            [v(AXIS, 3.4, 18.), v(AXIS, 4., 15.)],
            [v(AXIS, 4., 15.), v(AXIS, 8., 12.)],
            [v(AXIS, 8., 12.), v(AXIS, 8., -9.)],
            // Down before the pulpit, and up to the cross.
            [v(AXIS, 8., -4.), v(AXIS, 3.4, -4.5)],
            [v(AXIS, 8., -9.), v(AXIS, 10., -10.8)],
            // Over the loft's rail to the organ.
            [v(AXIS, 8., 12.), v(AXIS, 8.5, 20.)],
            // Between two columns into each gallery.
            [v(AXIS, 8., 3.), v(-7., 8., 3.)],
            [v(AXIS, 8., 3.), v(9.5, 8., 3.)],
            // And under the west one, over the pews.
            [v(AXIS, 3.6, 3.), v(-7., 3.6, 3.)],
        ];
        for [a, b] in ways {
            assert_eq!(blocked(&m, a, b), None, "{lod:?} {a} {b}");
        }
    }
}

#[test]
fn the_church_keeps_the_fly_in() {
    let m = building(Lod::Full);
    for from in [
        v(AXIS, 8., 3.),
        v(AXIS, 20., 5.),
        v(AXIS, 12., 20.),
        v(AXIS, 9., -10.9),
        v(-7.5, 9., 3.),
        v(9.5, 9., -2.),
        v(-7., 4., 14.),
        v(9.5, 3.5, 17.),
    ] {
        assert_eq!(open_sky(&m, from), None, "{from}");
        for i in 0..16 {
            for rise in [0., 0.7, 2.] {
                let way = point(radial(i, 16), rise).normalize();
                // The open doors are the one way out.
                if way.z > 0.9 && from.y < 6. {
                    continue;
                }
                let out = from + way * 60.;
                assert!(blocked(&m, from, out).is_some(), "{from} {way}");
            }
        }
    }
}

#[test]
fn the_spires_stand_where_the_photographs_have_them() {
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = building(lod);
        for (p, want) in [(TOWER, 53.6), (TURRET, 31.2), (CORNER, 30.6)] {
            let top = top_near(&m, p.x, p.y, 0.6);
            assert!((top - want).abs() < 0.1, "{lod:?} {p}: {top}");
            assert!(hits(&m.colliders, point(p, want - 6.), 0.1), "{lod:?} {p}");
        }
        // The nave's ridge, and open air to each side of it.
        assert!(hits(&m.colliders, v(AXIS, RIDGE - 0.3, 5.), 0.1), "{lod:?}");
        assert!(!hits(&m.colliders, v(-7., 18., 5.), 0.1), "{lod:?}");
        assert!(!hits(&m.colliders, v(9.5, 18., 5.), 0.1), "{lod:?}");
    }
}

#[test]
fn only_the_later_church_has_the_glass_cross() {
    let has = |phase| {
        let mut s = Site::new(Lod::Full, Some(phase), false);
        draw(&mut s).expect("a stage of the church");
        let m = std::mem::take(&mut s.m);
        m.looks().iter().any(|(l, _)| l.colour == [60, 120, 232])
    };
    assert!(has("cross") && !has("opened"));
}

#[test]
fn far_away_it_is_made_of_less() {
    let count = |lod| building(lod).triangles().count();
    let [full, mid, far] = [Lod::Full, Lod::Mid, Lod::Far].map(count);
    assert!(full <= 65_000, "{full}");
    assert!(mid < 35_000 && far < 5_000, "{mid} {far}");
}
