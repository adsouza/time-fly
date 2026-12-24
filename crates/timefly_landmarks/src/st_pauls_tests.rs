use timefly_core::landmarks::params::sites::SiteYear;

use timefly_core::deep_time::CalendarYear;

use super::*;
use crate::domes::{Site, surveyed_parts};
use crate::interiors::probe::{blocked, hits, volume};

fn at(year: i32, lod: Lod) -> Model {
    let st = SiteYear {
        site: "st-pauls".into(),
        year: CalendarYear(year),
    };
    surveyed_parts(&st, lod).expect("St Paul's")
}

/// The flight through `points` in turn, or the first point it is blocked at.
fn flight(m: &Model, points: &[Vec3]) -> Option<Vec3> {
    points.windows(2).find_map(|w| blocked(m, w[0], w[1]))
}

fn p(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

#[test]
fn the_fly_enters_by_the_west_door_and_the_porches_and_rises_into_the_dome() {
    let (cx, az) = (CROSS_X, AXIS_Z);
    for year in [1708, 1800, 1964] {
        for lod in [Lod::Full, Lod::Mid] {
            let m = at(year, lod);
            let west = [
                p(-97.0, 3.5, az),
                p(-70.0, 3.5, az),
                p(-30.0, 10.0, az),
                p(cx, 10.0, az),
                p(cx, 62.0, az),
            ];
            assert_eq!(flight(&m, &west), None, "west door, {year} {lod:?}");
            let north = [p(cx + 0.1, 5.0, 49.0), p(cx + 0.1, 5.0, az)];
            assert_eq!(flight(&m, &north), None, "north porch, {year} {lod:?}");
            let south = [p(cx - 0.2, 5.0, -41.0), p(cx - 0.2, 5.0, az)];
            assert_eq!(flight(&m, &south), None, "south porch, {year} {lod:?}");
            // Under the nave's vault, round the Whispering Gallery, and down an aisle.
            let high = [
                p(-60.0, 26.0, az),
                p(-20.0, 26.0, az),
                p(cx, 40.0, az + 14.0),
            ];
            assert_eq!(flight(&m, &high), None, "under the vault, {year} {lod:?}");
            let aisle = [p(-70.0, 6.0, az + 13.0), p(-26.0, 6.0, az + 13.0)];
            assert_eq!(flight(&m, &aisle), None, "nave aisle, {year} {lod:?}");
            let corner = [p(cx, 8.0, az), p(cx - 11.0, 8.0, az + 11.0)];
            assert_eq!(flight(&m, &corner), None, "diagonal arch, {year} {lod:?}");
            // Into the choir: through the organ screen's door while it stands.
            let choir = [p(cx, 3.0, az), p(46.0, 3.0, az), p(46.0, 20.0, az)];
            assert_eq!(flight(&m, &choir), None, "choir, {year} {lod:?}");
        }
    }
}

#[test]
fn the_shells_stay_solid() {
    let (cx, az) = (CROSS_X, AXIS_Z);
    for year in [1708, 1964] {
        let m = at(year, Lod::Full);
        assert!(volume(&m) > 0.0, "{year}");
        for (what, q) in [
            ("drum over the north arch", p(cx, 29.0, az + 16.4)),
            ("inner dome's crown", p(cx, 64.95, az)),
            ("inner dome's haunch", p(cx + 10.0, 61.9, az)),
            ("nave vault's crown", p(-50.0, 29.2, az)),
            ("nave's north wall", p(-50.0, 10.0, az + 18.2)),
            ("west wall beside the door", p(-82.9, 6.0, az + 6.0)),
            ("north end wall", p(cx + 6.0, 5.0, 41.0)),
            ("arcade pier", p(-81.9 + 1.8, 6.0, az + 7.5)),
            ("upper drum", p(cx + 17.5, 45.0, az)),
            ("roof over the aisles", p(-50.0, 30.6, az + 15.0)),
        ] {
            assert!(hits(&m.colliders, q, 0.1), "{what}, {year}");
        }
    }
    // Far off the cathedral keeps its solid surveyed body.
    let far = at(1964, Lod::Far);
    assert!(hits(&far.colliders, p(cx, 10.0, az), 0.1));
}

#[test]
fn the_organ_screen_stands_until_the_organ_is_split() {
    let az = AXIS_Z;
    let screen = p(11.0, 8.0, az);
    assert!(hits(&at(1800, Lod::Full).colliders, screen, 0.1));
    assert!(!hits(&at(1964, Lod::Full).colliders, screen, 0.1));
}

#[test]
fn the_replaced_parts_all_stand_with_the_dome() {
    let site = Site::named("st-pauls").unwrap();
    for i in REPLACED {
        assert!(site.parts[i].stands(CalendarYear(1708)), "part {i}");
    }
    // No surveyed part the hollow body keeps reaches into the nave, the crossing or the choir.
    for (i, part) in site.parts.iter().enumerate() {
        if replaces(i) || !part.stands(CalendarYear(1708)) {
            continue;
        }
        let inside = part.outline().iter().any(|q| {
            (q.y - AXIS_Z).abs() < NAVE_HALF && (WEST_IN..EAST[0]).contains(&q.x)
                || (q.x - CROSS_X).abs() < NAVE_HALF && (SOUTH[0]..NORTH[0]).contains(&q.y)
        });
        assert!(!inside || part.base_m >= SCREEN_M, "part {i}");
    }
}
