use super::*;

fn survey() -> GlobeBorders {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let pack = std::fs::read(root.join("../timefly/assets/ohm-political/globe.opg"))
        .expect("fetch historical packs with packaging/fetch_historical.py");
    GlobeBorders::decode(&pack).unwrap()
}

/// Every city named in `year` with its people, biggest first.
fn named(map: &GlobeBorders, names: &CityNames, year: f64) -> Vec<(String, f64)> {
    let cities = names.at(map, YearCe(year), true);
    assert!(cities.is_sorted_by(|a, b| a.people >= b.people), "{year}");
    let label = |c: &NamedCity| c.label(map, "en").unwrap_or_default();
    cities.iter().map(|c| (label(c), c.people)).collect()
}

/// How many people the city called `name` has, or `None` where no city is called that.
fn people(cities: &[(String, f64)], name: &str) -> Option<f64> {
    cities.iter().find(|(n, _)| n == name).map(|&(_, p)| p)
}

#[test]
fn the_biggest_cities_of_each_age_come_first() {
    let map = survey();
    let names = CityNames::new(&map);
    for (year, expected) in [
        (100.0, &["Rome", "Alexandria", "Luoyang", "Antioch"][..]),
        (1526.0, &["Beijing", "Constantinople", "Cairo", "Paris"]),
        (1776.0, &["Beijing", "London", "Edo", "Paris"]),
        (1929.0, &["New York", "London", "Tokyo", "Paris", "Berlin"]),
        (1974.0, &["Tokyo", "New York", "Mexico City", "Osaka"]),
        (
            2026.0,
            &["Tokyo", "Delhi", "Shanghai", "Mexico City", "São Paulo"],
        ),
    ] {
        let cities = named(&map, &names, year);
        let first: Vec<&str> = cities.iter().take(12).map(|(n, _)| n.as_str()).collect();
        for name in expected {
            assert!(first.contains(name), "{name} in {year}: {first:?}");
        }
    }
}

#[test]
fn a_city_the_survey_lacks_is_named_by_our_table() {
    let map = survey();
    let names = CityNames::new(&map);
    let cities = named(&map, &names, 2026.0);
    for name in ["Delhi", "Bangkok", "Jakarta", "Lahore", "London"] {
        assert!(people(&cities, name) > Some(5e6), "{name}");
    }
}

#[test]
fn a_city_goes_by_its_name_of_the_day() {
    let map = survey();
    let names = CityNames::new(&map);
    for (year, name, not) in [
        (1857.0, "Batavia", "Jakarta"),
        (1929.0, "Mukden", "Shenyang"),
        (1929.0, "Leningrad", "Saint Petersburg"),
        (1974.0, "Saigon", "Ho Chi Minh City"),
        (2026.0, "Ho Chi Minh City", "Saigon"),
        (1974.0, "Calcutta", "Kolkata"),
        (2026.0, "Kolkata", "Calcutta"),
    ] {
        let cities = named(&map, &names, year);
        assert!(people(&cities, name) > Some(5e4), "{name} in {year}");
        // Florida has a small Saint Petersburg too.
        assert!(people(&cities, not) < Some(5e4), "{not} in {year}");
    }
}

#[test]
fn a_size_is_of_the_year_on_show() {
    let map = survey();
    let names = CityNames::new(&map);
    // The survey gives Dhaka today's 36 million at every date.
    let dhaka = |year| people(&named(&map, &names, year), "Dhaka").unwrap_or(0.0);
    assert!(dhaka(1776.0) < 5e5, "{}", dhaka(1776.0));
    assert!(dhaka(2026.0) > 1e7, "{}", dhaka(2026.0));
    let brasilia = |year| people(&named(&map, &names, year), "Brasilia");
    assert_eq!(brasilia(1950.0), None);
    assert!(brasilia(1991.0) > Some(1e6));
}

#[test]
fn no_city_is_named_twice() {
    let map = survey();
    let names = CityNames::new(&map);
    for year in [1776.0, 1929.0, 1974.0, 2026.0] {
        let cities = names.at(&map, YearCe(year), true);
        let big: Vec<_> = cities.iter().filter(|c| c.people > 1e6).collect();
        for (i, a) in big.iter().enumerate() {
            let label = a.label(&map, "en");
            let twin =
                |b: &&&NamedCity| b.label(&map, "en") == label && (a.lat - b.lat).abs() < 1.0;
            assert!(!big[i + 1..].iter().any(|b| twin(&b)), "{label:?} {year}");
        }
    }
}

#[test]
fn towns_of_unknown_size_wait_for_detail() {
    let map = survey();
    let names = CityNames::new(&map);
    let year = YearCe(1929.0);
    let (near, far) = (names.at(&map, year, true), names.at(&map, year, false));
    assert!(near.iter().any(|c| !c.city) && far.iter().all(|c| c.city));
    let sized = |all: &[NamedCity]| all.iter().filter(|c| c.people > 0.0).count();
    assert_eq!(sized(&near), sized(&far));
}

#[test]
fn people_run_between_the_tables_years_and_hold_outside_them() {
    let city = |founded| {
        let people = vec![1e6, 4e6];
        WorldCity(String::new(), 0.0, 0.0, people, vec![], vec![], founded)
    };
    let world = World {
        years: vec![1950.0, 1970.0],
        cities: vec![],
        recorded: HashMap::new(),
    };
    let at = |year, founded| world.people_in(&city(founded), YearCe(year));
    assert_eq!(at(1949.0, None), Some(1e6));
    assert!((at(1960.0, None).unwrap() - 2e6).abs() < 1.0);
    assert_eq!(at(1970.0, None), Some(4e6));
    assert_eq!(at(2026.0, None), Some(4e6));
    assert_eq!(at(1959.0, Some(1960.0)), None);
}

#[test]
fn names_are_compared_without_marks_or_punctuation() {
    assert_eq!(folded("São Paulo"), folded("Sao Paulo"));
    assert_eq!(folded("Xi'an"), "xian");
    assert_eq!(folded("Łódź"), "lodz");
    assert_eq!(folded("Đà Nẵng"), "danang");
    assert_eq!(folded("東京"), "東京");
}

#[test]
fn a_recorded_city_is_named_where_it_is_drawn() {
    let map = survey();
    let names = CityNames::new(&map);
    // The survey's Mumbai lies 16 km from the town of the day, which goes by the survey's name.
    let year = YearCe(1776.0);
    let recorded = shipped_cities().iter().find(|c| c.name == "Mumbai");
    let recorded = recorded.expect("Mumbai is a recorded city");
    let named = names.at(&map, year, true);
    let there = |c: &&NamedCity| (c.lat, c.lon) == (recorded.lat_deg, recorded.lon_deg);
    let city = named.iter().find(there).expect("a name on the drawn city");
    assert!(matches!(city.name, Name::Survey(_)), "{city:?}");
}
