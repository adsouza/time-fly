use super::super::super::tests::{at, at_lod, occupied};
use super::*;

const THEATER: &str = "newyorkcity-apollo-theater";
const HALL: &str = "newyorkcity-apollo-theater-auditorium";

/// Every point drawn in `colour`.
fn painted(m: &Model, colour: Colour) -> Vec<Vec3> {
    let looks = m.looks().into_iter().filter(|(l, _)| l.colour == colour);
    looks
        .flat_map(|(_, mesh)| {
            let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            at.as_float3().unwrap().to_vec()
        })
        .map(Vec3::from)
        .collect()
}

#[test]
fn the_signs_went_up_in_1940() {
    let red = |year| painted(&at(THEATER, year), letters::RED_LETTER);
    assert!(red(1929).is_empty(), "no Apollo yet in 1929");
    let marks = red(1950);
    let top = marks.iter().map(|p| p.y).fold(0., f32::max);
    assert!((21. ..21.7).contains(&top), "{top}");
    // The shop front of today carries the name as well.
    assert!(marks.iter().all(|p| p.x < 1.));
    assert!(red(2026).iter().any(|p| p.x > 5.));
}

#[test]
fn a_fly_can_pass_under_the_marquee_and_not_through_it() {
    let m = at(THEATER, 1950);
    assert!(occupied(&m, -4., 5.2, 17.), "the marquee");
    assert!(!occupied(&m, -4., 2., 17.), "the pavement under it");
    assert!(!occupied(&m, 4., 5.2, 17.), "the air beside it");
    assert!(occupied(&m, -3.75, 16., 15.5), "the tall sign");
    assert!(!occupied(&m, -1.5, 16., 15.5), "the air beside the sign");
    assert!(!occupied(&at(THEATER, 1929), -4., 5.2, 17.));
}

#[test]
fn the_name_reads_from_both_ends_of_the_street() {
    for lod in [Lod::Full, Lod::Mid, Lod::Far] {
        let red = painted(&at_lod(THEATER, 1950, lod), letters::RED_LETTER);
        let high: Vec<_> = red.iter().filter(|p| p.y > 11.).collect();
        for side in [-1., 1.] {
            let here = high.iter().filter(|p| (p.x + 3.75) * side > 0.2);
            // An L's foot runs away from its stem, toward a reader's right.
            let foot = here.filter(|p| (14.6..15.).contains(&p.y));
            let reach = foot.map(|p| -side * (p.z - 15.55)).fold(-9., f32::max);
            assert!(reach > 0.45, "{lod:?} {side} {reach}");
        }
    }
}

#[test]
fn the_hall_stands_against_the_front() {
    use timefly_core::landmarks::table::shipped;
    let find = |id: &str| shipped().entries.iter().find(|e| e.id == id).unwrap();
    let (front, hall) = (find(THEATER), find(HALL));
    let m = at(HALL, 1950);
    let near = m.triangles().flatten().map(|p| p.z).fold(-99., f32::max);
    let far = at(THEATER, 1950);
    let far = far.triangles().flatten().map(|p| p.z).fold(99., f32::min);
    // From one middle to the other, along the way back from 125th Street.
    let north = (hall.anchor[0] - front.anchor[0]) * 111_050.;
    let east = (hall.anchor[1] - front.anchor[1]) * 111_320. * 40.81_f64.to_radians().cos();
    let back = (front.yaw_deg - 90.).to_radians();
    let apart = (north * back.cos() + east * back.sin()) as f32;
    let gap = apart + far - near;
    assert!(gap.abs() < 1., "{gap}");
}
