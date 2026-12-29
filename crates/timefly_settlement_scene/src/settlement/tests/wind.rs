use bevy::mesh::VertexAttributeValues;

use super::*;

#[test]
fn boxes_hold_what_turns() {
    let parts = models::turbine_parts();
    let look = arm_boxes(3, 9, [0.03, 1.], |out| {
        Vec3::new(0.012, 0., 0.034 - 0.024 * out)
    });
    let Some(VertexAttributeValues::Float32x3(points)) =
        parts.rotor.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("no points");
    };
    // Most of the blades are in them, and they are not a disc.
    let held = points.iter().map(|p| Vec3::from(*p)).filter(|p| {
        let within = |b: &Bounds| ((*p - b.centre).abs() - b.half).max_element() < 0.03;
        look.parts.iter().any(within)
    });
    assert!(held.count() as f32 > 0.95 * points.len() as f32);
    let between = Quat::from_rotation_x(1.) * Vec3::Y * 0.6;
    let hit = |b: &Bounds| ((between - b.centre).abs() - b.half).max_element() < 0.;
    assert!(!look.parts.iter().any(hit));
}

#[test]
fn sails_turn_by_the_clock_about_their_shaft() {
    let shaft = Vec3::new(0.99, 0.14, 0.).normalize();
    let turns = Turns {
        lies: Quat::from_rotation_arc(Vec3::X, shaft),
        axis: Vec3::X,
        speed: 1.2,
        phase: 0.4,
    };
    for now in [0., 3., 90_000.] {
        let turned = turns.at(now) * Vec3::X;
        assert!(turned.distance(shaft) < 1e-4);
    }
    let whole = std::f64::consts::TAU / 1.2;
    assert!(turns.at(5.).angle_between(turns.at(5. + whole)) < 1e-3);
    assert!(turns.at(5.).angle_between(turns.at(6.)) > 1.);
}

#[test]
fn a_big_turbine_is_seen_for_kilometres_and_a_pump_is_not() {
    let placed = |engine, rotor_m: f32| Placed {
        at: Vec3::ZERO,
        engine,
        hub_m: rotor_m,
        rotor_m,
        at_sea: false,
        yaw: 0.,
        banded: false,
        look: 0,
        seed: 1,
    };
    assert!(reach_m(&placed(Engine::Turbine, 160.)) > 10_000.);
    assert!(reach_m(&placed(Engine::Lattice, 17.)) < 2_000.);
    let mill = |mill| reach_m(&placed(Engine::Mill(mill), 0.));
    assert!(mill(Mill::Smock) > 2. * mill(Mill::FarmPump));
}
