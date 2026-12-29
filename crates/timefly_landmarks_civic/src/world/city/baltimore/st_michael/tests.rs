use super::*;
use crate::interiors::probe::{blocked, hits, open_sky};
use crate::models::Lod;

fn building(lod: Lod) -> Model {
    let mut s = Site::new(lod, None, false);
    church(&mut s);
    s.0.m
}

#[test]
fn the_way_leads_from_the_porch_to_the_dome_and_the_altar() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = building(lod);
        let ways = [
            [v(0., 2.4, 20.), v(0., 2.4, 5.)],
            [v(0., 2.4, 5.), v(0., 6., 0.)],
            [v(0., 6., 0.), v(0., 21.5, 0.)],
            // Through the royal doors, and over the screen.
            [v(0., 2.4, 5.), v(0., 2.4, -7.)],
            [v(0., 8., 0.), v(0., 8., -10.)],
            // Between the pillars into the side bays.
            [v(0., 5., 0.), v(-10.5, 5., 0.)],
            [v(0., 5., 0.), v(10.5, 5., 0.)],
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
        v(0., 5., 0.),
        v(0., 18., 0.),
        v(3.5, 16., 1.),
        v(6., 11., 6.),
        v(-10., 8., 0.5),
        v(0., 9., -10.),
        v(1., 9., 9.),
        v(-6., 3., -6.),
    ] {
        assert_eq!(open_sky(&m, from), None, "{from}");
        // Nor can it fly out through what is drawn.
        for i in 0..16 {
            for rise in [0., 0.7, 2.] {
                let way = point(radial(i, 16), rise).normalize();
                let out = from + way * 40.;
                assert!(blocked(&m, from, out).is_some(), "{from} {way}");
            }
        }
    }
}

#[test]
fn five_gilt_domes_stand_on_their_towers() {
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let m = building(lod);
        for (x, z) in [
            (0., 0.),
            (0., TOWER),
            (0., -TOWER),
            (TOWER, 0.),
            (-TOWER, 0.),
        ] {
            let top = crate::interiors::probe::top_near(&m, x, z, 0.5);
            let want = if x == z { 37.6 } else { 29.9 };
            assert!((top - want).abs() < 0.3, "{lod:?} {x} {z}: {top}");
            assert!(
                hits(&m.colliders, v(x, want - 4., z), 0.1),
                "{lod:?} {x} {z}"
            );
        }
    }
}

#[test]
fn the_bell_hangs_over_an_open_arch() {
    let m = building(Lod::Full);
    let out = |r: f32, y: f32| point(Vec2::splat(BODY + r / 2f32.sqrt()), y);
    assert_eq!(blocked(&m, out(6., 3.), out(1., 3.)), None);
    assert!(hits(&m.colliders, out(SKIRT - BODY, 9.), 0.1));
}
