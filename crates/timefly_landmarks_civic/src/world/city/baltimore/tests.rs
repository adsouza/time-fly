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
fn fort_mchenry_flies_an_animated_flag_in_every_stage() {
    use timefly_landmarks_kit::flags::Pattern;
    for (year, want_stripes, want_cols) in
        [(1805, 13, 6), (1820, 15, 3), (1857, 13, 6), (2026, 13, 6)]
    {
        let m = at("baltimore-fort-mchenry", year);
        assert_eq!(m.flags.len(), 1, "{year}");
        match &m.flags[0].pattern {
            Pattern::Canton {
                stripes, star_cols, ..
            } => {
                assert_eq!((*stripes, *star_cols), (want_stripes, want_cols), "{year}");
            }
            other => panic!("{year}: expected canton flag, got {other:?}"),
        }
    }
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

#[test]
fn a_fly_can_shelter_in_the_librarys_door_but_not_pass_its_windows() {
    let m = at("baltimore-pratt-library", 1950);
    for y in [1.5, 8., 11.] {
        assert!(!occupied(&m, 0., y, 29.5), "shut at {y}");
        assert!(occupied(&m, 0., y, 26.), "open at {y}");
        assert!(occupied(&m, 5., y, 30.5), "{y}");
    }
    // The first show window, the glass over it, and the pavement before it.
    for y in [2., 7.] {
        assert!(!occupied(&m, 14.4, y, 32.6));
        assert!(occupied(&m, 14.4, y, 29.8));
    }
}

#[test]
fn the_science_center_grows_from_brick_to_glass() {
    let id = "baltimore-science-center";
    let parts = |year| at(id, year).triangles().count();
    assert!(parts(1980) < parts(1991) && parts(1991) < parts(2026));
    // The plaza by the harbor stays open until the lobby is built on it.
    let lobby = Vec3::new(-13., 8., -34.);
    assert!(!occupied(&at(id, 1991), lobby.x, lobby.y, lobby.z));
    assert!(occupied(&at(id, 2026), lobby.x, lobby.y, lobby.z));
}

#[test]
fn the_sugar_house_outlasts_its_wharf_and_boats_climb_beside_it() {
    let id = "baltimore-maritime-park";
    for year in [1857, 1950, 2026] {
        let m = at(id, year);
        assert!(occupied(&m, -0.9, 6., 7.4), "{year}");
        // The slip was cut for the marine railway.
        assert_eq!(occupied(&m, -28., 1.5, -14.), year < 2006, "{year}");
    }
}

/// The dock is open from the harbor to the railway, a ship stands on her cradle while the yard is
/// busy, and the wharves on both sides are solid.
#[test]
fn a_ship_is_hauled_out_over_the_dock_until_the_yard_falls_quiet() {
    let id = "baltimore-marine-railway";
    for year in [1857, 1870, 1900] {
        let m = at(id, year);
        for (x, z) in [(-20., -50.), (-7., 40.), (45., 40.)] {
            assert!(occupied(&m, x, 1., z), "{year}: no wharf at {x} {z}");
            assert!(!occupied(&m, x, 9., z), "{year}: {x} {z}");
        }
        for z in [10., 40., 80.] {
            assert!(
                !occupied(&m, 10., 1.5, z),
                "{year}: the dock is shut at {z}"
            );
        }
        assert_eq!(occupied(&m, 20.7, 6., -31.), year < 1884, "{year}");
        assert_eq!(m.crew.len(), if year < 1884 { 16 } else { 0 }, "{year}");
    }
    assert!(top(id, 1857) > 25. && top(id, 1900) < 22.);
}

#[test]
fn a_workboat_stands_on_the_parks_cradle() {
    let id = "baltimore-maritime-park";
    // Its place is measured from the middle of the entry.
    let boat = |year| occupied(&at(id, year), -32.6, 5., -21.5);
    assert!(boat(2026) && !boat(1950));
    assert!(at(id, 2026).crew.len() > 4 && at(id, 1950).crew.is_empty());
}

/// Each stands on something, clear of the ship and of each other.
#[test]
fn the_caulkers_stand_on_their_planks_and_off_the_hull() {
    for (id, year) in [
        ("baltimore-marine-railway", 1857),
        ("baltimore-maritime-park", 2026),
    ] {
        let m = at(id, year);
        // The ship and her staging are turned.
        let solid = |p: Vec3| {
            m.colliders.iter().any(|b| {
                let own = Quat::from_rotation_y(-b.yaw) * (p - b.centre);
                own.abs().cmple(b.half).all()
            })
        };
        for (k, one) in m.crew.iter().enumerate() {
            let p = one.feet;
            assert!(solid(p - Vec3::Y * 0.03), "{id}: in the air at {p}");
            for y in [0.2, 0.9, 1.5] {
                assert!(!solid(p + Vec3::Y * y), "{id}: stuck at {p}");
            }
            for other in &m.crew[..k] {
                assert!(other.feet.distance(p) > 0.8, "{id}: {p}");
            }
        }
    }
}
