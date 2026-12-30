//! Montreal's bridges carry what they carried at each date, and leave room beneath for ships and flies.
use super::tests::{at, occupied};
use crate::models::{Lod, Model};

const IDS: [&str; 8] = [
    "victoria",
    "jacques-cartier",
    "concorde",
    "iles",
    "champlain",
    "estacade",
    "mercier",
    "saint-laurent",
];

fn bridge(name: &str, year: i32) -> Model {
    at(&format!("crossing-montreal-{name}"), year)
}

/// Whether something stands within a metre of `y` over `(x, z)`, and nothing `clear` metres under it.
fn deck_over(m: &Model, [x, y, z]: [f32; 3], clear: f32) -> bool {
    let near = (-10..=10).any(|i| occupied(m, x, y + 0.1 * i as f32, z));
    let open = (3..(clear * 2.) as i32).all(|i| !occupied(m, x, 0.5 * i as f32, z));
    near && open
}

#[test]
fn each_bridge_carries_its_road_over_open_water() {
    for (name, year, at, clear) in [
        ("victoria", 1900, [20., 19.3, 0.], 17.),
        ("victoria", 2026, [20., 19.1, 8.1], 17.),
        ("jacques-cartier", 1950, [-593., 50., 110.], 44.),
        ("jacques-cartier", 2026, [717., 40., -27.], 37.),
        ("concorde", 1974, [0., 17.5, 0.], 13.),
        ("iles", 1974, [50., 9., 4.], 5.),
        ("champlain", 1991, [716., 41.8, 10.], 37.),
        ("champlain", 2026, [716., 42., -52.], 37.),
        ("estacade", 1974, [0., 10., 0.], 8.),
        ("mercier", 1950, [-400., 17.5, -129.], 8.),
        ("mercier", 2026, [370., 34.2, -162.], 31.),
        ("mercier", 2026, [370., 34.2, -174.], 31.),
        ("saint-laurent", 1900, [0., 16.4, 0.], 15.),
        ("saint-laurent", 2026, [0., 16.4, 3.8], 15.),
    ] {
        assert!(deck_over(&bridge(name, year), at, clear), "{name} {year}");
    }
}

#[test]
fn the_dates_change_the_bridges() {
    let top = |name, year| {
        let m = bridge(name, year);
        m.triangles().flatten().fold(0.0_f32, |t, p| t.max(p.y))
    };
    // The Victoria Bridge's piers rose from the banks first, and one span lifts since 1959.
    assert!(top("victoria", 1857) < 19. && top("victoria", 1900) > 30.);
    assert!(top("victoria", 1974) > 50.);
    let piers = bridge("victoria", 1857);
    assert!(occupied(&piers, 928.4, 8., 0.) && !occupied(&piers, 53.9, 8., 0.));
    // The Jacques Cartier Bridge's south end stood lower before the Seaway.
    let at_channel = [717., -27.];
    let deck = |year, y| {
        let m = bridge("jacques-cartier", year);
        occupied(&m, at_channel[0], y, at_channel[1])
    };
    assert!(deck(1950, 25.5) && !deck(1950, 40.));
    assert!(deck(1974, 39.6) && !deck(1974, 25.5));
    // One Champlain Bridge stands at a time, and the second Mercier joined the first in 1963.
    assert!(top("champlain", 1974) < 75. && top("champlain", 2026) > 160.);
    let second = |year| occupied(&bridge("mercier", year), 370., 34.2, -174.);
    assert!(!second(1960) && second(1974));
}

#[test]
fn far_models_are_light() {
    for name in IDS {
        let e = format!("crossing-montreal-{name}");
        let entry = timefly_core::landmarks::table::shipped()
            .entries
            .iter()
            .find(|x| x.id == e)
            .unwrap();
        for stage in &entry.stages {
            let ends = crate::Seat::default();
            let [full, far] = [Lod::Full, Lod::Far]
                .map(|lod| crate::models::build(&stage.params, &ends, lod).unwrap());
            let (full, light) = (full.triangles().count(), far.triangles().count());
            println!("{name} {:?}: {full} to {light}", stage.caption);
            assert!(light < 9_000 && light < full, "{name} {full} {light}");
        }
    }
}
