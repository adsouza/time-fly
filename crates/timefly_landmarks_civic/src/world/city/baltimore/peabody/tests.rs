use super::*;
use crate::interiors::probe::{blocked, hits, open_sky};
use crate::models::Lod;

fn building(phase: &str, lod: Lod) -> Model {
    let mut s = Site::new(lod, Some(phase), false);
    institute(&mut s).unwrap();
    s.0.m
}

/// A point in the stack room, from the middle of its well.
fn well(x: f32, y: f32, z: f32) -> Vec3 {
    v(STACKS.x + x, y, STACKS.y + z)
}

#[test]
fn the_way_leads_from_the_porch_to_the_galleries() {
    for lod in [Lod::Full, Lod::Mid] {
        let m = building("library", lod);
        let desk = v(STACKS.x, 3., 17.6);
        let way = [
            v(0., 2.6, 34.),
            v(0., 2.6, 17.6),
            desk,
            well(0., 3., 10.),
            well(0., 18., 0.),
        ];
        for leg in way.windows(2) {
            assert_eq!(blocked(&m, leg[0], leg[1]), None, "{lod:?} {leg:?}");
        }
        // Over each railing into an alcove, on both sides and at both ends.
        for floor in [4.7, 7.2, 9.7, 12.2, 14.7] {
            let y = floor + 1.5;
            for side in [-1., 1.] {
                let alcove = [well(0., y, 1.2), well(side * 11., y, 1.2)];
                assert_eq!(blocked(&m, alcove[0], alcove[1]), None, "{lod:?} {floor}");
                let end = [well(0., y, 0.), well(0., y, side * 13.5)];
                assert_eq!(blocked(&m, end[0], end[1]), None, "{lod:?} {floor}");
            }
        }
    }
}

#[test]
fn the_rooms_keep_the_fly_in() {
    let m = building("library", Lod::Full);
    let rooms = [
        v(0., 4., 17.),
        v(-15., 5., 17.),
        well(0., 5., 0.),
        well(0., 16., -9.),
        well(0., 18.5, 9.),
        well(9., 16., 1.2),
        well(-9., 6., 13.),
    ];
    for from in rooms {
        assert_eq!(open_sky(&m, from), None, "{from}");
    }
    assert!(hits(&m.colliders, well(0., 19.8, 0.), 0.1));
}

#[test]
fn the_shelves_and_the_bust_stand_in_the_way() {
    let m = building("library", Lod::Full);
    for p in [
        well(9., 3., 0.),
        well(9., 13., 2.35),
        well(5.6, 11., 2.35),
        well(2.3, FLOOR + 0.73, 0.),
        v(0., 3., SCREEN + WALL + 0.9),
    ] {
        assert!(hits(&m.colliders, p, 0.1), "{p}");
    }
}

#[test]
fn the_library_joins_the_first_hall() {
    let hall = building("hall", Lod::Full);
    let left = hall
        .triangles()
        .flatten()
        .fold(f32::INFINITY, |low, p| low.min(p.x));
    assert!(left > PARTY - 2., "{left}");
    assert!(hall.doors.is_empty() && hall.lamps.is_empty());
    let whole = building("library", Lod::Full);
    let left = whole
        .triangles()
        .flatten()
        .fold(f32::INFINITY, |low, p| low.min(p.x));
    assert!(left < -HALF);
    // The hall stays shut, on both its fronts.
    for p in [v(15.5, 3., 18.), v(20., 8., 0.), v(27.2, 4., -10.)] {
        assert!(hits(&whole.colliders, p, 0.1), "{p}");
    }
}

#[test]
fn the_far_view_is_solid() {
    let m = building("library", Lod::Far);
    assert!(m.lamps.is_empty() && m.doors.is_empty());
    assert!(hits(&m.colliders, well(0., 10., 0.), 0.1));
}
