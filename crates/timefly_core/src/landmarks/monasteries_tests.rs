use super::*;
use crate::deep_time::YearsBp;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::landmarks::{self as lm};
use crate::region::grid::RegionSpec;

fn abbeys() -> Vec<House> {
    parse(crate::packed::packed_text!(
        "landmarks/monasteries/cistercians.csv"
    ))
}

fn named(name: &str) -> &'static Entry {
    let found = shipped().entries.iter().find(|e| e.name == name);
    found.unwrap_or_else(|| panic!("{name}"))
}

/// What stands of an abbey in `year`, as the region round it lists it.
fn standing(e: &Entry, year: i32) -> Option<MonasteryState> {
    let spec = RegionSpec::new(
        geo_to_render(latlon_to_geo(e.anchor[0], e.anchor[1])),
        YearsBp::of_year(year),
        7,
    );
    let placed = lm::for_region(&spec);
    let here = placed.iter().find(|p| p.entry.id == e.id)?;
    match &here.stage.params {
        Params::Monastery(m) => Some(m.state),
        _ => panic!("a monastery's stage"),
    }
}

#[test]
fn the_authors_tables_are_read_whole() {
    let (a, b) = (abbeys(), friaries());
    assert_eq!((a.len(), b.len()), (699, 2_979));
    for (houses, first) in [(&a, 1098), (&b, 1211)] {
        assert!(houses.iter().enumerate().all(|(i, h)| h.row == i));
        for h in houses {
            assert!((35.0..62.0).contains(&h.at[0]), "{h:?}");
            assert!((-11.0..30.0).contains(&h.at[1]), "{h:?}");
            assert!(!h.name.is_empty() && !h.country.is_empty(), "{h:?}");
        }
        let earliest = houses.iter().map(|h| h.from).min().unwrap();
        assert_eq!(earliest, CalendarYear(first));
    }
    let quoted = r#"a,"b, c",,d"#;
    assert_eq!(fields(quoted), ["a", "b, c", "", "d"]);
}

#[test]
fn abbeys_stand_for_their_years_then_fall_or_go() {
    let rievaulx = named("Rievaulx");
    assert_eq!(standing(rievaulx, 1026), None);
    assert_eq!(standing(rievaulx, 1200), Some(MonasteryState::Standing));
    assert_eq!(standing(rievaulx, 1776), Some(MonasteryState::Ruined));
    // Closed in the Revolution, and carted off for its stone.
    let citeaux = named("Cîteaux");
    assert_eq!(standing(citeaux, 1526), Some(MonasteryState::Standing));
    let gone = shipped().entries.iter().find(|e| {
        let last = e.stages.last().unwrap();
        last.state == State::Destroyed && last.from < CalendarYear(1700)
    });
    assert_eq!(standing(gone.unwrap(), 1776), None);
}

#[test]
fn abbeys_keep_off_each_other_and_off_the_named_landmarks() {
    let all = &shipped().entries;
    assert!(all.len() > 650, "{}", all.len());
    for (i, a) in all.iter().enumerate() {
        assert!(!covered(a, table::shipped()), "{}", a.id);
        for b in &all[i + 1..] {
            let apart = super::super::stadiums::distance_m(a.anchor, b.anchor);
            assert!(apart > 230.0, "{} {}: {apart}", a.id, b.id);
        }
    }
    // Sedlec's abbey gives way to its ossuary, a landmark of its own.
    assert!(!all.iter().any(|e| e.name.starts_with("Sedlec")));
}

/// Every abbey but the two the authors placed in the sea stands within five kilometres of where
/// they put it.
#[test]
fn our_places_stay_near_the_authors() {
    let houses = abbeys();
    let moved: Vec<_> = PLACES
        .abbeys
        .iter()
        .filter(|&&(row, lat, lon)| {
            let at = uncut(houses[row].at);
            super::super::stadiums::distance_m(at, [lat, lon]) > 5_000.0
        })
        .map(|&(row, ..)| houses[row].name.as_str())
        .collect();
    assert_eq!(
        moved,
        ["Santo Stefano di Valvisciolo di Carpineto", "New Romney"]
    );
}

#[test]
fn abbeys_are_built_of_what_their_country_had() {
    let of = |name: &str| match &named(name).stages[0].params {
        Params::Monastery(m) => m.masonry,
        _ => panic!("a monastery"),
    };
    assert_eq!(of("Rievaulx"), Masonry::Grey);
    assert_eq!(of("Fossanuova"), Masonry::Pale);
    let brick = shipped().entries.iter().filter(
        |e| matches!(&e.stages[0].params, Params::Monastery(m) if m.masonry == Masonry::Brick),
    );
    assert!(brick.count() > 30);
}
