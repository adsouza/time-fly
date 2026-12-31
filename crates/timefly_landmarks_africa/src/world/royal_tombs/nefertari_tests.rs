use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

const PHASES: [&str; 3] = ["new", "found", "shown"];

fn at(phase: &str, lod: Lod) -> Model {
    super::super::super::build(ID, Some(phase), None, lod).expect("the tomb")
}

/// Down the steps, through the side room and back, and down to the hall and each of its rooms.
fn tour() -> Vec<Vec3> {
    let up = |x: f32, z: f32| Vec3::new(x, UPPER_M + 1.55, z);
    let low = |x: f32, z: f32| Vec3::new(x, LOWER_M + 1.4, z);
    vec![
        Vec3::new(3., 2.0, 0.),
        Vec3::new(START_X + 0.4, FLOOR_M + 1.5, 0.),
        Vec3::new(11.3, FLOOR_M + 1.5, 0.),
        up(19.3, 0.),
        up(23.05, 0.),
        up(23.05, 7.),
        up(21.2, 8.3),
        up(23.05, 7.),
        up(23.05, 1.3),
        up(26.3, 1.3),
        low(33.8, 1.25),
        low(36.5, 1.25),
        low(36.5, -5.4),
        low(36.5, 8.),
        low(36.5, 4.6),
        low(44.2, 4.3),
        low(44.2, 1.25),
        low(47.5, 1.25),
        low(44.2, 1.25),
        low(43.4, -1.8),
        low(40., -1.8),
        low(40., 1.25),
    ]
}

#[test]
fn the_fly_goes_through_every_room_of_nefertaris_tomb() {
    for phase in PHASES {
        let m = at(phase, Lod::Full);
        let rooms = Cavity(m.rooms.clone());
        for leg in tour().windows(2) {
            assert_eq!(blocked(&m, leg[0], leg[1]), None, "{phase} {leg:?}");
            for i in 0..=100 {
                let p = leg[0].lerp(leg[1], i as f32 / 100.);
                assert!(rooms.contains(p.as_dvec3()), "{p}");
            }
        }
    }
}

#[test]
fn the_rock_closes_round_nefertaris_tomb() {
    for phase in PHASES {
        let m = at(phase, Lod::Full);
        let halls = mine().halls;
        lamps_hang(&m, &halls);
        closed(&m, &halls, |p| p.x < START_X);
        // From the stairs the door still lets a look out.
        let from: Vec<Vec3> = tour().into_iter().skip(4).collect();
        whole(&m, &from);
    }
}

/// Every picture lies on a wall that is there, and looks into the room.
#[test]
fn nefertaris_paintings_lie_on_her_walls() {
    let m = at("new", Lod::Full);
    let halls = mine().halls;
    let room = |p: Vec3| {
        halls.iter().any(|h| {
            let up = p.y - h.floor(p.x);
            (h.lo.x..=h.hi.x).contains(&p.x)
                && (h.lo.z..=h.hi.z).contains(&p.z)
                && (0. ..=h.hi.y - h.lo.y).contains(&up)
        })
    };
    let mut names = std::collections::BTreeSet::new();
    for one in &m.paintings {
        names.insert(one.picture);
        for t in &one.triangles {
            let c = t.map(|k| &one.corners[k as usize]);
            let mid = (c[0].at + c[1].at + c[2].at) / 3.;
            let before = mid + 0.05 * c[0].out;
            let niche = one.picture == "nefertari-jars";
            assert!(niche || room(before), "{} {mid}", one.picture);
            let pillar = one.picture == "nefertari-pillars" || one.picture == "nefertari-bench";
            let behind = mid - 0.1 * c[0].out;
            assert!(niche || pillar || !room(behind), "{} {mid}", one.picture);
        }
    }
    assert_eq!(names.len(), 34);
}

#[test]
fn from_afar_only_the_way_into_nefertaris_tomb_is_drawn() {
    for phase in PHASES {
        for lod in [Lod::Mid, Lod::Far] {
            let m = at(phase, lod);
            assert!(m.rooms.is_empty() && m.lamps.is_empty() && m.paintings.is_empty());
            assert!(m.triangles().flatten().all(|p| p.x < 19. && p.y > -1.5));
        }
    }
}
