use super::*;
use crate::interiors::probe::{blocked, hits, open_sky};

fn building(lod: Lod) -> Model {
    let mut s = Site::new(lod, None, false);
    observatory(&mut s);
    s.0.m
}

/// The middle of the western computing room's door, and how high the fly goes.
const WAY: f32 = -2.25;
const FLY: f32 = FLOOR + 1.5;

#[test]
fn the_way_leads_from_the_steps_to_the_engine() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = building(lod);
        let way = [
            v(0., FLY, 14.),
            v(0., FLY, 3.4),
            v(WAY - 0.6, FLY, 2.4),
            v(WAY - 0.6, FLY, -3.),
            v(WAY, FLY, -4.5),
            v(WAY, FLY, -17.),
            rooms::ENGINE.at + v(0., 0.7, 1.2),
        ];
        for leg in way.windows(2) {
            assert_eq!(blocked(&m, leg[0], leg[1]), None, "{lod:?} {leg:?}");
        }
        // And round the pier to both instruments, and to the other computing room.
        for side in [-1., 1.] {
            let way = [
                v(0., FLY, 3.4),
                v(side * 2.9, FLY, 2.4),
                v(side * 2.9, FLY, 0.),
            ];
            let on = [way[2], v(side * 6.2, FLY, 0.), v(side * 6.2, FLY, 2.8)];
            for leg in way.windows(2).chain(on.windows(2)) {
                assert_eq!(blocked(&m, leg[0], leg[1]), None, "{lod:?} {leg:?}");
            }
        }
        let east = [
            v(WAY, FLY + 0.6, -13.5),
            v(-WAY, FLY + 0.6, -13.5),
            v(-WAY, FLY + 0.6, -17.),
        ];
        for leg in east.windows(2) {
            assert_eq!(blocked(&m, leg[0], leg[1]), None, "{lod:?} {leg:?}");
        }
    }
}

#[test]
fn the_rooms_keep_the_fly_in() {
    let m = building(Lod::Full);
    for from in [
        v(3., 4., 3.),
        v(WAY, 4., -6.),
        v(-1., 5., -11.),
        v(WAY, 4., -17.),
        v(2., 4., -21.),
        v(7., 5., 2.5),
        v(-7., 5., -2.5),
        v(WING_X + 1., 5., 4.4),
    ] {
        assert_eq!(open_sky(&m, from), None, "{from}");
    }
    let engine = rooms::ENGINE.at;
    for p in [
        v(0., 4., 0.),
        engine + Vec3::Y * 0.3,
        engine - Vec3::Y * 0.3,
        v(WING_X, FLOOR + 2.1, 0.),
        v(0., 12., 0.),
        v(0., 9., 6.),
    ] {
        assert!(hits(&m.colliders, p, 0.1), "{p}");
    }
}

#[test]
fn the_engine_works_on_its_table_in_the_lamplight() {
    let m = building(Lod::Full);
    assert_eq!(m.engines, [rooms::ENGINE]);
    let at = rooms::ENGINE.at;
    let lit = m.lamps.iter().filter(|l| {
        let d = (at - l.room.centre).abs();
        d.cmple(l.room.half).all() && l.at.distance(at) < 4.
    });
    assert_eq!(lit.count(), 2);
}

#[test]
fn it_is_as_high_from_afar_and_solid() {
    let top = |m: &Model| m.triangles().flatten().fold(0_f32, |y, p| y.max(p.y));
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        assert!((top(&building(lod)) - fronts::TOP).abs() < 0.01, "{lod:?}");
    }
    let m = building(Lod::Far);
    assert!(m.lamps.is_empty() && m.doors.is_empty() && m.engines.is_empty());
    assert!(hits(&m.colliders, v(2., 4., -18.), 0.1));
}
