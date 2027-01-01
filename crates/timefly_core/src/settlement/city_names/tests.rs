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

#[test]
fn documented_sites_fill_ancient_gaps_and_deduplicate_by_spot() {
    let map = survey();
    let names = CityNames::new(&map);
    let year = crate::deep_time::YearsBp(5000.0).date();
    let cities = names.at(&map, year, true);
    let labels: Vec<String> = cities.iter().filter_map(|c| c.label(&map, "en")).collect();
    for expected in [
        "Memphis",
        "Buto",
        "Tell el-Samara",
        "Tell el-Farkha",
        "Tell el-Iswid",
        "Maadi",
        "Sacred Animal Necropolis (Ṣaqqārah)",
    ] {
        assert!(
            labels.iter().any(|l| l == expected),
            "{expected} missing at {year:?}: {labels:?}"
        );
    }
    let buto_count = labels.iter().filter(|l| l.as_str() == "Buto").count();
    assert_eq!(buto_count, 1, "Buto should appear once");
    assert!(
        !labels.iter().any(|l| l == "Bouto"),
        "Pleiades Bouto should deduplicate against OHM Buto"
    );
}

#[test]
fn curated_ancient_cities_show_without_detail() {
    let map = survey();
    let names = CityNames::new(&map);
    let year = YearCe(-1999.0);
    let far = names.at(&map, year, false);
    assert!(far.iter().all(|c| c.city));
    let labels: Vec<String> = far.iter().filter_map(|c| c.label(&map, "en")).collect();
    for expected in ["Mohenjo-daro", "Harappa", "Rakhigarhi", "Dholavira"] {
        let city = far
            .iter()
            .find(|c| c.label(&map, "en").as_deref() == Some(expected))
            .unwrap_or_else(|| panic!("{expected} missing without detail: {labels:?}"));
        assert!(city.city && city.prominence >= Prominence::CuratedCity);
    }
    let near = names.at(&map, year, true);
    assert!(near.iter().any(|c| c.prominence == Prominence::Gazetteer));
    assert!(far.iter().all(|c| c.prominence != Prominence::Gazetteer));
}

#[test]
fn friary_towns_and_ohm_footprints_appear_before_1820_without_village_points() {
    let map = survey();
    let names = CityNames::new(&map);

    // OHM mapped footprint absent from globe.opg appears with detail; Kraków is not duplicated.
    let c1000 = names.at(&map, YearCe(1000.0), true);
    let rog = c1000
        .iter()
        .find(|c| c.label(&map, "en").as_deref() == Some("Rog nad Sv. Katarino"))
        .expect("Rog nad Sv. Katarino footprint in 1000 CE");
    assert_eq!(rog.prominence, Prominence::Site);

    let c1500 = names.at(&map, YearCe(1500.0), true);
    let krakow = c1500
        .iter()
        .filter(|c| {
            c.label(&map, "en").as_deref() == Some("Kraków")
                && (c.lat - 50.06).abs() < 0.1
                && (c.lon - 19.94).abs() < 0.1
        })
        .count();
    assert_eq!(
        krakow, 1,
        "Kraków should appear once (survey twins and footprint deduplicated)"
    );

    // Medieval Franciscan friary town absent from globe.opg and cities.json appears in 1350 CE.
    let age_1350 = crate::deep_time::YearsBp::of_date(1350.0);
    let c1350 = names.at(&map, YearCe(1350.0), true);
    let friary_only = crate::settlement::documented::shipped_sites()
        .iter()
        .find(|s| {
            s.friary_town.is_some()
                && s.occupied(age_1350)
                && s.ohm_id.is_none()
                && s.pleiades_id.is_none()
                && documented::clean_name(s.name_at(age_1350)).is_some()
                && !c1350.iter().any(|c| {
                    matches!(c.name, Name::Survey(_))
                        && (c.lat - crate::geo::geo_to_latlon(s.centre).0).abs() < 0.05
                        && (c.lon - crate::geo::geo_to_latlon(s.centre).1).abs() < 0.05
                })
        })
        .expect("a friary town absent from globe.opg in 1350 CE");
    let friary_name = friary_only.name_at(age_1350);
    let emitted = c1350
        .iter()
        .find(|c| c.label(&map, "en").as_deref() == Some(friary_name))
        .unwrap_or_else(|| panic!("friary town {friary_name} missing in 1350 CE"));
    assert_eq!(emitted.prominence, Prominence::Site);

    // Pure OHM village points are excluded.
    let c3000_bce = names.at(&map, YearCe(-3000.0), true);
    for village in ["Hügelsheim", "Apolyanka"] {
        assert!(
            !c3000_bce
                .iter()
                .any(|c| c.label(&map, "en").as_deref() == Some(village)),
            "OHM village point {village} should be excluded"
        );
    }
    let c1300 = names.at(&map, YearCe(1300.0), true);
    assert!(
        !c1300
            .iter()
            .any(|c| c.label(&map, "en").as_deref() == Some("Poppenhausen")),
        "OHM village point Poppenhausen should be excluded"
    );
}

#[test]
fn unnamed_and_placeholder_documented_sites_are_filtered() {
    assert_eq!(documented::clean_name(""), None);
    assert_eq!(documented::clean_name("Unnamed settlement 375261"), None);
    assert_eq!(documented::clean_name("Unnamed settlement"), None);
    assert_eq!(documented::clean_name("Settlement near Magrusa"), None);
    assert_eq!(
        documented::clean_name("Settlement at Titelberg, Luxembourg"),
        None
    );
    assert_eq!(documented::clean_name("Q973918"), None);
    assert_eq!(documented::clean_name("Giscala;גוש חלב"), Some("Giscala"));
    assert_eq!(
        documented::clean_name("Tell el-Samara"),
        Some("Tell el-Samara")
    );

    let map = survey();
    let names = CityNames::new(&map);
    for year in [-2974.0, 1.0, 1350.0, 1776.0, 1929.0, 2026.0] {
        for city in names.at(&map, YearCe(year), true) {
            if let Some(label) = city.label(&map, "en") {
                assert!(!label.trim().is_empty(), "blank label in {year}");
                assert!(
                    !label.to_ascii_lowercase().contains("unnamed"),
                    "unnamed label {label:?} in {year}"
                );
                assert!(
                    !label.contains(';'),
                    "semicolon alias label {label:?} in {year}"
                );
                let is_qid = label
                    .strip_prefix('Q')
                    .is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_digit()));
                assert!(!is_qid, "raw QID label {label:?} in {year}");
            }
        }
    }
    let c1500 = names.at(&map, YearCe(1500.0), true);
    assert!(
        c1500
            .iter()
            .any(|c| c.label(&map, "en").as_deref() == Some("Heidenheim")
                && (c.lat - 48.68).abs() < 0.1
                && (c.lon - 10.15).abs() < 0.1),
        "Heidenheim;Heidenheim an der Brenz should display as Heidenheim"
    );
}

#[test]
fn overlapping_survey_duplicates_are_collapsed() {
    let map = survey();
    let names = CityNames::new(&map);
    let count_near = |year: f64, target: &str, lat: f64, lon: f64| {
        names
            .at(&map, YearCe(year), true)
            .into_iter()
            .filter(|c| {
                c.label(&map, "en").as_deref() == Some(target)
                    && (c.lat - lat).abs() < 0.1
                    && (c.lon - lon).abs() < 0.1
            })
            .count()
    };
    assert_eq!(count_near(1500.0, "Kraków", 50.06, 19.94), 1);
    assert_eq!(count_near(1500.0, "Plzeň", 49.74, 13.38), 1);
    assert_eq!(count_near(1500.0, "Aachen", 50.78, 6.08), 1);
    assert_eq!(count_near(1.0, "Cumae", 40.85, 14.05), 1);
    assert_eq!(count_near(1.0, "Ariminum", 44.06, 12.57), 1);
}

#[test]
fn documented_sites_stop_at_1820() {
    let map = survey();
    let names = CityNames::new(&map);
    let c1776 = names.at(&map, YearCe(1776.0), true);
    assert!(
        c1776
            .iter()
            .any(|c| c.label(&map, "en").as_deref() == Some("Cattigara")),
        "Pleiades Cattigara should appear before 1820"
    );
    let c1929 = names.at(&map, YearCe(1929.0), true);
    assert!(
        !c1929
            .iter()
            .any(|c| c.label(&map, "en").as_deref() == Some("Cattigara")),
        "Pleiades Cattigara must not appear after 1820"
    );
}
