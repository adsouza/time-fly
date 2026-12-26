use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

const PHASES: [(&str, Age); 3] = [
    ("silver", Age::Silver),
    ("tin", Age::Tin),
    ("cooperatives", Age::Cooperatives),
];

fn at(phase: &str, lod: Lod) -> Model {
    super::super::build(ID, Some(phase), None, lod).expect("the mine")
}

/// In, through each slot from one way into it to the other, down the winze, and to the Tío.
fn tour(age: Age) -> Vec<Vec3> {
    let on = |x: f32, floor: f32| Vec3::new(x, floor + 2.4, -0.7);
    let mut way = vec![
        Vec3::new(3., 2.6, -0.7),
        Vec3::new(START_X, FLOOR_M + 2.4, -0.7),
        on(DOWN_X, LEVEL_M),
    ];
    let [first, second, low] = slots();
    let mut through = |[slot, a, b]: [Hall; 3]| {
        let c = 0.5 * (slot.lo.z + slot.hi.z);
        let floor = slot.lo.y;
        let [x, y] = [a, b].map(|h| 0.5 * (h.lo.x + h.hi.x));
        let within = |x: f32, up: f32| Vec3::new(x, floor + up, c);
        way.extend([
            on(x, floor),
            within(x, 2.4),
            within(0.5 * (x + y), 4.5),
            within(y, 2.4),
            on(y, floor),
        ]);
    };
    through(first);
    through(second);
    let mut rest = vec![on(WINZE_X, LEVEL_M), on(FOOT_X, LOW_M)];
    if age >= Age::Tin {
        let room = shrine();
        let x = 0.5 * (room.lo.x + room.hi.x);
        rest.splice(
            0..0,
            [
                on(x, LEVEL_M),
                Vec3::new(x, LEVEL_M + 2.4, room.lo.z + 5.),
                on(x, LEVEL_M),
            ],
        );
    }
    way.extend(rest);
    let [slot, a, _] = low;
    let x = 0.5 * (a.lo.x + a.hi.x);
    let c = 0.5 * (slot.lo.z + slot.hi.z);
    way.extend([on(x, LOW_M), Vec3::new(x, LOW_M + 2.4, c)]);
    way
}

#[test]
fn the_fly_goes_through_every_slot() {
    for (phase, age) in PHASES {
        let m = at(phase, Lod::Full);
        let rooms = Cavity(m.rooms.clone());
        for leg in tour(age).windows(2) {
            assert_eq!(blocked(&m, leg[0], leg[1]), None, "{phase} {leg:?}");
            for i in 0..=100 {
                let p = leg[0].lerp(leg[1], i as f32 / 100.);
                assert!(rooms.contains(p.as_dvec3()), "{phase} {p}");
            }
        }
    }
}

#[test]
fn the_rock_closes_round_the_veins() {
    for (phase, age) in PHASES {
        let m = at(phase, Lod::Full);
        let halls = mine(age).halls;
        closed(&m, &halls, |p| p.x < START_X);
        lamps_hang(&m, &halls);
        whole(&m, &[Vec3::new(85., LEVEL_M + 2.2, -0.8)]);
    }
}

#[test]
fn from_afar_only_the_yard_is_drawn() {
    for (phase, _) in PHASES {
        for lod in [Lod::Mid, Lod::Far] {
            let m = at(phase, lod);
            assert!(m.rooms.is_empty() && m.lamps.is_empty());
            assert!(m.triangles().flatten().all(|p| p.x < 62. && p.y > -9.));
        }
    }
}
