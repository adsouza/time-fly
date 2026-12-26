use super::*;
use crate::interiors::probe::blocked;
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

const PHASES: [&str; 5] = ["shaft", "anthony", "chambers", "kinga", "copernicus"];

fn at(phase: &str, lod: Lod) -> Model {
    super::super::build(ID, Some(phase), None, lod).expect("the mine")
}

/// In at the gate, down the shaft, past St Anthony's to the balcony, over St Kinga's Chapel and
/// down to the lake.
fn tour() -> Vec<Vec3> {
    let (l, c) = (LEVEL_M, CHAPEL_M);
    vec![
        Vec3::new(-22., 2.8, 0.),
        Vec3::new(-6., 2.8, 0.),
        Vec3::new(0., 2.5, 0.),
        Vec3::new(0., l + 2.5, 0.),
        Vec3::new(0., l + 2.5, -9.),
        Vec3::new(-3., l + 2.5, -15.),
        Vec3::new(0., l + 2.5, -9.),
        Vec3::new(0., l + 2.5, 3.),
        Vec3::new(0., l + 2.5, 24.),
        Vec3::new(0., l + 2.5, 3.),
        Vec3::new(10., l + 2.5, 0.),
        Vec3::new(60., l + 2.5, 0.),
        Vec3::new(120., BALCONY_M + 2.5, 0.),
        Vec3::new(127.5, BALCONY_M + 2.5, 0.),
        Vec3::new(166., c + 3., 0.),
        Vec3::new(174., c + 2.5, 5.6),
        Vec3::new(178., c + 2.5, 5.6),
        Vec3::new(196., DEEP_M + 2.5, 5.6),
        Vec3::new(209., DEEP_M + 14., 5.),
        Vec3::new(220., DEEP_M + 2.5, 4.5),
        Vec3::new(251., DEEP_M + 2.5, 4.5),
        Vec3::new(280., LAKE_M + 3., 4.),
    ]
}

#[test]
fn the_fly_goes_down_the_shaft_and_through_the_chapels_to_the_lake() {
    let m = at("copernicus", Lod::Full);
    let rooms = Cavity(m.rooms.clone());
    for leg in tour().windows(2) {
        assert_eq!(blocked(&m, leg[0], leg[1]), None, "{leg:?}");
        for i in 0..=100 {
            let p = leg[0].lerp(leg[1], i as f32 / 100.);
            assert!(
                p.x < HOUSE_X[0] - STEP_M || rooms.contains(p.as_dvec3()),
                "{p}"
            );
        }
    }
}

#[test]
fn at_every_date_the_rock_closes_round_the_halls_dug_by_then() {
    for phase in PHASES {
        let m = at(phase, Lod::Full);
        let halls = mine(Age::of(phase).unwrap()).halls;
        closed(&m, &halls, |p| p.y > 0. && p.x < HOUSE_X[0] + WALL_M);
        lamps_hang(&m, &halls);
        let mut from = vec![
            Vec3::new(1., -20., 1.),
            Vec3::new(-6., LEVEL_M + 3., 4.),
            Vec3::new(-2., LEVEL_M + 6., -16.),
        ];
        // The middle of each hall, or beside what stands there.
        from.extend(halls.iter().skip(2).map(|h| {
            let p = 0.5 * (h.lo + h.hi);
            Vec3::new(p.x, h.floor(p.x) + 2.3, p.z + 1.1)
        }));
        whole(&m, &from);
    }
}

#[test]
fn from_afar_only_the_house_is_drawn() {
    for phase in PHASES {
        for lod in [Lod::Mid, Lod::Far] {
            let m = at(phase, lod);
            assert!(m.rooms.is_empty() && m.lamps.is_empty());
            assert!(m.triangles().flatten().all(|p| p.x < 16. && p.y > -2.));
        }
    }
}
