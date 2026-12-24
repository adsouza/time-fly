use super::super::super::tests::{at, occupied};
use super::*;

/// How high a landmark stands in `year`.
fn top(id: &str, year: i32) -> f32 {
    at(id, year)
        .triangles()
        .flatten()
        .fold(0., |top, p| top.max(p.y))
}

/// Whether anything of `colour` is drawn.
fn has(m: &Model, colour: Colour) -> bool {
    m.meshes().iter().any(|(c, _)| *c == colour)
}

#[test]
fn a_fly_can_cross_the_forts_parade_and_enter_by_the_gate() {
    for year in [1820, 1857, 2026] {
        let m = at("baltimore-fort-mchenry", year);
        let fort = |p| fort_mchenry::at(p);
        // The two ends of the passage under the gate, and the middle of the star.
        let (inside, outside) = (fort([589., 409.]), fort([653., 372.]));
        for i in 0..=40 {
            let p = inside.lerp(outside, i as f32 / 40.);
            assert!(!occupied(&m, p.x, 1.6, p.y), "{year}: shut at {p}");
        }
        let middle = fort([500., 460.]);
        for y in [1., 4., 12.] {
            assert!(!occupied(&m, middle.x, y, middle.y), "{year}");
        }
    }
}

#[test]
fn the_barracks_rise_in_the_1830s() {
    let count = |year| at("baltimore-fort-mchenry", year).triangles().count();
    assert!(count(1857) > count(1820));
}

#[test]
fn the_sugar_sign_and_the_blue_bottle_keep_their_years() {
    assert!(top("baltimore-bromo-seltzer-tower", 1929) > 100.);
    assert!(top("baltimore-bromo-seltzer-tower", 1950) < 90.);
    let sign = |year| {
        at("baltimore-domino-sugars", year)
            .colliders
            .iter()
            .filter(|b| b.centre.y > 45. && b.centre.y < 62. && b.centre.x > 25.)
            .count()
    };
    assert!(sign(1974) > sign(1929) + 40);
}

#[test]
fn the_ships_float_at_the_harbors_level() {
    for (id, year) in [
        ("baltimore-uss-constellation", 1974),
        ("baltimore-uss-constellation", 2026),
        ("baltimore-national-aquarium", 2026),
    ] {
        let lowest = at(id, year)
            .triangles()
            .flatten()
            .fold(0_f32, |low, p| low.min(p.y));
        assert!(lowest < -2., "{id} {year}: {lowest}");
    }
}

#[test]
fn the_basilicas_towers_come_before_its_porch() {
    assert!(top("baltimore-basilica", 1857) > top("baltimore-basilica", 1822) + 3.);
    let porch = |year| {
        let m = at("baltimore-basilica", year);
        m.triangles()
            .filter(|t| t.iter().all(|p| p.z > 34.))
            .count()
    };
    assert!(porch(1900) > 3 * porch(1857).max(1));
}

#[test]
fn the_lighthouse_stands_open_on_its_legs() {
    let m = at("baltimore-seven-foot-knoll", 2026);
    assert!(!occupied(&m, 1.2, 1.6, 0.8));
    assert!(occupied(&m, 0., 6., 0.));
    assert!(has(&at("baltimore-washington-monument", 1900), MARBLE));
}
