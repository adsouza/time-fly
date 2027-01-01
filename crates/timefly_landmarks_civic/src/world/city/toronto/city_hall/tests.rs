use super::*;
use crate::interiors::probe::hits;

fn hall_in(phase: Option<&'static str>, lod: Lod) -> Model {
    crate::world::build("toronto-city-hall", phase, None, lod).expect("a model")
}

fn square_in(phase: Option<&'static str>) -> Model {
    crate::world::build("toronto-nathan-phillips-square", phase, None, Lod::Full).expect("a model")
}

/// A spot of the plan in an entry's own frame.
fn on(middle: Vec2, [x, z]: [f32; 2], y: f32) -> Vec3 {
    point(Vec2::new(x, z) - middle, y)
}

/// How high the solid parts over (or at) a spot reach.
fn top(m: &Model, p: Vec3) -> f32 {
    let over = m.colliders.iter().filter(|c| {
        let off = (p.xz() - c.centre.xz()).abs();
        off.x < c.half.x && off.y < c.half.z
    });
    over.map(|c| c.centre.y + c.half.y).fold(0., f32::max)
}

#[test]
fn the_east_tower_is_the_taller_and_the_chamber_sits_between_them() {
    let m = hall_in(None, Lod::Full);
    for ([x, z], high) in [
        ([49., -94.], 99.5),
        ([-24., -94.], 79.4),
        ([12., -88.], 25.),
        ([-35., -140.], PODIUM),
    ] {
        let p = on(HALL_AT, [x, z], 0.);
        let top = top(&m, p);
        assert!((top - high).abs() < 1.2, "{x} {z}: {top}");
    }
    // The fly can pass between the chamber and either tower, and between the towers' tips.
    for way in [[-14., -88.], [38.5, -88.], [8., -124.]] {
        let p = on(HALL_AT, way, 40.);
        assert!(!hits(&m.colliders, p, 0.5), "{way:?}");
    }
}

/// Every facet of the towers' glass looks into the court, and every rib away from it.
#[test]
fn the_towers_turn_their_glass_to_the_chamber_and_their_backs_to_the_town() {
    let m = hall_in(None, Lod::Full);
    let chamber = on(HALL_AT, [12., -88.2], 0.).xz();
    let mut seen = 0;
    for (look, mesh) in m.looks() {
        if look.finish != Finish::Glass {
            continue;
        }
        let one = mesh.attribute(bevy_mesh::Mesh::ATTRIBUTE_POSITION);
        let at = one.and_then(|a| a.as_float3()).unwrap();
        for t in at.as_chunks::<3>().0 {
            let [a, b, c] = t.map(Vec3::from);
            let mid = (a + b + c) / 3.;
            let out = (b - a).cross(c - a).normalize_or_zero();
            if mid.y < 30. || out.y.abs() > 0.5 {
                continue;
            }
            seen += 1;
            let home = (chamber - mid.xz()).normalize();
            assert!(out.xz().dot(home) > 0.3, "{mid} looks {out}");
        }
    }
    assert!(seen > 40, "{seen}");
}

#[test]
fn the_roof_is_bare_until_it_is_planted() {
    let green = |phase| {
        let m = hall_in(phase, Lod::Full);
        m.looks().iter().any(|(l, _)| l.colour == [122, 140, 70])
    };
    assert!(!green(None));
    assert!(green(Some("green-roof")));
}

#[test]
fn the_fly_goes_under_the_arches_the_walks_and_the_ramp() {
    let m = square_in(Some("spirit-garden"));
    let free = |spot: [f32; 2], y: f32| {
        let p = on(SQUARE_AT, spot, y);
        assert!(!hits(&m.colliders, p, 0.4), "{p}");
    };
    // East and west along the pool, under all three arches.
    for x in 0..48 {
        free([x as f32, 56.], 4.);
    }
    for (spot, below, above) in [
        ([0., 86.6], 3., 7.),
        ([54., -21.], 3.5, 9.),
        ([29., 56.35], 4., 11.),
    ] {
        free(spot, below);
        free(spot, above);
        let p = on(SQUARE_AT, spot, 0.);
        assert!(top(&m, p) > below, "{spot:?}");
    }
}

#[test]
fn each_thing_comes_to_the_square_in_its_year() {
    let has = |phase, colour: Colour| {
        square_in(phase)
            .looks()
            .iter()
            .any(|(l, _)| l.colour == colour)
    };
    let flame = [255, 170, 70];
    let wampum = [88, 62, 120];
    for (phase, archer, fire, garden) in [
        (None, false, false, false),
        (Some("archer"), true, false, false),
        (Some("peace-garden"), true, true, false),
        (Some("rebuilt"), true, true, false),
        (Some("spirit-garden"), true, true, true),
    ] {
        assert_eq!(has(phase, BRONZE), archer, "{phase:?}");
        assert_eq!(has(phase, flame), fire, "{phase:?}");
        assert_eq!(has(phase, wampum), garden, "{phase:?}");
    }
}
