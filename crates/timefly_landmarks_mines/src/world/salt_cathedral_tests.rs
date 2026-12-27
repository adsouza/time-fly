use super::*;
use crate::interiors::probe::{blocked, hits};
use crate::mine::probe::{closed, lamps_hang, whole};
use timefly_core::flight::underground::Cavity;

fn cathedral(lod: Lod) -> Model {
    super::super::build(ID, None, None, lod).expect("the cathedral")
}

/// The way of the cross, the dome, the choir and the nave, then back by the stairs.
fn tour() -> Vec<Vec3> {
    let bore = tunnel();
    let mut way = vec![Vec3::new(-10., 2.5, 0.), Vec3::new(START_X, 2.5, 0.)];
    way.push(Vec3::new(400., bore.floor(400.) + 2., 0.));
    way.push(Vec3::new(408., CHOIR_M + 2., 0.));
    way.push(Vec3::new(440., CHOIR_M + 2.5, 0.));
    way.push(Vec3::new(505., NAVE_M + 5., 0.));
    way.push(Vec3::new(516., NAVE_M + 5., 0.));
    way.push(Vec3::new(501.3, NAVE_M + 5., 0.));
    way.push(Vec3::new(501.3, NAVE_M + 5., -AISLE_M));
    way.push(Vec3::new(520., NAVE_M + 2., -AISLE_M));
    way.push(Vec3::new(430., NAVE_M + 3., -AISLE_M));
    way.push(Vec3::new(430., NAVE_M + 3., AISLE_M));
    way.push(Vec3::new(500., NAVE_M + 8., AISLE_M));
    way.push(Vec3::new(471.3, NAVE_M + 7., AISLE_M));
    way.push(Vec3::new(471.3, NAVE_M + 7., 0.));
    way.push(Vec3::new(436., NAVE_M + 3., 0.));
    way.push(Vec3::new(430., NAVE_M + 3., -10.7));
    way.push(Vec3::new(426., NAVE_M + 2., -10.7));
    way.push(Vec3::new(410., CHOIR_M + 2., -10.7));
    way.push(Vec3::new(408., CHOIR_M + 2., -10.7));
    way.push(Vec3::new(408., CHOIR_M + 2., 0.));
    way
}

#[test]
fn the_fly_goes_down_the_tunnel_to_the_cross_and_back_by_the_stairs() {
    let m = cathedral(Lod::Full);
    let rooms = Cavity(m.rooms.clone());
    for leg in tour().windows(2) {
        assert_eq!(blocked(&m, leg[0], leg[1]), None, "{leg:?}");
        for i in 0..=100 {
            let p = leg[0].lerp(leg[1], i as f32 / 100.);
            assert!(p.x < 2. || rooms.contains(p.as_dvec3()), "{p}");
        }
    }
    for s in stations() {
        let door = Vec3::new(s.x, s.floor + 2., 0.);
        assert_eq!(blocked(&m, door, door + Vec3::Z * s.side * 10.), None);
        let cross = door + Vec3::Z * s.side * (Station::WALL_M + 0.5);
        assert!(hits(&m.colliders, cross, 0.1));
    }
}

#[test]
fn the_rock_closes_round_every_hall() {
    closed(&cathedral(Lod::Full), &mine().halls, |p| p.x < START_X);
}

#[test]
fn the_carved_rock_has_no_holes() {
    let mut from = vec![
        Vec3::new(60., 0.5, 0.),
        Vec3::new(408., CHOIR_M + 3., 0.),
        Vec3::new(424., CHOIR_M + 2.5, 1.),
        Vec3::new(418., -19., -10.7),
        Vec3::new(430., NAVE_M + 3., 9.),
        Vec3::new(480., NAVE_M + 9., 0.),
        Vec3::new(480., NAVE_M + 9., AISLE_M),
        Vec3::new(505., NAVE_M + 5., -AISLE_M),
        Vec3::new(521., NAVE_M + 3., -AISLE_M),
    ];
    from.extend(stations().map(|s| Vec3::new(s.x + 0.7, s.floor + 2.5, s.side * 6.)));
    whole(&cathedral(Lod::Full), &from);
}

#[test]
fn every_lamp_hangs_in_the_open() {
    lamps_hang(&cathedral(Lod::Full), &mine().halls);
}

#[test]
fn from_afar_only_the_portal_is_drawn() {
    for lod in [Lod::Mid, Lod::Far] {
        let m = cathedral(lod);
        assert!(m.rooms.is_empty() && m.lamps.is_empty());
        assert!(m.triangles().flatten().all(|p| p.x < 50.));
    }
    let m = cathedral(Lod::Full);
    assert_eq!(m.ways_in.len(), 1);
}
