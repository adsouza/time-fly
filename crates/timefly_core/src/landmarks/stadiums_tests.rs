use super::*;
use crate::landmarks::params::modern::{Stadium, StadiumState};
use crate::landmarks::params::sites::WorldSite;

fn stadium(stage: &Stage) -> &Stadium {
    match &stage.params {
        Params::Stadium(p) => p,
        _ => panic!("a stadium stage"),
    }
}

fn state(stage: &Stage) -> StadiumState {
    stadium(stage).state
}
use crate::deep_time::YearsBp;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::landmarks::{self as lm, Kind as ShapeKind};
use crate::region::grid::RegionSpec;

fn row(id: &str) -> Row {
    parse(shipped_text())
        .unwrap()
        .into_iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("{id}"))
}

fn spec_at(r: &Row, year: i32) -> RegionSpec {
    RegionSpec::new(
        geo_to_render(latlon_to_geo(r.anchor[0], r.anchor[1])),
        YearsBp::of_year(year),
        7,
    )
}

fn placed(r: &Row, year: i32) -> Option<lm::Placed> {
    let id = format!("stadium-{}", r.id);
    lm::for_region(&spec_at(r, year))
        .into_iter()
        .find(|p| p.entry.id == id)
}

#[test]
fn stadium_table_validates_and_covers_every_era() {
    let rows = parse(shipped_text()).expect("parses");
    assert!(rows.len() >= 400, "{}", rows.len());
    for style in [
        Style::Amphitheatre,
        Style::Circus,
        Style::Bowl,
        Style::Canopy,
        Style::Dome,
    ] {
        assert!(
            rows.iter().filter(|r| r.style == style).count() >= 5,
            "{style:?}"
        );
    }
    // Every row the named landmarks don't cover becomes an entry.
    // Only the separate, dated Colosseum replaces a catalog venue.
    let replaced: Vec<_> = rows
        .iter()
        .filter(|r| covered_by(&entry(r), table::shipped()))
        .map(|r| r.id.as_str())
        .collect();
    assert_eq!(replaced, ["colosseum"]);
    assert_eq!(shipped().entries.len(), rows.len() - 1);
    assert!(placed(&row("estadio-nacional-de-brasilia"), 2026).is_some());
    assert!(shipped().entries.iter().all(is_generic));
}

#[test]
fn the_validator_refuses_bad_rows() {
    let good = r#"{"version": 1, "stadiums": [{"id": "x", "city": "C", "name": "N",
        "style": "bowl", "anchor": [51.0, 0.0], "yaw_deg": 0, "rect": [240, 200],
        "built": 1930, "kind": "surveyed", "sources": ["s"]}]}"#;
    assert!(parse(good).is_ok());
    let cases = [
        (
            "\"built\": 1930",
            "\"built\": 1930, \"refit\": 1930",
            "refit must be within a modern stadium's lifetime",
        ),
        (
            "\"built\": 1930",
            "\"built\": 1930, \"gone\": 1920",
            "disused and gone must follow built, in order",
        ),
        (
            "\"built\": 1930",
            "\"built\": 1930, \"disused\": 1960",
            "only an ancient stadium falls to ruin",
        ),
        (
            "\"rect\": [240, 200]",
            "\"rect\": [200, 240]",
            "rect must be [length, width] with 20 <= width <= length <= 700 m",
        ),
        ("\"built\": 1930", "\"built\": 2100", "built out of range"),
        ("\"sources\": [\"s\"]", "\"sources\": [\" \"]", "no source"),
        (
            "\"id\": \"x\"",
            "\"id\": \"X\"",
            "id must be lowercase letters, digits and hyphens",
        ),
    ];
    for (from, to, why) in cases {
        let bad = good.replace(from, to);
        assert_ne!(bad, good, "{from}");
        match parse(&bad) {
            Err(StadiumsError::Row(_, w)) => assert_eq!(w, why),
            other => panic!("{to}: {other:?}"),
        }
    }
    // A year zero never reaches the validator: the chronology field refuses it.
    match parse(&good.replace("\"built\": 1930", "\"built\": 0")) {
        Err(StadiumsError::Malformed(w)) => assert!(w.contains("there is no year zero"), "{w}"),
        other => panic!("year zero: {other:?}"),
    }
    let one = &good[good.find("{\"id\"").unwrap()..good.rfind("]}").unwrap()];
    let twice = good.replace(one, &format!("{one}, {one}"));
    match parse(&twice) {
        Err(StadiumsError::Row(_, w)) => assert_eq!(w, "duplicate id"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_modern_stadium_stands_from_its_opening_until_it_is_pulled_down() {
    // The first Yankee Stadium, 1923 to 2010 (Wikidata): none before, a bowl through the
    // 1929 and 1991 stops, gone at the present.
    let old = row("yankee-stadium-1923");
    assert_eq!(old.style, Style::Bowl);
    assert!(placed(&old, 1900).is_none());
    let p = placed(&old, 1929).expect("standing in 1929");
    assert_eq!(style_of(p.stage), Some(Style::Bowl));
    assert!(placed(&old, 1991).is_some());
    assert!(placed(&old, 2026).is_none());
}

#[test]
fn an_amphitheatre_falls_to_ruin_unless_it_stands_whole() {
    // Trier's amphitheatre: in use under the empire, in ruin after the last games.
    let trier = row("roman-amphitheatre-of-trier");
    assert!(placed(&trier, -100).is_none());
    let p = placed(&trier, 200).expect("in use");
    assert_eq!(state(p.stage), StadiumState::Standing);
    let p = placed(&trier, 1526).expect("in ruin");
    assert_eq!(state(p.stage), StadiumState::Ruined);
    assert_eq!(p.stage.state, State::Ruined);
    // Nîmes stands nearly whole and in use to this day.
    let nimes = row("amphitheatre-of-nimes");
    assert!(nimes.disused.is_none());
    assert_eq!(
        state(placed(&nimes, 2026).expect("Nîmes").stage),
        StadiumState::Standing
    );
    // Florence's was built over in the Middle Ages: nothing drawn now.
    assert!(placed(&row("roman-amphitheatre-of-florence"), 1776).is_none());
}

#[test]
fn a_named_landmark_takes_the_ground_of_a_generic_stadium() {
    let r = row("old-trafford");
    let e = entry(&r);
    let named = |lat: f64, lon: f64| {
        let mut t = table::shipped().clone();
        let mut n = t.entries[0].clone();
        n.id = "named-stadium".into();
        n.anchor = [lat, lon];
        n.footprint.rect = [250.0, 200.0];
        t.entries = vec![n];
        t
    };
    assert!(covered_by(&e, &named(r.anchor[0], r.anchor[1])));
    // Next door, still the landmark's.
    assert!(covered_by(&e, &named(r.anchor[0] + 0.003, r.anchor[1])));
    // Across town, both stand.
    assert!(!covered_by(&e, &named(r.anchor[0] + 0.05, r.anchor[1])));
    // No shipped generic stadium shares ground with a shipped landmark.
    for g in &shipped().entries {
        assert!(!covered_by(g, table::shipped()), "{}", g.id);
    }
}

#[test]
fn generic_stadiums_never_caption() {
    let r = row("old-trafford");
    let geo = latlon_to_geo(r.anchor[0], r.anchor[1]);
    assert!(
        lm::near(geo, YearsBp::of_year(2026))
            .iter()
            .all(|n| !is_generic(n.entry))
    );
}

#[test]
fn surveyed_rows_carry_an_outline_source_and_schematic_rows_say_so() {
    for r in parse(shipped_text()).unwrap() {
        let osm = r.sources.iter().any(|s| s.contains("OpenStreetMap"));
        match r.kind {
            ShapeKind::Surveyed => assert!(osm, "{}", r.id),
            ShapeKind::Schematic => {
                assert!(r.sources.iter().any(|s| s.contains("estimate")), "{}", r.id)
            }
        }
    }
}

#[test]
fn a_refit_keeps_the_ground_and_replaces_the_original_stands() {
    let r = row("wrigley-field");
    let old = placed(&r, 1929).unwrap();
    let new = placed(&r, 1991).unwrap();
    assert_eq!(old.entry.id, new.entry.id);
    assert!(stadium(old.stage).original);
    assert_eq!(new.stage.from, CalendarYear(1937));
    assert!(!stadium(new.stage).original);
}

#[test]
fn city_sites_respect_adjacent_venues_and_demolition_dates() {
    let venue = entry(&row("john-f-kennedy-stadium"));
    let mut site = venue.clone();
    site.stages.truncate(1);
    site.stages[0].params = Params::WorldSite(WorldSite {
        site: "john-f-kennedy-stadium".into(),
        phase: None,
    });
    site.stages[0].from = CalendarYear(1991);
    assert!(shares_site(&venue, &site));
    site.stages[0].from = CalendarYear(1992);
    assert!(!shares_site(&venue, &site));

    let stadium = entry(&row("hard-rock-stadium"));
    site.anchor = stadium.anchor;
    site.yaw_deg = stadium.yaw_deg;
    site.footprint.rect = [242., 28.];
    assert!(shares_site(&stadium, &site));
    // Move across the short side. The clearance circles still intersect.
    let (s, c) = stadium.yaw_deg.to_radians().sin_cos();
    site.anchor[0] -= s * 180. / 111_195.;
    site.anchor[1] += c * 180. / (111_195. * stadium.anchor[0].to_radians().cos());
    assert!(!shares_site(&stadium, &site));
}

#[test]
fn latitude_only_spares_the_distance_of_places_that_are_apart() {
    let places: Vec<_> = table::shipped().entries.iter().map(|e| e.anchor).collect();
    let near = [0.0, 0.004, 0.02].map(|d| [51.5 + d, -0.1 - d]);
    let across = [
        [-17.0, 179.99],
        [-17.0, -179.99],
        [89.99, 0.0],
        [89.99, 180.0],
    ];
    for a in near.iter().chain(&across).chain(&places[..40]) {
        for b in near.iter().chain(&across).chain(&places) {
            let apart = distance_m(*a, *b);
            for reach in [500.0, 3_000.0, apart - 0.01, apart + 0.01] {
                assert_eq!(
                    closer_than(*a, *b, reach),
                    apart < reach,
                    "{a:?} {b:?} {reach}"
                );
            }
        }
    }
}
