use super::*;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::landmarks::{for_region, standing_at};
use crate::region::grid::RegionSpec;

fn plant(style: Style, built: i32, rebuilt: i32, gone: i32, towers: &[f64]) -> Row {
    let style = Style::ALL.iter().position(|s| *s == style).unwrap() as u8;
    Row(
        "Test".into(),
        style,
        50.0,
        8.0,
        30.0,
        300.0,
        200.0,
        900.0,
        2,
        CalendarYear(built),
        CalendarYear(rebuilt),
        CalendarYear(gone),
        0,
        towers.to_vec(),
        Vec::new(),
    )
}

fn style_in(e: &Entry, year: i32) -> Option<Style> {
    let stage = standing_at(e, CalendarYear(year).age())?;
    let Params::PowerPlant(p) = &stage.params else {
        panic!("{} is no power plant", e.id);
    };
    Some(p.style)
}

#[test]
fn a_plant_stands_from_its_building_to_its_end() {
    let e = entry(&plant(Style::Coal, 1966, 0, 2015, &[]));
    assert_eq!(style_in(&e, 1950), None);
    assert_eq!(style_in(&e, 1991), Some(Style::Coal));
    assert_eq!(style_in(&e, 2026), None);
}

#[test]
fn an_old_plant_built_anew_was_a_brick_hall_first() {
    let e = entry(&plant(
        Style::CombinedCycle,
        1925,
        1995,
        0,
        &[200.0, 0.0, 80.0],
    ));
    assert_eq!(style_in(&e, 1929), Some(Style::Brick));
    assert_eq!(style_in(&e, 2026), Some(Style::CombinedCycle));
    let Params::PowerPlant(old) = &e.stages[0].params else {
        unreachable!()
    };
    assert!(old.towers_m.is_empty() && old.works_m[0] <= 170.0);
    let later = entry(&plant(Style::GasTurbine, 1958, 1995, 0, &[]));
    assert_eq!(style_in(&later, 1974), Some(Style::Steam));
}

fn two_towers() -> Row {
    let towers = [400.0, -150.0, 120.0, 380.0, 60.0, 120.0];
    plant(Style::Nuclear, 1980, 0, 0, &towers)
}

/// The footprint grows over the cooling towers, and the works and towers keep their places.
#[test]
fn the_footprint_holds_the_works_and_the_cooling_towers() {
    let spec = RegionSpec::new(
        geo_to_render(latlon_to_geo(50.0, 8.0)),
        CalendarYear::PRESENT.age(),
        0,
    );
    static TABLE: LazyLock<table::Table> = LazyLock::new(|| table::Table {
        version: 1,
        entries: vec![entry(&two_towers())],
    });
    let placed = &crate::landmarks::for_region_in(&TABLE, &spec)[0];
    let Params::PowerPlant(p) = &placed.stage.params else {
        unreachable!()
    };
    let [a, c] = p.at_m.map(f64::from);
    // The region is centred on the middle of the works.
    assert!(placed.point(a, c).length() < 0.5, "{}", placed.point(a, c));
    for [a, c, d] in &p.towers_m {
        let reach = DVec2::new(f64::from(*a), f64::from(*c)).abs() + f64::from(*d) / 2.0;
        assert!(reach.cmple(placed.half).all());
        assert!(placed.in_clearing(placed.point(f64::from(*a), f64::from(*c)), 0.0));
    }
    for corner in [
        [150.0, 100.0],
        [-150.0, 100.0],
        [150.0, -100.0],
        [-150.0, -100.0],
    ] {
        assert!(placed.in_clearing(placed.point(a + corner[0], c + corner[1]), 0.5));
    }
    // 400 m along and 150 m to its left, on an axis 30° east of north.
    let first = placed.point(f64::from(p.towers_m[0][0]), f64::from(p.towers_m[0][1]));
    let (sin, cos) = 30f64.to_radians().sin_cos();
    let (north, east) = (400.0 * cos + 150.0 * sin, 400.0 * sin - 150.0 * cos);
    assert!(first.distance(DVec2::new(east, -north)) < 1.0, "{first}");
}

#[test]
fn a_bad_row_is_refused() {
    let good = plant(Style::Coal, 1966, 0, 2015, &[]);
    assert_eq!(check(&good), Ok(()));
    type Spoil = fn(&mut Row);
    let bad: [(Spoil, &str); 7] = [
        (|r| r.1 = 10, "no such style"),
        (|r| r.2 = 95.0, "off the map"),
        (|r| r.7 = 0.0, "no capacity"),
        (|r| r.9 = CalendarYear(1700), "built year out of range"),
        (|r| r.11 = CalendarYear(1960), "a later year comes first"),
        (|r| r.13 = vec![1.0], "half a cooling tower"),
        (
            |r| r.14 = vec![0.0, 0.0, 9.0, 9.0],
            "a site smaller than its works",
        ),
    ];
    for (spoil, why) in bad {
        let mut r = good.clone();
        spoil(&mut r);
        assert_eq!(check(&r), Err(why));
    }
    assert!(matches!(parse("{}"), Err(PowerPlantsError::Malformed(_))));
}

#[test]
fn the_shipped_table_has_every_style_and_gives_way_to_named_landmarks() {
    let entries = &shipped().entries;
    assert!(entries.len() > 7_000, "{}", entries.len());
    let standing = |year: i32| entries.iter().filter_map(move |e| style_in(e, year));
    for style in Style::ALL {
        assert!(standing(2026).any(|s| s == style), "{style:?}");
    }
    let count = |year| standing(year).count();
    let by_stop = [1929, 1950, 1991, 2026].map(count);
    assert!(by_stop.is_sorted() && by_stop[0] > 80, "{by_stop:?}");
    for e in entries {
        assert!(is_generic(e));
        // Battersea has a model of its own.
        assert!(!e.name.starts_with("Battersea"));
    }
}

/// Cattenom's four cooling towers stand at the Present and not in 1950.
#[test]
fn a_plant_reaches_its_region_in_its_years() {
    let found = |year: i32| {
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(49.416, 6.217)),
            CalendarYear(year).age(),
            0,
        );
        for_region(&spec)
            .into_iter()
            .find(|p| p.entry.name.starts_with("Cattenom"))
    };
    assert!(found(1950).is_none());
    let now = found(2026).expect("Cattenom stands today");
    let Params::PowerPlant(p) = &now.stage.params else {
        panic!("a power plant")
    };
    assert_eq!((p.style, p.towers_m.len()), (Style::Nuclear, 4));
}

/// Ravenswood stands on the East River, a block from the Queensboro Bridge, and the blocks that
/// the survey maps for its boiler houses are not raised round it. Amager Bakke is CopenHill, which
/// has a model of its own.
#[test]
fn a_plant_beside_a_long_bridge_stands_on_its_whole_ground() {
    let named = |name: &str| shipped().entries.iter().find(|e| e.name.starts_with(name));
    assert!(named("Amager Bakke").is_none());
    let e = named("Ravenswood Generating").expect("Ravenswood");
    let site = e.ruins.as_ref().expect("its outline is mapped");
    assert!(site.rect[0] >= e.footprint.rect[0] && site.rect[1] > e.footprint.rect[1]);
    assert!(super::super::stadiums::closer_than(
        site.anchor,
        e.anchor,
        400.0
    ));
}

/// No hydro plant stands on a dam wall the game builds of its own.
#[test]
fn no_powerhouse_stands_on_a_dam_wall() {
    let walls = crate::landmarks::dam_walls::shipped();
    for e in &shipped().entries {
        if style_in(e, 2026) != Some(Style::Hydro) {
            continue;
        }
        for w in &walls.entries {
            assert!(
                !super::super::stadiums::shares_site(e, w),
                "{} on {}",
                e.name,
                w.name
            );
        }
    }
}
