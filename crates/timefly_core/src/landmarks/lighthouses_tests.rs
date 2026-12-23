use super::*;
use crate::deep_time::YearsBp;
use crate::landmarks::stage_at;

fn row(lights: [u8; 6]) -> Row {
    Row {
        id: "point".into(),
        name: "Point".into(),
        style: Style::Tower,
        anchor: [50.0, -5.2],
        lights,
        range_nmi: [Some(12.0), Some(12.0), Some(18.0)],
        lantern_ft: Some(100.0),
        built: None,
    }
}

fn shown(e: &Entry, year: i32) -> Option<&Lighthouse> {
    let stage = stage_at(e, YearsBp::of_year(year)).filter(|s| s.state.has_footprint())?;
    match &stage.params {
        Params::Lighthouse(p) => Some(p),
        _ => None,
    }
}

#[test]
fn a_stop_takes_the_count_of_the_nearest_date() {
    // Each count differs, so the towers drawn tell which date a stop took.
    let e = entry(&row([1, 2, 3, 2, 1, 2]), 0, &[]);
    for (year, date) in [
        (1526, Benchmark::Medieval),
        (1600, Benchmark::Medieval),
        (1655, Benchmark::Collins),
        (1728, Benchmark::Georgian),
        (1776, Benchmark::Georgian),
        (1857, Benchmark::List1851),
        (1929, Benchmark::List1911),
    ] {
        let near = Benchmark::ALL
            .into_iter()
            .min_by_key(|b| (b.year() - year).abs())
            .unwrap();
        assert_eq!(near, date, "{year}");
        let p = shown(&e, year).unwrap_or_else(|| panic!("lit in {year}"));
        let n = row([1, 2, 3, 2, 1, 2]).lights[date as usize];
        assert_eq!((p.lights, p.era), (n, date.era()), "{year}");
    }
    assert!(shown(&e, 1450).is_none());
}

fn count(e: &Entry, year: i32) -> u8 {
    shown(e, year).map_or(0, |p| p.lights)
}

#[test]
fn a_light_goes_out_and_is_lit_again() {
    let e = entry(&row([1, 0, 0, 1, 1, 0]), 0, &[]);
    assert_eq!(
        [1526, 1655, 1776, 1857, 1929].map(|y| count(&e, y)),
        [1, 0, 0, 1, 0]
    );
}

#[test]
fn only_what_is_mapped_today_outlasts_the_survey() {
    let stops = [1929, 1950, 1991, 2026];
    let on = |left| {
        let e = entry(&row([0, 0, 0, 1, 1, 2]), left, &[]);
        stops.map(|y| count(&e, y))
    };
    assert_eq!(on(0), [2, 2, 0, 0]);
    assert_eq!(on(1), [2, 2, 1, 1]);
    assert_eq!(on(3), [2, 2, 2, 2]);
    // A tower put out before 1911 that stands today stood all the while, but not the beacon
    // that came before it.
    let dark = |left| {
        let e = entry(&row([1, 0, 0, 1, 1, 0]), left, &[]);
        [1655, 1857, 1929, 2026].map(|y| count(&e, y))
    };
    assert_eq!(dark(1), [0, 1, 1, 1]);
}

#[test]
fn a_mapped_light_counts_for_the_nearest_station_of_its_kind() {
    let at = |id: &str, style, lat| Row {
        id: id.into(),
        style,
        anchor: [lat, -5.2],
        ..row([0, 0, 0, 0, 0, 1])
    };
    let rows = [
        at("a", Style::Tower, 50.0),
        at("b", Style::Harbour, 50.001),
        at("ship", Style::Lightship, 50.0),
    ];
    let mapped = |lat| Mapped {
        osm: "node/1".into(),
        at: [lat, -5.2],
    };
    let today = Standing {
        version: 1,
        licence: "ODbL".into(),
        sources: vec!["s".into()],
        at_sea: Vec::new(),
        // The second is 1.1 km from any station.
        towers: vec![mapped(50.0008), mapped(50.011)],
        vessels: vec![mapped(50.05), mapped(50.2)],
    };
    assert_eq!(survivors(&rows, &today), [0, 1, 1]);
}

#[test]
fn the_year_a_light_was_built_dates_it_within_its_interval() {
    let mut r = row([0, 0, 0, 1, 1, 1]);
    let start = |r: &Row| entry(r, 0, &[]).stages[0].from.get();
    assert_eq!(start(&r), 1793);
    for (built, from) in [(1759, 1759), (1831, 1831), (1700, 1793), (1840, 1793)] {
        r.built = Some(CalendarYear(built));
        assert_eq!(start(&r), from, "built {built}");
    }
}

#[test]
fn only_the_light_lists_give_a_range_and_the_lantern_height_is_over_the_sea() {
    let e = entry(&row([0, 1, 1, 1, 1, 1]), 0, &[]);
    let range = |year| shown(&e, year).unwrap().range_nmi;
    assert_eq!([1655, 1776].map(range), [None, None]);
    assert_eq!([1857, 1929].map(range), [Some(12.0), Some(18.0)]);
    // 100 ft; the model takes the ground from it.
    assert!((shown(&e, 1857).unwrap().lantern_m.unwrap() - 30.48).abs() < 1e-3);
    assert_eq!(e.ground.kind, GroundKind::Fixed);
}

#[test]
fn bad_rows_are_refused() {
    let table = |rows: &str| {
        format!(r#"{{"version": 1, "licence": "CC", "sources": ["s"], "lights": [{rows}]}}"#)
    };
    let row = r#"{"id": "a", "name": "A", "style": "harbour", "anchor": [51.0, 1.4], "lights": [0,0,0,0,1,1]}"#;
    assert_eq!(parse(&table(row)).unwrap().0.len(), 1);
    let why = |text: &str| match parse(text) {
        Err(LightsError::Row(_, why)) => why,
        other => panic!("{other:?}"),
    };
    assert_eq!(why(&table(&format!("{row},{row}"))), "duplicate id");
    assert_eq!(why(&table(&row.replace("1,1]", "0,0]"))), "never lit");
    let off = "anchor off the coasts of England and Wales";
    assert_eq!(why(&table(&row.replace("51.0", "1.0"))), off);
    let tall = row.replace("[0,0,0,0,1,1]", r#"[0,0,0,0,1,1], "lantern_ft": 5000"#);
    assert_eq!(why(&table(&tall)), "lantern height out of range");
    assert!(parse(&table(row).replace(r#"["s"]"#, "[]")).is_err());
    assert!(parse("{}").is_err());
}

fn station(id: &str) -> &'static Entry {
    let id = format!("light-{id}");
    let found = shipped().entries.iter().find(|e| e.id == id);
    found.unwrap_or_else(|| panic!("{id}"))
}

#[test]
fn the_shipped_survey_lights_the_coast_as_it_grew() {
    let (rows, _) = parse(shipped_text()).unwrap();
    assert!((560..=603).contains(&rows.len()), "{}", rows.len());
    let lit = |year| {
        let all = &shipped().entries;
        all.iter().filter(|e| count(e, year) > 0).count()
    };
    let counts = [1526, 1655, 1776, 1857, 1929].map(lit);
    assert!(counts[0] < 40 && counts[4] > 480, "{counts:?}");
    assert!(counts[2] < counts[3] && counts[3] < counts[4], "{counts:?}");
    assert_eq!(lit(1929), lit(1950));
    assert!(
        lit(1991) < lit(1950) / 2 && lit(1991) > 120,
        "{}",
        lit(1991)
    );
}

#[test]
fn well_known_lights_stand_at_the_right_stops() {
    // Winstanley's Eddystone of 1698 falls between two of the survey's dates.
    let eddystone = station("eddystone");
    assert_eq!(count(eddystone, 1655), 0);
    assert!([1728, 1776, 1857, 1929, 2026].map(|y| count(eddystone, y) > 0) == [true; 5]);
    for id in ["bishop-rock", "south-stack", "beachy-head", "longships"] {
        assert!(count(station(id), 2026) > 0, "{id}");
    }
    // Leasowe's tower was put out in 1908 and never pulled down.
    assert!(count(station("leasowe"), 1929) > 0 && count(station("leasowe"), 2026) > 0);
    // The Nore's ship, the first of all (1732), is long gone; the Seven Stones' still rides there.
    assert_eq!([1776, 2026].map(|y| count(station("nore-lv"), y)), [1, 0]);
    assert_eq!(count(station("seven-stones-lv"), 2026), 1);
}

#[test]
fn the_shipped_lights_are_never_captioned() {
    assert!(shipped().entries.iter().all(is_generic));
    // The licence asks for the authors' credit, and the table for its share-alike terms.
    assert!(shipped_text().contains("CC BY-NC-SA 4.0"));
    assert!(shipped_standing().licence.contains("ODbL"));
}

#[test]
fn a_moved_light_is_drawn_where_the_table_puts_it() {
    let (rows, _) = parse(shipped_text()).unwrap();
    let moves = shipped_moves().moved;
    let known = |id: &String| rows.iter().any(|r| r.id == *id);
    assert!(moves.keys().all(known));
    assert!(shipped_standing().at_sea.iter().all(known));
    let r = rows.iter().find(|r| r.id == "north-foreland").unwrap();
    let [east, north] = moves["north-foreland"];
    let off = distance_m(station("north-foreland").anchor, r.anchor);
    assert!((off - east.hypot(north)).abs() < 1.0, "{off}");
}
